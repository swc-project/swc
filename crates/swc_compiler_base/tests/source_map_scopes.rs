use rustc_hash::FxHashMap;
use serde_json::Value;
use swc_common::{
    errors::SourceMapper,
    source_map::{
        build_source_map, FileLinesResult, Files, SourceMapGenConfig, SourceMapLookupError,
    },
    sync::Lrc,
    BytePos, FileName, FilePathMapping, Loc, SourceFile, SourceMap, Span, SpanSnippetError,
};
use swc_compiler_base::{
    print,
    source_map_scopes::{collect_additional_names, encode_scopes},
    IdentCollector, PrintArgs, SourceMapsConfig,
};
use swc_ecma_ast::{EsVersion, Program};
use swc_ecma_codegen::{
    text_writer::{JsWriter, ScopeRecord},
    Config as CodegenConfig, Emitter,
};
use swc_ecma_parser::{lexer::Lexer, EsSyntax, Parser, Syntax};
use swc_ecma_visit::{VisitMut, VisitMutWith, VisitWith};

fn parse_program(cm: Lrc<SourceMap>, src: &str) -> Program {
    let fm = cm.new_source_file(FileName::Real("input.js".into()).into(), src.to_owned());
    let lexer = Lexer::new(
        Syntax::Es(EsSyntax::default()),
        EsVersion::Es2022,
        (&*fm).into(),
        None,
    );
    let mut parser = Parser::new_from(lexer);
    Program::Module(parser.parse_module().expect("module should parse"))
}

fn print_map(
    emit_source_map_scopes: bool,
    orig: Option<swc_sourcemap::SourceMap>,
) -> (Value, swc_sourcemap::SourceMap) {
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let program = parse_program(cm.clone(), "function foo(a){let b=a;return b}");

    let mut names = IdentCollector {
        names: FxHashMap::default(),
    };
    program.visit_with(&mut names);

    let output = print(
        cm,
        &program,
        PrintArgs {
            source_file_name: Some("input.js"),
            inline_sources_content: true,
            source_map: SourceMapsConfig::Bool(true),
            source_map_names: &names.names,
            orig,
            emit_source_map_scopes,
            codegen_config: CodegenConfig::default().with_target(EsVersion::Es2022),
            ..Default::default()
        },
    )
    .expect("print should succeed");
    let map_text = output.map.expect("source map should be emitted");
    let map = swc_sourcemap::SourceMap::from_slice(map_text.as_bytes()).expect("valid source map");
    let map_json: Value = serde_json::from_str(&map_text).expect("valid source map json");

    (map_json, map)
}

#[test]
fn emits_scopes_when_enabled() {
    let (map_json, map) = print_map(true, None);
    assert!(map_json.get("scopes").and_then(|v| v.as_str()).is_some());
    assert!(map.get_scopes().is_some());
}

#[test]
fn registers_scope_related_names_when_enabled() {
    let (map_json, _map) = print_map(true, None);
    let names = map_json
        .get("names")
        .and_then(|v| v.as_array())
        .expect("names array should exist")
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>();

    assert!(names.contains(&"module"));
    assert!(names.contains(&"function"));
}

#[test]
fn scopes_round_trip_matches_json_field() {
    let (map_json, map) = print_map(true, None);
    let from_json = map_json
        .get("scopes")
        .and_then(|v| v.as_str())
        .expect("scopes should exist in json");
    let from_map = map
        .get_scopes()
        .expect("scopes should exist in decoded map");
    assert_eq!(from_json, from_map);
}

#[test]
fn skips_scopes_when_disabled() {
    let (map_json, map) = print_map(false, None);
    assert!(map_json.get("scopes").is_none());
    assert!(map.get_scopes().is_none());
}

#[test]
fn skips_scopes_when_composing_from_orig() {
    let orig = swc_sourcemap::SourceMap::from_slice(
        br#"{
            "version": 3,
            "sources": ["input.js"],
            "names": [],
            "mappings": "AAAA"
        }"#,
    )
    .expect("valid input source map");

    let (map_json, map) = print_map(true, Some(orig));
    assert!(map_json.get("scopes").is_none());
    assert!(map.get_scopes().is_none());
}

/// AST positions in [`custom_mapper_resolves_virtual_positions`] are shifted by
/// this offset. The custom mapper maps them back with `map_raw_pos`.
const VIRTUAL_OFFSET: u32 = 1 << 20;

struct ShiftSpans;

