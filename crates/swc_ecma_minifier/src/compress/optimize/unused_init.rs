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
//! module compares the number of reads that the dropping removes with the
//! number of reads in the usage information. If the dropping removes all the
//! reads, it drops the assignment in the same pass.

use swc_common::util::take::Take;
use swc_ecma_ast::*;
use swc_ecma_visit::{noop_visit_type, Visit, VisitWith};

use super::Optimizer;
#[cfg(feature = "debug")]
use crate::debug::dump;
use crate::program_data::ScopeData;

/// The identifiers that a sequence of side effects assigns with `=`, and the
/// number of reads of each identifier.
type AssignedIdents = Vec<(Id, u32)>;

impl Optimizer<'_> {
    /// Returns the side effects of `init`, the initializer of a variable that
    /// is dropped because it is unused.
    ///
    /// This is [Optimizer::ignore_return_value], but it also drops an
    /// assignment to a variable when the dropped part of `init` contains all
    /// the reads of the variable.
    pub(super) fn ignore_return_value_of_unused_init(&mut self, init: &mut Expr) -> Option<Expr> {
        if !self.options.unused {
            return self.ignore_return_value(init);
        }

        let mut assigned = collect_assigned_idents(init);
        if assigned.is_empty() {
            return self.ignore_return_value(init);
        }

        count_reads(init, &mut assigned);

        let mut side_effects = self.ignore_return_value(init)?;

        // Subtract the reads that remain. The result is the number of reads
        // that the dropping removed.
        let mut remaining = assigned.clone();
        for (_, count) in remaining.iter_mut() {
            *count = 0;
        }
        count_reads(&side_effects, &mut remaining);
        for ((_, removed), (_, left)) in assigned.iter_mut().zip(remaining.iter()) {
            *removed = removed.saturating_sub(*left);
        }

        let mut changed = false;
        match &mut side_effects {
            Expr::Seq(seq) => {
                for e in seq.exprs.iter_mut() {
                    changed |= self.drop_dead_assignment(e, &assigned);
                }
            }
            e => {
                changed |= self.drop_dead_assignment(e, &assigned);
            }
        }

        if changed {
            self.changed = true;
            return self.ignore_return_value(&mut side_effects);
        }

        Some(side_effects)
    }

    /// Replaces `e` with the right side of the assignment if `e` is an
    /// assignment to an identifier and the dropped part of the initializer
    /// contained all the reads of the identifier.
    fn drop_dead_assignment(&mut self, e: &mut Expr, removed: &AssignedIdents) -> bool {
        let Expr::Assign(AssignExpr {
            op: op!("="),
            left: AssignTarget::Simple(SimpleAssignTarget::Ident(i)),
            right,
            ..
        }) = e
        else {
            return false;
        };

        let Some(removed_read_count) = removed
            .iter()
            .find(|(id, _)| i.sym == id.0 && i.ctxt == id.1)
            .map(|(_, count)| *count)
        else {
            return false;
        };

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
            "unused: Dropping assignment to var '{}{:?}', whose reads are only in an unused \
             initializer",
            i.id.sym,
            i.id.ctxt
        );

        *e = *right.take();

        true
    }
}

/// Collects the identifiers that are assigned with `=` by the top-level
/// expressions of `e`.
///
/// Only the top-level expressions are checked, because
/// [Optimizer::ignore_return_value] keeps an assignment as a top-level
/// expression of the side effects.
fn collect_assigned_idents(e: &Expr) -> AssignedIdents {
    let mut assigned = AssignedIdents::new();

    let mut add = |e: &Expr| {
        if let Expr::Assign(AssignExpr {
            op: op!("="),
            left: AssignTarget::Simple(SimpleAssignTarget::Ident(i)),
            ..
        }) = e
        {
            let id = i.id.to_id();
            if !assigned.iter().any(|(v, _)| *v == id) {
                assigned.push((id, 0));
            }
        }
    };

    match e {
        Expr::Seq(seq) => seq.exprs.iter().for_each(|e| add(e)),
        e => add(e),
    }

    assigned
}

/// Adds the number of reads of each identifier in `ids` in `e` to its count.
///
/// This counts only identifiers in expression positions. The usage analyzer
/// also counts some other reads, for example shorthand properties and
/// compound assignments. Thus this can count fewer reads than the analyzer,
/// but never more. A smaller count only prevents the optimization.
fn count_reads(e: &Expr, ids: &mut AssignedIdents) {
    let mut v = ReadCounter { ids };
    e.visit_with(&mut v);
}

struct ReadCounter<'a> {
    ids: &'a mut AssignedIdents,
}

impl Visit for ReadCounter<'_> {
    noop_visit_type!();

    fn visit_expr(&mut self, e: &Expr) {
        if let Expr::Ident(i) = e {
            if let Some((_, count)) = self
                .ids
                .iter_mut()
                .find(|(id, _)| i.sym == id.0 && i.ctxt == id.1)
            {
                *count += 1;
            }
            return;
        }

        e.visit_children_with(self);
    }
}
