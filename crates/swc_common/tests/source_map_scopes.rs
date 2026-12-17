//! Tests for `build_source_map_with_scopes`.
#![cfg(feature = "sourcemap")]

use bytes_str::BytesStr;
use swc_common::{
    source_map::{
        build_source_map_with_scopes, DefaultSourceMapGenConfig, Files, SourceMapLookupError,
    },
    sync::Lrc,
    BytePos, FileName, FilePathMapping, LineCol, SourceFile, SourceMap, Span,
};
use swc_sourcemap::{GeneratedRange, OriginalScope, ScopePosition, Scopes};

/// One original scope for `span` (if it resolves) and one generated range
/// that refers to it.
fn scopes_for(
    resolved: Option<(u32, ScopePosition, ScopePosition)>,
    variables: &[&str],
) -> Option<Scopes> {
    let (source, start, end) = resolved?;
    let mut original = vec![None; source as usize + 1];
    original[source as usize] = Some(OriginalScope {
        start,
        end,
        kind: Some("function".into()),
        variables: variables
            .iter()
            .map(|v| BytesStr::from_str_slice(v))
            .collect(),
        ..Default::default()
    });
    Some(Scopes {
        original,
        generated: vec![GeneratedRange {
            start: ScopePosition::new(0, 0),
            end: ScopePosition::new(0, 10),
            definition: Some(0),
            bindings: variables
                .iter()
                .map(|v| Some(BytesStr::from_str_slice(v)))
                .collect(),
            ..Default::default()
        }],
    })
}

#[test]
fn resolves_span_like_mappings() {
    let cm = SourceMap::new(FilePathMapping::empty());
    let fm = cm.new_source_file(
        FileName::Real("input.js".into()).into(),
        "let a;\nfunction f(x) {}",
    );
    let fn_span = Span::new(fm.start_pos + BytePos(7), fm.end_pos);

    let mut resolved = None;
    let map = build_source_map_with_scopes(
        &cm,
        &[(fn_span.lo, LineCol { line: 0, col: 0 })],
        &DefaultSourceMapGenConfig,
        |resolver| {
            resolved = resolver.resolve_span(fn_span);
            scopes_for(resolved, &["x"])
        },
    );

    assert_eq!(
        resolved,
        Some((0, ScopePosition::new(1, 0), ScopePosition::new(1, 16)))
    );
    // `config` does not report the names; the builder adds them.
    assert_eq!(
        map.names().map(|name| &**name).collect::<Vec<_>>(),
        ["function", "x"]
    );
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCBAA,DC,CAQ,ECAA,GC,FK")
    );
}

#[test]
fn uses_utf16_columns() {
    let cm = SourceMap::new(FilePathMapping::empty());
    // U+1F600 is 4 bytes in UTF-8 and 2 code units in UTF-16.
    let fm = cm.new_source_file(
        FileName::Real("input.js".into()).into(),
        "\"\u{1F600}\";let x;",
    );
    // `let x;` starts at byte 7.
    let span = Span::new(fm.start_pos + BytePos(7), fm.end_pos);

    let mut resolved = None;
    let map = build_source_map_with_scopes(
        &cm,
        &[(span.lo, LineCol { line: 0, col: 0 })],
        &DefaultSourceMapGenConfig,
        |resolver| {
            resolved = resolver.resolve_span(span);
            None
        },
    );

    // The same column as the mapping of the same position.
    let token = map.get_token(0).unwrap();
    assert_eq!(token.get_src_col(), 5);
    assert_eq!(
        resolved,
        Some((0, ScopePosition::new(0, 5), ScopePosition::new(0, 11)))
    );
    assert!(map.get_scopes().is_none());
}

/// Stores AST positions with an offset, as some bundlers do, and maps them
/// back with `map_raw_pos`.
struct OffsetFiles {
    cm: SourceMap,
    offset: u32,
}

impl OffsetFiles {
    fn virtual_pos(&self, pos: BytePos) -> BytePos {
        BytePos(pos.0 + self.offset)
    }
}

impl Files for OffsetFiles {
    fn map_raw_pos(&self, raw_pos: BytePos) -> BytePos {
        BytePos(raw_pos.0 - self.offset)
    }

