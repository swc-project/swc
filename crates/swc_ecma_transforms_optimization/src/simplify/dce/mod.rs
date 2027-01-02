use std::{borrow::Cow, collections::hash_map::Entry};

use petgraph::{algo::tarjan_scc, prelude::GraphMap, Directed, Direction::Incoming};
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use swc_atoms::Atom;
use swc_common::{
    pass::{CompilerPass, Repeated},
    util::take::Take,
    Mark, SyntaxContext, DUMMY_SP,
};
use swc_ecma_ast::*;
use swc_ecma_transforms_base::perf::cpu_count;
use swc_ecma_utils::{
    collect_decls, find_pat_ids, ExprCtx, ExprExt, IsEmpty, ModuleItemLike, StmtLike, Value::Known,
};
use swc_ecma_visit::{
    noop_visit_mut_type, noop_visit_type, visit_mut_pass, Visit, VisitMut, VisitMutWith, VisitWith,
};
#[cfg(debug_assertions)]
use tracing::{debug, span, Level};

use crate::debug_assert_valid;

/// Note: This becomes parallel if `concurrent` feature is enabled.
pub fn dce(
    config: Config,
    unresolved_mark: Mark,
) -> impl Pass + VisitMut + Repeated + CompilerPass {
    dce_with_evaluation(config, unresolved_mark, true)
}

/// Runs dead code elimination with optional constant evaluation. When
/// `evaluate` is false, keep both operands of short-circuit expressions.
pub fn dce_with_evaluation(
    config: Config,
    unresolved_mark: Mark,
    evaluate: bool,
) -> impl Pass + VisitMut + Repeated + CompilerPass {
    visit_mut_pass(TreeShaker {
        evaluate,
        expr_ctx: ExprCtx {
            unresolved_ctxt: SyntaxContext::empty().apply_mark(unresolved_mark),
            is_unresolved_ref_safe: false,
            in_strict: false,
            remaining_depth: 2,
        },
        config,
        changed: false,
        pass: 0,
        in_fn: false,
        in_non_top_level_lexical_scope: false,
        var_decl_kind: None,
        cur_fn_id: None,
        cur_class_id: None,
        data: Default::default(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Config {
    /// If this [Mark] is applied to a function expression, it's treated as a
    /// separate module.
    ///
    /// **Note**: This is hack to make operation parallel while allowing invalid
    /// module produced by the `swc_bundler`.
    pub module_mark: Option<Mark>,

    /// If true, top-level items will be removed if they are not used.
    ///
    /// Defaults to `true`.
    pub top_level: bool,

    /// Declarations with a symbol in this set will be preserved.
    pub top_retain: Vec<Atom>,

    /// If false, imports with side effects will be removed.
    pub preserve_imports_with_side_effects: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            module_mark: Default::default(),
            top_level: true,
            top_retain: Default::default(),
            preserve_imports_with_side_effects: true,
        }
    }
}

struct TreeShaker {
    evaluate: bool,
    expr_ctx: ExprCtx,

    config: Config,
    changed: bool,
    pass: u16,

    in_fn: bool,
    in_non_top_level_lexical_scope: bool,
    var_decl_kind: Option<VarDeclKind>,

    /// Innermost enclosing named function / class, tracked exactly like the
    /// [Analyzer] does: references to these from inside their own body are
    /// self-references, which the analyzer never counts, so the [Dropper]
    /// must not subtract them either.
    cur_fn_id: Option<Id>,
    cur_class_id: Option<Id>,

    data: Data,
}

impl CompilerPass for TreeShaker {
    fn name(&self) -> Cow<'static, str> {
        Cow::Borrowed("tree-shaker")
    }
}

#[derive(Default)]
struct Data {
    initialized: bool,

    used_names: FxHashMap<Id, VarInfo>,

    /// Variable usage graph
    ///
    /// We use `u32` because [FastDiGraphMap] stores types as `(N, 1 bit)` so if
    /// we use u32 it fits into the cache line of cpu.
    graph: GraphMap<u32, VarInfo, Directed, FxBuildHasher>,
    /// Entrypoints.
    entries: FxHashSet<u32>,

    graph_ix: FxHashMap<Id, u32>,
    /// Reverse lookup for graph node ids used while subtracting cycles.
    graph_ids: Vec<Id>,
}

impl Data {
    fn drop_usage(&mut self, id: &Id) {
        if let Some(e) = self.used_names.get_mut(id) {
            // We use `saturating_sub` to avoid underflow.
            // We subtract the cycle count from the occurrence count, so the
            // value is not correct representation of the actual usage.
            e.usage = e.usage.saturating_sub(1);

            if e.usage == 0 && e.assign == 0 {
                if let Some(n) = self.get_node(id) {
                    self.graph.remove_node(n);
                }
            }
        } else if let Some(n) = self.get_node(id) {
            self.graph.remove_node(n);
        }
    }

    fn drop_assign(&mut self, id: &Id) {
        if let Some(e) = self.used_names.get_mut(id) {
            // We use `saturating_sub` to avoid underflow.
            // We subtract the cycle count from the occurrence count, so the
            // value is not correct representation of the actual usage.
            e.assign = e.assign.saturating_sub(1);

            if e.usage == 0 && e.assign == 0 {
                if let Some(n) = self.get_node(id) {
                    self.graph.remove_node(n);
                }
            }
        } else if let Some(n) = self.get_node(id) {
            self.graph.remove_node(n);
        }
    }

    fn get_node(&self, id: &Id) -> Option<u32> {
        self.graph_ix.get(id).copied()
    }

    fn node(&mut self, id: &Id) -> u32 {
        match self.graph_ix.entry(id.clone()) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                let ix = self.graph_ids.len() as u32;
                self.graph_ids.push(id.clone());
                *entry.insert(ix)
            }
        }
    }

    /// Add an edge to dependency graph
    fn add_dep_edge(&mut self, from: &Id, to: &Id, assign: bool) {
        let from = self.node(from);
        let to = self.node(to);

        match self.graph.edge_weight_mut(from, to) {
            Some(info) => {
                if assign {
                    info.assign += 1;
                } else {
                    info.usage += 1;
                }
            }
            None => {
                self.graph.add_edge(
                    from,
                    to,
                    VarInfo {
                        usage: u32::from(!assign),
                        assign: u32::from(assign),
                    },
                );
            }
        };
    }

    /// Traverse the graph and subtract usages from `used_names`.
    fn subtract_cycles(&mut self) {
        let cycles = tarjan_scc(&self.graph);

        'c: for cycle in cycles {
            if cycle.len() == 1 {
                continue;
            }

            // We have to exclude cycle from remove list if an outer node
            // refences an item of cycle.
            for &node in &cycle {
                // It's referenced by an outer node.
                if self.entries.contains(&node) {
                    continue 'c;
                }

                // If any node in cycle is referenced by an outer node, we
                // should not remove the cycle
                if self.graph.neighbors_directed(node, Incoming).any(|source| {
                    // Node in cycle does not matter
                    !cycle.contains(&source)
                }) {
                    continue 'c;
                }
            }

            for &i in &cycle {
                for &j in &cycle {
                    if i == j {
                        continue;
                    }

                    let id = self.graph_ids.get(j as usize);
                    let id = match id {
                        Some(id) => id,
                        None => continue,
                    };

                    if let Some(w) = self.graph.edge_weight(i, j) {
                        let e = self.used_names.entry(id.clone()).or_default();
                        e.usage -= w.usage;
                        e.assign -= w.assign;
                    }
                }
            }
        }
    }
}

