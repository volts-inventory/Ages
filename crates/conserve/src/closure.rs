//! [`assert_closure`] — the READ-ONLY conservation check applied after every committed transition
//! (ARCHITECTURE §3.3, SPEC NF-2, LEARNINGS L03).
//!
//! It computes an invariant's global sum via [`ages_numerics::canonical_sum`] (f64 path) or
//! [`ages_numerics::canonical_sum_int`] (exact integer path) and asserts closure within
//! `ε_tol = ε · log2(N_cells) · Σ|arms|` ([`ages_numerics::epsilon_tolerance`]). It **NEVER**
//! clamps/rescales/redistributes: a residual past tolerance is an off-book mutation that FAILS the
//! run, returned as a [`ClosureResidual`] `Err` value (NF-7) — not a panic and not a clamp. `Σ|arms|`
//! uses ABSOLUTE magnitudes (not net), so a near-cancelling ledger (the signed Redox invariant) is
//! bounded by the true term magnitude, not its near-zero net.

use crate::reservoir::Invariant;

/// The conservation residual when an invariant fails to close (failures-as-values, NF-7).
///
/// Carries the invariant, the observed signed `residual` (`Σ_after − Σ_before`), and the `tol` it
/// exceeded. Maps directly onto `StepError::ConservationResidual { inv, residual, tol }` in
/// `ages-world` (ARCHITECTURE §3.8) — the edge renders this as `RunAborted(ConservationResidual)`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ClosureResidual {
    /// The invariant that failed to close.
    pub inv: Invariant,
    /// The observed residual `Σ_after − Σ_before` (signed).
    pub residual: f64,
    /// The tolerance the residual exceeded.
    pub tol: f64,
}

/// Read-only f64 closure check after a committed transition (ARCHITECTURE §3.3).
///
/// `before` and `after` are the invariant's arm magnitudes captured immediately before and after
/// the committed transition. The check is:
///
/// 1. `Σ_before = canonical_sum(before)`, `Σ_after = canonical_sum(after)` — the fixed-shape
///    pairwise tree (partition-shape-invariant; AC-P0-05).
/// 2. `ε_tol = ε · log2(N_cells) · Σ|after|` ([`ages_numerics::epsilon_tolerance`] over the *after*
///    arms — the magnitudes the freshly-committed sum rounded over).
/// 3. Closed iff `|Σ_after − Σ_before| <= ε_tol`.
///
/// This function does **NOT** mutate anything — it only reads the two arm slices. A residual past
/// tolerance is returned as a [`ClosureResidual`] (the run fails); it is NEVER clamped or rescaled.
///
/// `n_cells` drives the tolerance's `log2` depth; it should be the committed cell count.
///
/// # Errors
///
/// Returns [`ClosureResidual`] if `|Σ_after − Σ_before|` exceeds `ε_tol` (NF-2). A non-finite arm
/// produces a non-finite sum/tolerance; a non-finite residual is treated as a failure to close.
pub fn assert_closure(
    inv: Invariant,
    before: &[f64],
    after: &[f64],
    n_cells: usize,
) -> Result<(), ClosureResidual> {
    let sum_before = ages_numerics::canonical_sum(before, n_cells);
    let sum_after = ages_numerics::canonical_sum(after, n_cells);
    let residual = sum_after - sum_before;
    // Σ|arms| over the absolute magnitudes of the committed (after) arms — net-cancellation does
    // not shrink the bound (LEARNINGS L13: absolute, not net).
    let tol = ages_numerics::epsilon_tolerance(after, n_cells);
    // A finite residual within a finite tolerance closes; anything else (incl. a non-finite
    // residual, which cannot be `<=` any finite tol) fails. NEVER clamp — return the residual.
    if residual.abs() <= tol {
        Ok(())
    } else {
        Err(ClosureResidual { inv, residual, tol })
    }
}

/// Read-only EXACT integer closure check (D-008 / OQ-7): integer arms close to exact equality
/// (`ε_tol == 0`).
///
/// `Σ_before` and `Σ_after` are computed with [`ages_numerics::canonical_sum_int`] (exact `i128`
/// accumulation, unconditionally partition-invariant). The check is exact equality; any difference
/// is a residual the run fails on (the recorded `residual`/`tol` are the `f64` projection of the
/// exact integer difference and `0.0`, for a uniform [`ClosureResidual`]).
///
/// # Errors
///
/// Returns [`ClosureResidual`] if the exact integer sums differ.
pub fn assert_closure_int(
    inv: Invariant,
    before: &[i64],
    after: &[i64],
) -> Result<(), ClosureResidual> {
    let sum_before = ages_numerics::canonical_sum_int(before);
    let sum_after = ages_numerics::canonical_sum_int(after);
    if sum_before == sum_after {
        Ok(())
    } else {
        Err(ClosureResidual {
            inv,
            residual: i128_diff_as_f64(sum_after, sum_before),
            tol: 0.0,
        })
    }
}