    fn is_in_file(&self, f: &Lrc<SourceFile>, raw_pos: BytePos) -> bool {
        let pos = self.map_raw_pos(raw_pos);
        f.start_pos <= pos && pos < f.end_pos
    }

    fn try_lookup_source_file(
        &self,
        raw_pos: BytePos,
    ) -> Result<Option<Lrc<SourceFile>>, SourceMapLookupError> {
        self.cm.try_lookup_source_file(self.map_raw_pos(raw_pos))
    }
}

#[test]
fn honors_map_raw_pos() {
    let files = OffsetFiles {
        cm: SourceMap::new(FilePathMapping::empty()),
        offset: 1000,
    };
    let fm = files.cm.new_source_file(
        FileName::Real("original.js".into()).into(),
        "let a;\nfunction f(x) {}",
    );
    let fn_span = Span::new(
        files.virtual_pos(fm.start_pos + BytePos(7)),
        files.virtual_pos(fm.end_pos),
    );

    let mut resolved = None;
    let map = build_source_map_with_scopes(
        &files,
        &[(fn_span.lo, LineCol { line: 0, col: 0 })],
        &DefaultSourceMapGenConfig,
        |resolver| {
            resolved = resolver.resolve_span(fn_span);
            scopes_for(resolved, &["x"])
        },
    );

    assert_eq!(
        map.sources().map(|s| &**s).collect::<Vec<_>>(),
        ["original.js"]
    );
    assert_eq!(
        resolved,
        Some((0, ScopePosition::new(1, 0), ScopePosition::new(1, 16)))
    );
    assert_eq!(
        map.get_scopes().map(|v| &**v),
        Some("BCBAA,DC,CAQ,ECAA,GC,FK")
    );
}

#[test]
fn adds_source_for_file_without_mappings() {
    let cm = SourceMap::new(FilePathMapping::empty());
    let a = cm.new_source_file(FileName::Real("a.js".into()).into(), "let a;");
    let b = cm.new_source_file(FileName::Real("b.js".into()).into(), "let b;");

    let mut resolved = None;
    let mut source_count = 0;
    let map = build_source_map_with_scopes(
        &cm,
        &[(a.start_pos, LineCol { line: 0, col: 0 })],
        &DefaultSourceMapGenConfig,
        |resolver| {
            resolved = resolver.resolve_span(Span::new(b.start_pos, b.end_pos));
            source_count = resolver.source_count();
            scopes_for(resolved, &[])
        },
    );

    assert_eq!(
        resolved,
        Some((1, ScopePosition::new(0, 0), ScopePosition::new(0, 6)))
    );
    assert_eq!(source_count, 2);
    assert_eq!(
        map.sources().map(|s| &**s).collect::<Vec<_>>(),
        ["a.js", "b.js"]
    );
    // The first source has no original scope.
    assert_eq!(map.get_scopes().map(|v| &**v), Some(",BCAAA,CAG,ECAA,FK"));
}

#[test]
fn does_not_resolve_invalid_spans() {
    let cm = SourceMap::new(FilePathMapping::empty());
    let internal = cm.new_source_file(FileName::Internal("internal".into()).into(), "let a;");
    let a = cm.new_source_file(FileName::Real("a.js".into()).into(), "let a;");
    let b = cm.new_source_file(FileName::Real("b.js".into()).into(), "let b;");

    build_source_map_with_scopes(
        &cm,
        &[(a.start_pos, LineCol { line: 0, col: 0 })],
        &DefaultSourceMapGenConfig,
        |resolver| {
            // Dummy span.
            // A span reserved for comments.
            let cmt = BytePos::PLACEHOLDER;
            assert_eq!(resolver.resolve_span(Span::new(cmt, cmt)), None);
            assert_eq!(resolver.resolve_span(Span::default()), None);
            // Skipped file.
            assert_eq!(
                resolver.resolve_span(Span::new(internal.start_pos, internal.end_pos)),
                None
            );
            // The end is in another file.
            assert_eq!(
                resolver.resolve_span(Span::new(a.start_pos, b.end_pos)),
                None
            );
            None
        },
    );
}
