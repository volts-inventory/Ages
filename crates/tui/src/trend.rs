//! The S-1 / S-2 POPULATION TREND ARROW — the N-11(g) SYMMETRIC-DEADBAND rule over a fixed window of
//! mirrored keyframe history.
//!
//! # What this computes (and why it is deterministic — G-7 / D-3)
//!
//! The per-civ population trend arrow (S-1) is a floating-point reduction of feed fields, so it is
//! pinned by the number contract (N-11(g)) to make the Rust live view and any other consumer select the
//! IDENTICAL arrow for the same feed state. The rule, verbatim from N-11(g):
//!
//! * Compare the current civ population against its value `W` keyframes earlier — `W` a render constant
//!   ([`TREND_WINDOW`]).
//! * With a symmetric RELATIVE deadband `±δ` ([`TREND_DEADBAND`]): RISING if the relative change is
//!   `> +δ`, FALLING if `< −δ`, else STEADY.
//! * FEWER than `W` keyframes of history reads STEADY (the forming / late-attach state — a viewer that
//!   attaches mid-run reads "steady" until `W` keyframes have streamed, then converges to the canonical
//!   arrow without affecting the byte-identity re-render of a stored record; scoping note, claim 3).
//!
//! The window is measured in KEYFRAMES (feed order, K-12 / D-4(b)), NEVER wall-clock or display frames,
//! so live and replay pick the same arrow at the same keyframe. This module is PURE and DISPLAY-ONLY
//! (G-7): it reads a slice of mirrored history and returns an enum; it never touches the feed or the
//! world.

/// The trend window `W` (N-11(g)) — the arrow compares the current keyframe's population against the
/// value this many keyframes earlier. A render constant (versioned with the renderer, NOT the kernel).
///
/// Eight keyframes is long enough that a single noisy keyframe cannot by itself flip the arrow, and
/// short enough that a sustained rise/fall registers within a handful of anchors.
pub const TREND_WINDOW: usize = 8;

/// The symmetric relative deadband `δ` (N-11(g)) — a relative population change within `±δ` reads
/// STEADY so leaky-accumulator noise around a flat trend does not flicker the arrow (S-2 idiom). A
/// render constant. `0.05` ⇒ a population must move more than 5% over the window to register a trend.
pub const TREND_DEADBAND: f64 = 0.05;

/// The number of fixed decimals the population is rounded to BEFORE the comparison (N-11(c) / N-11(g)
/// "value rounded to the contract's fixed decimals before the comparison"), so the reduction is
/// byte-stable across builds. Mirrors the `{:.6}` committed-value projection precision.
const TREND_DECIMALS: i32 = 6;

/// The population trend over the [`TREND_WINDOW`] keyframe window (S-1).
///
/// Display-only and deterministic (G-7). [`TrendArrow::glyph`] renders it as a single width-1 arrow
/// glyph safe for the free-flowing sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrendArrow {
    /// The relative change over the window exceeded `+δ` — population is rising.
    Rising,
    /// The relative change over the window was below `−δ` — population is falling.
    Falling,
    /// The relative change was within the `±δ` deadband — population is steady.
    Steady,
    /// Fewer than `W` keyframes of history are available yet — the FORMING / late-attach state
    /// (reads as neutral; see the module docs, scoping note claim 3).
    Forming,
}

impl TrendArrow {
    /// The single width-1 arrow glyph for this trend, safe for the free-flowing sidebar text.
    ///
    /// `Forming` renders as the same neutral `→` as `Steady` (N-11(g): "fewer than `W` keyframes reads
    /// steady") so a late-attached viewer shows a defined neutral arrow, not a placeholder.
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            TrendArrow::Rising => '↑',
            TrendArrow::Falling => '↓',
            TrendArrow::Steady | TrendArrow::Forming => '→',
        }
    }
}

/// Round `x` to [`TREND_DECIMALS`] fixed decimals with round-half-to-even (N-11(c)), so the comparison
/// is byte-stable. Reuses the crate's canonical [`crate::fmt_num::round_half_even`] (the single
/// half-to-even decision) on the scaled value, then unscales — so the trend reduction agrees with every
/// other N-11(c) rounding in the dashboard. A non-finite input collapses to `0.0` (NF-7 — never
/// propagates `NaN`/`inf` into the band selection; `round_half_even` already maps non-finite to `0.0`).
fn round_fixed(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let scale = 10f64.powi(TREND_DECIMALS);
    crate::fmt_num::round_half_even(x * scale) / scale
}

