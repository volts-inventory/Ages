//! `ages-schedule` — the scheduler: epoch classifier (with hysteresis), the step-size policy
//! (positivity / rΔt / coupling-CFL ceilings), and the exact intra-macro-step nesting structure.
//!
//! # What this crate is
//!
//! The scheduler is a **pure function of committed state + constants**. It performs **no I/O, holds
//! no clock, owns no global mutable state, and never mutates its inputs** — `classify` and
//! `plan_step` read `&WorldState` / `&ConstantsTable` by shared reference and return small `Copy`
//! values. This is what makes a schedule a reproducible function of `(committed state, constants)`
//! (AC-P0-03): the same synthetic trace yields the same schedule on every run of the same build.
//!
//! # Frozen contract (ARCHITECTURE §3.6)
//!
//! - [`EpochClass`] — the 5 epoch classes, in the canonical order the per-epoch constant arrays
//!   ([`ages_constants::ConstantsTable::n_sub`] / `lambda`) are indexed by ([`EpochClass::INDEX_ORDER`]).
//! - [`classify`] — epoch classification with **anti-chatter double-edged hysteresis** so a marginal
//!   trace does not chatter between classes. (The SPEC's separate wider **outer / pre-shrink band**
//!   for early stiff-crossing detection is DEFERRED to P1 — see `classify` docs + DECISIONS D-012.)
//! - [`plan_step`] — the step-size policy: per-epoch `n_sub` from constants, shrinking `dt_macro` for
//!   positivity-admissibility (the rΔt ceiling + integrated-mortality, consumed from
//!   [`ages_conserve::admissible`]) and the **coupling-CFL ceiling** (macro-Δt × coupling-rate < a
//!   versioned cap per tightly-coupled engine pair), in parallel.
//! - [`Schedule`] — the planned step: `dt_macro`, `n_sub`, `epoch`.
//!
//! # The intra-macro-step nesting (ARCHITECTURE §3.6, build-plan §1.3)
//!
//! The scheduler also defines the canonical *nesting* the engine-host executes (it does NOT execute
//! it — that is the engine-host's job). [`MacroStepPlan`] expresses it as a testable
//! value: slow engines fire **once** at macro-step start (incl. Geology's deep-volatile
//! sub-component); then `N_sub` fine sub-steps each fire the intermediate engines (Climate,
//! Geology-surface) in canonical order then the fast engines in canonical order, each reading the
//! previous sub-step's committed intermediate state; the record sees the **final** sub-step as the
//! macro-step transition. On a sterile-quiescent world `N_sub == 1`.
//!
//! # The `From<EpochClass>` mechanical-sync guard (F3, D-routed from the P0-WORLD critic)
//!
//! `ages-world` cannot depend on `ages-schedule` (that would be a DAG cycle — ARCHITECTURE §7), so it
//! carries a world-local [`ages_world::CommittedEpochClass`] mirror of [`EpochClass`]. Because
//! `ages-schedule` DEPENDS on `ages-world`, the canonical [`From<EpochClass>`] mapping lives HERE,
//! written as an **exhaustive `match` with NO wildcard arm** — adding a variant to [`EpochClass`]
//! fails to compile until the world mirror is updated in lockstep.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

mod classify;
mod nesting;
mod plan;

pub use classify::{classify, classify_aggregates, committed_aggregates, CommittedAggregates};
pub use nesting::{MacroStepPlan, RateTier, SubStepPlan, TierPhase};
pub use plan::{
    canonical_boundary_order, floor_conflict_diagnostic, plan_step, plan_step_with_boundaries,
    plan_step_with_boundary, plan_step_with_fluxes, BoundaryRequest, CouplingPair, Schedule,
    COUPLING_CFL_CAP, DT_MACRO_BASE, FLOOR_CONFLICT_DIAGNOSTIC_CODE, R_DT_CEILING,
};

/// The five epoch classes the scheduler classifies a committed world into (ARCHITECTURE §3.6).
///
/// The discriminant order is the **canonical index order** the per-epoch constant arrays
/// ([`ages_constants::ConstantsTable::n_sub`] and `lambda`, length [`ages_constants::N_EPOCHS`]) are
/// keyed by — see [`EpochClass::INDEX_ORDER`] and [`EpochClass::index`]. Ordered from least to most
/// dynamically demanding, so `n_sub` is monotonically non-decreasing along the canonical table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EpochClass {
    /// A sterile, quiescent world (no biosphere). The coarsest tier — `N_sub == 1`.
    SterileQuiescent,
    /// A biosphere exists but the world is quiescent (near-linear, slowly varying).
    BiosphericQuiescent,
    /// A biosphere that is dynamically active (boom-bust demography, fast transients).
    BiosphericActive,
    /// A civilization is present (the most state-rich quiescent-or-active regime).
    Civilizational,
    /// An open catastrophe is in progress (a stiff tipping crossing — the finest tier).
    CatastropheActive,
}

