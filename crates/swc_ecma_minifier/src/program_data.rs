use std::collections::hash_map::Entry;

use indexmap::IndexSet;
use rustc_hash::{FxBuildHasher, FxHashMap};
use swc_atoms::Wtf8Atom;
use swc_common::SyntaxContext;
use swc_ecma_ast::*;
use swc_ecma_utils::{Merge, Type, Value};
use swc_ecma_visit::VisitWith;

use crate::usage_analyzer::{
    alias::{Access, AccessKind},
    analyzer::{
        analyze_with_custom_storage,
        storage::{ScopeDataLike, Storage, VarDataLike},
        Ctx, ScopeKind, UsageAnalyzer,
    },
    marks::Marks,
    util::is_global_var_with_pure_property_access,
};

pub(crate) fn analyze<N>(n: &N, marks: Option<Marks>, collect_property_atoms: bool) -> ProgramData
where
    N: VisitWith<UsageAnalyzer<ProgramData>>,
{
    let data = if collect_property_atoms {
        ProgramData {
            property_atoms: Some(Vec::with_capacity(128)),
            ..Default::default()
        }
    } else {
        ProgramData::default()
    };

    analyze_with_custom_storage(data, n, marks)
}

/// Analyzed info of a whole program we are working on.
#[derive(Debug, Default)]
pub(crate) struct ProgramData {
    pub(crate) vars: FxHashMap<Id, VarUsageInfo>,

    initialized_vars: IndexSet<Id, FxBuildHasher>,

    scopes: Vec<ScopeData>,

    pub(crate) property_atoms: Option<Vec<Wtf8Atom>>,
}

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy)]
    pub(crate) struct VarUsageInfoFlags: u32 {
        const INLINE_PREVENTED          = 1 << 0;
        /// `false` if it's only used.
        const DECLARED                  = 1 << 1;
        /// `true` if the enclosing function defines this variable as a parameter.
        const DECLARED_AS_FN_PARAM      = 1 << 2;
        const DECLARED_AS_FN_DECL       = 1 << 3;
        const DECLARED_AS_FN_EXPR       = 1 << 4;
        const DECLARED_AS_FOR_INIT      = 1 << 5;
        /// The variable itself is reassigned in the current module.
        const REASSIGNED                = 1 << 6;
        const HAS_PROPERTY_ACCESS       = 1 << 7;
        const EXPORTED                  = 1 << 8;
        /// True if used **above** the declaration or in init. (Not eval order).
        const USED_ABOVE_DECL           = 1 << 9;
        /// `true` if it's declared by function parameters or variables declared in
        /// a closest function and used only within it and not used by child
        /// functions.
        const IS_FN_LOCAL               = 1 << 10;
        const USED_IN_NON_CHILD_FN      = 1 << 11;
        /// `true` if all its assign happens in the same function scope it's defined
        const ASSIGNED_FN_LOCAL         = 1 << 12;
        const EXECUTED_MULTIPLE_TIME    = 1 << 13;
        const USED_IN_COND              = 1 << 14;
        const VAR_INITIALIZED           = 1 << 15;
        const DECLARED_AS_CATCH_PARAM   = 1 << 16;
        const NO_SIDE_EFFECT_FOR_MEMBER_ACCESS = 1 << 17;
        /// `a` in `foo(a)` or `foo({ a })`.
        const USED_AS_REF               = 1 << 18;
        const USED_AS_ARG               = 1 << 19;
        const INDEXED_WITH_DYNAMIC_KEY  = 1 << 20;
        const PURE_FN                   = 1 << 21;
        /// Is the variable declared in top level?
        const IS_TOP_LEVEL              = 1 << 22;
        const USED_RECURSIVELY          = 1 << 23;

        /// `a` in `foo(<a />)`
        const USED_AS_JSX_CALLEE       = 1 << 24;

        /// The variable is declared without initializer.
        const LAZY_INIT                 = 1 << 25;

        /// The binding's value may be changed by another module.
        const EXTERNALLY_MUTABLE        = 1 << 26;

        /// A property of the binding is mutated at a position where a read of
        /// the binding counts as a usage.
        ///
        /// A mutation is not counted here when it is in the body of the class or
        /// function that the binding names, or in the side-effect-free
        /// initializer of the variable `v` in `var v = ...`. The usage analyzer
        /// also ignores reads of the binding at these positions.
        ///
        /// A self mutation such as `C.x = v` in a method of class `C` does not
        /// set this flag. Like a self read, it runs only after code outside the
        /// body gets a reference to `C`, so it does not keep an otherwise
        /// unused declaration alive. [VarUsageInfo::property_mutation_count]
        /// still counts self mutations.
        const PROPERTY_MUTATED_OUTSIDE_SELF = 1 << 27;
    }

    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) struct ScopeData: u8 {
        const HAS_WITH_STMT  = 1 << 0;
        const HAS_EVAL_CALL  = 1 << 1;
        const USED_ARGUMENTS = 1 << 2;
        const IS_FN = 1 << 3;
        const IS_ARROW = 1 <<4;
    }
}

