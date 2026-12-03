use std::iter;

use rustc_hash::FxHashMap;
use swc_atoms::Atom;
use swc_common::{errors::HANDLER, util::take::Take, Mark, Span, Spanned, SyntaxContext, DUMMY_SP};
use swc_ecma_ast::*;
use swc_ecma_transforms_base::helper;
use swc_ecma_utils::{alias_ident_for, alias_if_required, quote_ident, ExprFactory};
use swc_ecma_visit::{noop_visit_mut_type, VisitMut, VisitMutWith};

use super::Config;
use crate::{
    optional_chaining_impl::optional_chaining_impl,
    temporary_vars::{
        declare_inline_temps, visit_mut_temp_scopes, ScopedVisitor, TempScope, TempVarVisitor,
    },
};

pub(super) struct Private {
    pub mark: Mark,
    pub class_name: Ident,
    pub ident: FxHashMap<Atom, PrivateKind>,
}

pub(super) struct PrivateRecord(Vec<Private>);

impl PrivateRecord {
    pub fn new() -> Self {
        PrivateRecord(Vec::new())
    }

    pub fn curr_class(&self) -> &Ident {
        &self.0.last().unwrap().class_name
    }

    pub fn cur_mark(&self) -> Mark {
        self.0.last().unwrap().mark
    }

    pub fn push(&mut self, p: Private) {
        self.0.push(p)
    }

    pub fn pop(&mut self) {
        self.0.pop();
    }

    pub fn get(&self, span: Span, name: &Atom) -> (Mark, PrivateKind, &Ident) {
        for p in self.0.iter().rev() {
            if let Some(kind) = p.ident.get(name) {
                return (p.mark, *kind, &p.class_name);
            }
        }

        let error = format!("private name #{name} is not defined.");
        HANDLER.with(|handler| handler.struct_span_err(span, &error).emit());
        (Mark::root(), PrivateKind::default(), &self.0[0].class_name)
    }
}

#[derive(Copy, Clone, PartialEq, Default, Eq)]
pub(super) struct PrivateKind {
    pub is_static: bool,
    pub is_method: bool,
    pub has_getter: bool,
    pub has_setter: bool,
}

impl PrivateKind {
    fn is_readonly(&self) -> bool {
        self.is_method && !self.has_setter
    }

    fn is_writeonly(&self) -> bool {
        // a private method can still be read
        self.is_method && !self.has_getter && self.has_setter
    }

    fn is_method(&self) -> bool {
        self.is_method && !self.has_getter && !self.has_setter
    }
}

/// Lowers private brand checks (`#x in obj`).
pub(super) struct BrandCheckHandler<'a> {
    pub private: &'a PrivateRecord,
    /// When `true`, private members are stored as own properties keyed by
    /// the value of `_x` (`privateFieldsAsProperties`), so the brand check
    /// becomes an own-property check instead of a `WeakMap` / `WeakSet`
    /// lookup.
    pub private_as_properties: bool,
    /// Used to refer to the global `Object` even when a local binding named
    /// `Object` is in scope.
    pub unresolved_mark: Mark,
}