/// Graph modification
impl Data {
    /// `cur_fn_id` / `cur_class_id` are the innermost named function / class
    /// enclosing `node`, so that self-references (which [Analyzer::add] never
    /// counted) are not subtracted here.
    fn drop_ast_node<N>(&mut self, node: &N, cur_fn_id: Option<Id>, cur_class_id: Option<Id>)
    where
        N: for<'aa> VisitWith<Dropper<'aa>>,
    {
        let mut dropper = Dropper {
            data: self,
            cur_fn_id,
            cur_class_id,
        };

        node.visit_with(&mut dropper);
    }
}

struct Dropper<'a> {
    data: &'a mut Data,
    /// Mirrors [Analyzer::cur_fn_id].
    cur_fn_id: Option<Id>,
    /// Mirrors [Analyzer::cur_class_id].
    cur_class_id: Option<Id>,
}

impl Dropper<'_> {
    fn is_self_ref(&self, id: &Id) -> bool {
        self.cur_fn_id.as_ref() == Some(id) || self.cur_class_id.as_ref() == Some(id)
    }
}

impl<'a> Visit for Dropper<'a> {
    noop_visit_type!(fail);

    fn visit_binding_ident(&mut self, node: &BindingIdent) {
        node.visit_children_with(self);

        self.data.drop_assign(&node.to_id());
    }

    fn visit_class_decl(&mut self, node: &ClassDecl) {
        // Same shape as `Analyzer::visit_class_decl`: the superclass is
        // visited outside the class's own binding, the body inside it.
        node.class.super_class.visit_with(self);

        let old = self.cur_class_id.replace(node.ident.to_id());
        node.class.decorators.visit_with(self);
        node.class.body.visit_with(self);
        self.cur_class_id = old;

        self.data.drop_assign(&node.ident.to_id());
    }

    fn visit_class_expr(&mut self, node: &ClassExpr) {
        if let Some(i) = &node.ident {
            let old = self.cur_class_id.replace(i.to_id());
            node.visit_children_with(self);
            self.cur_class_id = old;

            self.data.drop_assign(&i.to_id());
        } else {
            node.visit_children_with(self);
        }
    }

    fn visit_expr(&mut self, expr: &Expr) {
        if let Expr::Ident(i) = expr {
            if !self.is_self_ref(&i.to_id()) {
                self.data.drop_usage(&i.to_id());
            }
            return;
        }

        expr.visit_children_with(self);
    }

    fn visit_fn_decl(&mut self, node: &FnDecl) {
        let old = self.cur_fn_id.replace(node.ident.to_id());
        node.visit_children_with(self);
        self.cur_fn_id = old;

        self.data.drop_assign(&node.ident.to_id());
    }

    fn visit_fn_expr(&mut self, node: &FnExpr) {
        if let Some(i) = &node.ident {
            let old = self.cur_fn_id.replace(i.to_id());
            node.visit_children_with(self);
            self.cur_fn_id = old;

            self.data.drop_assign(&i.to_id());
        } else {
            node.visit_children_with(self);
        }
    }
}

#[derive(Debug, Default)]
struct VarInfo {
    /// This does not include self-references in a function.
    pub usage: u32,
    /// This does not include self-references in a function.
    pub assign: u32,
}

struct Analyzer<'a> {
    #[allow(dead_code)]
    config: &'a Config,
    expr_ctx: ExprCtx,
    in_var_decl: bool,
    scope: Scope<'a>,
    data: &'a mut Data,
    cur_class_id: Option<Id>,
    cur_fn_id: Option<Id>,
    /// Lexical class bindings already declared earlier in the current scope.
    /// Used to tell a backward (TDZ-safe) superclass reference, which may
    /// participate in a removable declaration cycle, from a forward one, which
    /// must be preserved.
    initialized_classes: FxHashSet<Id>,
    /// Subset of the above whose declaration carries decorators. A decorated
    /// class is kept observable by its decorator independently of the cycle, so
    /// a subclass extending it must not collapse the cycle.
    /// Lexical class bindings, among those already initialized, whose
    /// declaration is NOT definition-time trivial (see `class_def_is_trivial`):
    /// it evaluates decorators, computed keys, or static initializers when
    /// defined. A subclass must not collapse its `extends` cycle with such a
    /// superclass, since the superclass's eager evaluation may depend on the
    /// cycle being intact.
    nontrivial_classes: FxHashSet<Id>,
}

#[derive(Debug, Default)]
struct Scope<'a> {
    parent: Option<&'a Scope<'a>>,
    kind: ScopeKind,
    parent_has_ast_path: bool,

    bindings_affected_by_eval: FxHashSet<Id>,
    found_direct_eval: bool,

    found_arguemnts: bool,
    bindings_affected_by_arguements: Vec<Id>,

    /// Used to construct a graph.
    ///
    /// This includes all bindings to current node.
    ast_path: Vec<Id>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum ScopeKind {
    #[default]
    Fn,
    ArrowFn,
}

