//! `ages-harness-oracle` — the P2 known-law ORACLE harness (M4/P2, DECISIONS D-031 / D-032).
//!
//! The language-agnostic KNOWN-LAW oracle: a standing regression test that validates the science
//! search's recovery behaviour on synthetic PLANTED-LAW worlds, driving the `ages-science` PUBLIC
//! API **STANDALONE** (no live engine set). This is the build-plan §5.1 first-class build item that
//! de-risks the borderline-fatal science engine: "prototype / validate in isolation before wiring".
//!
//! # The planted-law oracle worlds (this module — reusable builders)
//!
//! A planted world is a set of [`ages_science::search::ObservedChannel`]s whose GATED structure
//! encodes a KNOWN law. We construct three families, each OUTLIVING any external prototype (we assert
//! behavioural PROPERTIES — recovery / ordering / symmetry / dependency — never bit-parity against an
//! external tool; the Rust kernel is the only baseline, LEARNINGS §I):
//!
//! - a known **PERIODICITY** ([`periodicity_world`]) — a channel whose gated band oscillates over a
//!   window, with (optionally) the DERIVED PHASE channel a confirmed periodicity node publishes (the
//!   AC-P2-01 co-periodic prerequisite, D-032);
//! - a known **THRESHOLD / GATED** law ([`threshold_world`]) — a binary relationship whose joint
//!   contingency-grid structure marginals alone would miss (AC-P2-02);
//! - a known **CONSERVED / TRADE-OFF** law ([`conserved_world`]) — `A ⊕ B` conserved, recovered by
//!   the derived-quantity summary, NOT the marginals (AC-P2-02), paired with an INDEPENDENT control
//!   of IDENTICAL marginals (the non-vacuity counterexample).
//!
//! # Anti-omniscience (AC-P2-04) preserved by construction
//!
//! The builders fold ONLY [`ages_science::gate::observe`]d qualitative readouts into a channel's
//! fixed-size joint summary — there is no path here that names a true reservoir value (the gate is the
//! sole observations writer; a [`ages_science::gate::GatedSummary`] cannot hold a true value).
//!
//! # Determinism (NF-1)
//!
//! Every builder is a pure function of its arguments — no RNG, no clock. The whole oracle run is
//! deterministic: driving the search twice on a planted world yields identical verdicts (asserted in
//! `tests/oracle.rs`).
// Domain jargon (AC-P2-*, NF-*, co-periodic, D-032, A ⊕ B, ...) floods `doc_markdown` in this
// doc-heavy harness module; a module-scoped allow is cleaner than backticking every prose token.
#![allow(clippy::doc_markdown)]
#![forbid(unsafe_code)]

pub mod antichain;

use ages_science::channel::{Channel, JointSummary};
use ages_science::gate::{observe, GatedSummary, RawObservation, SenseResponse};
use ages_science::search::ObservedChannel;
use ages_world::{NodeId, PhenomenonId, SenseId};

/// The lower edge of the gate response window the planted worlds stimulate over (`[0, 100]`, a linear
/// identity response with no lag / sign inversion). The gate bands the interior into thirds
/// (`N_GATE_LEVELS = 5` → interior levels 1/2/3), so stimuli at 15 / 50 / 85 land squarely in levels
/// 1 / 2 / 3 (LEARNINGS §L39 — a naive linear sweep does NOT, so we pin the three plateau stimuli).
pub const WINDOW_LO: f64 = 0.0;
/// The upper edge of the gate response window (see [`WINDOW_LO`]).
pub const WINDOW_HI: f64 = 100.0;

/// A stimulus that the gate resolves into interior level 1 (low band).
pub const STIM_LEVEL_1: f64 = 15.0;
/// A stimulus that the gate resolves into interior level 2 (mid band).
pub const STIM_LEVEL_2: f64 = 50.0;
/// A stimulus that the gate resolves into interior level 3 (high band).
pub const STIM_LEVEL_3: f64 = 85.0;
/// A stimulus above the saturating ceiling (top band / saturated) — a strong registering observation.
pub const STIM_SATURATING: f64 = 200.0;

/// The standard `[WINDOW_LO, WINDOW_HI]` linear sense response the planted worlds gate through.
#[must_use]
pub fn window_response() -> SenseResponse {
    SenseResponse::linear(WINDOW_LO, WINDOW_HI)
}

/// A raw observation over the standard window from a sample slice (the gate lowers it).
#[must_use]
pub fn raw(samples: &[f64]) -> RawObservation {
    RawObservation::new(window_response(), samples)
}

