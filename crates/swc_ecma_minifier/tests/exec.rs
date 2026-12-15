#![deny(warnings)]

//! Execution tests for the minifier.
//!
//! Each fixture is a directory in `tests/exec`. A fixture directory contains
//! these files:
//!
//! - `input.js`: The program to minify. It prints its result with
//!   `console.log`.
//! - `expected.stdout`: The stdout of `input.js` in Node.js, for tools that do
//!   not run `input.js` themselves. `UPDATE=1` rewrites it from the stdout of
//!   `input.js`. The test compares the stdout of each minified program with the
//!   stdout of `input.js` in the same Node.js, not with this file, because some
//!   output (for example `console.log` of a `Proxy`) is different in other
//!   Node.js versions.
//! - `config.json` (optional): The compressor options, in the Terser format.
//! - `mangle.json` (optional): The mangler options.
//! - `skip-mangle` (optional): An empty marker file. See below.
//! - `README.md` (optional): A description of the fixture.
//!
//! The files select the minification runs:
//!
//! - If `mangle.json` exists, the test runs the minifier one time, with the
//!   compressor options of `config.json` (if it exists) and the mangler options
//!   of `mangle.json`.
//! - Otherwise, `config.json` must exist. The test runs the minifier with only
//!   the compressor. Then, unless `skip-mangle` exists, the test also runs the
//!   minifier with only the mangler, with `toplevel` and `keep_fnames` enabled.
//!
//! Fixture directories whose names start with `.` are ignored.

extern crate swc_malloc;

use std::{
    fs::{read_to_string, write},
    path::{Path, PathBuf},
};

use ansi_term::Color;
use anyhow::Error;
use serde::Deserialize;
use swc_common::{
    comments::SingleThreadedComments,
    errors::{Handler, HANDLER},
    sync::Lrc,
    FileName, Mark, SourceMap,
};
use swc_ecma_ast::Program;
use swc_ecma_codegen::{
    text_writer::{omit_trailing_semi, JsWriter, WriteJs},
    Emitter,
};
use swc_ecma_minifier::{
    optimize,
    option::{
        terser::TerserCompressorOptions, CompressOptions, ExtraOptions, MangleOptions,
        MinifyOptions,
    },
};
use swc_ecma_parser::{parse_file_as_module, EsSyntax, Syntax};
use swc_ecma_testing::{exec_node_js, JsExecOptions};
use swc_ecma_transforms_base::{fixer::fixer, hygiene::hygiene, resolver};
use swc_ecma_visit::VisitMutWith;
use testing::DebugUsingDisplay;
use tracing::{info, span, warn, Level};

#[derive(Debug, Clone, Deserialize)]
struct TestOptions {
    #[serde(default)]
    defaults: bool,
}

fn parse_compressor_config(cm: Lrc<SourceMap>, s: &str) -> (bool, CompressOptions) {
    let opts: TestOptions =
        serde_json::from_str(s).expect("failed to deserialize value into a compressor config");
    let mut c: TerserCompressorOptions =
        serde_json::from_str(s).expect("failed to deserialize value into a compressor config");

    c.defaults = opts.defaults;

    (c.module, c.into_config(cm))
}

fn stdout_of(code: &str) -> Result<String, Error> {
    let stdout = exec_node_js(
        code,
        JsExecOptions {
            cache: true,
            module: false,
            ..Default::default()
        },
    )?;

    info!("Stdout: {}", stdout);

    Ok(stdout)
}

fn print<N: swc_ecma_codegen::Node>(
    cm: Lrc<SourceMap>,
    nodes: &[N],
    minify: bool,
    skip_semi: bool,
) -> String {
    let mut buf = Vec::new();

    {
        let mut wr: Box<dyn WriteJs> = Box::new(JsWriter::new(cm.clone(), "\n", &mut buf, None));
        if minify || skip_semi {
            wr = Box::new(omit_trailing_semi(wr));
        }

        let mut emitter = Emitter {
            cfg: swc_ecma_codegen::Config::default().with_minify(minify),
            cm,
            comments: None,
            wr,
        };

        for n in nodes {
            n.emit_with(&mut emitter).unwrap();
        }
    }

    String::from_utf8(buf).unwrap()
}

