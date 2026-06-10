//! `stats` — the PURE rarity-confidence machinery the AC-P5-02 acceptance test grades with
//! (M7/P5 `M7-CONFIDENCE-FAMILYWISE`; SPEC AC-P5-02; DECISIONS D-070 / D-075).
//!
//! # What this is
//!
//! A small, self-contained, deterministic statistics module: a one-sided **lower confidence bound**
//! on a rarity COUNT (`k` successes in `M` independent trials) plus a **family-wise α correction**
//! across the `K` simultaneous rarity checks. AC-P5-02 demands that "every rarity floor [be] met with
//! margin: … a one-sided lower confidence bound over the standing corpus still clears the floor
//! (M ≫ N), under a family-wise correction". This module is the teeth: it computes that bound, so the
//! census test can assert the realized corpus clears each floor even after paying for the multiplicity
//! of grading many extremes at once.
//!
//! # The bound — Clopper-Pearson, evaluated WITHOUT transcendentals (NF-7)
//!
//! The one-sided **Clopper-Pearson** lower bound `p_L(k, M, α)` is the exact binomial lower confidence
//! limit: the smallest success probability `p` for which observing `≥ k` successes still has tail
//! probability `α`. Formally `p_L` solves
//!
//! ```text
//!   P(X ≥ k | M, p_L) = α          (for 1 ≤ k ≤ M),   p_L(0, M, α) = 0.
//! ```
//!
//! The tail `P(X ≥ k | M, p) = Σ_{i=k}^{M} C(M,i) p^i (1-p)^{M-i}` is strictly monotone increasing in
//! `p` on `[0, 1]`, so `p_L` is found by deterministic **bisection** — a fixed iteration count,
//! value-stable across platforms (no RNG, no clock, no data-dependent branch count). The tail itself is
//! accumulated in LOG space (`ln P(X=i)` via a stable per-`i` recurrence, `exp`'d at accumulation) so it
//! is total + underflow-robust at the large `M` the deep corpus reaches — where the naive `(1-p)^M`
//! recurrence underflows to `0` and inverts the comparison. The only transcendentals are the pinned-libm
//! `ln`/`exp`/`powf` (the same class throughout — NF-7 totality, deterministic), never an unpinned
//! special function (no `Beta`/`lgamma` crate).
//!
//! # The family-wise correction
//!
//! Grading `K` rarity floors at once inflates the family-wise error: each check at level `α` admits an
//! `α` false-reject chance, and the chance that AT LEAST ONE of `K` checks spuriously clears is up to
//! `≈ Kα`. AC-P5-02 wants the WHOLE family to hold at level `α`, so the per-check level is TIGHTENED:
//!
//! - **Bonferroni**: `α/K` — conservative, no independence assumption ([`bonferroni_alpha`]).
//! - **Šidák**: `1 - (1-α)^{1/K}` — exact under independence, marginally less conservative
//!   ([`sidak_alpha`]).
//!
//! Tightening α LOWERS the per-check confidence bound (a stricter bound is harder to clear), so a
//! corpus that clears every floor under the CORRECTED α has genuinely met AC-P5-02's family-wise bar.
//!
//! # Purity / totality (NF-1 / NF-7)
//!
//! Every function here is a pure deterministic total function of its scalar inputs: no RNG, no clock,
//! no I/O, no panic, no `unwrap`/`expect`. Degenerate inputs (`k = 0`, `k = M`, `M = 0`, `α` outside
//! `(0,1)`, `K = 0`) fold to a defined value rather than panicking (asserted in `tests/`).
// Domain jargon (Clopper-Pearson, Bonferroni, Šidák, AC-P5-02, NF-*, α, family-wise) floods
// `doc_markdown`; a module-scoped allow is cleaner than backticking every prose token (LEARNINGS §D).
#![allow(clippy::doc_markdown)]

