use std::mem;

use rustc_hash::FxHashMap;
use swc_atoms::{atom, Atom};
use swc_common::{
    errors::HANDLER, source_map::PURE_SP, util::take::Take, Mark, Span, Spanned, SyntaxContext,
    DUMMY_SP,
};
use swc_ecma_ast::*;
use swc_ecma_transforms_base::{helper, perf::Check};
use swc_ecma_transforms_classes::super_field::SuperFieldAccessFolder;
use swc_ecma_transforms_macros::fast_path;
use swc_ecma_utils::{
    alias_ident_for, alias_if_required, constructor::inject_after_super,
    default_constructor_with_span, is_literal, prepend_stmt, private_ident, quote_ident,
    replace_ident, ExprFactory, IdentUsageFinder, ModuleItemLike, StmtLike,
};
use swc_ecma_visit::{
    noop_visit_mut_type, noop_visit_type, visit_mut_pass, Visit, VisitMut, VisitMutWith, VisitWith,
};

use self::{
    class_name_tdz::ClassNameTdzFolder,
    member_init::{MemberInit, MemberInitRecord, PrivAccessor, PrivMethod, PrivProp, PubProp},
    private_field::{
        dup_private_method, visit_private_accesses, BrandCheckHandler, Private, PrivateKind,
        PrivateRecord,
    },
    this_in_static::{PropExprFolder, PropExprRewrite},
    used_name::UsedNameCollector,
};
use crate::temporary_vars::{visit_arrow_body, visit_mut_temp_scopes, ScopedVisitor, TempScope};

mod class_name_tdz;
mod member_init;
mod private_field;
mod this_in_static;
mod used_name;