/// Project an exact `i128` difference into the `f64` residual field of [`ClosureResidual`]. Used
/// only for reporting a *failed* integer closure; the pass/fail decision is exact integer equality,
/// so the precision-loss cast here never affects correctness (annotated).
#[allow(clippy::cast_precision_loss)]
fn i128_diff_as_f64(after: i128, before: i128) -> f64 {
    (after - before) as f64
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{testonly_stock, transfer};

    // A near-cancelling signed ledger (the Redox invariant) modeled as arms.
    fn redox_arms() -> Vec<f64> {
        vec![1.0e6, -9.999_99e5, 2.0e5, -2.0e5, 1.0e-3]
    }

    #[test]
    fn closure_passes_on_a_paired_flux() {
        // Apply a real paired transfer through THE mutator, then assert closure on the arm slices.
        let mut a = testonly_stock(100.0);
        let mut b = testonly_stock(25.0);
        let before = [a.value(), b.value()];
        transfer(&mut a, &mut b, 37.5).expect("finite");
        let after = [a.value(), b.value()];
        // A single paired move on two arms closes (residual is the round-off of two ±amount adds).
        assert!(assert_closure(Invariant::Carbon, &before, &after, 10_242).is_ok());
    }

    #[test]
    fn closure_passes_on_a_near_cancelling_redox_ledger() {
        // Move a small amount between two arms of a near-cancelling signed ledger; Σ|arms| (not the
        // ~0 net) sets the tolerance, so the paired move closes comfortably.
        let before = redox_arms();
        let mut after = before.clone();
        // Paired move: subtract from arm 0, add to arm 4 (identical magnitude).
        let moved = 50.0;
        after[0] -= moved;
        after[4] += moved;
        let r = assert_closure(Invariant::Redox, &before, &after, 10_242);
        assert!(r.is_ok(), "near-cancelling paired move should close: {r:?}");
    }

    #[test]
    fn closure_returns_err_on_an_injected_off_book_residual() {
        // TEST-ONLY off-book mutation: fabricate an `after` that does NOT pair with `before`. This
        // is NOT done through a public mutator — we synthesize the arm slice directly to prove the
        // assertion CATCHES an off-book delta and returns Err (it never clamps).
        let before = [100.0_f64, 25.0];
        // Inject a large unpaired delta on arm 0 (no matching debit anywhere) — way past ε_tol.
        let after = [100.5_f64, 25.0];
        let err =
            assert_closure(Invariant::Carbon, &before, &after, 10_242).expect_err("must catch");
        assert_eq!(err.inv, Invariant::Carbon);
        // The residual is the injected off-book delta; it is reported, NOT clamped away.
        assert!((err.residual - 0.5).abs() < 1e-9);
        assert!(err.tol < err.residual.abs());
    }

    #[test]
    fn closure_never_mutates_its_inputs() {
        // Read-only proof: the arms are unchanged after a failing check (no clamp/rescale).
        let before = [10.0_f64, 0.0];
        let after = [10.0_f64, 1.0]; // off-book +1.0
        let after_snapshot = after;
        let _ = assert_closure(Invariant::Population, &before, &after, 4096);
        assert_eq!(after, after_snapshot); // bit-identical — nothing was redistributed
    }

    #[test]
    fn closure_tolerance_is_zero_for_a_single_cell() {
        // N_cells <= 1 ⇒ no pairwise add ⇒ ε_tol == 0; only an EXACT paired move closes.
        let before = [5.0_f64, 5.0];
        let after = [4.0_f64, 6.0]; // exact paired move
        assert!(assert_closure(Invariant::Energy, &before, &after, 1).is_ok());
        let off = [4.0_f64, 6.000_000_000_1];
        assert!(assert_closure(Invariant::Energy, &before, &off, 1).is_err());
    }

    #[test]
    fn closure_fails_on_non_finite_residual() {
        let before = [1.0_f64, 2.0];
        let after = [f64::NAN, 2.0];
        assert!(assert_closure(Invariant::Nitrogen, &before, &after, 10_242).is_err());
    }

    // --- integer (exact) closure ---

    #[test]
    fn closure_int_passes_on_exact_paired_move() {
        let before = [1000_i64, 50, 7];
        let after = [960_i64, 90, 7]; // -40 / +40 paired
        assert!(assert_closure_int(Invariant::Population, &before, &after).is_ok());
    }

    #[test]
    fn closure_int_returns_err_on_off_book_count() {
        let before = [1000_i64, 50];
        let after = [1000_i64, 51]; // one extra individual appeared off-book
        let err = assert_closure_int(Invariant::Population, &before, &after).expect_err("catch");
        assert_eq!(err.inv, Invariant::Population);
        assert_eq!(err.tol, 0.0); // integer path: exact equality, zero tolerance
        assert_eq!(err.residual, 1.0);
    }

    #[test]
    fn closure_int_zero_arms_closes() {
        let before: [i64; 0] = [];
        let after: [i64; 0] = [];
        assert!(
            assert_closure_int(Invariant::Volatile(crate::SpeciesId(0)), &before, &after).is_ok()
        );
    }
}