impl Analyzer<'_> {
    fn with_ast_path<F>(&mut self, id: Id, op: F)
    where
        F: for<'aa> FnOnce(&mut Analyzer<'aa>),
    {
        self.scope.ast_path.push(id);

        op(self);

        self.scope.ast_path.pop();
    }

    fn with_scope<F>(&mut self, kind: ScopeKind, op: F)
    where
        F: for<'aa> FnOnce(&mut Analyzer<'aa>),
    {
        let child_scope = {
            let child = Scope {
                parent: Some(&self.scope),
                parent_has_ast_path: !self.scope.is_ast_path_empty(),
                ..Default::default()
            };

            let mut v = Analyzer {
                scope: child,
                data: self.data,
                cur_fn_id: self.cur_fn_id.clone(),
                cur_class_id: self.cur_class_id.clone(),
                // A new scope starts a fresh lexical-initialization context.
                initialized_classes: Default::default(),
                nontrivial_classes: Default::default(),
                ..*self
            };

            op(&mut v);

            Scope {
                parent: None,
                ..v.scope
            }
        };

        // If we found eval, mark all declarations in scope and upper as used
        if child_scope.found_direct_eval {
            for id in child_scope.bindings_affected_by_eval {
                self.data.used_names.entry(id).or_default().usage += 1;
            }

            self.scope.found_direct_eval = true;
        }

        if child_scope.found_arguemnts {
            // Parameters

            for id in child_scope.bindings_affected_by_arguements {
                self.data.used_names.entry(id).or_default().usage += 1;
            }

            if !matches!(kind, ScopeKind::Fn) {
                self.scope.found_arguemnts = true;
            }
        }
    }

    /// Mark `id` as used
    fn add(&mut self, id: Id, assign: bool) {
        if &*id.0 == "arguments" {
            self.scope.found_arguemnts = true;
        }

        if let Some(f) = &self.cur_fn_id {
            if id.1 == f.1 && id.0 == f.0 {
                return;
            }
        }
        if let Some(f) = &self.cur_class_id {
            if id.1 == f.1 && id.0 == f.0 {
                return;
            }
        }

        if self.scope.is_ast_path_empty() {
            // Add references from top level items into graph
            let idx = self.data.node(&id);
            self.data.entries.insert(idx);
        } else {
            let mut scope = Some(&self.scope);

            while let Some(s) = scope {
                for component in &s.ast_path {
                    self.data.add_dep_edge(component, &id, assign);
                }

                if s.kind == ScopeKind::Fn && !s.ast_path.is_empty() {
                    break;
                }

                scope = s.parent;
            }
        }

        if assign {
            self.data.used_names.entry(id).or_default().assign += 1;
        } else {
            self.data.used_names.entry(id).or_default().usage += 1;
        }
    }
}

/// A class declaration is "definition-time trivial" when evaluating it (running
/// its declaration) does nothing observable beyond resolving its `extends`
/// clause and any computed member keys (whose identifier references are pinned
/// separately by the analyzer). The eager evaluations this guards against are
/// decorators (on the class or any member) and `static` member initializers
/// (`static x = …`, `static #x = …`, and `static {}` blocks). Method and
/// constructor bodies and instance-field initializers run later (at
/// call/instantiation time), so they are not definition-time evaluations.
///
/// Any eager evaluation may read another class still in its temporal dead zone
/// and throw. Restricting the backward-reference optimization to trivial
/// classes (on both sides of the `extends` edge) means a removable cycle can
/// only be collapsed when neither class evaluates anything at definition time
/// except the heritage reference itself — which the caller separately checks is
/// a safe backward reference. This closes the whole family of definition-time
/// TDZ hazards structurally instead of enumerating each one. The `extends`
/// expression is intentionally not inspected here; it is handled by the caller.
fn class_def_is_trivial(class: &Class) -> bool {
    if !class.decorators.is_empty() {
        return false;
    }
    class.body.iter().all(|member| match member {
        ClassMember::Constructor(_) | ClassMember::TsIndexSignature(_) | ClassMember::Empty(_) => {
            true
        }
        ClassMember::Method(m) => m.function.decorators.is_empty(),
        ClassMember::PrivateMethod(m) => m.function.decorators.is_empty(),
        ClassMember::ClassProp(p) => p.decorators.is_empty() && !(p.is_static && p.value.is_some()),
        ClassMember::PrivateProp(p) => {
            p.decorators.is_empty() && !(p.is_static && p.value.is_some())
        }
        ClassMember::AutoAccessor(a) => {
            a.decorators.is_empty() && !(a.is_static && a.value.is_some())
        }
        ClassMember::StaticBlock(_) => false,
        #[cfg(swc_ast_unknown)]
        _ => panic!("unable to access unknown nodes"),
    })
}

/// Returns true when the class definition has no observable side effects, i.e.
/// it is safe to drop when unused. Kept in sync with the `Decl::Class` arm of
/// `visit_mut_decl`'s drop predicate, which calls this.
fn class_def_is_side_effect_free(class: &Class, expr_ctx: ExprCtx) -> bool {
    class
        .super_class
        .as_deref()
        .map_or(true, |e| !e.may_have_side_effects(expr_ctx))
        && class.body.iter().all(|m| match m {
            ClassMember::Method(m) => !matches!(m.key, PropName::Computed(..)),
            ClassMember::ClassProp(m) => {
                !matches!(m.key, PropName::Computed(..))
                    && !m
                        .value
                        .as_deref()
                        .is_some_and(|e| e.may_have_side_effects(expr_ctx))
            }
            ClassMember::AutoAccessor(m) => {
                !matches!(m.key, Key::Public(PropName::Computed(..)))
                    && !m
                        .value
                        .as_deref()
                        .is_some_and(|e| e.may_have_side_effects(expr_ctx))
            }
            ClassMember::PrivateProp(m) => !m
                .value
                .as_deref()
                .is_some_and(|e| e.may_have_side_effects(expr_ctx)),
            ClassMember::StaticBlock(_) => false,
            ClassMember::TsIndexSignature(_)
            | ClassMember::Empty(_)
            | ClassMember::Constructor(_)
            | ClassMember::PrivateMethod(_) => true,
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        })
}

/// Returns true if references in an initializer can be attributed to the
/// initialized binding instead of being treated as eager top-level references.
fn can_attribute_initializer_refs_to_binding(expr: &Expr, expr_ctx: ExprCtx) -> bool {
    match expr {
        Expr::Fn(_) | Expr::Arrow(_) => true,
        Expr::Class(c) => {
            // Class heritage is evaluated while defining the class and can
            // throw even when evaluating the heritage expression itself is
            // pure. The remaining checks reject decorators, computed keys, and
            // static initialization, leaving only dependencies evaluated after
            // the class value is used (for example, method and constructor
            // bodies).
            c.class.super_class.is_none()
                && class_def_is_trivial(&c.class)
                && class_def_is_side_effect_free(&c.class, expr_ctx)
        }
        _ => false,
    }
}

