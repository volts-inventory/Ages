//! The step-size policy (ARCHITECTURE §3.6, SPEC AC-P0-03 / AC-P1-02).
//!
//! [`plan_step`] is a **pure, read-only** function of the committed [`WorldState`], the committed
//! [`EpochClass`], and the [`ConstantsTable`]. It returns the [`Schedule`] — `dt_macro`, `n_sub`,
//! `epoch` — the engine-host will execute. It mutates nothing, reads no clock.
//!
//! # What the policy does
//!
//! 1. **Per-epoch `n_sub`** — read directly from [`ConstantsTable::n_sub`] indexed by the epoch's
//!    canonical position ([`EpochClass::index`]). Sterile-quiescent ⇒ `n_sub == 1`.
//! 2. **Positivity / rΔt-ceiling / integrated-mortality shrink** — consumes
//!    [`ages_conserve::admissible`] (the SAME predicate the conservation layer owns). The candidate
//!    `dt_macro` is probed against the committed arms + proposed fluxes; if inadmissible the step is
//!    shrunk by the reported factor and re-probed, never below [`ConstantsTable::step_floor`].
//! 3. **Coupling-CFL ceiling** — `dt_macro · coupling_rate < cap` for each tightly-coupled engine
//!    pair (climate↔biology, climate↔geology). Applied in PARALLEL with the rΔt ceiling: the final
//!    `dt_macro` is the minimum of every ceiling.
//! 4. **Stiff-crossing boundary landing** — if a tipping threshold lies inside the candidate step,
//!    `dt_macro` is shrunk so the crossing lands ON a step boundary (not overshot). This is the same
//!    shrink mechanism; the boundary distance is one more ceiling fed into the min.
//!
//! # Why module constants, not table fields
//!
//! The FROZEN `ConstantsTable` (schema v1) has no `dt_macro_base`, `r_dt_ceiling`, or per-pair
//! coupling-cap fields, and this crate may not edit the constants crate (single-owner). Per the
//! LEARNINGS-L13 precedent (the `LAMBDA_DT_SERIES_THRESHOLD` module const), the policy's versioned
//! ceilings live as documented module constants here. When a future `constants_schema_version` adds
//! the fields, swap these reads to the table fields and bump the schema version.

use ages_conserve::{admissible, Admissibility, Flux};
use ages_constants::ConstantsTable;
use ages_world::WorldState;

use crate::EpochClass;

/// The base (largest) macro-step the policy will ever propose, before any ceiling shrinks it.
/// PROVISIONAL module constant (see the module doc — not yet a table field at
/// `constants_schema_version = 1`).
pub const DT_MACRO_BASE: f64 = 1.0;

/// The rΔt ceiling fed to [`ages_conserve::admissible`] (AC-P1-02a): a multiplicative growth term's
/// realized `r · dt` must stay below this. PROVISIONAL module constant.
pub const R_DT_CEILING: f64 = 0.5;

/// The coupling-CFL cap (AC-MR-0c): `dt_macro · coupling_rate` must stay strictly below this for
/// every tightly-coupled engine pair. PROVISIONAL module constant (per-pair caps collapse to one
/// shared cap at P0; a future table grows a per-pair array). The ceiling is parallel to the rΔt
/// ceiling — the final `dt_macro` is the min over both.
pub const COUPLING_CFL_CAP: f64 = 0.8;

/// A tightly-coupled engine pair and its committed coupling rate (AC-MR-0c). The macro-step must
/// satisfy `dt_macro · rate < COUPLING_CFL_CAP` so the operator-split (Lie-Trotter) residual stays
/// first-order in `Δt` and bounded.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CouplingPair {
    /// A label for the pair (diagnostic only): the two coupled engine ids.
    pub engines: (u8, u8),
    /// The committed coupling rate between the pair (per unit time).
    pub rate: f64,
}

/// The planned step (ARCHITECTURE §3.6 frozen shape): the macro `Δt`, the fine sub-step count, and
/// the epoch the step was planned for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Schedule {
    /// The macro-step `Δt`, after all ceiling shrinks. Never below [`ConstantsTable::step_floor`].
    pub dt_macro: f64,
    /// The fine sub-step count for this epoch (`1` on sterile-quiescent).
    pub n_sub: u32,
    /// The epoch this step was planned for.
    pub epoch: EpochClass,
}

