//! Drops, in the same pass, declarations whose reads were all removed together
//! with the initializers of other unused variables.
//!
//! The optimizer uses the usage information that the analyzer collected at
//! the start of the pass. Bundlers emit lazy initializers that call each
//! other:
//!
//! ```js
//! var init_payload = __esm({ "payload.js"() { payload = "..."; } });
//! var init_offline = __esm({ "offline.js"() { init_payload(); } });
//! ```
//!
//! When `init_offline` is dropped because it is unused, the only read of
//! `init_payload` is dropped with it. The usage information still counts this
//! read, so `init_payload` is kept until the next pass. Each level of such a
//! chain needs one more pass, and the number of passes is often limited (for
//! example, Rspack uses `passes: 2`).
//!
//! [RemovedReads] records the reads that dropped initializers removed. After
//! the optimizer processes a statement list, it drops each declaration in the
//! list whose reads were all removed and whose initializer can be dropped. This
//! can remove more reads, so it repeats until nothing changes.

use rustc_hash::{FxHashMap, FxHashSet};
use swc_common::{util::take::Take, SyntaxContext};
use swc_ecma_ast::*;
use swc_ecma_utils::{ExprExt, StmtLike};
use swc_ecma_visit::{noop_visit_type, Visit, VisitWith};

use super::{BitCtx, Optimizer};
use crate::program_data::{ScopeData, VarUsageInfoFlags};

/// The number of reads of each variable that this pass removed together with
/// dropped initializers.
///
/// A read is recorded only when the code that contains it is dropped. Other
/// code changes do not record the reads that they remove, so the counts can be
/// smaller than the actual number of removed reads, but never larger. A
/// smaller count only prevents the optimization.
#[derive(Debug, Default)]
pub(super) struct RemovedReads {
    counts: FxHashMap<Id, u32>,
    /// Incremented whenever a read is recorded. The optimizer compares it to
    /// find statement lists in which reads were removed.
    version: usize,
    /// The variables whose values can flow into a used variable, for example
    /// `x` in `const b = x` or in `const b = () => x`. See
    /// [Optimizer::can_drop_decl_with_removed_reads].
    ///
    /// This is computed when the first declaration is checked in a pass.
    aliased: Option<FxHashSet<Id>>,
}

impl RemovedReads {
    pub(super) fn version(&self) -> usize {
        self.version
    }

    pub(super) fn get(&self, id: &Id) -> u32 {
        self.counts.get(id).copied().unwrap_or(0)
    }

    /// Records the reads of `removed`, but not the reads that remain in
    /// `kept`.
    ///
    /// `kept` is the part of `removed` that the optimizer keeps, for example
    /// the side effects of a dropped initializer.
    pub(super) fn record(
        &mut self,
        unresolved_ctxt: SyntaxContext,
        removed: &FxHashMap<Id, u32>,
        kept: Option<&Expr>,
    ) {
        let kept = kept
            .map(|e| count_reads(e, unresolved_ctxt))
            .unwrap_or_default();

        for (id, &count) in removed {
            let count = count.saturating_sub(kept.get(id).copied().unwrap_or(0));
            if count == 0 {
                continue;
            }

            *self.counts.entry(id.clone()).or_default() += count;
            self.version += 1;
        }
    }
}

