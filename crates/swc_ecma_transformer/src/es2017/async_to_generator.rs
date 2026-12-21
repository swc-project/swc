use std::mem;

use swc_common::{util::take::Take, Spanned, SyntaxContext, DUMMY_SP};
use swc_ecma_ast::*;
use swc_ecma_hooks::VisitMutHook;
use swc_ecma_transforms_base::{helper, helper_expr};
use swc_ecma_utils::{
    function::{init_this, FnEnvHoister},
    prepend_stmt, private_ident, quote_ident, ExprFactory,
};
use swc_ecma_visit::VisitMutWith;

use crate::TraverseCtx;

mod loop_head_scope;

use self::loop_head_scope::LoopHeadScope;

pub fn hook(
    transform_async_to_generator: bool,
    transform_async_generator_functions: bool,
    unresolved_ctxt: SyntaxContext,
    ignore_function_length: bool,
) -> impl VisitMutHook<TraverseCtx> {
    AsyncToGeneratorPass {
        fn_state: None,
        fn_state_stack: vec![],
        in_subclass: false,
        in_subclass_stack: vec![],
        ignore_function_length,
        unresolved_ctxt,
        transform_async_to_generator,
        transform_async_generator_functions,
        this_var: None,
    }
}

/// Selects the suspension expression used while lowering a `for await` loop.
#[derive(Clone, Copy, Debug)]
enum AwaitForMode {
    NativeAsync,
    Generator,
    AsyncGenerator,
}

#[derive(Default, Clone, Debug)]
struct FnState {
    should_transform: bool,
    is_generator: bool,
    is_arrow: bool,
    /// The iterator operation form required by this function's output.
    await_for_mode: Option<AwaitForMode>,
    use_this: bool,
    use_arguments: bool,
    use_super: bool,
    /// True if this function is in a constructor body (not nested in another
    /// function)
    in_constructor: bool,
}

struct AsyncToGeneratorPass {
    fn_state: Option<FnState>,
    fn_state_stack: Vec<FnState>,
    in_subclass: bool,
    in_subclass_stack: Vec<bool>,
    ignore_function_length: bool,
    unresolved_ctxt: SyntaxContext,
    /// Whether ordinary async functions should be lowered.
    transform_async_to_generator: bool,
    /// Whether async generators should be lowered.
    transform_async_generator_functions: bool,
    /// The `_this` identifier to use in constructor context
    this_var: Option<Ident>,
}

impl VisitMutHook<TraverseCtx> for AsyncToGeneratorPass {
    fn exit_function(&mut self, function: &mut Function, _ctx: &mut TraverseCtx) {
        let Some(body) = &mut function.body else {
            return;
        };

        let fn_state = self.fn_state.take();
        let Some(mut fn_state) = fn_state else {
            // Function with no body
            return;
        };

        if !fn_state.should_transform {
            // Restore the previous fn_state from stack
            self.fn_state = self.fn_state_stack.pop();
            return;
        }

        let mut stmts = vec![];
        if fn_state.use_super {
            // slow path
            let mut fn_env_hoister = FnEnvHoister::new(self.unresolved_ctxt);
            fn_env_hoister.disable_this();
            fn_env_hoister.disable_arguments();

            body.visit_mut_with(&mut fn_env_hoister);

            stmts.extend(fn_env_hoister.to_stmt());
        }

        function.is_async = false;
        function.is_generator = false;
        if !fn_state.use_arguments {
            // Errors thrown during argument evaluation must reject the
            // resulting promise, which needs more complex code to handle
            fn_state.use_arguments =
                could_potentially_throw(&function.params, self.unresolved_ctxt);
        }

        let params = if fn_state.use_arguments {
            let mut params = vec![];

            if !self.ignore_function_length {
                let fn_len = function
                    .params
                    .iter()
                    .filter(|p| !matches!(p.pat, Pat::Assign(..) | Pat::Rest(..)))
                    .count();
                for i in 0..fn_len {
                    params.push(Param {
                        pat: private_ident!(format!("_{}", i)).into(),
                        span: DUMMY_SP,
                        decorators: vec![],
                    });
                }
            }

            mem::replace(&mut function.params, params)
        } else {
            vec![]
        };

        let expr = make_fn_ref(&fn_state, params, body.take());

        stmts.push(
            ReturnStmt {
                arg: Some(expr.into()),
                ..Default::default()
            }
            .into(),
        );

        function.body = Some(FunctionBody {
            span: DUMMY_SP,
            stmts,
        });

        // Restore the previous fn_state from stack after processing async
        // function
        self.fn_state = self.fn_state_stack.pop();
    }

    fn enter_function(&mut self, function: &mut Function, _ctx: &mut TraverseCtx) {
        let Some(_body) = &mut function.body else {
            return;
        };

        // Save the current fn_state to stack before entering nested function
        if let Some(prev) = self.fn_state.take() {
            self.fn_state_stack.push(prev);
        }

        let should_transform = function.is_async
            && if function.is_generator {
                self.transform_async_generator_functions
            } else {
                self.transform_async_to_generator
            };
        let await_for_mode = if should_transform {
            Some(if function.is_generator {
                AwaitForMode::AsyncGenerator
            } else {
                AwaitForMode::Generator
            })
        } else if function.is_async && self.transform_async_generator_functions {
            Some(AwaitForMode::NativeAsync)
        } else {
            None
        };

        self.fn_state = Some(FnState {
            should_transform,
            is_generator: function.is_generator,
            await_for_mode,
            ..Default::default()
        });
    }

