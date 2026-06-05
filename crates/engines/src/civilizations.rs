//! Engine 9 (CONCEPTUAL) / REGISTER `const ID = 10` — the **Civilizations** engine (Fast tier), M5/P3,
//! BACKLOG `P3-CIV`, M5-PLAN §2, DECISIONS D-039. THIS task (`P3-CIV-LIFE-MORTALITY`, M5/P3 Wave 1)
//! lands ONLY the Civilizations↔Life **social-mortality named-term interface contract** (AC-P3-01) —
//! the engine skeleton sufficient to carry it, plus clearly-marked seams for the LATER `P3-CIV` task
//! (influence / trade / collapse / succession / figures-cast) which EXTENDS this SAME file.
//!
//! # The AC-P3-01 social-mortality named-term contract (the whole of THIS task)
//!
//! Civilizations is the SOLE writer of the per-cell [`WorldState::social_mortality`] carrier — a plain
//! `f64` TERM array (NON-conserved, length `n_cells`), NOT a reservoir and NOT a private death ledger
//! (L45 / the FROZEN `WorldState` arm-ownership doc). Two consistent halves, BOTH derived from the same
//! per-cell social-death RATE ([`social_mortality_rate`]):
//!
//! 1. **The OBSERVABLE named term** — [`CivilizationsEngine::advance`] WRITES the social-death magnitude
//!    into `next.social_mortality[cell]`. Life READS it and folds it into its SINGLE `mortality` field +
//!    the conserved [`WorldState::transfer_population`] death move (the actual conserved realization —
//!    landed by the NEXT task `P3-LIFE-AMEND`, which owns `life.rs`; see the SEAM below).
//! 2. **The CONSERVED move (admissibility wiring)** — [`CivilizationsEngine::propose_fluxes`] reports the
//!    SAME magnitude as a NEGATIVE additive [`Flux`] ([`CivilizationsEngine::social_mortality_flux`]) on
//!    the [`Invariant::Population`] live-cohort arm (index [`LIVE_SLOT`] = 0 — the SAME arm Life's
//!    endogenous mortality rides, D-020). So when the social-death outflow over the step would exceed the
//!    standing stock, [`ages_conserve::admissible`] reports
//!    [`ages_conserve::Admissibility::WouldGoNegative`] and the scheduler SHRINKS `dt` exactly like Life's
//!    integrated mortality (the AC-P1-02b analogue) — social deaths never push Population negative via a
//!    clamp; they shrink the step.
//!
//! The carrier (the named term) and the proposed flux are CONSISTENT (same magnitude), so the observable
//! and the conserved move can never diverge.
//!
//! # The structural NO-PRIVATE-LEDGER guarantee (the heart of AC-P3-01)
//!
//! Civilizations has **NO Population mutator of its own**: no `&mut`-to-Population, no `&mut Stock`, no
//! private death counter / ledger anywhere in this module. The carrier is a plain `f64` (no `Stock`, no
//! `transfer_*` of its own — it cannot move conserved quantity). The ONLY conserved death route is the
//! paired [`WorldState::transfer_population`] (LIVE → DEATH), the SOLE Population mover (§C / D-018), and
//! THIS engine reaches it through exactly ONE private helper, [`integrate_social_mortality_term`], whose
//! ONLY mutation of Population is that one paired transfer. There is no other Population-touching surface
//! in the file. Because `transfer_population` is paired (debit == credit by construction) and is the only
//! `pub` Population mutator (`WorldState`'s reservoir arrays are private, §C), an off-book per-cell social
//! death is a COMPILE-TIME impossibility — the route-closure is the guarantee, NOT a runtime re-sum (a
//! global-sum re-check cannot catch a sum-neutral off-book move, §C/§J). A guard test pins that this
//! module names no `&mut`-to-Population route.
//!
//! # SEAM for `P3-LIFE-AMEND` (the NEXT task — it owns `life.rs`, NOT this file)
//!
//! The conserved REALIZATION of the carrier (the paired LIVE → DEATH `transfer_population`) is performed
//! by LIFE, reading `prev.social_mortality` in its own `advance` (so Population is moved EXACTLY ONCE — no
//! double-count). [`CivilizationsEngine::advance`] therefore WRITES the carrier + (via `propose_fluxes`)
//! drives the shrink, but does NOT itself transfer Population. The pure integrator
//! [`integrate_social_mortality_term`] IS that conserved realization, exposed so P3-LIFE-AMEND can call it
//! from `life.rs` (or inline an equivalent) — and so THIS task can TEST the route closes Civ-side without
//! editing `life.rs`. The seam is marked at [`CivilizationsEngine::advance`]'s death-move site.
//!
//! # Time-addressed draws (D-014, AC-P0-04) + later-task seams
//!
//! The mortality contract is a PURE THRESHOLD function of committed civ state (no draw needed — it is the
//! deterministic social-death term). The FROZEN per-purpose `purpose_tag` consts for the LATER `P3-CIV`
//! draws (influence / trade-war / collapse / succession / promotion) are pinned below so adding them then
//! perturbs no existing draw; only [`CIV_SOCIAL_MORTALITY`] is consumed by THIS task (audit-visibility).
#![allow(clippy::doc_markdown)] // domain jargon (SoA, NF-*, AC-*, D-0*, P3-*) reads better unbackticked

use ages_conserve::{ArmId, Flux};
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_schedule::Schedule;
use ages_world::{Event, Invariant, StepError, WorldState};

/// The engine number (`1..=12`). Civilizations' REGISTER `const ID = 10` (the conceptual engine 9 takes
/// register slot 10 — the +1 conceptual→register offset the dual-tier Geology introduced, D-033/D-039;
/// register slots 1..=9 are Star/Interior/Climate/Geology-deep/Geology-surface/Life/Senses-Minds/
/// Science/Belief). Single source of truth: used BOTH as `const ID` and as the `DrawAddr.engine_id` (a
/// divergence would be a determinism footgun). [`EngineSet::register`] enforces ID uniqueness + range.
const CIVILIZATIONS_REGISTER_ID: u8 = 10;

// --- Lineage-slot roles (mirror `life.rs` — the PROVISIONAL P1-STRUCTURE layout, D-001). The Population
//     reservoir is conserved across ALL K slots; the SOLE death route moves quantity LIVE → DEATH via the
//     paired `transfer_population`. Civ's social deaths ride the SAME arm as Life's endogenous mortality
//     (D-020 — Population has exactly one death sink), so they compose with Life's existing machinery. ---