impl Optimizer<'_> {
    /// Drops the declarations in `stmts` whose reads were all removed with
    /// dropped initializers. See the module documentation.
    pub(super) fn drop_decls_with_removed_reads<T>(&mut self, stmts: &mut [T])
    where
        T: StmtLike,
    {
        if !self.options.unused
            || self.mode.preserve_vars()
            || self.ctx.bit_ctx.contains(BitCtx::InAsm)
        {
            return;
        }

        loop {
            let mut changed = false;

            for stmt in stmts.iter_mut() {
                let Some(Stmt::Decl(Decl::Var(var))) = stmt.as_stmt_mut() else {
                    continue;
                };

                for decl in var.decls.iter_mut() {
                    changed |= self.drop_decl_with_removed_reads(decl);
                }

                var.decls.retain(|decl| !decl.name.is_invalid());
            }

            if !changed {
                break;
            }
        }
    }

    fn drop_decl_with_removed_reads(&mut self, decl: &mut VarDeclarator) -> bool {
        let VarDeclarator {
            name: Pat::Ident(name),
            init: Some(init),
            definite: false,
            ..
        } = decl
        else {
            return false;
        };

        if !self.can_drop_decl_with_removed_reads(&name.id) || !self.is_droppable_init(init) {
            return false;
        }

        report_change!(
            "unused: Dropping '{}{:?}', whose reads were removed with unused initializers",
            name.id.sym,
            name.id.ctxt
        );

        // The whole initializer is dropped, so its reads are removed too.
        let reads = count_reads(init, self.ctx.expr_ctx.unresolved_ctxt);
        self.removed_reads
            .record(self.ctx.expr_ctx.unresolved_ctxt, &reads, None);

        decl.name.take();
        self.changed = true;

        true
    }

    /// Returns `true` if reads of `id` can be copied in this pass.
    ///
    /// The optimizer can copy the value of a used variable into its read
    /// sites in this pass. If the value is `x` or a function that reads `x`,
    /// each copy adds a read of `x` that the usage information does not
    /// count. A removed copy must not hide the other copies. Thus the removed
    /// reads of a variable whose value can flow into a used variable must not
    /// be used.
    pub(super) fn may_be_copied_in_this_pass(&mut self, id: &Ident) -> bool {
        let data = &*self.data;
        let aliased = self.removed_reads.aliased.get_or_insert_with(|| {
            data.vars
                .values()
                .filter(|usage| usage.usage_count > 0)
                .flat_map(|usage| usage.infected_by().cloned())
                .collect()
        });

        if aliased.contains(&id.to_id()) {
            log_abort!(
                "unused: Ignoring removed reads of '{}{:?}' because its value can flow into a \
                 used variable",
                id.sym,
                id.ctxt
            );
            return true;
        }

        false
    }

    /// Checks the same conditions as for an unused variable, but allows the
    /// reads that were removed in this pass.
    fn can_drop_decl_with_removed_reads(&mut self, id: &Ident) -> bool {
        let removed = self.removed_reads.get(&id.to_id());
        if removed == 0 || !self.may_remove_ident(id) {
            return false;
        }

        if self.may_be_copied_in_this_pass(id) {
            return false;
        }

        if let Some(scope) = self.data.get_scope(id.ctxt) {
            if scope.intersects(ScopeData::HAS_EVAL_CALL.union(ScopeData::HAS_WITH_STMT)) {
                return false;
            }
        }

        let Some(usage) = self.data.vars.get(&id.to_id()) else {
            return false;
        };

        // All the references are removed, so the flags that references set, for
        // example `USED_AS_REF`, come from removed code and are ignored.
        !usage.flags.intersects(
            VarUsageInfoFlags::EXPORTED
                .union(VarUsageInfoFlags::REASSIGNED)
                .union(VarUsageInfoFlags::DECLARED_AS_FN_PARAM),
        ) && usage.property_mutation_count == 0
            && usage.ref_count == removed
            && usage.usage_count == removed
    }

    /// Returns `true` if dropping `init` drops no side effect.
    fn is_droppable_init(&self, init: &Expr) -> bool {
        if !init.may_have_side_effects(self.ctx.expr_ctx) {
            return true;
        }

        match init {
            Expr::Call(CallExpr {
                callee: Callee::Expr(callee),
                args,
                ..
            }) => match &**callee {
                Expr::Ident(callee) => {
                    self.options.reduce_vars
                        && self.options.side_effects
                        && self.is_pure_fn_callee(callee)
                        && args.iter().all(|arg| {
                            arg.spread.is_none()
                                && !arg.expr.may_have_side_effects(self.ctx.expr_ctx)
                        })
                }
                _ => false,
            },
            _ => false,
        }
    }
}

/// Counts the reads of each identifier in `e`, except unresolved identifiers.
///
/// This counts only identifiers in expression positions. The usage analyzer
/// also counts some other reads, for example shorthand properties and
/// compound assignments. Thus this can count fewer reads than the analyzer,
/// but never more. A smaller count only prevents the optimization.
pub(super) fn count_reads(e: &Expr, unresolved_ctxt: SyntaxContext) -> FxHashMap<Id, u32> {
    let mut v = ReadCounter {
        unresolved_ctxt,
        counts: Default::default(),
    };
    e.visit_with(&mut v);
    v.counts
}

struct ReadCounter {
    unresolved_ctxt: SyntaxContext,
    counts: FxHashMap<Id, u32>,
}

impl Visit for ReadCounter {
    noop_visit_type!();

    fn visit_expr(&mut self, e: &Expr) {
        if let Expr::Ident(i) = e {
            if i.ctxt != self.unresolved_ctxt {
                *self.counts.entry(i.to_id()).or_default() += 1;
            }
            return;
        }

        e.visit_children_with(self);
    }
}