impl EpochClass {
    /// The canonical index order of the 5 classes — the order the per-epoch constant arrays
    /// ([`ages_constants::ConstantsTable::n_sub`] / `lambda`) are indexed by. Length is
    /// [`ages_constants::N_EPOCHS`]. FROZEN (ARCHITECTURE §3.6 / `ages-constants` doc on `N_EPOCHS`).
    pub const INDEX_ORDER: [EpochClass; ages_constants::N_EPOCHS] = [
        EpochClass::SterileQuiescent,
        EpochClass::BiosphericQuiescent,
        EpochClass::BiosphericActive,
        EpochClass::Civilizational,
        EpochClass::CatastropheActive,
    ];

    /// This class's index into the per-epoch constant arrays (`0..ages_constants::N_EPOCHS`).
    ///
    /// Pure, total, and `const`: it is the position in [`EpochClass::INDEX_ORDER`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            EpochClass::SterileQuiescent => 0,
            EpochClass::BiosphericQuiescent => 1,
            EpochClass::BiosphericActive => 2,
            EpochClass::Civilizational => 3,
            EpochClass::CatastropheActive => 4,
        }
    }
}

/// The canonical mapping from the scheduler's [`EpochClass`] to the world-local committed mirror
/// (F3 — the mechanical-sync guard, ARCHITECTURE §7 / SPEC §3.4 / LEARNINGS L17).
///
/// `ages-world` defines [`ages_world::CommittedEpochClass`] as a world-local mirror of [`EpochClass`]
/// because it cannot depend on `ages-schedule` (DAG cycle). This `From` impl is the SINGLE canonical
/// bridge, and it is an **exhaustive `match` with NO wildcard arm on purpose**: adding a variant to
/// [`EpochClass`] makes this `match` non-exhaustive and the crate fails to compile until the world
/// mirror grows the matching variant — a compile-time sync guard, not a runtime check.
impl From<EpochClass> for ages_world::CommittedEpochClass {
    fn from(epoch: EpochClass) -> Self {
        // NO wildcard arm — see the doc above. Adding an EpochClass variant must break this.
        match epoch {
            EpochClass::SterileQuiescent => ages_world::CommittedEpochClass::SterileQuiescent,
            EpochClass::BiosphericQuiescent => ages_world::CommittedEpochClass::BiosphericQuiescent,
            EpochClass::BiosphericActive => ages_world::CommittedEpochClass::BiosphericActive,
            EpochClass::Civilizational => ages_world::CommittedEpochClass::Civilizational,
            EpochClass::CatastropheActive => ages_world::CommittedEpochClass::CatastropheActive,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ages_world::CommittedEpochClass;

    #[test]
    fn index_order_is_consistent_with_index() {
        // EpochClass::index() agrees with the position in INDEX_ORDER, and the order has the right
        // length to key the per-epoch constant arrays.
        assert_eq!(EpochClass::INDEX_ORDER.len(), ages_constants::N_EPOCHS);
        for (i, ep) in EpochClass::INDEX_ORDER.iter().enumerate() {
            assert_eq!(ep.index(), i);
        }
    }

    #[test]
    fn from_epoch_class_is_one_to_one_onto_the_world_mirror() {
        // F3: the From<EpochClass> mapping is exhaustive and 1:1 (a bijection) onto the world mirror.
        // Map every class, then assert each world variant is hit exactly once.
        let mapped: Vec<CommittedEpochClass> = EpochClass::INDEX_ORDER
            .iter()
            .map(|&e| CommittedEpochClass::from(e))
            .collect();

        let expected = [
            CommittedEpochClass::SterileQuiescent,
            CommittedEpochClass::BiosphericQuiescent,
            CommittedEpochClass::BiosphericActive,
            CommittedEpochClass::Civilizational,
            CommittedEpochClass::CatastropheActive,
        ];
        // Same length as the scheduler enum (no variant dropped) and each maps to its same-named
        // mirror in order (the canonical 1:1 correspondence).
        assert_eq!(mapped.len(), expected.len());
        assert_eq!(mapped, expected);

        // Injective: no two distinct classes collapse onto the same mirror variant.
        for i in 0..mapped.len() {
            for j in (i + 1)..mapped.len() {
                assert_ne!(mapped[i], mapped[j], "mapping must be injective (1:1)");
            }
        }
    }
}