/// Compute the [`TrendArrow`] for a civ given its population history in KEYFRAME order, OLDEST first
/// and the CURRENT keyframe LAST (the natural mirrored-ring order).
///
/// The rule (N-11(g)):
/// * `history.len() <= TREND_WINDOW` ⇒ [`TrendArrow::Forming`] (fewer than `W` keyframes of prior
///   history — there is no value `W` keyframes earlier to compare against);
/// * otherwise compare the LAST value against the value [`TREND_WINDOW`] keyframes earlier
///   (`history[history.len() - 1 - TREND_WINDOW]`) by RELATIVE change against the symmetric deadband
///   [`TREND_DEADBAND`].
///
/// Both endpoints are rounded to the contract's fixed decimals before the comparison ([`round_fixed`]),
/// so the reduction is byte-identical across builds. A non-positive / zero baseline (a civ that did not
/// exist `W` keyframes ago, or whose population was rounded to `0`) reads RISING if it now has any
/// population, else STEADY — the relative-change denominator is undefined at zero, so this is the
/// defined total-function fallback (NF-7, no division by zero).
#[must_use]
pub fn population_trend(history: &[f64]) -> TrendArrow {
    // Need at least one value BEFORE the window plus the window span itself: indices
    // `[len-1-W ..= len-1]`. With `len <= W` there is no `len-1-W` index ⇒ forming.
    if history.len() <= TREND_WINDOW {
        return TrendArrow::Forming;
    }
    let len = history.len();
    // `len > TREND_WINDOW` guarantees `len - 1 - TREND_WINDOW` does not underflow.
    let current = round_fixed(history[len - 1]);
    let earlier = round_fixed(history[len - 1 - TREND_WINDOW]);

    if earlier <= 0.0 {
        // No defined relative baseline. Treat the appearance of population as rising, else steady.
        return if current > 0.0 {
            TrendArrow::Rising
        } else {
            TrendArrow::Steady
        };
    }
    let relative_change = (current - earlier) / earlier;
    if relative_change > TREND_DEADBAND {
        TrendArrow::Rising
    } else if relative_change < -TREND_DEADBAND {
        TrendArrow::Falling
    } else {
        TrendArrow::Steady
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn fewer_than_w_keyframes_reads_forming_neutral() {
        // With <= W keyframes of history there is no value W keyframes earlier — forming/neutral.
        for n in 0..=TREND_WINDOW {
            let history = vec![100.0; n];
            assert_eq!(population_trend(&history), TrendArrow::Forming, "n={n}");
            assert_eq!(population_trend(&history).glyph(), '→');
        }
    }

    #[test]
    fn rising_past_deadband_reads_up() {
        // Earliest value 100, current value well above 100*(1+δ) -> Rising.
        let mut history = vec![100.0; TREND_WINDOW];
        history.push(100.0 * (1.0 + TREND_DEADBAND) + 10.0);
        assert_eq!(population_trend(&history), TrendArrow::Rising);
        assert_eq!(population_trend(&history).glyph(), '↑');
    }

    #[test]
    fn falling_past_deadband_reads_down() {
        let mut history = vec![100.0; TREND_WINDOW];
        history.push(100.0 * (1.0 - TREND_DEADBAND) - 10.0);
        assert_eq!(population_trend(&history), TrendArrow::Falling);
        assert_eq!(population_trend(&history).glyph(), '↓');
    }

    #[test]
    fn within_deadband_reads_steady() {
        // A move strictly inside ±δ does not flicker the arrow (S-2).
        let mut history = vec![100.0; TREND_WINDOW];
        history.push(100.0 * (1.0 + TREND_DEADBAND / 2.0));
        assert_eq!(population_trend(&history), TrendArrow::Steady);
        assert_eq!(population_trend(&history).glyph(), '→');
    }

    #[test]
    fn zero_baseline_then_population_reads_rising() {
        // A civ that did not exist W keyframes ago (population 0) but now does -> rising, no div-by-zero.
        let mut history = vec![0.0; TREND_WINDOW];
        history.push(500.0);
        assert_eq!(population_trend(&history), TrendArrow::Rising);
    }

    #[test]
    fn zero_baseline_and_zero_now_reads_steady() {
        let history = vec![0.0; TREND_WINDOW + 1];
        assert_eq!(population_trend(&history), TrendArrow::Steady);
    }

    #[test]
    fn rounding_is_deterministic_at_the_boundary() {
        // Two histories whose difference is below the fixed-decimal precision round to the same value.
        let mut a = vec![1.0; TREND_WINDOW];
        a.push(1.000_000_4); // rounds to 1.000000 at 6 decimals -> steady
        assert_eq!(population_trend(&a), TrendArrow::Steady);
    }
}