/// The step-size policy (ARCHITECTURE §3.6 frozen signature).
///
/// Pure / read-only. Derives the proposed fluxes and coupling pairs from the committed world, then
/// shrinks `DT_MACRO_BASE` to satisfy every ceiling, flooring at [`ConstantsTable::step_floor`].
#[must_use]
pub fn plan_step(prev: &WorldState, epoch: EpochClass, c: &ConstantsTable) -> Schedule {
    let n_sub = c.n_sub[epoch.index()];
    let fluxes = proposed_fluxes(prev);
    let arms = committed_arms(prev);
    let coupling = coupling_pairs(prev);
    let dt_macro = shrink_dt(DT_MACRO_BASE, &arms, &fluxes, &coupling, None, c);
    Schedule {
        dt_macro,
        n_sub,
        epoch,
    }
}

/// The step-size policy WITH an explicit tipping-boundary distance (the stiff-crossing case,
/// AC-P1-02 / AC-MR-0c). `boundary_dt` is the sim-time distance to the next stiff tipping threshold;
/// the step is shrunk so the crossing lands ON a step boundary rather than being overshot.
///
/// This is the testable seam for the "stiff crossing lands on a boundary" property. `plan_step` is
/// the no-boundary case (`boundary_dt = None`); the engine-host calls this form when an engine
/// reports an imminent threshold.
#[must_use]
pub fn plan_step_with_boundary(
    prev: &WorldState,
    epoch: EpochClass,
    boundary_dt: Option<f64>,
    c: &ConstantsTable,
) -> Schedule {
    let n_sub = c.n_sub[epoch.index()];
    let fluxes = proposed_fluxes(prev);
    let arms = committed_arms(prev);
    let coupling = coupling_pairs(prev);
    let dt_macro = shrink_dt(DT_MACRO_BASE, &arms, &fluxes, &coupling, boundary_dt, c);
    Schedule {
        dt_macro,
        n_sub,
        epoch,
    }
}

/// The step-size policy WITH engine-proposed fluxes fed in from the host (D-021, AC-P1-02a/b).
///
/// This is the realized engine→scheduler proposed-flux out-channel: the host collects every
/// registered engine's proposed [`Flux`]es ([`ages_engine::EngineSet::proposed_fluxes`]) in canonical
/// ascending-`ID` order and the committed balances the positivity probe reads, then calls this. The
/// SAME `shrink_dt`/`admissibility_ceiling` machinery [`plan_step`] uses runs against the REAL fluxes:
///
/// - a stiff multiplicative growth term (Climate's greenhouse feedback) whose realized `r·dt` would
///   exceed [`R_DT_CEILING`] shrinks the step so it stays below the ceiling (AC-P1-02a);
/// - an integrated outflow (Life's mortality) that would drive a Population arm below `0` shrinks the
///   step so the projected balance stays non-negative (AC-P1-02b).
///
/// `arm_balances[i]` is the committed balance the probe reads for a flux whose `arm.index == i` (the
/// positivity check projects `arm_balances[idx] + rate·dt >= 0`); the host builds it from the
/// committed `prev` (e.g. the standing Population stock for Life's mortality arm). `plan_step` (no
/// fluxes) stays the back-compat path for callers that pass none.
///
/// Pure / read-only / deterministic: a fixed flux order + a pure shrink ⇒ byte-identical run-to-run
/// (AC-P1-05).
#[must_use]
pub fn plan_step_with_fluxes(
    prev: &WorldState,
    epoch: EpochClass,
    fluxes: &[Flux],
    arm_balances: &[f64],
    c: &ConstantsTable,
) -> Schedule {
    let n_sub = c.n_sub[epoch.index()];
    let coupling = coupling_pairs(prev);
    let dt_macro = shrink_dt(DT_MACRO_BASE, arm_balances, fluxes, &coupling, None, c);
    Schedule {
        dt_macro,
        n_sub,
        epoch,
    }
}