    fn exit_arrow_expr(&mut self, arrow_expr: &mut ArrowExpr, _ctx: &mut TraverseCtx) {
        if !arrow_expr.is_async
            || !(self.transform_async_to_generator || self.transform_async_generator_functions)
        {
            return;
        }

        // arrow expressions cannot be generator
        debug_assert!(!arrow_expr.is_generator);

        let fn_state = self.fn_state.take().unwrap();

        // Restore the previous fn_state from stack. Preserved async arrows
        // still capture lexical references from a parent that may be
        // transformed.
        let parent_fn_state = self.fn_state_stack.pop();

        if let Some(mut parent_fn_state) = parent_fn_state {
            if fn_state.should_transform
                || parent_fn_state.should_transform
                || parent_fn_state.is_arrow
            {
                parent_fn_state.use_this |= fn_state.use_this;
                parent_fn_state.use_arguments |= fn_state.use_arguments;
                parent_fn_state.use_super |= fn_state.use_super;
            }
            self.fn_state = Some(parent_fn_state);
        }

        if !fn_state.should_transform {
            return;
        }

        let mut stmts = vec![];
        // When using `super`, we need to hoist
        if fn_state.use_super {
            // slow path - hoist super references
            let mut fn_env_hoister = FnEnvHoister::new(self.unresolved_ctxt);
            fn_env_hoister.disable_this();
            fn_env_hoister.disable_arguments();

            arrow_expr.body.visit_mut_with(&mut fn_env_hoister);

            stmts.extend(fn_env_hoister.to_stmt());
        }

        // In constructor context with `this`, replace `this` with `_this`
        if fn_state.in_constructor && fn_state.use_this {
            if self.this_var.is_none() {
                self.this_var = Some(private_ident!("_this"));
            }
            let this_var = self.this_var.clone().unwrap();
            replace_this_in_arrow_function_body(&mut arrow_expr.body, &this_var);
        }

        arrow_expr.is_async = false;

        let body = match *arrow_expr.body.take() {
            ArrowFunctionBody::FunctionBody(body) => body,
            ArrowFunctionBody::Expr(expr) => FunctionBody {
                span: DUMMY_SP,
                stmts: vec![ReturnStmt {
                    arg: Some(expr),
                    ..Default::default()
                }
                .into()],
            },
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        };

        let expr = make_fn_ref(&fn_state, vec![], body);

        arrow_expr.body = if fn_state.use_super {
            stmts.push(expr.into_stmt());
            ArrowFunctionBody::FunctionBody(FunctionBody {
                span: DUMMY_SP,
                stmts,
            })
        } else {
            ArrowFunctionBody::Expr(Box::new(expr))
        }
        .into()
    }

    fn enter_arrow_expr(&mut self, arrow_expr: &mut ArrowExpr, _ctx: &mut TraverseCtx) {
        if !arrow_expr.is_async
            || !(self.transform_async_to_generator || self.transform_async_generator_functions)
        {
            return;
        }

        // Save the current fn_state to stack before entering nested arrow
        // function
        let in_constructor = self
            .fn_state
            .as_ref()
            .map(|s| s.in_constructor)
            .unwrap_or(false);

        if let Some(prev) = self.fn_state.take() {
            self.fn_state_stack.push(prev);
        }

        self.fn_state = Some(FnState {
            should_transform: self.transform_async_to_generator,
            is_generator: false,
            is_arrow: true,
            await_for_mode: Some(if self.transform_async_to_generator {
                AwaitForMode::Generator
            } else {
                AwaitForMode::NativeAsync
            }),
            in_constructor,
            ..Default::default()
        });
    }

    fn enter_class(&mut self, class: &mut Class, _ctx: &mut TraverseCtx) {
        self.in_subclass_stack.push(self.in_subclass);
        self.in_subclass = class.super_class.is_some();
    }

    fn exit_class(&mut self, _class: &mut Class, _ctx: &mut TraverseCtx) {
        self.in_subclass = self.in_subclass_stack.pop().unwrap_or(false);
    }

    fn enter_constructor(&mut self, _constructor: &mut Constructor, _ctx: &mut TraverseCtx) {
        // Mark that we're in a constructor for nested async arrows
        if self.in_subclass {
            // Save the current fn_state to stack
            if let Some(prev) = self.fn_state.take() {
                self.fn_state_stack.push(prev);
            }

            self.fn_state = Some(FnState {
                in_constructor: true,
                ..Default::default()
            });
        }
    }

    fn exit_constructor(&mut self, constructor: &mut Constructor, _ctx: &mut TraverseCtx) {
        if self.in_subclass {
            let fn_state = self.fn_state.take();

            // If any async arrows used `this`, we need to add var _this and
            // _this = this
            if let Some(FunctionBody { stmts, .. }) = &mut constructor.body {
                if let Some(fn_state) = &fn_state {
                    if fn_state.use_this {
                        let this_var = self.this_var.take().unwrap();

                        // Add `_this = this` after super() call
                        init_this(stmts, &this_var);

                        // Add `var _this;` at the beginning
                        let decl = VarDecl {
                            span: DUMMY_SP,
                            kind: VarDeclKind::Var,
                            decls: vec![VarDeclarator {
                                span: DUMMY_SP,
                                name: this_var.into(),
                                init: None,
                                definite: false,
                            }],
                            ctxt: Default::default(),
                            declare: false,
                        };
                        prepend_stmt(stmts, decl.into());
                    }
                }
            }

            // Restore the previous fn_state from stack
            self.fn_state = self.fn_state_stack.pop();
        }
    }

    fn exit_expr(&mut self, expr: &mut Expr, _ctx: &mut TraverseCtx) {
        let Some(fn_state) = &mut self.fn_state else {
            return;
        };

        match expr {
            Expr::This(..) if fn_state.should_transform || fn_state.is_arrow => {
                fn_state.use_this = true;
            }
            Expr::Ident(Ident { sym, .. })
                if sym == "arguments" && (fn_state.should_transform || fn_state.is_arrow) =>
            {
                fn_state.use_arguments = true;
            }
            Expr::Await(AwaitExpr { arg, span }) if fn_state.should_transform => {
                *expr = if fn_state.is_generator {
                    let callee = helper!(await_async_generator);
                    let arg = CallExpr {
                        span: *span,
                        callee,
                        args: vec![arg.take().as_arg()],
                        ..Default::default()
                    }
                    .into();
                    YieldExpr {
                        span: *span,
                        delegate: false,
                        arg: Some(arg),
                    }
                } else {
                    YieldExpr {
                        span: *span,
                        delegate: false,
                        arg: Some(arg.take()),
                    }
                }
                .into();
            }
            Expr::Yield(YieldExpr {
                span,
                arg: Some(arg),
                delegate: true,
            }) if fn_state.should_transform => {
                let async_iter =
                    helper_expr!(async_iterator).as_call(DUMMY_SP, vec![arg.take().as_arg()]);

                let arg = helper_expr!(async_generator_delegate)
                    .as_call(*span, vec![async_iter.as_arg()])
                    .into();

                *expr = YieldExpr {
                    span: *span,
                    delegate: true,
                    arg: Some(arg),
                }
                .into()
            }

            _ => {}
        }
    }

