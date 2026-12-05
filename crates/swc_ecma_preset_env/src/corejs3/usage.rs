use std::sync::Arc;

use indexmap::IndexSet;
use preset_env_base::version::Version;
use rustc_hash::FxBuildHasher;
use swc_atoms::Atom;
use swc_ecma_ast::*;
use swc_ecma_visit::{noop_visit_type, Visit, VisitWith};

use super::data;
use crate::Versions;

pub(crate) struct UsageVisitor {
    shipped_proposals: bool,
    is_any_target: bool,
    target: Arc<Versions>,
    corejs_version: Version,
    required: IndexSet<u16, FxBuildHasher>,
}

impl UsageVisitor {
    pub fn new(target: Arc<Versions>, shipped_proposals: bool, corejs_version: Version) -> Self {
        Self {
            shipped_proposals,
            is_any_target: target.is_any_target(),
            target,
            corejs_version,
            required: Default::default(),
        }
    }

    pub fn into_required(self) -> IndexSet<&'static str, FxBuildHasher> {
        self.required.into_iter().map(data::module_name).collect()
    }

    /// Add imports
    fn may_inject_global(&mut self, features: &[u16]) {
        let UsageVisitor {
            shipped_proposals,
            is_any_target,
            target,
            corejs_version,
            ..
        } = self;

        for &id in features {
            if !*shipped_proposals && data::module_name(id).starts_with("esnext.") {
                continue;
            }

            if !*is_any_target {
                let feature = data::compat_entries(id);
                if !feature.is_empty() && !data::should_enable(target, feature, true) {
                    continue;
                }
            }

            if let Some(version) = data::module_version(id) {
                if version > *corejs_version {
                    if *shipped_proposals {
                        if let Some(esnext_id) = data::esnext_fallback(id) {
                            if let Some(esnext_version) = data::module_version(esnext_id) {
                                if esnext_version <= *corejs_version {
                                    self.required.insert(esnext_id);
                                }
                            }
                        }
                    }
                    continue;
                }
            }

            self.required.insert(id);
        }
    }

    fn add_builtin(&mut self, built_in: &str) {
        if let Some(features) = data::builtin_types_get(built_in) {
            self.may_inject_global(features);
        }
    }

    fn add_property_deps(&mut self, obj: &Expr, prop: &Atom) {
        let obj = match obj {
            Expr::Ident(i) => &i.sym,
            _ => {
                self.add_property_deps_inner(None, prop);
                return;
            }
        };

        self.add_property_deps_inner(Some(obj), prop)
    }

    fn add_property_deps_inner(&mut self, obj: Option<&Atom>, prop: &Atom) {
        if let Some(obj) = obj {
            if data::POSSIBLE_GLOBAL_OBJECTS.contains(&&**obj) {
                self.add_builtin(prop);
            }

            if let Some(features) = data::static_property_get(obj, prop) {
                self.may_inject_global(features);
                return;
            }
        }

        if let Some(features) = data::instance_properties_get(prop) {
            self.may_inject_global(features);
        }
    }

    fn visit_object_pat_props(&mut self, obj: &Expr, props: &[ObjectPatProp]) {
        let obj = match obj {
            Expr::Ident(i) => Some(&i.sym),
            _ => None,
        };

        for p in props {
            match p {
                ObjectPatProp::KeyValue(KeyValuePatProp {
                    key: PropName::Ident(i),
                    ..
                }) => self.add_property_deps_inner(obj, &i.sym),
                ObjectPatProp::Assign(AssignPatProp { key, .. }) => {
                    self.add_property_deps_inner(obj, &key.sym)
                }

                _ => {}
            }
        }
    }
}

impl Visit for UsageVisitor {
    noop_visit_type!(fail);

    /// `[a, b] = c`
    fn visit_array_pat(&mut self, p: &ArrayPat) {
        p.visit_children_with(self);

        self.may_inject_global(data::common_iterators())
    }

    fn visit_assign_expr(&mut self, e: &AssignExpr) {
        e.visit_children_with(self);

        if let AssignTarget::Pat(AssignTargetPat::Object(o)) = &e.left {
            self.visit_object_pat_props(&e.right, &o.props)
        }
    }

    fn visit_bin_expr(&mut self, e: &BinExpr) {
        e.visit_children_with(self);

        if e.op == op!("in") {
            // 'entries' in Object
            // 'entries' in [1, 2, 3]
            if let Expr::Lit(Lit::Str(s)) = &*e.left {
                let prop_atom = s.value.to_atom_lossy();
                self.add_property_deps(&e.right, prop_atom.as_ref());
            }
        }
    }

    /// import('something').then(...)
    /// RegExp(".", "us")
    fn visit_call_expr(&mut self, e: &CallExpr) {
        e.visit_children_with(self);

        if let Callee::Import(_) = &e.callee {
            self.may_inject_global(data::promise_dependencies())
        }
    }

    fn visit_expr(&mut self, e: &Expr) {
        e.visit_children_with(self);

        if let Expr::Ident(i) = e {
            self.add_builtin(&i.sym)
        }
    }

    /// `[...spread]`
    fn visit_expr_or_spread(&mut self, e: &ExprOrSpread) {
        e.visit_children_with(self);
        if e.spread.is_some() {
            self.may_inject_global(data::common_iterators())
        }
    }

    /// for-of
    fn visit_for_of_stmt(&mut self, s: &ForOfStmt) {
        s.visit_children_with(self);

        self.may_inject_global(data::common_iterators())
    }

    fn visit_function(&mut self, f: &Function) {
        f.visit_children_with(self);

        if f.is_async {
            self.may_inject_global(data::promise_dependencies())
        }
    }

    fn visit_member_expr(&mut self, e: &MemberExpr) {
        e.obj.visit_with(self);
        if let MemberProp::Computed(c) = &e.prop {
            if let Expr::Lit(Lit::Str(s)) = &*c.expr {
                let prop_atom = s.value.to_atom_lossy();
                self.add_property_deps(&e.obj, prop_atom.as_ref());
            }
            c.visit_with(self);
        }

        // Object.entries
        // [1, 2, 3].entries
        if let MemberProp::Ident(i) = &e.prop {
            self.add_property_deps(&e.obj, &i.sym)
        }
    }

    fn visit_super_prop_expr(&mut self, e: &SuperPropExpr) {
        if let SuperProp::Computed(c) = &e.prop {
            c.visit_with(self);
        }
    }

    fn visit_var_declarator(&mut self, d: &VarDeclarator) {
        d.visit_children_with(self);

        if let Some(ref init) = d.init {
            if let Pat::Object(ref o) = d.name {
                self.visit_object_pat_props(init, &o.props)
            }
        } else if let Pat::Object(ref o) = d.name {
            self.visit_object_pat_props(&Ident::default().into(), &o.props)
        }
    }

    /// `yield*`
    fn visit_yield_expr(&mut self, e: &YieldExpr) {
        e.visit_children_with(self);

        if e.delegate {
            self.may_inject_global(data::common_iterators())
        }
    }
}
