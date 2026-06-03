//! Epoch classification with **hysteresis** (ARCHITECTURE §3.6, SPEC AC-P0-03).
//!
//! [`classify`] is a **pure, read-only** function of the previous committed [`WorldState`], the
//! previously-committed [`EpochClass`], and the [`ConstantsTable`]. It never mutates its inputs,
//! reads no clock, and holds no global state — so the same committed trace yields the same class
//! sequence on every run of the same build (AC-P0-03 reproducibility).
//!
//! # Why a previous class is required: hysteresis
//!
//! A raw threshold classifier *chatters* — a marginal trace whose deciding scalar wobbles by a few
//! ULP around a boundary flips class every step. The fix (AC-P0-03) is **anti-chatter
//! double-edged hysteresis**: each class boundary is widened by a per-band hysteresis half-width
//! drawn from [`ConstantsTable::hysteresis_widths`]. A transition *up* into a more active class
//! requires crossing the boundary plus the half-width; a transition *down* requires dropping below
//! the boundary minus the half-width. Inside the resulting deadband the class is **held at its
//! previous value**, so a scalar oscillating within the band cannot drive a class flip.
//!
//! NOTE — the SPEC's separate **"outer / pre-shrink band"** (a *wider* early-warning band that
//! pre-detects an *approaching* stiff crossing so [`crate::plan_step`] shrinks Δt early, distinct
//! from this anti-chatter band) is **NOT yet implemented** here — it is **DEFERRED to P1**
//! (DECISIONS D-012). It has nothing to pre-detect in P0 (the placeholder engine has no tipping
//! reservoirs), needs real tipping bands plus a versioned outer-band-width constants-table field,
//! and the frozen `classify -> EpochClass` signature carries no "approaching" flag. P0 pre-shrink is
//! served only by `plan_step`'s explicit `boundary_dt` ceiling (a known boundary lands on a step
//! edge); the *early-warning* widening is the deferred piece.
//!
//! The classification axes are committed aggregates read off the world (see [`CommittedAggregates`]):
//! total live biomass, civilization count, and an open-catastrophe flag. These are the
//! render-determining quantities a keyframe carries (SPEC §3.4) — never scheduler/pending state.

use ages_constants::ConstantsTable;
use ages_world::WorldState;

use crate::EpochClass;

/// The committed aggregates the classifier reads — the read-only decision axes (AC-P0-03).
///
/// This is the projection of the committed [`WorldState`] the classifier actually depends on.
/// Extracting it explicitly (a) documents exactly which committed quantities are decision-relevant,
/// (b) lets tests drive the classifier from a synthetic aggregate without building a full world, and
/// (c) keeps `classify` a pure function of a small `Copy` value.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CommittedAggregates {
    /// Total live biomass summed over the committed biosphere (the sterile↔biospheric axis).
    pub biomass: f64,
    /// Committed civilization count (the biospheric↔civilizational axis).
    pub civ_count: u64,
    /// Whether a catastrophe is open at the committed transition (the catastrophe axis — a stiff
    /// tipping crossing in progress). When set, the world is `CatastropheActive` regardless of the
    /// other axes (the finest tier must run).
    pub catastrophe_open: bool,
    /// A dynamical-activity scalar in `[0, 1]`: how fast the biosphere is changing (boom-bust
    /// demography / fast transients drive this up). Distinguishes biospheric-quiescent from
    /// biospheric-active. Compared against [`GATE_BIOSPHERIC_ACTIVE`] with hysteresis.
    pub activity: f64,
}

/// The biomass threshold separating sterile from biospheric (the gate-band-0 center). Reads the
/// committed [`ConstantsTable::gate_bands`] band-0 center as the canonical boundary; the band's
/// hysteresis half-width is [`ConstantsTable::hysteresis_widths`]`[0]`.
const GATE_STERILE: usize = 0;
/// The activity threshold separating biospheric-quiescent from biospheric-active (gate band 1).
const GATE_BIOSPHERIC_ACTIVE: usize = 1;