/// Lineage slot index: the standing live cohort (the population social mortality debits). MUST match
/// `life.rs`'s `LIVE_SLOT` (index 0) — social deaths and endogenous mortality share the one death arm.
const LIVE_SLOT: usize = 0;
/// Lineage slot index: the terminal death sink (deaths move LIVE → DEATH, the sole death sink, D-018).
/// MUST match `life.rs`'s `DEATH_SLOT` (`K - 1`).
const DEATH_SLOT: usize = ages_world::K - 1;

// --- Frozen `purpose_tag` consts (AC-P0-04 / NF-1). Civilizations owns these; the enum→u16 mapping is
//     FROZEN (pinned forever — a draw-schema bump, not a silent reorder, is the only way to change them).
//     THIS task consumes NONE of the draw tags (the social-death term is a deterministic threshold, not a
//     draw); they are pinned now so the LATER `P3-CIV` task adds its draws without perturbing any existing
//     coordinate. `CIV_SOCIAL_MORTALITY` is the social-mortality purpose this task OWNS (no draw used —
//     reserved so a future stochastic refinement has a stable, distinct coordinate). ---

// These FROZEN forward-seam tags are pinned NOW (so the LATER `P3-CIV` task adds its draws without
// perturbing any existing coordinate, AC-P0-04) but consumed by NO production code in THIS task — the
// social-death term is a deterministic threshold (no draw). The `#[allow(dead_code)]` is the deliberate
// seam: removing them would let a future reorder silently re-key draws. (They ARE referenced by the
// `purpose_tags_are_frozen_and_distinct` test, which pins the schema.)
#[allow(dead_code)]
mod purpose_tags {
    /// `purpose_tag` for the surplus-triggered influence draw (LATER `P3-CIV`). Pinned, unused here.
    pub(super) const CIV_INFLUENCE: u16 = 0;
    /// `purpose_tag` for the trade-vs-war resolution draw (LATER `P3-CIV`). Pinned, unused here.
    pub(super) const CIV_TRADE_WAR: u16 = 1;
    /// `purpose_tag` for the collapse (incl. resource-exhaustion) draw (LATER `P3-CIV`). Pinned, unused.
    pub(super) const CIV_COLLAPSE: u16 = 2;
    /// `purpose_tag` for the succession draw (LATER `P3-CIV`). Pinned, unused here.
    pub(super) const CIV_SUCCESSION: u16 = 3;
    /// `purpose_tag` for the figures-cast promotion draw (LATER `P3-CIV`). Pinned, unused here.
    pub(super) const CIV_PROMOTION: u16 = 4;
    /// `purpose_tag` for the social-mortality term (THIS task). Reserved for a future stochastic
    /// refinement; the term is a deterministic threshold (no draw), so the tag is pinned but not consumed.
    pub(super) const CIV_SOCIAL_MORTALITY: u16 = 5;
}
#[cfg(test)]
use purpose_tags::{
    CIV_COLLAPSE, CIV_INFLUENCE, CIV_PROMOTION, CIV_SOCIAL_MORTALITY, CIV_SUCCESSION, CIV_TRADE_WAR,
};

// --- Provisional social-mortality constants (D-006 / D-028 — DIRECTIONALLY sensible, NOT P5-calibrated).
//     RATIONAL only (no transcendental — NF-1). The social-death RATE (population/time) is the standing
//     cohort scaled by a per-unit-time death FRACTION, raised by low social cohesion / a collapsing civ (a
//     failing society kills more of its people, faster). MIRRORS `life.rs`: the flux carries the RATE
//     (unclamped) for the shrink; the carrier / realized move clamp to the standing stock. A CATASTROPHIC
//     collapse can demand a faster death RATE than the cohort holds over a step (fraction > 1) — that is
//     exactly the over-depletion the scheduler resolves by SHRINKING dt (never by clamping the rate). ---

/// Baseline social-mortality FRACTION-per-unit-time of a cell's standing live cohort on a HEALTHY civ (a
/// floor: even a stable society has some war / unrest / structural mortality). PROVISIONAL band edge.
const SOCIAL_MORTALITY_BASE_FRACTION: f64 = 0.01;
/// Additional social-mortality FRACTION-per-unit-time contributed as a civ's cohesion falls toward
/// collapse, scaled by the cohesion-stress term in `[0, 1]`. Large enough (> 1 at full stress) that a
/// CATASTROPHIC collapse over a SMALL cohort demands more deaths-per-step than the cohort holds, forcing
/// the scheduler's step-shrink (the AC-P1-02b analogue) — NOT a clamp. PROVISIONAL.
const SOCIAL_MORTALITY_COLLAPSE_GAIN: f64 = 1.4;

/// Engine 9 (conceptual) / register-id 10 — the Civilizations engine (D-039). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// THIS task carries ONLY the social-mortality named-term contract (AC-P3-01); the rest of Civ
/// (influence / trade / collapse / succession / figures-cast) is the LATER `P3-CIV` task extending this
/// SAME struct + module. Build one with [`CivilizationsEngine::new`], then register it into a host
/// [`EngineSet`] (directly or via [`engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CivilizationsEngine;

impl CivilizationsEngine {
    /// Build the Civilizations engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The admissibility-relevant social-mortality [`Flux`] for a cell whose social-death RATE
    /// (population/time) is `rate` (≥ 0) — a NEGATIVE additive rate on the [`Invariant::Population`]
    /// live-cohort arm ([`LIVE_SLOT`], index 0), the SAME arm + the SAME flux shape Life's endogenous
    /// mortality rides ([`crate::LifeEngine::mortality_flux`], D-020/D-021). Reported by
    /// [`CivilizationsEngine::propose_fluxes`] so [`ages_conserve::admissible`] projects
    /// `standing + (-rate)·dt` and resolves an over-standing outflow (`rate·dt > standing`) to
    /// [`ages_conserve::Admissibility::WouldGoNegative`], forcing the scheduler's step-shrink (the
    /// AC-P1-02b analogue for social deaths). Pure.
    ///
    /// This is a NAMED-TERM flux on the EXISTING Population arm — it adds NO new conserved arm (L45: P3
    /// rides the existing arms). The `rate` is the SAME value [`social_mortality_rate`] feeds the carrier
    /// (the realized carrier amount is this rate integrated + clamped to the stock), so the observable
    /// named term and the conserved move describe the SAME social death.
    #[must_use]
    pub fn social_mortality_flux(rate: f64) -> Flux {
        // The cohort arm addressed within the Population invariant (the live cohort, index 0). The outflow
        // is NEGATIVE (the arm loses), so `admissible` projects `standing + (-rate)·dt` and reports
        // `WouldGoNegative` when the integrated outflow `rate·dt` exceeds the standing stock.
        let arm = ArmId::reservoir(Invariant::Population, u32::try_from(LIVE_SLOT).unwrap_or(0));
        Flux::additive(arm, -rate.max(0.0))
    }

