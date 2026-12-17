use rustc_hash::FxHashMap;
use serde_json::Value;
use swc_common::{source_map::SourceMapGenConfig, sync::Lrc, FileName, FilePathMapping, SourceMap};
use swc_compiler_base::{
    print, source_map_scopes::build_source_map_with_scopes, IdentCollector, PrintArgs,
    SourceMapsConfig,
};
use swc_ecma_ast::{EsVersion, Program};
use swc_ecma_codegen::{text_writer::JsWriter, Config as CodegenConfig, Emitter, Node};
use swc_ecma_parser::{lexer::Lexer, EsSyntax, Parser, Syntax};
use swc_ecma_visit::VisitWith;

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

/// Returns the `names` and the `scopes` that `print` emits for `src`.
fn print_names_and_scopes(src: &str) -> (Vec<String>, String) {
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let program = parse_program(cm.clone(), src);

    let mut names = IdentCollector {
        names: FxHashMap::default(),
    };
    program.visit_with(&mut names);

    let output = print(
        cm,
        &program,
        PrintArgs {
            source_file_name: Some("input.js"),
            source_map: SourceMapsConfig::Bool(true),
            source_map_names: &names.names,
            emit_source_map_scopes: true,
            codegen_config: CodegenConfig::default().with_target(EsVersion::Es2022),
            ..Default::default()
        },
    )
    .expect("print should succeed");
    let map = swc_sourcemap::SourceMap::from_slice(output.map.unwrap().as_bytes()).unwrap();

    (
        map.names().map(|name| name.to_string()).collect(),
        map.get_scopes()
            .expect("scopes should be emitted")
            .to_string(),
    )
}

/// The expected values were produced by the encoder before it moved to
/// `swc_sourcemap`, and pin the output of `print`.
#[test]
fn scopes_output_is_stable() {
    assert_eq!(
        print_names_and_scopes("function foo(a){let b=a;return b}"),
        (
            vec![
                "module".into(),
                "foo".into(),
                "function".into(),
                "a".into(),
                "b".into()
            ],
            "BCAAA,DC,BHAACE,DEC,CAhB,CAA,ECAA,GC,EGAC,GEF,FDB,FBA".into()
        )
    );

    // A non-BMP character before the function. Columns are UTF-16 code units,
    // like the columns of the mappings.
    assert_eq!(
        print_names_and_scopes("\"\u{1F600}\";function foo(a){let b=a;return b}").1,
        "BCAAA,DC,BHAFCE,DEC,CAhB,CAA,ECAA,GC,EHBAC,GEF,FDB,FBA"
    );

    assert_eq!(
        print_names_and_scopes(
            "let x = 1;\n{ let y = x; }\nfunction g(p, q) { try { p() } catch (e) { q(e) } }"
        ),
        (
            vec![
                "module".into(),
                "x".into(),
                "g".into(),
                "block".into(),
                "y".into(),
                "function".into(),
                "p".into(),
                "q".into(),
                "catch".into(),
                "e".into()
            ],
            "BCAAA,DCC,BCBAG,DE,CAO,BHBAEE,DEC,BCAXF,CAH,BCABK,DE,BCAKL,CAI,CAA,CAC,CAA,ECAA,GCD,\
             EDBAC,GF,FCB,EGAC,GHI,EDBIC,FCF,ECBC,GK,ECKC,FCF,FA,FBB,FBA"
                .into()
        )
    );
}

/// A config that knows nothing about scopes, as a bundler would have.
struct PlainConfig;

impl SourceMapGenConfig for PlainConfig {
    fn file_name_to_source(&self, _: &FileName) -> String {
        "input.js".into()
    }
}

/// A tool that emits code itself can build the same source map with the
/// public API, without registering names or matching sources by hand.
#[test]
fn public_api_matches_print() {
    let src = "function foo(a){let b=a;return b}";
    let cm: Lrc<SourceMap> = Lrc::new(SourceMap::new(FilePathMapping::empty()));
    let program = parse_program(cm.clone(), src);

    let mut mappings = vec![];
    let mut scopes = vec![];
    {
        let mut buf = vec![];
        let wr = JsWriter::new_with_scopes(
            cm.clone(),
            "\n",
            &mut buf,
            Some(&mut mappings),
            Some(&mut scopes),
        );
        let mut emitter = Emitter {
            cfg: CodegenConfig::default().with_target(EsVersion::Es2022),
            cm: cm.clone(),
            comments: None,
            wr,
        };
        program.emit_with(&mut emitter).unwrap();
    }

    let mut map = build_source_map_with_scopes(&*cm, &mappings, &scopes, &PlainConfig);
    // `sourceRoot` does not affect the scopes.
    map.set_source_root(Some("https://example.test/src"));

    let (names, expected_scopes) = print_names_and_scopes(src);
    assert_eq!(map.get_scopes().map(|v| &**v), Some(&*expected_scopes));
    for name in &names {
        assert!(map.names().any(|n| n == name), "missing name {name}");
    }
}
