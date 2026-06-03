//! Seed -> prior quantile expansion (ARCHITECTURE §3.4 `quantile`, SPEC §3.1 / §7.1 step 1).
//!
//! A coordinate draw yields a uniform `u` in `[0, 1)` ([`crate::draw_unit`]); a named prior
//! is then realized by **inverse-CDF (quantile) inversion** of `u`. This is the
//! seed->world expansion path: the header seed is expanded through named priors to build
//! the initial world (SPEC §7.1 step 1, "expand `<S>` through the named seed prior
//! (quantile-inversion, pinned libm)").
//!
//! Each prior draws from its OWN coordinate ([`DrawAddr`](crate::DrawAddr) `purpose_tag`),
//! so no path inherits another's luck (AC-P0-04). This module is the pure inverse-CDF
//! transform only — it does not draw; the caller supplies `u` from a coordinate of its
//! choosing.
//!
//! # Conceptual where the spec is conceptual (DECISIONS D-006 / OQ-6)
//!
//! The concrete *menu* of named priors and their numeric spreads are PROVISIONAL — they
//! enter the header's versioned constants table (`ages-constants`, e.g.
//! [`ConstantsTable::prior_spread`](ages_constants::ConstantsTable::prior_spread)) and are
//! frozen at P5 calibration. What is FROZEN and load-bearing in P0 is the SHAPE: a pure
//! `quantile(prior, u) -> f64` inverse-CDF that is deterministic, monotone non-decreasing
//! in `u`, and total over the half-open input domain `[0, 1)`. We provide a uniform prior
//! and one bounded (triangular) prior so the contract is exercised end to end; further
//! priors slot in as additional [`PriorId`] arms without changing the signature.
//!
//! # Determinism (NF-1)
//!
//! Every arm here is closed-form elementary arithmetic and `f64::sqrt` only. `sqrt` is a
//! correctly-rounded IEEE-754 operation (a single rounding, identical on every platform
//! that honors the standard), so no platform-variable transcendental (`exp`/`log`/...) is
//! used. The expansion is therefore bit-reproducible per build/platform/version.

/// Named seed prior selector (ARCHITECTURE §3.4 `quantile(prior: PriorId, u)`).
///
/// PROVISIONAL menu (DECISIONS D-006): the concrete set of priors and their parameters are
/// frozen at P5 and recorded in the versioned constants table. The variants below exercise
/// the inverse-CDF contract — an unbounded-support shape is deliberately *not* added in P0
/// because durable state expansion in the smoke path wants bounded, total outputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PriorId {
    /// Standard uniform prior on `[0, 1)`. The identity inverse-CDF: `quantile(u) == u`.
    Uniform,
    /// Affine-rescaled uniform prior on the closed-open interval `[lo, hi)`.
    UniformRange {
        /// Inclusive lower bound of the support.
        lo: f64,
        /// Exclusive upper bound of the support (must satisfy `hi > lo`).
        hi: f64,
    },
    /// Symmetric triangular prior on `[lo, hi)` with its mode at the midpoint — a bounded,
    /// non-uniform shape whose inverse-CDF is closed-form via a single `sqrt`. Stands in for
    /// the "seed-prior spread" priors (centered, bounded, heavier in the middle).
    TriangularSymmetric {
        /// Inclusive lower bound of the support.
        lo: f64,
        /// Exclusive upper bound of the support (must satisfy `hi > lo`).
        hi: f64,
    },
}