impl Visit for Analyzer<'_> {
    noop_visit_type!();

    fn visit_callee(&mut self, n: &Callee) {
        n.visit_children_with(self);

        if let Callee::Expr(e) = n {
            if e.is_ident_ref_to("eval") {
                self.scope.found_direct_eval = true;
            }
        }
    }

    fn visit_assign_pat_prop(&mut self, n: &AssignPatProp) {
        n.visit_children_with(self);

        self.add(n.key.to_id(), true);
    }

    fn visit_class_decl(&mut self, n: &ClassDecl) {
        // A superclass that is a backward reference to an already-initialized
        // class can be attributed as a normal dependency edge, letting an
        // unreachable `extends` cycle collapse. A forward reference, a
        // non-identifier expression, or anything else is treated as a top-level
        // reference (the original behavior): it pins the referent as an entry
        // and preserves any cycle it belongs to. This keeps TDZ-observable
        // cycles such as `class A extends B {} class B extends A {}` (which
        // throws at runtime) from being eliminated.
        // The backward-reference optimization (attributing the `extends` edge
        // to the subclass so an unreachable cycle can collapse) is only applied
        // when it is provably safe. It requires the superclass to be an
        // identifier already initialized earlier in this scope, AND:
        //   - the subclass carries no decorators, and the superclass is not
        //     decorated either — a decorator runs at definition time and keeps
        //     a class observable independently of the cycle, so collapsing it
        //     could drop a sibling the decorator still needs;
        //   - neither class is in `top_retain`, which keeps it externally
        //     reachable.
        // Anything else falls back to the original behavior (the heritage
        // reference pins the referent as an entry, preserving the cycle).
        // Preserving an unused cycle is always safe; dropping a live one is the
        // bug.
        let super_id = n.class.super_class.as_deref().and_then(|sc| match sc {
            Expr::Ident(i) => Some(i.to_id()),
            _ => None,
        });
        let super_is_initialized_class_ref = class_def_is_trivial(&n.class)
            && !self.config.top_retain.contains(&n.ident.sym)
            && super_id.as_ref().is_some_and(|id| {
                self.initialized_classes.contains(id)
                    && !self.nontrivial_classes.contains(id)
                    && !self.config.top_retain.contains(&id.0)
            });

        if !super_is_initialized_class_ref {
            if let Some(super_class) = &n.class.super_class {
                super_class.visit_with(self);
            }
        }

        let id = n.ident.to_id();
        self.with_ast_path(id.clone(), |v| {
            let old = v.cur_class_id.take();

            if super_is_initialized_class_ref {
                if let Some(super_class) = &n.class.super_class {
                    super_class.visit_with(v);
                }
            }

            v.cur_class_id = Some(id.clone());
            n.ident.visit_with(v);
            n.class.decorators.visit_with(v);
            n.class.body.visit_with(v);
            v.cur_class_id = old;

            if !n.class.decorators.is_empty() {
                v.add(id, false);
            }
        });

        // A class that is not definition-time trivial evaluates something when
        // defined (decorators, computed keys, or static initializers) that may
        // read another class still in its TDZ. It is recorded so a later
        // subclass extending it will not collapse their cycle, and is itself
        // pinned as an entry so any cycle it participates in is kept alive.
        // Independently, a class whose definition has observable side effects
        // cannot be dropped either.
        let is_trivial = class_def_is_trivial(&n.class);
        if !is_trivial {
            self.nontrivial_classes.insert(n.ident.to_id());
        }
        if !is_trivial || !class_def_is_side_effect_free(&n.class, self.expr_ctx) {
            let idx = self.data.node(&n.ident.to_id());
            self.data.entries.insert(idx);
        }

        self.initialized_classes.insert(n.ident.to_id());
    }

    fn visit_class_expr(&mut self, n: &ClassExpr) {
        if let Some(ident) = &n.ident {
            // ClassDefinitionEvaluation creates a lexical binding for a named
            // class expression that is visible only inside the class
            // definition.
            let old = self.cur_class_id.replace(ident.to_id());
            n.visit_children_with(self);
            self.cur_class_id = old;
        } else {
            n.visit_children_with(self);
        }

        if !n.class.decorators.is_empty() {
            if let Some(i) = &n.ident {
                self.add(i.to_id(), false);
            }
        }
    }

    fn visit_export_named_specifier(&mut self, n: &ExportNamedSpecifier) {
        if let ModuleExportName::Ident(orig) = &n.orig {
            self.add(orig.to_id(), false);
        }
    }

    fn visit_export_decl(&mut self, n: &ExportDecl) {
        let name = match &n.decl {
            Decl::Class(c) => vec![c.ident.to_id()],
            Decl::Fn(f) => vec![f.ident.to_id()],
            Decl::Var(v) => v
                .decls
                .iter()
                .flat_map(|d| find_pat_ids(d).into_iter())
                .collect(),
            _ => Vec::new(),
        };
        for ident in name {
            self.add(ident, false);
        }

        n.visit_children_with(self)
    }

    fn visit_expr(&mut self, e: &Expr) {
        let old_in_var_decl = self.in_var_decl;

        self.in_var_decl = false;
        if let Expr::Ident(i) = e {
            self.add(i.to_id(), false);
            self.in_var_decl = old_in_var_decl;
            return;
        }

        e.visit_children_with(self);

        self.in_var_decl = old_in_var_decl;
    }

    fn visit_assign_expr(&mut self, n: &AssignExpr) {
        match n.op {
            op!("=") => {
                if let Some(i) = n.left.as_ident() {
                    self.add(i.to_id(), true);
                    n.right.visit_with(self);
                } else {
                    n.visit_children_with(self);
                }
            }
            _ => {
                if let Some(i) = n.left.as_ident() {
                    let id = i.to_id();
                    self.add(id.clone(), false);
                    self.add(id, true);
                    n.right.visit_with(self);
                } else {
                    n.visit_children_with(self);
                }
            }
        }
    }

    fn visit_jsx_element_name(&mut self, e: &JSXElementName) {
        if let JSXElementName::Ident(i) = e {
            self.add(i.to_id(), false);
            return;
        }

        e.visit_children_with(self);
    }

    fn visit_jsx_object(&mut self, e: &JSXObject) {
        if let JSXObject::Ident(i) = e {
            self.add(i.to_id(), false);
            return;
        }

        e.visit_children_with(self);
    }

    fn visit_arrow_expr(&mut self, n: &ArrowExpr) {
        self.with_scope(ScopeKind::ArrowFn, |v| {
            n.visit_children_with(v);

            if v.scope.found_direct_eval {
                v.scope.bindings_affected_by_eval = collect_decls(n);
            }
        })
    }

    fn visit_function(&mut self, n: &Function) {
        self.with_scope(ScopeKind::Fn, |v| {
            n.visit_children_with(v);

            if v.scope.found_direct_eval {
                v.scope.bindings_affected_by_eval = collect_decls(n);
            }

            if v.scope.found_arguemnts {
                v.scope.bindings_affected_by_arguements = find_pat_ids(&n.params);
            }
        })
    }

    fn visit_fn_decl(&mut self, n: &FnDecl) {
        let id = n.ident.to_id();
        self.with_ast_path(id.clone(), |v| {
            let old = v.cur_fn_id.take();
            v.cur_fn_id = Some(id.clone());
            n.visit_children_with(v);
            v.cur_fn_id = old;

            if !n.function.decorators.is_empty() {
                v.add(id, false);
            }
        })
    }

    fn visit_fn_expr(&mut self, n: &FnExpr) {
        if let Some(ident) = &n.ident {
            // `InstantiateOrdinaryFunctionExpression` creates a binding for a
            // named function expression in an environment local to the
            // function. It is therefore a self-reference, not a reference to an
            // outer declaration with the same symbol.
            let old = self.cur_fn_id.replace(ident.to_id());
            n.visit_children_with(self);
            self.cur_fn_id = old;
        } else {
            n.visit_children_with(self);
        }

        if !n.function.decorators.is_empty() {
            if let Some(i) = &n.ident {
                self.add(i.to_id(), false);
            }
        }
    }

    fn visit_pat(&mut self, p: &Pat) {
        if let Pat::Ident(i) = p {
            if !self.in_var_decl {
                self.add(i.to_id(), true);
            }
            return;
        }

        p.visit_children_with(self);
    }

    fn visit_prop(&mut self, p: &Prop) {
        if let Prop::Shorthand(i) = p {
            self.add(i.to_id(), false);
            return;
        }

        p.visit_children_with(self);
    }

    fn visit_var_declarator(&mut self, n: &VarDeclarator) {
        let old = self.in_var_decl;

        self.in_var_decl = true;
        n.name.visit_with(self);

        self.in_var_decl = false;
        match (&n.name, n.init.as_deref()) {
            // When a function or a side-effect-free class directly initializes
            // a variable, its deferred references are dependencies of that
            // variable rather than top-level entries. Keep this limited to
            // direct values: attributing an arbitrary initializer to the
            // binding could hide its eager side effects or TDZ errors.
            (Pat::Ident(binding), Some(init))
                if can_attribute_initializer_refs_to_binding(init, self.expr_ctx) =>
            {
                self.with_ast_path(binding.to_id(), |v| n.init.visit_with(v));
            }
            _ => n.init.visit_with(self),
        }

        self.in_var_decl = old;
    }
}

