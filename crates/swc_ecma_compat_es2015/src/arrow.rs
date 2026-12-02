use std::mem;

use swc_common::{util::take::Take, Mark, SyntaxContext, DUMMY_SP};
use swc_ecma_ast::*;
use swc_ecma_utils::{
    function::{init_this, FnEnvHoister},
    prepend_stmt,
};
use swc_ecma_visit::{noop_visit_mut_type, visit_mut_pass, InjectVars, VisitMut, VisitMutWith};

mod inline;

use self::inline::Evaluation;

/// Compile ES2015 arrow functions to ES5
///
///# Example
///
///## In
/// ```js
/// var a = () => {};
/// var a = (b) => b;ß
///
/// const double = [1,2,3].map((num) => num * 2);
/// console.log(double); // [2,4,6]
///
/// var bob = {
///   _name: "Bob",
///   _friends: ["Sally", "Tom"],
///   printFriends() {
///     this._friends.forEach(f =>
///       console.log(this._name + " knows " + f));
///   }
/// };
/// console.log(bob.printFriends());
/// ```
///
///## Out
///```js
/// var a = function () {};
/// var a = function (b) {
///   return b;
/// };
///
/// const double = [1, 2, 3].map(function (num) {
///   return num * 2;
/// });
/// console.log(double); // [2,4,6]
///
/// var bob = {
///   _name: "Bob",
///   _friends: ["Sally", "Tom"],
///   printFriends() {
///     var _this = this;
///
///     this._friends.forEach(function (f) {
///       return console.log(_this._name + " knows " + f);
///     });
///   }
/// };
/// console.log(bob.printFriends());
/// ```
pub fn arrow(unresolved_mark: Mark) -> impl Pass + VisitMut + InjectVars {
    visit_mut_pass(Arrow {
        in_subclass: false,
        evaluation: Evaluation::Statements,
        hoister: FnEnvHoister::new(SyntaxContext::empty().apply_mark(unresolved_mark)),
    })
}

#[derive(Default)]
struct Arrow {
    in_subclass: bool,
    evaluation: Evaluation,
    hoister: FnEnvHoister,
}

impl VisitMut for Arrow {
    noop_visit_mut_type!(fail);

    fn visit_mut_class(&mut self, c: &mut Class) {
        let old = mem::replace(&mut self.in_subclass, c.super_class.is_some());
        c.visit_mut_children_with(self);
        self.in_subclass = old;
    }

    fn visit_mut_class_prop(&mut self, prop: &mut ClassProp) {
        prop.decorators.visit_mut_with(self);
        prop.key.visit_mut_with(self);
        self.visit_in_evaluation(&mut prop.value, Evaluation::Inline);
    }

    fn visit_mut_private_prop(&mut self, prop: &mut PrivateProp) {
        prop.decorators.visit_mut_with(self);
        self.visit_in_evaluation(&mut prop.value, Evaluation::Inline);
    }

    fn visit_mut_auto_accessor(&mut self, prop: &mut AutoAccessor) {
        prop.decorators.visit_mut_with(self);
        prop.key.visit_mut_with(self);
        self.visit_in_evaluation(&mut prop.value, Evaluation::Inline);
    }

    fn visit_mut_constructor(&mut self, c: &mut Constructor) {
        c.key.visit_mut_with(self);
        let params = if self.in_subclass {
            Evaluation::BeforeSuper
        } else {
            Evaluation::Inline
        };
        self.visit_in_evaluation(&mut c.params, params);

        if let Some(body) = &mut c.body {
            let old_rep = self.hoister.take();

            self.visit_in_evaluation(body, Evaluation::Statements);

            if self.in_subclass {
                let (decl, this_id) =
                    mem::replace(&mut self.hoister, old_rep).to_stmt_in_subclass();

                if let Some(stmt) = decl {
                    if let Some(this_id) = this_id {
                        init_this(&mut body.stmts, &this_id)
                    }
                    prepend_stmt(&mut body.stmts, stmt);
                }
            } else {
                let decl = mem::replace(&mut self.hoister, old_rep).to_stmt();

                if let Some(stmt) = decl {
                    prepend_stmt(&mut body.stmts, stmt);
                }
            }
        }
    }

    fn visit_mut_call_expr(&mut self, call: &mut CallExpr) {
        if self.evaluation == Evaluation::Statements || !self.lower_inline_iife(call) {
            call.visit_mut_children_with(self);
        }
    }

    fn visit_mut_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Arrow(ArrowExpr {
                span,
                params,
                body,
                is_async,
                is_generator,
                ..
            }) => {
                // First, hoist `this` references in params
                params.visit_mut_with(&mut self.hoister);
                // Then, convert nested arrow functions in params
                let parameters = self.evaluation.parameter_scope();
                self.visit_in_evaluation(params, parameters);

                let params: Vec<Param> = params
                    .take()
                    .into_iter()
                    .map(|pat| Param {
                        span: DUMMY_SP,
                        decorators: Default::default(),
                        pat,
                    })
                    .collect();

                // First, replace `this` with `_this` in the entire body
                // This must happen before converting nested arrow functions
                // because once they become regular functions, the hoister
                // won't recurse into them
                body.visit_mut_with(&mut self.hoister);

                // Then, convert nested arrow functions
                self.visit_in_evaluation(body, Evaluation::Statements);

                let fn_expr = Function {
                    decorators: Vec::new(),
                    span: *span,
                    params,
                    is_async: *is_async,
                    is_generator: *is_generator,
                    body: Some(match &mut **body {
                        ArrowFunctionBody::FunctionBody(body) => body.take(),
                        ArrowFunctionBody::Expr(expr) => FunctionBody {
                            span: DUMMY_SP,
                            stmts: vec![Stmt::Return(ReturnStmt {
                                // this is needed so
                                // () => /* 123 */ 1 would become
                                // function { return /*123 */ 123 }
                                span: DUMMY_SP,
                                arg: Some(expr.take()),
                            })],
                        },
                        #[cfg(swc_ast_unknown)]
                        _ => panic!("unable to access unknown nodes"),
                    }),
                    ..Default::default()
                }
                .into();

                *expr = fn_expr;
            }
            _ => {
                expr.visit_mut_children_with(self);
            }
        }
    }

    fn visit_mut_function(&mut self, f: &mut Function) {
        let old_rep = self.hoister.take();
        self.visit_in_evaluation(&mut f.params, Evaluation::Inline);
        f.this_param.visit_mut_with(self);
        f.decorators.visit_mut_with(self);
        self.visit_in_evaluation(&mut f.body, Evaluation::Statements);
        f.type_params.visit_mut_with(self);
        f.return_type.visit_mut_with(self);
        let decl = mem::replace(&mut self.hoister, old_rep).to_stmt();

        if let (Some(body), Some(stmt)) = (&mut f.body, decl) {
            prepend_stmt(&mut body.stmts, stmt);
        }
    }

    fn visit_mut_module_items(&mut self, stmts: &mut Vec<ModuleItem>) {
        stmts.visit_mut_children_with(self);

        let decl = self.hoister.take().to_stmt();

        if let Some(stmt) = decl {
            prepend_stmt(stmts, stmt.into());
        }
    }

    fn visit_mut_script(&mut self, script: &mut Script) {
        script.visit_mut_children_with(self);

        let decl = self.hoister.take().to_stmt();

        if let Some(stmt) = decl {
            prepend_stmt(&mut script.body, stmt);
        }
    }
}

impl InjectVars for Arrow {
    fn take_vars(&mut self) -> Vec<VarDeclarator> {
        self.hoister.take().to_decl()
    }
}
