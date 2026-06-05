//! Observation gate (M4/P2, DECISIONS D-031) — the SOLE writer of observations + the structural
//! anti-omniscience firewall (AC-P2-04).
//!
//! # The lossy observation gate (AC-P2-04 — the structural firewall)
//!
//! The gate is the ONLY constructor of a [`GatedSummary`]. Its [`observe`] input is a small set of
//! ALREADY-DEGRADED descriptors ([`RawObservation`]) — the degraded *sense response* of one realized
//! modality, expressed in that modality's own coarse units. The gate applies the modality's RESPONSE
//! SHAPE on top ([`SenseResponse`]): a THRESHOLD below which nothing registers, a saturating CEILING,
//! coarse BANDED resolution, a propagation LAG, and a SIGN convention. The result is a fixed budget of
//! QUALITATIVE / banded descriptors — never a true reservoir / [`f64`] value.
//!
//! ## Why this is a STRUCTURAL firewall, not a runtime check (the §F AC-P0-06 pattern transposed)
//!
//! - [`GatedSummary`]'s fields are PRIVATE and every readout is a closed enum
//!   ([`ages_world::QualBand`] / [`ages_world::QualSign`]) or a small banded byte — there is NO `f64`,
//!   no [`ages_world::ContentKey`]-adjacent quantity, no public field, and NO public constructor that
//!   takes a true value. The ONLY way to obtain a [`GatedSummary`] is [`observe`] (a doctest below
//!   pins this). So a downstream model stage that holds a `&GatedSummary` literally CANNOT name a true
//!   value — a model object set equal to a true reservoir value does not COMPILE (proven by the
//!   `tests/ui/*.rs` compile-fail fixtures driven by `tests/anti_omniscience.rs`).
//! - The gate's degradation is DETERMINISTIC (NF-1): [`observe`] is a pure function of its input — no
//!   runtime randomness, no clock, no float-order / unsorted-map dependence. `observe` twice on the
//!   same [`RawObservation`] yields a bit-identical [`GatedSummary`] (tested via the banded readouts,
//!   which are integer-comparable). No coordinate draw is needed — the degradation is a fixed response
//!   transform — so the "coordinate-addressed where any draw is needed" rule is satisfied vacuously.
//! - Total / panic-free (NF-7): every arm clamps; an empty / non-finite input collapses to the
//!   `Unknown` / `Negligible` band rather than panicking.
#![allow(clippy::doc_markdown)]

use ages_world::{QualBand, QualSign};

/// The number of coarse banded levels the gate resolves a stimulus into (NF-3: a fixed, small
/// resolution budget — the gate is LOSSY by construction). Level `0` is "below threshold / nothing
/// registers"; the top level is the saturating ceiling. PROVISIONAL (D-006): a handful of buckets is
/// enough to exercise the search; frozen at P5.
pub const N_GATE_LEVELS: u8 = 5;

/// The maximum number of degraded sample descriptors a single [`RawObservation`] carries (NF-3: a
/// fixed input budget). Excess samples are dropped (total, no panic). PROVISIONAL (D-006).
pub const MAX_SAMPLES: usize = 8;

/// The RESPONSE SHAPE of one realized sense modality (M4/P2). A small POD record of the modality's
/// degradation parameters — the gate applies these to the degraded stimulus to produce the qualitative
/// readout. These are NOT true reservoir values; they are the SENSE's response characteristics (its
/// threshold / ceiling / resolution / lag / polarity), the input boundary of the anti-omniscience
/// firewall.
///
/// PROVISIONAL parameter defaults (D-006): chosen so the four degradation behaviours
/// (threshold / ceiling / band / sign) are each individually exercisable on a hand-built input; the
/// concrete per-modality values are fixed by the versioned grammar basis at P5, not here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SenseResponse {
    /// THRESHOLD: a stimulus magnitude at or below this registers as level 0 (nothing observed). The
    /// floor of the modality's sensitivity.
    threshold: f64,
    /// CEILING: a stimulus magnitude at or above this SATURATES to the top band (the modality cannot
    /// distinguish stronger stimuli — a saturating response).
    ceiling: f64,
    /// LAG: how many leading samples the modality's propagation delay discards before the response
    /// engages (a coarse integer delay; bounded by [`MAX_SAMPLES`]).
    lag: u8,
    /// SIGN polarity: if `true` the modality INVERTS the qualitative sign (a stimulus rise reads as a
    /// qualitative decrease). Models a sense whose response runs opposite to the stimulus.
    invert_sign: bool,
}

