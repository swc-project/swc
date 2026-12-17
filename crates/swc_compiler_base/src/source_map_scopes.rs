//! Source maps with the ECMA-426 `scopes` field
//! (<https://github.com/tc39/ecma426/blob/main/proposals/scopes.md>).
//!
//! The code generator collects the scope records (see
//! [`JsWriter::new_with_scopes`](swc_ecma_codegen::text_writer::JsWriter::new_with_scopes)).
//! [`build_source_map_with_scopes`] builds a source map from the mappings and
//! the scope records of the same emit.

use bytes_str::BytesStr;
use rustc_hash::FxHashSet;
use swc_common::{
    source_map::{Files, ScopePositionResolver, SourceMapGenConfig},
    BytePos, FileName, LineCol,
};
use swc_ecma_codegen::text_writer::ScopeRecord;
use swc_sourcemap::{GeneratedRange, OriginalScope, ScopePosition, Scopes};

/// Builds a source map with the scope information of `scopes`.
///
/// `files`, `mappings`, and `config` are the same as for
/// [`swc_common::source_map::build_source_map`], and `scopes` are the scope
/// records that the code generator collected while it emitted `mappings`.
///
/// The original scopes use the same sources and positions as the mappings,
/// and the names that they refer to are added to the source map. Thus,
/// `config` does not need to know about the scopes.
///
/// Composition with an input source map is not supported. Set `sourceRoot`
/// on the result if needed.
pub fn build_source_map_with_scopes(
    files: &impl Files,
    mappings: &[(BytePos, LineCol)],
    scopes: &[ScopeRecord],
    config: &impl SourceMapGenConfig,
) -> swc_sourcemap::SourceMap {
    // The builder adds the names that the scopes refer to when it encodes
    // them. Registering them first, in the order of the scope records, keeps
    // the order of `names` stable and independent of the tree layout.
    let scope_names = collect_scope_names(scopes);
    let config = WithScopeNames {
        inner: config,
        names: &scope_names,
    };

    swc_common::source_map::build_source_map_with_scopes(files, mappings, &config, |resolver| {
        convert_scopes(scopes, resolver)
    })
}

/// Returns the strings that `scopes` refer to, in a stable order and without
/// duplicates.
fn collect_scope_names<'a>(scopes: &'a [ScopeRecord]) -> Vec<&'a str> {
    let mut names = vec![];
    let mut seen = FxHashSet::default();
    let mut add = |name: &'a str| {
        if seen.insert(name) {
            names.push(name);
        }
    };

    for scope in scopes {
        add(scope.kind.as_str());

        if let Some(name) = &scope.name {
            add(name);
        }

        for binding in &scope.bindings {
            add(&binding.name);

            if let Some(expr) = &binding.expression {
                add(expr);
            }
        }
    }

    names
}

/// A [SourceMapGenConfig] that reports the scope names before the additional
/// names of `inner`.
struct WithScopeNames<'a, C: ?Sized> {
    inner: &'a C,
    names: &'a [&'a str],
}

impl<C: SourceMapGenConfig + ?Sized> SourceMapGenConfig for WithScopeNames<'_, C> {
    fn file_name_to_source(&self, f: &FileName) -> String {
        self.inner.file_name_to_source(f)
    }

    fn name_for_bytepos(&self, bpos: BytePos) -> Option<&str> {
        self.inner.name_for_bytepos(bpos)
    }

    fn for_each_additional_name(&self, op: &mut dyn FnMut(&str)) {
        for name in self.names {
            op(name);
        }
        self.inner.for_each_additional_name(op);
    }

    fn inline_sources_content(&self, f: &FileName) -> bool {
        self.inner.inline_sources_content(f)
    }

    fn emit_columns(&self, f: &FileName) -> bool {
        self.inner.emit_columns(f)
    }

    fn skip(&self, f: &FileName) -> bool {
        self.inner.skip(f)
    }

    fn ignore_list(&self, f: &FileName) -> bool {
        self.inner.ignore_list(f)
    }
}

/// An original scope while the trees are built. The children are indices
/// into the node list.
struct OriginalNode {
    source: u32,
    scope: OriginalScope,
    children: Vec<usize>,
}