    fn enter_stmt(&mut self, stmt: &mut Stmt, _ctx: &mut TraverseCtx) {
        if matches!(stmt, Stmt::Labeled(..)) {
            if let Some(mode) = self.fn_state.as_ref().and_then(|s| s.await_for_mode) {
                // A label must stay attached to the generated iteration
                // statement.
                handle_await_for(stmt, mode, self.unresolved_ctxt);
            }
        }
    }

    fn exit_stmt(&mut self, stmt: &mut Stmt, _ctx: &mut TraverseCtx) {
        if let Some(mode) = self.fn_state.as_ref().and_then(|s| s.await_for_mode) {
            if matches!(stmt, Stmt::ForOf(..)) {
                handle_await_for(stmt, mode, self.unresolved_ctxt);
            }
        }
    }

    fn enter_super(&mut self, _: &mut Super, _ctx: &mut TraverseCtx) {
        if let Some(FnState { use_super, .. }) = &mut self.fn_state {
            *use_super = true;
        }
    }
}

/// Creates
///
/// `_async_to_generator(function*() {})()` from `async function() {}`;
#[cfg_attr(debug_assertions, tracing::instrument(level = "debug", skip_all))]
fn make_fn_ref(fn_state: &FnState, params: Vec<Param>, body: FunctionBody) -> Expr {
    let helper = if fn_state.is_generator {
        helper_expr!(DUMMY_SP, wrap_async_generator)
    } else {
        helper_expr!(DUMMY_SP, async_to_generator)
    }
    .as_callee();
    let this = ThisExpr { span: DUMMY_SP };
    let arguments = quote_ident!("arguments");

    let inner_fn = Function {
        is_generator: true,
        params,
        body: Some(body),
        ..Default::default()
    };

    let call_async = CallExpr {
        callee: helper,
        args: vec![inner_fn.as_arg()],
        ..Default::default()
    };

    if fn_state.use_arguments {
        // fn.apply(this, arguments)
        call_async
            .make_member(quote_ident!("apply"))
            .as_call(DUMMY_SP, vec![this.as_arg(), arguments.as_arg()])
    } else if fn_state.use_this && !fn_state.in_constructor {
        // fn.call(this)
        // Note: in constructor context, we don't use .call(this) because
        // FnEnvHoister has already replaced `this` with `_this`
        call_async
            .make_member(quote_ident!("call"))
            .as_call(DUMMY_SP, vec![this.as_arg()])
    } else {
        // fn()
        call_async.as_call(DUMMY_SP, vec![])
    }
}

#[cfg_attr(debug_assertions, tracing::instrument(level = "debug", skip_all))]
fn could_potentially_throw(param: &[Param], unresolved_ctxt: SyntaxContext) -> bool {
    for param in param {
        debug_assert!(param.decorators.is_empty());

        match &param.pat {
            Pat::Ident(..) => continue,
            Pat::Rest(RestPat { arg, .. }) if arg.is_ident() => continue,
            Pat::Assign(assign_pat) => match &*assign_pat.right {
                Expr::Ident(Ident { ctxt, sym, .. })
                    if sym == "undefined" && *ctxt == unresolved_ctxt =>
                {
                    continue
                }
                Expr::Lit(
                    Lit::Null(..) | Lit::Bool(..) | Lit::Num(..) | Lit::BigInt(..) | Lit::Str(..),
                )
                | Expr::Fn(..)
                | Expr::Arrow(..) => continue,

                _ => return true,
            },
            _ => return true,
        }
    }

    false
}