impl VisitMut for BrandCheckHandler<'_> {
    noop_visit_mut_type!(fail);

    fn visit_mut_expr(&mut self, e: &mut Expr) {
        e.visit_mut_children_with(self);

        match e {
            Expr::Bin(BinExpr {
                span,
                op: op!("in"),
                left,
                right,
            }) if left.is_private_name() => {
                let n = left.as_private_name().unwrap();
                if let Expr::Ident(right) = &**right {
                    let curr_class = self.private.curr_class();
                    if curr_class.sym == right.sym && curr_class.ctxt == right.ctxt {
                        *e = BinExpr {
                            span: *span,
                            op: op!("==="),
                            left: curr_class.clone().into(),
                            right: right.clone().into(),
                        }
                        .into();
                        return;
                    }
                }

                let (mark, kind, class_name) = self.private.get(n.span, &n.name);

                if mark == Mark::root() {
                    return;
                }

                if kind.is_static {
                    *e = BinExpr {
                        span: *span,
                        op: op!("==="),
                        left: right.take(),
                        right: class_name.clone().into(),
                    }
                    .into();
                    return;
                }

                let weak_coll_ident = Ident::new(
                    format!("_{}", n.name).into(),
                    n.span,
                    SyntaxContext::empty().apply_mark(mark),
                );

                if self.private_as_properties {
                    // `_x` is a property key here, so check for an own
                    // property: `Object.prototype.
                    // hasOwnProperty.call(obj, _x)`.
                    *e = CallExpr {
                        span: *span,
                        callee: quote_ident!(
                            SyntaxContext::empty().apply_mark(self.unresolved_mark),
                            "Object"
                        )
                        .make_member(quote_ident!("prototype"))
                        .make_member(quote_ident!("hasOwnProperty"))
                        .make_member(quote_ident!("call"))
                        .as_callee(),
                        args: vec![right.take().as_arg(), weak_coll_ident.as_arg()],
                        ..Default::default()
                    }
                    .into();
                    return;
                }

                *e = CallExpr {
                    span: *span,
                    callee: weak_coll_ident.make_member(quote_ident!("has")).as_callee(),
                    args: vec![right.take().as_arg()],

                    ..Default::default()
                }
                .into();
            }

            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PrivateAccessType {
    Get,
    GetWithReceiver,
    DestructureSet,
    Update,
}

pub(super) struct PrivateAccessVisitor<'a> {
    vars: Vec<VarDeclarator>,
    temp_scope: TempScope,
    private: &'a PrivateRecord,
    c: Config,
    unresolved_mark: Mark,
}

impl ScopedVisitor for PrivateAccessVisitor<'_> {
    fn temp_scope(&mut self) -> &mut TempScope {
        &mut self.temp_scope
    }
}

impl TempVarVisitor for PrivateAccessVisitor<'_> {
    fn temp_vars(&mut self) -> &mut Vec<VarDeclarator> {
        &mut self.vars
    }
}