///
///
///
///
/// # Impl note
///
/// We use custom helper to handle export default class
pub fn class_properties(config: Config, unresolved_mark: Mark) -> impl Pass {
    visit_mut_pass(ClassProperties {
        c: config,
        private: PrivateRecord::new(),
        extra: ClassExtra::default(),
        temp_scope: TempScope::default(),
        unresolved_mark,
        in_loop: false,
    })
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Config {
    pub private_as_properties: bool,
    pub set_public_fields: bool,
    pub constant_super: bool,
    pub no_document_all: bool,
    pub pure_getter: bool,
}

struct ClassProperties {
    extra: ClassExtra,
    c: Config,
    private: PrivateRecord,
    temp_scope: TempScope,
    unresolved_mark: Mark,
    /// `true` when the current code can run more than once in the same
    /// function scope, because it is in the body of a loop.
    ///
    /// Each evaluation of a class creates new private names. In a loop, the
    /// storage of the private names must be declared with `let`. A `var`
    /// would be shared by all iterations, so the methods of a class from an
    /// earlier iteration would use the storage of the last class.
    in_loop: bool,
}

impl ScopedVisitor for ClassProperties {
    fn temp_scope(&mut self) -> &mut TempScope {
        &mut self.temp_scope
    }
}

#[derive(Default)]
struct ClassExtra {
    lets: Vec<VarDeclarator>,
    vars: Vec<VarDeclarator>,
    stmts: Vec<Stmt>,
}

impl ClassExtra {
    fn is_empty(&self) -> bool {
        self.vars.is_empty() && self.lets.is_empty() && self.stmts.is_empty()
    }

    fn prepend_with<T: StmtLike>(self, stmts: &mut Vec<T>) {
        if !self.vars.is_empty() {
            prepend_stmt(
                stmts,
                T::from(Stmt::from(VarDecl {
                    span: DUMMY_SP,
                    kind: VarDeclKind::Var,
                    decls: self.vars,
                    ..Default::default()
                })),
            )
        }

        if !self.lets.is_empty() {
            prepend_stmt(
                stmts,
                T::from(Stmt::from(VarDecl {
                    span: DUMMY_SP,
                    kind: VarDeclKind::Let,
                    decls: self.lets,
                    ..Default::default()
                })),
            )
        }

        stmts.extend(self.stmts.into_iter().map(|stmt| stmt.into()))
    }

    fn merge_with<T: StmtLike>(self, stmts: &mut Vec<T>, class: T) {
        if !self.vars.is_empty() {
            stmts.push(T::from(Stmt::from(VarDecl {
                span: DUMMY_SP,
                kind: VarDeclKind::Var,
                decls: self.vars,
                ..Default::default()
            })))
        }

        if !self.lets.is_empty() {
            stmts.push(T::from(
                VarDecl {
                    span: DUMMY_SP,
                    kind: VarDeclKind::Let,
                    decls: self.lets,
                    ..Default::default()
                }
                .into(),
            ));
        }

        stmts.push(class);

        stmts.extend(self.stmts.into_iter().map(|stmt| stmt.into()))
    }
}

impl Take for ClassExtra {
    fn dummy() -> Self {
        Self::default()
    }
}

#[fast_path(ShouldWork)]
impl VisitMut for ClassProperties {
    noop_visit_mut_type!(fail);

    visit_mut_temp_scopes!();

    fn visit_mut_module_items(&mut self, n: &mut Vec<ModuleItem>) {
        self.with_temp_scope(TempScope::StatementList, |visitor| {
            visitor.visit_mut_stmt_like(n)
        });

        self.extra.take().prepend_with(n)
    }

    fn visit_mut_stmts(&mut self, n: &mut Vec<Stmt>) {
        let old = self.extra.take();
        self.with_temp_scope(TempScope::StatementList, |visitor| {
            visitor.visit_mut_stmt_like(n)
        });

        self.extra.take().prepend_with(n);

        self.extra = old;
    }

    fn visit_mut_function(&mut self, n: &mut Function) {
        let old = mem::replace(&mut self.in_loop, false);
        n.visit_mut_children_with(self);
        self.in_loop = old;
    }

    fn visit_mut_constructor(&mut self, n: &mut Constructor) {
        let old = mem::replace(&mut self.in_loop, false);
        n.visit_mut_children_with(self);
        self.in_loop = old;
    }

    fn visit_mut_for_stmt(&mut self, n: &mut ForStmt) {
        n.init.visit_mut_with(self);
        n.test.visit_mut_with(self);
        n.update.visit_mut_with(self);
        self.visit_mut_loop_body(&mut n.body);
    }

    fn visit_mut_for_in_stmt(&mut self, n: &mut ForInStmt) {
        n.left.visit_mut_with(self);
        n.right.visit_mut_with(self);
        self.visit_mut_loop_body(&mut n.body);
    }

    fn visit_mut_for_of_stmt(&mut self, n: &mut ForOfStmt) {
        n.left.visit_mut_with(self);
        n.right.visit_mut_with(self);
        self.visit_mut_loop_body(&mut n.body);
    }

    fn visit_mut_while_stmt(&mut self, n: &mut WhileStmt) {
        n.test.visit_mut_with(self);
        self.visit_mut_loop_body(&mut n.body);
    }

    fn visit_mut_do_while_stmt(&mut self, n: &mut DoWhileStmt) {
        self.visit_mut_loop_body(&mut n.body);
        n.test.visit_mut_with(self);
    }

    fn visit_mut_arrow_function_body(&mut self, body: &mut ArrowFunctionBody) {
        let old_in_loop = mem::replace(&mut self.in_loop, false);
        match body {
            ArrowFunctionBody::Expr(expr) if expr.is_class() => {
                let ClassExpr { ident, class } = expr.take().class().unwrap();

                let mut stmts = Vec::new();
                let ident = ident.unwrap_or_else(|| private_ident!("_class"));
                let (decl, extra) = self.visit_mut_class_as_decl(ident.clone(), class);

                extra.merge_with(&mut stmts, decl.into());

                stmts.push(
                    ReturnStmt {
                        span: DUMMY_SP,
                        arg: Some(ident.into()),
                    }
                    .into(),
                );

                *body = ArrowFunctionBody::FunctionBody(FunctionBody {
                    span: DUMMY_SP,
                    stmts,
                });
            }
            _ => visit_arrow_body(body, self, |visitor, expr| {
                let outer = visitor.extra.take();
                expr.visit_mut_with(visitor);
                let extra = mem::replace(&mut visitor.extra, outer);
                let mut stmts = Vec::new();
                extra.prepend_with(&mut stmts);
                stmts
            }),
        };
        self.in_loop = old_in_loop;
    }

    fn visit_mut_expr(&mut self, expr: &mut Expr) {
        if let Expr::Class(ClassExpr {
            ident: orig_ident,
            class,
        }) = expr
        {
            let ident = private_ident!(orig_ident
                .clone()
                .map(|id| Atom::from(format!("_{}", id.sym)))
                .unwrap_or(atom!("_class")));
            let (decl, ClassExtra { lets, vars, stmts }) =
                self.visit_mut_class_with_name(ident.clone(), orig_ident.as_ref(), class.take());

            let class = ClassExpr {
                ident: orig_ident.clone(),
                class: decl.class,
            }
            .into();
            if vars.is_empty() && lets.is_empty() && stmts.is_empty() {
                *expr = class;
                return;
            }

            let mut exprs = Vec::new();

            for mut var in vars {
                let init = var.init.take();
                if let Some(init) = init {
                    exprs.push(
                        AssignExpr {
                            span: var.span,
                            op: op!("="),
                            left: var.name.clone().try_into().unwrap(),
                            right: init,
                        }
                        .into(),
                    )
                }
                self.extra.vars.push(var);
            }

            for mut var in lets {
                let init = var.init.take();
                if let Some(init) = init {
                    exprs.push(
                        AssignExpr {
                            span: var.span,
                            op: op!("="),
                            left: var.name.clone().try_into().unwrap(),
                            right: init,
                        }
                        .into(),
                    )
                }
                self.extra.lets.push(var);
            }

            let mut extra_value = false;
            if !stmts.is_empty() {
                extra_value = true;
                let decl = VarDeclarator {
                    span: DUMMY_SP,
                    name: ident.clone().into(),
                    init: None,
                    definite: false,
                };
                if self.in_loop {
                    self.extra.lets.push(decl);
                } else {
                    self.extra.vars.push(decl);
                }
                exprs.push(
                    AssignExpr {
                        span: DUMMY_SP,
                        left: ident.clone().into(),
                        op: op!("="),
                        right: class.into(),
                    }
                    .into(),
                );
            } else {
                exprs.push(class.into());
            }

            for mut stmt in stmts {
                if let Some(orig_ident) = orig_ident {
                    replace_ident(&mut stmt, orig_ident.clone().into(), &ident);
                }
                match stmt {
                    Stmt::Expr(e) => exprs.push(e.expr),
                    Stmt::Decl(Decl::Var(v)) => {
                        let is_let = v.kind == VarDeclKind::Let;
                        for mut decl in v.decls {
                            let init = decl.init.take();

                            if let Some(init) = init {
                                exprs.push(
                                    AssignExpr {
                                        span: decl.span,
                                        op: op!("="),
                                        left: decl.name.clone().try_into().unwrap(),
                                        right: init,
                                    }
                                    .into(),
                                )
                            }

                            if is_let {
                                self.extra.lets.push(decl)
                            } else {
                                self.extra.vars.push(decl)
                            }
                        }
                    }
                    _ => self.extra.stmts.push(stmt),
                }
            }

            if extra_value {
                exprs.push(Box::new(ident.into()))
            }

            *expr = SeqExpr {
                span: DUMMY_SP,
                exprs,
            }
            .into()
        } else {
            expr.visit_mut_children_with(self);
        };
    }
}

impl ClassProperties {
    /// Visits the body of a loop with [`ClassProperties::in_loop`] set.
    ///
    /// When the body is not a block, the declarations created for a class in
    /// the body are put in a new block, so that each iteration gets them.
    fn visit_mut_loop_body(&mut self, body: &mut Box<Stmt>) {
        let old_in_loop = mem::replace(&mut self.in_loop, true);

        if body.is_block() {
            body.visit_mut_with(self);
        } else {
            let outer = self.extra.take();
            body.visit_mut_with(self);
            let extra = mem::replace(&mut self.extra, outer);

            if !extra.is_empty() {
                let mut stmts = vec![*body.take()];
                extra.prepend_with(&mut stmts);
                **body = BlockStmt {
                    stmts,
                    ..Default::default()
                }
                .into();
            }
        }

        self.in_loop = old_in_loop;
    }

    /// Adds a declaration of a variable that stores a value of one evaluation
    /// of a class, for example the storage of a private name.
    ///
    /// In a loop, the declaration is pushed to `storage_lets`. These
    /// declarations are put before all other declarations in `lets`, because
    /// a hoisted computed key can use the storage (for example `[#x in obj]`).
    /// Their initializers have no side effects, so the move is safe.
    fn push_class_storage(
        &self,
        vars: &mut Vec<VarDeclarator>,
        storage_lets: &mut Vec<VarDeclarator>,
        decl: VarDeclarator,
    ) {
        if self.in_loop {
            storage_lets.push(decl);
        } else {
            vars.push(decl);
        }
    }

    fn lowered_field_scope(&self, is_static: bool) -> TempScope {
        // Static initializers run during class evaluation. An instance
        // initializer runs later, once for each construction.
        if is_static {
            self.temp_scope
        } else {
            TempScope::Inline
        }
    }

    fn visit_mut_stmt_like<T>(&mut self, stmts: &mut Vec<T>)
    where
        T: StmtLike + ModuleItemLike + VisitMutWith<Self> + From<Stmt>,
    {
        let mut buf = Vec::with_capacity(stmts.len());

        for stmt in stmts.drain(..) {
            match T::try_into_stmt(stmt) {
                Err(node) => match node.try_into_module_decl() {
                    Ok(mut decl) => {
                        match decl {
                            ModuleDecl::ExportDefaultDecl(ExportDefaultDecl {
                                span,
                                decl: DefaultDecl::Class(ClassExpr { ident, class }),
                                ..
                            }) => {
                                let ident = ident.unwrap_or_else(|| private_ident!("_class"));

                                let (decl, extra) =
                                    self.visit_mut_class_as_decl(ident.clone(), class);

                                extra.merge_with(&mut buf, T::from(decl.into()));

                                buf.push(
                                    match T::try_from_module_decl(
                                        NamedExport {
                                            span,
                                            specifiers: vec![ExportNamedSpecifier {
                                                span: DUMMY_SP,
                                                orig: ModuleExportName::Ident(ident),
                                                exported: Some(ModuleExportName::Ident(
                                                    private_ident!("default"),
                                                )),
                                                is_type_only: false,
                                            }
                                            .into()],
                                            src: None,
                                            type_only: false,
                                            with: None,
                                        }
                                        .into(),
                                    ) {
                                        Ok(t) => t,
                                        Err(..) => unreachable!(),
                                    },
                                );
                            }
                            ModuleDecl::ExportDecl(ExportDecl {
                                span,
                                decl:
                                    Decl::Class(ClassDecl {
                                        ident,
                                        declare: false,
                                        class,
                                    }),
                                ..
                            }) => {
                                let (decl, extra) = self.visit_mut_class_as_decl(ident, class);
                                extra.merge_with(
                                    &mut buf,
                                    match T::try_from_module_decl(
                                        ExportDecl {
                                            span,
                                            decl: decl.into(),
                                        }
                                        .into(),
                                    ) {
                                        Ok(t) => t,
                                        Err(..) => unreachable!(),
                                    },
                                )
                            }
                            _ => {
                                decl.visit_mut_children_with(self);
                                buf.push(match T::try_from_module_decl(decl) {
                                    Ok(t) => t,
                                    Err(..) => unreachable!(),
                                })
                            }
                        };
                    }
                    Err(..) => unreachable!(),
                },
                Ok(mut stmt) => {
                    // Fold class
                    match stmt {
                        Stmt::Decl(Decl::Class(ClassDecl {
                            ident,
                            class,
                            declare: false,
                        })) => {
                            let (decl, extra) = self.visit_mut_class_as_decl(ident, class);
                            extra.merge_with(&mut buf, T::from(decl.into()))
                        }
                        _ => {
                            stmt.visit_mut_children_with(self);
                            buf.push(T::from(stmt))
                        }
                    }
                }
            }
        }

        *stmts = buf;
    }
}

impl ClassProperties {
    fn visit_mut_class_as_decl(
        &mut self,
        class_ident: Ident,
        class: Box<Class>,
    ) -> (ClassDecl, ClassExtra) {
        self.visit_mut_class_with_name(class_ident, None, class)
    }

    /// Lowers a class like [`Self::visit_mut_class_as_decl`].
    ///
    /// `class_expr_name` is the name of a class expression. It is a binding
    /// in the scope of the class only, and differs from `class_ident`, which
    /// is a generated identifier for a class expression.
    fn visit_mut_class_with_name(
        &mut self,
        class_ident: Ident,
        class_expr_name: Option<&Ident>,
        mut class: Box<Class>,
    ) -> (ClassDecl, ClassExtra) {
        // Create one mark per class
        let mut private_map = FxHashMap::default();

        for member in class.body.iter() {
            match member {
                ClassMember::PrivateMethod(method) => {
                    if let Some(kind) = private_map.get_mut(&method.key.name) {
                        if dup_private_method(kind, method) {
                            let error = format!("duplicate private name #{}.", method.key.name);
                            HANDLER.with(|handler| {
                                handler.struct_span_err(method.key.span, &error).emit()
                            });
                        } else {
                            match method.kind {
                                MethodKind::Getter => kind.has_getter = true,
                                MethodKind::Setter => kind.has_setter = true,
                                MethodKind::Method => unreachable!(),
                                #[cfg(swc_ast_unknown)]
                                _ => panic!("unable to access unknown nodes"),
                            }
                        }
                    } else {
                        private_map.insert(
                            method.key.name.clone(),
                            PrivateKind {
                                is_method: true,
                                is_static: method.is_static,
                                has_getter: method.kind == MethodKind::Getter,
                                has_setter: method.kind == MethodKind::Setter,
                            },
                        );
                    }
                }

                ClassMember::PrivateProp(prop) => {
                    if private_map.contains_key(&prop.key.name) {
                        let error = format!("duplicate private name #{}.", prop.key.name);
                        HANDLER
                            .with(|handler| handler.struct_span_err(prop.key.span, &error).emit());
                    } else {
                        private_map.insert(
                            prop.key.name.clone(),
                            PrivateKind {
                                is_method: false,
                                is_static: prop.is_static,
                                has_getter: false,
                                has_setter: false,
                            },
                        );
                    };
                }

                ClassMember::AutoAccessor(_) => {
                    // AutoAccessor is preserved as-is, no private field
                    // registration needed
                }

                _ => (),
            };
        }

        let has_private_bindings = !private_map.is_empty();
        let private = Private {
            mark: Mark::fresh(Mark::root()),
            class_name: class_ident.clone(),
            ident: private_map,
        };

        self.private.push(private);

        // we must collect outer class's private first
        class.visit_mut_children_with(self);

        let has_super = class.super_class.is_some();

        let mut constructor_inits = MemberInitRecord::new(self.c);
        let mut vars = Vec::new();
        let mut lets = Vec::new();
        // See `push_class_storage`.
        let mut storage_lets = Vec::new();
        let mut extra_inits = MemberInitRecord::new(self.c);
        let mut private_method_fn_decls = Vec::new();
        let mut members = Vec::new();
        let mut constructor = None;
        let mut used_names = Vec::new();
        let mut used_key_names = Vec::new();
        let mut super_ident = None;
        // Set when a computed key is moved out of the class body and is now
        // evaluated before the class.
        let mut has_hoisted_key = false;

        let should_visit_private = has_private_bindings || contains_private_name(&class.body);

        if should_visit_private {
            class.body.visit_mut_with(&mut BrandCheckHandler {
                private: &self.private,
                private_as_properties: self.c.private_as_properties,
                unresolved_mark: self.unresolved_mark,
            });
        }

        let should_create_vars_for_method_names = class.body.iter().any(|m| match m {
            ClassMember::Constructor(_)
            | ClassMember::PrivateMethod(_)
            | ClassMember::TsIndexSignature(_)
            | ClassMember::Empty(_)
            | ClassMember::AutoAccessor(_) => false,

            ClassMember::Method(m) => contains_super(&m.key),

            ClassMember::ClassProp(_)
            | ClassMember::PrivateProp(_)
            | ClassMember::StaticBlock(_) => true,

            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        });

        for member in class.body {
            match member {
                ClassMember::Empty(..) | ClassMember::TsIndexSignature(..) => members.push(member),

                ClassMember::Method(method) => {
                    // we handle computed key here to preserve the execution
                    // order
                    let key = match method.key {
                        PropName::Computed(ComputedPropName {
                            span: c_span,
                            mut expr,
                        }) if should_create_vars_for_method_names && !is_literal(&*expr) => {
                            vars.extend(visit_private_accesses(
                                &mut expr,
                                &self.private,
                                self.c,
                                self.unresolved_mark,
                                self.temp_scope,
                            ));

                            expr.visit_mut_with(&mut ClassNameTdzFolder {
                                class_name: &class_ident,
                            });
                            let ident = alias_ident_for(&expr, "tmp");
                            has_hoisted_key = true;
                            // Handle computed property
                            lets.push(VarDeclarator {
                                span: DUMMY_SP,
                                name: ident.clone().into(),
                                init: Some(expr),
                                definite: false,
                            });
                            // We use computed because `classes` pass converts
                            // PropName::Ident to string.
                            PropName::Computed(ComputedPropName {
                                span: c_span,
                                expr: ident.into(),
                            })
                        }
                        _ => method.key,
                    };
                    members.push(ClassMember::Method(ClassMethod { key, ..method }))
                }

                ClassMember::ClassProp(mut prop) => {
                    let prop_span = prop.span();
                    prop.key.visit_mut_with(&mut ClassNameTdzFolder {
                        class_name: &class_ident,
                    });

                    if !prop.is_static {
                        prop.key.visit_with(&mut UsedNameCollector {
                            used_names: &mut used_key_names,
                        });

                        prop.value.visit_with(&mut UsedNameCollector {
                            used_names: &mut used_names,
                        });
                    }

                    match &mut prop.key {
                        PropName::Computed(key) if !is_literal(&key.expr) => {
                            vars.extend(visit_private_accesses(
                                &mut key.expr,
                                &self.private,
                                self.c,
                                self.unresolved_mark,
                                self.temp_scope,
                            ));
                            let (ident, aliased) = if let Expr::Ident(i) = &*key.expr {
                                if used_key_names.contains(&i.sym) {
                                    (alias_ident_for(&key.expr, "_ref"), true)
                                } else {
                                    alias_if_required(&key.expr, "_ref")
                                }
                            } else {
                                alias_if_required(&key.expr, "_ref")
                            };
                            if aliased {
                                has_hoisted_key = true;
                                // Handle computed property
                                lets.push(VarDeclarator {
                                    span: DUMMY_SP,
                                    name: ident.clone().into(),
                                    init: Some(key.expr.take()),
                                    definite: false,
                                });
                            }
                            *key.expr = ident.into();
                        }
                        _ => (),
                    };

                    let mut value = prop.value.unwrap_or_else(|| Expr::undefined(prop_span));

                    value.visit_mut_with(&mut PropExprFolder {
                        rewrite: PropExprRewrite::NewTarget,
                    });

                    vars.extend(visit_private_accesses(
                        &mut value,
                        &self.private,
                        self.c,
                        self.unresolved_mark,
                        self.lowered_field_scope(prop.is_static),
                    ));

                    if prop.is_static {
                        if let (Some(super_class), None) = (&mut class.super_class, &super_ident) {
                            let (ident, aliased) = alias_if_required(&*super_class, "_ref");
                            super_ident = Some(ident.clone());

                            if aliased {
                                self.push_class_storage(
                                    &mut vars,
                                    &mut storage_lets,
                                    VarDeclarator {
                                        span: DUMMY_SP,
                                        name: ident.clone().into(),
                                        init: None,
                                        definite: false,
                                    },
                                );
                                let span = super_class.span();
                                **super_class = AssignExpr {
                                    span,
                                    op: op!("="),
                                    left: ident.into(),
                                    right: super_class.take(),
                                }
                                .into()
                            }
                        }

                        value.visit_mut_with(&mut SuperFieldAccessFolder {
                            class_name: &class_ident,
                            constructor_this_mark: None,
                            is_static: true,
                            folding_constructor: false,
                            in_injected_define_property_call: false,
                            in_nested_scope: false,
                            this_alias_mark: None,
                            constant_super: self.c.constant_super,
                            super_class: &super_ident,
                            in_pat: false,
                        });
                        value.visit_mut_with(&mut PropExprFolder {
                            rewrite: PropExprRewrite::ThisInStatic(class_ident.clone()),
                        });
                    }

                    let init = MemberInit::PubProp(PubProp {
                        span: prop_span,
                        name: prop.key,
                        value,
                    });
                    if prop.is_static {
                        extra_inits.push(init);
                    } else {
                        constructor_inits.push(init);
                    }
                }
                ClassMember::PrivateProp(mut prop) => {
                    let prop_span = prop.span();

                    let ident = Ident::new(
                        format!("_{}", prop.key.name).into(),
                        // We use `self.mark` for private variables.
                        prop.key.span,
                        SyntaxContext::empty().apply_mark(self.private.cur_mark()),
                    );

                    if let Some(value) = &mut prop.value {
                        value.visit_mut_with(&mut PropExprFolder {
                            rewrite: PropExprRewrite::NewTarget,
                        });

                        if prop.is_static {
                            value.visit_mut_with(&mut SuperFieldAccessFolder {
                                class_name: &class_ident,
                                constructor_this_mark: None,
                                is_static: true,
                                folding_constructor: false,
                                in_injected_define_property_call: false,
                                in_nested_scope: false,
                                this_alias_mark: None,
                                constant_super: self.c.constant_super,
                                super_class: &super_ident,
                                in_pat: false,
                            });
                        }
                        vars.extend(visit_private_accesses(
                            &mut *value,
                            &self.private,
                            self.c,
                            self.unresolved_mark,
                            self.lowered_field_scope(prop.is_static),
                        ));
                    }

                    prop.value.visit_with(&mut UsedNameCollector {
                        used_names: &mut used_names,
                    });
                    if prop.is_static {
                        prop.value.visit_mut_with(&mut PropExprFolder {
                            rewrite: PropExprRewrite::ThisInStatic(class_ident.clone()),
                        });
                    }

                    let value = prop.value.unwrap_or_else(|| Expr::undefined(prop_span));

                    if prop.is_static && prop.key.span.is_placeholder() {
                        let init = MemberInit::StaticBlock(value);
                        extra_inits.push(init);
                        continue;
                    }

                    let init = MemberInit::PrivProp(PrivProp {
                        span: prop_span,
                        name: ident.clone(),
                        value,
                    });
                    let span = PURE_SP;
                    if self.c.private_as_properties {
                        self.push_class_storage(
                            &mut vars,
                            &mut storage_lets,
                            VarDeclarator {
                                span: DUMMY_SP,
                                definite: false,
                                name: ident.clone().into(),
                                init: Some(
                                    CallExpr {
                                        span,
                                        callee: helper!(class_private_field_loose_key),
                                        args: vec![ident.sym.as_arg()],
                                        ..Default::default()
                                    }
                                    .into(),
                                ),
                            },
                        );
                    } else if !prop.is_static {
                        self.push_class_storage(
                            &mut vars,
                            &mut storage_lets,
                            VarDeclarator {
                                span: DUMMY_SP,
                                definite: false,
                                name: ident.into(),
                                init: Some(
                                    NewExpr {
                                        span,
                                        callee: Box::new(quote_ident!("WeakMap").into()),
                                        args: Some(Default::default()),
                                        ..Default::default()
                                    }
                                    .into(),
                                ),
                            },
                        );
                    };
                    if prop.is_static {
                        extra_inits.push(init);
                    } else {
                        constructor_inits.push(init);
                    };
                }

                ClassMember::Constructor(c) => {
                    constructor = Some(c);
                }

                ClassMember::PrivateMethod(mut method) => {
                    let is_static = method.is_static;
                    let prop_span = method.span;

                    let fn_name = Ident::new(
                        match method.kind {
                            MethodKind::Getter => format!("get_{}", method.key.name).into(),
                            MethodKind::Setter => format!("set_{}", method.key.name).into(),
                            MethodKind::Method => {
                                if method.key.name.is_reserved_in_any() {
                                    format!("__{}", method.key.name).into()
                                } else {
                                    method.key.name.clone()
                                }
                            }
                            #[cfg(swc_ast_unknown)]
                            _ => panic!("unable to access unknown nodes"),
                        },
                        method.span,
                        SyntaxContext::empty().apply_mark(self.private.cur_mark()),
                    );

                    let weak_coll_var = Ident::new(
                        format!("_{}", method.key.name).into(),
                        // We use `self.mark` for private variables.
                        method.key.span,
                        SyntaxContext::empty().apply_mark(self.private.cur_mark()),
                    );
                    method.function.visit_with(&mut UsedNameCollector {
                        used_names: &mut used_names,
                    });

                    let extra_collect = match (method.kind, is_static) {
                        (MethodKind::Getter | MethodKind::Setter, false) => {
                            let is_getter = method.kind == MethodKind::Getter;
                            let inserted =
                                constructor_inits.push(MemberInit::PrivAccessor(PrivAccessor {
                                    span: prop_span,
                                    name: weak_coll_var.clone(),
                                    getter: if is_getter {
                                        Some(fn_name.clone())
                                    } else {
                                        None
                                    },
                                    setter: if !is_getter {
                                        Some(fn_name.clone())
                                    } else {
                                        None
                                    },
                                }));

                            if inserted {
                                Some(quote_ident!("WeakMap"))
                            } else {
                                None
                            }
                        }
                        (MethodKind::Getter | MethodKind::Setter, true) => {
                            let is_getter = method.kind == MethodKind::Getter;
                            let inserted =
                                extra_inits.push(MemberInit::PrivAccessor(PrivAccessor {
                                    span: prop_span,
                                    name: weak_coll_var.clone(),
                                    getter: if is_getter {
                                        Some(fn_name.clone())
                                    } else {
                                        None
                                    },
                                    setter: if !is_getter {
                                        Some(fn_name.clone())
                                    } else {
                                        None
                                    },
                                }));
                            if inserted && self.c.private_as_properties {
                                Some(IdentName::default())
                            } else {
                                None
                            }
                        }

                        (MethodKind::Method, false) => {
                            constructor_inits.push(MemberInit::PrivMethod(PrivMethod {
                                span: prop_span,
                                name: weak_coll_var.clone(),
                                fn_name: if self.c.private_as_properties {
                                    fn_name.clone()
                                } else {
                                    Ident::dummy()
                                },
                            }));
                            Some(quote_ident!("WeakSet"))
                        }
                        (MethodKind::Method, true) => {
                            if self.c.private_as_properties {
                                extra_inits.push(MemberInit::PrivMethod(PrivMethod {
                                    span: prop_span,
                                    name: weak_coll_var.clone(),
                                    fn_name: fn_name.clone(),
                                }));
                                Some(Default::default())
                            } else {
                                None
                            }
                        }
                        #[cfg(swc_ast_unknown)]
                        _ => panic!("unable to access unknown nodes"),
                    };

                    if let Some(extra) = extra_collect {
                        let span = PURE_SP;
                        self.push_class_storage(
                            &mut vars,
                            &mut storage_lets,
                            VarDeclarator {
                                span: DUMMY_SP,
                                definite: false,
                                name: weak_coll_var.clone().into(),
                                init: Some(Box::new(if self.c.private_as_properties {
                                    CallExpr {
                                        span,
                                        callee: helper!(class_private_field_loose_key),
                                        args: vec![weak_coll_var.sym.as_arg()],
                                        ..Default::default()
                                    }
                                    .into()
                                } else {
                                    NewExpr {
                                        span,
                                        callee: extra.into(),
                                        args: Some(Default::default()),
                                        ..Default::default()
                                    }
                                    .into()
                                })),
                            },
                        )
                    };

                    method.function.visit_mut_with(&mut SuperFieldAccessFolder {
                        class_name: &class_ident,
                        constructor_this_mark: None,
                        is_static,
                        folding_constructor: false,
                        in_injected_define_property_call: false,
                        in_nested_scope: false,
                        this_alias_mark: None,
                        constant_super: self.c.constant_super,
                        super_class: &super_ident,
                        in_pat: false,
                    });

                    private_method_fn_decls.push(
                        FnDecl {
                            ident: fn_name,
                            function: method.function,
                            declare: false,
                        }
                        .into(),
                    )
                }

                ClassMember::StaticBlock(..) => {
                    unreachable!("static_blocks pass should remove this")
                }

                ClassMember::AutoAccessor(accessor) => {
                    // AutoAccessor nodes should be handled by the decorator
                    // transform. If we encounter them here, it means decorators
                    // are not enabled, so we preserve the AutoAccessor as-is.
                    // The output environment is expected to support
                    // auto-accessors natively.
                    members.push(ClassMember::AutoAccessor(accessor));
                }

                #[cfg(swc_ast_unknown)]
                _ => panic!("unable to access unknown nodes"),
            }
        }

        if has_hoisted_key {
            if let Some(super_class) = &mut class.super_class {
                hoist_super_class(super_class, &class_ident, class_expr_name, &mut lets);
            }
        }
        lets.splice(0..0, storage_lets);

        let constructor =
            self.process_constructor(class.span, constructor, has_super, constructor_inits);
        if let Some(c) = constructor {
            members.push(ClassMember::Constructor(c));
        }

        if should_visit_private {
            vars.extend(visit_private_accesses(
                &mut private_method_fn_decls,
                &self.private,
                self.c,
                self.unresolved_mark,
                self.temp_scope,
            ));
        }

        let mut extra_stmts =
            extra_inits.into_init_static(class_ident.clone(), self.in_loop.then_some(&mut lets));

        extra_stmts.extend(private_method_fn_decls);

        if should_visit_private {
            vars.extend(visit_private_accesses(
                &mut members,
                &self.private,
                self.c,
                self.unresolved_mark,
                self.temp_scope,
            ));
        }

        self.private.pop();

        (
            ClassDecl {
                ident: class_ident,
                declare: false,
                class: Class {
                    body: members,
                    ..*class
                }
                .into(),
            },
            ClassExtra {
                vars,
                lets,
                stmts: extra_stmts,
            },
        )
    }

    /// # Legacy support.
    ///
    /// ## Why is this required?
    ///
    /// Hygiene data of
    ///
    ///```ts
    /// class A {
    ///     b = this.a;
    ///     constructor(a){
    ///         this.a = a;
    ///     }
    /// }
    /// ```
    ///
    /// is
    ///
    ///```ts
    /// class A0 {
    ///     constructor(a1){
    ///         this.a0 = a0;
    ///         this.b0 = this.a0;
    ///     }
    /// }
    /// ```
    ///
    /// which is valid only for es2020 properties.
    ///
    /// Legacy proposal which is used by typescript requires different hygiene.
    #[allow(clippy::vec_box)]
    fn process_constructor(
        &mut self,
        class_span: Span,
        constructor: Option<Constructor>,
        has_super: bool,
        constructor_exprs: MemberInitRecord,
    ) -> Option<Constructor> {
        let constructor = constructor.or_else(|| {
            if constructor_exprs.record.is_empty() {
                None
            } else {
                Some(default_constructor_with_span(has_super, class_span))
            }
        });

        if let Some(mut c) = constructor {
            let constructor_exprs = constructor_exprs.into_init();
            // Prepend properties
            inject_after_super(&mut c, constructor_exprs);
            Some(c)
        } else {
            None
        }
    }
}

/// Moves the evaluation of the superclass expression before the computed keys
/// that were moved out of the class body.
///
/// The superclass expression is evaluated before any computed key of the
/// class. The hoisted keys are declared before the class, so the superclass is
/// stored in a variable that is declared before them.
///
/// An identifier is not moved, because it reads only a binding.
///
/// # Known limitation
///
/// A superclass expression that refers to the class binding is not moved,
/// and is still evaluated after the hoisted keys. Out of the class, the
/// reference would read another binding: a callback such as
/// `class C extends base(() => C)` can read `C` after the class is
/// initialized, and the name of a class expression is not in scope before
/// the class. For a class expression, both the generated `class_ident` and
/// the original `class_expr_name` are checked.
fn hoist_super_class(
    super_class: &mut Box<Expr>,
    class_ident: &Ident,
    class_expr_name: Option<&Ident>,
    lets: &mut Vec<VarDeclarator>,
) {
    if matches!(&**super_class, Expr::Ident(..) | Expr::Lit(..))
        || IdentUsageFinder::find(class_ident, &**super_class)
        || class_expr_name.is_some_and(|name| contains_ident_sym(super_class, &name.sym))
    {
        return;
    }

    let ident = alias_ident_for(super_class, "_super");
    // The superclass expression can assign to a storage binding, for example
    // `_ref = base()` when static fields use `super`. In a loop, the caller
    // puts the storage declarations before `lets`, so the binding is
    // declared before the assignment runs.
    lets.insert(
        0,
        VarDeclarator {
            span: DUMMY_SP,
            name: ident.clone().into(),
            init: Some(super_class.take()),
            definite: false,
        },
    );

    **super_class = ident.into();
}

enum FindQuery<'a> {
    IdentSym(&'a Atom),
    PrivateName,
    Super,
}

struct AstFinder<'a> {
    query: FindQuery<'a>,
    found: bool,
}

