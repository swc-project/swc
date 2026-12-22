use rustc_hash::FxHashMap;
use serde_json::Value;
use swc_common::{
    errors::SourceMapper,
    source_map::{
        build_source_map, FileLinesResult, Files, SourceMapGenConfig, SourceMapLookupError,
    },
    sync::Lrc,
    BytePos, FileName, FilePathMapping, Globals, Loc, SourceFile, SourceMap, Span,
    SpanSnippetError, DUMMY_SP, GLOBALS,
};
use swc_compiler_base::{
    print,
    source_map_scopes::{collect_additional_names, encode_scopes},
    IdentCollector, PrintArgs, SourceMapsConfig,
};
use swc_ecma_ast::{
    BindingIdent, Decl, EsVersion, Ident, Lit, Module, ModuleItem, Number, Pat, Program,
    SourceMapperExt, Stmt, VarDecl, VarDeclKind, VarDeclarator,
};
use swc_ecma_codegen::{
    text_writer::{JsWriter, ScopeRecord},
    Config as CodegenConfig, Emitter,
};
use swc_ecma_parser::{lexer::Lexer, EsSyntax, Parser, Syntax};
use swc_ecma_visit::{VisitMut, VisitMutWith, VisitWith};

fn parse_program(cm: Lrc<SourceMap>, src: &str) -> Program {
    parse_named_program(cm, "input.js", src)
}

fn parse_named_program(cm: Lrc<SourceMap>, name: &str, src: &str) -> Program {
    let fm = cm.new_source_file(FileName::Real(name.into()).into(), src.to_owned());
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
    print_program_map(
        "function foo(a){let b=a;return b}",
        emit_source_map_scopes,
        orig,
        |_| {},
    )
}