impl Repeated for TreeShaker {
    fn changed(&self) -> bool {
        self.changed
    }

    fn reset(&mut self) {
        self.pass += 1;
        self.changed = false;
    }
}

impl TreeShaker {
    fn drop_ast_node<N>(&mut self, node: &N)
    where
        N: for<'aa> VisitWith<Dropper<'aa>>,
    {
        self.data
            .drop_ast_node(node, self.cur_fn_id.clone(), self.cur_class_id.clone());
    }

    fn visit_mut_stmt_likes<T>(&mut self, stmts: &mut Vec<T>)
    where
        T: StmtLike + ModuleItemLike + VisitMutWith<Self> + Send + Sync,
        Vec<T>: VisitMutWith<Self>,
    {
        if let Some(Stmt::Expr(ExprStmt { expr, .. })) = stmts.first().and_then(|s| s.as_stmt()) {
            if let Expr::Lit(Lit::Str(v)) = &**expr {
                if &*v.value == "use asm" {
                    return;
                }
            }
        }

        self.visit_mut_par(cpu_count() * 8, stmts);

        stmts.retain(|s| match s.as_stmt() {
            Some(Stmt::Empty(..)) => false,
            Some(Stmt::Block(s)) if s.is_empty() => {
                #[cfg(debug_assertions)]
                debug!("Dropping an empty block statement");
                false
            }
            _ => true,
        });
    }

    fn can_drop_binding(&self, name: Id, is_var: bool) -> bool {
        if !self.config.top_level {
            if is_var {
                if !self.in_fn {
                    return false;
                }
            } else if !self.in_non_top_level_lexical_scope {
                return false;
            }
        }

        if !self.config.top_retain.is_empty() && self.config.top_retain.contains(&name.0) {
            return false;
        }

        match self.data.used_names.get(&name) {
            Some(v) => v.usage == 0 && v.assign == 0,
            None => true,
        }
    }

    fn can_drop_assignment_to(&self, name: Id, is_var: bool) -> bool {
        if !self.config.top_level {
            if is_var {
                if !self.in_fn {
                    return false;
                }
            } else if !self.in_non_top_level_lexical_scope {
                return false;
            }

            // Abort if the variable is declared on top level scope.
            if let Some(&ix) = self.data.graph_ix.get(&name) {
                if self.data.entries.contains(&ix) {
                    return false;
                }
            }
        }

        if !self.config.top_retain.is_empty() && self.config.top_retain.contains(&name.0) {
            return false;
        }

        // If the name is unresolved, it should be preserved
        self.expr_ctx.unresolved_ctxt != name.1
            && self
                .data
                .used_names
                .get(&name)
                .map(|v| v.usage == 0)
                .unwrap_or_default()
    }

    /// Drops RHS from `null && foo`
    fn optimize_bin_expr(&mut self, n: &mut Expr) {
        let Expr::Bin(b) = n else {
            return;
        };

        if b.op == op!("&&") && b.left.as_pure_bool(self.expr_ctx) == Known(false) {
            self.drop_ast_node(&b.right);
            *n = *b.left.take();
            self.changed = true;
            return;
        }

        if b.op == op!("||") && b.left.as_pure_bool(self.expr_ctx) == Known(true) {
            self.drop_ast_node(&b.right);
            *n = *b.left.take();
            self.changed = true;
        }
    }

    fn visit_mut_par<N>(&mut self, _threshold: usize, nodes: &mut [N])
    where
        N: Send + Sync + VisitMutWith<Self>,
    {
        for n in nodes {
            n.visit_mut_with(self);
        }
    }
}

/// Top-level declared identifiers, without descending into function bodies.
fn push_decl_binding_ids(decl: &Decl, out: &mut Vec<Id>) {
    match decl {
        Decl::Class(c) => out.push(c.ident.to_id()),
        Decl::Fn(f) => out.push(f.ident.to_id()),
        Decl::Var(v) => {
            for d in &v.decls {
                out.extend(find_pat_ids::<_, Id>(&d.name));
            }
        }
        _ => {}
    }
}