/// Gate a single stimulus into a [`GatedSummary`] over the standard window — the qualitative readout
/// the joint summary folds.
#[must_use]
pub fn gated(stimulus: f64) -> GatedSummary {
    observe(&raw(&[stimulus]))
}

/// Build an [`ObservedChannel`] from a content key, a pre-folded joint summary, a registering raw
/// observation this step, and an optional derived-source provenance (the producer node + depth iff the
/// channel is a published / derived channel — drives the D-032 dependency gate).
fn observed_channel(
    sense: u16,
    phenomenon: u16,
    summary: JointSummary,
    observation: RawObservation,
    derived_source: Option<(NodeId, u8)>,
) -> ObservedChannel {
    let mut channel = Channel::new(SenseId(sense), PhenomenonId(phenomenon));
    *channel.summary_mut() = summary;
    ObservedChannel {
        channel,
        observation,
        derived_source,
    }
}

// ===================================================================================================
// PERIODICITY — a channel whose gated band oscillates
// ===================================================================================================

/// A planted **PERIODICITY** channel (M4/P2): a single observed channel whose gated band OSCILLATES
/// across a window (a structured-variation signal), paired with a strongly-registering passive
/// observation this step so the search confirms a base periodicity node and publishes its phase
/// channel.
///
/// `derived_source` is `None` for the RAW base periodicity channel; pass `Some((producer, depth))`
/// once a periodicity node has published its phase channel — the channel then carries the AC-P2-01 /
/// D-032 co-periodic prerequisite, and a co-periodic / wave candidate over it becomes generable.
#[must_use]
pub fn periodicity_channel(
    sense: u16,
    phenomenon: u16,
    derived_source: Option<(NodeId, u8)>,
) -> ObservedChannel {
    let mut summary = JointSummary::empty();
    // An OSCILLATING band: A rises 1→2→3 while a companion descriptor falls 3→2→1 — a structured,
    // multi-band spread (the periodicity's signature is a non-flat band trajectory). This occupies a
    // spread of derived bands + grid cells so structured_variation > 0.
    for k in 0..=4u8 {
        let a = gated(f64::from(k) * 20.0 + 5.0);
        let b = gated(f64::from(4 - k) * 20.0 + 5.0);
        summary.observe_joint(&a, &b);
    }
    // A strong, saturating passive observation this step (registered + saturated → +2 support).
    observed_channel(
        sense,
        phenomenon,
        summary,
        raw(&[STIM_SATURATING, STIM_SATURATING]),
        derived_source,
    )
}

/// A planted **PERIODICITY** world: a set of `n` periodicity channels (all RAW, no derived source).
/// Driving the search over this world confirms a base periodicity node and publishes a phase channel
/// (the AC-P2-01 bootstrap; the co-periodic prerequisite then exists for the next step).
#[must_use]
pub fn periodicity_world(n: u16) -> Vec<ObservedChannel> {
    (0..n).map(|i| periodicity_channel(i, i, None)).collect()
}

// ===================================================================================================
// THRESHOLD / GATED — a binary relationship marginals would miss
// ===================================================================================================

/// A planted **THRESHOLD / GATED** world (M4/P2, AC-P2-02): a single channel whose joint contingency
/// GRID encodes a gated (regime-switch) relationship — operand B stays in the LOW band while A is low,
/// then JUMPS to the HIGH band once A crosses a band threshold. This GATED structure lives in the
/// contingency grid (a step / regime occupancy), NOT in the marginals (which see only that both bands
/// were visited).
///
/// Returns `(gated_world, control_world)`: the planted gated channel and a CONTROL channel with
/// IDENTICAL marginal band occupancy but a DIFFERENT joint grid (a different A→B pairing, no gate) —
/// the non-vacuity counterexample proving the grid (not the marginals) carries the law.
#[must_use]
pub fn threshold_world() -> (ObservedChannel, ObservedChannel) {
    // GATED: B is in the LOW band (level 1) while A is low (levels 1,2), then B JUMPS to the HIGH band
    // (level 3) once A crosses into the high band (level 3) — a regime switch / threshold gate.
    // Grid cells: (1,1), (2,1), (3,3).  Marginal A = {1,2,3}; Marginal B = {1×2, 3×1}.
    let mut gated_summary = JointSummary::empty();
    for (sa, sb) in [
        (STIM_LEVEL_1, STIM_LEVEL_1),
        (STIM_LEVEL_2, STIM_LEVEL_1),
        (STIM_LEVEL_3, STIM_LEVEL_3),
    ] {
        gated_summary.observe_joint(&gated(sa), &gated(sb));
    }

    // CONTROL: a DIFFERENT A→B pairing (no gate) with the SAME marginal band occupancy. Grid cells:
    // (1,3), (2,1), (3,1).  Marginal A = {1,2,3}; Marginal B = {3×1, 1×2} — byte-identical marginals,
    // different grid.
    let mut control_summary = JointSummary::empty();
    for (sa, sb) in [
        (STIM_LEVEL_1, STIM_LEVEL_3),
        (STIM_LEVEL_2, STIM_LEVEL_1),
        (STIM_LEVEL_3, STIM_LEVEL_1),
    ] {
        control_summary.observe_joint(&gated(sa), &gated(sb));
    }

    let gated_chan = observed_channel(
        1,
        1,
        gated_summary,
        raw(&[STIM_SATURATING, STIM_SATURATING]),
        None,
    );
    let control_chan = observed_channel(
        1,
        1,
        control_summary,
        raw(&[STIM_SATURATING, STIM_SATURATING]),
        None,
    );
    (gated_chan, control_chan)
}