/// The fixed bisection depth for the Clopper-Pearson root solve. 60 halvings of the unit interval
/// resolve `p_L` to ~`2^-60` ≈ `1e-18` — far below f64's ability to discriminate the floors AC-P5-02
/// grades (the tightest floor is `1/512` ≈ `2e-3`), so the bound is value-stable AND well under the
/// floor granularity. A FIXED count (not a tolerance loop) keeps the function total + branch-identical
/// across platforms (NF-1): no data-dependent iteration count, no early-exit divergence.
const BISECTION_DEPTH: u32 = 60;

/// The one-sided Clopper-Pearson **lower confidence bound** on the success probability behind `k`
/// successes in `m` independent trials, at confidence `1 - alpha` (so `alpha` is the one-sided tail
/// mass). Returns the largest `p_L ∈ [0, 1]` for which `P(X ≥ k | m, p_L) ≤ alpha` — i.e. the true
/// rate is `≥ p_L` with confidence `1 - alpha`.
///
/// # Semantics at the edges (total — never panics, NF-7)
///
/// - `k == 0` ⇒ `0.0`: observing zero successes gives no positive lower bound on the rate (the exact
///   CP lower limit is `0`). This is the HONEST answer a rarity floor must REJECT — a never-observed
///   extreme cannot clear a positive floor (the non-vacuity tooth, D-070).
/// - `m == 0` ⇒ `0.0`: no trials ⇒ no evidence ⇒ no positive lower bound.
/// - `k > m` ⇒ clamped to `k = m` (an impossible observation folds to the all-success case, total).
/// - `alpha` outside `(0, 1)` ⇒ clamped into `(0, 1)` (a degenerate level never panics).
///
/// # Why bisection is exact enough here
///
/// `P(X ≥ k | m, p)` is strictly increasing in `p` (more successes are likelier at higher `p`), so the
/// equation `P(X ≥ k | m, p_L) = alpha` has a unique root, bracketed by `[0, 1]` and found by
/// [`BISECTION_DEPTH`] deterministic halvings. The returned bound is the lower bracket endpoint, which
/// satisfies `P(X ≥ k) ≤ alpha` (conservative — never claims a HIGHER rate than the data support).
#[must_use]
pub fn clopper_pearson_lower(k: u64, m: u64, alpha: f64) -> f64 {
    if m == 0 || k == 0 {
        return 0.0;
    }
    let k = k.min(m);
    // Clamp a degenerate level into the open unit interval (total — no panic on alpha=0/1/NaN).
    let alpha = if alpha.is_finite() {
        alpha.clamp(1e-15, 1.0 - 1e-15)
    } else {
        // A non-finite level folds to a neutral mid-confidence rather than poisoning the solve.
        0.5
    };

    // Bisect p ∈ [lo, hi] for the root of  tail(k, m, p) - alpha = 0.  `tail` is increasing in p, so
    // the root has tail < alpha below it and tail > alpha above it; we keep `lo` as the side with
    // tail <= alpha (the conservative lower bound).
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    let mut i = 0;
    while i < BISECTION_DEPTH {
        let mid = f64::midpoint(lo, hi);
        if binomial_tail_ge(k, m, mid) <= alpha {
            lo = mid;
        } else {
            hi = mid;
        }
        i += 1;
    }
    lo
}

