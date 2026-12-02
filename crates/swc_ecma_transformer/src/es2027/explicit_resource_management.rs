//! ES2027: Explicit Resource Management
//!
//! This module transforms ES2027 `using` and `await using` declarations into
//! `try`/`catch`/`finally` blocks using `_ts_add_disposable_resource` and
//! `_ts_dispose_resources` helpers.
//!
//! ## References
//! * TC39 proposal: <https://github.com/tc39/proposal-explicit-resource-management>

use rustc_hash::FxHashSet;
use swc_common::{util::take::Take, DUMMY_SP};
use swc_ecma_ast::*;
use swc_ecma_hooks::{VisitMutHook, VisitMutWithHook};
use swc_ecma_transforms_base::helper;
use swc_ecma_utils::{
    find_pat_ids, private_ident, quote_ident, stack_size::maybe_grow_default, ExprFactory,
    ModuleItemLike, StmtLike,
};
use swc_ecma_visit::{noop_visit_type, Visit, VisitMutWith, VisitWith};

use crate::TraverseCtx;

pub fn hook() -> impl VisitMutHook<TraverseCtx> {
    ExplicitResourceManagement::default()
}

pub(crate) fn pass() -> impl Pass {
    ExplicitResourceManagementFastPass
}

struct ExplicitResourceManagementFastPass;

impl Pass for ExplicitResourceManagementFastPass {
    fn process(&mut self, program: &mut Program) {
        let mut finder = UsingFinder { found: false };
        program.visit_with(&mut finder);

        if finder.found {
            program.visit_mut_with(&mut VisitMutWithHook {
                hook: ExplicitResourceManagement::default(),
                context: TraverseCtx::default(),
            });
        }
    }
}

struct UsingFinder {
    found: bool,
}

impl Visit for UsingFinder {
    noop_visit_type!();

    fn visit_expr(&mut self, n: &Expr) {
        if self.found {
            return;
        }
        maybe_grow_default(|| n.visit_children_with(self));
    }

    fn visit_stmt(&mut self, n: &Stmt) {
        if self.found {
            return;
        }
        maybe_grow_default(|| n.visit_children_with(self));
    }

    fn visit_using_decl(&mut self, _n: &UsingDecl) {
        self.found = true;
    }
}

#[derive(Default)]
struct ExplicitResourceManagement {
    /// Nesting depth inside TypeScript namespace bodies (`TsModuleBlock`).
    ///
    /// A namespace body can not contain ESM exports, so export declarations
    /// in it are not rewritten to `export { ... }`. The swc pipeline lowers
    /// namespaces before this pass, so this only matters when the pass runs
    /// on TypeScript input.
    ts_namespace_depth: usize,
}

struct State {
    env: Ident,
    has_await: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            env: private_ident!("env"),
            has_await: false,
        }
    }
}

impl ExplicitResourceManagement {
    fn in_ts_namespace(&self) -> bool {
        self.ts_namespace_depth > 0
    }

    fn transform_stmt_likes<T>(&mut self, stmts: &mut Vec<T>, is_not_top_level: bool)
    where
        T: StmtLike + ModuleItemLike,
    {
        let Some(first_using_idx) = stmts
            .iter()
            .position(|s| matches!(s.as_stmt(), Some(Stmt::Decl(Decl::Using(..)))))
        else {
            return;
        };

        // At the top level, the items before the first `using` declaration stay
        // in place: no resource exists yet, so they do not need the `try`
        // block.
        let prefix_len = if is_not_top_level { 0 } else { first_using_idx };

        let mut state = State::default();

        for item in &mut stmts[first_using_idx..] {
            if let Some(stmt @ Stmt::Decl(Decl::Using(..))) = item.as_stmt_mut() {
                let Stmt::Decl(Decl::Using(using)) = stmt else {
                    unreachable!();
                };

                let decl = handle_using_decl(using, &mut state);
                if decl.decls.is_empty() {
                    stmt.take();
                } else {
                    *stmt = Stmt::Decl(Decl::Var(decl));
                }
            }
        }

        self.wrap_with_try(state, stmts, prefix_len, is_not_top_level);
    }