#[cfg_attr(debug_assertions, tracing::instrument(level = "debug", skip_all))]
fn handle_await_for(stmt: &mut Stmt, mode: AwaitForMode, unresolved_ctxt: SyntaxContext) {
    let mut labels = Vec::new();
    let mut body = &mut *stmt;
    while let Stmt::Labeled(labeled) = body {
        labels.push((labeled.span, labeled.label.clone()));
        body = &mut labeled.body;
    }

    let mut s = match body {
        Stmt::ForOf(s @ ForOfStmt { is_await: true, .. }) => s.take(),
        _ => return,
    };
    let loop_head_scope = if matches!(mode, AwaitForMode::NativeAsync) {
        LoopHeadScope::new(&mut s)
    } else {
        None
    };

    let value = private_ident!("_value");
    let iterator = private_ident!("_iterator");
    let next_method = matches!(mode, AwaitForMode::NativeAsync).then(|| private_ident!("_next"));
    let return_method =
        matches!(mode, AwaitForMode::NativeAsync).then(|| private_ident!("_return"));
    let iterator_error = private_ident!("_iteratorError");
    let step = private_ident!("_step");
    let did_iteration_error = private_ident!("_didIteratorError");
    let iterator_abrupt_completion = private_ident!("_iteratorAbruptCompletion");
    let err_param = private_ident!("err");

    let try_body = {
        let body_span = s.body.span();
        let orig_body = match *s.body {
            Stmt::Block(s) => s.stmts,
            _ => vec![*s.body],
        };

        let mut for_loop_body = Vec::new();
        if matches!(mode, AwaitForMode::NativeAsync) {
            // Validate the awaited iterator result before accessing its
            // properties.
            let iter_next: Expr = CallExpr {
                span: DUMMY_SP,
                callee: quote_ident!(unresolved_ctxt, "Reflect")
                    .make_member(quote_ident!("apply"))
                    .as_callee(),
                args: vec![
                    next_method.as_ref().unwrap().clone().as_arg(),
                    iterator.clone().as_arg(),
                    ArrayLit {
                        span: DUMMY_SP,
                        elems: vec![],
                    }
                    .as_arg(),
                ],
                ..Default::default()
            }
            .into();
            for_loop_body.push(
                ExprStmt {
                    span: DUMMY_SP,
                    expr: AssignExpr {
                        span: DUMMY_SP,
                        op: op!("="),
                        left: step.clone().into(),
                        right: await_iteration(iter_next, mode).into(),
                    }
                    .into(),
                }
                .into(),
            );

            for_loop_body.push(check_iterator_object(&step, unresolved_ctxt));

            for_loop_body.push(
                ExprStmt {
                    span: DUMMY_SP,
                    expr: AssignExpr {
                        span: DUMMY_SP,
                        op: op!("="),
                        left: iterator_abrupt_completion.clone().into(),
                        right: UnaryExpr {
                            span: DUMMY_SP,
                            op: op!("!"),
                            arg: step.clone().make_member(quote_ident!("done")).into(),
                        }
                        .into(),
                    }
                    .into(),
                }
                .into(),
            );
            for_loop_body.push(
                IfStmt {
                    span: DUMMY_SP,
                    test: UnaryExpr {
                        span: DUMMY_SP,
                        op: op!("!"),
                        arg: iterator_abrupt_completion.clone().into(),
                    }
                    .into(),
                    cons: Box::new(Stmt::Break(BreakStmt {
                        span: DUMMY_SP,
                        label: None,
                    })),
                    alt: None,
                }
                .into(),
            );
        }
        {
            // let value = _step.value;
            let value_var = VarDeclarator {
                span: DUMMY_SP,
                name: value.clone().into(),
                init: Some(step.clone().make_member(quote_ident!("value")).into()),
                definite: false,
            };
            for_loop_body.push(
                VarDecl {
                    span: DUMMY_SP,
                    kind: VarDeclKind::Let,
                    declare: false,
                    decls: vec![value_var],
                    ..Default::default()
                }
                .into(),
            );
        }

        match s.left {
            ForHead::VarDecl(v) => {
                let var = v.decls.into_iter().next().unwrap();
                let var_decl = VarDeclarator {
                    span: DUMMY_SP,
                    name: var.name,
                    init: Some(value.into()),
                    definite: false,
                };
                for_loop_body.push(
                    VarDecl {
                        span: DUMMY_SP,
                        kind: v.kind,
                        declare: false,
                        decls: vec![var_decl],
                        ..Default::default()
                    }
                    .into(),
                );
            }
            ForHead::Pat(p) => {
                for_loop_body.push(
                    ExprStmt {
                        span: DUMMY_SP,
                        expr: AssignExpr {
                            span: DUMMY_SP,
                            op: op!("="),
                            left: p.try_into().unwrap(),
                            right: Box::new(value.into()),
                        }
                        .into(),
                    }
                    .into(),
                );
            }

            ForHead::UsingDecl(..) => {
                unreachable!("using declaration must be removed by previous pass")
            }
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        }

        for_loop_body.extend(orig_body);

        let for_loop_body = BlockStmt {
            span: body_span,
            stmts: for_loop_body,
            ..Default::default()
        };

        let mut try_stmts = Vec::new();
        let mut init_var_decls = Vec::new();
        // _iterator = _async_iterator(lol())
        let iterator_decl = VarDeclarator {
            span: DUMMY_SP,
            name: iterator.clone().into(),
            init: {
                let callee = helper!(async_iterator);

                Some(
                    CallExpr {
                        span: DUMMY_SP,
                        callee,
                        args: vec![s.right.as_arg()],
                        ..Default::default()
                    }
                    .into(),
                )
            },
            definite: false,
        };
        if matches!(mode, AwaitForMode::NativeAsync) {
            // GetIterator rejects a primitive before reading its `next` method.
            // Keep acquisition inside the try block so no close is attempted
            // if either acquisition or validation fails.
            if let Some(loop_head_scope) = loop_head_scope {
                loop_head_scope.init_iterator(iterator_decl, &mut try_stmts);
            } else {
                try_stmts.push(
                    VarDecl {
                        span: DUMMY_SP,
                        kind: VarDeclKind::Var,
                        decls: vec![iterator_decl],
                        ..Default::default()
                    }
                    .into(),
                );
            }
            try_stmts.push(check_iterator_object(&iterator, unresolved_ctxt));
        } else {
            init_var_decls.push(iterator_decl);
        }
        if let Some(next_method) = next_method {
            init_var_decls.push(VarDeclarator {
                span: DUMMY_SP,
                name: next_method.into(),
                init: Some(iterator.clone().make_member(quote_ident!("next")).into()),
                definite: false,
            });
        }
        init_var_decls.push(VarDeclarator {
            span: DUMMY_SP,
            name: step.clone().into(),
            init: None,
            definite: false,
        });

        let mut for_stmt: Stmt = ForStmt {
            span: s.span,
            // var _iterator = _async_iterator(lol()), _step;
            init: Some(
                VarDecl {
                    span: DUMMY_SP,
                    kind: VarDeclKind::Var,
                    declare: false,
                    decls: init_var_decls,
                    ..Default::default()
                }
                .into(),
            ),
            // _iteratorAbruptCompletion = !(_step = yield
            // _iterator.next()).done
            test: if matches!(mode, AwaitForMode::NativeAsync) {
                None
            } else {
                let iter_next = iterator.clone().make_member(quote_ident!("next"));
                let iter_next = CallExpr {
                    span: DUMMY_SP,
                    callee: iter_next.as_callee(),
                    args: Default::default(),
                    ..Default::default()
                };

                let assign_to_step: Expr = AssignExpr {
                    span: DUMMY_SP,
                    op: op!("="),
                    left: step.clone().into(),
                    right: await_iteration(iter_next.into(), mode).into(),
                }
                .into();

                let right = UnaryExpr {
                    span: DUMMY_SP,
                    op: op!("!"),
                    arg: assign_to_step.make_member(quote_ident!("done")).into(),
                }
                .into();

                let left = iterator_abrupt_completion.clone().into();

                Some(
                    AssignExpr {
                        span: DUMMY_SP,
                        op: op!("="),
                        left,
                        right,
                    }
                    .into(),
                )
            },
            // _iteratorNormalCompletion = true
            update: Some(
                AssignExpr {
                    span: DUMMY_SP,
                    op: op!("="),
                    left: iterator_abrupt_completion.clone().into(),
                    right: false.into(),
                }
                .into(),
            ),
            body: Box::new(Stmt::Block(for_loop_body)),
        }
        .into();

        for (span, label) in labels.into_iter().rev() {
            for_stmt = LabeledStmt {
                span,
                label,
                body: Box::new(for_stmt),
            }
            .into();
        }

        try_stmts.push(for_stmt);
        BlockStmt {
            span: body_span,
            stmts: try_stmts,
            ..Default::default()
        }
    };

    let catch_clause = {
        // _didIteratorError = true;
        let mark_as_errorred = ExprStmt {
            span: DUMMY_SP,
            expr: AssignExpr {
                span: DUMMY_SP,
                op: op!("="),
                left: did_iteration_error.clone().into(),
                right: true.into(),
            }
            .into(),
        }
        .into();
        // _iteratorError = err;
        let store_error = ExprStmt {
            span: DUMMY_SP,
            expr: AssignExpr {
                span: DUMMY_SP,
                op: op!("="),
                left: iterator_error.clone().into(),
                right: Box::new(err_param.clone().into()),
            }
            .into(),
        }
        .into();

        CatchClause {
            span: DUMMY_SP,
            param: Some(err_param.into()),
            body: BlockStmt {
                stmts: vec![mark_as_errorred, store_error],
                ..Default::default()
            },
        }
    };

    let finally_block = {
        let throw_iterator_error = ThrowStmt {
            span: DUMMY_SP,
            arg: iterator_error.clone().into(),
        }
        .into();
        let throw_iterator_error = IfStmt {
            span: DUMMY_SP,
            test: did_iteration_error.clone().into(),
            cons: Box::new(Stmt::Block(BlockStmt {
                span: DUMMY_SP,
                stmts: vec![throw_iterator_error],
                ..Default::default()
            })),
            alt: None,
        }
        .into();

        // GetMethod reads `return` once. Reflect.apply preserves the receiver
        // without consulting a method's own `call` or `apply` properties.
        let return_callee = if return_method.is_some() {
            quote_ident!(unresolved_ctxt, "Reflect")
                .make_member(quote_ident!("apply"))
                .as_callee()
        } else {
            iterator
                .clone()
                .make_member(quote_ident!("return"))
                .as_callee()
        };
        let return_args = if let Some(return_method) = &return_method {
            vec![
                return_method.clone().as_arg(),
                iterator.clone().as_arg(),
                ArrayLit {
                    span: DUMMY_SP,
                    elems: vec![],
                }
                .as_arg(),
            ]
        } else {
            vec![]
        };
        let iterator_return: Expr = CallExpr {
            span: DUMMY_SP,
            callee: return_callee,
            args: return_args,
            ..Default::default()
        }
        .into();

        let awaited_return = await_iteration(iterator_return, mode);
        let close_stmts = if matches!(mode, AwaitForMode::NativeAsync) {
            // AsyncIteratorClose validates the awaited result even though its
            // properties are unused. The inner finally preserves a body error.
            vec![
                ExprStmt {
                    span: DUMMY_SP,
                    expr: AssignExpr {
                        span: DUMMY_SP,
                        op: op!("="),
                        left: step.clone().into(),
                        right: awaited_return.into(),
                    }
                    .into(),
                }
                .into(),
                check_iterator_object(&step, unresolved_ctxt),
            ]
        } else {
            vec![ExprStmt {
                span: DUMMY_SP,
                expr: awaited_return.into(),
            }
            .into()]
        };

        let get_return = iterator.make_member(quote_ident!("return"));
        let get_return = if let Some(return_method) = &return_method {
            Expr::Assign(AssignExpr {
                span: DUMMY_SP,
                op: op!("="),
                left: return_method.clone().into(),
                right: get_return.into(),
            })
        } else {
            get_return.into()
        };
        let conditional_yield = IfStmt {
            span: DUMMY_SP,
            // _iteratorAbruptCompletion && _iterator.return != null
            test: BinExpr {
                span: DUMMY_SP,
                op: op!("&&"),
                // _iteratorAbruptCompletion
                left: Box::new(iterator_abrupt_completion.clone().into()),
                // _iterator.return != null
                right: Box::new(
                    BinExpr {
                        span: DUMMY_SP,
                        op: op!("!="),
                        left: get_return.into(),
                        right: Null { span: DUMMY_SP }.into(),
                    }
                    .into(),
                ),
            }
            .into(),
            cons: Box::new(Stmt::Block(BlockStmt {
                stmts: close_stmts,
                ..Default::default()
            })),
            alt: None,
        }
        .into();
        let body = BlockStmt {
            stmts: vec![conditional_yield],
            ..Default::default()
        };

        let inner_try = TryStmt {
            span: DUMMY_SP,
            block: body,
            handler: None,
            finalizer: Some(BlockStmt {
                stmts: vec![throw_iterator_error],
                ..Default::default()
            }),
        }
        .into();
        BlockStmt {
            stmts: vec![inner_try],
            ..Default::default()
        }
    };

    let try_stmt = TryStmt {
        span: s.span,
        block: try_body,
        handler: Some(catch_clause),
        finalizer: Some(finally_block),
    };

    let mut decls = vec![
        // var _iteratorAbruptCompletion = false;
        VarDeclarator {
            span: DUMMY_SP,
            name: iterator_abrupt_completion.into(),
            init: Some(false.into()),
            definite: false,
        },
        // var _didIteratorError = false;
        VarDeclarator {
            span: DUMMY_SP,
            name: did_iteration_error.into(),
            init: Some(false.into()),
            definite: false,
        },
        // var _iteratorError;
        VarDeclarator {
            span: DUMMY_SP,
            name: iterator_error.into(),
            init: None,
            definite: false,
        },
    ];
    if let Some(return_method) = return_method {
        decls.push(VarDeclarator {
            span: DUMMY_SP,
            name: return_method.into(),
            init: None,
            definite: false,
        });
    }
    let stmts = vec![
        VarDecl {
            kind: VarDeclKind::Var,
            decls,
            ..Default::default()
        }
        .into(),
        try_stmt.into(),
    ];

    *stmt = BlockStmt {
        span: s.span,
        stmts,
        ..Default::default()
    }
    .into();
}