/// One imminent boundary the step policy must consider (D-017, AC-P1-02d). A `(kind, cell, civ)`-
/// tagged tipping/depletion threshold lying `dt_to_boundary` sim-time ahead of the committed state.
///
/// When SEVERAL boundaries fall within (or closer than one step-floor of) the candidate step, the
/// step lands on the EARLIEST and the host processes all the enclosed boundary actions AT that single
/// landed boundary, in the **canonical order `(kind, cell, civ)`** ([`canonical_boundary_order`]),
/// emitting a [`ages_world::Diagnostic`] — never a sub-floor step nor an interior enclosure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BoundaryRequest {
    /// Sim-time distance from the committed state to this boundary (`> 0` to be considered).
    pub dt_to_boundary: f64,
    /// The boundary/arm KIND (the primary canonical-ordering key — e.g. an arm-kind discriminant).
    pub kind: u16,
    /// The cell index the boundary is at (the secondary canonical-ordering key).
    pub cell: u32,
    /// The civ index the boundary is at (the tertiary canonical-ordering key).
    pub civ: u16,
}

/// The step-size policy WITH MULTIPLE imminent boundaries (D-017, AC-P1-02d). Generalizes
/// [`plan_step_with_boundary`]: the step is shrunk to land on the EARLIEST in-range boundary (the
/// minimum positive `dt_to_boundary`), in parallel with every other ceiling, floored at
/// `step_floor`. Boundaries that are non-finite or non-positive are ignored (total).
///
/// The host then processes the enclosed boundary actions at the single landed edge in
/// [`canonical_boundary_order`] and emits a [`ages_world::Diagnostic`] (the seam below). This is the
/// multi-arm floor-conflict determinism guarantee P1-RANGE-CONSERVE verifies for AC-P1-02d; it does
/// NOT regress [`plan_step`] / [`plan_step_with_boundary`] (those remain the no-/single-boundary cases).
#[must_use]
pub fn plan_step_with_boundaries(
    prev: &WorldState,
    epoch: EpochClass,
    boundaries: &[BoundaryRequest],
    c: &ConstantsTable,
) -> Schedule {
    let n_sub = c.n_sub[epoch.index()];
    let fluxes = proposed_fluxes(prev);
    let arms = committed_arms(prev);
    let coupling = coupling_pairs(prev);
    // The earliest in-range boundary is the binding one (the step lands ON it; the rest are processed
    // at that same landed edge by the host in canonical order). A non-finite/non-positive distance is
    // not a constraint.
    let earliest = earliest_boundary_dt(boundaries);
    let dt_macro = shrink_dt(DT_MACRO_BASE, &arms, &fluxes, &coupling, earliest, c);
    Schedule {
        dt_macro,
        n_sub,
        epoch,
    }
}

/// The minimum positive, finite `dt_to_boundary` over the requests, or `None` if none is in range.
#[must_use]
fn earliest_boundary_dt(boundaries: &[BoundaryRequest]) -> Option<f64> {
    boundaries
        .iter()
        .filter(|b| b.dt_to_boundary.is_finite() && b.dt_to_boundary > 0.0)
        .map(|b| b.dt_to_boundary)
        .fold(None, |acc, d| Some(acc.map_or(d, |a: f64| a.min(d))))
}

/// The CANONICAL floor-conflict processing order (D-017, AC-P1-02d): sort the boundary requests by
/// `(kind, cell, civ)` — arm kind first, then cell index, then civ index — with the `dt_to_boundary`
/// as the final tiebreak (by bit pattern) so the order is TOTAL and deterministic regardless of the
/// requests' input order. The host processes the enclosed boundary actions in this order at the
/// single landed edge, so a multi-arm step-floor conflict resolves identically on every run.
///
/// Pure / total: returns a fresh sorted `Vec` (does not mutate the input); a stable total key (no
/// float comparison in the primary keys, the `dt` tiebreak compares `to_bits`), so no NaN-ordering
/// hazard.
#[must_use]
pub fn canonical_boundary_order(boundaries: &[BoundaryRequest]) -> Vec<BoundaryRequest> {
    let mut sorted = boundaries.to_vec();
    sorted.sort_by(|a, b| {
        (a.kind, a.cell, a.civ, a.dt_to_boundary.to_bits()).cmp(&(
            b.kind,
            b.cell,
            b.civ,
            b.dt_to_boundary.to_bits(),
        ))
    });
    sorted
}