/// Extract the committed decision aggregates from a committed [`WorldState`].
///
/// Pure and read-only. Biomass is the sum of every live lineage slot's population over every cell,
/// reduced with the canonical fixed-shape pairwise tree (a pure function of the element count —
/// LEARNINGS L02) so the aggregate is partition-invariant and FP-deterministic. The civilization
/// count is the committed `n_civ`. The activity scalar and catastrophe flag are now READ from the
/// committed [`WorldState`]'s D-016 fields (un-stubbed — P0 hardcoded them; they are genesis-defaulted
/// to `activity = 0.0` / `catastrophe_open = false`, so the accepted P0 classify tests stay
/// byte-identical until an engine populates them in P1).
#[must_use]
pub fn committed_aggregates(prev: &WorldState) -> CommittedAggregates {
    // Sum every live lineage slot's population across all cells via the canonical pairwise tree.
    // Population now lives in the encapsulated `lineage_population` reservoir array (D-011), read
    // through the read-only accessor and index-aligned with `biosphere`.
    let mut populations: Vec<f64> = Vec::new();
    for cell in prev.lineage_population() {
        for stock in cell {
            populations.push(stock.value());
        }
    }
    let biomass = ages_numerics::canonical_sum(&populations, prev.n_cells);

    CommittedAggregates {
        biomass,
        civ_count: prev.n_civ as u64,
        // D-016: read the committed activity / catastrophe fields off the world (no longer stubbed).
        // Genesis-defaulted to false / 0.0, so behavior on the P0 genesis world is unchanged.
        catastrophe_open: prev.catastrophe_open,
        activity: prev.activity,
    }
}

/// Epoch classification with hysteresis (ARCHITECTURE §3.6 frozen signature, AC-P0-03).
///
/// Reads the committed world's aggregates and the previous committed class, applies the
/// double-banded hysteresis policy, and returns the new committed class. Pure / read-only; never
/// mutates its inputs and never panics (NF-7).
#[must_use]
pub fn classify(prev: &WorldState, prev_epoch: EpochClass, c: &ConstantsTable) -> EpochClass {
    classify_aggregates(committed_aggregates(prev), prev_epoch, c)
}

/// The hysteresis core: classify from already-extracted [`CommittedAggregates`].
///
/// This is the testable kernel — tests drive marginal traces through it directly. The policy is a
/// strict ladder from least to most dynamically demanding; an open catastrophe short-circuits to the
/// finest tier (a stiff crossing must run at the catastrophe `N_sub`).
///
/// Hysteresis rule per boundary `b` with center `center_b` and half-width `w_b`:
/// - to move **up** across `b` (into the more-active class) the scalar must exceed `center_b + w_b`;
/// - to move **down** across `b` it must drop below `center_b - w_b`;
/// - in `[center_b - w_b, center_b + w_b]` the decision for that boundary is **inherited** from
///   `prev_epoch` (the deadband holds the class).
#[must_use]
pub fn classify_aggregates(
    agg: CommittedAggregates,
    prev_epoch: EpochClass,
    c: &ConstantsTable,
) -> EpochClass {
    // An open catastrophe is the dominant axis: run the finest tier irrespective of biomass/civ.
    // (It carries its own implicit hysteresis: the flag is a committed boolean, not a marginal
    // scalar, so it cannot chatter.)
    if agg.catastrophe_open {
        return EpochClass::CatastropheActive;
    }

    // Boundary 0: sterile <-> biospheric, on biomass.
    let sterile_center = c.gate_bands[GATE_STERILE].center;
    let sterile_w = c.hysteresis_widths[GATE_STERILE];
    let was_biospheric = !matches!(prev_epoch, EpochClass::SterileQuiescent);
    let has_biosphere = banded(agg.biomass, sterile_center, sterile_w, was_biospheric);

    if !has_biosphere {
        return EpochClass::SterileQuiescent;
    }

    // Boundary (civ): biospheric <-> civilizational, on civ count. A discrete count needs no float
    // hysteresis band: enter the civilizational class at `civ_count >= 1` and leave only at
    // `civ_count == 0` (a committed civ-extinction event). Since the enter and leave conditions
    // coincide at the same integer boundary (`>= 1` vs `== 0`), the predicate is simply `>= 1` — the
    // integer analogue of a zero-width band, which cannot chatter because the count is discrete.
    if agg.civ_count >= 1 {
        return EpochClass::Civilizational;
    }

    // Boundary 1: biospheric-quiescent <-> biospheric-active, on the activity scalar.
    let active_center = c.gate_bands[GATE_BIOSPHERIC_ACTIVE].center;
    let active_w = c.hysteresis_widths[GATE_BIOSPHERIC_ACTIVE];
    let was_active = matches!(prev_epoch, EpochClass::BiosphericActive);
    let is_active = banded(agg.activity, active_center, active_w, was_active);

    if is_active {
        EpochClass::BiosphericActive
    } else {
        EpochClass::BiosphericQuiescent
    }
}