#[derive(Debug, Clone)]
pub(crate) struct VarUsageInfo {
    pub(crate) flags: VarUsageInfoFlags,
    /// The number of direct reference to this identifier.
    pub(crate) ref_count: u32,
    pub(crate) declared_count: u32,

    /// The number of assign and initialization to this identifier.
    pub(crate) assign_count: u32,

    /// The number of direct and indirect reference to this identifier.
    /// ## Things to note
    ///
    /// - Update is counted as usage, but assign is not
    pub(crate) usage_count: u32,

    pub(crate) property_mutation_count: u32,

    pub(crate) var_kind: Option<VarDeclKind>,
    pub(crate) merged_var_type: Option<Value<Type>>,

    pub(crate) callee_count: u32,
    pub(crate) param_count: Option<Value<u8>>,

    /// `infects_to`. This should be renamed, but it will be done with another
    /// PR. (because it's hard to review)
    infects_to: Vec<Access>,
    /// Only **string** properties.
    pub(crate) accessed_props: FxHashMap<Wtf8Atom, u32>,
}

impl Default for VarUsageInfo {
    fn default() -> Self {
        const DEFAULT_FLAGS: VarUsageInfoFlags =
            VarUsageInfoFlags::ASSIGNED_FN_LOCAL.union(VarUsageInfoFlags::IS_FN_LOCAL);
        Self {
            flags: DEFAULT_FLAGS,
            ref_count: Default::default(),
            declared_count: Default::default(),
            assign_count: Default::default(),
            usage_count: Default::default(),
            property_mutation_count: Default::default(),
            var_kind: Default::default(),
            merged_var_type: Default::default(),
            callee_count: Default::default(),
            param_count: Default::default(),
            infects_to: Default::default(),
            accessed_props: Default::default(),
        }
    }
}

impl VarUsageInfo {
    pub(crate) fn is_infected(&self) -> bool {
        !self.infects_to.is_empty()
    }

    /// The variables whose values can flow into this variable.
    pub(crate) fn infected_by(&self) -> impl Iterator<Item = &Id> {
        self.infects_to.iter().map(|(id, _)| id)
    }

    /// Whether the binding's value may change after initialization.
    pub(crate) fn may_change(&self) -> bool {
        self.flags
            .intersects(VarUsageInfoFlags::REASSIGNED | VarUsageInfoFlags::EXTERNALLY_MUTABLE)
    }

    /// The variable itself or a property of it is modified.
    pub(crate) fn mutated(&self) -> bool {
        self.assign_count > 1 || self.property_mutation_count > 0
    }

    pub(crate) fn can_inline_fn_once(&self, is_generator: bool) -> bool {
        if is_generator
            && self
                .flags
                .contains(VarUsageInfoFlags::EXECUTED_MULTIPLE_TIME)
        {
            return false;
        }

        (self.callee_count > 0
            || !self
                .flags
                .contains(VarUsageInfoFlags::EXECUTED_MULTIPLE_TIME)
                && (self.flags.contains(VarUsageInfoFlags::IS_FN_LOCAL)
                    || !self.flags.contains(VarUsageInfoFlags::USED_IN_NON_CHILD_FN)))
            && !self.flags.contains(VarUsageInfoFlags::USED_AS_JSX_CALLEE)
            && !(self.flags.contains(
                VarUsageInfoFlags::USED_RECURSIVELY.union(VarUsageInfoFlags::HAS_PROPERTY_ACCESS),
            ) && self.property_mutation_count != 0)
    }

    pub(crate) fn initialized(&self) -> bool {
        self.flags.intersects(
            VarUsageInfoFlags::VAR_INITIALIZED
                .union(VarUsageInfoFlags::DECLARED_AS_FN_PARAM)
                .union(VarUsageInfoFlags::DECLARED_AS_CATCH_PARAM),
        )
    }
}