fn run(
    cm: Lrc<SourceMap>,
    handler: &Handler,
    input: &str,
    config: Option<&str>,
    mangle: Option<MangleOptions>,
) -> Option<Program> {
    let compress_config = config.map(|config| parse_compressor_config(cm.clone(), config).1);

    let fm = cm.new_source_file(FileName::Anon.into(), input.to_string());
    let comments = SingleThreadedComments::default();

    eprintln!("---- {} -----\n{}", Color::Green.paint("Input"), fm.src);

    let unresolved_mark = Mark::new();
    let top_level_mark = Mark::new();

    let program = parse_file_as_module(
        &fm,
        Syntax::Es(EsSyntax {
            jsx: true,
            ..Default::default()
        }),
        Default::default(),
        Some(&comments),
        &mut Vec::new(),
    )
    .map_err(|err| {
        err.into_diagnostic(handler).emit();
    })
    .map(Program::Module)
    .map(|module| module.apply(&mut resolver(unresolved_mark, top_level_mark, false)));

    // Ignore parser errors.
    //
    // This is typically related to strict mode caused by module context.
    let program = match program {
        Ok(v) => v,
        _ => return None,
    };

    let run_hygiene = mangle.is_none();

    let mut output = optimize(
        program,
        cm,
        Some(&comments),
        None,
        &MinifyOptions {
            compress: compress_config,
            mangle,
            ..Default::default()
        },
        &ExtraOptions {
            unresolved_mark,
            top_level_mark,
            mangle_name_cache: None,
        },
    );

    if run_hygiene {
        output.visit_mut_with(&mut hygiene());
    }

    let output = output.apply(&mut fixer(None));

    Some(output)
}

/// One minification of a fixture.
struct ExecRun {
    /// The name of the tracing span of this run.
    name: &'static str,
    /// The compressor options in the Terser format. `None` disables the
    /// compressor.
    compress: Option<String>,
    /// `None` disables the mangler.
    mangle: Option<MangleOptions>,
}

/// Reads a file of a fixture. Returns `None` if the file does not exist.
fn read_optional(path: &Path) -> Option<String> {
    match read_to_string(path) {
        Ok(s) => Some(s),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => panic!("failed to read {}: {err}", path.display()),
    }
}

/// Returns the minification runs that the files of the fixture in `dir`
/// select. The module documentation describes the rules.
fn exec_runs(dir: &Path) -> Vec<ExecRun> {
    let config = read_optional(&dir.join("config.json"));
    let mangle = read_optional(&dir.join("mangle.json")).map(|s| {
        serde_json::from_str::<MangleOptions>(&s).expect("failed to deserialize mangle.json")
    });

    if let Some(mangle) = mangle {
        return vec![ExecRun {
            name: "compress-and-mangle",
            compress: config,
            mangle: Some(mangle),
        }];
    }

    let config =
        config.unwrap_or_else(|| panic!("{} needs `config.json` or `mangle.json`", dir.display()));

    let mut runs = vec![ExecRun {
        name: "compress-only",
        compress: Some(config),
        mangle: None,
    }];

    if !dir.join("skip-mangle").exists() {
        runs.push(ExecRun {
            name: "with-mangle",
            compress: None,
            mangle: Some(MangleOptions {
                keep_fn_names: true,
                top_level: Some(true),
                ..Default::default()
            }),
        });
    }

    runs
}

#[testing::fixture("tests/exec/**/input.js")]
fn exec(input: PathBuf) {
    let dir = input.parent().unwrap();
    let input_src = read_to_string(&input).expect("failed to read input.js");

    // The stdout of `input.js` in this Node.js is the reference. See the module
    // documentation for the reason.
    let expected_output = stdout_of(&input_src).expect("failed to execute input.js");
    let expected_path = dir.join("expected.stdout");
    if std::env::var("UPDATE").is_ok_and(|v| v == "1") {
        write(&expected_path, &expected_output).expect("failed to write expected.stdout");
    }
    let fixture_output = read_to_string(&expected_path)
        .expect("failed to read expected.stdout; run with UPDATE=1 to create it");
    if fixture_output != expected_output {
        warn!(
            "the stdout of input.js does not match expected.stdout in this Node.js version: {}",
            expected_path.display()
        );
    }

    eprintln!(
        "---- {} -----\n{}",
        Color::Green.paint("Expected"),
        expected_output
    );

    for exec_run in exec_runs(dir) {
        if let Some(config) = &exec_run.compress {
            eprintln!("---- {} -----\n{}", Color::Green.paint("Config"), config);
        }
        if let Some(mangle) = &exec_run.mangle {
            eprintln!("---- {} -----\n{:?}", Color::Green.paint("Mangle"), mangle);
        }

        testing::run_test2(false, |cm, handler| {
            HANDLER.set(&handler, || {
                let _tracing = span!(Level::ERROR, "exec", run = exec_run.name).entered();

                let minify = exec_run.mangle.is_some();
                let output = run(
                    cm.clone(),
                    &handler,
                    &input_src,
                    exec_run.compress.as_deref(),
                    exec_run.mangle.clone(),
                );
                let output = output.expect("Parsing in base test should not fail");
                let output = print(cm, &[output], minify, false);

                eprintln!(
                    "---- {} -----\n{}",
                    Color::Green.paint("Optimized code"),
                    output
                );

                let actual_output =
                    stdout_of(&output).expect("failed to execute the optimized code");
                assert_ne!(actual_output, "");

                assert_eq!(
                    DebugUsingDisplay(&actual_output),
                    DebugUsingDisplay(&expected_output),
                    "run: {}",
                    exec_run.name
                );

                Ok(())
            })
        })
        .unwrap();
    }
}