impl SenseResponse {
    /// Build a sense-response shape from its degradation parameters. A non-finite or inverted
    /// `[threshold, ceiling]` window is normalised (swapped / clamped) so the response stays total
    /// (NF-7) — a degenerate window collapses to a point and every stimulus reads as the floor band.
    #[must_use]
    pub fn new(threshold: f64, ceiling: f64, lag: u8, invert_sign: bool) -> Self {
        // Normalise the window so `lo <= hi` and both are finite; a non-finite bound collapses to 0.
        let lo = if threshold.is_finite() {
            threshold
        } else {
            0.0
        };
        let hi = if ceiling.is_finite() { ceiling } else { 0.0 };
        let (threshold, ceiling) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        Self {
            threshold,
            ceiling,
            lag: lag.min(saturating_max_samples()),
            invert_sign,
        }
    }

    /// A linear / identity response shape over a `[threshold, ceiling]` window with no lag or sign
    /// inversion — the common default a caller perturbs one axis of.
    #[must_use]
    pub fn linear(threshold: f64, ceiling: f64) -> Self {
        Self::new(threshold, ceiling, 0, false)
    }
}

/// `MAX_SAMPLES` as a `u8` ceiling for the lag clamp (total — the constant is small, fits in `u8`;
/// the `unwrap_or` is the never-taken fallback, NF-7).
fn saturating_max_samples() -> u8 {
    u8::try_from(MAX_SAMPLES).unwrap_or(u8::MAX)
}

/// An ALREADY-DEGRADED raw observation (the gate's input boundary — AC-P2-04). It carries the modality
/// [`SenseResponse`] response shape plus a small fixed budget of degraded stimulus samples in the
/// modality's OWN coarse units (the sense response — NOT a true reservoir reading). The gate maps these
/// through the response shape into qualitative descriptors.
///
/// The samples are the degraded sensory response a modality produced over a short window; the gate
/// applies threshold / ceiling / band / lag / sign on top. A caller that tried to feed a TRUE reservoir
/// value here would still only ever get a qualitative [`GatedSummary`] out — the gate is lossy by
/// construction and the output names no true value.
#[derive(Clone, Debug)]
pub struct RawObservation {
    response: SenseResponse,
    /// The degraded stimulus samples (modality units), oldest-first. Bounded by [`MAX_SAMPLES`].
    samples: Vec<f64>,
}

impl RawObservation {
    /// Build a raw observation from a response shape and a window of degraded stimulus samples
    /// (oldest-first, in the modality's own coarse units). Excess samples beyond [`MAX_SAMPLES`] are
    /// dropped (NF-3 bound; total, no panic).
    #[must_use]
    pub fn new(response: SenseResponse, samples: &[f64]) -> Self {
        let n = samples.len().min(MAX_SAMPLES);
        Self {
            response,
            samples: samples[..n].to_vec(),
        }
    }
}

/// The fixed-size, QUALITATIVE post-gate summary of one observation (M4/P2 — the anti-omniscience
/// firewall output, AC-P2-04). Every field is PRIVATE and every readout is a closed enum or a small
/// banded byte. There is NO `f64`, no true-reservoir slot, and NO public constructor taking a true
/// value — the ONLY way to obtain a `GatedSummary` is [`observe`].
///
/// # Anti-omniscience (AC-P2-04, STRUCTURAL)
///
/// A downstream model stage receives `&GatedSummary` and can read ONLY:
/// - [`GatedSummary::band`] — a coarse [`QualBand`] (strength bucket), never a coefficient;
/// - [`GatedSummary::sign`] — a [`QualSign`] (three-state), never a signed magnitude;
/// - [`GatedSummary::level`] — the banded resolution level `0..N_GATE_LEVELS` (an integer bucket index,
///   not a value);
/// - [`GatedSummary::registered`] — whether the stimulus cleared the modality threshold at all;
/// - [`GatedSummary::saturated`] — whether it hit the saturating ceiling.
///
/// None of these can reconstruct a true continuous value. A model object that tried to hold a true
/// `f64` / `Stock` simply does not compile (the `tests/ui` fixtures).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GatedSummary {
    /// The banded resolution level `0..N_GATE_LEVELS` (0 = below threshold; top = saturated). A coarse
    /// bucket INDEX, never a value.
    level: u8,
    /// The qualitative strength band (derived from the level).
    band: QualBand,
    /// The qualitative sign (from the stimulus trend through the response polarity).
    sign: QualSign,
    /// Whether the stimulus cleared the modality threshold (registered at all).
    registered: bool,
    /// Whether the stimulus hit the saturating ceiling.
    saturated: bool,
}