impl Storage for ProgramData {
    type ScopeData = ScopeData;
    type VarData = VarUsageInfo;

    fn new_child(&mut self) -> Self {
        let scopes = std::mem::take(&mut self.scopes);
        let property_atoms = std::mem::take(&mut self.property_atoms);
        Self {
            scopes,
            property_atoms,
            ..Default::default()
        }
    }

    fn scope(&mut self, ctxt: swc_common::SyntaxContext) -> &mut Self::ScopeData {
        let ctxt = ctxt.as_u32() as usize;
        if self.scopes.len() <= ctxt {
            self.scopes.resize(ctxt + 1, ScopeData::default());
        }
        &mut self.scopes[ctxt]
    }

    fn scopes(&self) -> &[ScopeData] {
        &self.scopes
    }

    fn var_or_default(&mut self, id: Id) -> &mut Self::VarData {
        self.vars.entry(id).or_default()
    }

    fn merge(&mut self, kind: ScopeKind, child: Self) {
        // Take the data back
        // Corresponding to [Self::new_child]
        self.scopes = child.scopes;
        self.property_atoms = child.property_atoms;

        self.vars.reserve(child.vars.len());
        for (id, mut var_info) in child.vars {
            // trace!("merge({:?},{}{:?})", kind, id.0, id.1);
            match self.vars.entry(id) {
                Entry::Occupied(mut e) => {
                    let inited = if !var_info.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED)
                        && e.get().flags.contains(VarUsageInfoFlags::VAR_INITIALIZED)
                        && var_info.ref_count > 0
                    {
                        self.initialized_vars.contains(e.key())
                    } else {
                        false
                    };
                    let e = e.get_mut();

                    if var_info.flags.contains(VarUsageInfoFlags::INLINE_PREVENTED) {
                        e.flags.insert(VarUsageInfoFlags::INLINE_PREVENTED);
                    }
                    let var_assigned = var_info.assign_count > 0
                        || (var_info.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED)
                            && !e.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED));

                    if var_info.assign_count > 0 && e.initialized() {
                        e.flags.insert(VarUsageInfoFlags::REASSIGNED);
                    }

                    if var_info.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED) {
                        // If it is inited in some other child scope and also
                        // inited in current scope
                        if e.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED) || e.ref_count > 0 {
                            e.flags.insert(VarUsageInfoFlags::REASSIGNED);
                        } else {
                            // If it is referred outside child scope, it will
                            // be marked as var_initialized false
                            e.flags.insert(VarUsageInfoFlags::VAR_INITIALIZED);
                        }
                    } else {
                        // If it is inited in some other child scope, but
                        // referenced in current child scope
                        if e.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED)
                            && var_info.ref_count > 0
                            && !inited
                        {
                            e.flags.remove(VarUsageInfoFlags::VAR_INITIALIZED);
                            e.flags.insert(VarUsageInfoFlags::REASSIGNED);
                        }
                    }

                    if let Some(ty) = var_info.merged_var_type {
                        e.merged_var_type.merge(Some(ty));
                    }

                    e.ref_count += var_info.ref_count;
                    e.property_mutation_count |= var_info.property_mutation_count;
                    e.declared_count += var_info.declared_count;
                    e.assign_count += var_info.assign_count;
                    e.usage_count += var_info.usage_count;
                    if !var_info.infects_to.is_empty() {
                        e.infects_to.extend(var_info.infects_to);
                    }
                    e.callee_count += var_info.callee_count;

                    if let Some(param_count) = var_info.param_count {
                        e.param_count = match (e.param_count, param_count) {
                            (Some(Value::Known(v1)), Value::Known(v2)) if v1 == v2 => {
                                Some(Value::Known(v1))
                            }
                            (None, Value::Known(v)) => Some(Value::Known(v)),
                            (Some(Value::Known(_)), Value::Known(_))
                            | (Some(Value::Unknown), _)
                            | (_, Value::Unknown) => Some(Value::Unknown),
                        };
                    }

                    if !var_info.accessed_props.is_empty() {
                        for (k, v) in var_info.accessed_props {
                            *e.accessed_props.entry(k).or_default() += v;
                        }
                    }

                    const MERGED_FLAGS: VarUsageInfoFlags = VarUsageInfoFlags::REASSIGNED
                        .union(VarUsageInfoFlags::EXTERNALLY_MUTABLE)
                        .union(VarUsageInfoFlags::PROPERTY_MUTATED_OUTSIDE_SELF)
                        .union(VarUsageInfoFlags::HAS_PROPERTY_ACCESS)
                        .union(VarUsageInfoFlags::EXPORTED)
                        .union(VarUsageInfoFlags::DECLARED)
                        .union(VarUsageInfoFlags::DECLARED_AS_FN_PARAM)
                        .union(VarUsageInfoFlags::DECLARED_AS_FN_DECL)
                        .union(VarUsageInfoFlags::DECLARED_AS_FN_EXPR)
                        .union(VarUsageInfoFlags::DECLARED_AS_CATCH_PARAM)
                        .union(VarUsageInfoFlags::DECLARED_AS_FOR_INIT)
                        .union(VarUsageInfoFlags::EXECUTED_MULTIPLE_TIME)
                        .union(VarUsageInfoFlags::USED_IN_COND)
                        .union(VarUsageInfoFlags::USED_AS_ARG)
                        .union(VarUsageInfoFlags::USED_AS_REF)
                        .union(VarUsageInfoFlags::INDEXED_WITH_DYNAMIC_KEY)
                        .union(VarUsageInfoFlags::PURE_FN)
                        .union(VarUsageInfoFlags::USED_RECURSIVELY)
                        .union(VarUsageInfoFlags::USED_IN_NON_CHILD_FN);

                    let var_info_flags = var_info.flags;
                    let e_flags = &mut e.flags;
                    *e_flags |= var_info_flags & MERGED_FLAGS;

                    // If a var is registered at a parent scope, it means that
                    // it's delcared before usages.
                    //
                    // e.get_mut().used_above_decl |= var_info.used_above_decl;

                    if !var_info_flags.contains(VarUsageInfoFlags::NO_SIDE_EFFECT_FOR_MEMBER_ACCESS)
                    {
                        e_flags.remove(VarUsageInfoFlags::NO_SIDE_EFFECT_FOR_MEMBER_ACCESS);
                    }
                    if !var_info_flags.contains(VarUsageInfoFlags::IS_FN_LOCAL) {
                        e_flags.remove(VarUsageInfoFlags::IS_FN_LOCAL);
                    }
                    if !var_info_flags.contains(VarUsageInfoFlags::ASSIGNED_FN_LOCAL) {
                        e_flags.remove(VarUsageInfoFlags::ASSIGNED_FN_LOCAL);
                    }

                    match kind {
                        ScopeKind::Fn { .. } => {
                            e_flags.remove(VarUsageInfoFlags::IS_FN_LOCAL);
                            if !var_info_flags.contains(VarUsageInfoFlags::USED_RECURSIVELY) {
                                e_flags.insert(VarUsageInfoFlags::USED_IN_NON_CHILD_FN);
                            }
                            if var_assigned {
                                e_flags.remove(VarUsageInfoFlags::ASSIGNED_FN_LOCAL);
                            }
                        }
                        ScopeKind::Block => {
                            if e_flags.contains(VarUsageInfoFlags::USED_IN_NON_CHILD_FN) {
                                e_flags.remove(VarUsageInfoFlags::IS_FN_LOCAL);
                                e_flags.insert(VarUsageInfoFlags::USED_IN_NON_CHILD_FN);
                            }
                        }
                    }
                }
                Entry::Vacant(e) => {
                    match kind {
                        ScopeKind::Fn { .. } => {
                            if !var_info.flags.contains(VarUsageInfoFlags::USED_RECURSIVELY) {
                                var_info
                                    .flags
                                    .insert(VarUsageInfoFlags::USED_IN_NON_CHILD_FN);
                            }
                        }
                        ScopeKind::Block => {}
                    }
                    e.insert(var_info);
                }
            }
        }
    }

    fn report_usage(&mut self, ctx: Ctx, i: Id) {
        let e = self.vars.entry(i.clone()).or_insert_with(|| {
            let mut default = VarUsageInfo::default();
            default.flags.insert(VarUsageInfoFlags::USED_ABOVE_DECL);
            default
        });

        if ctx.is_id_ref() {
            e.flags.insert(VarUsageInfoFlags::USED_AS_REF);
        }
        e.ref_count += 1;
        e.usage_count += 1;
        // If it is inited in some child scope, but referenced in current scope
        if e.flags.contains(VarUsageInfoFlags::VAR_INITIALIZED)
            && !self.initialized_vars.contains(&i)
        {
            e.flags.insert(VarUsageInfoFlags::REASSIGNED);
            e.flags.remove(VarUsageInfoFlags::VAR_INITIALIZED);
        }
        if ctx.inline_prevented() {
            e.flags.insert(VarUsageInfoFlags::INLINE_PREVENTED);
        }
        if ctx.executed_multiple_time() {
            e.flags.insert(VarUsageInfoFlags::EXECUTED_MULTIPLE_TIME);
        }
        if ctx.in_cond() {
            e.flags.insert(VarUsageInfoFlags::USED_IN_COND);
        }
    }

    fn report_assign(&mut self, ctx: Ctx, i: Id, is_op: bool, ty: Value<Type>) {
        let e = self.vars.entry(i.clone()).or_default();

        if e.assign_count > 0 || e.initialized() {
            e.flags.insert(VarUsageInfoFlags::REASSIGNED);
        }

        e.merged_var_type.merge(Some(ty));
        e.assign_count += 1;

        if !is_op {
            let inited = !self.initialized_vars.insert(i.clone());
            if e.ref_count == 1 && e.var_kind != Some(VarDeclKind::Const) && !inited {
                e.flags.insert(VarUsageInfoFlags::VAR_INITIALIZED);
            } else {
                e.flags.insert(VarUsageInfoFlags::REASSIGNED);
            }

            if e.ref_count == 1 && e.flags.contains(VarUsageInfoFlags::USED_ABOVE_DECL) {
                e.flags.remove(VarUsageInfoFlags::USED_ABOVE_DECL);
            }

            e.usage_count = e.usage_count.saturating_sub(1);
        }

        if e.infects_to.is_empty() {
            return;
        }

        let mut to_visit: IndexSet<Id, FxBuildHasher> =
            IndexSet::from_iter(e.infects_to.iter().map(|(id, _)| id.clone()));

        let mut idx = 0;

        while idx < to_visit.len() {
            let curr = &to_visit[idx];

            if let Some(usage) = self.vars.get_mut(curr) {
                if ctx.inline_prevented() {
                    usage.flags.insert(VarUsageInfoFlags::INLINE_PREVENTED);
                }
                if ctx.executed_multiple_time() {
                    usage
                        .flags
                        .insert(VarUsageInfoFlags::EXECUTED_MULTIPLE_TIME);
                }
                if ctx.in_cond() {
                    usage.flags.insert(VarUsageInfoFlags::USED_IN_COND);
                }

                if is_op {
                    usage.usage_count += 1;
                }

                to_visit.extend(usage.infects_to.iter().map(|(id, _)| id.clone()))
            }

            idx += 1;
        }
    }

    fn declare_decl(
        &mut self,
        ctx: Ctx,
        i: &Ident,
        init_type: Option<Value<Type>>,
        kind: Option<VarDeclKind>,
    ) -> &mut VarUsageInfo {
        // if cfg!(feature = "debug") {
        //     debug!(has_init = has_init, "declare_decl(`{}`)", i);
        // }

        let v = self.vars.entry(i.to_id()).or_default();
        if ctx.is_top_level() {
            v.flags |= VarUsageInfoFlags::IS_TOP_LEVEL;
        }

        if init_type.is_some() ||
        // it may actually not be assigned if loop is empty
        // but that's only possible to be known at runtime
        ctx.in_left_of_for_loop()
        {
            // assigned or declared before this declaration
            if v.flags
                .intersects(VarUsageInfoFlags::DECLARED.union(VarUsageInfoFlags::VAR_INITIALIZED))
                || v.assign_count > 0
            {
                #[cfg(feature = "debug")]
                {
                    #[cfg(debug_assertions)]
                    tracing::trace!("declare_decl(`{}`): Already declared", i);
                }

                v.flags |= VarUsageInfoFlags::REASSIGNED;
            }

            v.assign_count += 1;
        }

        // This is not declared yet, so this is the first declaration.
        if !v.flags.contains(VarUsageInfoFlags::DECLARED) {
            v.var_kind = kind;
            if ctx.in_decl_with_no_side_effect_for_member_access() {
                v.flags
                    .insert(VarUsageInfoFlags::NO_SIDE_EFFECT_FOR_MEMBER_ACCESS);
            } else {
                v.flags
                    .remove(VarUsageInfoFlags::NO_SIDE_EFFECT_FOR_MEMBER_ACCESS);
            }
        }

        if v.flags.contains(VarUsageInfoFlags::USED_IN_NON_CHILD_FN) {
            v.flags.remove(VarUsageInfoFlags::IS_FN_LOCAL);
        }

        if init_type.is_some() {
            v.flags.insert(VarUsageInfoFlags::VAR_INITIALIZED);
        }

        if ctx.in_pat_of_param() {
            v.merged_var_type = Some(Value::Unknown);
        } else if let Some(init_type) = init_type {
            v.merged_var_type.merge(Some(init_type));
        }

        v.declared_count += 1;
        v.flags |= VarUsageInfoFlags::DECLARED;
        // not a VarDecl, thus always inited
        if init_type.is_some() || kind.is_none() {
            self.initialized_vars.insert(i.to_id());
        }
        if ctx.in_catch_param() {
            v.flags |= VarUsageInfoFlags::DECLARED_AS_CATCH_PARAM;
        }

        v
    }

    fn get_initialized_cnt(&self) -> usize {
        self.initialized_vars.len()
    }

    fn truncate_initialized_cnt(&mut self, len: usize) {
        self.initialized_vars.truncate(len)
    }

    fn mark_property_mutation(&mut self, id: Id, is_self_mutation: bool) {
        let infects_to = {
            let e = self.vars.entry(id.clone()).or_default();
            e.property_mutation_count += 1;
            if !is_self_mutation {
                e.flags
                    .insert(VarUsageInfoFlags::PROPERTY_MUTATED_OUTSIDE_SELF);
            }

            if e.infects_to.is_empty() {
                return;
            }

            std::mem::take(&mut e.infects_to)
        };

        for (other, kind) in &infects_to {
            if *kind == AccessKind::Reference {
                let other = self.vars.entry(other.clone()).or_default();

                other.property_mutation_count += 1;
                // The analyzer does not know whether this mutation site is in
                // the body of the alias target, so treat it as
                // an outside mutation.
                other
                    .flags
                    .insert(VarUsageInfoFlags::PROPERTY_MUTATED_OUTSIDE_SELF);
            }
        }

        self.vars.entry(id).or_default().infects_to = infects_to;
    }

    fn add_property_atom(&mut self, atom: Wtf8Atom) {
        if let Some(atoms) = self.property_atoms.as_mut() {
            atoms.push(atom);
        }
    }

    fn should_collect_property_atoms(&self) -> bool {
        self.property_atoms.is_some()
    }

    fn get_var_data(&self, id: Id) -> Option<&Self::VarData> {
        self.vars.get(&id)
    }
}