/// Reject primitive iterator objects and operation results, accepting callable
/// objects without accessing any user-defined properties.
fn check_iterator_object(value: &Ident, unresolved_ctxt: SyntaxContext) -> Stmt {
    let is_not_type = |kind| -> Expr {
        BinExpr {
            span: DUMMY_SP,
            op: op!("!=="),
            left: UnaryExpr {
                span: DUMMY_SP,
                op: op!("typeof"),
                arg: value.clone().into(),
            }
            .into(),
            right: Str {
                span: DUMMY_SP,
                value: kind,
                raw: None,
            }
            .into(),
        }
        .into()
    };
    let non_object = BinExpr {
        span: DUMMY_SP,
        op: op!("||"),
        left: BinExpr {
            span: DUMMY_SP,
            op: op!("==="),
            left: value.clone().into(),
            right: Null { span: DUMMY_SP }.into(),
        }
        .into(),
        right: BinExpr {
            span: DUMMY_SP,
            op: op!("&&"),
            left: is_not_type("object".into()).into(),
            right: is_not_type("function".into()).into(),
        }
        .into(),
    };
    IfStmt {
        span: DUMMY_SP,
        test: non_object.into(),
        cons: Box::new(Stmt::Throw(ThrowStmt {
            span: DUMMY_SP,
            arg: NewExpr {
                span: DUMMY_SP,
                callee: quote_ident!(unresolved_ctxt, "TypeError").into(),
                args: Some(vec![Str {
                    span: DUMMY_SP,
                    value: "Iterator result is not an object".into(),
                    raw: None,
                }
                .as_arg()]),
                ..Default::default()
            }
            .into(),
        })),
        alt: None,
    }
    .into()
}