/// Converts the flat scope records into the original scope trees (one per
/// source) and the generated range trees.
fn convert_scopes(
    scopes: &[ScopeRecord],
    resolver: &mut ScopePositionResolver<'_>,
) -> Option<Scopes> {
    if scopes.is_empty() {
        return None;
    }

    let parent_of = |scope: &ScopeRecord| {
        scope
            .parent
            .and_then(|p| usize::try_from(p).ok())
            .filter(|parent| *parent < scopes.len())
    };

    let mut generated_children = vec![Vec::new(); scopes.len()];
    let mut generated_roots = vec![];
    for (idx, scope) in scopes.iter().enumerate() {
        if let Some(parent) = parent_of(scope) {
            generated_children[parent].push(idx);
        } else {
            generated_roots.push(idx);
        }
    }

    // Build the original scopes. A scope is nested in the nearest ancestor
    // that has an original scope in the same source.
    let mut nodes: Vec<OriginalNode> = vec![];
    let mut roots_by_source: Vec<Vec<usize>> = vec![];
    let mut scope_to_node: Vec<Option<usize>> = vec![None; scopes.len()];

    for (scope_idx, scope) in scopes.iter().enumerate() {
        let Some((source, start, end)) = scope
            .original_span
            .and_then(|span| resolver.resolve_span(span))
        else {
            continue;
        };

        let mut parent = parent_of(scope);
        let mut parent_node = None;
        while let Some(parent_scope_idx) = parent {
            if let Some(node_idx) = scope_to_node[parent_scope_idx] {
                if nodes[node_idx].source == source {
                    parent_node = Some(node_idx);
                    break;
                }
            }
            parent = parent_of(&scopes[parent_scope_idx]);
        }

        let node_idx = nodes.len();
        nodes.push(OriginalNode {
            source,
            scope: OriginalScope {
                start,
                end,
                name: scope.name.as_deref().map(BytesStr::from_str_slice),
                kind: Some(BytesStr::from_static(scope.kind.as_str())),
                is_stack_frame: scope.is_stack_frame,
                variables: scope
                    .bindings
                    .iter()
                    .map(|binding| BytesStr::from_str_slice(&binding.name))
                    .collect(),
                children: vec![],
            },
            children: vec![],
        });
        scope_to_node[scope_idx] = Some(node_idx);

        if let Some(parent_node) = parent_node {
            nodes[parent_node].children.push(node_idx);
        } else {
            let source = source as usize;
            if roots_by_source.len() <= source {
                roots_by_source.resize_with(source + 1, Vec::new);
            }
            roots_by_source[source].push(node_idx);
        }
    }

    // The encoding allows one tree per source. Wrap several top-level scopes
    // of a source in a synthetic module scope.
    for roots in &mut roots_by_source {
        if roots.len() <= 1 {
            continue;
        }

        let start = roots.iter().map(|&root| nodes[root].scope.start).min()?;
        let end = roots.iter().map(|&root| nodes[root].scope.end).max()?;
        let source = nodes[roots[0]].source;
        let synthetic_root = nodes.len();
        nodes.push(OriginalNode {
            source,
            scope: OriginalScope {
                start,
                end,
                kind: Some(BytesStr::from_static("module")),
                ..Default::default()
            },
            children: std::mem::take(roots),
        });
        roots.push(synthetic_root);
    }

    // Number the original scopes in pre-order, in the order of the sources.
    // This is the definition index that generated ranges refer to.
    let mut definitions = vec![None; nodes.len()];
    let mut next_definition = 0;
    for roots in &roots_by_source {
        if let Some(&root) = roots.first() {
            assign_definitions(root, &nodes, &mut definitions, &mut next_definition);
        }
    }

    let generated = generated_roots
        .iter()
        .map(|&root| {
            build_generated_range(
                root,
                scopes,
                &generated_children,
                &scope_to_node,
                &nodes,
                &definitions,
            )
        })
        .collect();

    // Move the original scopes into their trees. Children are taken before
    // their parent is built, so each node is taken once.
    let mut nodes = nodes.into_iter().map(Some).collect::<Vec<_>>();
    let original = roots_by_source
        .iter()
        .map(|roots| {
            roots
                .first()
                .map(|&root| take_original_tree(root, &mut nodes))
        })
        .collect();

    let scopes = Scopes {
        original,
        generated,
    };

    // Keep the earlier behavior: a source map without sources has no scope
    // information.
    if scopes.is_empty() || resolver.source_count() == 0 {
        None
    } else {
        Some(scopes)
    }
}

fn assign_definitions(
    node_idx: usize,
    nodes: &[OriginalNode],
    definitions: &mut [Option<u32>],
    next_definition: &mut u32,
) {
    definitions[node_idx] = Some(*next_definition);
    *next_definition += 1;
    for &child in &nodes[node_idx].children {
        assign_definitions(child, nodes, definitions, next_definition);
    }
}