    /// Wraps `stmts` with a `try` block that disposes the resources in `state`.
    ///
    /// The first `prefix_len` items are kept before the `try` block as they
    /// are.
    fn wrap_with_try<T>(
        &mut self,
        state: State,
        stmts: &mut Vec<T>,
        prefix_len: usize,
        is_not_top_level: bool,
    ) where
        T: StmtLike + ModuleItemLike,
    {
        let mut rest = stmts.take().into_iter();
        // The output starts with the prefix.
        let mut new: Vec<T> = rest.by_ref().take(prefix_len).collect();
        let mut extras = Vec::new();
        // Names of exported classes, and of the exported enums and namespaces
        // moved into the `try` block. TypeScript merges an enum or a namespace
        // with an earlier declaration of the same name, and the name must be
        // exported only once.
        let mut exported_names: FxHashSet<Id> = FxHashSet::default();
        // Names of the top-level functions, which stay at the top level.
        let mut fn_names: FxHashSet<Id> = FxHashSet::default();
        // Set after a module item that has runtime code but must stay after the
        // `finally` block, such as `import x = require("y")`. The exported
        // declarations after it also stay after the `finally` block, so that
        // they still run after that item, as in the source. Exported classes
        // are an exception: they still move into the `try` block,
        // because the statements that use them move there too.
        //
        // Known limitation: other statements after the item still move into
        // the `try` block. These include the statements that the TypeScript
        // transform generates for an exported namespace or for a later part of
        // a merged enum, so they can run before the item.
        let mut barrier = false;

        let env = state.env;
        let catch_e = private_ident!("e");

        let is_async = state.has_await;

        // const env_1 = { stack: [], error: void 0, hasError: false };
        new.push(T::from(Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind: VarDeclKind::Const,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(env.clone().into()),
                init: Some(Box::new(Expr::Object(ObjectLit {
                    span: DUMMY_SP,
                    props: vec![
                        PropOrSpread::Prop(Box::new(Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(quote_ident!("stack")),
                            value: Box::new(Expr::Array(ArrayLit {
                                span: DUMMY_SP,
                                elems: vec![],
                            })),
                        }))),
                        PropOrSpread::Prop(Box::new(Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(quote_ident!("error")),
                            value: Expr::undefined(DUMMY_SP),
                        }))),
                        PropOrSpread::Prop(Box::new(Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(quote_ident!("hasError")),
                            value: Box::new(Expr::Lit(Lit::Bool(Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        }))),
                    ],
                }))),
                definite: false,
            }],
            ..Default::default()
        })))));

        let mut try_block = BlockStmt {
            stmts: vec![],
            ..Default::default()
        };

        for stmt in rest {
            match stmt.try_into_stmt() {
                Ok(mut stmt) => match stmt {
                    // top level function declarations should preserve original
                    // level
                    Stmt::Decl(Decl::Fn(ref f)) if !is_not_top_level => {
                        fn_names.insert(f.ident.to_id());
                        extras.push(stmt.into());
                    }
                    Stmt::Decl(Decl::Class(ClassDecl { ident, class, .. }))
                        if !is_not_top_level =>
                    {
                        // var C = class C { ... };
                        try_block.stmts.push(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                            decls: vec![VarDeclarator {
                                span: DUMMY_SP,
                                name: Pat::Ident(ident.clone().into()),
                                init: Some(
                                    ClassExpr {
                                        ident: Some(ident),
                                        class,
                                    }
                                    .into(),
                                ),
                                definite: false,
                            }],
                            ..Default::default()
                        }))));
                    }
                    // top level variable declarations should hoist from inner
                    // scope
                    Stmt::Decl(Decl::Var(ref mut var)) if !is_not_top_level => {
                        var.kind = VarDeclKind::Var;
                        try_block.stmts.push(stmt);
                    }
                    _ => {
                        try_block.stmts.push(stmt);
                    }
                },
                Err(t) if self.in_ts_namespace() => extras.push(t),
                Err(t) => match t.try_into_module_decl() {
                    Ok(ModuleDecl::ExportDecl(ExportDecl {
                        decl: Decl::Class(ClassDecl { ident, class, .. }),
                        span,
                    })) => {
                        exported_names.insert(ident.to_id());

                        // export { C };
                        extras.push(
                            T::try_from_module_decl(ModuleDecl::ExportNamed(NamedExport {
                                specifiers: vec![ExportNamedSpecifier {
                                    span: DUMMY_SP,
                                    orig: ident.clone().into(),
                                    exported: None,
                                    is_type_only: false,
                                }
                                .into()],
                                ..NamedExport::dummy()
                            }))
                            .unwrap(),
                        );

                        // var C = class C { ... };
                        try_block.stmts.push(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                            decls: vec![VarDeclarator {
                                span: DUMMY_SP,
                                name: Pat::Ident(ident.clone().into()),
                                init: Some(
                                    ClassExpr {
                                        ident: Some(ident),
                                        class,
                                    }
                                    .into(),
                                ),
                                definite: false,
                            }],
                            span,
                            ..Default::default()
                        }))));
                    }
                    Ok(ModuleDecl::ExportDecl(ExportDecl {
                        decl: Decl::Var(mut var),
                        span,
                    })) if !var.declare && !barrier => {
                        // The declaration must be evaluated inside the `try`
                        // block, before the resources
                        // are disposed, so it can not stay as an export
                        // declaration after the `finally` block. An ambient
                        // (`declare`) declaration has no runtime binding to
                        // export, so it is kept as is.
                        //
                        // export { a, b };
                        extras.push(
                            T::try_from_module_decl(ModuleDecl::ExportNamed(NamedExport {
                                specifiers: find_pat_ids::<_, Ident>(&var.decls)
                                    .into_iter()
                                    .map(|id| {
                                        ExportNamedSpecifier {
                                            span: DUMMY_SP,
                                            orig: id.into(),
                                            exported: None,
                                            is_type_only: false,
                                        }
                                        .into()
                                    })
                                    .collect(),
                                ..NamedExport::dummy()
                            }))
                            .unwrap(),
                        );

                        // var a = 1, b = 2;
                        var.span = span;
                        var.kind = VarDeclKind::Var;
                        try_block.stmts.push(Stmt::Decl(Decl::Var(var)));
                    }
                    Ok(ModuleDecl::ExportDefaultDecl(ExportDefaultDecl {
                        decl: DefaultDecl::Class(class_expr),
                        span,
                        ..
                    })) => {
                        let ident = class_expr
                            .ident
                            .clone()
                            .unwrap_or_else(|| private_ident!("_default"));

                        // export { C as default };
                        extras.push(
                            T::try_from_module_decl(ModuleDecl::ExportNamed(NamedExport {
                                specifiers: vec![ExportNamedSpecifier {
                                    span: DUMMY_SP,
                                    orig: ident.clone().into(),
                                    exported: Some(quote_ident!("default").into()),
                                    is_type_only: false,
                                }
                                .into()],
                                ..NamedExport::dummy()
                            }))
                            .unwrap(),
                        );

                        // var C = class { ... };
                        try_block.stmts.push(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                            decls: vec![VarDeclarator {
                                span: DUMMY_SP,
                                name: Pat::Ident(ident.into()),
                                init: Some(class_expr.into()),
                                definite: false,
                            }],
                            span,
                            ..Default::default()
                        }))));
                    }
                    // An identifier can refer to a type. The TypeScript transform
                    // removes `export default <type>`, but not
                    // `var _default = <type>`. The exported declarations after it,
                    // except classes, also stay after the `finally` block, so they
                    // can not change `x` before it is read. Known limitation:
                    // exported classes and other statements after it still move
                    // into the `try` block, so they can.
                    Ok(ModuleDecl::ExportDefaultExpr(export))
                        if matches!(export.expr.unwrap_parens(), Expr::Ident(..)) =>
                    {
                        barrier = true;
                        extras.push(
                            T::try_from_module_decl(ModuleDecl::ExportDefaultExpr(export)).unwrap(),
                        );
                    }
                    Ok(ModuleDecl::ExportDefaultExpr(ExportDefaultExpr { expr, span }))
                        if !barrier =>
                    {
                        // The expression must be evaluated in source order,
                        // before the resources are disposed.
                        let ident = private_ident!("_default");

                        // export { _default as default };
                        extras.push(
                            T::try_from_module_decl(ModuleDecl::ExportNamed(NamedExport {
                                specifiers: vec![ExportNamedSpecifier {
                                    span: DUMMY_SP,
                                    orig: ident.clone().into(),
                                    exported: Some(quote_ident!("default").into()),
                                    is_type_only: false,
                                }
                                .into()],
                                ..NamedExport::dummy()
                            }))
                            .unwrap(),
                        );

                        // var _default = expr;
                        //
                        // Known limitation: an anonymous function or class
                        // gets the name `"_default"` instead of `"default"`,
                        // as in the output of tsc.
                        try_block.stmts.push(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                            decls: vec![VarDeclarator {
                                span: DUMMY_SP,
                                name: Pat::Ident(ident.into()),
                                init: Some(expr),
                                definite: false,
                            }],
                            span,
                            ..Default::default()
                        }))));
                    }
                    Ok(ModuleDecl::ExportDecl(ExportDecl { decl, .. }))
                        if !barrier
                            && ts_runtime_decl_ident(&decl)
                                .is_some_and(|id| !fn_names.contains(&id.to_id())) =>
                    {
                        // The transform gets TypeScript input when a caller
                        // runs it before the TypeScript transform. Enums and
                        // namespaces initialize their bindings at runtime, so
                        // they move into the `try` block with the other
                        // declarations. The TypeScript transform lowers them
                        // there.
                        //
                        // A namespace that merges with a function stays at the
                        // top level. The function is a lexical declaration of
                        // the module, and the `var` that the TypeScript
                        // transform declares for the namespace in the block
                        // would conflict with it.
                        let ident = ts_runtime_decl_ident(&decl).unwrap().clone();

                        if exported_names.insert(ident.to_id()) {
                            // export { E };
                            extras.push(
                                T::try_from_module_decl(ModuleDecl::ExportNamed(NamedExport {
                                    specifiers: vec![ExportNamedSpecifier {
                                        span: DUMMY_SP,
                                        orig: ident.into(),
                                        exported: None,
                                        is_type_only: false,
                                    }
                                    .into()],
                                    ..NamedExport::dummy()
                                }))
                                .unwrap(),
                            );
                        }

                        try_block.stmts.push(Stmt::Decl(decl));
                    }
                    Ok(module_decl) => {
                        match &module_decl {
                            ModuleDecl::ExportDecl(ExportDecl {
                                decl: Decl::Fn(f), ..
                            }) => {
                                fn_names.insert(f.ident.to_id());
                            }
                            ModuleDecl::TsImportEquals(import) if !import.is_type_only => {
                                barrier = true
                            }
                            // A namespace that merges with a function.
                            ModuleDecl::ExportDecl(ExportDecl { decl, .. })
                                if ts_runtime_decl_ident(decl).is_some() =>
                            {
                                barrier = true
                            }
                            _ => {}
                        }

                        extras.push(T::try_from_module_decl(module_decl).unwrap());
                    }
                    Err(t) => extras.push(t),
                },
            }
        }

        let catch_clause = CatchClause {
            span: DUMMY_SP,
            param: Some(Pat::Ident(catch_e.clone().into())),
            body: BlockStmt {
                span: DUMMY_SP,
                stmts: vec![
                    // env.error = e;
                    AssignExpr {
                        span: DUMMY_SP,
                        left: MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(env.clone().into()),
                            prop: MemberProp::Ident(quote_ident!("error")),
                        }
                        .into(),
                        op: op!("="),
                        right: Box::new(catch_e.clone().into()),
                    }
                    .into_stmt(),
                    // env.hasError = true;
                    AssignExpr {
                        span: DUMMY_SP,
                        left: MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(env.clone().into()),
                            prop: MemberProp::Ident(quote_ident!("hasError")),
                        }
                        .into(),
                        op: op!("="),
                        right: Box::new(Expr::Lit(Lit::Bool(Bool {
                            span: DUMMY_SP,
                            value: true,
                        }))),
                    }
                    .into_stmt(),
                ],
                ..Default::default()
            },
        };

        let finally_block = if is_async {
            // Code:
            // const result_1 = _ts_dispose_resources(env_1);
            // if (result_1)
            //      await result_1;
            let result = private_ident!("result");

            let var_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
                kind: VarDeclKind::Const,
                decls: vec![VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(result.clone().into()),
                    init: Some(
                        CallExpr {
                            callee: helper!(ts, ts_dispose_resources),
                            args: vec![env.clone().as_arg()],
                            ..Default::default()
                        }
                        .into(),
                    ),
                    definite: false,
                }],
                ..Default::default()
            })));
            let if_stmt = Stmt::If(IfStmt {
                span: DUMMY_SP,
                test: result.clone().into(),
                // Code:
                //      await result_1;
                cons: Stmt::Expr(ExprStmt {
                    expr: Box::new(Expr::Await(AwaitExpr {
                        arg: result.clone().into(),
                        ..Default::default()
                    })),
                    ..Default::default()
                })
                .into(),
                ..Default::default()
            });

            vec![var_decl, if_stmt]
        } else {
            // Code:
            // _ts_dispose_resources(env_1);
            vec![CallExpr {
                callee: helper!(ts, ts_dispose_resources),
                args: vec![env.clone().as_arg()],
                ..Default::default()
            }
            .into_stmt()]
        };

        let try_stmt = TryStmt {
            span: DUMMY_SP,
            block: try_block,
            handler: Some(catch_clause),
            finalizer: Some(BlockStmt {
                stmts: finally_block,
                ..Default::default()
            }),
        };

        new.push(T::from(try_stmt.into()));
        new.extend(extras);

        *stmts = new;
    }

    fn transform_for_of_stmt(&mut self, n: &mut ForOfStmt) {
        if let ForHead::UsingDecl(using) = &mut n.left {
            let mut state = State::default();
            state.has_await |= using.is_await;

            let mut inner_var_decl = VarDecl {
                kind: VarDeclKind::Const,
                ..Default::default()
            };

            for decl in &mut using.decls {
                let new_var = private_ident!("_");

                inner_var_decl.decls.push(VarDeclarator {
                    span: DUMMY_SP,
                    name: decl.name.take(),
                    init: Some(
                        CallExpr {
                            callee: helper!(ts, ts_add_disposable_resource),
                            args: vec![
                                state.env.clone().as_arg(),
                                new_var.clone().as_arg(),
                                using.is_await.as_arg(),
                            ],
                            ..Default::default()
                        }
                        .into(),
                    ),
                    definite: false,
                });

                decl.name = Pat::Ident(new_var.clone().into());
            }

            let var_decl = Box::new(VarDecl {
                span: DUMMY_SP,
                kind: VarDeclKind::Const,
                declare: false,
                decls: using.decls.take(),
                ..Default::default()
            });

            let mut body = vec![
                Stmt::Decl(Decl::Var(Box::new(inner_var_decl))),
                *n.body.take(),
            ];
            self.wrap_with_try(state, &mut body, 0, true);

            n.left = ForHead::VarDecl(var_decl);
            *n.body = BlockStmt {
                span: DUMMY_SP,
                stmts: body,
                ..Default::default()
            }
            .into();
        }
    }
}

