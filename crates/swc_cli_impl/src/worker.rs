//! Bazel protobuf worker transport for the native SWC compiler.

use std::{
    ffi::OsStr,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use clap::Parser;
use jsonc_parser::{parse_to_serde_value, ParseOptions};
use swc_core::base::config::Rc;

use crate::commands::{Command, CommandRunner, SwcCliOptions};

const MAX_FRAME: usize = 8 * 1024 * 1024;
const MAX_INLINE_OUTPUT: usize = 1024 * 1024;
const CLONE_PRIVATE_FALLBACK_EXIT_CODE: u64 = 125;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClonePrivateFallbackReason {
    UnsupportedConfig = 1,
    OutputTooLarge = 2,
}

#[derive(Debug, PartialEq, Eq)]
enum InlineOutcome {
    Output {
        js: Vec<u8>,
        source_map: Option<Vec<u8>>,
    },
    Fallback(ClonePrivateFallbackReason),
}

struct InlinePayload<'a> {
    js: &'a [u8],
    source_map: Option<&'a [u8]>,
}

struct Request {
    arguments: Vec<String>,
    id: u64,
    cancelled: bool,
}

fn read_varint(bytes: &[u8], offset: &mut usize) -> Result<u64> {
    let mut value = 0u64;
    for shift in (0..=63).step_by(7) {
        let byte = *bytes.get(*offset).context("truncated protobuf varint")?;
        *offset += 1;
        if shift == 63 && byte > 1 {
            bail!("protobuf varint overflow");
        }
        value |= u64::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return Ok(value);
        }
    }
    bail!("protobuf varint overflow")
}

fn write_varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 128 {
        out.push((value as u8) | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

fn read_length<'a>(bytes: &'a [u8], offset: &mut usize) -> Result<&'a [u8]> {
    let length = usize::try_from(read_varint(bytes, offset)?)?;
    let end = offset
        .checked_add(length)
        .context("protobuf length overflow")?;
    let value = bytes
        .get(*offset..end)
        .context("truncated protobuf field")?;
    *offset = end;
    Ok(value)
}

fn parse_request(bytes: &[u8]) -> Result<Request> {
    let mut request = Request {
        arguments: Vec::new(),
        id: 0,
        cancelled: false,
    };
    let mut offset = 0;
    while offset < bytes.len() {
        let tag = read_varint(bytes, &mut offset)?;
        if tag >> 3 == 0 {
            bail!("invalid protobuf field");
        }
        match tag & 7 {
            0 => {
                let value = read_varint(bytes, &mut offset)?;
                match tag >> 3 {
                    3 => request.id = value,
                    4 => request.cancelled = value != 0,
                    _ => {}
                }
            }
            2 => {
                let value = read_length(bytes, &mut offset)?;
                if tag >> 3 == 1 {
                    request.arguments.push(String::from_utf8(value.to_vec())?);
                }
            }
            1 | 5 => {
                let width = if tag & 7 == 1 { 8 } else { 4 };
                offset = offset
                    .checked_add(width)
                    .context("protobuf offset overflow")?;
                if offset > bytes.len() {
                    bail!("truncated protobuf field");
                }
            }
            _ => bail!("unsupported protobuf wire type"),
        }
    }
    Ok(request)
}

fn read_frame(input: &mut impl Read) -> Result<Option<Vec<u8>>> {
    let mut first = [0u8; 1];
    if input.read(&mut first)? == 0 {
        return Ok(None);
    }
    let mut prefix = vec![first[0]];
    while prefix.last().unwrap() & 128 != 0 {
        if prefix.len() == 10 {
            bail!("worker frame length overflow");
        }
        input.read_exact(&mut first)?;
        prefix.push(first[0]);
    }
    let mut offset = 0;
    let length = usize::try_from(read_varint(&prefix, &mut offset)?)?;
    if length > MAX_FRAME {
        bail!("oversized worker request");
    }
    let mut bytes = vec![0u8; length];
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

fn write_response(
    output: &mut impl Write,
    id: u64,
    code: u64,
    message: &str,
    inline: Option<InlinePayload<'_>>,
    fallback_reason: Option<ClonePrivateFallbackReason>,
    was_cancelled: bool,
) -> Result<()> {
    if fallback_reason.is_some()
        && (code != CLONE_PRIVATE_FALLBACK_EXIT_CODE || !message.is_empty() || inline.is_some())
    {
        bail!("invalid clone-private fallback response");
    }
    if was_cancelled
        && (code != 0 || !message.is_empty() || inline.is_some() || fallback_reason.is_some())
    {
        bail!("invalid cancelled worker response");
    }
    let mut body = vec![8];
    write_varint(code, &mut body);
    body.push(18);
    write_varint(message.len() as u64, &mut body);
    body.extend_from_slice(message.as_bytes());
    body.push(24);
    write_varint(id, &mut body);
    if was_cancelled {
        // WorkResponse.was_cancelled (field 4).
        body.extend_from_slice(&[32, 1]);
    }
    if let Some(payload) = inline.as_ref() {
        body.push(42); // WorkResponse.inline_output (field 5), including empty
                       // bytes.
        write_varint(payload.js.len() as u64, &mut body);
        body.extend_from_slice(payload.js);
    }
    if let Some(reason) = fallback_reason {
        body.push(48); // WorkResponse.clone_private_fallback_reason (field 6).
        write_varint(reason as u64, &mut body);
    }
    if let Some(bytes) = inline.and_then(|payload| payload.source_map) {
        body.push(58); // WorkResponse.inline_source_map (field 7).
        write_varint(bytes.len() as u64, &mut body);
        body.extend_from_slice(bytes);
    }
    let mut frame = Vec::with_capacity(body.len() + 10);
    write_varint(body.len() as u64, &mut frame);
    frame.extend_from_slice(&body);
    output.write_all(&frame)?;
    output.flush()?;
    Ok(())
}

fn execute(request: &Request) -> Result<()> {
    let args = std::iter::once("swc".to_string()).chain(request.arguments.iter().cloned());
    match SwcCliOptions::try_parse_from(args)?.command {
        // Upstream execute_once() constructs a fresh Compiler for every request.
        Command::Compile(options) if options.has_single_file_output() => options.execute(),
        _ => bail!("worker requires one compile source and --out-file"),
    }
}

struct PrivatePaths {
    inputs: PathBuf,
    out: PathBuf,
}

impl PrivatePaths {
    fn from_cwd(cwd: &Path) -> Result<Self> {
        if cwd.file_name() != Some(OsStr::new("_main"))
            || cwd.parent().and_then(Path::file_name) != Some(OsStr::new("execroot"))
            || fs::canonicalize(cwd)? != cwd
        {
            bail!("inline worker requires a physical private execroot/_main cwd");
        }
        let root = cwd.parent().unwrap().parent().unwrap();
        let inputs = root.join("inputs");
        let out = root.join("out");
        if fs::canonicalize(&inputs)? != inputs || fs::canonicalize(&out)? != out {
            bail!("inline worker requires physical private inputs and out directories");
        }
        if !inputs.is_dir() || !out.is_dir() {
            bail!("inline worker inputs and out must be directories");
        }
        Ok(Self { inputs, out })
    }

    fn input(&self, relative: &str) -> Result<PathBuf> {
        validate_relative_path(relative)?;
        let file = self.inputs.join(relative);
        if fs::canonicalize(&file)? != file || !fs::symlink_metadata(&file)?.is_file() {
            bail!("inline worker input must be a physical regular file");
        }
        Ok(file)
    }
}

fn validate_relative_path(path: &str) -> Result<()> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        bail!("inline worker requires a normalized execroot-relative path");
    }
    Ok(())
}