impl ScopeDataLike for ScopeData {
    fn new(kind: ScopeKind) -> Self {
        let mut s = ScopeData::default();

        if let ScopeKind::Fn { is_arrow } = kind {
            s.insert(ScopeData::IS_FN);

            if is_arrow {
                s.insert(ScopeData::IS_ARROW);
            }
        }

        s
    }

    fn add_declared_symbol(&mut self, _: &Ident) {}

    fn merge(&mut self, other: Self, is_child: bool) {
        *self |= other & Self::HAS_WITH_STMT;
        *self |= other & Self::HAS_EVAL_CALL;

        if is_child {
            if !other.intersects(ScopeData::IS_FN) || other.intersects(ScopeData::IS_ARROW) {
                *self |= other & Self::USED_ARGUMENTS;
            }
        } else {
            *self |= other & Self::USED_ARGUMENTS;
        }
    }

    fn mark_used_arguments(&mut self) {
        *self |= Self::USED_ARGUMENTS;
    }

    fn mark_eval_called(&mut self) {
        *self |= Self::HAS_EVAL_CALL;
    }

    fn mark_with_stmt(&mut self) {
        *self |= Self::HAS_WITH_STMT;
    }

    fn used_arguments(&self) -> bool {
        self.intersects(ScopeData::USED_ARGUMENTS)
    }