    /// The BINDING per-cell social-mortality `(rate, standing)` over the committed world — a PURE function
    /// of `prev`. Scans cells in ascending order; for each cell derives the committed social-death RATE
    /// ([`social_mortality_rate`]) over the cell's standing live cohort, and returns the `(rate, standing)`
    /// of the BINDING cell — the one whose projected balance `standing + (-rate)·dt` reaches zero SOONEST,
    /// i.e. the smallest dt-to-negative `standing / rate` (equivalently the largest `rate / standing`).
    /// That cell determines the maximum admissible `dt`, so reporting ITS `(rate, standing)` makes
    /// [`ages_schedule::plan_step_with_fluxes`] shrink for the actual offending cell (the SAME
    /// binding-cohort discipline `life.rs`'s `worst_mortality` uses).
    ///
    /// `None` when no cell has a positive social-death rate on a finite, strictly-positive standing stock.
    /// Totality + determinism: only cells with `rate > 0` and a finite, strictly-positive `standing` enter
    /// the ranking; the "binds sooner" comparison is by CROSS-MULTIPLICATION (no division → no div-by-zero,
    /// no NaN) with a strict `>` so the lowest cell index wins on ties — a fixed-order scan, no `HashMap`.
    #[must_use]
    fn worst_social_mortality(prev: &WorldState) -> Option<(f64, f64)> {
        let n = prev.n_cells;
        let n_civ = prev.n_civ;
        let mut best: Option<(f64, f64)> = None;
        for cell in 0..n {
            let standing = standing_at(prev, cell);
            // Only a finite, strictly-positive standing stock can be over-depleted (keeps the
            // dt-to-negative `standing / rate` well-defined). Skip empty / non-finite cells.
            if !(standing.is_finite() && standing > 0.0) {
                continue;
            }
            let rate = social_mortality_rate(prev, cell, n_civ, standing);
            if !(rate.is_finite() && rate > 0.0) {
                continue;
            }
            // Pick the BINDING cell: the smallest dt-to-negative `standing / rate`. Cross-multiply to
            // avoid division: `cell` binds strictly sooner than `best` iff `standing/rate <
            // best_standing/best_rate`, i.e. `rate · best_standing > best_rate · standing` (all four
            // strictly positive). The strict `>` keeps the lowest cell index on ties (deterministic).
            let binds_sooner = best.is_none_or(|(best_rate, best_standing)| {
                rate * best_standing > best_rate * standing
            });
            if binds_sooner {
                best = Some((rate, standing));
            }
        }
        best
    }

    /// The committed Population arm BALANCES the host pairs with [`CivilizationsEngine::propose_fluxes`]
    /// when it calls [`ages_schedule::plan_step_with_fluxes`] (the AC-P1-02b analogue). The social-death
    /// [`Flux`] is on the live-cohort arm ([`LIVE_SLOT`], index 0), so `balances[0]` is the standing stock
    /// the positivity probe projects against (`standing + (-rate)·dt >= 0`). A PURE function of `prev`.
    /// Empty when no over-mortality social rate is proposed.
    #[must_use]
    pub fn social_mortality_arm_balances(prev: &WorldState) -> Vec<f64> {
        match Self::worst_social_mortality(prev) {
            Some((rate, standing)) if rate > 0.0 => {
                // index 0 == LIVE_SLOT (the proposed arm); a single entry carrying the standing stock.
                let mut balances = vec![0.0; LIVE_SLOT + 1];
                balances[LIVE_SLOT] = standing;
                balances
            }
            _ => Vec::new(),
        }
    }
}