/// The upper tail `P(X ≥ k | m, p)` of a Binomial(`m`, `p`) — accumulated in LOG space so it is total
/// and underflow-robust at ANY `m` the deep corpus reaches (NF-7).
///
/// # Why log-space (the underflow fix)
///
/// The naive term recurrence seeds at `term(0) = (1-p)^m` and multiplies up. For the LARGE `m` the deep
/// corpus exercises, `(1-p)^m` UNDERFLOWS to `0.0` whenever `p` is substantial (e.g. `0.5^4096`), which
/// silently collapses the whole tail to `0` and INVERTS the bisection's monotone comparison (a tail
/// that should read `≈1` reads `0`). The fix is to carry the per-`i` term LOG `ln P(X = i)` via the
/// recurrence `ln_term(i+1) = ln_term(i) + ln((m-i)/(i+1)) + ln(p/(1-p))` — which never underflows in
/// log space — and `exp` each term only at accumulation (an underflowing term contributes `0`, exactly
/// as it should, while the MODE term near `i ≈ m·p` stays representable). `ln`/`exp` are the SAME
/// pinned-libm transcendental class the Šidák `powf` already uses (NF-7 totality, value-stable).
///
/// The `p = 0` / `p = 1` and `k = 0` / `k > m` edges are answered exactly (a degenerate binomial), so
/// no `ln(0)` is ever evaluated.
// `k`/`m`/`p`/`q`/`i` are the canonical binomial symbols (successes / trials / probability / its
// complement / the running index) — domain-standard math notation, clearer than verbose renames.
#[allow(clippy::many_single_char_names)]
#[must_use]
pub fn binomial_tail_ge(k: u64, m: u64, p: f64) -> f64 {
    // k == 0 ⇒ the whole mass is ≥ 0 ⇒ tail is exactly 1 (every outcome has ≥ 0 successes).
    if k == 0 {
        return 1.0;
    }
    if k > m {
        return 0.0;
    }
    // Degenerate p: a point mass at 0 (p=0) or m (p=1) successes — answer the tail exactly, no log.
    if p <= 0.0 {
        // All mass at i = 0 successes ⇒ P(X ≥ k ≥ 1) = 0.
        return 0.0;
    }
    if p >= 1.0 {
        // All mass at i = m successes ⇒ P(X ≥ k) = 1 (since k ≤ m).
        return 1.0;
    }

    let q = 1.0 - p;
    let ln_ratio = p.ln() - q.ln(); // ln(p/(1-p)); finite for 0 < p < 1.
                                    // ln P(X = 0) = m·ln(1-p) — exact in log space, never underflows.
    #[allow(clippy::cast_precision_loss)]
    let mut ln_term = (m as f64) * q.ln();
    let mut tail = 0.0_f64;
    // i = 0 contributes to the tail only when k == 0 (handled above); start the fold at i = 0.
    if k == 0 {
        tail += ln_term.exp();
    }
    let mut i: u64 = 0;
    while i < m {
        // Advance ln P(X = i+1) = ln P(X = i) + ln((m-i)/(i+1)) + ln(p/(1-p)). The casts are exact for
        // the corpus sizes this grades (m ≪ 2^53).
        #[allow(clippy::cast_precision_loss)]
        let ln_step = ((m - i) as f64 / (i + 1) as f64).ln() + ln_ratio;
        ln_term += ln_step;
        let next_i = i + 1;
        if next_i >= k {
            // exp underflows a negligible term to 0 (correct); the mode term stays representable.
            tail += ln_term.exp();
        }
        i = next_i;
    }
    // Clamp tiny FP drift back into [0, 1] (the sum is a probability; rounding may nudge it out).
    tail.clamp(0.0, 1.0)
}

/// `base^exp` for a non-negative integer exponent via binary exponentiation (PURE — repeated multiply,
/// no libm call, value-stable + total). A TEST-ONLY oracle: the normalization test cross-checks
/// `binomial_tail_ge` against an independent `(1-p)^m` computed this way (the production tail itself
/// uses the log-space recurrence, not this).
#[cfg(test)]
#[must_use]
fn pow_int(base: f64, exp: u64) -> f64 {
    let mut result = 1.0_f64;
    let mut b = base;
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            result *= b;
        }
        e >>= 1;
        if e > 0 {
            b *= b;
        }
    }
    result
}

/// The **Bonferroni**-corrected per-check level for a family of `k_checks` simultaneous rarity floors
/// at family-wise level `alpha`: `alpha / k_checks`. Conservative (no independence assumption) — the
/// family-wise false-clear probability is bounded by `k_checks · (alpha / k_checks) = alpha` by the
/// union bound.
///
/// Total: `k_checks == 0` folds to the uncorrected `alpha` (an empty family pays no multiplicity),
/// and a non-finite `alpha` folds to `alpha` unchanged (the consumer clamps).
#[must_use]
pub fn bonferroni_alpha(alpha: f64, k_checks: u64) -> f64 {
    if k_checks == 0 {
        return alpha;
    }
    // Exact for the small K here (K ≤ a few dozen census gates).
    #[allow(clippy::cast_precision_loss)]
    let k = k_checks as f64;
    alpha / k
}

