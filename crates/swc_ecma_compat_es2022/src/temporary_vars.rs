use std::mem;

use swc_common::{util::take::Take, DUMMY_SP};
use swc_ecma_ast::{
    ArrowExpr, ArrowFunctionBody, CallExpr, Expr, FunctionBody, ReturnStmt, Stmt, VarDecl,
    VarDeclKind, VarDeclarator,
};
use swc_ecma_utils::{prepend_stmt, ExprFactory, StmtLike};
use swc_ecma_visit::{VisitMut, VisitMutWith};

/// Where temporary declarations can live for the current evaluation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum TempScope {
    #[default]
    StatementList,
    Inline,
}

pub(crate) trait ScopedVisitor: VisitMut + Sized {
    fn temp_scope(&mut self) -> &mut TempScope;

    fn with_temp_scope<T>(&mut self, scope: TempScope, visit: impl FnOnce(&mut Self) -> T) -> T {
        let outer = mem::replace(self.temp_scope(), scope);
        let result = visit(self);
        *self.temp_scope() = outer;
        result
    }

    fn visit_in_temp_scope(&mut self, node: &mut impl VisitMutWith<Self>, scope: TempScope) {
        self.with_temp_scope(scope, |visitor| node.visit_mut_with(visitor));
    }
}

// Apply the same evaluation boundaries when a pass visits a complete program
// and when the class transform descends into a subtree before lowering it.
macro_rules! visit_mut_temp_scopes {
    () => {
        fn visit_mut_arrow_expr(&mut self, n: &mut ArrowExpr) {
            self.visit_in_temp_scope(&mut n.params, TempScope::Inline);
            self.visit_in_temp_scope(&mut n.body, TempScope::StatementList);
            n.type_params.visit_mut_with(self);
            n.return_type.visit_mut_with(self);
        }

        fn visit_mut_auto_accessor(&mut self, n: &mut AutoAccessor) {
            n.key.visit_mut_with(self);
            self.visit_in_temp_scope(&mut n.value, TempScope::Inline);
            n.type_ann.visit_mut_with(self);
            n.decorators.visit_mut_with(self);
            n.accessibility.visit_mut_with(self);
        }

        fn visit_mut_class_prop(&mut self, n: &mut ClassProp) {
            // Computed names are evaluated in the enclosing scope.
            n.key.visit_mut_with(self);
            self.visit_in_temp_scope(&mut n.value, TempScope::Inline);
            n.type_ann.visit_mut_with(self);
            n.decorators.visit_mut_with(self);
            n.accessibility.visit_mut_with(self);
        }

        fn visit_mut_param(&mut self, n: &mut Param) {
            n.decorators.visit_mut_with(self);
            self.visit_in_temp_scope(&mut n.pat, TempScope::Inline);
        }

        fn visit_mut_private_prop(&mut self, n: &mut PrivateProp) {
            n.key.visit_mut_with(self);
            self.visit_in_temp_scope(&mut n.value, TempScope::Inline);
            n.type_ann.visit_mut_with(self);
            n.decorators.visit_mut_with(self);
            n.accessibility.visit_mut_with(self);
        }

        fn visit_mut_ts_param_prop(&mut self, n: &mut TsParamProp) {
            n.decorators.visit_mut_with(self);
            n.accessibility.visit_mut_with(self);
            self.visit_in_temp_scope(&mut n.param, TempScope::Inline);
        }
    };
}

pub(crate) use visit_mut_temp_scopes;

pub(crate) trait TempVarVisitor: ScopedVisitor {
    fn temp_vars(&mut self) -> &mut Vec<VarDeclarator>;

    fn collect_temps<T>(&mut self, visit: impl FnOnce(&mut Self) -> T) -> (T, Vec<VarDeclarator>) {
        let outer = mem::take(self.temp_vars());
        let result = visit(self);
        let vars = mem::replace(self.temp_vars(), outer);
        (result, vars)
    }

    fn collect_inline_temps<T>(
        &mut self,
        visit: impl FnOnce(&mut Self) -> T,
    ) -> (T, Vec<VarDeclarator>) {
        if *self.temp_scope() == TempScope::Inline {
            // Eager subexpressions can use the statement list created for
            // this evaluation.
            self.with_temp_scope(TempScope::StatementList, |visitor| {
                visitor.collect_temps(visit)
            })
        } else {
            (visit(self), Vec::new())
        }
    }

    fn visit_stmts_with_temps<T>(&mut self, stmts: &mut Vec<T>)
    where
        T: StmtLike + VisitMutWith<Self>,
    {
        let (_, vars) = self.with_temp_scope(TempScope::StatementList, |visitor| {
            visitor.collect_temps(|visitor| {
                for stmt in stmts.iter_mut() {
                    stmt.visit_mut_with(visitor);
                }
            })
        });
        if !vars.is_empty() {
            prepend_stmt(stmts, T::from(var_decl(vars)));
        }
    }

    fn visit_arrow_body_with_temps(&mut self, body: &mut ArrowFunctionBody) {
        visit_arrow_body(body, self, |visitor, expr| {
            let (_, vars) = visitor.collect_temps(|visitor| expr.visit_mut_with(visitor));
            if vars.is_empty() {
                Vec::new()
            } else {
                vec![var_decl(vars)]
            }
        });
    }
}

/// Give a concise arrow a block body when lowering introduces declarations.
pub(crate) fn visit_arrow_body<V: VisitMut>(
    body: &mut ArrowFunctionBody,
    visitor: &mut V,
    visit_expr: impl FnOnce(&mut V, &mut Expr) -> Vec<Stmt>,
) {
    let ArrowFunctionBody::Expr(expr) = body else {
        body.visit_mut_children_with(visitor);
        return;
    };
    let mut stmts = visit_expr(visitor, expr);
    if !stmts.is_empty() {
        stmts.push(Stmt::Return(ReturnStmt {
            span: DUMMY_SP,
            arg: Some(expr.take()),
        }));
        *body = ArrowFunctionBody::FunctionBody(FunctionBody {
            span: DUMMY_SP,
            stmts,
        });
    }
}

pub(crate) fn declare_inline_temps(expr: &mut Expr, vars: Vec<VarDeclarator>) {
    if vars.is_empty() {
        return;
    }
    let stmts = vec![
        var_decl(vars),
        Stmt::Return(ReturnStmt {
            span: DUMMY_SP,
            arg: Some(Box::new(expr.take())),
        }),
    ];
    *expr = CallExpr {
        callee: ArrowExpr {
            body: Box::new(ArrowFunctionBody::FunctionBody(FunctionBody {
                span: DUMMY_SP,
                stmts,
            })),
            ..Default::default()
        }
        .as_callee(),
        ..Default::default()
    }
    .into();
}

fn var_decl(vars: Vec<VarDeclarator>) -> Stmt {
    VarDecl {
        kind: VarDeclKind::Var,
        decls: vars,
        ..Default::default()
    }
    .into()
}