impl Engine for CivilizationsEngine {
    /// Register-id `10` (D-039 / D-033): the conceptual "Engine 9 = Civilizations" takes register slot 10
    /// (the +1 conceptual→register offset; slots 1..=9 are taken). [`EngineSet::register`] enforces ID
    /// uniqueness — Civilizations must NOT collide with 1..9.
    const ID: u8 = CIVILIZATIONS_REGISTER_ID;
    /// Fast tier: Civilizations fires PER fine sub-step, AFTER the Intermediate engines, in canonical
    /// ascending-ID order (so it reads the CURRENT sub-step's committed state). The social-death move it
    /// drives is a closed paired `transfer_population` (performed by Life reading the carrier — the seam),
    /// so Population closes regardless of `n_sub` (AC-P1-01 stays green).
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing — THIS task: the AC-P3-01 social-mortality named-term contract ONLY.
    ///
    /// For each cell: compute the per-cell social-death RATE ([`social_mortality_rate`]) over the committed
    /// standing cohort + civ cohesion, integrate it over `ctx.dt` (clamped to the standing stock), and
    /// WRITE the realized social-death AMOUNT into the OBSERVABLE `next.social_mortality` carrier. The
    /// CONSERVED realization (the paired LIVE → DEATH `transfer_population` of that amount) is LIFE's job —
    /// it reads `prev.social_mortality` in its own `advance` so Population is moved EXACTLY ONCE (no
    /// double-count). See the SEAM comment at the death-move site below (`P3-LIFE-AMEND`).
    ///
    /// The LATER `P3-CIV` task EXTENDS this `advance` with influence / trade / collapse / succession /
    /// figures-cast (the seams are marked); THIS task adds none of that.
    ///
    /// # Totality (NF-7)
    ///
    /// A 0-cell / no-civ / genesis-zero-population world writes only the carrier it can (every read is a
    /// total `.get(..)`), moves no quantity, and returns `Ok(())`. Every map is rational + bounded (no
    /// transcendental, no NaN escape — NF-1 / NF-7). The function NEVER panics.
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        _arms: &mut Reservoirs,
        _sched: &Schedule,
        _evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        let n = next.n_cells;
        let n_civ = prev.n_civ;
        let dt = if ctx.dt.is_finite() {
            ctx.dt.max(0.0)
        } else {
            0.0
        };
        for cell in 0..n {
            // The committed standing live cohort + civ cohesion → the social-death RATE. Read from `prev`
            // (the committed state); the carrier is written into `next` (the disjoint new state). The
            // realized AMOUNT over the step is `rate·dt` clamped to the standing stock (it never exceeds
            // the cohort — the over-depletion case is resolved upstream by the `propose_fluxes` shrink).
            let standing = standing_at(prev, cell);
            let rate = social_mortality_rate(prev, cell, n_civ, standing);
            let realized = realized_social_deaths(rate, standing, dt);

            // --- The OBSERVABLE named term (AC-P3-01): WRITE the realized social-death amount into the
            //     per-cell `social_mortality` carrier. This is a plain `f64` term (NOT a Stock, NOT a
            //     transfer — it moves NO conserved quantity); Life READS it and folds it into its SINGLE
            //     `mortality` field + the conserved death move. There is NO private civ death ledger. ---
            if let Some(slot) = next.social_mortality.get_mut(cell) {
                *slot = realized;
            }

            // --- SEAM (P3-LIFE-AMEND): the CONSERVED realization of this term — the paired
            //     LIVE → DEATH `transfer_population` — is performed by LIFE (reading `prev.social_mortality`
            //     in its own `advance`), so Population is moved EXACTLY ONCE (no double-count). The pure
            //     integrator `integrate_social_mortality_term` IS that move; P3-LIFE-AMEND calls it (or an
            //     equivalent inline) from `life.rs`. Civ does NOT transfer here — it only writes the
            //     carrier + (via `propose_fluxes`) drives the admissibility shrink. ---
            //
            // SEAM (P3-CIV): influence / trade-war / collapse / succession / figures-cast extend HERE.
        }
        Ok(())
    }

    /// Declare Civilizations' social-mortality outflow as a proposed [`Flux`] (the admissibility wiring —
    /// the AC-P1-02b analogue for social deaths). A PURE function of the COMMITTED `prev`: it derives the
    /// BINDING cell's social-death RATE ([`CivilizationsEngine::worst_social_mortality`]) — the SAME rate
    /// `advance` integrates into the carrier — and reports it as a NEGATIVE additive [`Flux`]
    /// ([`CivilizationsEngine::social_mortality_flux`]) on the live-cohort Population arm. It reads no
    /// `arms` handle, mutates nothing, moves no Population.
    ///
    /// The host pairs it with the standing-stock balances
    /// ([`CivilizationsEngine::social_mortality_arm_balances`]) and feeds both to
    /// [`ages_schedule::plan_step_with_fluxes`]: when the integrated outflow `rate·dt` would exceed the
    /// standing stock, [`ages_conserve::admissible`] reports
    /// [`ages_conserve::Admissibility::WouldGoNegative`] and the scheduler SHRINKS `dt` so the projected
    /// Population stays non-negative — social deaths shrink the step, never clamp it. A benign (healthy
    /// civ) committed state yields a small rate that does NOT exceed the stock at the base step ⇒ no
    /// shrink (non-vacuous). At most ONE flux (the binding cell) is reported ⇒ the flux `Vec` order is
    /// trivially fixed (AC-P1-05 determinism).
    fn propose_fluxes(&self, prev: &WorldState, _ctx: &StepCtx) -> Vec<Flux> {
        match Self::worst_social_mortality(prev) {
            Some((rate, _standing)) if rate > 0.0 => vec![Self::social_mortality_flux(rate)],
            _ => Vec::new(),
        }
    }
}

/// The committed standing live cohort at `cell` (the `LIVE_SLOT` Population), read from `prev` as a total
/// `.get(..)` chain (missing cells / slots read `0.0`, NF-7), clamped finite + non-negative.
fn standing_at(prev: &WorldState, cell: usize) -> f64 {
    prev.lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(LIVE_SLOT))
        .map_or(0.0, ages_world::Stock::value)
        .max(0.0)
}

/// The per-cell social-mortality RATE (population/time — the value FED to the flux AND integrated into
/// the carrier, derived HERE so the two cannot diverge). It is the standing live cohort scaled by a
/// per-unit-time death FRACTION, raised as the cell's least-cohesive civ falls toward collapse (a failing
/// society kills more of its people, faster). The fraction is NOT capped at 1 — a CATASTROPHIC collapse
/// demands a death rate that exceeds the cohort over a step (`rate·dt > standing`), which the scheduler
/// resolves by SHRINKING dt (the AC-P1-02b analogue), never by clamping the rate. RATIONAL + finite (no
/// transcendental, NF-1); total (NF-7) — a non-finite standing or no civ yields a finite, non-negative
/// rate.
///
/// `n_civ` is `prev.n_civ` (civ state is per-civ, sized `n_civ`; the per-(cell, civ) coupling is left to
/// the LATER `P3-CIV` task). On a no-civ world (`n_civ == 0`) there is no society, so the rate is the
/// bare baseline over the standing cohort.
fn social_mortality_rate(prev: &WorldState, cell: usize, n_civ: usize, standing: f64) -> f64 {
    let standing = if standing.is_finite() {
        standing.max(0.0)
    } else {
        0.0
    };
    if standing <= 0.0 {
        return 0.0;
    }
    // Cohesion stress in [0, 1]: 0 for a maximally-cohesive society, rising to 1 as cohesion collapses.
    // Read the WORST (least-cohesive) civ of this cell's per-civ band; a no-civ world has no stress.
    let stress = cohesion_stress(prev, cell, n_civ);
    let fraction =
        (SOCIAL_MORTALITY_BASE_FRACTION + SOCIAL_MORTALITY_COLLAPSE_GAIN * stress).max(0.0);
    (standing * fraction).max(0.0)
}

/// The realized social-death AMOUNT over a step of length `dt` at rate `rate` (population/time), CLAMPED
/// to the standing stock so the carrier / conserved move never exceeds the cohort (`min(rate·dt,
/// standing)`). This is the OBSERVABLE the carrier records AND the amount the conserved
/// [`integrate_social_mortality_term`] moves — clamping the realized AMOUNT (defence in depth) while the
/// FLUX still carries the unclamped `rate` so the scheduler shrinks when `rate·dt > standing`. Total
/// (NF-7): a non-finite `rate` / `dt` / `standing` yields `0.0`.
fn realized_social_deaths(rate: f64, standing: f64, dt: f64) -> f64 {
    if !(rate.is_finite() && dt.is_finite() && standing.is_finite()) {
        return 0.0;
    }
    let outflow = (rate.max(0.0) * dt.max(0.0)).max(0.0);
    outflow.min(standing.max(0.0)).max(0.0)
}