    fn used_eval(&self) -> bool {
        self.intersects(ScopeData::HAS_EVAL_CALL)
    }
}

impl VarDataLike for VarUsageInfo {
    fn mark_declared_as_fn_param(&mut self) {
        self.flags.insert(VarUsageInfoFlags::DECLARED_AS_FN_PARAM);
    }

    fn mark_as_lazy_init(&mut self) {
        self.flags.insert(VarUsageInfoFlags::LAZY_INIT);
    }

    fn mark_declared_as_fn_decl(&mut self) {
        self.flags.insert(VarUsageInfoFlags::DECLARED_AS_FN_DECL);
    }

    fn mark_declared_as_fn_expr(&mut self) {
        self.flags.insert(VarUsageInfoFlags::DECLARED_AS_FN_EXPR);
    }

    fn mark_declared_as_for_init(&mut self) {
        self.flags.insert(VarUsageInfoFlags::DECLARED_AS_FOR_INIT);
    }

    fn mark_has_property_access(&mut self) {
        self.flags.insert(VarUsageInfoFlags::HAS_PROPERTY_ACCESS);
    }

    fn mark_used_as_callee(&mut self) {
        self.callee_count += 1;
    }

    fn mark_used_as_arg(&mut self) {
        self.flags.insert(VarUsageInfoFlags::USED_AS_REF);
        self.flags.insert(VarUsageInfoFlags::USED_AS_ARG);
    }

