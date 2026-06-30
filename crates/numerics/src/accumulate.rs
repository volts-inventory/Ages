//! Closed-form decay-with-source accumulator + the conservation tolerance derivation
//! (ARCHITECTURE §3.3, LEARNINGS L03, AC-P0-02 / AC-MR-00 / AC-MR-0a).
//!
//! ## The integrator
//!
//! A reservoir arm with first-order linear loss rate `λ ≥ 0` and a source held constant at its
//! committed mean `r̄` over the step `Δt` evolves by the ODE `dA/dt = r̄ − λ·A`. Its EXACT
//! closed-form solution is
//!
//! ```text
//! A(t + Δt) = A(t)·exp(−λΔt) + r̄·(1 − exp(−λΔt)) / λ
//! ```
//!
//! First-order (forward) Euler `A + (r̄ − λA)·Δt` is **inadmissible** (L03): it is only
//! `O(Δt)`-accurate and is not sub-step-refinement invariant, so a sigmoid-ish source integrated
//! at 1×/4×/16× sub-steps would NOT agree to `ε_tol` (AC-MR-00). The closed form is exact for a
//! piecewise-constant source, so refining the sub-steps re-evaluates `r̄` more often but the
//! integral over a quiescent span is invariant to the split.
//!
//! ## Two numerically-safe traps it avoids
//!
//! 1. **`expm1` for the source term.** Computing `(1 − exp(−λΔt))` directly suffers catastrophic
//!    cancellation as `λΔt → 0` (both terms → 1, the difference loses ULPs). We use
//!    `−expm1(−λΔt) = 1 − exp(−λΔt)` computed by [`f64::exp_m1`], which is accurate to full
//!    precision near zero. The arm is `A·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ` (AC-MR-0a).
//!
//! 2. **The `λ → 0` removable singularity.** `(−expm1(−λΔt))/λ → Δt` as `λ → 0`, but the literal
//!    division by `λ` is `0/0` at `λ = 0` and loses precision for tiny `λ`. Below a threshold on
//!    `λΔt` we switch to the truncated series of `(1 − exp(−x))/x` (with `x = λΔt`):
//!
//!    ```text
//!    (1 − exp(−x))/x = 1 − x/2 + x²/6 − …   ⇒   source ≈ r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)
//!    ```
//!
//!    which carries cleanly to the `λ = 0` limit `A + r̄·Δt`. Continuity at the threshold is
//!    asserted by the tests to within `ε_tol`.
//!
//! ## Relationship to NF-1 (the SANCTIONED transcendental, and the determinism scope it sets)
//!
//! This integrator is the ONE place the kernel uses a transcendental: it calls `f64::exp` /
//! `f64::exp_m1` (above). It is the SINGLE sanctioned exception to NF-1's "rational / integer-power
//! only (no `exp`/`ln`/`powf`/`sin`)" discipline — exact closed-form integration genuinely needs the
//! exponential, and no rational map is both exact AND sub-step-refinement-invariant (AC-MR-00). Every
//! engine that integrates a leaky accumulator routes through HERE rather than calling a transcendental
//! itself (life / civilizations / senses-minds — the cohort, stance, and mind/complexity hazards); a
//! module that says "RATIONAL only, no transcendental" means *its own* maps are rational and its
//! accumulators delegate to this one function (the `life.rs` header states it explicitly; the others
//! should be read the same way).
//!
//! CONSEQUENCE for the determinism guarantee: `std::f64::exp` dispatches to the platform libm and is
//! NOT guaranteed bit-identical across OS / arch / toolchain. So the byte-identity the kernel proves is
//! **same-build / same-target** reproducibility (the scope `golden_seed.rs` asserts), NOT a
//! cross-platform guarantee. Cross-platform byte-identity would require vendoring a bit-exact `exp`
//! (or a rational/Padé replacement here) — a documented future option, not a current claim.
//!
//! ## The λΔt threshold
//!
//! `ages-constants` does not (yet) carry a versioned `λΔt` threshold field, so we use a documented
//! module constant [`LAMBDA_DT_SERIES_THRESHOLD`]. It is chosen at the crossover where the series
//! truncation error and the `expm1`-form rounding error are comparable: for the two-term-plus
//! series `1 − x/2 + x²/6` the next dropped term is `−x³/24`, so at `x = 1e-4` the truncation
//! error is `≈ 4e-14 · (relative)` — below the `expm1` path's accumulated rounding — making the
//! two branches agree to a few ULPs across the seam. If a future constants-table revision adds a
//! versioned threshold field, swap [`LAMBDA_DT_SERIES_THRESHOLD`] for that field (callers pass the
//! table) without changing the math.