/// Wait for an async iterator operation using the surrounding function's form.
fn await_iteration(expr: Expr, mode: AwaitForMode) -> Expr {
    match mode {
        AwaitForMode::NativeAsync => AwaitExpr {
            span: DUMMY_SP,
            arg: expr.into(),
        }
        .into(),
        AwaitForMode::Generator => YieldExpr {
            span: DUMMY_SP,
            arg: Some(expr.into()),
            delegate: false,
        }
        .into(),
        AwaitForMode::AsyncGenerator => {
            let arg = CallExpr {
                span: DUMMY_SP,
                callee: helper!(await_async_generator),
                args: vec![expr.as_arg()],
                ..Default::default()
            };
            YieldExpr {
                span: DUMMY_SP,
                arg: Some(arg.into()),
                delegate: false,
            }
            .into()
        }
    }
}

/// Replace all `this` expressions with the given identifier in a
/// Arrow function body.
fn replace_this_in_arrow_function_body(body: &mut ArrowFunctionBody, this_var: &Ident) {
    match body {
        ArrowFunctionBody::FunctionBody(block) => {
            replace_this_in_stmts(&mut block.stmts, this_var);
        }
        ArrowFunctionBody::Expr(expr) => {
            replace_this_in_expr(expr, this_var);
        }
        #[cfg(swc_ast_unknown)]
        _ => panic!("unable to access unknown nodes"),
    }
}

fn replace_this_in_stmts(stmts: &mut [Stmt], this_var: &Ident) {
    for stmt in stmts {
        replace_this_in_stmt(stmt, this_var);
    }
}

fn replace_this_in_stmt(stmt: &mut Stmt, this_var: &Ident) {
    match stmt {
        Stmt::Block(block) => {
            replace_this_in_stmts(&mut block.stmts, this_var);
        }
        Stmt::With(with) => {
            replace_this_in_expr(&mut with.obj, this_var);
            replace_this_in_stmt(&mut with.body, this_var);
        }
        Stmt::Return(ret) => {
            if let Some(arg) = &mut ret.arg {
                replace_this_in_expr(arg, this_var);
            }
        }
        Stmt::Labeled(labeled) => {
            replace_this_in_stmt(&mut labeled.body, this_var);
        }
        Stmt::If(if_stmt) => {
            replace_this_in_expr(&mut if_stmt.test, this_var);
            replace_this_in_stmt(&mut if_stmt.cons, this_var);
            if let Some(alt) = &mut if_stmt.alt {
                replace_this_in_stmt(alt, this_var);
            }
        }
        Stmt::Switch(switch) => {
            replace_this_in_expr(&mut switch.discriminant, this_var);
            for case in &mut switch.cases {
                if let Some(test) = &mut case.test {
                    replace_this_in_expr(test, this_var);
                }
                replace_this_in_stmts(&mut case.cons, this_var);
            }
        }
        Stmt::Throw(throw) => {
            replace_this_in_expr(&mut throw.arg, this_var);
        }
        Stmt::Try(try_stmt) => {
            replace_this_in_stmts(&mut try_stmt.block.stmts, this_var);
            if let Some(handler) = &mut try_stmt.handler {
                if let Some(param) = &mut handler.param {
                    replace_this_in_pat_inner(param, this_var);
                }
                replace_this_in_stmts(&mut handler.body.stmts, this_var);
            }
            if let Some(finalizer) = &mut try_stmt.finalizer {
                replace_this_in_stmts(&mut finalizer.stmts, this_var);
            }
        }
        Stmt::While(while_stmt) => {
            replace_this_in_expr(&mut while_stmt.test, this_var);
            replace_this_in_stmt(&mut while_stmt.body, this_var);
        }
        Stmt::DoWhile(do_while) => {
            replace_this_in_stmt(&mut do_while.body, this_var);
            replace_this_in_expr(&mut do_while.test, this_var);
        }
        Stmt::For(for_stmt) => {
            if let Some(init) = &mut for_stmt.init {
                match init {
                    VarDeclOrExpr::VarDecl(var_decl) => {
                        for decl in &mut var_decl.decls {
                            replace_this_in_var_declarator(decl, this_var);
                        }
                    }
                    VarDeclOrExpr::UsingDecl(using_decl) => {
                        for decl in &mut using_decl.decls {
                            replace_this_in_var_declarator(decl, this_var);
                        }
                    }
                    VarDeclOrExpr::Expr(expr) => {
                        replace_this_in_expr(expr, this_var);
                    }
                    #[cfg(swc_ast_unknown)]
                    _ => {}
                }
            }
            if let Some(test) = &mut for_stmt.test {
                replace_this_in_expr(test, this_var);
            }
            if let Some(update) = &mut for_stmt.update {
                replace_this_in_expr(update, this_var);
            }
            replace_this_in_stmt(&mut for_stmt.body, this_var);
        }
        Stmt::ForIn(for_in) => {
            match &mut for_in.left {
                ForHead::VarDecl(var_decl) => {
                    for decl in &mut var_decl.decls {
                        replace_this_in_var_declarator(decl, this_var);
                    }
                }
                ForHead::Pat(pat) => {
                    replace_this_in_pat_inner(pat, this_var);
                }
                ForHead::UsingDecl(using_decl) => {
                    for decl in &mut using_decl.decls {
                        replace_this_in_var_declarator(decl, this_var);
                    }
                }
                #[cfg(swc_ast_unknown)]
                _ => {}
            }
            replace_this_in_expr(&mut for_in.right, this_var);
            replace_this_in_stmt(&mut for_in.body, this_var);
        }
        Stmt::ForOf(for_of) => {
            match &mut for_of.left {
                ForHead::VarDecl(var_decl) => {
                    for decl in &mut var_decl.decls {
                        replace_this_in_var_declarator(decl, this_var);
                    }
                }
                ForHead::Pat(pat) => {
                    replace_this_in_pat_inner(pat, this_var);
                }
                ForHead::UsingDecl(using_decl) => {
                    for decl in &mut using_decl.decls {
                        replace_this_in_var_declarator(decl, this_var);
                    }
                }
                #[cfg(swc_ast_unknown)]
                _ => {}
            }
            replace_this_in_expr(&mut for_of.right, this_var);
            replace_this_in_stmt(&mut for_of.body, this_var);
        }
        Stmt::Expr(expr_stmt) => {
            replace_this_in_expr(&mut expr_stmt.expr, this_var);
        }
        Stmt::Decl(decl) => match decl {
            Decl::Class(_)
            | Decl::Fn(_)
            | Decl::TsInterface(_)
            | Decl::TsTypeAlias(_)
            | Decl::TsEnum(_)
            | Decl::TsModule(_) => {
                // Don't traverse into nested function/class declarations
            }
            Decl::Var(var_decl) => {
                for decl in &mut var_decl.decls {
                    replace_this_in_var_declarator(decl, this_var);
                }
            }
            Decl::Using(using_decl) => {
                for decl in &mut using_decl.decls {
                    replace_this_in_var_declarator(decl, this_var);
                }
            }
            #[cfg(swc_ast_unknown)]
            _ => {}
        },
        Stmt::Empty(_) | Stmt::Debugger(_) | Stmt::Break(_) | Stmt::Continue(_) => {
            // These statements don't contain expressions
        }
        #[cfg(swc_ast_unknown)]
        _ => {}
    }
}

