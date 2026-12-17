use swc_sourcemap::{
    GeneratedRange, OriginalScope, ScopePosition, Scopes, SourceMap, SourceMapBuilder,
};

/// A global scope that declares `x` in the first 10 columns of a source, and
/// the generated range for it.
fn global_scope_with_x() -> Scopes {
    Scopes {
        original: vec![Some(OriginalScope {
            start: ScopePosition::new(0, 0),
            end: ScopePosition::new(0, 10),
            kind: Some("global".into()),
            variables: vec!["x".into()],
            ..Default::default()
        })],
        generated: vec![GeneratedRange {
            start: ScopePosition::new(0, 0),
            end: ScopePosition::new(0, 10),
            definition: Some(0),
            bindings: vec![Some("x".into())],
            ..Default::default()
        }],
    }
}

fn names(map: &SourceMap) -> Vec<&str> {
    map.names().map(|name| &**name).collect()
}

fn to_json(map: &SourceMap) -> String {
    let mut out = vec![];
    map.to_writer(&mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn test_scopes_add_referenced_names() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("input.js".into());
    builder.set_scopes(Some(global_scope_with_x()));

    let map = builder.into_sourcemap();
    assert_eq!(names(&map), ["global", "x"]);
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCAAA,DC,CAK,ECAA,GC,FK")
    );
}

#[test]
fn test_scopes_reuse_existing_names() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("input.js".into());
    builder.add_name("x".into());
    builder.set_scopes(Some(global_scope_with_x()));

    let map = builder.into_sourcemap();
    assert_eq!(names(&map), ["x", "global"]);
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCAAC,DA,CAK,ECAA,GB,FK")
    );
}

#[test]
fn test_scopes_keep_empty_slot_for_source_without_scopes() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("a.js".into());
    builder.add_source("b.js".into());
    builder.set_scopes(Some(global_scope_with_x()));

    let map = builder.into_sourcemap();
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCAAA,DC,CAK,,ECAA,GC,FK")
    );
}

#[test]
fn test_scopes_generated_ranges_only() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("input.js".into());
    builder.set_scopes(Some(Scopes {
        original: vec![],
        generated: vec![GeneratedRange {
            start: ScopePosition::new(0, 0),
            end: ScopePosition::new(0, 10),
            ..Default::default()
        }],
    }));

    let map = builder.into_sourcemap();
    assert!(names(&map).is_empty());
    assert_eq!(map.get_scopes().map(|v| &**v), Some("EAA,FK"));
}

#[test]
fn test_scopes_do_not_depend_on_source_root() {
    let mut builder = SourceMapBuilder::new(None);
    builder.set_source_root(Some("https://example.test/src"));
    builder.add_source("input.js".into());
    builder.set_scopes(Some(global_scope_with_x()));

    let map = builder.into_sourcemap();
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCAAA,DC,CAK,ECAA,GC,FK")
    );
}

#[test]
fn test_scopes_round_trip_through_json() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("input.js".into());
    builder.set_scopes(Some(global_scope_with_x()));

    let json = to_json(&builder.into_sourcemap());
    assert_eq!(
        json,
        r#"{"version":3,"sources":["input.js"],"names":["global","x"],"scopes":"BCAAA,DC,CAK,ECAA,GC,FK","mappings":""}"#
    );
    let map = SourceMap::from_slice(json.as_bytes()).unwrap();
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCAAA,DC,CAK,ECAA,GC,FK")
    );
}

#[test]
fn test_empty_scopes_are_not_emitted() {
    let mut builder = SourceMapBuilder::new(None);
    builder.add_source("input.js".into());
    builder.set_scopes(Some(Scopes::default()));

    let map = builder.into_sourcemap();
    assert!(map.get_scopes().is_none());
}

#[test]
fn test_original_scope_count() {
    let mut scopes = global_scope_with_x();
    scopes.original[0]
        .as_mut()
        .unwrap()
        .children
        .push(OriginalScope::default());
    scopes.original.push(None);
    scopes.original.push(Some(OriginalScope::default()));

    assert_eq!(scopes.original_scope_count(), 3);
}

#[test]
#[should_panic(expected = "refers to original scope 1")]
fn test_scopes_reject_unknown_definition() {
    let mut scopes = global_scope_with_x();
    scopes.generated[0].definition = Some(1);

    SourceMapBuilder::new(None).set_scopes(Some(scopes));
}

#[test]
#[should_panic(expected = "has 2 bindings")]
fn test_scopes_reject_mismatched_bindings() {
    let mut scopes = global_scope_with_x();
    scopes.generated[0].bindings.push(None);

    SourceMapBuilder::new(None).set_scopes(Some(scopes));
}

#[test]
#[should_panic(expected = "original scopes for 1 sources")]
fn test_scopes_reject_unknown_source() {
    let mut builder = SourceMapBuilder::new(None);
    builder.set_scopes(Some(global_scope_with_x()));
    builder.into_sourcemap();
}
