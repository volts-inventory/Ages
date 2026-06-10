//! Shared tellings-internal float formatting (M7-TELLINGS-FMT-CONSOLIDATE, W0 critic MINOR).
//!
//! `history.rs`, `prose.rs`, and `live.rs` each carried a near-duplicate `fmt_f64`/`fmt_planet_card_f64`
//! with DIVERGENT negative-zero normalization: the history/prose form string-compares the rendered
//! `"-0.000000"` (so it ALSO catches a sub-ulp negative that ROUNDS to zero), while the live form
//! normalized only an exact `x == 0.0` (which MISSES a sub-ulp negative — it would render `"-0.000000"`).
//! For the committed values the renderers see today these never diverge, but it was a latent re-render
//! BYTE-IDENTITY hazard (a committed sub-ulp negative would render differently across the three tellings).
//! This module hoists ONE shared, robust definition so every tellings renders a value byte-identically.

/// Format an `f64` to the tellings' fixed `{:.6}` projection with a STABLE sign on zero.
///
/// - non-finite: `NaN` / `+inf` / `-inf` (committed values are always finite — this is the total-fn
///   fallback, NF-7);
/// - finite: `format!("{x:.6}")`, then the rendered negative-zero `"-0.000000"` (reachable from a
///   committed `-0.0` OR a sub-ulp negative that rounds to zero) is normalized to `"0.000000"` so the
///   projection is byte-stable regardless of the committed sign bit.
pub(crate) fn fmt_f64(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_string()
    } else if x.is_infinite() {
        if x > 0.0 {
            "+inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        let s = format!("{x:.6}");
        if s == "-0.000000" {
            "0.000000".to_string()
        } else {
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fmt_f64;

    #[test]
    fn negative_zero_and_sub_ulp_negative_normalize_to_positive() {
        // The byte-identity hazard the consolidation closes: BOTH an exact -0.0 AND a sub-ulp negative
        // that rounds to "-0.000000" must render the positive form (the old live `x == 0.0` form missed
        // the latter).
        assert_eq!(fmt_f64(-0.0), "0.000000");
        assert_eq!(fmt_f64(-1.0e-12), "0.000000");
        assert_eq!(fmt_f64(0.0), "0.000000");
    }

    #[test]
    fn finite_values_and_non_finite_fallback() {
        assert_eq!(fmt_f64(1.5), "1.500000");
        assert_eq!(fmt_f64(-2.25), "-2.250000");
        assert_eq!(fmt_f64(f64::NAN), "NaN");
        assert_eq!(fmt_f64(f64::INFINITY), "+inf");
        assert_eq!(fmt_f64(f64::NEG_INFINITY), "-inf");
    }
}