/// The **Šidák**-corrected per-check level for a family of `k_checks` simultaneous rarity floors at
/// family-wise level `alpha`: `1 - (1 - alpha)^{1/k_checks}`. Exact under independence (the family-wise
/// false-clear probability is EXACTLY `alpha` when the checks are independent), marginally LESS
/// conservative than Bonferroni (`sidak_alpha ≥ bonferroni_alpha` for `alpha ∈ (0,1)`).
///
/// Uses the real `powf` for the `1/k` root (the only transcendental in the module, and only on the
/// CORRECTION side, never inside the bound's polynomial solve). Total: `k_checks == 0` ⇒ `alpha`; a
/// non-finite/out-of-range `alpha` folds to a clamped value rather than panicking.
#[must_use]
pub fn sidak_alpha(alpha: f64, k_checks: u64) -> f64 {
    if k_checks == 0 {
        return alpha;
    }
    let a = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        0.0
    };
    #[allow(clippy::cast_precision_loss)]
    let k = k_checks as f64;
    // 1 - (1-a)^(1/K). `(1-a) ∈ [0,1]`, exponent `1/K > 0` ⇒ `powf` is well-defined + finite.
    1.0 - (1.0 - a).powf(1.0 / k)
}

/// Whether the realized observation `(k successes in m trials)` CLEARS a rarity `floor` with a margin,
/// at family-wise level `alpha` across `k_checks` simultaneous floors, under the chosen
/// [`Correction`]. The deciding quantity is the one-sided Clopper-Pearson lower bound at the CORRECTED
/// level: the floor is cleared iff `p_L(k, m, α_corrected) ≥ floor · (1 + margin)`.
///
/// This is the single AC-P5-02 predicate the census test asserts per extreme: it bundles the bound,
/// the family-wise correction, and the margin into one total decision. `margin = 0.0` is the bare
/// "clears the floor" test; a positive margin is the "with margin" AC-P5-02 wording.
#[must_use]
pub fn clears_floor_familywise(
    k: u64,
    m: u64,
    floor: f64,
    margin: f64,
    alpha: f64,
    k_checks: u64,
    correction: Correction,
) -> bool {
    let corrected = correction.apply(alpha, k_checks);
    let bound = clopper_pearson_lower(k, m, corrected);
    let target = floor * (1.0 + margin.max(0.0));
    bound >= target
}

/// The Clopper-Pearson lower bound at the family-wise-corrected level — the deciding scalar
/// [`clears_floor_familywise`] compares to the floor. Exposed so the census test can REPORT the
/// realized bound vs the floor (the "cleared with margin" diagnostic), not just the pass/fail bit.
#[must_use]
pub fn familywise_lower_bound(
    k: u64,
    m: u64,
    alpha: f64,
    k_checks: u64,
    correction: Correction,
) -> f64 {
    clopper_pearson_lower(k, m, correction.apply(alpha, k_checks))
}

/// The family-wise α-correction policy the rarity-floor grade pays for grading `K` checks at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Correction {
    /// No correction — the raw `alpha` (a single check, or a deliberately uncorrected diagnostic).
    None,
    /// Bonferroni `alpha / K` ([`bonferroni_alpha`]) — conservative, no independence assumption.
    Bonferroni,
    /// Šidák `1 - (1-alpha)^{1/K}` ([`sidak_alpha`]) — exact under independence.
    Sidak,
}