fn replace_this_in_expr(expr: &mut Expr, this_var: &Ident) {
    match expr {
        Expr::This(_) => {
            *expr = Expr::Ident(this_var.clone());
        }
        Expr::Array(array) => {
            for elem in array.elems.iter_mut().flatten() {
                replace_this_in_expr(&mut elem.expr, this_var);
            }
        }
        Expr::Object(obj) => {
            for prop in &mut obj.props {
                match prop {
                    PropOrSpread::Spread(spread) => {
                        replace_this_in_expr(&mut spread.expr, this_var);
                    }
                    PropOrSpread::Prop(prop) => match &mut **prop {
                        Prop::Shorthand(_) => {}
                        Prop::KeyValue(kv) => {
                            if let PropName::Computed(computed) = &mut kv.key {
                                replace_this_in_expr(&mut computed.expr, this_var);
                            }
                            replace_this_in_expr(&mut kv.value, this_var);
                        }
                        Prop::Assign(assign) => {
                            replace_this_in_expr(&mut assign.value, this_var);
                        }
                        Prop::Getter(_) | Prop::Setter(_) | Prop::Method(_) => {
                            // Don't traverse into nested functions
                        }
                        #[cfg(swc_ast_unknown)]
                        _ => {}
                    },
                    #[cfg(swc_ast_unknown)]
                    _ => {}
                }
            }
        }
        Expr::Member(member) => {
            replace_this_in_expr(&mut member.obj, this_var);
            if let MemberProp::Computed(computed) = &mut member.prop {
                replace_this_in_expr(&mut computed.expr, this_var);
            }
        }
        Expr::SuperProp(super_prop) => {
            if let SuperProp::Computed(computed) = &mut super_prop.prop {
                replace_this_in_expr(&mut computed.expr, this_var);
            }
        }
        Expr::Call(call) => {
            if let Callee::Expr(expr) = &mut call.callee {
                replace_this_in_expr(expr, this_var)
            }
            for arg in &mut call.args {
                replace_this_in_expr(&mut arg.expr, this_var);
            }
        }
        Expr::New(new) => {
            replace_this_in_expr(&mut new.callee, this_var);
            if let Some(args) = &mut new.args {
                for arg in args {
                    replace_this_in_expr(&mut arg.expr, this_var);
                }
            }
        }
        Expr::Bin(bin) => {
            replace_this_in_expr(&mut bin.left, this_var);
            replace_this_in_expr(&mut bin.right, this_var);
        }
        Expr::Unary(unary) => {
            replace_this_in_expr(&mut unary.arg, this_var);
        }
        Expr::Update(update) => {
            replace_this_in_expr(&mut update.arg, this_var);
        }
        Expr::Cond(cond) => {
            replace_this_in_expr(&mut cond.test, this_var);
            replace_this_in_expr(&mut cond.cons, this_var);
            replace_this_in_expr(&mut cond.alt, this_var);
        }
        Expr::Await(await_expr) => {
            replace_this_in_expr(&mut await_expr.arg, this_var);
        }
        Expr::Yield(yield_expr) => {
            if let Some(arg) = &mut yield_expr.arg {
                replace_this_in_expr(arg, this_var);
            }
        }
        Expr::Tpl(tpl) => {
            for expr in &mut tpl.exprs {
                replace_this_in_expr(expr, this_var);
            }
        }
        Expr::TaggedTpl(tagged) => {
            replace_this_in_expr(&mut tagged.tag, this_var);
            for expr in &mut tagged.tpl.exprs {
                replace_this_in_expr(expr, this_var);
            }
        }
        Expr::Assign(assign) => {
            match &mut assign.left {
                AssignTarget::Simple(simple) => match simple {
                    SimpleAssignTarget::Member(member) => {
                        replace_this_in_member_expr(member, this_var);
                    }
                    SimpleAssignTarget::SuperProp(super_prop) => {
                        if let SuperProp::Computed(computed) = &mut super_prop.prop {
                            replace_this_in_expr(&mut computed.expr, this_var);
                        }
                    }
                    SimpleAssignTarget::Paren(paren) => {
                        replace_this_in_expr(&mut paren.expr, this_var);
                    }
                    SimpleAssignTarget::OptChain(opt) => {
                        replace_this_in_opt_chain_base(&mut opt.base, this_var);
                    }
                    SimpleAssignTarget::TsAs(ts_as) => {
                        replace_this_in_expr(&mut ts_as.expr, this_var);
                    }
                    SimpleAssignTarget::TsSatisfies(ts_satisfies) => {
                        replace_this_in_expr(&mut ts_satisfies.expr, this_var);
                    }
                    SimpleAssignTarget::TsNonNull(ts_non_null) => {
                        replace_this_in_expr(&mut ts_non_null.expr, this_var);
                    }
                    SimpleAssignTarget::TsTypeAssertion(ts_type_assertion) => {
                        replace_this_in_expr(&mut ts_type_assertion.expr, this_var);
                    }
                    SimpleAssignTarget::TsInstantiation(ts_instantiation) => {
                        replace_this_in_expr(&mut ts_instantiation.expr, this_var);
                    }
                    SimpleAssignTarget::Ident(_) | SimpleAssignTarget::Invalid(_) => {}
                    #[cfg(swc_ast_unknown)]
                    _ => {}
                },
                AssignTarget::Pat(pat) => {
                    replace_this_in_pat(pat, this_var);
                }
                #[cfg(swc_ast_unknown)]
                _ => {}
            }
            replace_this_in_expr(&mut assign.right, this_var);
        }
        Expr::Paren(paren) => {
            replace_this_in_expr(&mut paren.expr, this_var);
        }
        Expr::Seq(seq) => {
            for expr in &mut seq.exprs {
                replace_this_in_expr(expr, this_var);
            }
        }
        Expr::OptChain(opt) => {
            replace_this_in_opt_chain_base(&mut opt.base, this_var);
        }
        // Arrow functions don't have their own `this` context - they inherit
        // from the enclosing scope, so we need to traverse into them
        Expr::Arrow(arrow) => {
            replace_this_in_arrow_function_body(&mut arrow.body, this_var);
        }
        // Don't traverse into nested functions/classes as they have their own
        // `this` context
        Expr::Fn(_) | Expr::Class(_) => {}
        // These don't contain expressions that could have `this`
        Expr::Ident(_)
        | Expr::Lit(_)
        | Expr::PrivateName(_)
        | Expr::JSXMember(_)
        | Expr::JSXNamespacedName(_)
        | Expr::JSXEmpty(_)
        | Expr::JSXElement(_)
        | Expr::JSXFragment(_)
        | Expr::TsTypeAssertion(_)
        | Expr::TsConstAssertion(_)
        | Expr::TsNonNull(_)
        | Expr::TsAs(_)
        | Expr::TsInstantiation(_)
        | Expr::TsSatisfies(_)
        | Expr::MetaProp(_)
        | Expr::Invalid(_) => {}
        #[cfg(swc_ast_unknown)]
        _ => {}
    }
}