/// The `λΔt` threshold below which [`accumulate`] uses the Taylor series of `(1 − e^{−x})/x`
/// instead of the `expm1` division form.
///
/// Documented module constant (the constants table carries no versioned `λΔt` threshold field as
/// of `constants_schema_version = 1`). Chosen so the series-truncation error and the `expm1`-form
/// rounding error are comparable across the seam (see module docs); the continuity test pins this.
pub const LAMBDA_DT_SERIES_THRESHOLD: f64 = 1.0e-4;

/// The machine epsilon used in the conservation tolerance (ARCHITECTURE §3.3, NF-2):
/// `ε ≈ 2.2e-16` = [`f64::EPSILON`].
pub const CONSERVATION_EPSILON: f64 = f64::EPSILON;

/// Extra rounding "levels" the closure tolerance allows for, BEYOND the `log2(N_cells)` pairwise
/// summation depth: each macro-step commits a handful of paired `transfer_arm` fluxes, and every paired
/// debit/credit can drift the arm-sum by up to ~1 ULP. The `log2(N)` term captures ONLY the summation
/// tree, not this per-step flux rounding — so on an invariant carrying a SMALL inventory with several
/// fluxes per step (e.g. the Carbon biomass↔CO2↔buried loop on a real grid), the true residual can sit
/// a few ULP ABOVE the summation-only bound and FALSE-ABORT a perfectly conserved run. This fixed
/// allowance covers that flux rounding. It loosens the band by only a few ULP·Σ|arms| — orders of
/// magnitude below any real (macroscopic) off-book mutation, so genuine leaks are still caught — and it
/// changes NO record bytes (it is a guard threshold, not kernel arithmetic; reproduce/byte-identity
/// unaffected).
pub const CONSERVATION_FLUX_ROUNDING_LEVELS: f64 = 8.0;

/// Closed-form decay-with-source accumulator (ARCHITECTURE §3.3, NOT Euler — L03).
///
/// Integrates `dA/dt = r̄ − λ·A` over `Δt` with the source held at its committed mean `r̄`:
///
/// ```text
/// A(t+Δt) = a0·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ
/// ```
///
/// Below [`LAMBDA_DT_SERIES_THRESHOLD`] on `λΔt` (including the `λ = 0` and `λΔt = 0` limits) the
/// source term degrades to the series `r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)`, which carries to the
/// `λ = 0` limit `a0 + r̄·Δt`. Negative `λΔt` (a growth term, or a negative `Δt`) is handled by
/// the same branches — the `expm1` form is exact there too, and the series remains accurate for
/// small `|λΔt|`. The function is total (no panic): a non-finite input flows through IEEE-754
/// arithmetic to a non-finite output rather than trapping (NF-7).
///
/// `lambda` is expected `≥ 0` (a loss rate); the math is defined for any finite `lambda`.
#[must_use]
pub fn accumulate(a0: f64, lambda: f64, r_bar: f64, dt: f64) -> f64 {
    let x = lambda * dt; // λΔt — the dimensionless decay over the step.

    if x.abs() < LAMBDA_DT_SERIES_THRESHOLD {
        // Series branch. `(1 − e^{−x})/x ≈ 1 − x/2 + x²/6`, so the source integral is
        // `r̄·Δt·(1 − x/2 + x²/6)`. The decay factor `e^{−x}` is computed exactly by `exp` (it is
        // well-conditioned); only the *source* term needed the singularity-safe treatment.
        // At `lambda == 0` this is exactly `a0 + r̄·Δt` because `x == 0` ⇒ factor `== 1.0`.
        let decay = (-x).exp();
        let series = 1.0 - x / 2.0 + x * x / 6.0;
        a0 * decay + r_bar * dt * series
    } else {
        // Closed-form branch. `−expm1(−x) = 1 − e^{−x}`, computed without cancellation near zero;
        // dividing by `λ` (not by `x`) yields the `r̄·(1 − e^{−x})/λ` source term directly.
        let decay = (-x).exp();
        let source = r_bar * (-(-x).exp_m1()) / lambda;
        a0 * decay + source
    }
}