// super.#sdsa is invalid
impl VisitMut for PrivateAccessVisitor<'_> {
    noop_visit_mut_type!(fail);

    visit_mut_temp_scopes!();

    fn visit_mut_arrow_function_body(&mut self, body: &mut ArrowFunctionBody) {
        self.visit_arrow_body_with_temps(body);
    }

    fn visit_mut_function_body(&mut self, body: &mut FunctionBody) {
        self.visit_stmts_with_temps(&mut body.stmts);
    }

    fn visit_mut_expr(&mut self, e: &mut Expr) {
        if self.temp_scope == TempScope::Inline {
            // Keep the chain and its private receiver in one evaluation.
            let (_, vars) = self.collect_inline_temps(|visitor| visitor.visit_mut_expr(e));
            declare_inline_temps(e, vars);
            return;
        }

        if let Expr::OptChain(opt) = e {
            let is_private_access = match &*opt.base {
                OptChainBase::Member(MemberExpr {
                    prop: MemberProp::PrivateName(..),
                    ..
                }) => true,
                OptChainBase::Call(OptCall { callee, .. }) => matches!(
                    &**callee,
                    Expr::Member(MemberExpr {
                        prop: MemberProp::PrivateName(..),
                        ..
                    })
                ),
                _ => false,
            };

            if is_private_access {
                let mut v = optional_chaining_impl(
                    crate::optional_chaining_impl::Config {
                        no_document_all: self.c.no_document_all,
                        pure_getter: self.c.pure_getter,
                    },
                    self.unresolved_mark,
                );
                e.visit_mut_with(&mut v);
                assert!(!e.is_opt_chain(), "optional chaining should be removed");
                self.vars.extend(v.take_vars());
            }
        }

        if self.c.private_as_properties {
            if let Expr::Member(MemberExpr {
                span,
                obj,
                prop: MemberProp::PrivateName(n),
            }) = e
            {
                obj.visit_mut_children_with(self);
                let (mark, _, _) = self.private.get(n.span, &n.name);
                let ident = Ident::new(
                    format!("_{}", n.name).into(),
                    n.span,
                    SyntaxContext::empty().apply_mark(mark),
                );

                *e = CallExpr {
                    callee: helper!(class_private_field_loose_base),
                    span: *span,
                    args: vec![obj.take().as_arg(), ident.clone().as_arg()],
                    ..Default::default()
                }
                .computed_member(ident)
                .into();
            } else {
                e.visit_mut_children_with(self)
            }
            return;
        }

        match e {
            Expr::Update(UpdateExpr { arg, .. }) => {
                let Expr::Member(member) = &mut **arg else {
                    arg.visit_mut_with(self);
                    return;
                };

                member.visit_mut_children_with(self);
                **arg = self
                    .convert_private_member(member, PrivateAccessType::Update, None)
                    .0;
            }

            Expr::Assign(AssignExpr {
                span,
                left,
                op,
                right,
            }) if left.as_simple().is_some() && left.as_simple().unwrap().is_member() => {
                let mut left: MemberExpr = left.take().expect_simple().expect_member();
                left.visit_mut_with(self);
                right.visit_mut_with(self);

                let n = match &left.prop {
                    MemberProp::PrivateName(n) => n.clone(),
                    _ => {
                        *e = AssignExpr {
                            span: *span,
                            left: left.into(),
                            op: *op,
                            right: right.take(),
                        }
                        .into();

                        return;
                    }
                };

                let obj = left.obj.clone();

                let (mark, kind, class_name) = self.private.get(n.span, &n.name);
                if mark == Mark::root() {
                    return;
                }

                let ident = Ident::new(
                    format!("_{}", n.name).into(),
                    n.span,
                    SyntaxContext::empty().apply_mark(mark),
                );

                let var = alias_ident_for(&obj, "_ref");

                let this = if matches!(*obj, Expr::This(..)) {
                    Box::new(ThisExpr { span: DUMMY_SP }.into())
                } else if *op == op!("=") {
                    obj
                } else {
                    self.vars.push(VarDeclarator {
                        span: DUMMY_SP,
                        name: var.clone().into(),
                        init: None,
                        definite: false,
                    });
                    Box::new(
                        AssignExpr {
                            span: obj.span(),
                            left: var.clone().into(),
                            op: op!("="),
                            right: obj,
                        }
                        .into(),
                    )
                };

                let value = if *op == op!("=") {
                    right.take()
                } else {
                    let left = self
                        .convert_private_member(&mut left, PrivateAccessType::Get, Some(var))
                        .0;

                    Box::new(
                        BinExpr {
                            span: DUMMY_SP,
                            left: Box::new(left),
                            op: op.to_update().unwrap(),
                            right: right.take(),
                        }
                        .into(),
                    )
                };

                if kind.is_static {
                    *e = CallExpr {
                        span: DUMMY_SP,
                        callee: helper!(class_static_private_field_spec_set),
                        args: vec![
                            this.as_arg(),
                            class_name.clone().as_arg(),
                            ident.as_arg(),
                            value.as_arg(),
                        ],

                        ..Default::default()
                    }
                    .into();
                } else if kind.is_readonly() {
                    let err = CallExpr {
                        span: DUMMY_SP,
                        callee: helper!(read_only_error),
                        args: vec![format!("#{}", n.name).as_arg()],
                        ..Default::default()
                    }
                    .into();
                    *e = SeqExpr {
                        span: *span,
                        exprs: vec![this, value, err],
                    }
                    .into();
                } else {
                    let set = helper!(class_private_field_set);

                    *e = CallExpr {
                        span: DUMMY_SP,
                        callee: set,
                        args: vec![this.as_arg(), ident.as_arg(), value.as_arg()],

                        ..Default::default()
                    }
                    .into();
                }
            }

            Expr::Assign(AssignExpr {
                left: AssignTarget::Pat(left),

                right,
                ..
            }) => {
                right.visit_mut_with(self);
                left.visit_mut_with(self);
            }

            // Actually this is a call and we should bind `this`.
            Expr::TaggedTpl(TaggedTpl { span, tag, tpl, .. }) if tag.is_member() => {
                let mut tag = tag.take().member().unwrap();
                tag.visit_mut_with(self);
                tpl.visit_mut_with(self);

                let (expr, this) =
                    self.convert_private_member(&mut tag, PrivateAccessType::GetWithReceiver, None);

                if let Some(this) = this {
                    *e = TaggedTpl {
                        span: *span,
                        tag: CallExpr {
                            span: DUMMY_SP,
                            callee: expr.make_member(quote_ident!("bind")).as_callee(),
                            args: vec![this.as_arg()],
                            ..Default::default()
                        }
                        .into(),
                        tpl: tpl.take(),
                        ..Default::default()
                    }
                    .into();
                } else {
                    *e = TaggedTpl {
                        span: *span,
                        tag: Box::new(expr),
                        tpl: tpl.take(),
                        ..Default::default()
                    }
                    .into();
                }
            }

            Expr::Call(CallExpr {
                span,
                callee: Callee::Expr(callee),
                args,
                ..
            }) if callee.is_member() => {
                let mut callee = callee.take().member().unwrap();
                callee.visit_mut_with(self);
                args.visit_mut_with(self);

                let (expr, this) = self.convert_private_member(
                    &mut callee,
                    PrivateAccessType::GetWithReceiver,
                    None,
                );
                if let Some(this) = this {
                    *e = CallExpr {
                        span: *span,
                        callee: expr.make_member(quote_ident!("call")).as_callee(),
                        args: iter::once(this.as_arg()).chain(args.take()).collect(),
                        ..Default::default()
                    }
                    .into();
                } else {
                    *e = CallExpr {
                        span: *span,
                        callee: expr.as_callee(),
                        args: args.take(),
                        ..Default::default()
                    }
                    .into();
                }
            }

            Expr::Member(member_expr) => {
                member_expr.visit_mut_children_with(self);
                *e = self
                    .convert_private_member(member_expr, PrivateAccessType::Get, None)
                    .0;
            }

            _ => e.visit_mut_children_with(self),
        };
    }

    fn visit_mut_simple_assign_target(&mut self, e: &mut SimpleAssignTarget) {
        if let SimpleAssignTarget::OptChain(opt) = e {
            let is_private_access = match &*opt.base {
                OptChainBase::Member(MemberExpr {
                    prop: MemberProp::PrivateName(..),
                    ..
                }) => true,
                OptChainBase::Call(OptCall { callee, .. }) => matches!(
                    &**callee,
                    Expr::Member(MemberExpr {
                        prop: MemberProp::PrivateName(..),
                        ..
                    })
                ),
                _ => false,
            };

            if is_private_access {
                let mut v = optional_chaining_impl(
                    crate::optional_chaining_impl::Config {
                        no_document_all: self.c.no_document_all,
                        pure_getter: self.c.pure_getter,
                    },
                    self.unresolved_mark,
                );
                e.visit_mut_with(&mut v);
                assert!(!e.is_opt_chain(), "optional chaining should be removed");
                self.vars.extend(v.take_vars());
            }
        }

        if self.c.private_as_properties {
            if let SimpleAssignTarget::Member(MemberExpr {
                span,
                obj,
                prop: MemberProp::PrivateName(n),
            }) = e
            {
                obj.visit_mut_children_with(self);
                let (mark, _, _) = self.private.get(n.span, &n.name);
                let ident = Ident::new(
                    format!("_{}", n.name).into(),
                    n.span,
                    SyntaxContext::empty().apply_mark(mark),
                );

                *e = CallExpr {
                    callee: helper!(class_private_field_loose_base),
                    span: *span,
                    args: vec![obj.take().as_arg(), ident.clone().as_arg()],
                    ..Default::default()
                }
                .computed_member(ident)
                .into();
            } else {
                e.visit_mut_children_with(self)
            }
            return;
        }

        e.visit_mut_children_with(self)
    }

    fn visit_mut_pat(&mut self, p: &mut Pat) {
        if self.c.private_as_properties {
            p.visit_mut_children_with(self);
            return;
        }

        let Pat::Expr(expr) = p else {
            p.visit_mut_children_with(self);
            return;
        };
        let Expr::Member(member) = &mut **expr else {
            expr.visit_mut_with(self);
            return;
        };

        member.visit_mut_children_with(self);
        **expr = self
            .convert_private_member(member, PrivateAccessType::DestructureSet, None)
            .0;
    }
}