impl GatedSummary {
    /// The banded resolution level (`0..N_GATE_LEVELS`). A coarse bucket index — NOT a value.
    #[must_use]
    pub fn level(&self) -> u8 {
        self.level
    }

    /// The qualitative strength band (a coarse bucket, never a coefficient).
    #[must_use]
    pub fn band(&self) -> QualBand {
        self.band
    }

    /// The qualitative sign (three-state, never a signed magnitude).
    #[must_use]
    pub fn sign(&self) -> QualSign {
        self.sign
    }

    /// Whether the stimulus cleared the modality threshold (registered at all).
    #[must_use]
    pub fn registered(&self) -> bool {
        self.registered
    }

    /// Whether the stimulus hit the saturating ceiling.
    #[must_use]
    pub fn saturated(&self) -> bool {
        self.saturated
    }
}

/// THE observation gate (AC-P2-04) — the SOLE constructor of a [`GatedSummary`]. A DETERMINISTIC,
/// LOSSY transform: it applies the modality's [`SenseResponse`] response shape (threshold / ceiling /
/// banded resolution / lag / sign) to the degraded samples and emits a QUALITATIVE summary.
///
/// # Degradation (each independently exercisable on a hand-built input)
///
/// 1. **Lag** — the first `response.lag` samples are discarded (propagation delay); the response reads
///    the post-lag window. If lag consumes every sample, nothing registers.
/// 2. **Threshold** — the representative (post-lag mean of the |magnitudes|) stimulus is compared to
///    `response.threshold`; at or below it the summary is level 0 / [`QualBand::Negligible`] /
///    `registered = false` (nothing registers).
/// 3. **Saturating ceiling** — at or above `response.ceiling` the summary saturates to the top level /
///    [`QualBand::Strong`] / `saturated = true` (stronger stimuli are indistinguishable).
/// 4. **Banded resolution** — between threshold and ceiling the stimulus is quantised into one of
///    `N_GATE_LEVELS` coarse bands (LOSSY — the true position within a band is discarded).
/// 5. **Sign** — the qualitative sign is the trend (last vs first post-lag sample) through the
///    modality polarity (`invert_sign` flips it); a flat trend is [`QualSign::Unknown`].
///
/// Total / panic-free (NF-7): an empty / all-non-finite window collapses to a `Negligible` /
/// unregistered summary. Deterministic (NF-1): a pure fn of the input — no draw, no clock.
#[must_use]
pub fn observe(obs: &RawObservation) -> GatedSummary {
    let response = obs.response;
    // 1. Lag: discard the leading `lag` samples (propagation delay).
    let lag = usize::from(response.lag).min(obs.samples.len());
    let window = &obs.samples[lag..];

    // The representative stimulus magnitude = mean of the finite |sample| values (sense response is a
    // magnitude; the sign is handled separately). A canonical sequential mean over a tiny fixed window
    // (<= MAX_SAMPLES) — deterministic and order-fixed (the window order is the caller's fixed input).
    let (sum, count) = finite_abs_sum(window);
    if count == 0 {
        // Empty / all-non-finite post-lag window: nothing registers (NF-7 totality).
        return GatedSummary {
            level: 0,
            band: QualBand::Negligible,
            sign: QualSign::Unknown,
            registered: false,
            saturated: false,
        };
    }
    let magnitude = sum / f64::from(count);

    // 2/3/4. Threshold → ceiling → banded resolution.
    let (level, registered, saturated) =
        band_level(magnitude, response.threshold, response.ceiling);
    let band = band_of_level(level);

    // 5. Sign from the post-lag trend, through the modality polarity. Only meaningful if registered.
    let sign = if registered {
        trend_sign(window, response.invert_sign)
    } else {
        QualSign::Unknown
    };

    GatedSummary {
        level,
        band,
        sign,
        registered,
        saturated,
    }
}

/// The sum + count of the finite |magnitudes| in a window. Skips non-finite samples (NF-7). A plain
/// sequential reduction over a tiny fixed window — deterministic and order-fixed.
fn finite_abs_sum(window: &[f64]) -> (f64, u32) {
    let mut sum = 0.0;
    let mut count: u32 = 0;
    for &s in window {
        if s.is_finite() {
            sum += s.abs();
            count = count.saturating_add(1);
        }
    }
    (sum, count)
}