/// Collects `var` bindings that hoist to the enclosing top-level (module or
/// script) scope: `var`s anywhere except inside a nested function scope. Used
/// alongside the immediate top-level declarations so a `var` hoisted out of a
/// top-level block (e.g. `if (c) { var x }`) stays visible to a root `eval`.
#[derive(Default)]
struct RootHoistedVars {
    ids: Vec<Id>,
}

impl Visit for RootHoistedVars {
    noop_visit_type!();

    // Nested function scopes don't hoist their `var`s to the root.
    fn visit_function(&mut self, _: &Function) {}

    fn visit_arrow_expr(&mut self, _: &ArrowExpr) {}

    fn visit_constructor(&mut self, _: &Constructor) {}

    fn visit_var_decl(&mut self, n: &VarDecl) {
        if n.kind == VarDeclKind::Var {
            for d in &n.decls {
                self.ids.extend(find_pat_ids::<_, Id>(&d.name));
            }
        }
    }
}

impl VisitMut for TreeShaker {
    noop_visit_mut_type!();

    fn visit_mut_assign_expr(&mut self, n: &mut AssignExpr) {
        n.visit_mut_children_with(self);

        if let Some(id) = n.left.as_ident() {
            // TODO: `var`
            if self.can_drop_assignment_to(id.to_id(), false)
                && !n.right.may_have_side_effects(self.expr_ctx)
            {
                self.changed = true;
                #[cfg(debug_assertions)]
                debug!("Dropping an assignment to `{}` because it's not used", id);
                self.drop_ast_node(&n.left);

                n.left.take();
            }
        }
    }

    fn visit_mut_block_stmt(&mut self, n: &mut BlockStmt) {
        let old_in_non_top_level_lexical_scope = self.in_non_top_level_lexical_scope;
        self.in_non_top_level_lexical_scope = true;
        n.visit_mut_children_with(self);
        self.in_non_top_level_lexical_scope = old_in_non_top_level_lexical_scope;
    }

    fn visit_mut_function_body(&mut self, n: &mut FunctionBody) {
        let old_in_non_top_level_lexical_scope = self.in_non_top_level_lexical_scope;
        self.in_non_top_level_lexical_scope = true;
        n.visit_mut_children_with(self);
        self.in_non_top_level_lexical_scope = old_in_non_top_level_lexical_scope;
    }

    fn visit_mut_arrow_function_body(&mut self, n: &mut ArrowFunctionBody) {
        let old_in_fn = self.in_fn;
        self.in_fn = true;
        n.visit_mut_children_with(self);
        self.in_fn = old_in_fn;
    }

    fn visit_mut_class_decl(&mut self, n: &mut ClassDecl) {
        // Same shape as `Analyzer::visit_class_decl`: the superclass is
        // visited outside the class's own binding, the body inside it.
        n.class.super_class.visit_mut_with(self);

        let old = self.cur_class_id.replace(n.ident.to_id());
        n.class.decorators.visit_mut_with(self);
        n.class.body.visit_mut_with(self);
        self.cur_class_id = old;
    }

    fn visit_mut_class_expr(&mut self, n: &mut ClassExpr) {
        if let Some(i) = &n.ident {
            let old = self.cur_class_id.replace(i.to_id());
            n.visit_mut_children_with(self);
            self.cur_class_id = old;
        } else {
            n.visit_mut_children_with(self);
        }
    }

    fn visit_mut_class_members(&mut self, members: &mut Vec<ClassMember>) {
        self.visit_mut_par(cpu_count() * 8, members);
    }

    fn visit_mut_decl(&mut self, n: &mut Decl) {
        n.visit_mut_children_with(self);

        match n {
            Decl::Fn(f) if self.can_drop_binding(f.ident.to_id(), true) => {
                #[cfg(debug_assertions)]
                debug!("Dropping function `{}` as it's not used", f.ident);
                self.changed = true;

                self.drop_ast_node(&*f);

                n.take();
            }
            Decl::Class(c)
                if self.can_drop_binding(c.ident.to_id(), false)
                    && class_def_is_side_effect_free(&c.class, self.expr_ctx) =>
            {
                #[cfg(debug_assertions)]
                debug!("Dropping class `{}` as it's not used", c.ident);
                self.changed = true;

                self.drop_ast_node(&*c);
                n.take();
            }
            _ => {}
        }
    }

    fn visit_mut_export_decl(&mut self, n: &mut ExportDecl) {
        match &mut n.decl {
            Decl::Var(v) => {
                for decl in v.decls.iter_mut() {
                    decl.init.visit_mut_with(self);
                }
            }
            _ => {
                // Bypass visit_mut_decl
                n.decl.visit_mut_children_with(self);
            }
        }
    }

    /// Noop.
    fn visit_mut_export_default_decl(&mut self, _: &mut ExportDefaultDecl) {}

    fn visit_mut_expr(&mut self, n: &mut Expr) {
        n.visit_mut_children_with(self);

        if self.evaluate {
            self.optimize_bin_expr(n);
        }

        if let Expr::Call(CallExpr {
            callee: Callee::Expr(callee),
            args,
            ..
        }) = n
        {
            //
            if args.is_empty() {
                match &mut **callee {
                    Expr::Fn(FnExpr {
                        ident: None,
                        function: f,
                    }) if matches!(
                        &**f,
                        Function {
                            is_async: false,
                            is_generator: false,
                            body: Some(..),
                            ..
                        }
                    ) && f.params.is_empty()
                        && f.body.as_ref().is_some_and(|body| body.stmts.len() == 1) =>
                    {
                        if let Some(Stmt::Return(ReturnStmt { arg: Some(arg), .. })) =
                            f.body.as_mut().and_then(|body| body.stmts.first_mut())
                        {
                            if let Expr::Object(ObjectLit { props, .. }) = &**arg {
                                if props.iter().all(|p| match p {
                                    PropOrSpread::Spread(_) => false,
                                    PropOrSpread::Prop(p) => match &**p {
                                        Prop::Shorthand(_) => true,
                                        Prop::KeyValue(p) => p.value.is_ident(),
                                        _ => false,
                                    },
                                    #[cfg(swc_ast_unknown)]
                                    _ => panic!("unable to access unknown nodes"),
                                }) {
                                    self.changed = true;
                                    #[cfg(debug_assertions)]
                                    debug!("Dropping a wrapped esm");
                                    *n = *arg.take();
                                    return;
                                }
                            }
                        }
                    }
                    _ => (),
                }
            }
        }

        if let Expr::Assign(a) = n {
            if match &a.left {
                AssignTarget::Simple(l) => l.is_invalid(),
                AssignTarget::Pat(l) => l.is_invalid(),
                #[cfg(swc_ast_unknown)]
                _ => panic!("unable to access unknown nodes"),
            } {
                *n = *a.right.take();
            }
        }

        if !n.is_invalid() {
            debug_assert_valid(n);
        }
    }

