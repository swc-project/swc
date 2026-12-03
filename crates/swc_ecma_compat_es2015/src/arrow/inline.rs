use std::mem;

use rustc_hash::FxHashSet;
use swc_common::{util::take::Take, DUMMY_SP};
use swc_ecma_ast::*;
use swc_ecma_utils::ExprFactory;
use swc_ecma_visit::{noop_visit_type, Visit, VisitMutWith, VisitWith};

use super::Arrow;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Evaluation {
    #[default]
    Statements,
    Inline,
    BeforeSuper,
}

impl Evaluation {
    pub(super) fn parameter_scope(self) -> Self {
        match self {
            Self::BeforeSuper => Self::BeforeSuper,
            _ => Self::Inline,
        }
    }
}

impl Arrow {
    pub(super) fn visit_in_evaluation(
        &mut self,
        node: &mut impl VisitMutWith<Self>,
        evaluation: Evaluation,
    ) {
        let outer = mem::replace(&mut self.evaluation, evaluation);
        node.visit_mut_with(self);
        self.evaluation = outer;
    }

    /// Lower a generated temporary scope in a parameter or field initializer.
    /// Bind its captures at the call site, where the initializer runs.
    pub(super) fn lower_inline_iife(&mut self, call: &mut CallExpr) -> bool {
        let Callee::Expr(callee) = &mut call.callee else {
            return false;
        };
        let Expr::Arrow(arrow) = &mut **callee else {
            return false;
        };
        if !arrow.span.is_dummy()
            || arrow.is_async
            || arrow.is_generator
            || !arrow.params.is_empty()
            || !call.args.is_empty()
        {
            return false;
        }
        let ArrowFunctionBody::FunctionBody(body) = &mut *arrow.body else {
            return false;
        };

        let mut params = Vec::new();
        if let Some((param, mut value)) = take_leading_memo(body) {
            value.visit_mut_with(self);
            params.push(param);
            call.args.push(value.as_arg());
        }

        if self.evaluation == Evaluation::BeforeSuper {
            let mut needs_receiver = NeedsReceiver::default();
            body.visit_with(&mut needs_receiver);
            if needs_receiver.0 {
                // A derived constructor's parameter may short-circuit before
                // touching its uninitialized receiver. Its lexical scope
                // also has to survive if a closure escapes the initializer.
                arrow.params = params.into_iter().map(|param| param.pat).collect();
                return true;
            }
        }

        let captures = self.hoister.capture_inline(body);
        params.reserve(captures.len());
        for capture in captures {
            params.push(Param {
                span: capture.span,
                decorators: Vec::new(),
                pat: capture.name,
            });
            call.args.push(
                capture
                    .init
                    .unwrap_or_else(|| Expr::undefined(DUMMY_SP))
                    .as_arg(),
            );
        }

        let mut function = Function {
            span: arrow.span,
            ctxt: arrow.ctxt,
            params,
            body: Some(body.take()),
            ..Default::default()
        };
        function.visit_mut_with(self);
        **callee = function.into();
        true
    }
}

/// Let the caller evaluate the first memoized operand in its own lexical
/// scope. Later operands keep their order and any short-circuit guards.
fn take_leading_memo(body: &mut FunctionBody) -> Option<(Param, Box<Expr>)> {
    let [Stmt::Decl(Decl::Var(vars)), Stmt::Return(ReturnStmt {
        arg: Some(expr), ..
    })] = body.stmts.as_mut_slice()
    else {
        return None;
    };
    if vars.kind != VarDeclKind::Var || vars.decls.iter().any(|decl| decl.init.is_some()) {
        return None;
    }

    let mut first = &mut **expr;
    loop {
        first = match first {
            Expr::Cond(cond) => &mut cond.test,
            Expr::Bin(bin) => &mut bin.left,
            Expr::Member(member) => &mut member.obj,
            Expr::Paren(paren) => &mut paren.expr,
            Expr::Seq(seq) => seq.exprs.first_mut()?,
            _ => break,
        };
    }
    let Expr::Assign(assign) = first else {
        return None;
    };
    let AssignTarget::Simple(SimpleAssignTarget::Ident(binding)) = &assign.left else {
        return None;
    };
    if assign.op != AssignOp::Assign {
        return None;
    }
    let index = vars.decls.iter().position(
        |decl| matches!(&decl.name, Pat::Ident(id) if id.id.to_id() == binding.id.to_id()),
    )?;
    let mut references = MemoReferences {
        bindings: vars
            .decls
            .iter()
            .filter_map(|decl| decl.name.as_ident().map(|binding| binding.id.to_id()))
            .collect(),
        found: false,
    };
    assign.right.visit_with(&mut references);
    if references.found {
        return None;
    }

    let value = assign.right.take();
    *first = binding.id.clone().into();
    let decl = vars.decls.remove(index);
    if vars.decls.is_empty() {
        body.stmts.remove(0);
    }
    Some((
        Param {
            span: decl.span,
            decorators: Vec::new(),
            pat: decl.name,
        },
        value,
    ))
}

struct MemoReferences {
    bindings: FxHashSet<Id>,
    found: bool,
}

impl Visit for MemoReferences {
    noop_visit_type!();

    fn visit_ident(&mut self, ident: &Ident) {
        self.found |= self.bindings.contains(&ident.to_id());
    }
}

#[derive(Default)]
struct NeedsReceiver(bool);

impl Visit for NeedsReceiver {
    noop_visit_type!();

    fn visit_function(&mut self, _: &Function) {}

    fn visit_constructor(&mut self, _: &Constructor) {}

    fn visit_this_expr(&mut self, _: &ThisExpr) {
        self.0 = true;
    }

    fn visit_super(&mut self, _: &Super) {
        self.0 = true;
    }
}