    fn mark_indexed_with_dynamic_key(&mut self) {
        self.flags
            .insert(VarUsageInfoFlags::INDEXED_WITH_DYNAMIC_KEY);
    }

    fn add_accessed_property(&mut self, name: swc_atoms::Wtf8Atom) {
        *self.accessed_props.entry(name).or_default() += 1;
    }

    fn mark_used_as_ref(&mut self) {
        self.flags.insert(VarUsageInfoFlags::USED_AS_REF);
    }

    fn add_infects_to(&mut self, other: Access) {
        self.infects_to.push(other);
    }

    fn prevent_inline(&mut self) {
        self.flags.insert(VarUsageInfoFlags::INLINE_PREVENTED);
    }

    fn mark_as_exported(&mut self) {
        self.flags.insert(VarUsageInfoFlags::EXPORTED);
    }

    fn mark_as_externally_mutable(&mut self) {
        // External writes are invisible to assignment counts and scope
        // analysis.
        self.flags.insert(VarUsageInfoFlags::EXTERNALLY_MUTABLE);
        self.flags.remove(VarUsageInfoFlags::IS_FN_LOCAL);
    }

    fn mark_initialized_with_safe_value(&mut self) {
        self.flags
            .insert(VarUsageInfoFlags::NO_SIDE_EFFECT_FOR_MEMBER_ACCESS);
    }