pub(super) fn visit_private_accesses<'a>(
    node: &mut impl VisitMutWith<PrivateAccessVisitor<'a>>,
    private: &'a PrivateRecord,
    config: Config,
    unresolved_mark: Mark,
    temp_scope: TempScope,
) -> Vec<VarDeclarator> {
    let mut priv_visitor = PrivateAccessVisitor {
        private,
        vars: Vec::new(),
        temp_scope,
        c: config,
        unresolved_mark,
    };

    node.visit_mut_with(&mut priv_visitor);

    priv_visitor.vars
}

impl PrivateAccessVisitor<'_> {
    /// Lowers a member whose child expressions have already been visited.
    /// Child expressions retain their own access modes. `access_type` applies
    /// only to this member.
    ///
    /// `GetWithReceiver` also returns a receiver for a call or tagged
    /// template. A compound assignment can reuse `obj_alias` for its read.
    fn convert_private_member(
        &mut self,
        e: &mut MemberExpr,
        access_type: PrivateAccessType,
        obj_alias: Option<Ident>,
    ) -> (Expr, Option<Expr>) {
        let n = match &e.prop {
            MemberProp::PrivateName(n) => n,
            _ => return (e.take().into(), None),
        };

        let obj = e.obj.take();

        let (mark, kind, class_name) = self.private.get(n.span, &n.name);
        if mark == Mark::root() {
            return (Expr::dummy(), None);
        }

        let method_name = Ident::new(
            if n.name.is_reserved_in_any() {
                format!("__{}", n.name).into()
            } else {
                n.name.clone()
            },
            n.span,
            SyntaxContext::empty().apply_mark(mark),
        );
        let ident = Ident::new(
            format!("_{}", n.name).into(),
            n.span,
            SyntaxContext::empty().apply_mark(mark),
        );

        if kind.is_static {
            match access_type {
                PrivateAccessType::DestructureSet => {
                    let set = helper!(class_static_private_field_destructure);

                    return (
                        CallExpr {
                            span: DUMMY_SP,
                            callee: set,
                            args: vec![obj.as_arg(), class_name.clone().as_arg(), ident.as_arg()],
                            ..Default::default()
                        }
                        .make_member(quote_ident!("value"))
                        .into(),
                        None,
                    );
                }
                PrivateAccessType::Update => {
                    let set = helper!(class_static_private_field_update);

                    return (
                        CallExpr {
                            span: DUMMY_SP,
                            callee: set,
                            args: vec![obj.as_arg(), class_name.clone().as_arg(), ident.as_arg()],

                            ..Default::default()
                        }
                        .make_member(quote_ident!("value"))
                        .into(),
                        None,
                    );
                }
                _ => {}
            }

            let receiver = (access_type == PrivateAccessType::GetWithReceiver)
                .then(|| class_name.clone().into());
            if kind.is_method() {
                let h = helper!(class_static_private_method_get);

                return (
                    CallExpr {
                        span: DUMMY_SP,
                        callee: h,
                        args: vec![
                            obj.as_arg(),
                            class_name.clone().as_arg(),
                            method_name.as_arg(),
                        ],
                        ..Default::default()
                    }
                    .into(),
                    receiver,
                );
            }

            let get = helper!(class_static_private_field_spec_get);

            (
                CallExpr {
                    span: DUMMY_SP,
                    callee: get,
                    args: vec![obj.as_arg(), class_name.clone().as_arg(), ident.as_arg()],
                    ..Default::default()
                }
                .into(),
                receiver,
            )
        } else {
            match access_type {
                PrivateAccessType::DestructureSet => {
                    let set = helper!(class_private_field_destructure);

                    (
                        CallExpr {
                            span: DUMMY_SP,
                            callee: set,
                            args: vec![obj.as_arg(), ident.as_arg()],

                            ..Default::default()
                        }
                        .make_member(quote_ident!("value"))
                        .into(),
                        None,
                    )
                }
                PrivateAccessType::Update => {
                    let set = helper!(class_private_field_update);

                    (
                        CallExpr {
                            span: DUMMY_SP,
                            callee: set,
                            args: vec![obj.as_arg(), ident.as_arg()],

                            ..Default::default()
                        }
                        .make_member(quote_ident!("value"))
                        .into(),
                        None,
                    )
                }

                PrivateAccessType::Get | PrivateAccessType::GetWithReceiver
                    if kind.is_writeonly() =>
                {
                    let helper = helper!(write_only_error);
                    let expr = Box::new(
                        CallExpr {
                            span: DUMMY_SP,
                            callee: helper,
                            args: vec![format!("#{}", n.name).as_arg()],
                            ..Default::default()
                        }
                        .into(),
                    );
                    let receiver =
                        (access_type == PrivateAccessType::GetWithReceiver).then(|| (*obj).clone());
                    (
                        SeqExpr {
                            span: DUMMY_SP,
                            exprs: vec![obj, expr],
                        }
                        .into(),
                        receiver,
                    )
                }

                PrivateAccessType::Get | PrivateAccessType::GetWithReceiver => {
                    let get = if kind.is_method() {
                        helper!(class_private_method_get)
                    } else {
                        helper!(class_private_field_get)
                    };

                    let (obj, receiver) = if access_type == PrivateAccessType::GetWithReceiver {
                        let (obj, receiver) = self.memoize_call_receiver(obj);
                        (obj, Some(receiver))
                    } else {
                        let obj = match obj_alias {
                            Some(alias) if !obj.is_this() => Box::new(alias.into()),
                            _ => obj,
                        };
                        (obj, None)
                    };
                    let args = if kind.is_method() {
                        vec![obj.as_arg(), ident.as_arg(), method_name.as_arg()]
                    } else {
                        vec![obj.as_arg(), ident.as_arg()]
                    };
                    (
                        CallExpr {
                            span: DUMMY_SP,
                            callee: get,
                            args,
                            ..Default::default()
                        }
                        .into(),
                        receiver,
                    )
                }
            }
        }
    }

    /// A call uses the object both to read the member and as its receiver.
    fn memoize_call_receiver(&mut self, obj: Box<Expr>) -> (Box<Expr>, Expr) {
        if let Expr::This(this) = &*obj {
            let receiver = (*this).into();
            return (obj, receiver);
        }
        let (receiver, needs_alias) = alias_if_required(&obj, "_ref");
        let obj = if needs_alias {
            self.vars.push(VarDeclarator {
                span: DUMMY_SP,
                name: receiver.clone().into(),
                init: None,
                definite: false,
            });
            Box::new(
                AssignExpr {
                    span: DUMMY_SP,
                    left: receiver.clone().into(),
                    op: op!("="),
                    right: obj,
                }
                .into(),
            )
        } else {
            obj
        };
        (obj, receiver.into())
    }
}

/// only getter and setter in same scope could coexist
pub(super) fn dup_private_method(kind: &PrivateKind, method: &PrivateMethod) -> bool {
    if !kind.is_method || kind.is_static != method.is_static || method.kind == MethodKind::Method {
        return true;
    }

    !matches!(
        (method.kind, kind.has_getter, kind.has_setter),
        (MethodKind::Getter, false, true) | (MethodKind::Setter, true, false)
    )
}