struct InlineArguments<'a> {
    source: &'a str,
    config: &'a str,
    declared_out: &'a str,
    source_file_name: Option<&'a str>,
}

fn validate_logical_source_name(name: &str) -> Result<()> {
    // Per-file source maps may name sources above the output directory.
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.chars().any(char::is_control)
        || name.contains(':')
        || name.split('/').any(|part| part.is_empty() || part == ".")
        || (!name.ends_with(".ts") && !name.ends_with(".tsx"))
    {
        bail!("inline worker requires a normalized relative source-map name");
    }
    Ok(())
}

fn inline_arguments(arguments: &[String]) -> Result<InlineArguments<'_>> {
    if arguments.first().map(String::as_str) != Some("compile") {
        bail!("inline worker requires compile");
    }
    let (mut source, mut config, mut declared_out, mut source_file_name) = (None, None, None, None);
    let mut source_maps = None;
    for arg in &arguments[1..] {
        if let Some(value) = arg.strip_prefix("--config-file=") {
            if config.replace(value).is_some() {
                bail!("duplicate inline config");
            }
        } else if arg == "--source-maps=false" || arg == "--source-maps=true" {
            if source_maps.replace(arg == "--source-maps=true").is_some() {
                bail!("duplicate inline source maps option");
            }
        } else if let Some(value) = arg.strip_prefix("--source-file-name=") {
            if source_file_name.replace(value).is_some() {
                bail!("duplicate inline source file name");
            }
        } else if let Some(value) = arg.strip_prefix("--out-file=") {
            if declared_out.replace(value).is_some() {
                bail!("duplicate inline output");
            }
        } else if !arg.starts_with('-') {
            if source.replace(arg.as_str()).is_some() {
                bail!("inline worker requires exactly one source");
            }
        } else {
            bail!("unsupported inline worker argument");
        }
    }
    let source_maps = source_maps.context("inline worker requires --source-maps=true or false")?;
    let declared_out = declared_out.context("inline worker requires --out-file")?;
    validate_relative_path(declared_out)?;
    if !declared_out.ends_with(".js") {
        bail!("inline worker requires a relative declared .js output path");
    }
    let source = source.context("inline worker requires one source")?;
    if source_maps {
        if !source.ends_with(".ts") && !source.ends_with(".tsx") {
            bail!("inline source map requires a .ts or .tsx source");
        }
        let basename = declared_out.rsplit('/').next().unwrap();
        if basename.starts_with('.')
            || !basename
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        {
            bail!("inline source map requires a safe declared JS basename");
        }
        validate_logical_source_name(
            source_file_name.context("inline source map requires --source-file-name")?,
        )?;
    } else if source_file_name.is_some() {
        bail!("map-free inline worker does not accept --source-file-name");
    }
    Ok(InlineArguments {
        source,
        config: config.context("inline worker requires an explicit config file")?,
        declared_out,
        source_file_name,
    })
}

fn parse_jsonc_value(contents: &str) -> Result<serde_json::Value> {
    parse_to_serde_value(
        contents.trim_start_matches('\u{feff}'),
        &ParseOptions {
            allow_comments: true,
            allow_trailing_commas: true,
            allow_loose_object_property_names: false,
        },
    )?
    .context("empty inline config")
}

fn validate_inline_config(file: &Path, with_map: bool) -> Result<bool> {
    let contents = fs::read_to_string(file)?;
    let config = parse_jsonc_value(&contents)?;
    let unsupported = if let Some(configs) = config.as_array() {
        let mut unsupported = false;
        for config in configs {
            unsupported |= validate_inline_config_entry(config, with_map)?;
        }
        unsupported
    } else {
        validate_inline_config_entry(&config, with_map)?
    };
    if unsupported {
        // A parsed JSONC value can still be invalid SWC configuration. Never
        // turn that error into a fallback; check the same config type
        // that the CLI deserializes.
        serde_json::from_value::<Rc>(config)?;
    }
    Ok(unsupported)
}