impl<'a> AstFinder<'a> {
    fn new(query: FindQuery<'a>) -> Self {
        Self {
            query,
            found: false,
        }
    }
}

impl Visit for AstFinder<'_> {
    noop_visit_type!(fail);

    /// Don't recurse into constructor for `Super`.
    fn visit_constructor(&mut self, n: &Constructor) {
        if !matches!(self.query, FindQuery::Super) {
            n.visit_children_with(self);
        }
    }

    /// Don't recurse into fn for `Super`.
    fn visit_fn_decl(&mut self, n: &FnDecl) {
        if !matches!(self.query, FindQuery::Super) {
            n.visit_children_with(self);
        }
    }

    /// Don't recurse into fn for `Super`.
    fn visit_fn_expr(&mut self, n: &FnExpr) {
        if !matches!(self.query, FindQuery::Super) {
            n.visit_children_with(self);
        }
    }

    /// Don't recurse into fn for `Super`.
    fn visit_function(&mut self, n: &Function) {
        if !matches!(self.query, FindQuery::Super) {
            n.visit_children_with(self);
        }
    }

    fn visit_ident(&mut self, i: &Ident) {
        if let FindQuery::IdentSym(sym) = self.query {
            if i.sym == *sym {
                self.found = true;
            }
        }
    }

    fn visit_private_name(&mut self, _: &PrivateName) {
        if matches!(self.query, FindQuery::PrivateName) {
            self.found = true;
        }
    }

    fn visit_super(&mut self, _: &Super) {
        if matches!(self.query, FindQuery::Super) {
            self.found = true;
        }
    }
}