/// The host's floor-conflict DIAGNOSTIC (D-017, AC-P1-02d): the [`ages_world::Diagnostic`] emitted
/// when multiple boundary actions are processed at one landed step-floor edge. The code is a frozen
/// provisional constant ([`FLOOR_CONFLICT_DIAGNOSTIC_CODE`]); the host emits exactly one per landed
/// multi-boundary edge. This is the testable emission seam (the real engine-host wires it into its
/// event stream in P1-RANGE-CONSERVE).
#[must_use]
pub fn floor_conflict_diagnostic(boundaries: &[BoundaryRequest]) -> Option<ages_world::Diagnostic> {
    // Only a genuine CONFLICT (≥ 2 in-range boundaries landing together) emits the diagnostic.
    let in_range = boundaries
        .iter()
        .filter(|b| b.dt_to_boundary.is_finite() && b.dt_to_boundary > 0.0)
        .count();
    if in_range >= 2 {
        Some(ages_world::Diagnostic {
            code: FLOOR_CONFLICT_DIAGNOSTIC_CODE,
        })
    } else {
        None
    }
}

/// The PROVISIONAL diagnostic code for a multi-arm floor-conflict landing (D-017, AC-P1-02d). A
/// versioned module constant (like the other policy constants) until a future constants-schema field.
pub const FLOOR_CONFLICT_DIAGNOSTIC_CODE: u16 = 1;

/// Shrink a candidate `dt` to the minimum that satisfies every ceiling, floored at `step_floor`.
///
/// Each ceiling produces a maximum admissible `dt`; the result is the smallest of them, clamped to
/// the floor. The function is total: a non-finite or non-positive candidate collapses to the floor,
/// and a non-finite ceiling is ignored (treated as no constraint).
fn shrink_dt(
    candidate: f64,
    arms: &[f64],
    fluxes: &[Flux],
    coupling: &[CouplingPair],
    boundary_dt: Option<f64>,
    c: &ConstantsTable,
) -> f64 {
    let floor = sane_floor(c.step_floor);
    // Start from a sane candidate; a non-finite/non-positive proposal collapses to the floor.
    let mut dt = if candidate.is_finite() && candidate > 0.0 {
        candidate
    } else {
        floor
    };

    // Ceiling 1+2: positivity / rΔt / integrated-mortality, via the conservation predicate. Probe,
    // and if inadmissible shrink by the reported factor and re-probe (bounded iterations).
    dt = dt.min(admissibility_ceiling(dt, arms, fluxes, floor));

    // Ceiling 3: coupling-CFL — dt * rate < cap for every tight pair (parallel to the rΔt ceiling).
    dt = dt.min(coupling_ceiling(coupling));

    // Ceiling 4: stiff-crossing boundary — land ON the boundary, never overshoot.
    if let Some(b) = boundary_dt {
        if b.is_finite() && b > 0.0 {
            dt = dt.min(b);
        }
    }

    // Floor: never propose a step below the step-floor (AC-P1-02 — at the floor the host takes the
    // declared depletion/boundary action instead of shrinking further).
    dt.max(floor)
}