impl VisitMutHook<TraverseCtx> for ExplicitResourceManagement {
    fn enter_stmt(&mut self, s: &mut Stmt, _ctx: &mut TraverseCtx) {
        // Lower labeled `for (using ... of ...)` / `for await (using ... of
        // ...)` before `es2017::async_to_generator::enter_stmt`
        // rewrites labeled `for await` loops.
        if matches!(s, Stmt::Labeled(..)) {
            let mut cur = s;
            while let Stmt::Labeled(labeled) = cur {
                cur = &mut labeled.body;
            }
            if let Stmt::ForOf(for_of) = cur {
                self.transform_for_of_stmt(for_of);
            }
        }
    }

    fn enter_for_of_stmt(&mut self, n: &mut ForOfStmt, _ctx: &mut TraverseCtx) {
        self.transform_for_of_stmt(n);
    }

    fn enter_ts_module_block(&mut self, _n: &mut TsModuleBlock, _ctx: &mut TraverseCtx) {
        self.ts_namespace_depth += 1;
    }

    fn exit_ts_module_block(&mut self, _n: &mut TsModuleBlock, _ctx: &mut TraverseCtx) {
        self.ts_namespace_depth -= 1;
    }

    fn enter_module_items(&mut self, stmts: &mut Vec<ModuleItem>, _ctx: &mut TraverseCtx) {
        self.transform_stmt_likes(stmts, false);
    }

    fn enter_stmts(&mut self, stmts: &mut Vec<Stmt>, _ctx: &mut TraverseCtx) {
        self.transform_stmt_likes(stmts, true);
    }
}

/// Returns the name of a TypeScript enum or namespace that has runtime code.
fn ts_runtime_decl_ident(decl: &Decl) -> Option<&Ident> {
    match decl {
        Decl::TsEnum(e) if !e.declare => Some(&e.id),
        Decl::TsModule(m) if !m.declare => m.id.as_ident(),
        _ => None,
    }
}

fn handle_using_decl(using: &mut UsingDecl, state: &mut State) -> Box<VarDecl> {
    state.has_await |= using.is_await;

    for decl in &mut using.decls {
        decl.init = Some(
            CallExpr {
                callee: helper!(ts, ts_add_disposable_resource),
                args: vec![
                    state.env.clone().as_arg(),
                    decl.init.take().unwrap().as_arg(),
                    using.is_await.as_arg(),
                ],
                ..Default::default()
            }
            .into(),
        );
    }

    Box::new(VarDecl {
        span: DUMMY_SP,
        kind: VarDeclKind::Const,
        declare: false,
        decls: using.decls.take(),
        ..Default::default()
    })
}