/// Clamp a quantile argument into the valid half-open input domain `[0, 1)`.
///
/// `draw_unit` already returns `[0, 1)`, but callers may pass a value derived another way;
/// clamping (rather than panicking) keeps this a total, no-panic kernel function (NF-7).
/// `1.0` (and anything above, plus NaN) is pulled to just below 1 so the `Uniform` arm
/// stays `< 1`; the bounded arms additionally pass their output through [`into_half_open`],
/// which defends against the affine scaling *rounding* a clamped `u < 1` back up to `hi`.
#[must_use]
fn clamp_unit(u: f64) -> f64 {
    // The largest f64 strictly less than 1.0 == 1 - 2^-53. Written as a decimal literal it
    // would round back up to 1.0, so we name it by its exact IEEE-754 bit pattern: 1.0 is
    // 0x3FF0_0000_0000_0000, and its predecessor (one ulp below) is 0x3FEF_FFFF_FFFF_FFFF.
    // This keeps `[lo, hi)` half-open under the affine range maps (the upper bound is never
    // emitted).
    const ONE_MINUS_ULP: f64 = f64::from_bits(0x3FEF_FFFF_FFFF_FFFF);
    if u.is_nan() || u <= 0.0 {
        0.0
    } else if u >= 1.0 {
        ONE_MINUS_ULP
    } else {
        u
    }
}

/// Order a `(lo, hi)` support so the map is well-defined even on a malformed prior.
///
/// A degenerate or inverted interval (`hi <= lo`, or a non-finite bound) collapses to a
/// point at `lo`, keeping the function total and monotone without panicking (NF-7). Callers
/// build priors from the versioned constants table, where bounds are validated upstream.
#[must_use]
fn ordered_support(lo: f64, hi: f64) -> (f64, f64) {
    if lo.is_finite() && hi.is_finite() && hi > lo {
        (lo, hi)
    } else {
        (lo, lo)
    }
}

/// Pull an affine-map result back into the half-open support `[lo, hi)`.
///
/// The clamped input `u` is `< 1`, but `lo + u * (hi - lo)` can still *round up* to exactly
/// `hi` (the scaled step can fall within half a ulp of `hi`). To keep the support strictly
/// half-open we clamp the result to lie in `[lo, predecessor_of_hi]`, where
/// `predecessor_of_hi` is the largest f64 strictly below `hi`. Monotonicity is preserved:
/// only the boundary is nudged, and only ever downward toward `lo`.
///
/// The predecessor is computed with [`f64::next_down`] (stable since Rust 1.86; this build is
/// 1.94.1). It is pure bit arithmetic with no transcendental call, so it is fully
/// deterministic / libm-free (NF-1). Crucially it is **sign-correct and NaN-safe** where the
/// previous hand-rolled `f64::from_bits(hi.to_bits() - 1)` was not:
/// - at `hi == +0.0`, `to_bits()` is `0`, so `0 - 1` wrapped to all-ones = **NaN**;
///   `next_down()` correctly yields `-5e-324` (the largest negative subnormal below `+0.0`).
/// - for `hi < 0`, decrementing the bit pattern steps the magnitude *down* (toward zero,
///   i.e. ABOVE `hi`), overshooting the range; `next_down()` correctly steps more negative.
#[must_use]
fn into_half_open(value: f64, lo: f64, hi: f64) -> f64 {
    if hi <= lo {
        // Degenerate point support: the only representable output is the point itself.
        lo
    } else {
        // Largest f64 strictly below `hi`, sign-correct and NaN-safe (see fn docs). Clamp the
        // value into `[lo, predecessor_of_hi]`: `.min` enforces strict half-openness, `.max`
        // keeps it at or above `lo`. (`hi > lo` here, so the predecessor is `>= lo`.)
        let predecessor_of_hi = hi.next_down();
        value.min(predecessor_of_hi).max(lo)
    }
}