    fn mark_as_pure_fn(&mut self) {
        self.flags.insert(VarUsageInfoFlags::PURE_FN);
    }

    fn mark_used_above_decl(&mut self) {
        self.flags.insert(VarUsageInfoFlags::USED_ABOVE_DECL);
    }

    fn mark_used_recursively(&mut self) {
        self.flags.insert(VarUsageInfoFlags::USED_RECURSIVELY);
    }

    fn is_declared(&self) -> bool {
        self.flags.contains(VarUsageInfoFlags::DECLARED)
    }

    fn mark_used_as_jsx_callee(&mut self) {
        self.flags.insert(VarUsageInfoFlags::USED_AS_JSX_CALLEE);
    }

    fn store_param_count(&mut self, count: Value<u8>) {
        match (self.param_count, count) {
            (Some(Value::Known(prev)), Value::Known(count)) if prev == count => {}
            (Some(Value::Known(_)), Value::Known(_))
            | (Some(Value::Unknown), _)
            | (_, Value::Unknown) => self.param_count = Some(Value::Unknown),
            (None, count) => self.param_count = Some(count),
        }
    }
}

impl ProgramData {
    pub(crate) fn get_scope(&self, ctxt: SyntaxContext) -> Option<&ScopeData> {
        let ctxt = ctxt.as_u32() as usize;
        self.scopes.get(ctxt)
    }

    pub(crate) fn used_arguments(&self, ctxt: SyntaxContext) -> bool {
        if let Some(scope) = self.get_scope(ctxt) {
            scope.intersects(ScopeData::USED_ARGUMENTS)
        } else {
            false
        }
    }

    pub(crate) fn ident_is_unresolved(&self, i: &Ident) -> bool {
        // We treat `window` and `global` as resolved
        if is_global_var_with_pure_property_access(&i.sym)
            || matches!(&*i.sym, "arguments" | "window" | "global")
        {
            return false;
        }

        if let Some(v) = self.vars.get(&i.to_id()) {
            return !v.flags.contains(VarUsageInfoFlags::DECLARED);
        }

        true
    }
}