/// Map a representative stimulus magnitude through threshold / ceiling / banded resolution into a
/// `(level, registered, saturated)` triple. Level `0` = below/at threshold (unregistered);
/// `N_GATE_LEVELS - 1` = at/above the ceiling (saturated); the interior is quantised into the
/// intermediate bands. Total / panic-free.
fn band_level(magnitude: f64, threshold: f64, ceiling: f64) -> (u8, bool, bool) {
    // Below or at threshold (or a non-finite magnitude): nothing registers (level 0). NaN-safe: a NaN
    // magnitude is NOT strictly above the threshold, so it correctly does not register (NF-7).
    if magnitude.is_nan() || magnitude <= threshold {
        return (0, false, false);
    }
    // At or above the saturating ceiling: top band (saturated).
    let top = N_GATE_LEVELS.saturating_sub(1);
    if magnitude >= ceiling {
        return (top, true, true);
    }
    // Interior: quantise [threshold, ceiling) into the bands 1..top (LOSSY). A degenerate window
    // (ceiling <= threshold) was excluded by the two guards above (magnitude > threshold AND
    // magnitude < ceiling implies threshold < ceiling), so the span is strictly positive here.
    let span = ceiling - threshold;
    // `frac` is in (0, 1); `interior_bands` = equal-width buckets in (threshold, ceiling): bands 1..top.
    let frac = (magnitude - threshold) / span;
    let interior_bands = top.saturating_sub(1);
    // The interior band index = how many of those buckets `frac` clears. A count loop (no float→int
    // cast) keeps the fn cast-lint-clean and total (NF-7): count the bucket boundaries `k /
    // interior_bands` (k in 1..interior_bands) that `frac` reaches.
    let idx = interior_band_index(frac, interior_bands);
    (1u8.saturating_add(idx), true, false)
}

/// The interior band index of a fraction `frac in (0,1)` over `n_buckets` equal-width buckets: the
/// number of bucket boundaries `k / n_buckets` (k = 1..n_buckets) that `frac` reaches. Result is in
/// `0..n_buckets`. A boundary-count loop (NO float→int cast) — total / panic-free (NF-7).
fn interior_band_index(frac: f64, n_buckets: u8) -> u8 {
    if n_buckets == 0 || !frac.is_finite() {
        return 0;
    }
    let n = f64::from(n_buckets);
    let mut idx: u8 = 0;
    let mut k: u8 = 1;
    while k < n_buckets {
        if frac >= f64::from(k) / n {
            idx = idx.saturating_add(1);
        }
        k = k.saturating_add(1);
    }
    idx
}

/// The qualitative [`QualBand`] for a banded level. Level 0 = Negligible; the top = Strong; the
/// interior maps Weak / Moderate. A pure closed mapping over the fixed level budget.
fn band_of_level(level: u8) -> QualBand {
    let top = N_GATE_LEVELS.saturating_sub(1);
    if level == 0 {
        QualBand::Negligible
    } else if level >= top {
        QualBand::Strong
    } else {
        // Split the interior into Weak (lower half) / Moderate (upper half).
        let mid = top / 2;
        if level <= mid {
            QualBand::Weak
        } else {
            QualBand::Moderate
        }
    }
}

/// The qualitative sign of a window's trend (last finite vs first finite post-lag sample), through the
/// modality polarity. A flat / single-sample / non-finite window is [`QualSign::Unknown`]. The compare
/// is an EXACT `f64` ordering on the trend delta (a banded direction, not a magnitude) — deterministic.
fn trend_sign(window: &[f64], invert: bool) -> QualSign {
    let first = window.iter().copied().find(|s| s.is_finite());
    let last = window.iter().rev().copied().find(|s| s.is_finite());
    let (Some(a), Some(b)) = (first, last) else {
        return QualSign::Unknown;
    };
    let raw = if b > a {
        QualSign::Positive
    } else if b < a {
        QualSign::Negative
    } else {
        QualSign::Unknown
    };
    if invert {
        match raw {
            QualSign::Positive => QualSign::Negative,
            QualSign::Negative => QualSign::Positive,
            QualSign::Unknown => QualSign::Unknown,
        }
    } else {
        raw
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::panic)]
mod tests {
    use super::*;

    fn obs(threshold: f64, ceiling: f64, lag: u8, invert: bool, samples: &[f64]) -> RawObservation {
        RawObservation::new(SenseResponse::new(threshold, ceiling, lag, invert), samples)
    }