/// The largest `dt` admissible under the positivity + rΔt + integrated-mortality predicate.
///
/// Probes [`ages_conserve::admissible`] at the candidate; if inadmissible, computes the shrink factor
/// from the reported overshoot and re-probes. Bounded to a fixed iteration count so it always
/// terminates; if still inadmissible at the floor it returns the floor (the host then takes the
/// step-floor action — depletion-terminal / boundary — per AC-P1-02c, never a sub-floor step).
fn admissibility_ceiling(candidate: f64, arms: &[f64], fluxes: &[Flux], floor: f64) -> f64 {
    let mut dt = candidate;
    // A small fixed iteration budget: each shrink uses the EXACT reported overshoot so one step
    // usually suffices; the loop guards against re-probe rounding. Bounded => total.
    for _ in 0..64 {
        match admissible(arms, fluxes, dt, R_DT_CEILING) {
            Admissibility::Admissible => return dt,
            Admissibility::RDtCeilingExceeded { r_dt, ceiling } => {
                // r_dt = worst_r * dt > ceiling. The largest admissible dt is dt * ceiling / r_dt.
                if r_dt > 0.0 && r_dt.is_finite() {
                    dt = (dt * ceiling / r_dt).min(dt);
                } else {
                    dt *= 0.5;
                }
            }
            Admissibility::WouldGoNegative { projected, .. } => {
                // projected = current + rate*dt < 0. We CANNOT land the arm exactly on 0 here: the
                // conserve `WouldGoNegative` predicate exposes only `projected`, not `current`/`rate`
                // (so the exact landing dt = current/|rate| is not computable). We therefore shrink
                // CONSERVATIVELY — halve and re-probe — which is safe (the arm lands strictly ABOVE 0,
                // never overshoots negative) and terminating, but does NOT land exactly on the
                // boundary the way the explicit `boundary_dt` ceiling does. Exact positivity landing
                // is a tracked follow-up (D-012): surface `current`+`rate` from the conserve predicate.
                let _ = projected;
                dt *= 0.5;
            }
        }
        if dt <= floor {
            return floor;
        }
    }
    dt.max(floor)
}

/// The largest `dt` satisfying the coupling-CFL ceiling over every tight pair: `dt * rate < cap`,
/// i.e. `dt < cap / rate`. The min over pairs (the tightest binds). No pairs / zero rates ⇒ no
/// constraint (`f64::INFINITY`).
fn coupling_ceiling(coupling: &[CouplingPair]) -> f64 {
    let mut ceiling = f64::INFINITY;
    for pair in coupling {
        if pair.rate.is_finite() && pair.rate > 0.0 {
            // Strict `< cap`: use the largest dt strictly below cap/rate. cap/rate is the supremum;
            // nudging down by the f64 predecessor keeps it strictly under the cap.
            let bound = (COUPLING_CFL_CAP / pair.rate).next_down();
            ceiling = ceiling.min(bound);
        }
    }
    ceiling
}

/// A sane, positive step-floor: a non-finite or non-positive configured floor collapses to a tiny
/// positive default so the policy can never floor at zero/NaN (NF-7 totality).
fn sane_floor(step_floor: f64) -> f64 {
    if step_floor.is_finite() && step_floor > 0.0 {
        step_floor
    } else {
        f64::MIN_POSITIVE
    }
}

/// The proposed fluxes derived from the committed world. In P0 the world carries no engine-proposed
/// flux field yet, so the policy proposes no fluxes (an empty world is admissible at any `dt`). The
/// SHAPE consumes the committed arms; tests drive the rΔt / mortality shrink through `shrink_dt`'s
/// inputs directly (and through `plan_step_for_test`).
fn proposed_fluxes(_prev: &WorldState) -> Vec<Flux> {
    Vec::new()
}

/// The committed reservoir-arm balances the admissibility probe reads. In P0 this is the per-cell
/// nutrient stock values (the conserved cell array the placeholder engine moves quantity through).
fn committed_arms(prev: &WorldState) -> Vec<f64> {
    prev.nutrient()
        .iter()
        .map(ages_conserve::Stock::value)
        .collect()
}

/// The tightly-coupled engine pairs and their committed coupling rates (AC-MR-0c). In P0 the world
/// carries no committed coupling-rate field, so the policy reports no pairs (no CFL constraint). The
/// SHAPE consumes them; tests drive the CFL shrink through `coupling_ceiling` / the test seam.
fn coupling_pairs(_prev: &WorldState) -> Vec<CouplingPair> {
    Vec::new()
}