// ===================================================================================================
// CONSERVED / TRADE-OFF — A ⊕ B conserved, recovered by the derived quantity
// ===================================================================================================

/// A planted **CONSERVED / TRADE-OFF** world (M4/P2, AC-P2-02): a single channel whose two operands
/// trade off so their qualitative SUM `A ⊕ B` is INVARIANT (A high ⇔ B low, A low ⇔ B high — a
/// conserved sum), with the conserved structure landing in the DERIVED-quantity summary (it
/// concentrates in ONE band even as both marginals spread).
///
/// Returns `(conserved_world, control_world)`: the planted conserved channel and an INDEPENDENT
/// CONTROL with IDENTICAL marginal band occupancy but a SPREAD derived quantity (A and B sweep the
/// SAME way, so A⊕B varies widely) — the non-vacuity counterexample proving the derived/joint summary
/// (not the marginals) carries the conserved law.
#[must_use]
pub fn conserved_world() -> (ObservedChannel, ObservedChannel) {
    // CONSERVED: A sweeps 1→2→3, B is its exact complement 3→2→1, so A_level + B_level ≡ 4 (the
    // conserved sum lands in a SINGLE derived band).
    let mut conserved_summary = JointSummary::empty();
    for (sa, sb) in [
        (STIM_LEVEL_1, STIM_LEVEL_3),
        (STIM_LEVEL_2, STIM_LEVEL_2),
        (STIM_LEVEL_3, STIM_LEVEL_1),
    ] {
        conserved_summary.observe_joint(&gated(sa), &gated(sb));
    }

    // INDEPENDENT control: A and B sweep the SAME way (A⊕B spans many bands) — IDENTICAL marginals
    // (each band hit once on both operands) but a SPREAD derived quantity.
    let mut control_summary = JointSummary::empty();
    for s in [STIM_LEVEL_1, STIM_LEVEL_2, STIM_LEVEL_3] {
        control_summary.observe_joint(&gated(s), &gated(s));
    }

    let conserved_chan = observed_channel(
        2,
        2,
        conserved_summary,
        raw(&[STIM_SATURATING, STIM_SATURATING]),
        None,
    );
    let control_chan = observed_channel(
        2,
        2,
        control_summary,
        raw(&[STIM_SATURATING, STIM_SATURATING]),
        None,
    );
    (conserved_chan, control_chan)
}

// ===================================================================================================
// FLAT / UNSTRUCTURED — the anti-stall non-vacuity counterexample
// ===================================================================================================

/// A planted **FLAT / UNSTRUCTURED** channel (M4/P2): an empty joint summary (no structured variation)
/// paired with a weakly-registering observation — the anti-stall (AC-P2-05) NON-VACUITY
/// counterexample: a flat channel yields NO confirmable node (proving the search keys on genuine
/// structure, not always-confirm). Its structured-variation score is 0, so it stays below the support
/// floor.
#[must_use]
pub fn flat_channel(sense: u16, phenomenon: u16) -> ObservedChannel {
    observed_channel(
        sense,
        phenomenon,
        JointSummary::empty(),
        // A single below-threshold-mean sample: registers weakly (mean 1.0 > threshold 0.0 → +1) but
        // the channel's structured_variation is 0, so its score stays below the SUPPORT_FLOOR.
        raw(&[1.0]),
        None,
    )
}