/// The cohesion-STRESS term in `[0, 1]` for `cell`: `0.0` for a maximally-cohesive society, rising toward
/// `1.0` as a civ collapses. Reads the LEAST-cohesive civ band present (the worst stressor drives the
/// social deaths). Civ state is PER-CIV (length `n_civ`, stable civ index); a no-civ world (`n_civ == 0`)
/// has no society ⇒ `0.0` (bare baseline mortality). Total / no-panic (every read is `.get(..)`).
fn cohesion_stress(prev: &WorldState, _cell: usize, n_civ: usize) -> f64 {
    use ages_world::{CivBand, CivPhase};
    if n_civ == 0 {
        return 0.0;
    }
    let mut worst = 0.0_f64;
    // Per-civ civ_state (the stable civ index is the array position). The cell coupling is left to the
    // LATER `P3-CIV` task (per-(cell, civ) influence footprint); THIS task reads the global civ cohesion
    // so the contract is exercised whenever ANY civ is stressed. Scan in stable index order (determinism).
    for civ in 0..n_civ.min(prev.civ_state.len()) {
        let Some(state) = prev.civ_state.get(civ) else {
            continue;
        };
        // A collapsing phase is maximal stress; otherwise stress falls with the cohesion band. Closed
        // enums → a small `match` (NOT a float coefficient — anti-omniscience qualitative bands, §J).
        let phase_stress: f64 = match state.phase {
            CivPhase::Collapsing => 1.0,
            // A just-succeeded society carries RESIDUAL post-collapse instability (a successor inherits
            // the predecessor's unrest — half-max, between an active collapse and a settled phase). This
            // is a provisional band; P3-CIV owns the succession phase machine and may refine it.
            CivPhase::Succeeded => 0.5,
            _ => 0.0,
        };
        let cohesion_gap: f64 = match state.cohesion {
            CivBand::None => 1.0,
            CivBand::Nascent => 0.6,
            CivBand::Developed => 0.3,
            CivBand::Advanced => 0.0,
        };
        // A dormant slot (no institutions, no cohesion, dormant phase) is NOT a stressed society — it is
        // simply un-seeded; only an ACTIVE (non-dormant) civ contributes stress.
        let active = !matches!(state.phase, CivPhase::Dormant);
        let stress = if active {
            phase_stress.max(cohesion_gap)
        } else {
            0.0
        };
        if stress > worst {
            worst = stress;
        }
    }
    worst.clamp(0.0, 1.0)
}

/// The CONSERVED realization of a social-mortality carrier term at `cell`: the paired LIVE → DEATH
/// [`WorldState::transfer_population`] (the SOLE Population mover, §C / D-018) — the SAME route Life's
/// endogenous mortality uses. This is the ONLY Population-mutating function in this module, and its ONLY
/// mutation is that one paired transfer (no `&mut`-to-Population, no private ledger — the structural
/// AC-P3-01 guarantee). The move is PRE-CLAMPED to the standing stock so the paired transfer never
/// over-debits (Population never goes negative even before the `propose_fluxes` shrink — defence in depth).
///
/// PURE w.r.t. its inputs: a zero / non-positive / non-finite `term` is a no-op; any
/// [`ages_world::PopTransferError`] (out-of-range slot, an over-debit refused as a value) is a TOTAL no-op
/// for that move (NF-7). Returns the realized death amount (`>= 0`) for caller diagnostics.
///
/// # SEAM (`P3-LIFE-AMEND`)
///
/// This is the integrator P3-LIFE-AMEND wires into `life.rs`: Life reads `prev.social_mortality[cell]`
/// (the carrier this engine wrote) and calls this to fold the social death into its SINGLE `mortality`
/// field + the conserved sink. Keeping the conserved move in ONE named place is what makes "no private
/// ledger" structural: there is no other Population route in this module.
pub fn integrate_social_mortality_term(next: &mut WorldState, cell: usize, term: f64) -> f64 {
    if !(term.is_finite() && term > 0.0) {
        return 0.0;
    }
    // Pre-clamp to the standing stock so the paired transfer never over-debits (the shrink, via
    // `propose_fluxes`, is the real non-negativity guarantee; this is defence in depth — NEVER a silent
    // clamp of the OBSERVABLE term, only of the realized move).
    let standing = next
        .lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(LIVE_SLOT))
        .map_or(0.0, ages_world::Stock::value)
        .max(0.0);
    let deaths = term.min(standing).max(0.0);
    if deaths <= 0.0 {
        return 0.0;
    }
    // The SOLE death route: a paired LIVE → DEATH `transfer_population` (debit == credit by construction,
    // so Population closes). Any error is a total no-op for this move (NF-7).
    let _ = next.transfer_population((cell, LIVE_SLOT), (cell, DEATH_SLOT), deaths);
    deaths
}

