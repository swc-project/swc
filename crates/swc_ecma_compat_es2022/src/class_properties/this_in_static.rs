use swc_ecma_ast::*;
use swc_ecma_visit::{noop_visit_mut_type, VisitMut, VisitMutWith};

pub(super) enum PropExprRewrite {
    NewTarget,
    ThisInStatic(Ident),
}

pub(super) struct PropExprFolder {
    pub rewrite: PropExprRewrite,
}

impl VisitMut for PropExprFolder {
    noop_visit_mut_type!(fail);

    // once again, for computed props
    fn visit_mut_constructor(&mut self, _: &mut Constructor) {}

    fn visit_mut_expr(&mut self, e: &mut Expr) {
        e.visit_mut_children_with(self);

        match &self.rewrite {
            PropExprRewrite::NewTarget => {
                if let Expr::MetaProp(MetaPropExpr {
                    span,
                    kind: MetaPropKind::NewTarget,
                }) = e
                {
                    *e = *Expr::undefined(*span);
                }
            }
            PropExprRewrite::ThisInStatic(ident) => {
                if let Expr::This(..) = e {
                    *e = ident.clone().into();
                }
            }
        }
    }

    fn visit_mut_function(&mut self, _: &mut Function) {}
}