/// Conservation closure tolerance (ARCHITECTURE §3.3, NF-2, AC-P0-02):
///
/// ```text
/// ε_tol = ε · log2(N_cells) · Σ|arms|
/// ```
///
/// where `ε ≈ 2.2e-16` ([`CONSERVATION_EPSILON`]), `log2(N_cells)` is the pairwise-tree depth (the
/// number of rounding levels in [`crate::canonical_sum`]), and `Σ|arms|` is the sum of the
/// **absolute** arm magnitudes (NOT a net `|R_max|`). This is the per-committed-transition bound
/// the conservation layer asserts against; an exact integer/fixed-point path uses `tol == 0`.
///
/// Degenerate inputs are handled without panic (NF-7): `N_cells ≤ 1` contributes `log2 = 0` (a
/// single element involves no pairwise addition, hence no rounding), so the tolerance is `0.0`;
/// an empty / all-zero arm list gives `Σ|arms| = 0` ⇒ `0.0`. Non-finite arm magnitudes propagate
/// to a non-finite tolerance rather than trapping.
#[must_use]
pub fn epsilon_tolerance(arms: &[f64], n_cells: usize) -> f64 {
    if n_cells <= 1 {
        // A single (or empty) cell involves no pairwise addition ⇒ no rounding ⇒ zero tolerance.
        return 0.0;
    }
    // `log2(N_cells)` — the depth of the canonical pairwise tree, i.e. the number of rounding
    // levels a value can pass through. `n_cells` is small enough that this cast is lossless in
    // practice; clamp keeps it total.
    #[allow(clippy::cast_precision_loss)]
    let log2_depth = (n_cells as f64).log2();
    let abs_sum: f64 = canonical_abs_sum(arms);
    // Summation-tree depth PLUS a fixed per-step flux-rounding allowance (see
    // `CONSERVATION_FLUX_ROUNDING_LEVELS`): the log2 term alone undercounts the rounding a few paired
    // transfers per step accumulate, false-aborting conserved runs on small-inventory invariants.
    CONSERVATION_EPSILON * (log2_depth + CONSERVATION_FLUX_ROUNDING_LEVELS) * abs_sum
}

/// Sum of absolute arm magnitudes, reduced with the canonical pairwise tree so the tolerance is
/// itself partition-shape-invariant (it must not depend on how arms were partitioned — AC-P0-05).
fn canonical_abs_sum(arms: &[f64]) -> f64 {
    // Reuse the canonical reduction over |arm| so Σ|arms| is order/partition independent.
    // We build the abs values into a small stack-free fold via the same midpoint tree shape by
    // delegating to `canonical_subtree_sum` after mapping; to avoid an allocation for the common
    // case we sum recursively here over a closure-mapped view.
    abs_subtree(arms, 0, arms.len())
}