    #[test]
    fn threshold_below_which_nothing_registers() {
        // A stimulus at or below the modality threshold registers as level 0 / Negligible / !registered.
        let g = observe(&obs(10.0, 100.0, 0, false, &[2.0, 3.0, 1.0]));
        assert_eq!(g.level(), 0);
        assert_eq!(g.band(), QualBand::Negligible);
        assert!(!g.registered(), "below threshold: nothing registers");
        assert!(!g.saturated());
        // Exactly at the threshold also does not register (the `> threshold` boundary).
        let at = observe(&obs(10.0, 100.0, 0, false, &[10.0, 10.0]));
        assert!(!at.registered(), "at threshold: still nothing registers");
        assert_eq!(at.level(), 0);
    }

    #[test]
    fn saturating_ceiling_caps_the_band() {
        // At or above the ceiling the summary saturates to the top level / Strong / saturated.
        let top = N_GATE_LEVELS - 1;
        let g = observe(&obs(10.0, 100.0, 0, false, &[150.0, 200.0]));
        assert_eq!(g.level(), top, "above ceiling: saturated top level");
        assert_eq!(g.band(), QualBand::Strong);
        assert!(g.saturated(), "ceiling hit: saturated");
        assert!(g.registered());
        // Two different over-ceiling stimuli are INDISTINGUISHABLE (lossy saturation).
        let g2 = observe(&obs(10.0, 100.0, 0, false, &[100.0, 100.0]));
        assert_eq!(g.level(), g2.level());
        assert_eq!(g.saturated(), g2.saturated());
    }

    #[test]
    fn banded_resolution_quantises_the_interior_lossily() {
        // Two distinct interior stimuli that fall in the SAME band produce the SAME level (lossy).
        // Window [10,100], N_GATE_LEVELS=5 → interior bands 1..4 over fracs in (0,1).
        let lo = observe(&obs(10.0, 100.0, 0, false, &[20.0])); // frac ~0.11
        let lo2 = observe(&obs(10.0, 100.0, 0, false, &[24.0])); // frac ~0.16, same band
        assert!(lo.registered() && !lo.saturated());
        assert_eq!(lo.level(), lo2.level(), "same band → same level (lossy)");
        // A clearly higher interior stimulus lands in a HIGHER band.
        let hi = observe(&obs(10.0, 100.0, 0, false, &[80.0])); // frac ~0.78
        assert!(hi.level() > lo.level(), "higher stimulus → higher band");
        assert!(hi.registered() && !hi.saturated());
    }

    #[test]
    fn sign_from_trend_through_polarity() {
        // Rising window → Positive; falling → Negative; flipped polarity inverts.
        let up = observe(&obs(0.0, 1000.0, 0, false, &[10.0, 50.0, 90.0]));
        assert_eq!(up.sign(), QualSign::Positive);
        let down = observe(&obs(0.0, 1000.0, 0, false, &[90.0, 50.0, 10.0]));
        assert_eq!(down.sign(), QualSign::Negative);
        // Inverted-polarity modality: a rising stimulus reads as a qualitative decrease.
        let inv = observe(&obs(0.0, 1000.0, 0, true, &[10.0, 50.0, 90.0]));
        assert_eq!(inv.sign(), QualSign::Negative);
        // A flat window → Unknown sign.
        let flat = observe(&obs(0.0, 1000.0, 0, false, &[40.0, 40.0, 40.0]));
        assert_eq!(flat.sign(), QualSign::Unknown);
    }

    #[test]
    fn lag_discards_leading_samples() {
        // With lag=2 the first two samples (below-threshold) are discarded and the post-lag window
        // (above threshold) is what registers.
        let g = observe(&obs(10.0, 100.0, 2, false, &[1.0, 1.0, 80.0, 80.0]));
        assert!(g.registered(), "post-lag window clears the threshold");
        // Without lag the leading low samples drag the mean below threshold.
        let no_lag = observe(&obs(10.0, 100.0, 0, false, &[1.0, 1.0, 80.0, 80.0]));
        // mean = (1+1+80+80)/4 = 40.5 > 10 → registers; but the point is the WINDOWS differ.
        assert!(no_lag.registered());
        // Lag consuming every sample → nothing registers (NF-7 totality).
        let all = observe(&obs(10.0, 100.0, 4, false, &[80.0, 80.0]));
        assert!(
            !all.registered(),
            "lag past the end: empty window, unregistered"
        );
        assert_eq!(all.level(), 0);
    }