/// Returns `true` if `expr` has an identifier with the symbol `sym`, in any
/// syntax context.
///
/// This is a workaround. The resolver visits the superclass of a class
/// expression in the outer scope, before it declares the class name. So a
/// reference to the class name in the superclass has the syntax context of
/// the outer scope, not that of the class name. Comparing only symbols also
/// finds bindings that only share the name. Then the superclass is not
/// moved, which keeps the original evaluation order of the superclass and
/// does not change the bindings.
fn contains_ident_sym(expr: &Expr, sym: &Atom) -> bool {
    let mut finder = AstFinder::new(FindQuery::IdentSym(sym));
    expr.visit_with(&mut finder);
    finder.found
}

fn contains_private_name<N>(node: &N) -> bool
where
    for<'a> N: VisitWith<AstFinder<'a>>,
{
    let mut finder = AstFinder::new(FindQuery::PrivateName);
    node.visit_with(&mut finder);
    finder.found
}

#[derive(Default)]
struct ShouldWork {
    found: bool,
}

impl Visit for ShouldWork {
    noop_visit_type!(fail);

    fn visit_module_item(&mut self, node: &ModuleItem) {
        if self.found {
            return;
        }

        node.visit_children_with(self);
    }

    fn visit_stmt(&mut self, node: &Stmt) {
        if self.found {
            return;
        }

        node.visit_children_with(self);
    }