fn replace_this_in_member_expr(member: &mut MemberExpr, this_var: &Ident) {
    replace_this_in_expr(&mut member.obj, this_var);
    if let MemberProp::Computed(computed) = &mut member.prop {
        replace_this_in_expr(&mut computed.expr, this_var);
    }
}

fn replace_this_in_opt_chain_base(base: &mut OptChainBase, this_var: &Ident) {
    match base {
        OptChainBase::Member(member) => {
            replace_this_in_expr(&mut member.obj, this_var);
            if let MemberProp::Computed(computed) = &mut member.prop {
                replace_this_in_expr(&mut computed.expr, this_var);
            }
        }
        OptChainBase::Call(call) => {
            replace_this_in_expr(&mut call.callee, this_var);
            for arg in &mut call.args {
                replace_this_in_expr(&mut arg.expr, this_var);
            }
        }
        #[cfg(swc_ast_unknown)]
        _ => {}
    }
}

/// Replaces `this` in variable declarator initializers and binding-pattern
/// default values after an async arrow body is moved into a generator function.
fn replace_this_in_var_declarator(decl: &mut VarDeclarator, this_var: &Ident) {
    replace_this_in_pat_inner(&mut decl.name, this_var);
    if let Some(init) = &mut decl.init {
        replace_this_in_expr(init, this_var);
    }
}

fn replace_this_in_pat(pat: &mut AssignTargetPat, this_var: &Ident) {
    match pat {
        AssignTargetPat::Array(array) => {
            for elem in array.elems.iter_mut().flatten() {
                replace_this_in_pat_inner(elem, this_var);
            }
        }
        AssignTargetPat::Object(obj) => {
            for prop in &mut obj.props {
                match prop {
                    ObjectPatProp::KeyValue(kv) => {
                        if let PropName::Computed(computed) = &mut kv.key {
                            replace_this_in_expr(&mut computed.expr, this_var);
                        }
                        replace_this_in_pat_inner(&mut kv.value, this_var);
                    }
                    ObjectPatProp::Assign(assign) => {
                        if let Some(value) = &mut assign.value {
                            replace_this_in_expr(value, this_var);
                        }
                    }
                    ObjectPatProp::Rest(rest) => {
                        replace_this_in_pat_inner(&mut rest.arg, this_var);
                    }
                    #[cfg(swc_ast_unknown)]
                    _ => {}
                }
            }
        }
        AssignTargetPat::Invalid(_) => {}
        #[cfg(swc_ast_unknown)]
        _ => {}
    }
}

fn replace_this_in_pat_inner(pat: &mut Pat, this_var: &Ident) {
    match pat {
        Pat::Array(array) => {
            for elem in array.elems.iter_mut().flatten() {
                replace_this_in_pat_inner(elem, this_var);
            }
        }
        Pat::Object(obj) => {
            for prop in &mut obj.props {
                match prop {
                    ObjectPatProp::KeyValue(kv) => {
                        if let PropName::Computed(computed) = &mut kv.key {
                            replace_this_in_expr(&mut computed.expr, this_var);
                        }
                        replace_this_in_pat_inner(&mut kv.value, this_var);
                    }
                    ObjectPatProp::Assign(assign) => {
                        if let Some(value) = &mut assign.value {
                            replace_this_in_expr(value, this_var);
                        }
                    }
                    ObjectPatProp::Rest(rest) => {
                        replace_this_in_pat_inner(&mut rest.arg, this_var);
                    }
                    #[cfg(swc_ast_unknown)]
                    _ => {}
                }
            }
        }
        Pat::Assign(assign) => {
            replace_this_in_pat_inner(&mut assign.left, this_var);
            replace_this_in_expr(&mut assign.right, this_var);
        }
        Pat::Rest(rest) => {
            replace_this_in_pat_inner(&mut rest.arg, this_var);
        }
        Pat::Expr(expr) => {
            replace_this_in_expr(expr, this_var);
        }
        // Don't need to traverse these as they're just identifiers or invalid
        Pat::Ident(_) | Pat::Invalid(_) => {}
        #[cfg(swc_ast_unknown)]
        _ => {}
    }
}