/// Pairwise-tree sum of `|arms[i]|` over `[lo, hi)` — mirrors `reduce::canonical_subtree_sum` but
/// applies `abs` per leaf so no intermediate `Vec<f64>` allocation is needed.
fn abs_subtree(arms: &[f64], lo: usize, hi: usize) -> f64 {
    let hi = hi.min(arms.len());
    if lo >= hi {
        return 0.0;
    }
    let len = hi - lo;
    if len == 1 {
        return arms[lo].abs();
    }
    let mid = lo + len / 2;
    abs_subtree(arms, lo, mid) + abs_subtree(arms, mid, hi)
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss, clippy::cast_lossless, clippy::float_cmp)]
mod tests {
    use super::*;

    /// Relative agreement helper: `|a − b| ≤ tol` (tol in absolute units).
    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn lambda_zero_is_a_plus_r_dt() {
        // λ = 0 limit: pure source, A + r̄·Δt, exactly (the series branch with x == 0).
        let a0 = 3.0;
        let r_bar = 2.5;
        let dt = 4.0;
        let got = accumulate(a0, 0.0, r_bar, dt);
        assert_eq!(got.to_bits(), (a0 + r_bar * dt).to_bits());
    }

    #[test]
    fn continuity_at_threshold() {
        // The two BRANCHES of `accumulate` (series below the threshold, expm1 closed form above)
        // must agree at the seam. We evaluate the *same* physical x = λΔt = threshold with each
        // branch's formula directly (white-box), so any gap is purely the seam discontinuity, not
        // a difference in λ. It must be within a few ULPs (≪ ε_tol scaled to the magnitudes).
        let a0 = 1.25;
        let r_bar = 0.75;
        let dt = 1.0;
        let x = LAMBDA_DT_SERIES_THRESHOLD; // exactly at the seam
        let lambda = x / dt;

        let decay = (-x).exp();
        let series_branch = a0 * decay + r_bar * dt * (1.0 - x / 2.0 + x * x / 6.0);
        let closed_branch = a0 * decay + r_bar * (-(-x).exp_m1()) / lambda;

        // Tolerance: the series truncation error at the seam is ~`r̄·Δt·x³/24 ≈ 4e-14` here; bound
        // generously at a few ULPs of the result magnitude.
        let tol = 1.0e-12;
        assert!(
            close(series_branch, closed_branch, tol),
            "branch discontinuity at threshold: series={series_branch} closed={closed_branch}"
        );
    }

    #[test]
    fn series_matches_closed_form_just_above_threshold() {
        // The series approximation at the threshold matches the expm1 closed form to the series
        // truncation error (next dropped term ~`x³/24`). This pins the threshold choice: the seam
        // error is tiny relative to the source magnitude.
        let a0 = 0.0;
        let r_bar = 1.0;
        let dt = 1.0;
        let x = LAMBDA_DT_SERIES_THRESHOLD; // exactly at the seam
        let lambda = x / dt;

        let closed = a0 * (-x).exp() + r_bar * (-(-x).exp_m1()) / lambda;
        let series = a0 * (-x).exp() + r_bar * dt * (1.0 - x / 2.0 + x * x / 6.0);

        // Bound by the analytic truncation error `r̄·Δt·x³/24` with a safety factor.
        let trunc = (r_bar * dt).abs() * x * x * x / 24.0;
        let tol = (trunc * 4.0).max(1.0e-13);
        assert!(
            close(closed, series, tol),
            "closed={closed} series={series} tol={tol}"
        );
    }