/// Inverse-CDF (quantile) expansion of a uniform draw `u` into a named prior
/// (ARCHITECTURE §3.4, FROZEN). Pure, deterministic, monotone non-decreasing in `u`.
///
/// `u` is expected in `[0, 1)` (e.g. from [`crate::draw_unit`]); out-of-domain inputs are
/// clamped into `[0, 1)` rather than panicking (NF-7). The map is **total** and
/// **closed-form** for every [`PriorId`] arm:
///
/// - [`PriorId::Uniform`] — identity: returns `u` unchanged.
/// - [`PriorId::UniformRange`] — affine: `lo + u * (hi - lo)`, landing in `[lo, hi)`.
/// - [`PriorId::TriangularSymmetric`] — symmetric triangular inverse-CDF on `[lo, hi)`:
///   the lower half uses `sqrt(u/2)` and the upper half its reflection, giving a mode at
///   the midpoint. Closed-form, single `sqrt`, no transcendental (NF-1).
#[must_use]
pub fn quantile(prior: PriorId, u: f64) -> f64 {
    let u = clamp_unit(u);
    match prior {
        PriorId::Uniform => u,
        PriorId::UniformRange { lo, hi } => {
            let (lo, hi) = ordered_support(lo, hi);
            into_half_open(lo + u * (hi - lo), lo, hi)
        }
        PriorId::TriangularSymmetric { lo, hi } => {
            let (lo, hi) = ordered_support(lo, hi);
            let span = hi - lo;
            // Symmetric triangular on [0,1] with mode 0.5: F(x) = 2x^2 (x<=1/2),
            // 1 - 2(1-x)^2 (x>1/2). Inverting: lower half sqrt(u/2), upper half its
            // reflection 1 - sqrt((1-u)/2). The `0.5` boundary makes the halves meet.
            let unit = if u < 0.5 {
                (u * 0.5).sqrt()
            } else {
                1.0 - ((1.0 - u) * 0.5).sqrt()
            };
            into_half_open(lo + unit * span, lo, hi)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{draw_unit, DrawAddr};

    fn addr(tag: u16) -> DrawAddr {
        DrawAddr {
            seed: 0x00c0_ffee_0bad_f00d,
            draw_schema_version: 1,
            macro_tick: 11,
            sub_step_coord: 3,
            engine_id: 1,
            cell_index: 17,
            civ_index: 0,
            purpose_tag: tag,
        }
    }

    #[test]
    fn uniform_is_identity_inverse_cdf() {
        for k in 0..1000u32 {
            let u = f64::from(k) / 1000.0;
            let q = quantile(PriorId::Uniform, u);
            assert!((q - u).abs() < f64::EPSILON, "uniform must be identity");
        }
    }

    #[test]
    fn uniform_stays_in_unit_interval_from_real_draws() {
        // End-to-end: draw_unit -> quantile(Uniform) lands in [0,1).
        for tag in 0..2000u16 {
            let q = quantile(PriorId::Uniform, draw_unit(addr(tag)));
            assert!((0.0..1.0).contains(&q), "q = {q} out of [0,1)");
        }
    }

    #[test]
    fn uniform_range_maps_into_half_open_support() {
        let (lo, hi) = (-3.0_f64, 7.0_f64);
        for tag in 0..4000u16 {
            let u = draw_unit(addr(tag));
            let q = quantile(PriorId::UniformRange { lo, hi }, u);
            assert!(q >= lo, "q = {q} < lo");
            assert!(q < hi, "q = {q} >= hi (must be half-open)");
        }
    }

    #[test]
    fn uniform_range_endpoints() {
        let p = PriorId::UniformRange { lo: 10.0, hi: 20.0 };
        assert!((quantile(p, 0.0) - 10.0).abs() < f64::EPSILON);
        // u just below 1 stays strictly below hi.
        assert!(quantile(p, 1.0) < 20.0);
        assert!((quantile(p, 0.5) - 15.0).abs() < 1e-12);
    }

    #[test]
    fn triangular_is_bounded_and_centered() {
        let (lo, hi) = (0.0_f64, 1.0_f64);
        let p = PriorId::TriangularSymmetric { lo, hi };
        // Bounded: every output in [lo, hi).
        for tag in 0..4000u16 {
            let q = quantile(p, draw_unit(addr(tag)));
            assert!(q >= lo, "q = {q} < lo");
            assert!(q < hi, "q = {q} >= hi");
        }
        // Median (u = 0.5) sits exactly at the midpoint of a symmetric triangular.
        assert!((quantile(p, 0.5) - 0.5).abs() < 1e-12);
        // Symmetry: q(u) and q(1-u) reflect about the midpoint.
        for k in 1..500u32 {
            let u = f64::from(k) / 1000.0;
            let lhs = quantile(p, u) - 0.5;
            let rhs = 0.5 - quantile(p, 1.0 - u);
            assert!((lhs - rhs).abs() < 1e-9, "asymmetry at u={u}");
        }
    }

    #[test]
    fn triangular_concentrates_mass_in_the_middle() {
        // A bounded prior heavier in the centre: more samples land in the central third
        // than a uniform would. Coordinate-addressed draws feed the inverse-CDF.
        const N: u64 = 20_000;
        let p = PriorId::TriangularSymmetric { lo: 0.0, hi: 1.0 };
        let mut central = 0u64;
        for i in 0..N {
            let mut a = addr(0);
            a.macro_tick = i;
            let q = quantile(p, draw_unit(a));
            if (1.0 / 3.0..2.0 / 3.0).contains(&q) {
                central += 1;
            }
        }
        // Uniform would give ~1/3 (~6667). Triangular puts > 4/9 (~8889) centrally; assert
        // a margin above the uniform expectation to prove the shape bites.
        assert!(
            central > N / 3 + 800,
            "triangular not centre-heavy: {central}/{N}"
        );
    }

    #[test]
    fn quantile_is_monotone_non_decreasing() {
        // Inverse-CDF must be monotone in u for every prior arm.
        let priors = [
            PriorId::Uniform,
            PriorId::UniformRange { lo: -2.0, hi: 5.0 },
            PriorId::TriangularSymmetric { lo: -2.0, hi: 5.0 },
        ];
        for p in priors {
            let mut prev = f64::NEG_INFINITY;
            for k in 0..=1000u32 {
                let u = f64::from(k) / 1001.0;
                let q = quantile(p, u);
                assert!(q >= prev, "non-monotone at u={u}: {q} < {prev}");
                prev = q;
            }
        }
    }

    #[test]
    fn quantile_is_deterministic() {
        let p = PriorId::TriangularSymmetric { lo: 1.0, hi: 9.0 };
        let u = draw_unit(addr(123));
        assert!((quantile(p, u) - quantile(p, u)).abs() < f64::EPSILON);
    }

    #[test]
    fn out_of_domain_inputs_are_clamped_not_panicking() {
        let p = PriorId::UniformRange { lo: 0.0, hi: 4.0 };
        // Negative, >= 1, and NaN all clamp into the valid support without panicking.
        assert!((quantile(p, -1.0) - 0.0).abs() < f64::EPSILON);
        assert!(quantile(p, 2.0) < 4.0);
        assert!(quantile(p, f64::NAN) >= 0.0);
        // Uniform clamps to [0,1).
        assert!((quantile(PriorId::Uniform, -0.5)).abs() < f64::EPSILON);
        assert!(quantile(PriorId::Uniform, 1.5) < 1.0);
    }

    #[test]
    fn degenerate_support_collapses_to_a_point_not_panicking() {
        // hi <= lo or a non-finite bound collapses to lo; total and monotone, no panic.
        let inverted = PriorId::UniformRange { lo: 5.0, hi: 1.0 };
        assert!((quantile(inverted, 0.0) - 5.0).abs() < f64::EPSILON);
        assert!((quantile(inverted, 0.9) - 5.0).abs() < f64::EPSILON);
        let nan_hi = PriorId::TriangularSymmetric {
            lo: 2.0,
            hi: f64::NAN,
        };
        assert!((quantile(nan_hi, 0.5) - 2.0).abs() < f64::EPSILON);
    }

    #[test]
    fn into_half_open_is_finite_for_hi_at_positive_zero() {
        // Regression (root cause): the old `from_bits(hi.to_bits() - 1)` predecessor was
        // NaN at `hi == +0.0` (bits 0 - 1 wrapped to all-ones). With a tiny-negative `lo`,
        // the affine map at the clamped top of `u` rounds to exactly `hi == 0.0`, firing the
        // `>= hi` branch. The result must be finite, `< hi`, and `>= lo`.
        let p = PriorId::UniformRange {
            lo: -1e-308,
            hi: 0.0,
        };
        for k in 0..=1000u32 {
            // sweep u near 1.0, the danger zone
            let u = 1.0 - f64::from(k) / 1_000_000.0;
            let q = quantile(p, u);
            assert!(q.is_finite(), "q = {q} not finite at u={u}");
            assert!(q < 0.0, "q = {q} >= hi(0.0) at u={u}");
            assert!(q >= -1e-308, "q = {q} < lo at u={u}");
        }
        // The clamped-to-1 case specifically (where the map lands on hi == 0.0).
        let q = quantile(p, 1.0);
        assert!(q.is_finite(), "boundary q = {q} not finite");
        assert!(
            (-1e-308..0.0).contains(&q),
            "boundary q = {q} out of [lo, hi)"
        );
    }

    #[test]
    fn into_half_open_is_correct_for_negative_hi() {
        // Regression (root cause, sign): for `hi < 0` the old bit-decrement stepped the
        // magnitude toward zero (ABOVE hi), overshooting the range. The predecessor of a
        // negative `hi` must be strictly below it and stay monotone & in [lo, hi).
        let p = PriorId::UniformRange { lo: -5.0, hi: -2.0 };
        let mut prev = f64::NEG_INFINITY;
        for k in 0..=2000u32 {
            let u = f64::from(k) / 2001.0;
            let q = quantile(p, u);
            assert!(q.is_finite(), "q = {q} not finite at u={u}");
            assert!(q >= -5.0, "q = {q} < lo at u={u}");
            assert!(q < -2.0, "q = {q} >= hi at u={u}");
            assert!(q >= prev, "non-monotone at u={u}: {q} < {prev}");
            prev = q;
        }
        // Top of range stays strictly below hi (the predecessor must be the largest f64 < hi).
        let top = quantile(p, 1.0);
        assert!(
            top < -2.0 && top >= (-2.0f64).next_down(),
            "top of range {top}"
        );
    }

    #[test]
    fn point_support_collapses_without_nan() {
        // lo == hi collapses to the point, no NaN, for both bounded arms and across u.
        for hi in [0.0_f64, -2.0, 3.5, 1e-300] {
            let lo = hi;
            for p in [
                PriorId::UniformRange { lo, hi },
                PriorId::TriangularSymmetric { lo, hi },
            ] {
                for k in 0..=100u32 {
                    let u = f64::from(k) / 100.0;
                    let q = quantile(p, u);
                    assert!(q.is_finite(), "q = {q} not finite (lo==hi=={lo})");
                    assert!((q - lo).abs() < f64::EPSILON, "q = {q} != point {lo}");
                }
            }
        }
    }

    #[test]
    fn adversarial_supports_never_nan_in_u_sweep_near_one() {
        // A sweep of u near 1.0 across adversarial supports must never produce NaN and must
        // always land in [lo, hi).
        let supports = [
            (-1e-308_f64, 0.0_f64),
            (-5.0, -2.0),
            (f64::MIN, 0.0),
            (-1.0, f64::from_bits(1)), // hi is the smallest positive subnormal
            (0.0, f64::MIN_POSITIVE),
        ];
        for (lo, hi) in supports {
            for p in [
                PriorId::UniformRange { lo, hi },
                PriorId::TriangularSymmetric { lo, hi },
            ] {
                for k in 0..=5000u32 {
                    let u = 1.0 - f64::from(k) / 5_000_000.0;
                    let q = quantile(p, u);
                    assert!(q.is_finite(), "q = {q} not finite for ({lo},{hi}) u={u}");
                    assert!(q >= lo, "q = {q} < lo for ({lo},{hi}) u={u}");
                    assert!(q < hi, "q = {q} >= hi for ({lo},{hi}) u={u}");
                }
            }
        }
    }

    #[test]
    fn distinct_purpose_tags_give_independent_prior_draws() {
        // Each prior draws from its OWN coordinate: two purpose_tags expand independently
        // (AC-P0-04 at the quantile layer).
        let p = PriorId::TriangularSymmetric { lo: 0.0, hi: 1.0 };
        let a = quantile(p, draw_unit(addr(1)));
        let b = quantile(p, draw_unit(addr(2)));
        assert!(
            (a - b).abs() > f64::EPSILON,
            "tags 1 and 2 collided: {a} == {b}"
        );
    }
}