fn validate_inline_config_entry(config: &serde_json::Value, with_map: bool) -> Result<bool> {
    let root = config
        .as_object()
        .context("inline config entry must be a JSON object")?;
    let mut unsupported = ["env", "test", "exclude", "inputSourceMap"]
        .iter()
        .any(|key| root.contains_key(*key));
    if let Some(source_maps) = root.get("sourceMaps") {
        unsupported |= !with_map || source_maps != true;
    }
    if let Some(jsc) = root.get("jsc") {
        let jsc = jsc.as_object().context("jsc must be a JSON object")?;
        unsupported |= ["baseUrl", "paths", "experimental"]
            .iter()
            .any(|key| jsc.contains_key(*key));
        // React development JSX embeds the filename of the private input.
        unsupported |= jsc
            .get("transform")
            .and_then(|transform| transform.get("react"))
            .and_then(|react| react.get("development"))
            .and_then(serde_json::Value::as_bool)
            == Some(true);
    }
    if let Some(module) = root.get("module") {
        let module = module.as_object().context("module must be a JSON object")?;
        let generated_module = with_map
            && module.len() == 3
            && module.get("type").and_then(serde_json::Value::as_str) == Some("es6")
            && module
                .get("strictMode")
                .and_then(serde_json::Value::as_bool)
                == Some(true)
            && module.get("noInterop").and_then(serde_json::Value::as_bool) == Some(false);
        if (module.len() != 1 || !module.contains_key("type")) && !generated_module {
            unsupported = true;
        }
    }
    Ok(unsupported)
}

struct CleanOutputs(Vec<PathBuf>);

impl CleanOutputs {
    fn new(out: &Path) -> Result<Self> {
        Self::for_basename(out, "inline.js")
    }