impl VisitMut for ShiftSpans {
    fn visit_mut_span(&mut self, span: &mut Span) {
        if !span.is_dummy() {
            *span = Span::new(
                span.lo + BytePos(VIRTUAL_OFFSET),
                span.hi + BytePos(VIRTUAL_OFFSET),
            );
        }
    }
}

/// A [`SourceMapper`] (and [`Files`]) that is not [`SourceMap`]: the AST
/// stores virtual positions, which `map_raw_pos` maps back to real positions
/// in `inner`.
struct VirtualPositions {
    inner: Lrc<SourceMap>,
}

impl VirtualPositions {
    fn unmap(raw_pos: BytePos) -> BytePos {
        if raw_pos.0 >= VIRTUAL_OFFSET {
            raw_pos - BytePos(VIRTUAL_OFFSET)
        } else {
            raw_pos
        }
    }
}

impl SourceMapper for VirtualPositions {
    fn lookup_char_pos(&self, pos: BytePos) -> Loc {
        self.inner.lookup_char_pos(pos)
    }

    fn span_to_lines(&self, sp: Span) -> FileLinesResult {
        self.inner.span_to_lines(sp)
    }

    fn span_to_string(&self, sp: Span) -> String {
        self.inner.span_to_string(sp)
    }

    fn span_to_filename(&self, sp: Span) -> Lrc<FileName> {
        self.inner.span_to_filename(sp)
    }

    fn merge_spans(&self, sp_lhs: Span, sp_rhs: Span) -> Option<Span> {
        self.inner.merge_spans(sp_lhs, sp_rhs)
    }

    fn call_span_if_macro(&self, sp: Span) -> Span {
        sp
    }

    fn doctest_offset_line(&self, line: usize) -> usize {
        line
    }

    fn span_to_snippet(&self, sp: Span) -> Result<String, Box<SpanSnippetError>> {
        self.inner.span_to_snippet(sp)
    }

    fn map_raw_pos(&self, raw_pos: BytePos) -> BytePos {
        Self::unmap(raw_pos)
    }
}

impl Files for VirtualPositions {
    fn map_raw_pos(&self, raw_pos: BytePos) -> BytePos {
        Self::unmap(raw_pos)
    }

    fn is_in_file(&self, f: &Lrc<SourceFile>, raw_pos: BytePos) -> bool {
        let pos = Self::unmap(raw_pos);
        f.start_pos <= pos && pos < f.end_pos
    }

    fn try_lookup_source_file(
        &self,
        raw_pos: BytePos,
    ) -> Result<Option<Lrc<SourceFile>>, SourceMapLookupError> {
        self.inner.try_lookup_source_file(Self::unmap(raw_pos))
    }
}

struct ScopesMapConfig {
    additional_names: Vec<String>,
}

impl SourceMapGenConfig for ScopesMapConfig {
    fn file_name_to_source(&self, f: &FileName) -> String {
        f.to_string()
    }

    fn for_each_additional_name(&self, op: &mut dyn FnMut(&str)) {
        for name in &self.additional_names {
            op(name);
        }
    }
}

/// Emits `program` with scope records and encodes the scopes through the
/// public API only, resolving positions with `mapper`. Returns the encoded
/// `scopes` and the `names` of the built source map.
fn encode_with_public_api<M>(
    cm: Lrc<SourceMap>,
    mapper: &M,
    program: &Program,
) -> (String, Vec<String>)
where
    M: SourceMapper + Files,
{
    let mut code = vec![];
    let mut mappings = vec![];
    let mut scopes: Vec<ScopeRecord> = vec![];
    {
        let writer = JsWriter::new_with_scopes(
            cm.clone(),
            "\n",
            &mut code,
            Some(&mut mappings),
            Some(&mut scopes),
        );
        let mut emitter = Emitter {
            cfg: CodegenConfig::default().with_target(EsVersion::Es2022),
            cm: cm.clone(),
            comments: None,
            wr: writer,
        };
        emitter.emit_program(program).expect("program should emit");
    }
    assert!(!scopes.is_empty(), "codegen should record scopes");

    let config = ScopesMapConfig {
        additional_names: collect_additional_names(&scopes),
    };
    let map = build_source_map(mapper, &mappings, None, &config);
    assert!(
        map.get_source_count() > 0,
        "mappings should resolve to a source"
    );

    let scopes = encode_scopes(&scopes, mapper, &map, |file_name| file_name.to_string())
        .expect("scopes should encode");
    let names = map.names().map(|name| name.to_string()).collect();
    (scopes, names)
}

