//! Per-world TIME derivation (M75-ORBITAL-TIME) — express deep-time and civ founding/lifespans in a
//! planet's OWN cycles (orbits / local years and rotations / days).
//!
//! # The honest mapping (display-only, no kernel change)
//!
//! The simulation ALREADY commits, per world, an `orbital_period` (the planet's YEAR) and a
//! `day_length` (its ROTATION/day) — the planet-card framing scalars (DECISIONS D-056/D-062, feed
//! v3) — and the record ALREADY carries the final committed `macro_tick`. This module is a PURE,
//! DETERMINISTIC re-render derivation over THOSE already-stored values: it adds NO render field and
//! bumps NO `feed_schema_version` (the display-layer path, M75-ORBITAL-TIME).
//!
//! The mapping uses the NOMINAL macro time-base: elapsed time `= macro_tick * DT_MACRO_BASE`
//! (`DT_MACRO_BASE == 1.0`, `ages_schedule::plan`), and then
//!
//! * `orbits_elapsed = elapsed_time / orbital_period`
//! * `days_elapsed   = elapsed_time / day_length`
//!
//! both measured in the SAME arbitrary time-units as the planet-card scalars themselves (so the
//! numbers are INTERNALLY consistent — a faster-orbiting world genuinely has MORE years in the same
//! deep-time).
//!
//! # HONESTY (D-001): this is an APPROXIMATE display quantity, NOT a precise kernel fact
//!
//! The adaptive scheduler may SHRINK the macro step below `DT_MACRO_BASE` to satisfy a stability
//! ceiling (`shrink_dt`, `ages_schedule::plan`), so the true elapsed time is `<= macro_tick *
//! DT_MACRO_BASE`. This derivation deliberately uses the NOMINAL base `dt` — it is the cleanest
//! honest mapping the stored record supports (the per-tick realized `dt` is not in the re-render
//! feed), and it is an UPPER bound on the real elapsed time. Every surfaced number is therefore
//! LABELLED as approximate (`~`) and "nominal-dt" — never presented as an exact orbit count. Making
//! the numbers physically PREDICTIVE (a calibrated stellar/orbital time) is the separate, deferred
//! "Level 2" effort (M7.5-PLAN, out of scope here).

/// The nominal macro time-base — MIRRORS `ages_schedule::plan::DT_MACRO_BASE` (`1.0`). Kept as a
/// local const so this LEAF view crate does not take a scheduler dependency (the §7 DAG firewall —
/// tellings depends DOWN only on `ages-world` / `ages-constants`); the value is a frozen constant.
pub(crate) const DT_MACRO_BASE_NOMINAL: f64 = 1.0;

/// Orbits (local YEARS) elapsed at `macro_tick`, given this world's `orbital_period`.
///
/// `orbits = (macro_tick * DT_MACRO_BASE_NOMINAL) / orbital_period`. PURE / total (NF-7): a
/// non-positive or non-finite `orbital_period` (never committed for a modeled world, `> 0`) yields
/// `0.0` rather than an `inf`/`NaN`. APPROXIMATE — see the module docs (nominal-dt upper bound).
#[must_use]
pub(crate) fn orbits_elapsed(macro_tick: u64, orbital_period: f64) -> f64 {
    if !orbital_period.is_finite() || orbital_period <= 0.0 {
        return 0.0;
    }
    elapsed_time(macro_tick) / orbital_period
}

/// The nominal elapsed time at `macro_tick` (`macro_tick * DT_MACRO_BASE_NOMINAL`).
///
/// The `u64 -> f64` widening is exact for any realistic deep-time tick count (`< 2^52`); a tick
/// count beyond `f64`'s 52-bit mantissa would lose precision, but that is far past any run length and
/// this is a coarse DISPLAY framing quantity (rounded to two decimals downstream) — the lossy-cast
/// lint is allowed at this single site with that justification.
#[allow(clippy::cast_precision_loss)]
fn elapsed_time(macro_tick: u64) -> f64 {
    macro_tick as f64 * DT_MACRO_BASE_NOMINAL
}

/// Days (local ROTATIONS) elapsed at `macro_tick`, given this world's `day_length`.
///
/// `days = (macro_tick * DT_MACRO_BASE_NOMINAL) / day_length`. PURE / total (NF-7): a non-positive
/// or non-finite `day_length` (never committed for a modeled world, `> 0`) yields `0.0`.
/// APPROXIMATE — see the module docs (nominal-dt upper bound).
#[must_use]
pub(crate) fn days_elapsed(macro_tick: u64, day_length: f64) -> f64 {
    if !day_length.is_finite() || day_length <= 0.0 {
        return 0.0;
    }
    elapsed_time(macro_tick) / day_length
}

/// Format a derived orbit/day count READABLY (two decimals) with a stable sign on zero.
///
/// The orbit/day counts are coarse framing quantities (not the `{:.6}` committed-value projection),
/// so they render at two decimals — but still through a deterministic fixed-precision format so the
/// re-render is byte-identical (NF-1). The rendered negative-zero is normalized to the positive form.
#[must_use]
pub(crate) fn fmt_count(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_string()
    } else if x.is_infinite() {
        if x > 0.0 {
            "+inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        let s = format!("{x:.2}");
        if s == "-0.00" {
            "0.00".to_string()
        } else {
            s
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{days_elapsed, fmt_count, orbits_elapsed};

    #[test]
    fn orbits_and_days_at_known_tick() {
        // 730 ticks of a year-365 / day-24 world → exactly 2 orbits, ~30.42 days.
        assert!((orbits_elapsed(730, 365.0) - 2.0).abs() < 1e-12);
        assert!((days_elapsed(730, 24.0) - (730.0 / 24.0)).abs() < 1e-12);
    }

    #[test]
    fn per_world_a_faster_orbit_has_more_years() {
        // SAME deep-time (1000 ticks), a faster-orbiting world (period 100) accrues MORE orbits than
        // a baseline world (period 365) — the per-world consistency M75-ORBITAL-TIME requires.
        let fast = orbits_elapsed(1000, 100.0);
        let baseline = orbits_elapsed(1000, 365.0);
        assert!(fast > baseline);
        assert!((fast - 10.0).abs() < 1e-12);
        assert!((baseline - (1000.0 / 365.0)).abs() < 1e-12);
    }

    #[test]
    fn nonpositive_or_nonfinite_period_is_total_zero() {
        // Never committed for a modeled world (`> 0`), but the total-fn fallback (NF-7) avoids inf/NaN.
        // Compared bit-exactly (avoids the float_cmp lint and proves an exact `0.0`, not a near-zero).
        assert_eq!(orbits_elapsed(100, 0.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(orbits_elapsed(100, -5.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(orbits_elapsed(100, f64::NAN).to_bits(), 0.0_f64.to_bits());
        assert_eq!(days_elapsed(100, 0.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            days_elapsed(100, f64::INFINITY).to_bits(),
            0.0_f64.to_bits()
        );
    }

    #[test]
    fn zero_tick_is_zero_orbits() {
        assert_eq!(orbits_elapsed(0, 365.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(days_elapsed(0, 24.0).to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn fmt_count_rounds_and_stabilizes_zero_sign() {
        assert_eq!(fmt_count(2.0), "2.00");
        assert_eq!(fmt_count(30.416_666), "30.42");
        assert_eq!(fmt_count(-0.0), "0.00");
        assert_eq!(fmt_count(-1.0e-12), "0.00");
        assert_eq!(fmt_count(f64::NAN), "NaN");
        assert_eq!(fmt_count(f64::INFINITY), "+inf");
    }
}