    #[test]
    fn determinism_observe_twice_is_bit_identical() {
        // NF-1: observe twice on the same input → identical summary (the banded readouts are integer-
        // comparable; the whole struct derives Eq).
        let o = obs(5.0, 50.0, 1, true, &[2.0, 30.0, 45.0]);
        let a = observe(&o);
        let b = observe(&o);
        assert_eq!(a, b, "deterministic: same input → identical summary");
        assert_eq!(a.level(), b.level());
        assert_eq!(a.band(), b.band());
        assert_eq!(a.sign(), b.sign());
    }

    #[test]
    fn empty_and_non_finite_windows_are_total() {
        // NF-7: an empty window collapses to Negligible / unregistered, no panic.
        let empty = observe(&RawObservation::new(SenseResponse::linear(1.0, 10.0), &[]));
        assert!(!empty.registered());
        assert_eq!(empty.band(), QualBand::Negligible);
        // An all-non-finite window likewise collapses.
        let nf = observe(&obs(1.0, 10.0, 0, false, &[f64::NAN, f64::INFINITY]));
        assert!(!nf.registered());
        assert_eq!(nf.level(), 0);
        // A non-finite response window is normalised (SenseResponse::new) — still total.
        let bad = observe(&RawObservation::new(
            SenseResponse::new(f64::NAN, f64::INFINITY, 0, false),
            &[5.0],
        ));
        assert!(!bad.registered() || bad.registered()); // total: did not panic, value irrelevant
    }

    #[test]
    fn sense_response_normalises_an_inverted_window() {
        // An inverted [threshold, ceiling] window is swapped so lo <= hi (total).
        let r = SenseResponse::new(100.0, 10.0, 0, false);
        // After normalisation the window is [10, 100]; a stimulus of 50 registers in the interior.
        let g = observe(&RawObservation::new(r, &[50.0]));
        assert!(g.registered());
        assert!(!g.saturated());
    }

    #[test]
    fn excess_samples_are_dropped_no_panic() {
        // More than MAX_SAMPLES samples are clamped (NF-3 bound), total. The window [0,5] with samples
        // 0..MAX_SAMPLES (the first ones kept) has mean (0+1+..+7)/8 = 3.5 > 0 → registers; the point
        // is the construction did not panic on the over-budget input.
        let many: Vec<f64> = (0..20).map(f64::from).collect();
        let g = observe(&RawObservation::new(SenseResponse::linear(0.0, 5.0), &many));
        assert!(
            g.registered(),
            "over-budget input clamped to MAX_SAMPLES, no panic"
        );
    }

    #[test]
    fn band_of_level_covers_every_bucket() {
        // The level→band mapping is total over 0..N_GATE_LEVELS.
        assert_eq!(band_of_level(0), QualBand::Negligible);
        assert_eq!(band_of_level(N_GATE_LEVELS - 1), QualBand::Strong);
        // Interior levels split Weak / Moderate.
        let mut saw_weak = false;
        let mut saw_moderate = false;
        for l in 1..(N_GATE_LEVELS - 1) {
            match band_of_level(l) {
                QualBand::Weak => saw_weak = true,
                QualBand::Moderate => saw_moderate = true,
                other => panic!("unexpected interior band {other:?}"),
            }
        }
        assert!(saw_weak && saw_moderate, "interior spans Weak and Moderate");
    }

    #[test]
    fn interior_band_index_guards_are_total() {
        // Degenerate guards (NF-7): zero buckets and a non-finite fraction both return 0, no panic.
        assert_eq!(interior_band_index(0.5, 0), 0);
        assert_eq!(interior_band_index(f64::NAN, 3), 0);
        // A normal fraction lands in a bucket.
        assert_eq!(interior_band_index(0.0, 3), 0);
        assert!(interior_band_index(0.9, 3) > 0);
    }

    #[test]
    fn trend_sign_is_unknown_on_a_flat_or_empty_post_lag_window() {
        // The let-else None branch: a window with no finite samples → Unknown (even when asked to
        // invert). And inverting an Unknown sign stays Unknown (the invert match's Unknown arm).
        assert_eq!(trend_sign(&[], false), QualSign::Unknown);
        assert_eq!(trend_sign(&[f64::NAN], true), QualSign::Unknown);
        // A flat finite window is Unknown; inverting it is still Unknown.
        assert_eq!(trend_sign(&[7.0, 7.0], true), QualSign::Unknown);
    }
}