    fn for_basename(out: &Path, basename: &str) -> Result<Self> {
        let js = out.join(basename);
        let paths = vec![
            js.clone(),
            js.with_extension("js.map"),
            js.with_extension("d.ts"),
        ];
        for path in &paths {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(Self(paths))
    }
}

impl Drop for CleanOutputs {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

fn read_inline_output(path: &Path) -> Result<InlineOutcome> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() {
        bail!("inline JS output is not a regular file");
    }
    if metadata.len() > MAX_INLINE_OUTPUT as u64 {
        return Ok(InlineOutcome::Fallback(
            ClonePrivateFallbackReason::OutputTooLarge,
        ));
    }
    let bytes = fs::read(path)?;
    if bytes.len() > MAX_INLINE_OUTPUT {
        if !fs::symlink_metadata(path)?.is_file() {
            bail!("inline JS output is not a regular file");
        }
        return Ok(InlineOutcome::Fallback(
            ClonePrivateFallbackReason::OutputTooLarge,
        ));
    }
    Ok(InlineOutcome::Output {
        js: bytes,
        source_map: None,
    })
}

fn read_inline_pair(output: &Path) -> Result<InlineOutcome> {
    let map_path = output.with_extension("js.map");
    for path in [output, map_path.as_path()] {
        if !fs::symlink_metadata(path)?.is_file() {
            bail!("inline JS or source map is not a physical regular file");
        }
    }
    let map = match read_inline_output(&map_path)? {
        InlineOutcome::Output { js, .. } => js,
        fallback => return Ok(fallback),
    };
    let js = match read_inline_output(output)? {
        InlineOutcome::Output { js, .. } => js,
        fallback => return Ok(fallback),
    };
    let basename = output.file_name().unwrap().to_string_lossy();
    let suffix = format!("\n//# sourceMappingURL={basename}.map");
    if !js.ends_with(suffix.as_bytes()) {
        bail!("inline JS output has no expected source map reference");
    }
    if js
        .len()
        .checked_add(map.len())
        .map_or(true, |len| len > MAX_INLINE_OUTPUT)
    {
        return Ok(InlineOutcome::Fallback(
            ClonePrivateFallbackReason::OutputTooLarge,
        ));
    }
    Ok(InlineOutcome::Output {
        js,
        source_map: Some(map),
    })
}

fn execute_inline(request: &Request, paths: &PrivatePaths) -> Result<InlineOutcome> {
    let _cleanup = CleanOutputs::new(&paths.out)?;
    let args = inline_arguments(&request.arguments)?;
    let basename = args.declared_out.rsplit('/').next().unwrap();
    let _map_cleanup = if args.source_file_name.is_some() {
        Some(CleanOutputs::for_basename(&paths.out, basename)?)
    } else {
        None
    };
    let source = paths.input(args.source)?;
    let config = paths.input(args.config)?;
    if validate_inline_config(&config, args.source_file_name.is_some())? {
        return Ok(InlineOutcome::Fallback(
            ClonePrivateFallbackReason::UnsupportedConfig,
        ));
    }

    let output = paths.out.join(if args.source_file_name.is_some() {
        basename
    } else {
        "inline.js"
    });
    let mut compile_args = vec![
        "swc".to_string(),
        "compile".to_string(),
        "--config-file".to_string(),
        config.to_string_lossy().into_owned(),
        "--source-maps".to_string(),
        if args.source_file_name.is_some() {
            "true"
        } else {
            "false"
        }
        .to_string(),
        "--out-file".to_string(),
        output.to_string_lossy().into_owned(),
    ];
    if let Some(name) = args.source_file_name {
        compile_args.push(format!("--source-file-name={name}"));
    }
    compile_args.push(source.to_string_lossy().into_owned());
    match SwcCliOptions::try_parse_from(compile_args)?.command {
        Command::Compile(options) if options.has_single_file_output() => options.execute()?,
        _ => bail!("inline worker requires one compile source"),
    }
    for entry in fs::read_dir(&paths.out)? {
        let name = entry?.file_name();
        if name != output.file_name().unwrap()
            && !(args.source_file_name.is_some()
                && name == output.with_extension("js.map").file_name().unwrap())
        {
            bail!("inline compile emitted an undeclared sidecar");
        }
    }
    if args.source_file_name.is_some() {
        read_inline_pair(&output)
    } else {
        read_inline_output(&output)
    }
}

fn write_inline_response(
    output: &mut impl Write,
    request: &Request,
    paths: &PrivatePaths,
) -> Result<()> {
    match execute_inline(request, paths) {
        Ok(InlineOutcome::Output { js, source_map }) => write_response(
            output,
            request.id,
            0,
            "",
            Some(InlinePayload {
                js: &js,
                source_map: source_map.as_deref(),
            }),
            None,
            false,
        ),
        Ok(InlineOutcome::Fallback(reason)) => write_response(
            output,
            request.id,
            CLONE_PRIVATE_FALLBACK_EXIT_CODE,
            "",
            None,
            Some(reason),
            false,
        ),
        Err(error) => write_response(
            output,
            request.id,
            1,
            &format!("{error:#}"),
            None,
            None,
            false,
        ),
    }
}

fn run_with_mode(paths: Option<PrivatePaths>) -> Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    while let Some(frame) = read_frame(&mut input)? {
        let request = parse_request(&frame)?;
        if let Some(paths) = &paths {
            if request.cancelled {
                let _cleanup = CleanOutputs::new(&paths.out)?;
                write_response(&mut output, request.id, 0, "", None, None, true)?;
                continue;
            }
            write_inline_response(&mut output, &request, paths)?;
        } else {
            if request.cancelled {
                write_response(&mut output, request.id, 0, "", None, None, true)?;
                continue;
            }
            match execute(&request) {
                Ok(()) => write_response(&mut output, request.id, 0, "", None, None, false)?,
                Err(error) => write_response(
                    &mut output,
                    request.id,
                    1,
                    &format!("{error:#}"),
                    None,
                    None,
                    false,
                )?,
            }
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    run_with_mode(None)
}

pub fn run_inline() -> Result<()> {
    run_with_mode(Some(PrivatePaths::from_cwd(&std::env::current_dir()?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (assert_fs::TempDir, PrivatePaths) {
        let dir = assert_fs::TempDir::new().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let cwd = root.join("execroot/_main");
        fs::create_dir_all(&cwd).unwrap();
        fs::create_dir_all(root.join("inputs/srcs")).unwrap();
        fs::create_dir_all(root.join("out")).unwrap();
        let paths = PrivatePaths::from_cwd(&cwd).unwrap();
        (dir, paths)
    }

    fn inline_request(arguments: &[&str]) -> Request {
        Request {
            arguments: arguments.iter().map(|s| (*s).to_string()).collect(),
            id: 7,
            cancelled: false,
        }
    }

    fn inline_bytes(outcome: InlineOutcome) -> Vec<u8> {
        match outcome {
            InlineOutcome::Output {
                js,
                source_map: None,
            } => js,
            InlineOutcome::Output {
                source_map: Some(_),
                ..
            } => panic!("unexpected source map"),
            InlineOutcome::Fallback(reason) => panic!("unexpected fallback: {reason:?}"),
        }
    }

    fn response_field_tags(frame: &[u8]) -> Vec<u64> {
        let mut offset = 0;
        assert_eq!(
            read_varint(frame, &mut offset).unwrap() as usize,
            frame.len() - offset
        );
        let mut tags = Vec::new();
        while offset < frame.len() {
            let tag = read_varint(frame, &mut offset).unwrap();
            tags.push(tag >> 3);
            match tag & 7 {
                0 => {
                    read_varint(frame, &mut offset).unwrap();
                }
                2 => {
                    read_length(frame, &mut offset).unwrap();
                }
                _ => panic!("unexpected wire type"),
            }
        }
        tags
    }

    fn response_exit_code(frame: &[u8]) -> u64 {
        let mut offset = 0;
        read_varint(frame, &mut offset).unwrap();
        assert_eq!(read_varint(frame, &mut offset).unwrap(), 8);
        read_varint(frame, &mut offset).unwrap()
    }

    #[test]
    fn parses_arguments_and_id() {
        let bytes = [10, 7, b'c', b'o', b'm', b'p', b'i', b'l', b'e', 24, 42];
        let request = parse_request(&bytes).unwrap();
        assert_eq!(request.arguments, ["compile"]);
        assert_eq!(request.id, 42);
    }

    #[test]
    fn rejects_truncated_fields() {
        assert!(parse_request(&[10, 5, b'x']).is_err());
        assert!(parse_request(&[24, 128]).is_err());
        assert!(read_frame(&mut &b"\x80"[..]).is_err());
    }

    #[test]
    fn ordinary_requests_use_changed_source() {
        let dir = assert_fs::TempDir::new().unwrap();
        let source = dir.path().join("main.ts");
        let config = dir.path().join("config.json");
        let output = dir.path().join("main.js");
        fs::write(&config, r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#).unwrap();
        let request = Request {
            arguments: vec![
                "compile".to_string(),
                format!("--config-file={}", config.display()),
                "--source-maps=false".to_string(),
                format!("--out-file={}", output.display()),
                source.to_string_lossy().into_owned(),
            ],
            id: 1,
            cancelled: false,
        };

        fs::write(&source, "export const answer: number = 42;").unwrap();
        execute(&request).unwrap();
        assert!(fs::read_to_string(&output).unwrap().contains("answer = 42"));

        fs::write(&source, "export const answer: number = 84;").unwrap();
        execute(&request).unwrap();
        assert!(fs::read_to_string(&output).unwrap().contains("answer = 84"));
    }

    #[test]
    fn ordinary_request_rejects_directory_source() {
        let dir = assert_fs::TempDir::new().unwrap();
        let request = inline_request(&[
            "compile",
            &format!("--out-file={}", dir.path().join("out.js").display()),
            &dir.path().to_string_lossy(),
        ]);
        assert!(execute(&request).is_err());
    }

    #[test]
    fn response_distinguishes_absent_and_empty_inline_output() {
        let mut ordinary = Vec::new();
        write_response(&mut ordinary, 7, 0, "", None, None, false).unwrap();
        assert_eq!(ordinary, [6, 8, 0, 18, 0, 24, 7]);

        let mut inline = Vec::new();
        write_response(
            &mut inline,
            7,
            0,
            "",
            Some(InlinePayload {
                js: &[],
                source_map: None,
            }),
            None,
            false,
        )
        .unwrap();
        assert_eq!(inline, [8, 8, 0, 18, 0, 24, 7, 42, 0]);

        let mut with_bytes = Vec::new();
        write_response(
            &mut with_bytes,
            7,
            0,
            "",
            Some(InlinePayload {
                js: b"js",
                source_map: None,
            }),
            None,
            false,
        )
        .unwrap();
        assert_eq!(with_bytes, [10, 8, 0, 18, 0, 24, 7, 42, 2, b'j', b's']);

        let mut pair = Vec::new();
        write_response(
            &mut pair,
            7,
            0,
            "",
            Some(InlinePayload {
                js: b"js",
                source_map: Some(b"map"),
            }),
            None,
            false,
        )
        .unwrap();
        assert_eq!(
            pair,
            [15, 8, 0, 18, 0, 24, 7, 42, 2, b'j', b's', 58, 3, b'm', b'a', b'p']
        );

        let mut cancelled = Vec::new();
        write_response(&mut cancelled, 7, 0, "", None, None, true).unwrap();
        assert_eq!(cancelled, [8, 8, 0, 18, 0, 24, 7, 32, 1]);

        let mut unsupported = Vec::new();
        write_response(
            &mut unsupported,
            7,
            CLONE_PRIVATE_FALLBACK_EXIT_CODE,
            "",
            None,
            Some(ClonePrivateFallbackReason::UnsupportedConfig),
            false,
        )
        .unwrap();
        assert_eq!(unsupported, [8, 8, 125, 18, 0, 24, 7, 48, 1]);

        let mut oversized = Vec::new();
        write_response(
            &mut oversized,
            7,
            CLONE_PRIVATE_FALLBACK_EXIT_CODE,
            "",
            None,
            Some(ClonePrivateFallbackReason::OutputTooLarge),
            false,
        )
        .unwrap();
        assert_eq!(oversized, [8, 8, 125, 18, 0, 24, 7, 48, 2]);

        for (code, message, bytes) in [
            (0, "", None),
            (1, "", None),
            (CLONE_PRIVATE_FALLBACK_EXIT_CODE, "error", None),
            (CLONE_PRIVATE_FALLBACK_EXIT_CODE, "", Some(&b"js"[..])),
        ] {
            let mut invalid = Vec::new();
            assert!(write_response(
                &mut invalid,
                7,
                code,
                message,
                bytes.map(|js| InlinePayload {
                    js,
                    source_map: Some(b"map"),
                }),
                Some(ClonePrivateFallbackReason::UnsupportedConfig),
                false,
            )
            .is_err());
            assert!(invalid.is_empty());
        }
    }

    #[test]
    fn rejects_unsafe_inline_flags_and_cleans_stale_output() {
        let (_dir, paths) = fixture();
        let output = paths.out.join("inline.js");
        for arguments in [
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=false",
                "--out-file=/tmp/host.js",
                "srcs/main.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=false",
                "--out-file=dist/../host.js",
                "srcs/main.ts",
            ],
            vec![
                "compile",
                "--config-json={}",
                "--source-maps=false",
                "--out-file=dist/main.js",
                "srcs/main.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--out-file=dist/main.js",
                "srcs/main.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=false",
                "--out-file=dist/main.js",
                "srcs/main.ts",
                "other.ts",
            ],
        ] {
            fs::write(&output, b"stale").unwrap();
            assert!(execute_inline(&inline_request(&arguments), &paths).is_err());
            assert!(!output.exists());
        }
    }

    #[test]
    fn accepts_root_level_declared_output_but_rejects_unsafe_paths() {
        let request = |out: &str| {
            inline_request(&[
                "compile",
                "--config-file=config.json",
                "--source-maps=false",
                out,
                "srcs/main.ts",
            ])
        };
        let valid = request("--out-file=result.js");
        assert_eq!(
            (
                inline_arguments(&valid.arguments).unwrap().source,
                inline_arguments(&valid.arguments).unwrap().config,
            ),
            ("srcs/main.ts", "config.json")
        );
        for output in [
            "--out-file=/tmp/result.js",
            "--out-file=dist/../result.js",
            "--out-file=../result.js",
            "--out-file=result.ts",
        ] {
            assert!(inline_arguments(&request(output).arguments).is_err());
        }
    }

    #[test]
    fn map_arguments_allow_relative_logical_parent_segments_only() {
        let request = |name: &str| {
            inline_request(&[
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                name,
                "--out-file=dist/convert.js",
                "srcs/convert.ts",
            ])
        };
        let valid = request("--source-file-name=../../src/conversion/convert.ts");
        let parsed = inline_arguments(&valid.arguments).unwrap();
        assert_eq!(
            parsed.source_file_name,
            Some("../../src/conversion/convert.ts")
        );
        assert_eq!(parsed.declared_out, "dist/convert.js");
        for name in [
            "--source-file-name=/private/src.ts",
            "--source-file-name=C:/src.ts",
            "--source-file-name=src//convert.ts",
            "--source-file-name=src/./convert.ts",
            "--source-file-name=src\\convert.ts",
            "--source-file-name=../..",
            "--source-file-name=",
        ] {
            assert!(
                inline_arguments(&request(name).arguments).is_err(),
                "{name}"
            );
        }
        assert!(inline_arguments(
            &inline_request(&[
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--source-file-name=../../src/convert.ts",
                "--out-file=dist/convert?other.js",
                "srcs/convert.ts",
            ])
            .arguments
        )
        .is_err());
        for arguments in [
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--out-file=dist/x.js",
                "srcs/x.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=false",
                "--source-file-name=srcs/x.ts",
                "--out-file=dist/x.js",
                "srcs/x.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--source-maps=false",
                "--source-file-name=srcs/x.ts",
                "--out-file=dist/x.js",
                "srcs/x.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--source-file-name=srcs/x.ts",
                "--source-file-name=srcs/x.ts",
                "--out-file=dist/x.js",
                "srcs/x.ts",
            ],
            vec![
                "compile",
                "--config-file=config.json",
                "--source-maps=true",
                "--source-file-name=srcs/x.ts",
                "--out-file=dist/x.js",
                "srcs/x.js",
            ],
        ] {
            assert!(inline_arguments(&inline_request(&arguments).arguments).is_err());
        }
    }

    #[test]
    fn resolves_only_physical_private_inputs() {
        let (_dir, paths) = fixture();
        let file = paths.inputs.join("srcs/main.ts");
        fs::write(&file, b"export const n = 1;").unwrap();
        assert_eq!(paths.input("srcs/main.ts").unwrap(), file);
        for invalid in [
            "/tmp/main.ts",
            "../main.ts",
            "srcs/../srcs/main.ts",
            "srcs//main.ts",
        ] {
            assert!(paths.input(invalid).is_err());
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&file, paths.inputs.join("srcs/alias.ts")).unwrap();
            assert!(paths.input("srcs/alias.ts").is_err());
        }
    }

    #[test]
    fn jsonc_adapter_preserves_strings_and_rejects_invalid_json() {
        let value = parse_jsonc_value(
            "\u{feff}{/* comment */\"path\":\"http://x/*y*/\\\"z\",\"list\":[1,],}",
        )
        .unwrap();
        assert_eq!(value["path"], "http://x/*y*/\"z");
        assert_eq!(value["list"], serde_json::json!([1]));
        for invalid in ["{/*", "{name: 1}", "{\"a\": 1/*x*/2}", "{\"a\": ,}"] {
            assert!(parse_jsonc_value(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn rejects_path_sensitive_and_sidecar_producing_configs() {
        let (_dir, paths) = fixture();
        let file = paths.inputs.join("config.json");
        fs::write(&file, r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#).unwrap();
        assert!(!validate_inline_config(&file, false).unwrap());
        fs::write(
            &file,
            "\u{feff}[// a stock SWC config array\n{\"jsc\": {\"target\": \"es2020\",},},]",
        )
        .unwrap();
        assert!(!validate_inline_config(&file, false).unwrap());
        for config in [
            r#"{"sourceMaps":true}"#,
            r#"{"jsc":{"experimental":{"emitIsolatedDts":true}}}"#,
            r#"{"jsc":{"experimental":{"plugins":[["plugin",{}]]}}}"#,
            r#"{"jsc":{"baseUrl":"."}}"#,
            r#"{"jsc":{"paths":{"*": ["src/*"]}}}"#,
            r#"{"jsc":{"parser":{"syntax":"typescript","tsx":true},"transform":{"react":{"development":true}}}}"#,
            r#"{"inputSourceMap":"input.js.map"}"#,
            r#"{"env":{"targets":{"node":"18"}}}"#,
            r#"{"test":"srcs/main.ts"}"#,
            r#"{"module":{"type":"commonjs","resolveFully":true}}"#,
            r#"[{"jsc":{"baseUrl":"."}}]"#,
        ] {
            fs::write(&file, config).unwrap();
            assert!(validate_inline_config(&file, false).unwrap(), "{config}");
        }
        for invalid in [
            r#"{"jsc":,}"#,
            r#"{"sourceMaps":true,"jsc":{"target":"not-an-ecma-version"}}"#,
            r#"{"jsc":{"paths":true}}"#,
        ] {
            fs::write(&file, invalid).unwrap();
            assert!(validate_inline_config(&file, false).is_err(), "{invalid}");
        }
    }

    #[test]
    fn generated_map_config_is_only_supported_for_map_requests() {
        let (_dir, paths) = fixture();
        let file = paths.inputs.join("config.json");
        fs::write(
            &file,
            r#"{"sourceMaps":true,"module":{"type":"es6","strictMode":true,"noInterop":false},"jsc":{"parser":{"syntax":"typescript","tsx":true}}}"#,
        )
        .unwrap();
        assert!(!validate_inline_config(&file, true).unwrap());
        assert!(validate_inline_config(&file, false).unwrap());
        for config in [
            r#"{"sourceMaps":"inline"}"#,
            r#"{"sourceMaps":false}"#,
            r#"{"sourceMaps":true,"module":{"type":"es6","strictMode":false,"noInterop":false}}"#,
            r#"{"sourceMaps":true,"module":{"type":"commonjs","strictMode":true,"noInterop":false}}"#,
            r#"{"sourceMaps":true,"jsc":{"experimental":{"plugins":[]}}}"#,
            r#"{"sourceMaps":true,"inputSourceMap":"input.js.map"}"#,
        ] {
            fs::write(&file, config).unwrap();
            assert!(validate_inline_config(&file, true).unwrap(), "{config}");
        }
    }

    #[test]
    fn react_development_config_signals_typed_fallback_before_compiling() {
        let (_dir, paths) = fixture();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            "export const View = () => <main />;",
        )
        .unwrap();
        let config = paths.inputs.join("config.json");
        fs::write(
            &config,
            r#"{"jsc":{"parser":{"syntax":"typescript","tsx":true},"transform":{"react":{"development":true}}}}"#,
        )
        .unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);
        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response, [8, 8, 125, 18, 0, 24, 7, 48, 1]);
        assert!(!paths.out.join("inline.js").exists());

        fs::write(
            &config,
            r#"{"jsc":{"parser":{"syntax":"typescript","tsx":true},"transform":{"react":{"development":false}}}}"#,
        )
        .unwrap();
        assert!(!validate_inline_config(&config, false).unwrap());

        fs::write(
            &config,
            r#"{"jsc":{"transform":{"react":{"development":"yes"}}}}"#,
        )
        .unwrap();
        response.clear();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response_exit_code(&response), 1);
        assert_eq!(response_field_tags(&response), [1, 2, 3]);
    }

    #[test]
    fn reads_at_most_one_mib() {
        let (_dir, paths) = fixture();
        let output = paths.out.join("inline.js");
        fs::write(&output, []).unwrap();
        assert_eq!(
            inline_bytes(read_inline_output(&output).unwrap()),
            Vec::<u8>::new()
        );
        fs::write(&output, vec![b'x'; MAX_INLINE_OUTPUT]).unwrap();
        assert_eq!(
            inline_bytes(read_inline_output(&output).unwrap()).len(),
            MAX_INLINE_OUTPUT
        );
        fs::write(&output, vec![b'x'; MAX_INLINE_OUTPUT + 1]).unwrap();
        assert_eq!(
            read_inline_output(&output).unwrap(),
            InlineOutcome::Fallback(ClonePrivateFallbackReason::OutputTooLarge),
        );
        #[cfg(unix)]
        {
            fs::remove_file(&output).unwrap();
            fs::write(
                paths.inputs.join("srcs/main.ts"),
                vec![b'x'; MAX_INLINE_OUTPUT + 1],
            )
            .unwrap();
            std::os::unix::fs::symlink(paths.inputs.join("srcs/main.ts"), &output).unwrap();
            assert!(read_inline_output(&output).is_err());
        }
    }

    #[test]
    fn map_pair_enforces_combined_size_and_physical_files() {
        let (_dir, paths) = fixture();
        let output = paths.out.join("inline.js");
        let map = paths.out.join("inline.js.map");
        let suffix = "\n//# sourceMappingURL=inline.js.map";
        fs::write(&output, format!("let x = 1;{suffix}")).unwrap();
        fs::write(&map, vec![b'm'; MAX_INLINE_OUTPUT - 10]).unwrap();
        assert_eq!(
            read_inline_pair(&output).unwrap(),
            InlineOutcome::Fallback(ClonePrivateFallbackReason::OutputTooLarge)
        );
        fs::write(&map, b"map").unwrap();
        match read_inline_pair(&output).unwrap() {
            InlineOutcome::Output { js, source_map } => {
                assert_eq!(js, b"let x = 1;\n//# sourceMappingURL=inline.js.map");
                assert_eq!(source_map.as_deref(), Some(&b"map"[..]));
            }
            other => panic!("unexpected result: {other:?}"),
        }
        fs::write(&output, "let x = 1;").unwrap();
        assert!(read_inline_pair(&output).is_err());
        #[cfg(unix)]
        {
            fs::remove_file(&map).unwrap();
            std::os::unix::fs::symlink(paths.inputs.join("srcs/main.ts"), &map).unwrap();
            assert!(read_inline_pair(&output).is_err());
        }
    }

    #[test]
    fn oversized_compiled_map_pair_signals_fallback() {
        let (_dir, paths) = fixture();
        fs::write(paths.inputs.join("config.json"), r#"{"sourceMaps":true}"#).unwrap();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            format!(
                "export const data = \"{}\";",
                "x".repeat(MAX_INLINE_OUTPUT / 2)
            ),
        )
        .unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=true",
            "--source-file-name=../../srcs/main.ts",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);
        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response, [8, 8, 125, 18, 0, 24, 7, 48, 2]);
        assert!(!paths.out.join("result.js").exists());
        assert!(!paths.out.join("result.js.map").exists());
    }

    #[test]
    fn inline_map_pair_matches_same_cli_out_file() {
        let (dir, paths) = fixture();
        let source = paths.inputs.join("srcs/convert.tsx");
        let config = paths.inputs.join("config.json");
        fs::write(&source, "export const view = <main>hi</main>;").unwrap();
        fs::write(
            &config,
            r#"{"sourceMaps":true,"module":{"type":"es6","strictMode":true,"noInterop":false},"jsc":{"parser":{"syntax":"typescript","tsx":true}}}"#,
        )
        .unwrap();
        let logical = "../../src/conversion/convert.tsx";
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=true",
            "--source-file-name=../../src/conversion/convert.tsx",
            "--out-file=dist/convert.js",
            "srcs/convert.tsx",
        ]);
        let (js, map) = match execute_inline(&request, &paths).unwrap() {
            InlineOutcome::Output {
                js,
                source_map: Some(map),
            } => (js, map),
            other => panic!("unexpected inline result: {other:?}"),
        };
        let reference = dir.path().join("dist/convert.js");
        execute(&Request {
            arguments: vec![
                "compile".into(),
                format!("--config-file={}", config.display()),
                "--source-maps=true".into(),
                format!("--source-file-name={logical}"),
                format!("--out-file={}", reference.display()),
                source.to_string_lossy().into_owned(),
            ],
            id: 7,
            cancelled: false,
        })
        .unwrap();
        assert_eq!(js, fs::read(&reference).unwrap());
        assert_eq!(map, fs::read(reference.with_extension("js.map")).unwrap());
        assert!(String::from_utf8_lossy(&js).ends_with("//# sourceMappingURL=convert.js.map"));
        let parsed: serde_json::Value = serde_json::from_slice(&map).unwrap();
        assert_eq!(parsed["sources"], serde_json::json!([logical]));
        assert!(!paths.out.join("convert.js").exists());
        assert!(!paths.out.join("convert.js.map").exists());

        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response_exit_code(&response), 0);
        assert_eq!(response_field_tags(&response), [1, 2, 3, 5, 7]);
    }

    #[test]
    fn map_pair_rejects_unexpected_private_output() {
        let (_dir, paths) = fixture();
        fs::write(paths.inputs.join("srcs/main.ts"), "export const x = 1;").unwrap();
        fs::write(paths.inputs.join("config.json"), r#"{"sourceMaps":true}"#).unwrap();
        fs::write(paths.out.join("unexpected.js"), "extra").unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=true",
            "--source-file-name=../../srcs/main.ts",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);
        assert!(execute_inline(&request, &paths).is_err());
        assert!(!paths.out.join("result.js").exists());
        assert!(!paths.out.join("result.js.map").exists());
    }

    #[test]
    fn unsupported_config_signals_fallback_but_invalid_config_and_paths_do_not() {
        let (_dir, paths) = fixture();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            "export const x: number = 1;",
        )
        .unwrap();
        let config = paths.inputs.join("config.json");
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);

        fs::write(
            &config,
            "\u{feff}{// valid JSONC\n\"jsc\":{\"baseUrl\":\".\",},}",
        )
        .unwrap();
        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response, [8, 8, 125, 18, 0, 24, 7, 48, 1]);
        assert!(!paths.out.join("inline.js").exists());

        for invalid in [r#"{"jsc":,}"#, r#"{"jsc":{"baseUrl":true}}"#] {
            fs::write(&config, invalid).unwrap();
            response.clear();
            write_inline_response(&mut response, &request, &paths).unwrap();
            assert_eq!(response_exit_code(&response), 1);
            assert_eq!(response_field_tags(&response), [1, 2, 3]);
        }

        fs::write(&config, "{}").unwrap();
        response.clear();
        let unsafe_request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=../result.js",
            "srcs/main.ts",
        ]);
        write_inline_response(&mut response, &unsafe_request, &paths).unwrap();
        assert_eq!(response_exit_code(&response), 1);
        assert_eq!(response_field_tags(&response), [1, 2, 3]);
    }

    #[test]
    fn compiler_error_and_symlink_input_remain_ordinary_failures() {
        let (_dir, paths) = fixture();
        fs::write(
            paths.inputs.join("config.json"),
            r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#,
        )
        .unwrap();
        let source = paths.inputs.join("srcs/main.ts");
        fs::write(&source, "export const broken: = ;").unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);
        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(response_field_tags(&response), [1, 2, 3]);
        assert_eq!(response_exit_code(&response), 1);

        #[cfg(unix)]
        {
            fs::remove_file(&source).unwrap();
            std::os::unix::fs::symlink(paths.inputs.join("config.json"), &source).unwrap();
            response.clear();
            write_inline_response(&mut response, &request, &paths).unwrap();
            assert_eq!(response_field_tags(&response), [1, 2, 3]);
            assert_eq!(response_exit_code(&response), 1);
        }
    }

    #[test]
    fn oversized_compiled_js_signals_fallback_not_inline_output() {
        let (_dir, paths) = fixture();
        fs::write(paths.inputs.join("config.json"), "{}").unwrap();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            format!("export const data = \"{}\";", "x".repeat(MAX_INLINE_OUTPUT)),
        )
        .unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);
        let mut response = Vec::new();
        write_inline_response(&mut response, &request, &paths).unwrap();
        assert_eq!(
            response.get(..9),
            Some(&[8, 8, 125, 18, 0, 24, 7, 48, 2][..])
        );
        assert_eq!(response.len(), 9);
        assert!(!paths.out.join("inline.js").exists());
    }

    #[test]
    fn compiles_one_declared_source_to_inline_bytes() {
        let (_dir, paths) = fixture();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            b"export const answer: number = 42;",
        )
        .unwrap();
        fs::write(
            paths.inputs.join("config.json"),
            r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#,
        )
        .unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=native_worker_private_probe/srcs/main.js",
            "srcs/main.ts",
        ]);
        let code = inline_bytes(execute_inline(&request, &paths).unwrap());
        assert!(String::from_utf8(code).unwrap().contains("answer = 42"));
        assert!(!paths.out.join("inline.js").exists());
        assert!(!paths.out.join("inline.js.map").exists());
        assert!(!paths.out.join("inline.d.ts").exists());
    }

    #[test]
    fn compiles_target_and_module_type_with_swc_config_parser() {
        let (_dir, paths) = fixture();
        fs::write(
            paths.inputs.join("srcs/main.ts"),
            "export const answer: number = 42;",
        )
        .unwrap();
        fs::write(
            paths.inputs.join("config.json"),
            r#"{"jsc":{"parser":{"syntax":"typescript"},"target":"es5"},"module":{"type":"commonjs"}}"#,
        )
        .unwrap();
        let code = inline_bytes(
            execute_inline(
                &inline_request(&[
                    "compile",
                    "--config-file=config.json",
                    "--source-maps=false",
                    "--out-file=result.js",
                    "srcs/main.ts",
                ]),
                &paths,
            )
            .unwrap(),
        );
        let code = String::from_utf8(code).unwrap();
        assert!(
            code.contains("Object.defineProperty(exports, \"answer\""),
            "{code}"
        );
        assert!(code.contains("var answer = 42"), "{code}");
        assert!(!code.contains("export const"), "{code}");
        assert!(!paths.out.join("inline.js").exists());
    }

    #[test]
    fn rejects_invalid_swc_config_and_unexpected_output() {
        let (_dir, paths) = fixture();
        fs::write(paths.inputs.join("srcs/main.ts"), "export const x = 1;").unwrap();
        let config = paths.inputs.join("config.json");
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);

        fs::write(&config, r#"{"jsc":{"target":"not-an-ecma-version"}}"#).unwrap();
        assert!(execute_inline(&request, &paths).is_err());
        assert!(!paths.out.join("inline.js").exists());

        fs::write(&config, r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#).unwrap();
        fs::write(paths.out.join("unexpected.js.map"), "sidecar").unwrap();
        assert!(execute_inline(&request, &paths).is_err());
        assert!(!paths.out.join("inline.js").exists());
    }

    #[test]
    fn successive_inline_requests_use_changed_source() {
        let (_dir, paths) = fixture();
        let source = paths.inputs.join("srcs/main.ts");
        fs::write(
            paths.inputs.join("config.json"),
            r#"{"jsc":{"parser":{"syntax":"typescript"}}}"#,
        )
        .unwrap();
        let request = inline_request(&[
            "compile",
            "--config-file=config.json",
            "--source-maps=false",
            "--out-file=result.js",
            "srcs/main.ts",
        ]);

        fs::write(&source, "export const answer: number = 42;").unwrap();
        let first = inline_bytes(execute_inline(&request, &paths).unwrap());
        assert!(String::from_utf8_lossy(&first).contains("answer = 42"));

        fs::write(&source, "export const answer: number = 84;").unwrap();
        let second = inline_bytes(execute_inline(&request, &paths).unwrap());
        assert!(String::from_utf8_lossy(&second).contains("answer = 84"));
        assert_ne!(first, second);
        assert!(!paths.out.join("inline.js").exists());
    }
}