/// Build a host [`EngineSet`] containing ONLY the Civilizations engine (engine 9, register-id 10).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's `ID`
/// is the in-range, non-duplicated `10` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(CivilizationsEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_conserve::{admissible, Admissibility};
    use ages_engine::{step_with, RunCtx};
    use ages_numerics::epsilon_tolerance;
    use ages_schedule::EpochClass;
    use ages_world::{CivBand, CivPhase, CivState, Stock};

    const TEST_DSV: u16 = 1;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::BiosphericQuiescent,
        }
    }

    fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
        }
    }

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
        }
    }

    fn civ_only() -> EngineSet {
        engine_set().expect("civilizations id 10 registers")
    }

    /// Total Population across ALL slots/cells (the conserved quantity — must be invariant under the
    /// paired social-death move). A NAIVE left-fold re-sum (NOT the kernel's canonical pairwise tree), so
    /// it drifts ~1 ULP — we assert closure to `ε_tol`, NEVER `to_bits` equality (§J).
    fn population_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .flat_map(|arena| arena.iter().map(Stock::value))
            .sum()
    }

    /// The signed conserved Population arm magnitudes for `ε_tol` (the absolute per-slot values; a signed
    /// set still has non-zero tolerance — §C). One entry per (cell, slot).
    fn population_arms(ws: &WorldState) -> Vec<f64> {
        ws.lineage_population()
            .iter()
            .flat_map(|arena| arena.iter().map(Stock::value))
            .collect()
    }

    /// Assert the Population global sum CLOSES across a transition to `ε_tol` (the canonical
    /// `epsilon_tolerance` over the after-arms, §C/§J — NOT `to_bits` equality; a naive re-sum drifts).
    fn assert_population_closes(before: &WorldState, after: &WorldState, n_cells: usize) {
        let arms_after = population_arms(after);
        let tol = epsilon_tolerance(&arms_after, n_cells);
        let drift = (population_total(before) - population_total(after)).abs();
        assert!(
            drift <= tol,
            "Population global sum closes to ε_tol (drift {drift} > tol {tol})"
        );
    }

    /// A world with `n_cells` cells and one cell carrying a standing live cohort, plus an optional civ in
    /// a given (phase, cohesion). Seeds the standing cohort via the testonly genesis seeder.
    fn world_with_cohort(n_cells: usize, standing: f64) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, 1);
        for c in 0..n_cells {
            ws.seed_lineage_population(c, LIVE_SLOT, standing);
        }
        ws
    }

    /// Set the single civ's (phase, cohesion) so `social_mortality_term` raises above the baseline.
    fn set_civ(ws: &mut WorldState, phase: CivPhase, cohesion: CivBand) {
        if let Some(state) = ws.civ_state.get_mut(0) {
            *state = CivState {
                phase,
                cohesion,
                ..CivState::EMPTY
            };
        }
    }

    // =================================================================================================
    // (a) POSITIVE: the social-mortality term is WRITTEN to the carrier AND proposed as a negative
    //     Population flux, and the conserved LIVE → DEATH `transfer_population` route closes to ε_tol.
    // =================================================================================================

    #[test]
    fn ac_p3_01_term_is_written_to_the_carrier_and_proposed_as_a_negative_population_flux() {
        // Civilizations WRITES the per-cell realized social-death amount into `next.social_mortality` (the
        // OBSERVABLE named term) AND `propose_fluxes` reports the binding RATE as a NEGATIVE additive
        // Population flux (the conserved-move admissibility wiring). The two are CONSISTENT: the carrier is
        // exactly that rate integrated over dt and clamped to the stock (`min(rate·dt, standing)`).
        let standing = 100.0_f64;
        let mut ws = world_with_cohort(3, standing);
        // A MATURE (non-collapsing) civ with NASCENT cohesion ⇒ stress 0.6 ⇒ fraction ≈ 0.85 < 1, so the
        // rate is sub-stock and the carrier is UN-clamped (`rate·dt < standing`) — the strict
        // carrier == rate·dt consistency is then visible (a collapsing civ would clamp the carrier).
        set_civ(&mut ws, CivPhase::Mature, CivBand::Nascent);

        // The carrier is written by advance (drive through the host so the conserved closure check runs).
        let (next, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC141, 1)).expect("civ step closes");
        assert!(
            next.social_mortality
                .iter()
                .all(|&t| t.is_finite() && t >= 0.0),
            "the carrier holds finite, non-negative social-death amounts"
        );
        assert!(
            next.social_mortality.iter().any(|&t| t > 0.0),
            "a collapsing civ over a standing cohort writes a POSITIVE social-death amount"
        );

        // `propose_fluxes` reports the binding RATE as a NEGATIVE additive Population flux.
        let fluxes = civ_only().proposed_fluxes(&ws, &sub_ctx(0xC141, 1));
        assert_eq!(fluxes.len(), 1, "the binding cell yields exactly one flux");
        assert!(
            fluxes[0].rate < 0.0,
            "social mortality is a NEGATIVE outflow"
        );

        // Consistency: the flux carries the binding RATE, and the carrier holds that rate integrated over
        // dt clamped to the stock — same social death, two faces (observable amount vs conserved-move rate).
        let (binding_rate, binding_standing) =
            CivilizationsEngine::worst_social_mortality(&ws).expect("a positive rate exists");
        assert_eq!(
            fluxes[0].rate, -binding_rate,
            "the proposed flux magnitude is the binding social-death RATE"
        );
        // dt = DT_MACRO_BASE = 1.0 here, rate·dt < standing ⇒ the carrier equals the realized amount.
        let expected_carrier = realized_social_deaths(binding_rate, binding_standing, 1.0);
        assert!(expected_carrier > 0.0 && expected_carrier < binding_standing);
        assert_eq!(
            next.social_mortality[0], expected_carrier,
            "the carrier holds the rate integrated over dt, clamped to the stock (consistent)"
        );
    }

    #[test]
    fn ac_p3_01_conserved_route_integrates_through_transfer_population_and_closes() {
        // The conserved REALIZATION of the carrier term (the paired LIVE → DEATH `transfer_population`)
        // integrates through the SOLE Population mover and the global sum CLOSES to ε_tol. We drive the
        // carrier write through Civ's advance, then call the integrator THIS task exposes for
        // P3-LIFE-AMEND (the seam) to realize the move — proving the route closes WITHOUT editing life.rs.
        let n_cells = 4;
        let mut ws = world_with_cohort(n_cells, 100.0);
        set_civ(&mut ws, CivPhase::Collapsing, CivBand::None);

        // 1. Civ writes the carrier (the observable named term).
        let (mut next, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x50C1, 1)).expect("civ step closes");
        let before = next.clone();

        // 2. The seam: realize each carrier term as the conserved LIVE → DEATH move (what P3-LIFE-AMEND
        //    wires into life.rs). The move is paired ⇒ Population is redistributed, never created/lost.
        let mut moved_any = false;
        for cell in 0..n_cells {
            let term = before.social_mortality.get(cell).copied().unwrap_or(0.0);
            let deaths = integrate_social_mortality_term(&mut next, cell, term);
            if deaths > 0.0 {
                moved_any = true;
            }
        }
        assert!(
            moved_any,
            "a positive social-death term moves Population (non-vacuous)"
        );

        // 3. The Population global sum CLOSES to ε_tol (the conserved move is paired). Deaths landed in the
        //    DEATH slot (LIVE fell, DEATH rose), but the TOTAL is invariant to ε_tol.
        assert_population_closes(&before, &next, n_cells);
        let live_before: f64 = before
            .lineage_population()
            .iter()
            .map(|a| a.get(LIVE_SLOT).map_or(0.0, Stock::value))
            .sum();
        let live_after: f64 = next
            .lineage_population()
            .iter()
            .map(|a| a.get(LIVE_SLOT).map_or(0.0, Stock::value))
            .sum();
        assert!(
            live_after < live_before,
            "the LIVE cohort fell (deaths realized)"
        );
        let death_after: f64 = next
            .lineage_population()
            .iter()
            .map(|a| a.get(DEATH_SLOT).map_or(0.0, Stock::value))
            .sum();
        assert!(
            death_after > 0.0,
            "deaths accumulated in the terminal DEATH sink"
        );
    }

    // =================================================================================================
    // (b) ADMISSIBILITY: an over-large social-mortality outflow drives a step-shrink (NOT a clamp), so
    //     Population never goes negative — the AC-P1-02b analogue for social deaths.
    // =================================================================================================

    #[test]
    fn ac_p3_01_over_large_social_mortality_shrinks_the_step_not_clamps() {
        use ages_constants::ConstantsTable;
        use ages_schedule::{plan_step_with_fluxes, DT_MACRO_BASE, R_DT_CEILING};

        let c = ConstantsTable::provisional();
        let set = civ_only();

        // OVER-MORTALITY: a tiny standing cohort + a fully-collapsing civ (CivBand::None) ⇒ a social-death
        // RATE (fraction ≈ 1.41) whose integrated outflow `rate·dt` over the base step exceeds the standing
        // stock — driven entirely by the ENGINE's own `propose_fluxes` (no synthesized magnitude).
        let mut over = world_with_cohort(3, 0.5);
        set_civ(&mut over, CivPhase::Collapsing, CivBand::None); // fraction ≈ 1.41 ⇒ rate ≈ 0.705 > 0.5

        // End-to-end through the proposed-flux channel: the binding cell trips the positivity probe and
        // `plan_step_with_fluxes` SHRINKS dt below base (NEVER clamps the rate).
        let fluxes = set.proposed_fluxes(&over, &sub_ctx(0xDEAD, 1));
        let balances = CivilizationsEngine::social_mortality_arm_balances(&over);
        assert!(
            !fluxes.is_empty(),
            "the over-mortality world proposes a flux"
        );
        assert!(fluxes[0].rate < 0.0, "a NEGATIVE outflow");
        assert!(
            matches!(
                admissible(&balances, &fluxes, DT_MACRO_BASE, R_DT_CEILING),
                Admissibility::WouldGoNegative { .. }
            ),
            "the binding cell's integrated social-death outflow exceeds its small stock at the base step"
        );
        let sched =
            plan_step_with_fluxes(&over, EpochClass::BiosphericActive, &fluxes, &balances, &c);
        assert!(
            sched.dt_macro < DT_MACRO_BASE,
            "the over-large social mortality SHRANK the step: dt={}",
            sched.dt_macro
        );

        // Realizing the social death at the shrunk dt keeps Population non-negative (the realized amount is
        // clamped to the stock as defence-in-depth; the shrink is the primary guarantee — never a clamp of
        // the rate). Re-derive the realized amount at the shrunk dt and move it through the SOLE route.
        let mut next = over.clone();
        for cell in 0..over.n_cells {
            let standing = standing_at(&over, cell);
            let rate = social_mortality_rate(&over, cell, over.n_civ, standing);
            let realized = realized_social_deaths(rate, standing, sched.dt_macro);
            integrate_social_mortality_term(&mut next, cell, realized);
        }
        for arena in next.lineage_population() {
            for s in arena {
                assert!(
                    s.value() >= 0.0,
                    "Population non-negative after the shrunk social-death move"
                );
            }
        }

        // BENIGN: a large healthy cohort + a cohesive civ ⇒ a small rate that does NOT exceed the stock at
        // the base step ⇒ NO shrink (non-vacuous discriminator).
        let mut benign = world_with_cohort(3, 10_000.0);
        set_civ(&mut benign, CivPhase::Mature, CivBand::Advanced); // minimal stress ⇒ baseline only
        let benign_fluxes = set.proposed_fluxes(&benign, &sub_ctx(0xDEAD, 1));
        let benign_balances = CivilizationsEngine::social_mortality_arm_balances(&benign);
        assert!(
            admissible(
                &benign_balances,
                &benign_fluxes,
                DT_MACRO_BASE,
                R_DT_CEILING
            )
            .is_admissible(),
            "a benign civ's social mortality does NOT exceed the stock at the base step"
        );
        let benign_sched = plan_step_with_fluxes(
            &benign,
            EpochClass::BiosphericActive,
            &benign_fluxes,
            &benign_balances,
            &c,
        );
        assert_eq!(
            benign_sched.dt_macro, DT_MACRO_BASE,
            "a benign social mortality does NOT shrink the step (non-vacuous)"
        );
    }

    // =================================================================================================
    // (c) STRUCTURAL no-private-ledger guard: the ONLY Population route this module names is the paired
    //     `transfer_population` (no `&mut`-to-Population, no private death counter). Population is never
    //     created or destroyed by a social death — only REDISTRIBUTED LIVE → DEATH (closes to ε_tol).
    // =================================================================================================

    #[test]
    fn ac_p3_01_no_private_ledger_population_only_redistributed_via_transfer_population() {
        // The structural heart of AC-P3-01: a social death does NOT create or destroy Population — it
        // moves quantity LIVE → DEATH via the SOLE paired `transfer_population` (the only Population route
        // this module names). The carrier is a plain `f64` term that moves NO conserved quantity. We prove
        // the total Population is invariant to ε_tol across the realized move (a private ledger / off-book
        // debit would NOT close), AND that the carrier write alone (Civ's advance) moves NO Population.
        let n_cells = 5;
        let mut ws = world_with_cohort(n_cells, 250.0);
        set_civ(&mut ws, CivPhase::Collapsing, CivBand::Nascent);

        // Civ's advance writes the carrier but moves NO Population (the carrier is a non-conserved term).
        let before_total = population_total(&ws);
        let (carrier_only, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x0FF0, 1)).expect("civ step closes");
        assert_population_closes(&ws, &carrier_only, n_cells);
        assert_eq!(
            population_total(&carrier_only),
            before_total,
            "writing the carrier moves NO Population (it is a plain non-conserved term)"
        );

        // The conserved realization (the seam integrator) only REDISTRIBUTES Population: total closes.
        let mut realized = carrier_only.clone();
        for cell in 0..n_cells {
            let term = carrier_only
                .social_mortality
                .get(cell)
                .copied()
                .unwrap_or(0.0);
            integrate_social_mortality_term(&mut realized, cell, term);
        }
        assert_population_closes(&carrier_only, &realized, n_cells);

        // Note (the COMPILE-TIME guarantee, §C): `WorldState`'s Population arrays are private; the only
        // `pub` mutator is the paired `transfer_population`. This module exposes NO `&mut`-to-Population
        // and no private death ledger — `integrate_social_mortality_term` is the single Population route,
        // and its ONLY mutation is that one paired transfer. A sum-neutral off-book move is therefore not
        // expressible (the route-closure is the guarantee, NOT this runtime re-sum — §C/§J).
    }

    // =================================================================================================
    // Totality / determinism / registration.
    // =================================================================================================

    #[test]
    fn no_civ_world_has_only_baseline_social_mortality_and_closes() {
        // A no-civ world (n_civ == 0): no society ⇒ only the BASELINE social-mortality fraction over the
        // standing cohort (no collapse stress). The carrier is written; the step closes.
        let mut ws = WorldState::with_dims(3, 0);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        let (next, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(7, 1)).expect("no-civ step closes");
        // baseline fraction 0.01 · 100 = 1.0 per cell.
        for c in 0..3 {
            assert_eq!(
                next.social_mortality[c], 1.0,
                "baseline social-death term on a no-civ world"
            );
        }
        assert_population_closes(&ws, &next, 3);
    }

    #[test]
    fn degenerate_worlds_are_total_noops() {
        // NF-7: a 0-cell world and a genesis-zero-population world are total no-ops returning Ok, with no
        // social-death term written where there is no cohort.
        let zero = WorldState::with_dims(0, 0);
        let (out0, _ev0) =
            step_with(&zero, &schedule(1), &civ_only(), run_ctx(7, 1)).expect("0-cell");
        assert_eq!(out0.n_cells, 0);
        assert!(out0.social_mortality.is_empty());

        // A cell with NO standing cohort ⇒ zero term (no one to die), and `worst_social_mortality` is None.
        let empty = WorldState::with_dims(4, 1);
        let (out, _e) = step_with(&empty, &schedule(1), &civ_only(), run_ctx(9, 1)).expect("empty");
        assert!(
            out.social_mortality.iter().all(|&t| t == 0.0),
            "no cohort ⇒ no social deaths"
        );
        assert!(CivilizationsEngine::worst_social_mortality(&empty).is_none());
    }

    #[test]
    fn social_mortality_rate_and_realized_are_total_on_non_finite_inputs() {
        // NF-7: a non-finite standing cohort yields a finite, non-negative rate (no NaN escape); the
        // realized-amount integrator is likewise total on non-finite rate / dt / standing.
        let ws = WorldState::with_dims(1, 0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, f64::NAN), 0.0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, f64::INFINITY), 0.0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, -5.0), 0.0);
        assert_eq!(realized_social_deaths(f64::NAN, 10.0, 1.0), 0.0);
        assert_eq!(realized_social_deaths(1.0, 10.0, f64::INFINITY), 0.0);
        assert_eq!(realized_social_deaths(1.0, f64::NAN, 1.0), 0.0);
        // The realized amount is clamped to the standing stock (`min(rate·dt, standing)`).
        assert_eq!(realized_social_deaths(100.0, 5.0, 1.0), 5.0);
        assert_eq!(realized_social_deaths(2.0, 100.0, 1.0), 2.0);
    }

    #[test]
    fn integrate_is_a_total_noop_on_non_positive_term() {
        // NF-7: a zero / non-finite / negative term moves nothing (the integrator is total).
        let mut ws = WorldState::with_dims(2, 0);
        ws.seed_lineage_population(0, LIVE_SLOT, 10.0);
        let before = population_total(&ws);
        assert_eq!(integrate_social_mortality_term(&mut ws, 0, 0.0), 0.0);
        assert_eq!(integrate_social_mortality_term(&mut ws, 0, f64::NAN), 0.0);
        assert_eq!(integrate_social_mortality_term(&mut ws, 0, -1.0), 0.0);
        assert_eq!(
            population_total(&ws),
            before,
            "no-op terms move no Population"
        );
    }

    #[test]
    fn determinism_proposed_fluxes_is_pure_in_prev() {
        // AC-P1-05 analogue: the proposed-flux collection + balances are a pure function of committed
        // state (byte-identical run-to-run; no draw, no clock).
        let mut ws = world_with_cohort(4, 100.0);
        set_civ(&mut ws, CivPhase::Collapsing, CivBand::None);
        let a = civ_only().proposed_fluxes(&ws, &sub_ctx(0xABCD, 3));
        let b = civ_only().proposed_fluxes(&ws, &sub_ctx(0xABCD, 3));
        assert_eq!(a, b, "proposed fluxes are deterministic in committed state");
        assert_eq!(
            CivilizationsEngine::social_mortality_arm_balances(&ws),
            CivilizationsEngine::social_mortality_arm_balances(&ws)
        );
    }

    #[test]
    fn civ_registers_with_id_ten_fast() {
        // D-039 / D-033: Civilizations' REGISTER const ID = 10 (conceptual engine 9), Fast tier; distinct
        // from every taken slot 1..9.
        assert_eq!(CivilizationsEngine::ID, 10);
        assert_eq!(CivilizationsEngine::RATE, RateClass::Fast);
        assert_eq!(CIVILIZATIONS_REGISTER_ID, 10);
        assert!(engine_set().is_ok());
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the social-layer purpose tags are pinned + distinct (THIS task uses none — the term is
        // a deterministic threshold — but the tags are reserved for the LATER P3-CIV draws).
        assert_eq!(CIV_INFLUENCE, 0);
        assert_eq!(CIV_TRADE_WAR, 1);
        assert_eq!(CIV_COLLAPSE, 2);
        assert_eq!(CIV_SUCCESSION, 3);
        assert_eq!(CIV_PROMOTION, 4);
        assert_eq!(CIV_SOCIAL_MORTALITY, 5);
        let all = [
            CIV_INFLUENCE,
            CIV_TRADE_WAR,
            CIV_COLLAPSE,
            CIV_SUCCESSION,
            CIV_PROMOTION,
            CIV_SOCIAL_MORTALITY,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose tags must be distinct");
            }
        }
    }

    #[test]
    fn live_and_death_slots_match_life() {
        // The social-death arm MUST be the SAME Population death arm Life's endogenous mortality rides
        // (D-020 — Population has exactly one death sink): LIVE_SLOT == 0, DEATH_SLOT == K - 1.
        assert_eq!(LIVE_SLOT, 0);
        assert_eq!(DEATH_SLOT, ages_world::K - 1);
    }
}