fn print_program_map(
    src: &str,
    emit_source_map_scopes: bool,
    orig: Option<swc_sourcemap::SourceMap>,
    transform: impl FnOnce(&mut Program),
) -> (Value, swc_sourcemap::SourceMap) {
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let mut program = parse_program(cm.clone(), src);
    transform(&mut program);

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

/// Size of the virtual position range of one file in [`VirtualPositions`].
/// The AST of file `i` stores `(i + 1) * VIRTUAL_OFFSET + local_pos`.
const VIRTUAL_OFFSET: u32 = 1 << 20;

/// Adds `self.0` to every non-dummy span.
struct ShiftSpans(u32);

impl VisitMut for ShiftSpans {
    fn visit_mut_span(&mut self, span: &mut Span) {
        if !span.is_dummy() {
            *span = Span::new(span.lo + BytePos(self.0), span.hi + BytePos(self.0));
        }
    }
}

/// A [`SourceMapper`] (and [`Files`]) that is not [`SourceMap`].
///
/// Each file has its own [`SourceMap`], so the local positions of different
/// files overlap. The AST stores virtual positions that also encode the file
/// (see [`VIRTUAL_OFFSET`]), as bundlers such as Turbopack do with scope
/// hoisting. `map_raw_pos` returns only the local position, so the file must be
/// resolved from the raw position.
struct VirtualPositions {
    files: Vec<Lrc<SourceMap>>,
}

impl VirtualPositions {
    /// Returns the source map of the file of `raw_pos` and the local position
    /// in it, or `None` if `raw_pos` is not a virtual position.
    fn resolve(&self, raw_pos: BytePos) -> Option<(&SourceMap, BytePos)> {
        let file_idx = (raw_pos.0 / VIRTUAL_OFFSET).checked_sub(1)?;
        let cm = self.files.get(file_idx as usize)?;
        Some((cm, BytePos(raw_pos.0 % VIRTUAL_OFFSET)))
    }

    fn resolve_span(&self, sp: Span) -> (&SourceMap, Span) {
        let (cm, lo) = self.resolve(sp.lo).expect("virtual position");
        let (_, hi) = self.resolve(sp.hi).expect("virtual position");
        (cm, Span::new(lo, hi))
    }
}

impl SourceMapper for VirtualPositions {
    fn lookup_char_pos(&self, pos: BytePos) -> Loc {
        let (cm, pos) = self.resolve(pos).expect("virtual position");
        cm.lookup_char_pos(pos)
    }

    fn span_to_lines(&self, sp: Span) -> FileLinesResult {
        let (cm, sp) = self.resolve_span(sp);
        cm.span_to_lines(sp)
    }

    fn span_to_string(&self, sp: Span) -> String {
        let (cm, sp) = self.resolve_span(sp);
        cm.span_to_string(sp)
    }

    fn span_to_filename(&self, sp: Span) -> Lrc<FileName> {
        let (cm, sp) = self.resolve_span(sp);
        cm.span_to_filename(sp)
    }

    fn merge_spans(&self, _sp_lhs: Span, _sp_rhs: Span) -> Option<Span> {
        unimplemented!("not used by the codegen or the scopes encoder")
    }

    fn call_span_if_macro(&self, sp: Span) -> Span {
        sp
    }

    fn doctest_offset_line(&self, line: usize) -> usize {
        line
    }

    fn span_to_snippet(&self, sp: Span) -> Result<String, Box<SpanSnippetError>> {
        let (cm, sp) = self.resolve_span(sp);
        cm.span_to_snippet(sp)
    }

    fn map_raw_pos(&self, raw_pos: BytePos) -> BytePos {
        Files::map_raw_pos(self, raw_pos)
    }
}

impl SourceMapperExt for VirtualPositions {
    fn get_code_map(&self) -> &dyn SourceMapper {
        self
    }
}

impl Files for VirtualPositions {
    fn map_raw_pos(&self, raw_pos: BytePos) -> BytePos {
        self.resolve(raw_pos).map_or(raw_pos, |(_, pos)| pos)
    }

    fn is_in_file(&self, f: &Lrc<SourceFile>, raw_pos: BytePos) -> bool {
        matches!(
            self.try_lookup_source_file(raw_pos),
            Ok(Some(file)) if Lrc::ptr_eq(&file, f)
        )
    }

    fn try_lookup_source_file(
        &self,
        raw_pos: BytePos,
    ) -> Result<Option<Lrc<SourceFile>>, SourceMapLookupError> {
        match self.resolve(raw_pos) {
            Some((_, pos)) if pos.is_dummy() => Ok(None),
            Some((cm, pos)) => cm.try_lookup_source_file(pos),
            None => Ok(None),
        }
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

/// The result of [`encode_with_public_api`].
#[derive(Debug, PartialEq)]
struct EncodedScopes {
    scopes: String,
    names: Vec<String>,
    sources: Vec<String>,
}

/// Emits `programs` one after another with scope records, and encodes the
/// scopes through the public API only, resolving positions with `mapper`.
fn encode_with_public_api<M>(
    writer_cm: Lrc<SourceMap>,
    mapper: Lrc<M>,
    programs: &[Program],
) -> EncodedScopes
where
    M: SourceMapper + SourceMapperExt + Files,
{
    let mut code = vec![];
    let mut mappings = vec![];
    let mut scopes: Vec<ScopeRecord> = vec![];
    {
        let writer = JsWriter::new_with_scopes(
            writer_cm,
            "\n",
            &mut code,
            Some(&mut mappings),
            Some(&mut scopes),
        );
        let mut emitter = Emitter {
            cfg: CodegenConfig::default().with_target(EsVersion::Es2022),
            cm: mapper.clone(),
            comments: None,
            wr: writer,
        };
        for program in programs {
            emitter.emit_program(program).expect("program should emit");
        }
    }
    assert!(!scopes.is_empty(), "codegen should record scopes");

    let config = ScopesMapConfig {
        additional_names: collect_additional_names(&scopes),
    };
    let map = build_source_map(&*mapper, &mappings, None, &config);

    let encoded = encode_scopes(&scopes, &*mapper, &map, |file_name| file_name.to_string())
        .expect("scopes should encode");
    EncodedScopes {
        scopes: encoded,
        names: map.names().map(|name| name.to_string()).collect(),
        sources: map.sources().map(|source| source.to_string()).collect(),
    }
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
    let expected = encode_with_public_api(cm.clone(), cm.clone(), &[program]);

    // Virtual positions in the AST, resolved by a custom mapper.
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let mut program = parse_program(cm.clone(), src);
    program.visit_mut_with(&mut ShiftSpans(VIRTUAL_OFFSET));
    let mapper = Lrc::new(VirtualPositions {
        files: vec![cm.clone()],
    });
    let actual = encode_with_public_api(cm, mapper, &[program]);

    assert_eq!(actual, expected);

    let decoded = decode_original_scopes(&actual.scopes, &actual.names);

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

/// Each file has its own `SourceMap`, so the local positions of the two files
/// overlap. The scopes of each file must be resolved in that file.
#[test]
fn custom_mapper_resolves_files_with_overlapping_local_positions() {
    let srcs = [
        ("a.js", "function alpha(x) {\n    return x;\n}\n"),
        (
            "b.js",
            "function bravo(y) {\n    let z = y;\n    return z;\n}\n",
        ),
    ];

    // Reference: both files in one `SourceMap`, with distinct real positions.
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let programs = srcs
        .iter()
        .map(|(name, src)| parse_named_program(cm.clone(), name, src))
        .collect::<Vec<_>>();
    let expected = encode_with_public_api(cm.clone(), cm, &programs);
    assert_eq!(expected.sources, ["a.js", "b.js"]);

    // One `SourceMap` per file, with file-local positions that overlap.
    let files = srcs
        .iter()
        .map(|_| Lrc::new(SourceMap::new(FilePathMapping::empty())))
        .collect::<Vec<_>>();
    let programs = srcs
        .iter()
        .zip(&files)
        .enumerate()
        .map(|(idx, ((name, src), cm))| {
            let mut program = parse_named_program(cm.clone(), name, src);
            program.visit_mut_with(&mut ShiftSpans((idx as u32 + 1) * VIRTUAL_OFFSET));
            program
        })
        .collect::<Vec<_>>();
    let writer_cm = files[0].clone();
    let mapper = Lrc::new(VirtualPositions { files });
    let actual = encode_with_public_api(writer_cm, mapper, &programs);

    assert_eq!(actual, expected);
}

/// Replaces the span of the module, which is the span of its root scope.
fn with_module_span(mut program: Program, span: Span) -> Program {
    if let Program::Module(module) = &mut program {
        module.span = span;
    }
    program
}

/// A scope whose span has no original location (a dummy position, a position
/// reserved for comments, or `BytePos::SYNTHESIZED`) gets no original scope.
/// It must not be looked up, which would panic in a custom mapper or produce a
/// position outside the source.
#[test]
fn skips_original_scope_at_synthesized_positions() {
    let src = "function foo(a) {\n    return a;\n}\n";
    let synthesized_spans = [
        GLOBALS.set(&Globals::new(), Span::dummy_with_cmt),
        Span::new(BytePos::PLACEHOLDER, BytePos::PLACEHOLDER),
        Span::new(BytePos::SYNTHESIZED, BytePos::SYNTHESIZED),
    ];

    // Plain `SourceMap`.
    let encode = |module_span: Span| {
        let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
        let program = with_module_span(parse_program(cm.clone(), src), module_span);
        encode_with_public_api(cm.clone(), cm, &[program])
    };
    let expected = encode(DUMMY_SP);
    for span in synthesized_spans {
        assert_eq!(encode(span), expected, "module span {span:?}");
    }

    // Custom mapper. A virtual position can also map to a dummy position.
    let encode = |module_span: Span| {
        let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
        let mut program = parse_program(cm.clone(), src);
        program.visit_mut_with(&mut ShiftSpans(VIRTUAL_OFFSET));
        let program = with_module_span(program, module_span);
        let mapper = Lrc::new(VirtualPositions {
            files: vec![cm.clone()],
        });
        encode_with_public_api(cm, mapper, &[program])
    };
    let expected = encode(DUMMY_SP);
    let virtual_dummy = Span::new(BytePos(VIRTUAL_OFFSET), BytePos(VIRTUAL_OFFSET));
    for span in synthesized_spans.into_iter().chain([virtual_dummy]) {
        assert_eq!(encode(span), expected, "module span {span:?}");
    }

    let decoded = decode_original_scopes(&expected.scopes, &expected.names);
    let foo = decoded
        .iter()
        .find(|scope| scope.name.as_deref() == Some("foo"))
        .expect("original scope of `foo`");
    assert_eq!(foo.start, (0, 0));
    assert_eq!(foo.end, (2, 1));
}

/// A decoded original scope with its nested scopes. Unlike
/// [`DecodedOriginalScope`], this keeps the tree, to check nesting and order.
#[derive(Debug)]
struct OriginalScope {
    start: (u32, u32),
    end: (u32, u32),
    name: Option<String>,
    kind: Option<String>,
    variables: Vec<String>,
    children: Vec<OriginalScope>,
}

/// Decodes the original scope tree of the first source, written independently
/// from the encoder following the proposal text.
fn decode_first_original_scope(map: &Value) -> OriginalScope {
    let names = map["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    let items = map["scopes"]
        .as_str()
        .unwrap()
        .split(',')
        .collect::<Vec<_>>();

    struct State<'a> {
        items: Vec<&'a str>,
        idx: usize,
        line: u32,
        column: u32,
        name: i64,
        kind: i64,
        variable: i64,
        names: Vec<String>,
    }

    fn parse(state: &mut State) -> OriginalScope {
        let start = decode_vlqs(state.items[state.idx]);
        state.idx += 1;
        assert_eq!(start[0], 1, "expected original scope start");
        let flags = start[1];
        let line_delta = start[2] as u32;
        state.line += line_delta;
        state.column = if line_delta == 0 {
            state.column + start[3] as u32
        } else {
            start[3] as u32
        };
        let mut rest = start[4..].iter();
        let name = (flags & 1 != 0).then(|| {
            state.name += signed(*rest.next().unwrap());
            state.names[state.name as usize].clone()
        });
        let kind = (flags & 2 != 0).then(|| {
            state.kind += signed(*rest.next().unwrap());
            state.names[state.kind as usize].clone()
        });
        let mut scope = OriginalScope {
            start: (state.line, state.column),
            end: (0, 0),
            name,
            kind,
            variables: vec![],
            children: vec![],
        };
        loop {
            let item = decode_vlqs(state.items[state.idx]);
            match item[0] {
                1 => scope.children.push(parse(state)),
                2 => {
                    state.idx += 1;
                    let line_delta = item[1] as u32;
                    state.line += line_delta;
                    state.column = if line_delta == 0 {
                        state.column + item[2] as u32
                    } else {
                        item[2] as u32
                    };
                    scope.end = (state.line, state.column);
                    return scope;
                }
                3 => {
                    state.idx += 1;
                    for v in &item[1..] {
                        state.variable += signed(*v);
                        scope
                            .variables
                            .push(state.names[state.variable as usize].clone());
                    }
                }
                tag => panic!("unexpected tag {tag} in original scope tree"),
            }
        }
    }

    let mut state = State {
        items,
        idx: 0,
        line: 0,
        column: 0,
        name: 0,
        kind: 0,
        variable: 0,
        names,
    };
    parse(&mut state)
}

fn assert_properly_nested(scope: &OriginalScope) {
    assert!(scope.start <= scope.end, "{scope:?}");
    let mut prev_end = scope.start;
    for child in &scope.children {
        assert!(child.start >= prev_end, "unordered/overlapping: {scope:#?}");
        assert!(child.end <= scope.end, "not contained: {scope:#?}");
        prev_end = child.end;
        assert_properly_nested(child);
    }
}

#[test]
fn orders_original_scopes_by_original_position() {
    // Simulates a transform that reorders code (e.g. the compressor or a
    // bundler hoisting declarations): the functions are emitted in reverse
    // order.
    let (map_json, _) = print_program_map(
        "function a(x){return x}\nfunction b(y){return y}\nfunction c(z){return z}\n",
        true,
        None,
        |program| {
            let Program::Module(Module { body, .. }) = program else {
                unreachable!()
            };
            body.reverse();
        },
    );

    let root = decode_first_original_scope(&map_json);
    assert_properly_nested(&root);
    assert_eq!(root.kind.as_deref(), Some("module"));
    let functions = root
        .children
        .iter()
        .map(|s| {
            (
                s.name.as_deref().unwrap(),
                s.kind.as_deref().unwrap(),
                s.start,
                s.end,
                s.variables.clone(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        functions,
        vec![
            ("a", "function", (0, 0), (0, 23), vec!["x".to_string()]),
            ("b", "function", (1, 0), (1, 23), vec!["y".to_string()]),
            ("c", "function", (2, 0), (2, 23), vec!["z".to_string()]),
        ]
    );
}

#[test]
fn does_not_record_synthetic_bindings_as_original_variables() {
    let (map_json, _) = print_program_map("let original = 1;\n", true, None, |program| {
        let Program::Module(Module { body, .. }) = program else {
            unreachable!()
        };
        // A binding injected by a transform, without a span.
        body.insert(
            0,
            ModuleItem::Stmt(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                span: DUMMY_SP,
                kind: VarDeclKind::Var,
                decls: vec![VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(BindingIdent::from(Ident::new_no_ctxt(
                        "__synthetic".into(),
                        DUMMY_SP,
                    ))),
                    init: Some(Lit::Num(Number::from(1.0)).into()),
                    definite: false,
                }],
                ..Default::default()
            })))),
        );
    });

    let root = decode_first_original_scope(&map_json);
    assert_eq!(root.variables, vec!["original".to_string()]);
}

#[test]
fn records_exported_declarations() {
    let (map_json, _) = print_program_map(
        "export class Klass {}\nexport function fn1() {}\nexport const value = 1;\nexport default \
         function fn2() {}\n",
        true,
        None,
        |_| {},
    );

    let root = decode_first_original_scope(&map_json);
    assert_eq!(root.kind.as_deref(), Some("module"));
    let mut variables = root.variables.clone();
    variables.sort();
    assert_eq!(variables, vec!["Klass", "fn1", "fn2", "value"]);
}
