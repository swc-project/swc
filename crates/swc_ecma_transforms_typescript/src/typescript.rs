use rustc_hash::FxHashSet;
use swc_atoms::atom;
use swc_common::{comments::Comments, sync::Lrc, util::take::Take, Mark, SourceMap, Span, Spanned};
use swc_ecma_ast::*;
use swc_ecma_transforms_react::{
    default_pragma, default_pragma_frag, parse_expr_for_jsx, JsxDirectives, Runtime,
};

pub use crate::config::*;
use crate::{semantic::analyze_program, transform::transform};

pub fn typescript(config: Config, unresolved_mark: Mark, top_level_mark: Mark) -> impl Pass {
    let ts = TypeScript::new(config, unresolved_mark, top_level_mark);
    fn_pass(move |program| ts.process(program, Default::default()))
}

pub fn strip(unresolved_mark: Mark, top_level_mark: Mark) -> impl Pass {
    typescript(Config::default(), unresolved_mark, top_level_mark)
}

struct TypeScript {
    config: Config,
    unresolved_mark: Mark,
    top_level_mark: Mark,
}

impl TypeScript {
    fn new(config: Config, unresolved_mark: Mark, top_level_mark: Mark) -> Self {
        debug_assert_ne!(unresolved_mark, top_level_mark);
        Self {
            config,
            unresolved_mark,
            top_level_mark,
        }
    }

    fn process(&self, program: &mut Program, seed_usage: FxHashSet<Id>) {
        let last_module_span = program
            .as_module()
            // Flow does not need to restore module context
            .filter(|_| !self.config.flow_syntax)
            .and_then(|m| self.get_last_module_span(m));

        let semantic = analyze_program(
            program,
            self.unresolved_mark,
            seed_usage,
            self.config.flow_syntax,
            self.config.ts_enum_is_mutable,
            self.config.verbatim_module_syntax,
        );

        program.mutate(transform(
            self.unresolved_mark,
            self.top_level_mark,
            &semantic,
            self.config,
        ));

        if let Some(span) = last_module_span {
            let module = program.as_mut_module().unwrap();
            Self::restore_esm_ctx(module, span);
        }
    }

    /// Retain the bindings that classic JSX lowering will reference after
    /// type stripping. The automatic runtime imports its own helpers.
    fn jsx_usage(
        &self,
        cm: &SourceMap,
        config: &TsxConfig,
        directives: &JsxDirectives,
    ) -> FxHashSet<Id> {
        let mut usage = FxHashSet::default();
        if directives.runtime.or(config.runtime).unwrap_or_default() != Runtime::Classic {
            return usage;
        }

        let pragma = parse_expr_for_jsx(
            cm,
            "pragma",
            config.pragma.clone().unwrap_or_else(default_pragma),
            self.top_level_mark,
        );
        let pragma_frag = parse_expr_for_jsx(
            cm,
            "pragmaFrag",
            config
                .pragma_frag
                .clone()
                .unwrap_or_else(default_pragma_frag),
            self.top_level_mark,
        );
        usage.extend(id_for_jsx(&pragma));
        usage.extend(id_for_jsx(&pragma_frag));
        if let Some(pragma) = &directives.pragma {
            usage.extend(id_for_jsx(pragma));
        }
        if let Some(pragma_frag) = &directives.pragma_frag {
            usage.extend(id_for_jsx(pragma_frag));
        }
        usage
    }

    fn get_last_module_span(&self, n: &Module) -> Option<Span> {
        if self.config.no_empty_export
            || n.body.iter().any(|item| {
                matches!(
                    item,
                    ModuleItem::ModuleDecl(ModuleDecl::TsExportAssignment(_))
                )
            })
        {
            return None;
        }

        n.body
            .iter()
            .rev()
            .find(|m| m.is_es_module_decl())
            .map(Spanned::span)
    }

    fn restore_esm_ctx(n: &mut Module, span: Span) {
        if n.body.iter().any(ModuleItem::is_es_module_decl) {
            return;
        }

        n.body.push(
            NamedExport {
                span,
                ..NamedExport::dummy()
            }
            .into(),
        );
    }
}

trait EsModuleDecl {
    fn is_es_module_decl(&self) -> bool;
}

impl EsModuleDecl for ModuleDecl {
    fn is_es_module_decl(&self) -> bool {
        // Do not use `matches!`
        // We should cover all cases explicitly.
        match self {
            ModuleDecl::Import(..)
            | ModuleDecl::ExportDecl(..)
            | ModuleDecl::ExportNamed(..)
            | ModuleDecl::ExportDefaultDecl(..)
            | ModuleDecl::ExportDefaultExpr(..)
            | ModuleDecl::ExportAll(..) => true,

            ModuleDecl::TsImportEquals(..)
            | ModuleDecl::TsExportAssignment(..)
            | ModuleDecl::TsNamespaceExport(..) => false,
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        }
    }
}

impl EsModuleDecl for ModuleItem {
    fn is_es_module_decl(&self) -> bool {
        self.as_module_decl()
            .is_some_and(ModuleDecl::is_es_module_decl)
    }
}

/// Strip TypeScript while retaining bindings needed by the subsequent JSX
/// transform. Precomputed directives apply to the first program only.
/// Pass `None` to read each module's directives from its comments.
pub fn tsx<C>(
    cm: Lrc<SourceMap>,
    config: Config,
    tsx_config: TsxConfig,
    comments: C,
    mut directives: Option<JsxDirectives>,
    unresolved_mark: Mark,
    top_level_mark: Mark,
) -> impl Pass
where
    C: Comments,
{
    let ts = TypeScript::new(config, unresolved_mark, top_level_mark);
    fn_pass(move |program| {
        let precomputed = directives.take();
        let usage = match program {
            Program::Module(module) if !ts.config.verbatim_module_syntax => {
                let directives = precomputed.unwrap_or_else(|| {
                    JsxDirectives::from_module(&cm, &comments, module, ts.top_level_mark)
                });
                ts.jsx_usage(&cm, &tsx_config, &directives)
            }
            _ => Default::default(),
        };
        ts.process(program, usage);
    })
}

/// Get the root binding referenced by a JSX pragma.
///
/// For `React#1.createElement`, this returns `React#1`.
fn id_for_jsx(e: &Expr) -> Option<Id> {
    match e {
        Expr::Ident(i) => Some(i.to_id()),
        Expr::Member(MemberExpr { obj, .. }) => id_for_jsx(obj),
        Expr::Lit(Lit::Null(..)) => Some((atom!("null"), Default::default())),
        _ => None,
    }
}
