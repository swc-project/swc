//! Drops side effects of the initializer of an unused variable, together with
//! the assignments that become dead when the initializer is dropped.
//!
//! The optimizer uses the usage information that the analyzer collected at
//! the start of the pass. When the initializer of an unused variable is
//! dropped, the reads in the dropped part are still counted. Thus an
//! assignment that is kept as a side effect looks used, and the next pass is
//! necessary to drop it:
//!
//! ```js
//! let initializers;
//! const init = (initializers = { payload() {} }, () => initializers.payload());
//! ```
//!
//! If `init` is unused, `initializers = { payload() {} }` is kept as a side
//! effect, although its only reads are in the dropped arrow function. This
//! module records the reads that the dropping removes in
//! [super::unused_cascade::RemovedReads]. If the removed reads of a variable
//! are all its reads in the usage information, it drops the assignment in the
//! same pass.

use swc_common::util::take::Take;
use swc_ecma_ast::*;

use super::{unused_cascade::count_reads, Optimizer};
#[cfg(feature = "debug")]
use crate::debug::dump;
use crate::program_data::ScopeData;

impl Optimizer<'_> {
    /// Returns the side effects of `init`, the initializer of a variable that
    /// is dropped because it is unused.
    ///
    /// This is [Optimizer::ignore_return_value], but it also records the
    /// removed reads, and drops an assignment to a variable when all the reads
    /// of the variable are removed.
    pub(super) fn ignore_return_value_of_unused_init(&mut self, init: &mut Expr) -> Option<Expr> {
        if !self.options.unused {
            return self.ignore_return_value(init);
        }

        let unresolved_ctxt = self.ctx.expr_ctx.unresolved_ctxt;
        let reads = count_reads(init, unresolved_ctxt);
        if reads.is_empty() {
            return self.ignore_return_value(init);
        }

        let side_effects = self.ignore_return_value(init);
        self.removed_reads
            .record(unresolved_ctxt, &reads, side_effects.as_ref());
        let mut side_effects = side_effects?;

        let mut changed = false;
        match &mut side_effects {
            Expr::Seq(seq) => {
                for e in seq.exprs.iter_mut() {
                    changed |= self.drop_dead_assignment(e);
                }
            }
            e => {
                changed |= self.drop_dead_assignment(e);
            }
        }

        if changed {
            self.changed = true;
            return self.ignore_return_value(&mut side_effects);
        }

        Some(side_effects)
    }

    /// Replaces `e` with the right side of the assignment if `e` is an
    /// assignment to an identifier and all the reads of the identifier were
    /// removed in this pass.
    fn drop_dead_assignment(&mut self, e: &mut Expr) -> bool {
        let Expr::Assign(AssignExpr {
            op: op!("="),
            left: AssignTarget::Simple(SimpleAssignTarget::Ident(i)),
            right,
            ..
        }) = e
        else {
            return false;
        };

        let removed_read_count = self.removed_reads.get(&i.id.to_id());

        // Without a removed read, the existing logic for unused assignments
        // applies.
        if removed_read_count == 0 || !self.may_remove_ident(&i.id) {
            return false;
        }

        if let Some(scope) = self.data.get_scope(i.ctxt) {
            if scope.intersects(ScopeData::HAS_EVAL_CALL.union(ScopeData::HAS_WITH_STMT)) {
                return false;
            }
        }

        if self.may_be_copied_in_this_pass(&i.id) {
            return false;
        }

        let Some(var) = self.data.vars.get(&i.id.to_id()) else {
            return false;
        };

        if !self.can_drop_assignment_to_var(&i.id, var, removed_read_count) {
            log_abort!(
                "unused: Preserving assignment to `{}` in an unused initializer because of usage",
                dump(&i.id, false)
            );
            return false;
        }

        report_change!(
            "unused: Dropping assignment to var '{}{:?}', whose reads were removed with unused \
             initializers",
            i.id.sym,
            i.id.ctxt
        );

        *e = *right.take();

        true
    }
}