impl Correction {
    /// The corrected per-check level for `k_checks` simultaneous checks at family-wise level `alpha`.
    #[must_use]
    pub fn apply(self, alpha: f64, k_checks: u64) -> f64 {
        match self {
            Correction::None => alpha,
            Correction::Bonferroni => bonferroni_alpha(alpha, k_checks),
            Correction::Sidak => sidak_alpha(alpha, k_checks),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The binomial tail is a probability: in `[0, 1]`, monotone INCREASING in `p`, with the exact
    /// degenerate endpoints (`p=0` ⇒ no successes ⇒ tail 0 for `k≥1`; `p=1` ⇒ all successes ⇒ tail 1).
    #[test]
    fn binomial_tail_is_a_monotone_probability() {
        let m = 48;
        let k = 11;
        assert!((binomial_tail_ge(k, m, 0.0) - 0.0).abs() < 1e-12);
        assert!((binomial_tail_ge(k, m, 1.0) - 1.0).abs() < 1e-12);
        assert!(
            (binomial_tail_ge(0, m, 0.37) - 1.0).abs() < 1e-12,
            "k=0 tail is 1"
        );
        let mut prev = -1.0;
        for step in 0..=100 {
            let p = f64::from(step) / 100.0;
            let t = binomial_tail_ge(k, m, p);
            assert!((0.0..=1.0).contains(&t), "tail in [0,1] at p={p}: {t}");
            assert!(t >= prev - 1e-12, "tail monotone increasing at p={p}");
            prev = t;
        }
    }

    /// The whole binomial mass sums to 1: `P(X ≥ 0) = 1` and `P(X ≥ k) + P(X ≤ k-1) = 1` — checked via
    /// the tail at `k` plus the complementary head accumulated independently.
    #[test]
    fn binomial_mass_normalizes() {
        let m = 30;
        let p = 0.4;
        // Σ over all i of P(X=i) recovered as the tail at k=0.
        assert!((binomial_tail_ge(0, m, p) - 1.0).abs() < 1e-12);
        // Tail-at-1 = 1 - P(X=0) = 1 - (1-p)^m.
        let p_x0 = pow_int(1.0 - p, m);
        assert!((binomial_tail_ge(1, m, p) - (1.0 - p_x0)).abs() < 1e-12);
    }

    /// The Clopper-Pearson lower bound is well-defined + total at the degenerate edges (NF-7): no panic
    /// for `k=0`, `k=m`, `m=0`, or a degenerate level, and every result is a finite probability.
    #[test]
    fn clopper_pearson_lower_is_total_at_edges() {
        for (k, m, a) in [
            (0u64, 0u64, 0.05),
            (0, 48, 0.05),
            (48, 48, 0.05),
            (1, 1, 0.05),
            (5, 48, 0.0),      // degenerate level (clamped)
            (5, 48, 1.0),      // degenerate level (clamped)
            (5, 48, f64::NAN), // non-finite level (folded)
            (99, 48, 0.05),    // k > m (clamped to k=m)
        ] {
            let b = clopper_pearson_lower(k, m, a);
            assert!(
                b.is_finite() && (0.0..=1.0).contains(&b),
                "bound finite in [0,1]: {b}"
            );
        }
        // k=0 ⇒ no positive lower bound (the non-vacuity tooth) — an exact-zero return.
        assert!(
            clopper_pearson_lower(0, 48, 0.05).abs() < f64::EPSILON,
            "k=0 ⇒ 0"
        );
        // m=0 ⇒ no evidence ⇒ no positive lower bound (exact-zero return).
        assert!(
            clopper_pearson_lower(5, 0, 0.05).abs() < f64::EPSILON,
            "m=0 ⇒ 0"
        );
    }

    /// The bound is a genuine lower confidence limit: at the returned `p_L` the upper tail `P(X ≥ k)`
    /// is `≤ alpha` (conservative — the data support a rate AT LEAST `p_L` at confidence `1-alpha`).
    #[test]
    fn clopper_pearson_lower_is_conservative() {
        let alpha = 0.05;
        for (k, m) in [(11u64, 48u64), (24, 48), (1, 48), (42, 48)] {
            let p_l = clopper_pearson_lower(k, m, alpha);
            let tail = binomial_tail_ge(k, m, p_l);
            assert!(
                tail <= alpha + 1e-9,
                "p_L={p_l} has tail {tail} > alpha {alpha} (k={k}, m={m})"
            );
            // The bound is strictly below the point estimate k/m (a lower bound discounts for sample
            // size) and strictly positive for k ≥ 1.
            #[allow(clippy::cast_precision_loss)]
            let point = k as f64 / m as f64;
            assert!(p_l > 0.0 && p_l < point, "0 < p_L={p_l} < k/m={point}");
        }
    }

    /// More data tightens (raises) the bound: for the SAME observed rate, a larger `M` gives a higher
    /// lower confidence bound (the "M ≫ N clears the floor" lever AC-P5-02 relies on).
    #[test]
    fn larger_corpus_raises_the_bound() {
        let alpha = 0.05;
        // Fixed rate ~0.23: (11/48) vs (110/480) vs (1100/4800).
        let small = clopper_pearson_lower(11, 48, alpha);
        let mid = clopper_pearson_lower(110, 480, alpha);
        let big = clopper_pearson_lower(1100, 4800, alpha);
        assert!(
            small < mid && mid < big,
            "bound rises with M: {small} < {mid} < {big}"
        );
    }

    /// The family-wise corrections TIGHTEN the level (lower α ⇒ lower, harder-to-clear bound), with
    /// `bonferroni ≤ sidak ≤ alpha` for `alpha ∈ (0,1)` and `K ≥ 1`; both equal `alpha` at `K = 1`.
    #[test]
    fn family_wise_corrections_tighten_and_order() {
        let alpha = 0.05;
        for k in [1u64, 2, 6, 14, 30] {
            let b = bonferroni_alpha(alpha, k);
            let s = sidak_alpha(alpha, k);
            assert!(b <= s + 1e-15, "bonferroni {b} <= sidak {s} (K={k})");
            assert!(s <= alpha + 1e-15, "sidak {s} <= alpha {alpha} (K={k})");
            if k == 1 {
                assert!(
                    (b - alpha).abs() < 1e-15 && (s - alpha).abs() < 1e-12,
                    "K=1 identity"
                );
            }
        }
        // K=0 (empty family) pays no multiplicity — both fold to the uncorrected alpha (verbatim).
        assert!(
            (bonferroni_alpha(alpha, 0) - alpha).abs() < f64::EPSILON,
            "bonf K=0 ⇒ alpha"
        );
        assert!(
            (sidak_alpha(alpha, 0) - alpha).abs() < f64::EPSILON,
            "sidak K=0 ⇒ alpha"
        );
        // A tighter level lowers the bound (a corrected bound is harder to clear).
        let raw = clopper_pearson_lower(11, 48, alpha);
        let corrected = clopper_pearson_lower(11, 48, bonferroni_alpha(alpha, 14));
        assert!(
            corrected < raw,
            "corrected bound {corrected} < raw bound {raw}"
        );
    }

    /// `clears_floor_familywise` is the bundled AC-P5-02 predicate: a high-count extreme clears its
    /// floor with margin under the corrected α; a just-under-floor extreme FAILS it (the non-vacuity
    /// tooth, asserted again at the census level in the integration test).
    #[test]
    fn clears_floor_predicate_passes_high_count_fails_just_under() {
        let alpha = 0.05;
        let k_checks = 14;
        // Runaway-like: k=11/48 vs a 1/64 floor — clears with a generous margin under Bonferroni.
        assert!(clears_floor_familywise(
            11,
            48,
            1.0 / 64.0,
            0.0,
            alpha,
            k_checks,
            Correction::Bonferroni
        ));
        assert!(clears_floor_familywise(
            11,
            48,
            1.0 / 64.0,
            0.0,
            alpha,
            k_checks,
            Correction::Sidak
        ));
        // A near-floor observation (k=1/48 vs the 1/512 intelligence floor) does NOT clear after
        // correction — the bound for a single success in 48 trials sits below 1/512.
        assert!(!clears_floor_familywise(
            1,
            48,
            1.0 / 512.0,
            0.0,
            alpha,
            k_checks,
            Correction::Bonferroni
        ));
        // A zero-count extreme can never clear a positive floor (the non-vacuity tooth).
        assert!(!clears_floor_familywise(
            0,
            48,
            1.0 / 64.0,
            0.0,
            alpha,
            k_checks,
            Correction::Bonferroni
        ));
    }
}