/// A decoded original scope (ECMA-426 scopes proposal): kind, name, start,
/// end and variables.
#[derive(Debug, PartialEq)]
struct DecodedOriginalScope {
    kind: Option<String>,
    name: Option<String>,
    start: (u64, u64),
    end: (u64, u64),
    variables: Vec<String>,
}

fn decode_vlqs(item: &str) -> Vec<u64> {
    const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = vec![];
    let mut value = 0u64;
    let mut shift = 0;
    for byte in item.bytes() {
        let digit = BASE64
            .iter()
            .position(|b| *b == byte)
            .expect("valid base64 digit") as u64;
        value |= (digit & 0b1_1111) << shift;
        if digit & 0b10_0000 == 0 {
            values.push(value);
            value = 0;
            shift = 0;
        } else {
            shift += 5;
        }
    }
    values
}

fn signed(value: u64) -> i64 {
    let magnitude = (value >> 1) as i64;
    if value & 1 == 1 {
        -magnitude
    } else {
        magnitude
    }
}

/// Decodes the original scope items (`B` start, `C` end, `D` variables) of a
/// single-source `scopes` value, stopping at the first generated range.
fn decode_original_scopes(scopes: &str, names: &[String]) -> Vec<DecodedOriginalScope> {
    let mut done = vec![];
    let mut open: Vec<DecodedOriginalScope> = vec![];
    let (mut line, mut column) = (0u64, 0u64);
    let (mut name, mut kind, mut variable) = (0i64, 0i64, 0i64);
    let name_at = |idx: i64| names[usize::try_from(idx).expect("name index")].clone();

    for item in scopes.split(',') {
        let values = decode_vlqs(item);
        match values.first() {
            Some(1) => {
                let flags = values[1];
                let line_delta = values[2];
                line += line_delta;
                column = if line_delta == 0 {
                    column + values[3]
                } else {
                    values[3]
                };
                let mut rest = values[4..].iter();
                let scope_name = (flags & 0x1 != 0).then(|| {
                    name += signed(*rest.next().expect("name"));
                    name_at(name)
                });
                let scope_kind = (flags & 0x2 != 0).then(|| {
                    kind += signed(*rest.next().expect("kind"));
                    name_at(kind)
                });
                open.push(DecodedOriginalScope {
                    kind: scope_kind,
                    name: scope_name,
                    start: (line, column),
                    end: (0, 0),
                    variables: vec![],
                });
            }
            Some(3) => {
                let scope = open.last_mut().expect("variables inside a scope");
                for value in &values[1..] {
                    variable += signed(*value);
                    scope.variables.push(name_at(variable));
                }
            }
            Some(2) => {
                let line_delta = values[1];
                line += line_delta;
                column = if line_delta == 0 {
                    column + values[2]
                } else {
                    values[2]
                };
                let mut scope = open.pop().expect("end of an open scope");
                scope.end = (line, column);
                done.push(scope);
            }
            Some(4) => break,
            _ => {}
        }
    }
    assert!(open.is_empty(), "all original scopes should be closed");
    done
}

#[test]
fn custom_mapper_resolves_virtual_positions() {
    let src = "function foo(a) {\n    let b = a;\n    return b;\n}\n";

    // Reference: positions stored as-is, resolved with `SourceMap`.
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let program = parse_program(cm.clone(), src);
    let expected = encode_with_public_api(cm.clone(), &*cm, &program);

    // Virtual positions in the AST, resolved by a custom mapper.
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let mut program = parse_program(cm.clone(), src);
    program.visit_mut_with(&mut ShiftSpans);
    let mapper = VirtualPositions { inner: cm.clone() };
    let actual = encode_with_public_api(cm.clone(), &mapper, &program);

    assert_eq!(actual, expected);

    let (scopes, names) = actual;
    let decoded = decode_original_scopes(&scopes, &names);

    let foo = decoded
        .iter()
        .find(|scope| scope.name.as_deref() == Some("foo"))
        .expect("original scope of `foo`");
    assert_eq!(foo.kind.as_deref(), Some("function"));
    assert_eq!(foo.start, (0, 0));
    assert_eq!(foo.end, (3, 1));
    assert!(foo.variables.contains(&"a".to_string()));
    assert!(decoded
        .iter()
        .any(|scope| scope.variables.contains(&"b".to_string())));
    assert!(decoded
        .iter()
        .any(|scope| scope.variables.contains(&"foo".to_string())));
}