    fn visit_mut_fn_decl(&mut self, n: &mut FnDecl) {
        let old = self.cur_fn_id.replace(n.ident.to_id());
        n.visit_mut_children_with(self);
        self.cur_fn_id = old;
    }

    fn visit_mut_fn_expr(&mut self, n: &mut FnExpr) {
        if let Some(i) = &n.ident {
            let old = self.cur_fn_id.replace(i.to_id());
            n.visit_mut_children_with(self);
            self.cur_fn_id = old;
        } else {
            n.visit_mut_children_with(self);
        }
    }

    fn visit_mut_expr_or_spreads(&mut self, n: &mut Vec<ExprOrSpread>) {
        self.visit_mut_par(cpu_count() * 8, n);
    }

    fn visit_mut_exprs(&mut self, n: &mut Vec<Box<Expr>>) {
        self.visit_mut_par(cpu_count() * 8, n);
    }

    fn visit_mut_for_head(&mut self, n: &mut ForHead) {
        match n {
            ForHead::VarDecl(..) | ForHead::UsingDecl(..) => {}
            ForHead::Pat(v) => {
                v.visit_mut_with(self);
            }
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        }
    }

    fn visit_mut_function(&mut self, n: &mut Function) {
        let old_in_fn = self.in_fn;
        self.in_fn = true;
        n.visit_mut_children_with(self);
        self.in_fn = old_in_fn;
    }

    fn visit_mut_import_specifiers(&mut self, ss: &mut Vec<ImportSpecifier>) {
        ss.retain(|s| {
            let local = match s {
                ImportSpecifier::Named(l) => &l.local,
                ImportSpecifier::Default(l) => &l.local,
                ImportSpecifier::Namespace(l) => &l.local,
                #[cfg(swc_ast_unknown)]
                _ => panic!("unable to access unknown nodes"),
            };

            if self.can_drop_binding(local.to_id(), false) {
                #[cfg(debug_assertions)]
                debug!(
                    "Dropping import specifier `{}` because it's not used",
                    local
                );
                self.changed = true;
                return false;
            }

            true
        });
    }