    #[test]
    fn arm_0_nonlinearity_substep_invariance_and_euler_fails() {
        // AC-MR-00. For a source held at its committed mean `r̄` over a span, the closed form
        // COMPOSES EXACTLY: integrating the span as 1 step equals integrating it as 4 or 16
        // sub-steps to ε_tol (the closed form is the exact solution of `dA/dt = r̄ − λA`, and the
        // exact solution composes). Forward Euler does NOT compose — its sub-step refinement walks
        // toward the true answer, so 1× and 16× differ by an O(Δt) amount far above ε_tol. This is
        // exactly why Euler is inadmissible: it makes the trajectory depend on N_sub.
        let lambda = 0.25; // active-tier decay
        let span = 2.0; // total committed span
        let a_start = 0.5;
        // The committed source mean over the span (a sigmoid evaluated once at the span midpoint —
        // a "sigmoid-ish biospheric source" frozen at its committed value, per L03/AC-MR-00).
        let r_bar = 1.0 / (1.0 + (-(span / 2.0 - 1.0) * 3.0_f64).exp());

        let integrate_closed = |n_sub: u32| -> f64 {
            let dt = span / f64::from(n_sub);
            let mut a = a_start;
            for _ in 0..n_sub {
                a = accumulate(a, lambda, r_bar, dt);
            }
            a
        };
        let integrate_euler = |n_sub: u32| -> f64 {
            let dt = span / f64::from(n_sub);
            let mut a = a_start;
            for _ in 0..n_sub {
                a += (r_bar - lambda * a) * dt;
            }
            a
        };

        let c1 = integrate_closed(1);
        let c4 = integrate_closed(4);
        let c16 = integrate_closed(16);

        // Closed form: sub-step refinement is invariant to ε_tol (exact composition for constant
        // r̄ — only floating-point rounding across the extra additions separates them).
        let tol = epsilon_tolerance(&[a_start, c1, c4, c16, r_bar], 1 << 16).max(1.0e-12);
        assert!(
            close(c1, c4, tol),
            "closed 1x vs 4x must match to ε_tol: {c1} vs {c4}"
        );
        assert!(
            close(c4, c16, tol),
            "closed 4x vs 16x must match to ε_tol: {c4} vs {c16}"
        );
        assert!(
            close(c1, c16, tol),
            "closed 1x vs 16x must match to ε_tol: {c1} vs {c16}"
        );

        // Euler at coarse resolution must be visibly WORSE than the closed form: its 1x vs 16x
        // gap is far larger than the closed form's.
        let e1 = integrate_euler(1);
        let e16 = integrate_euler(16);
        let closed_gap = (c1 - c16).abs();
        let euler_gap = (e1 - e16).abs();
        assert!(
            euler_gap > closed_gap * 5.0,
            "Euler should be markedly less sub-step-invariant: euler_gap={euler_gap} closed_gap={closed_gap}"
        );
    }

    #[test]
    fn arm_a_lambda_to_zero_cancellation() {
        // AC-MR-0a. At tiny λΔt the expm1/series form matches the analytic limit where the naive
        // `(1 − exp(−λΔt))` would lose ULPs. Compare accumulate() to the high-precision series
        // limit and to a deliberately-naive cancellation-prone evaluation.
        let a0 = 10.0;
        let r_bar = 4.0;
        let dt = 1.0;
        let lambda = 1.0e-12; // λΔt = 1e-12 — deep in the cancellation regime
        let x = lambda * dt;

        let got = accumulate(a0, lambda, r_bar, dt);

        // Analytic reference: A·e^{−x} + r̄·Δt·(1 − x/2 + …). For x = 1e-12 this is, to full f64
        // precision, a0 + r̄·dt (the x-corrections are ~1e-12 of the source).
        let reference = a0 * (-x).exp() + r_bar * dt * (1.0 - x / 2.0);
        let tol = epsilon_tolerance(&[a0, r_bar * dt], 1 << 16).max(1.0e-12);
        assert!(
            close(got, reference, tol),
            "got={got} reference={reference}"
        );

        // The naive `(1 − exp(−x))/λ` form catastrophically cancels: at x = 1e-12, exp(−x) rounds
        // to a value whose `1 − exp(−x)` loses most significant digits. Show it diverges from the
        // analytic source integral by far more than our expm1 path does.
        let naive_source = r_bar * (1.0 - (-x).exp()) / lambda;
        let true_source = got - a0 * (-x).exp();
        let naive_err = (naive_source - r_bar * dt).abs();
        let our_err = (true_source - r_bar * dt).abs();
        assert!(
            naive_err > our_err,
            "naive (1−exp)/λ should be worse than expm1/series: naive_err={naive_err} our_err={our_err}"
        );
    }