/// Test-only seam: run the full shrink policy on explicit synthetic inputs (committed arms, proposed
/// fluxes, coupling pairs, and an optional tipping boundary). This is how the rΔt / mortality / CFL /
/// stiff-crossing properties are exercised without a P1 world that carries those fields yet.
#[cfg(test)]
fn plan_dt_for_test(
    candidate: f64,
    arms: &[f64],
    fluxes: &[Flux],
    coupling: &[CouplingPair],
    boundary_dt: Option<f64>,
    c: &ConstantsTable,
) -> f64 {
    shrink_dt(candidate, arms, fluxes, coupling, boundary_dt, c)
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_conserve::{ArmId, Invariant};
    use ages_world::WorldState;

    fn consts() -> ConstantsTable {
        ConstantsTable::provisional()
    }

    fn pop_arm(index: u32) -> ArmId {
        ArmId::reservoir(Invariant::Population, index)
    }

    #[test]
    fn per_epoch_n_sub_is_read_from_the_table() {
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        // n_sub = [1, 2, 4, 8, 16] for the 5 classes in canonical order.
        for ep in EpochClass::INDEX_ORDER {
            let sched = plan_step(&prev, ep, &c);
            assert_eq!(sched.n_sub, c.n_sub[ep.index()]);
            assert_eq!(sched.epoch, ep);
        }
        // Sterile-quiescent is exactly 1.
        assert_eq!(plan_step(&prev, EpochClass::SterileQuiescent, &c).n_sub, 1);
        // Catastrophe-active is the finest tier.
        assert_eq!(
            plan_step(&prev, EpochClass::CatastropheActive, &c).n_sub,
            16
        );
    }

    #[test]
    fn empty_world_takes_the_full_base_step() {
        // No fluxes, no coupling -> no ceiling binds -> dt == base.
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        let sched = plan_step(&prev, EpochClass::BiosphericQuiescent, &c);
        assert_eq!(sched.dt_macro, DT_MACRO_BASE);
    }

    #[test]
    fn plan_step_is_reproducible() {
        let c = consts();
        let prev = WorldState::with_dims(8, 0);
        let a = plan_step(&prev, EpochClass::BiosphericActive, &c);
        let b = plan_step(&prev, EpochClass::BiosphericActive, &c);
        assert_eq!(a, b);
        // Byte-identical dt (FP determinism).
        assert_eq!(a.dt_macro.to_bits(), b.dt_macro.to_bits());
    }

    #[test]
    fn positivity_shrink_keeps_a_near_depletion_arm_non_negative() {
        // AC-P1-02 / AC-P1-02b: an arm at 10 with an outflow rate -100 would go negative at dt=1;
        // the policy shrinks dt below the base.
        let c = consts();
        let arms = [10.0_f64];
        let flux = [Flux::additive(pop_arm(0), -100.0)];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &arms, &flux, &[], None, &c);
        assert!(
            dt < DT_MACRO_BASE,
            "policy must shrink below base; got {dt}"
        );
        // After the shrink, the projected balance is non-negative (within the predicate).
        assert!(
            matches!(
                admissible(&arms, &flux, dt, R_DT_CEILING),
                Admissibility::Admissible
            ) || dt == sane_floor(c.step_floor),
            "shrunk dt must be admissible or at the floor"
        );
    }

    #[test]
    fn r_dt_ceiling_shrink_caps_a_logistic_growth_term() {
        // AC-P1-02a: a growth term with relative_rate = 2.0 at dt=1 gives r*dt = 2.0 > ceiling 0.5.
        // The policy shrinks so r*dt <= ceiling, i.e. dt <= 0.5/2.0 = 0.25.
        let c = consts();
        let arms = [1000.0_f64];
        let flux = [Flux::growth(pop_arm(0), 1.0, 2.0)];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &arms, &flux, &[], None, &c);
        assert!(
            dt <= 0.25 + 1e-12,
            "r*dt must be capped at the ceiling; dt={dt}"
        );
        assert!(dt > 0.0);
        // The shrunk step is admissible.
        assert!(matches!(
            admissible(&arms, &flux, dt, R_DT_CEILING),
            Admissibility::Admissible
        ));
    }

    #[test]
    fn coupling_cfl_shrink_caps_the_step_for_a_tight_pair() {
        // AC-MR-0c: a pair with rate 4.0 needs dt * 4.0 < 0.8 -> dt < 0.2. The base 1.0 is shrunk.
        let c = consts();
        let pairs = [CouplingPair {
            engines: (2, 5),
            rate: 4.0,
        }];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &pairs, None, &c);
        assert!(
            dt < 0.2,
            "dt * rate must be strictly below the cap; dt={dt}"
        );
        assert!(dt * 4.0 < COUPLING_CFL_CAP);
        assert!(dt > 0.0);
    }

    #[test]
    fn coupling_cfl_takes_the_tightest_of_several_pairs() {
        let c = consts();
        let pairs = [
            CouplingPair {
                engines: (2, 5),
                rate: 1.0,
            },
            CouplingPair {
                engines: (2, 7),
                rate: 8.0,
            }, // tightest
        ];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &pairs, None, &c);
        assert!(dt * 8.0 < COUPLING_CFL_CAP);
    }

    #[test]
    fn stiff_crossing_lands_on_a_boundary() {
        // AC-P1-02 / AC-MR-0c: a tipping threshold lies 0.3 ahead. The step shrinks so the crossing
        // lands ON the boundary (dt == 0.3), not overshot by the base step of 1.0.
        let c = consts();
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &[], Some(0.3), &c);
        assert_eq!(dt, 0.3, "step must land exactly on the tipping boundary");
    }

    #[test]
    fn stiff_crossing_combines_with_other_ceilings_via_min() {
        // Boundary at 0.1, but a coupling pair also caps dt < 0.2. The min (0.1) wins.
        let c = consts();
        let pairs = [CouplingPair {
            engines: (2, 5),
            rate: 4.0,
        }];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &pairs, Some(0.1), &c);
        assert_eq!(dt, 0.1);
    }

    #[test]
    fn never_proposes_below_the_step_floor() {
        // AC-P1-02: even an absurdly tight constraint floors at step_floor, never below it.
        let c = consts();
        let floor = sane_floor(c.step_floor);
        // A huge coupling rate would push dt toward 0; the floor holds.
        let pairs = [CouplingPair {
            engines: (2, 5),
            rate: 1.0e300,
        }];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &pairs, None, &c);
        assert_eq!(dt, floor);
        assert!(dt > 0.0);
    }

    #[test]
    fn non_finite_candidate_collapses_to_the_floor() {
        let c = consts();
        let floor = sane_floor(c.step_floor);
        assert_eq!(plan_dt_for_test(f64::NAN, &[], &[], &[], None, &c), floor);
        assert_eq!(plan_dt_for_test(-1.0, &[], &[], &[], None, &c), floor);
        assert_eq!(plan_dt_for_test(0.0, &[], &[], &[], None, &c), floor);
    }

    #[test]
    fn non_finite_ceilings_are_ignored() {
        // A NaN coupling rate / NaN boundary impose no constraint (totality).
        let c = consts();
        let pairs = [CouplingPair {
            engines: (2, 5),
            rate: f64::NAN,
        }];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &[], &[], &pairs, Some(f64::NAN), &c);
        assert_eq!(dt, DT_MACRO_BASE);
    }

    #[test]
    fn plan_step_with_boundary_shrinks_to_the_crossing() {
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        let sched = plan_step_with_boundary(&prev, EpochClass::CatastropheActive, Some(0.05), &c);
        assert_eq!(sched.dt_macro, 0.05);
        assert_eq!(sched.n_sub, c.n_sub[EpochClass::CatastropheActive.index()]);
    }

    // --- D-017: multi-boundary floor-conflict ordering (AC-P1-02d seam). ---

    fn boundary(dt: f64, kind: u16, cell: u32, civ: u16) -> BoundaryRequest {
        BoundaryRequest {
            dt_to_boundary: dt,
            kind,
            cell,
            civ,
        }
    }

    #[test]
    fn plan_step_with_boundaries_lands_on_the_earliest() {
        // D-017: with several imminent boundaries the step lands on the EARLIEST (min positive dt).
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        let bs = [
            boundary(0.30, 2, 1, 0),
            boundary(0.05, 1, 0, 0), // earliest
            boundary(0.20, 0, 3, 1),
        ];
        let sched = plan_step_with_boundaries(&prev, EpochClass::CatastropheActive, &bs, &c);
        assert_eq!(sched.dt_macro, 0.05, "lands on the earliest boundary");
        assert_eq!(sched.n_sub, c.n_sub[EpochClass::CatastropheActive.index()]);
    }

    #[test]
    fn plan_step_with_boundaries_ignores_non_positive_and_floors() {
        // Non-finite / non-positive distances are not constraints; no in-range boundary => base step.
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        let none_in_range = [boundary(f64::NAN, 0, 0, 0), boundary(-1.0, 1, 0, 0)];
        let sched =
            plan_step_with_boundaries(&prev, EpochClass::BiosphericQuiescent, &none_in_range, &c);
        assert_eq!(sched.dt_macro, DT_MACRO_BASE);
        // Empty boundary set behaves exactly like plan_step (no regression).
        let sched_empty =
            plan_step_with_boundaries(&prev, EpochClass::BiosphericQuiescent, &[], &c);
        assert_eq!(
            sched_empty,
            plan_step(&prev, EpochClass::BiosphericQuiescent, &c)
        );
    }

    #[test]
    fn canonical_boundary_order_is_kind_then_cell_then_civ() {
        // D-017 / AC-P1-02d: the canonical floor-conflict order is (kind, cell, civ). The same set in
        // ANY input order sorts to the same deterministic sequence.
        let unsorted = [
            boundary(0.1, 2, 0, 0),
            boundary(0.1, 1, 5, 1),
            boundary(0.1, 1, 5, 0),
            boundary(0.1, 1, 2, 9),
            boundary(0.1, 0, 9, 9),
        ];
        let order: Vec<(u16, u32, u16)> = canonical_boundary_order(&unsorted)
            .iter()
            .map(|b| (b.kind, b.cell, b.civ))
            .collect();
        assert_eq!(
            order,
            vec![(0, 9, 9), (1, 2, 9), (1, 5, 0), (1, 5, 1), (2, 0, 0)],
            "sorted by kind, then cell, then civ"
        );
        // Order-independent: a shuffled input yields the SAME canonical order.
        let shuffled = [
            unsorted[3],
            unsorted[0],
            unsorted[4],
            unsorted[2],
            unsorted[1],
        ];
        assert_eq!(
            canonical_boundary_order(&unsorted),
            canonical_boundary_order(&shuffled),
            "canonical order is independent of input order"
        );
    }

    #[test]
    fn floor_conflict_diagnostic_only_on_a_genuine_conflict() {
        // The Diagnostic is emitted only when >= 2 in-range boundaries land together (a real
        // conflict); a single boundary (the plain plan_step_with_boundary case) emits none.
        let two = [boundary(0.1, 0, 0, 0), boundary(0.2, 1, 0, 0)];
        assert_eq!(
            floor_conflict_diagnostic(&two),
            Some(ages_world::Diagnostic {
                code: FLOOR_CONFLICT_DIAGNOSTIC_CODE
            })
        );
        let one = [boundary(0.1, 0, 0, 0)];
        assert_eq!(floor_conflict_diagnostic(&one), None);
        // Out-of-range boundaries do not count toward a conflict.
        let one_in_range = [boundary(0.1, 0, 0, 0), boundary(-1.0, 1, 0, 0)];
        assert_eq!(floor_conflict_diagnostic(&one_in_range), None);
    }

    #[test]
    fn plan_step_with_boundaries_matches_single_boundary_form_for_one() {
        // No regression: a single in-range boundary lands identically to plan_step_with_boundary.
        let c = consts();
        let prev = WorldState::with_dims(4, 0);
        let one = [boundary(0.07, 3, 2, 0)];
        let multi = plan_step_with_boundaries(&prev, EpochClass::CatastropheActive, &one, &c);
        let single = plan_step_with_boundary(&prev, EpochClass::CatastropheActive, Some(0.07), &c);
        assert_eq!(multi, single);
    }

    #[test]
    fn admissibility_ceiling_floors_when_irreducibly_inadmissible() {
        // An arm at exactly 0 with any negative additive rate goes negative at every dt > 0, so the
        // shrink loop reaches the floor and returns it (never a sub-floor step).
        let c = consts();
        let floor = sane_floor(c.step_floor);
        let arms = [0.0_f64];
        let flux = [Flux::additive(pop_arm(0), -1.0)];
        let dt = plan_dt_for_test(DT_MACRO_BASE, &arms, &flux, &[], None, &c);
        assert_eq!(dt, floor);
    }
}