/// Banded threshold decision with hysteresis.
///
/// Returns whether `x` is considered "above" `center`, given the previous side `was_above` and the
/// hysteresis half-width `w`:
/// - if previously above, stay above unless `x < center - w` (must drop clear of the band to fall);
/// - if previously below, become above only if `x > center + w` (must rise clear of the band).
///
/// Inside `[center - w, center + w]` the previous side is held → no chatter. Pure, total, finite-safe
/// (a non-finite `x` compares false on both `>`/`<`, so it inherits `was_above`, which is total).
fn banded(x: f64, center: f64, w: f64, was_above: bool) -> bool {
    if was_above {
        // Stay above unless we have dropped strictly below the lower band edge. A non-finite `x`
        // is neither `> upper` nor `>= lower`, so we hold the previous side explicitly: only a
        // FINITE value at-or-above the lower edge keeps us above, and a NaN inherits `was_above`.
        let lower = center - w;
        !x.is_finite() || x >= lower
    } else {
        // Become above only by rising strictly above the upper band edge. A NaN compares false, so
        // it inherits the previous (below) side — no chatter, total.
        x > center + w
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_world::WorldState;

    fn consts() -> ConstantsTable {
        ConstantsTable::provisional()
    }

    fn agg(biomass: f64, civ: u64, catastrophe: bool, activity: f64) -> CommittedAggregates {
        CommittedAggregates {
            biomass,
            civ_count: civ,
            catastrophe_open: catastrophe,
            activity,
        }
    }

    #[test]
    fn open_catastrophe_dominates_every_other_axis() {
        let c = consts();
        // Even a civ-bearing high-biomass world is CatastropheActive when a catastrophe is open.
        let a = agg(1.0e9, 5, true, 0.9);
        assert_eq!(
            classify_aggregates(a, EpochClass::Civilizational, &c),
            EpochClass::CatastropheActive
        );
    }

    #[test]
    fn sterile_below_biomass_threshold() {
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        // Well below the band, starting sterile -> stays sterile.
        let a = agg(center - 1.0, 0, false, 0.0);
        assert_eq!(
            classify_aggregates(a, EpochClass::SterileQuiescent, &c),
            EpochClass::SterileQuiescent
        );
    }

    #[test]
    fn biospheric_above_biomass_threshold() {
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        // Clearly above the band -> biospheric (quiescent at zero activity).
        let a = agg(center + 1.0, 0, false, 0.0);
        assert_eq!(
            classify_aggregates(a, EpochClass::SterileQuiescent, &c),
            EpochClass::BiosphericQuiescent
        );
    }

    #[test]
    fn civ_count_promotes_to_civilizational() {
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        let a = agg(center + 1.0, 3, false, 0.9);
        // Civ axis dominates the biospheric-active axis (it is higher on the ladder).
        assert_eq!(
            classify_aggregates(a, EpochClass::BiosphericActive, &c),
            EpochClass::Civilizational
        );
    }

    #[test]
    fn biospheric_active_above_activity_band() {
        let c = consts();
        let biomass = c.gate_bands[GATE_STERILE].center + 1.0;
        let active_center = c.gate_bands[GATE_BIOSPHERIC_ACTIVE].center;
        let a = agg(biomass, 0, false, active_center + 1.0);
        assert_eq!(
            classify_aggregates(a, EpochClass::BiosphericQuiescent, &c),
            EpochClass::BiosphericActive
        );
    }

    #[test]
    fn hysteresis_holds_class_inside_the_deadband() {
        // A marginal trace oscillating WITHIN the sterile band must NOT flip class every step.
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        let w = c.hysteresis_widths[GATE_STERILE];
        assert!(w > 0.0, "the band must be non-degenerate for this test");

        // Start biospheric (above), then oscillate inside [center - w, center + w].
        let mut prev = EpochClass::BiosphericQuiescent;
        let mut flips = 0;
        // A trace bouncing just inside both edges of the band, many steps.
        let trace = [
            center + w * 0.5,
            center - w * 0.5,
            center + w * 0.9,
            center - w * 0.9,
            center,
            center + w * 0.5,
            center - w * 0.5,
        ];
        for &b in &trace {
            let next = classify_aggregates(agg(b, 0, false, 0.0), prev, &c);
            if next != prev {
                flips += 1;
            }
            prev = next;
        }
        // No flips at all: inside the band the class is held at its entry value.
        assert_eq!(flips, 0, "class chattered inside the hysteresis deadband");
        assert_eq!(prev, EpochClass::BiosphericQuiescent);
    }

    #[test]
    fn hysteresis_a_raw_threshold_would_chatter_here() {
        // Same oscillating trace, but straddling the RAW center: a naive `x > center` classifier
        // flips every step. Ours does not (proves the band is what suppresses the chatter).
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        let w = c.hysteresis_widths[GATE_STERILE];

        // Count the chatter a raw threshold WOULD produce on this trace.
        let trace = [
            center + w * 0.5,
            center - w * 0.5,
            center + w * 0.5,
            center - w * 0.5,
            center + w * 0.5,
        ];
        let mut raw_prev = trace[0] > center;
        let mut raw_flips = 0;
        for &b in &trace[1..] {
            let raw = b > center;
            if raw != raw_prev {
                raw_flips += 1;
            }
            raw_prev = raw;
        }
        assert!(
            raw_flips >= 3,
            "the trace must be one a raw threshold chatters on"
        );

        // Our banded classifier: zero flips.
        let mut prev = EpochClass::BiosphericQuiescent;
        let mut flips = 0;
        for &b in &trace {
            let next = classify_aggregates(agg(b, 0, false, 0.0), prev, &c);
            if next != prev {
                flips += 1;
            }
            prev = next;
        }
        assert_eq!(flips, 0);
    }

    #[test]
    fn hysteresis_transitions_once_when_clearing_the_band() {
        // Clearing the full band DOES transition (the deadband holds, it does not freeze forever).
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        let w = c.hysteresis_widths[GATE_STERILE];

        // Start sterile, rise clear above the upper edge -> one promotion.
        let up = classify_aggregates(
            agg(center + w + 1.0, 0, false, 0.0),
            EpochClass::SterileQuiescent,
            &c,
        );
        assert_eq!(up, EpochClass::BiosphericQuiescent);

        // Then drop clear below the lower edge -> one demotion.
        let down = classify_aggregates(agg(center - w - 1.0, 0, false, 0.0), up, &c);
        assert_eq!(down, EpochClass::SterileQuiescent);
    }

    #[test]
    fn committed_aggregates_reads_the_d016_world_fields() {
        // D-016: committed_aggregates now READS activity / catastrophe_open off the world (un-stubbed).
        // Genesis defaults reproduce the old behavior; setting the fields drives the classifier.
        let c = consts();
        // Genesis world: quiescent defaults => sterile-quiescent.
        let mut ws = WorldState::with_dims(8, 0);
        let agg0 = committed_aggregates(&ws);
        assert_eq!(agg0.activity, 0.0);
        assert!(!agg0.catastrophe_open);

        // Set the committed catastrophe flag => the classifier short-circuits to CatastropheActive,
        // proving the read path is live (not stubbed false).
        ws.catastrophe_open = true;
        let agg1 = committed_aggregates(&ws);
        assert!(agg1.catastrophe_open);
        assert_eq!(
            classify(&ws, EpochClass::SterileQuiescent, &c),
            EpochClass::CatastropheActive
        );

        // Set a high committed activity (and clear the catastrophe): it surfaces into the aggregate.
        ws.catastrophe_open = false;
        ws.activity = 0.9;
        assert_eq!(committed_aggregates(&ws).activity, 0.9);
    }

    #[test]
    fn classify_reads_a_real_world_state_purely() {
        // classify(WorldState, ...) extracts aggregates and does not mutate the world.
        let c = consts();
        let prev = WorldState::with_dims(8, 0);
        let snapshot = prev.clone();
        let class = classify(&prev, EpochClass::SterileQuiescent, &c);
        // An empty (zero-population, zero-civ) world is sterile-quiescent.
        assert_eq!(class, EpochClass::SterileQuiescent);
        // Read-only: the world is byte-identical afterwards.
        assert_eq!(prev, snapshot);
    }

    #[test]
    fn classify_is_reproducible_for_a_fixed_trace() {
        // Same synthetic trace -> same class sequence (AC-P0-03 reproducibility).
        let c = consts();
        let center = c.gate_bands[GATE_STERILE].center;
        let trace: Vec<CommittedAggregates> = (0..32)
            .map(|i| {
                let b = center + (f64::from(i) - 16.0) * 0.1;
                agg(b, u64::from(i % 3 == 0), i % 7 == 0, 0.0)
            })
            .collect();

        let run = |trace: &[CommittedAggregates]| {
            let mut prev = EpochClass::SterileQuiescent;
            let mut out = Vec::new();
            for &a in trace {
                prev = classify_aggregates(a, prev, &c);
                out.push(prev);
            }
            out
        };
        assert_eq!(run(&trace), run(&trace));
    }

    #[test]
    fn non_finite_biomass_inherits_previous_side() {
        // NF-7 totality: a NaN aggregate must not panic and must hold the previous class.
        let c = consts();
        let a = agg(f64::NAN, 0, false, 0.0);
        assert_eq!(
            classify_aggregates(a, EpochClass::BiosphericQuiescent, &c),
            EpochClass::BiosphericQuiescent
        );
        assert_eq!(
            classify_aggregates(a, EpochClass::SterileQuiescent, &c),
            EpochClass::SterileQuiescent
        );
    }
}