    fn visit_expr(&mut self, node: &Expr) {
        if self.found {
            return;
        }

        node.visit_children_with(self);
    }

    fn visit_class_member(&mut self, node: &ClassMember) {
        if self.found {
            return;
        }

        node.visit_children_with(self);
    }

    fn visit_class_method(&mut self, _: &ClassMethod) {
        self.found = true;
    }

    fn visit_class_prop(&mut self, _: &ClassProp) {
        self.found = true;
    }

    fn visit_private_prop(&mut self, _: &PrivateProp) {
        self.found = true;
    }

    fn visit_private_method(&mut self, _: &PrivateMethod) {
        self.found = true;
    }

    fn visit_constructor(&mut self, _: &Constructor) {
        self.found = true;
    }

    // AutoAccessor is preserved as-is, doesn't require transformation
    fn visit_auto_accessor(&mut self, _: &AutoAccessor) {
        // No-op: AutoAccessor is handled by decorator transform, not
        // class_properties
    }
}

impl Check for ShouldWork {
    fn should_handle(&self) -> bool {
        self.found
    }
}

fn contains_super<N>(body: &N) -> bool
where
    for<'a> N: VisitWith<AstFinder<'a>>,
{
    let mut visitor = AstFinder::new(FindQuery::Super);
    body.visit_with(&mut visitor);
    visitor.found
}