    fn visit_mut_module(&mut self, m: &mut Module) {
        debug_assert_valid(m);

        #[cfg(debug_assertions)]
        let _tracing = span!(Level::ERROR, "tree-shaker", pass = self.pass).entered();

        if !self.data.initialized {
            let mut data = Data {
                initialized: true,
                ..Default::default()
            };

            {
                let mut analyzer = Analyzer {
                    config: &self.config,
                    expr_ctx: self.expr_ctx,
                    in_var_decl: false,
                    scope: Default::default(),
                    data: &mut data,
                    cur_class_id: Default::default(),
                    cur_fn_id: Default::default(),
                    initialized_classes: Default::default(),
                    nontrivial_classes: Default::default(),
                };
                m.visit_with(&mut analyzer);

                if analyzer.scope.found_direct_eval {
                    // A direct `eval` reaching the root can resolve any
                    // top-level binding by name. Pin the module's top-level
                    // declarations as graph entries so DCE can't drop them.
                    // Unlike `collect_decls`, we do NOT descend into function
                    // bodies: a top-level `eval` cannot observe bindings nested
                    // inside another scope.
                    let mut ids = Vec::new();
                    for item in &m.body {
                        match item {
                            ModuleItem::Stmt(Stmt::Decl(d)) => push_decl_binding_ids(d, &mut ids),
                            ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(e)) => {
                                push_decl_binding_ids(&e.decl, &mut ids)
                            }
                            ModuleItem::ModuleDecl(ModuleDecl::Import(i)) => {
                                for spec in &i.specifiers {
                                    ids.push(match spec {
                                        ImportSpecifier::Named(s) => s.local.to_id(),
                                        ImportSpecifier::Default(s) => s.local.to_id(),
                                        ImportSpecifier::Namespace(s) => s.local.to_id(),
                                        #[cfg(swc_ast_unknown)]
                                        _ => continue,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }

                    // Also pin `var`s hoisted out of nested top-level
                    // statements (e.g. `if (c) { var x }`), visible to a root
                    // `eval`.
                    let mut hoisted = RootHoistedVars::default();
                    m.visit_with(&mut hoisted);
                    ids.extend(hoisted.ids);

                    for id in ids {
                        // Pin as a graph entry so `subtract_cycles` never
                        // subtracts it (survives Repeat passes), and bump usage
                        // so a lone binding — which has no in-graph references
                        // — isn't dropped by `can_drop_binding`.
                        let ix = analyzer.data.node(&id);
                        analyzer.data.entries.insert(ix);
                        analyzer.data.used_names.entry(id).or_default().usage += 1;
                    }
                }
            }
            data.subtract_cycles();
            self.data = data;
        } else {
            self.data.subtract_cycles();
        }

        m.visit_mut_children_with(self);
    }

    fn visit_mut_module_item(&mut self, n: &mut ModuleItem) {
        match n {
            ModuleItem::ModuleDecl(ModuleDecl::Import(i)) => {
                let is_for_side_effect = i.specifiers.is_empty();

                i.visit_mut_with(self);

                if !self.config.preserve_imports_with_side_effects
                    && !is_for_side_effect
                    && i.specifiers.is_empty()
                {
                    #[cfg(debug_assertions)]
                    debug!("Dropping an import because it's not used");
                    self.changed = true;
                    *n = EmptyStmt { span: DUMMY_SP }.into();
                }
            }
            _ => {
                n.visit_mut_children_with(self);
            }
        }
        debug_assert_valid(n);
    }

    fn visit_mut_module_items(&mut self, s: &mut Vec<ModuleItem>) {
        self.visit_mut_stmt_likes(s);
    }

    fn visit_mut_opt_vec_expr_or_spreads(&mut self, n: &mut Vec<Option<ExprOrSpread>>) {
        self.visit_mut_par(cpu_count() * 8, n);
    }

    fn visit_mut_prop_or_spreads(&mut self, n: &mut Vec<PropOrSpread>) {
        self.visit_mut_par(cpu_count() * 8, n);
    }

    fn visit_mut_script(&mut self, m: &mut Script) {
        #[cfg(debug_assertions)]
        let _tracing = span!(Level::ERROR, "tree-shaker", pass = self.pass).entered();

        if !self.data.initialized {
            let mut data = Data {
                initialized: true,
                ..Default::default()
            };

            {
                let mut analyzer = Analyzer {
                    config: &self.config,
                    expr_ctx: self.expr_ctx,
                    in_var_decl: false,
                    scope: Default::default(),
                    data: &mut data,
                    cur_class_id: Default::default(),
                    cur_fn_id: Default::default(),
                    initialized_classes: Default::default(),
                    nontrivial_classes: Default::default(),
                };
                m.visit_with(&mut analyzer);

                // A direct `eval` can reference any binding in its enclosing
                // lexical scope chain, up to the top level. `found_direct_eval`
                // is propagated to the root scope, but unlike function scopes
                // (see `with_scope`), the root never consumed it, so top-level
                // declarations reachable by a direct `eval` were dropped.
                // Preserve them here.
                if analyzer.scope.found_direct_eval {
                    let mut ids = Vec::new();
                    for stmt in &m.body {
                        if let Stmt::Decl(d) = stmt {
                            push_decl_binding_ids(d, &mut ids);
                        }
                    }

                    // Also pin `var`s hoisted out of nested top-level
                    // statements (e.g. `if (c) { var x }`), visible to a root
                    // `eval`.
                    let mut hoisted = RootHoistedVars::default();
                    m.visit_with(&mut hoisted);
                    ids.extend(hoisted.ids);

                    for id in ids {
                        // Pin as a graph entry so `subtract_cycles` never
                        // subtracts it (survives Repeat passes), and bump usage
                        // so a lone binding — which has no in-graph references
                        // — isn't dropped by `can_drop_binding`.
                        let ix = analyzer.data.node(&id);
                        analyzer.data.entries.insert(ix);
                        analyzer.data.used_names.entry(id).or_default().usage += 1;
                    }
                }
            }
            data.subtract_cycles();
            self.data = data;
        } else {
            self.data.subtract_cycles();
        }

        m.visit_mut_children_with(self);
    }

    fn visit_mut_stmt(&mut self, s: &mut Stmt) {
        s.visit_mut_children_with(self);

        if let Stmt::Decl(Decl::Var(v)) = s {
            if v.decls.is_empty() {
                s.take();
                return;
            }
        }

        debug_assert_valid(s);

        if let Stmt::Decl(Decl::Var(v)) = s {
            let span = v.span;
            let cnt = v.decls.len();

            // If all name is droppable, do so.
            if cnt != 0
                && v.decls.iter().all(|vd| match &vd.name {
                    Pat::Ident(i) => self.can_drop_binding(i.to_id(), v.kind == VarDeclKind::Var),
                    _ => false,
                })
            {
                for decl in v.decls.iter() {
                    self.drop_ast_node(&decl.name);
                }

                let exprs = v
                    .decls
                    .take()
                    .into_iter()
                    .filter_map(|v| v.init)
                    .collect::<Vec<_>>();

                #[cfg(debug_assertions)]
                debug!(
                    count = cnt,
                    "Dropping names of variables as they are not used",
                );
                self.changed = true;

                if exprs.is_empty() {
                    *s = EmptyStmt { span: DUMMY_SP }.into();
                    return;
                } else {
                    *s = ExprStmt {
                        span,
                        expr: Expr::from_exprs(exprs),
                    }
                    .into();
                }
            }
        }

        if let Stmt::Decl(Decl::Var(v)) = s {
            if v.decls.is_empty() {
                *s = EmptyStmt { span: DUMMY_SP }.into();
            }
        }

        debug_assert_valid(s);
    }

    fn visit_mut_stmts(&mut self, s: &mut Vec<Stmt>) {
        self.visit_mut_stmt_likes(s);
    }

    fn visit_mut_unary_expr(&mut self, n: &mut UnaryExpr) {
        if matches!(n.op, op!("delete")) {
            return;
        }
        n.visit_mut_children_with(self);
    }

    #[cfg_attr(
        all(debug_assertions, feature = "debug"),
        tracing::instrument(level = "debug", skip_all)
    )]
    fn visit_mut_using_decl(&mut self, n: &mut UsingDecl) {
        for decl in n.decls.iter_mut() {
            decl.init.visit_mut_with(self);
        }
    }

    fn visit_mut_var_decl(&mut self, n: &mut VarDecl) {
        let old_var_decl_kind = self.var_decl_kind;
        self.var_decl_kind = Some(n.kind);
        n.visit_mut_children_with(self);
        self.var_decl_kind = old_var_decl_kind;
    }

    fn visit_mut_var_decl_or_expr(&mut self, n: &mut VarDeclOrExpr) {
        match n {
            VarDeclOrExpr::VarDecl(..) => {}
            // Only initializers of `using` declarations are visited, same as
            // `visit_mut_using_decl`.
            VarDeclOrExpr::UsingDecl(v) => {
                v.visit_mut_with(self);
            }
            VarDeclOrExpr::Expr(v) => {
                v.visit_mut_with(self);
            }
            #[cfg(swc_ast_unknown)]
            _ => panic!("unable to access unknown nodes"),
        }
    }

    fn visit_mut_var_declarator(&mut self, v: &mut VarDeclarator) {
        v.visit_mut_children_with(self);

        if let Pat::Ident(i) = &v.name {
            let can_drop = if let Some(init) = &v.init {
                !init.may_have_side_effects(self.expr_ctx)
            } else {
                true
            };

            if can_drop
                && self.can_drop_binding(i.to_id(), self.var_decl_kind == Some(VarDeclKind::Var))
            {
                self.changed = true;
                #[cfg(debug_assertions)]
                debug!("Dropping {} because it's not used", i);
                self.drop_ast_node(&*v);
                v.name.take();
            }
        }
    }

    fn visit_mut_var_declarators(&mut self, n: &mut Vec<VarDeclarator>) {
        self.visit_mut_par(cpu_count() * 8, n);

        n.retain(|v| !v.name.is_invalid());
    }

    fn visit_mut_with_stmt(&mut self, n: &mut WithStmt) {
        n.obj.visit_mut_with(self);
    }
}

impl Scope<'_> {
    /// Returns true if it's not in a function or class.
    fn is_ast_path_empty(&self) -> bool {
        !self.parent_has_ast_path && self.ast_path.is_empty()
    }
}