fn take_original_tree(node_idx: usize, nodes: &mut [Option<OriginalNode>]) -> OriginalScope {
    let node = nodes[node_idx]
        .take()
        .expect("each original scope has exactly one parent");
    let mut scope = node.scope;
    scope.children = node
        .children
        .iter()
        .map(|&child| take_original_tree(child, nodes))
        .collect();
    scope
}

fn build_generated_range(
    scope_idx: usize,
    scopes: &[ScopeRecord],
    children_by_scope: &[Vec<usize>],
    scope_to_node: &[Option<usize>],
    nodes: &[OriginalNode],
    definitions: &[Option<u32>],
) -> GeneratedRange {
    let scope = &scopes[scope_idx];
    let node_idx = scope_to_node[scope_idx];

    // The value of each variable of the original scope in this range.
    let bindings = match node_idx {
        Some(node_idx) => nodes[node_idx]
            .scope
            .variables
            .iter()
            .map(|name| {
                scope
                    .bindings
                    .iter()
                    .find(|binding| binding.name == **name)
                    .and_then(|binding| binding.expression.as_deref())
                    .map(BytesStr::from_str_slice)
            })
            .collect(),
        None => vec![],
    };

    let start = ScopePosition::new(scope.generated_start.line, scope.generated_start.col);
    let end = scope
        .generated_end
        .map(|end| ScopePosition::new(end.line, end.col))
        .unwrap_or(start);

    GeneratedRange {
        start,
        end,
        is_stack_frame: scope.is_stack_frame,
        is_hidden: scope.is_hidden,
        definition: node_idx.and_then(|node_idx| definitions[node_idx]),
        bindings,
        children: children_by_scope[scope_idx]
            .iter()
            .map(|&child| {
                build_generated_range(
                    child,
                    scopes,
                    children_by_scope,
                    scope_to_node,
                    nodes,
                    definitions,
                )
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use swc_common::{
        source_map::DefaultSourceMapGenConfig, BytePos, FileName, FilePathMapping, LineCol,
        SourceMap, Span, DUMMY_SP,
    };
    use swc_ecma_codegen::text_writer::{
        BindingStorage, ScopeBindingRecord, ScopeKind, ScopeRecord,
    };

    use super::{build_source_map_with_scopes, collect_scope_names};

    fn make_scope(
        parent: Option<u32>,
        kind: ScopeKind,
        name: Option<&str>,
        span: Span,
        start_col: u32,
        end_col: u32,
        bindings: &[(&str, Option<&str>)],
    ) -> ScopeRecord {
        ScopeRecord {
            parent,
            generated_start: LineCol {
                line: 0,
                col: start_col,
            },
            generated_end: Some(LineCol {
                line: 0,
                col: end_col,
            }),
            original_span: Some(span),
            kind,
            is_stack_frame: kind == ScopeKind::Function,
            is_hidden: false,
            name: name.map(str::to_string),
            bindings: bindings
                .iter()
                .map(|(name, expr)| ScopeBindingRecord {
                    name: (*name).to_string(),
                    expression: expr.map(str::to_string),
                    storage: BindingStorage::Lexical,
                })
                .collect(),
        }
    }

    fn names(map: &swc_sourcemap::SourceMap) -> Vec<&str> {
        map.names().map(|name| &**name).collect()
    }

    #[test]
    fn encodes_scopes_with_bindings() {
        let cm = SourceMap::new(FilePathMapping::empty());
        let fm = cm.new_source_file(
            FileName::Real("input.js".into()).into(),
            "function foo(a){let b=a;}",
        );

        let file_span = Span::new(fm.start_pos, fm.end_pos);
        let block_span = Span::new(fm.start_pos + BytePos(15), fm.end_pos - BytePos(1));
        let scopes = vec![
            make_scope(
                None,
                ScopeKind::Global,
                Some("global"),
                file_span,
                0,
                24,
                &[("foo", Some("foo"))],
            ),
            make_scope(
                Some(0),
                ScopeKind::Function,
                Some("foo"),
                file_span,
                0,
                24,
                &[("a", Some("a")), ("b", Some("b"))],
            ),
            make_scope(Some(1), ScopeKind::Block, None, block_span, 15, 23, &[]),
        ];

        let map = build_source_map_with_scopes(&cm, &[], &scopes, &DefaultSourceMapGenConfig);

        // The names are added without help from the config.
        assert_eq!(
            names(&map),
            ["global", "foo", "function", "a", "b", "block"]
        );
        // The encoder before the move to `swc_sourcemap` gives the same value
        // for these names.
        assert_eq!(
            map.get_scopes().map(|v| &**v),
            Some("BDAAAA,DC,BHAACE,DEC,BCAPG,CAJ,CAB,CAA,ECAA,GC,EGAC,GEF,ECPC,FI,FB,FA")
        );
    }

    #[test]
    fn emits_generated_ranges_without_original_scope() {
        let cm = SourceMap::new(FilePathMapping::empty());
        let fm = cm.new_source_file(FileName::Real("input.js".into()).into(), "let x = 1;");

        let scope = ScopeRecord {
            original_span: Some(DUMMY_SP),
            ..make_scope(
                None,
                ScopeKind::Global,
                None,
                DUMMY_SP,
                0,
                10,
                &[("x", Some("x"))],
            )
        };

        let map = build_source_map_with_scopes(
            &cm,
            &[(fm.start_pos, LineCol { line: 0, col: 0 })],
            &[scope],
            &DefaultSourceMapGenConfig,
        );

        assert_eq!(map.get_scopes().map(|v| &**v), Some("EAA,FK"));
    }

    #[test]
    fn wraps_several_top_level_scopes_in_module_scope() {
        let cm = SourceMap::new(FilePathMapping::empty());
        let fm = cm.new_source_file(
            FileName::Real("input.js".into()).into(),
            "function f(){}function g(){}",
        );

        let scopes = vec![
            make_scope(
                None,
                ScopeKind::Function,
                Some("f"),
                Span::new(fm.start_pos, fm.start_pos + BytePos(14)),
                0,
                14,
                &[],
            ),
            make_scope(
                None,
                ScopeKind::Function,
                Some("g"),
                Span::new(fm.start_pos + BytePos(14), fm.end_pos),
                14,
                28,
                &[],
            ),
        ];

        let map = build_source_map_with_scopes(&cm, &[], &scopes, &DefaultSourceMapGenConfig);

        // The synthetic scope has the kind `module`, so the kind is added to
        // `names` even though no scope record has it.
        assert!(names(&map).contains(&"module"));
        let encoded = map.get_scopes().unwrap();
        assert!(
            encoded.starts_with("BCAAG,"),
            "the synthetic root has a kind: {encoded}"
        );
    }

    #[test]
    fn keeps_empty_original_scope_slot_for_source_without_scopes() {
        let cm = SourceMap::new(FilePathMapping::empty());
        let a = cm.new_source_file(FileName::Real("a.js".into()).into(), "let a = 1;");
        let b = cm.new_source_file(FileName::Real("b.js".into()).into(), "let b = 1;");
        let scope = make_scope(
            None,
            ScopeKind::Global,
            None,
            Span::new(a.start_pos, a.end_pos),
            0,
            10,
            &[],
        );

        let map = build_source_map_with_scopes(
            &cm,
            &[
                (a.start_pos, LineCol { line: 0, col: 0 }),
                (b.start_pos, LineCol { line: 1, col: 0 }),
            ],
            &[scope],
            &DefaultSourceMapGenConfig,
        );

        assert_eq!(map.get_scopes().map(|v| &**v), Some("BCAAA,CAK,,ECAA,FK"));
    }

    #[test]
    fn encoding_is_deterministic_for_same_input() {
        let cm = SourceMap::new(FilePathMapping::empty());
        let fm = cm.new_source_file(
            FileName::Real("input.js".into()).into(),
            "function foo(a){return a;}",
        );

        let span = Span::new(fm.start_pos, fm.end_pos);
        let scopes = vec![
            make_scope(
                None,
                ScopeKind::Global,
                Some("global"),
                span,
                0,
                24,
                &[("foo", Some("foo"))],
            ),
            make_scope(
                Some(0),
                ScopeKind::Function,
                Some("foo"),
                span,
                0,
                24,
                &[("a", Some("a"))],
            ),
        ];

        let first = build_source_map_with_scopes(&cm, &[], &scopes, &DefaultSourceMapGenConfig);
        let second = build_source_map_with_scopes(&cm, &[], &scopes, &DefaultSourceMapGenConfig);
        assert_eq!(first.get_scopes(), second.get_scopes());
        assert_eq!(names(&first), names(&second));
    }

    #[test]
    fn collects_scope_names_in_stable_order() {
        let scope = ScopeRecord {
            original_span: Some(DUMMY_SP),
            ..make_scope(
                None,
                ScopeKind::Function,
                Some("fn"),
                DUMMY_SP,
                0,
                1,
                &[("b", Some("expr")), ("a", Some("expr")), ("a", Some("a"))],
            )
        };

        assert_eq!(
            collect_scope_names(&[scope]),
            ["function", "fn", "b", "expr", "a"]
        );
    }
}