    #[test]
    fn euler_is_inadmissible_proof_single_step() {
        // A single large step where Euler and the closed form disagree substantially proves the
        // implemented path is NOT Euler.
        let a0 = 1.0;
        let lambda = 1.0;
        let r_bar = 0.0; // pure decay: closed form = e^{-λΔt}, Euler = 1 − λΔt
        let dt = 1.0;
        let closed = accumulate(a0, lambda, r_bar, dt);
        let euler = a0 + (r_bar - lambda * a0) * dt; // = 0.0
        assert_eq!(closed.to_bits(), (-1.0f64).exp().to_bits());
        assert_ne!(closed.to_bits(), euler.to_bits());
    }

    #[test]
    fn epsilon_tolerance_formula() {
        // ε_tol = ε · (log2(N_cells) + flux-rounding allowance) · Σ|arms|, Σ over ABSOLUTE magnitudes.
        let arms = [3.0, -4.0, 5.0]; // Σ|arms| = 12
        let n_cells = 1024usize; // log2 = 10
        let got = epsilon_tolerance(&arms, n_cells);
        let expected = CONSERVATION_EPSILON * (10.0 + CONSERVATION_FLUX_ROUNDING_LEVELS) * 12.0;
        assert_eq!(got.to_bits(), expected.to_bits());
    }

    #[test]
    fn epsilon_tolerance_uses_abs_not_net() {
        // A signed arm set that nets to zero must still produce a NON-zero tolerance (Σ|arms|).
        let arms = [1.0e6, -1.0e6];
        let tol = epsilon_tolerance(&arms, 4096);
        assert!(tol > 0.0, "Σ|arms| must use magnitudes, not the net");
        // Net would be 0 ⇒ tol 0; abs gives 2e6.
        let expected = CONSERVATION_EPSILON * (12.0 + CONSERVATION_FLUX_ROUNDING_LEVELS) * 2.0e6; // log2(4096)=12
        assert_eq!(tol.to_bits(), expected.to_bits());
    }

    #[test]
    fn epsilon_tolerance_degenerate_cells() {
        // N_cells ≤ 1 ⇒ no pairwise addition ⇒ zero tolerance.
        assert_eq!(
            epsilon_tolerance(&[1.0, 2.0], 0).to_bits(),
            0.0f64.to_bits()
        );
        assert_eq!(
            epsilon_tolerance(&[1.0, 2.0], 1).to_bits(),
            0.0f64.to_bits()
        );
        // Empty arms ⇒ Σ|arms| = 0 ⇒ zero tolerance even with many cells.
        assert_eq!(epsilon_tolerance(&[], 1024).to_bits(), 0.0f64.to_bits());
    }

    #[test]
    fn abs_sum_is_partition_invariant() {
        // The tolerance's Σ|arms| reduction is itself partition-shape invariant: summing a long
        // list as one block equals summing it via the canonical subtree shape over halves.
        let arms: Vec<f64> = (0..777).map(|i| ((i % 13) as f64) - 6.5).collect();
        let whole = canonical_abs_sum(&arms);
        let mid = arms.len() / 2;
        let halves = abs_subtree(&arms, 0, mid) + abs_subtree(&arms, mid, arms.len());
        // Note: this is NOT generally equal under arbitrary splits, only canonical-tree splits;
        // the midpoint split IS the canonical boundary, so it matches byte-for-byte.
        assert_eq!(whole.to_bits(), halves.to_bits());
    }

    #[test]
    fn negative_lambda_dt_is_total_and_finite() {
        // A growth term (negative λ) or negative dt flows through the same branches without panic.
        let g = accumulate(1.0, -0.5, 2.0, 1.0); // λΔt = -0.5 (closed-form branch)
        assert!(g.is_finite());
        let tiny = accumulate(1.0, -1.0e-9, 2.0, 1.0); // series branch
        assert!(tiny.is_finite());
    }
}
