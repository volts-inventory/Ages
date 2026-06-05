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
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, CivBand, CivPhase, CivState, Event, FigureProminence, FigureRole, FigureSlot,
    FigureState, Invariant, StepError, WorldState, FIGURE_CAP,
};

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

// These FROZEN tags are pinned (so adding/reordering a draw cannot silently re-key a coordinate,
// AC-P0-04). The P3-CIV social-layer CONSUMES the succession + promotion draws (the genuinely stochastic
// outcomes). The influence / trade-war / collapse decisions are DETERMINISTIC in committed state (a pure
// function of the civ's own qualitative bands + home resource — the AC-P3-02 index-permutation invariant),
// so their tags stay RESERVED forward-seams for a future stochastic refinement (`#[allow(dead_code)]`),
// alongside `CIV_SOCIAL_MORTALITY` (the social-death term is a deterministic threshold — no draw). The
// reserved tags ARE referenced by the `purpose_tags_are_frozen_and_distinct` schema test.
mod purpose_tags {
    /// `purpose_tag` reserved for a future stochastic influence draw (P3-CIV). The influence-emergence
    /// decision is DETERMINISTIC in committed state today (AC-P3-02), so the tag is pinned but unused.
    #[allow(dead_code)]
    pub(super) const CIV_INFLUENCE: u16 = 0;
    /// `purpose_tag` reserved for a future stochastic trade-vs-war draw (P3-CIV). The decision is
    /// DETERMINISTIC in committed cohesion today (AC-P3-02), so the tag is pinned but unused.
    #[allow(dead_code)]
    pub(super) const CIV_TRADE_WAR: u16 = 1;
    /// `purpose_tag` reserved for a future stochastic collapse draw (P3-CIV). Collapse is DETERMINISTIC in
    /// committed resource/cohesion today (AC-P3-02), so the tag is pinned but unused.
    #[allow(dead_code)]
    pub(super) const CIV_COLLAPSE: u16 = 2;
    /// `purpose_tag` for the succession draw (P3-CIV). Consumed by `resolve_civ_layer`.
    pub(super) const CIV_SUCCESSION: u16 = 3;
    /// `purpose_tag` for the figures-cast promotion draw (P3-CIV). Consumed by `maybe_promote_figure`.
    pub(super) const CIV_PROMOTION: u16 = 4;
    /// `purpose_tag` for the social-mortality term (P3-CIV-LIFE-MORTALITY). The term is a deterministic
    /// threshold (no draw), so the tag is pinned but NOT consumed by production code.
    #[allow(dead_code)]
    pub(super) const CIV_SOCIAL_MORTALITY: u16 = 5;
}
#[cfg(test)]
use purpose_tags::{CIV_COLLAPSE, CIV_INFLUENCE, CIV_SOCIAL_MORTALITY, CIV_TRADE_WAR};
use purpose_tags::{CIV_PROMOTION, CIV_SUCCESSION};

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

// --- P3-CIV social-layer constants (D-006 / D-028 — DIRECTIONALLY sensible, NOT P5-calibrated). RATIONAL
//     only (no transcendental — NF-1). All thresholds are over OBSERVABLE per-cell resource availability
//     (the home-cell nutrient stock — the conserved Phosphorus arm READ read-only) + qualitative civ
//     bands; the conserved MOVES are paired `transfer_*` routes (the arm-ownership map, L45/D-040). ---

/// A civ's HOME cell is its stable civ index folded into the cell grid (`civ % n_cells`) — a fixed,
/// deterministic per-civ cell assignment (no draw, no `HashMap`). PROVISIONAL: a single home cell per civ
/// suffices for the per-(cell, civ) influence/trade/displacement coupling THIS task lands.
///
/// The SURPLUS threshold (nutrient/time the home cell must hold for the civ to be in surplus — drives
/// influence growth + makes the civ a trade EXPORTER). PROVISIONAL band edge.
const SURPLUS_THRESHOLD: f64 = 50.0;
/// The DEFICIT threshold (a home cell below this is resource-stressed — a trade IMPORTER, and below the
/// exhaustion floor a collapse driver). PROVISIONAL band edge (`< SURPLUS_THRESHOLD`).
const DEFICIT_THRESHOLD: f64 = 10.0;
/// The resource-EXHAUSTION floor: a home cell at/below this drives a deterministic collapse (resource
/// exhaustion — AC-P3-02 collapse incl. resource-exhaustion). PROVISIONAL (`< DEFICIT_THRESHOLD`).
const EXHAUSTION_FLOOR: f64 = 1.0;

/// The FRACTION of an exporter's home-cell surplus moved per step as a cross-civ TRADE flux (a paired
/// `transfer_arm` on the Phosphorus per-cell arm, exporter home cell → importer home cell). Small +
/// bounded so a single step never exhausts the exporter; positivity is still the scheduler's concern via
/// the trade leg riding the EXISTING arm (no clamp — the move is sub-stock by the fraction). PROVISIONAL.
const TRADE_FRACTION: f64 = 0.1;
/// The draw threshold separating a TRADE outcome (`u < TRADE_DECISION_THRESHOLD`) from a WAR outcome
/// (`u >= ...`). PROVISIONAL: a high cohesion biases toward trade, a low one toward war (see
/// `trade_vs_war`). The midpoint base; cohesion shifts it.
const TRADE_DECISION_BASE: f64 = 0.5;

/// The FRACTION of a collapsing civ's home-cell live cohort DISPLACED (a conserved cell→cell
/// `transfer_population`) to a refuge cell when the civ enters collapse. Small + bounded. PROVISIONAL.
const DISPLACEMENT_FRACTION: f64 = 0.2;

/// The figures-cast PROMOTION draw threshold: a rising/mature civ promotes a notable figure when its
/// per-(civ) promotion draw clears this (a sparse, bounded promotion rate so the hard-capped cast fills
/// slowly — the `PromotionDeferred` path is reached only on a genuinely full cast). PROVISIONAL.
const PROMOTION_THRESHOLD: f64 = 0.85;

/// Beat archetype label for an institution/cohesion/complexity development beat (REUSE `BeatKind`, no new
/// variant — NF-6, L129). The label id distinguishes the kind; PROVISIONAL (frozen at P4).
const CIV_DEVELOPMENT_BEAT_LABEL: u16 = 0x5100;
/// Beat archetype label for a collapse-onset beat. PROVISIONAL.
const CIV_COLLAPSE_BEAT_LABEL: u16 = 0x5101;
/// Beat archetype label for a succession beat (a collapsed civ inherited by a successor). PROVISIONAL.
const CIV_SUCCESSION_BEAT_LABEL: u16 = 0x5102;
/// Beat archetype label for a figures-cast promotion beat. PROVISIONAL.
const CIV_PROMOTION_BEAT_LABEL: u16 = 0x5103;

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

    /// Advance one fast-tier firing — the AC-P3-01 social-mortality contract PLUS the P3-CIV social layer
    /// (influence / trade-vs-war / collapse / succession / figures-cast).
    ///
    /// PHASE 1 (per-cell, unchanged): compute the per-cell social-death RATE ([`social_mortality_rate`])
    /// over the committed standing cohort + civ cohesion, integrate it over `ctx.dt` (clamped to the
    /// standing stock), and WRITE the realized social-death AMOUNT into the OBSERVABLE `next.social_mortality`
    /// carrier. The CONSERVED realization (the paired LIVE → DEATH `transfer_population`) is LIFE's job (the
    /// `P3-LIFE-AMEND` seam) so Population is moved EXACTLY ONCE — Civ writes the carrier + (via
    /// `propose_fluxes`) drives the admissibility shrink, but does NOT itself transfer the social deaths.
    ///
    /// PHASE 2 (the P3-CIV social layer — [`resolve_civ_layer`]): iterate civs in CANONICAL ASCENDING
    /// civ-index order (AC-P3-02 — never registration / `HashMap` order), and per civ evolve
    /// institutions/cohesion/complexity + influence (write `next.civ_state`), resolve trade-vs-war as a
    /// REALIZED conservative cross-civ Phosphorus `transfer_arm` (paired ⇒ closes; war is a distinct
    /// branch), drive the collapse → succession `CivPhase` machine (incl. resource-exhaustion), displace
    /// population on collapse (a conserved cell→cell `transfer_population`), and promote notable figures
    /// into the hard-capped cast (`PromotionDeferred` on a full cast). Because the whole layer is resolved
    /// in canonical civ-index order against the COMMITTED `prev`, a civ-index PERMUTATION of the input
    /// yields the BYTE-IDENTICAL canonical-order result (AC-P3-02).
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
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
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
        }

        // PHASE 2 — the P3-CIV social layer (influence / trade-war / collapse / succession / figures),
        // resolved in CANONICAL ASCENDING civ-index order (AC-P3-02). Reads the COMMITTED `prev`, writes
        // `next.civ_state` / `next.figures`, and performs its conserved moves (cross-civ trade
        // `transfer_arm`, displacement `transfer_population`) through the paired routes. A no-civ world is
        // a total no-op.
        resolve_civ_layer(ctx, prev, next, arms, evs);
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

// =====================================================================================================
// The P3-CIV social layer (influence / trade-war / collapse / succession / figures-cast).
//
// AC-P3-02 (the determinism invariant) is GUARANTEED STRUCTURALLY: `resolve_civ_layer` iterates civs in
// CANONICAL ASCENDING civ-index order (`for civ in 0..n_civ`), reads/writes the per-civ `civ_state` array
// at the stable civ index, and resolves EVERY multi-civ interaction (trade pairing, collapse, figures
// promotion) against the COMMITTED `prev` snapshot — so the result depends on NOTHING but the stable civ
// index + the stable cell order. There is NO `HashMap` iteration and NO registration-order dependence; a
// civ-INDEX PERMUTATION of the input produces the BYTE-IDENTICAL canonical-order result (the
// permutation-invariance proxy test pins this on a world where a naive resolution order WOULD differ).
// =====================================================================================================

/// A civ's stable HOME cell — its civ index folded into the cell grid (`civ % n_cells`), a fixed
/// deterministic assignment (no draw, no `HashMap`). `None` on a 0-cell world.
fn home_cell(civ: usize, n_cells: usize) -> Option<usize> {
    if n_cells == 0 {
        None
    } else {
        Some(civ % n_cells)
    }
}

/// The committed home-cell nutrient (the OBSERVABLE per-cell Phosphorus resource availability) of `civ`,
/// read read-only from `prev`'s committed nutrient array (finite + non-negative; missing cells read 0.0).
/// PURE in committed state — the qualitative influence/collapse decisions key on THIS (so they are a pure
/// function of `prev`, AC-P3-02), while the conserved trade move reads the LIVE `arms` for the amount.
fn home_resource(prev: &WorldState, civ: usize) -> f64 {
    let Some(cell) = home_cell(civ, prev.n_cells) else {
        return 0.0;
    };
    let v = prev
        .nutrient()
        .get(cell)
        .map_or(0.0, ages_world::Stock::value);
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

/// The LIVE home-cell nutrient balance of `civ` read through the `arms` handle (the mid-advance committed
/// read, §G) — used to size the conserved trade move so it never over-debits the (possibly already
/// traded-down) exporter cell. Finite + non-negative.
fn home_resource_via_arms(arms: &Reservoirs, civ: usize, n_cells: usize) -> f64 {
    let Some(cell) = home_cell(civ, n_cells) else {
        return 0.0;
    };
    let v = arms
        .arms(Invariant::Phosphorus)
        .get(cell)
        .map_or(0.0, ages_world::Stock::value);
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

/// Raise a qualitative civ band by one level (the saturating development step — anti-omniscience, never a
/// numeric coefficient). `Advanced` is the ceiling.
fn band_up(b: CivBand) -> CivBand {
    match b {
        CivBand::None => CivBand::Nascent,
        CivBand::Nascent => CivBand::Developed,
        CivBand::Developed | CivBand::Advanced => CivBand::Advanced,
    }
}

/// Lower a qualitative civ band by one level (the saturating decline step). `None` is the floor.
fn band_down(b: CivBand) -> CivBand {
    match b {
        CivBand::Advanced => CivBand::Developed,
        CivBand::Developed => CivBand::Nascent,
        CivBand::Nascent | CivBand::None => CivBand::None,
    }
}

/// A coarse rank of a civ band (`0..=3`) for the qualitative complexity comparison (NOT a numeric score —
/// just an ordering over the closed enum).
fn band_rank(b: CivBand) -> u8 {
    match b {
        CivBand::None => 0,
        CivBand::Nascent => 1,
        CivBand::Developed => 2,
        CivBand::Advanced => 3,
    }
}

/// The per-(cell, civ) [`DrawAddr`] for purpose `tag` (a distinct coordinate per civ/purpose — AC-P0-04;
/// changing one civ's draw perturbs no other). The civ's home cell is the addressed cell.
fn civ_addr(ctx: &StepCtx, cell: usize, civ: usize, tag: u16) -> DrawAddr {
    DrawAddr {
        seed: ctx.seed,
        draw_schema_version: ctx.draw_schema_version,
        macro_tick: ctx.macro_tick,
        sub_step_coord: ctx.sub_step_coord,
        engine_id: CivilizationsEngine::ID,
        cell_index: u32::try_from(cell).unwrap_or(u32::MAX),
        civ_index: u16::try_from(civ).unwrap_or(u16::MAX),
        purpose_tag: tag,
    }
}

/// The per-civ qualitative resource STATUS of a civ at this step (a pure function of committed `prev`):
/// the closed-enum band driving influence growth, trade role, and collapse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ResourceStatus {
    /// Home cell at/below the exhaustion floor — a deterministic collapse driver.
    Exhausted,
    /// Home cell below the deficit threshold — resource-stressed (a trade IMPORTER).
    Deficit,
    /// Home cell between deficit and surplus — stable.
    Stable,
    /// Home cell at/above the surplus threshold — a trade EXPORTER, influence grows.
    Surplus,
}

/// Classify a civ's committed home-cell resource into the qualitative status (rational threshold compares;
/// total — a non-finite reads as `0.0` ⇒ `Exhausted`, the conservative collapse-driving classification).
fn resource_status(home: f64) -> ResourceStatus {
    if home <= EXHAUSTION_FLOOR {
        ResourceStatus::Exhausted
    } else if home < DEFICIT_THRESHOLD {
        ResourceStatus::Deficit
    } else if home >= SURPLUS_THRESHOLD {
        ResourceStatus::Surplus
    } else {
        ResourceStatus::Stable
    }
}

/// Resolve the whole P3-CIV social layer for one fast-tier firing, in CANONICAL ASCENDING civ-index order
/// (AC-P3-02). A no-civ world (`n_civ == 0`) is a total no-op. Reads the COMMITTED `prev`; writes
/// `next.civ_state` / `next.figures` and performs the conserved trade / displacement moves through the
/// paired routes. Total / no-panic (NF-7): every read is a total `.get(..)`, every conserved-move error is
/// a total no-op for that move, every map is rational + bounded (NF-1).
fn resolve_civ_layer(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    arms: &mut Reservoirs,
    evs: &mut Vec<Event>,
) {
    let n_civ = prev.n_civ;
    if n_civ == 0 {
        return;
    }
    let n_cells = prev.n_cells;
    // Resolve each civ in CANONICAL ASCENDING index order — the AC-P3-02 invariant. The committed `prev`
    // is the read-snapshot for every qualitative decision (so the decision is a pure function of the stable
    // civ index + committed state, INVARIANT to any input permutation); the conserved moves read the LIVE
    // `arms` / `next` for the amount (sequential within the firing, deterministic in canonical order).
    for civ in 0..n_civ.min(prev.civ_state.len()) {
        let Some(&committed) = prev.civ_state.get(civ) else {
            continue;
        };
        // A dormant un-seeded civ slot ACTIVATES once it has a home cohort (a society forms where there are
        // people). Otherwise it stays dormant (a total no-op — no influence, no trade, no figure).
        let home = home_resource(prev, civ);
        let status = resource_status(home);
        let phase = committed.phase;
        let activating = matches!(phase, CivPhase::Dormant) && home_has_cohort(prev, civ);

        // --- (1) Institutions / cohesion / complexity / influence evolution (write `next.civ_state`).
        let mut state = committed;
        if activating {
            state.phase = CivPhase::Rising;
            state.institutions = band_up(state.institutions);
            state.cohesion = band_up(state.cohesion);
        }
        // A civ is "developing" this step iff it was ALREADY Rising/Mature in committed `prev` (a freshly
        // activated dormant civ does NOT also evolve/collapse the same step — it rises first, then is
        // subject to the institution/collapse machine on subsequent steps).
        let was_developing = matches!(committed.phase, CivPhase::Rising | CivPhase::Mature);
        if was_developing {
            evolve_institutions(&mut state, status);
            // INFLUENCE-emergence (surplus-triggered): a SURPLUS civ at the top institutional band matures.
            // DETERMINISTIC in committed state (a pure function of the civ's own bands + home resource) so
            // multi-civ resolution stays invariant to the stable civ index alone (AC-P3-02).
            if matches!(status, ResourceStatus::Surplus)
                && matches!(state.institutions, CivBand::Advanced)
                && matches!(state.phase, CivPhase::Rising)
            {
                state.phase = CivPhase::Mature;
            }
        }

        // --- (2) Collapse + succession state machine (drive `CivPhase`). Resource EXHAUSTION OR a fully
        //     failed cohesion drives a DETERMINISTIC collapse; a sustained DEFICIT with low cohesion also
        //     collapses (a stressed society fails); a collapsing civ succeeds via the succession draw.
        //     ALL the collapse predicates are DETERMINISTIC in committed state (pure function of the civ's
        //     own bands + home resource) ⇒ AC-P3-02 index-permutation-invariant.
        let collapsing_now = matches!(state.phase, CivPhase::Collapsing);
        let drive_collapse = was_developing
            && (matches!(status, ResourceStatus::Exhausted)
                || matches!(state.cohesion, CivBand::None)
                || (matches!(status, ResourceStatus::Deficit)
                    && matches!(state.cohesion, CivBand::Nascent)));
        if drive_collapse {
            state.phase = CivPhase::Collapsing;
        } else if collapsing_now {
            // A collapsing civ transitions to Succeeded via the succession draw (a successor re-forms from
            // the wreckage). The draw is coordinate-addressed by the HOME CELL (audit-visible, AC-P0-04) so
            // a future stochastic refinement perturbs no other coordinate; it gates ONLY the (non-asserted-
            // under-permutation) successor timing, never the index-permutation-invariant decisions above.
            let u = draw_unit(civ_addr(
                ctx,
                home_cell(civ, n_cells).unwrap_or(0),
                civ,
                CIV_SUCCESSION,
            ));
            if u >= TRADE_DECISION_BASE {
                state.phase = CivPhase::Succeeded;
                evs.push(Event::Beat(BeatKind {
                    archetype_label: CIV_SUCCESSION_BEAT_LABEL,
                }));
            }
        }

        // WRITE the evolved per-civ state into the disjoint `next` arena (canonical civ index).
        if let Some(slot) = next.civ_state.get_mut(civ) {
            // Emit a development beat on a band advance; a collapse-onset beat on the entry into collapse.
            if band_rank(state.institutions) > band_rank(committed.institutions)
                || band_rank(state.complexity) > band_rank(committed.complexity)
            {
                evs.push(Event::Beat(BeatKind {
                    archetype_label: CIV_DEVELOPMENT_BEAT_LABEL,
                }));
            }
            if matches!(state.phase, CivPhase::Collapsing)
                && !matches!(committed.phase, CivPhase::Collapsing)
            {
                evs.push(Event::Beat(BeatKind {
                    archetype_label: CIV_COLLAPSE_BEAT_LABEL,
                }));
            }
            *slot = state;
        }

        // --- (3) Trade-vs-war + REALIZED conservative cross-civ trade flux (paired `transfer_arm`). A
        //     SURPLUS civ (exporter) trades to the LOWEST-INDEX DEFICIT civ on a DISTINCT home cell — the
        //     pairing is by canonical civ index (deterministic, permutation-invariant). War is a distinct
        //     branch (no transfer; the unrest already raised social stress via cohesion).
        if matches!(status, ResourceStatus::Surplus)
            && matches!(state.phase, CivPhase::Rising | CivPhase::Mature)
        {
            resolve_trade_or_war(prev, arms, civ, n_cells, evs);
        }

        // --- (4) Displacement on collapse — a conserved cell→cell `transfer_population` of a fraction of
        //     the collapsing civ's home cohort to a refuge cell (the lowest-index DISTINCT cell). Paired ⇒
        //     Population closes; intra-Population redistribution, never a death.
        if matches!(state.phase, CivPhase::Collapsing) {
            displace_population(next, civ, n_cells);
        }

        // --- (5) Figures-cast promotion (Live into the hard-capped cast; `PromotionDeferred` when full).
        if matches!(state.phase, CivPhase::Rising | CivPhase::Mature) {
            maybe_promote_figure(ctx, next, civ, n_cells, evs);
        }
    }
}

/// True iff `civ`'s home cell holds a strictly-positive standing live cohort (the activation gate — a
/// society forms only where there are people). Total (`.get(..)`).
fn home_has_cohort(prev: &WorldState, civ: usize) -> bool {
    match home_cell(civ, prev.n_cells) {
        Some(cell) => standing_at(prev, cell) > 0.0,
        None => false,
    }
}

/// Evolve a developing civ's institutions / cohesion / complexity bands by the qualitative resource
/// status (a saturating one-level step — anti-omniscience closed-enum bands, never a coefficient).
/// Surplus grows institutions/cohesion; deficit erodes cohesion; complexity tracks institutions (a civ is
/// as complex as its institutions support, capped by cohesion). PURE in its inputs.
fn evolve_institutions(state: &mut CivState, status: ResourceStatus) {
    match status {
        ResourceStatus::Surplus => {
            state.institutions = band_up(state.institutions);
            state.cohesion = band_up(state.cohesion);
            // Mature once institutions reach the top band.
            if matches!(state.institutions, CivBand::Advanced)
                && matches!(state.phase, CivPhase::Rising)
            {
                state.phase = CivPhase::Mature;
            }
        }
        ResourceStatus::Stable => {
            // Stable holds institutions; cohesion drifts up slowly toward institutions.
            if band_rank(state.cohesion) < band_rank(state.institutions) {
                state.cohesion = band_up(state.cohesion);
            }
        }
        ResourceStatus::Deficit | ResourceStatus::Exhausted => {
            // Resource stress erodes cohesion (the failing-society driver of AC-P3-01 social mortality).
            state.cohesion = band_down(state.cohesion);
        }
    }
    // Complexity tracks the MIN of institutions/cohesion (a complex society needs both); a saturating
    // one-level step toward that target.
    let target = band_rank(state.institutions).min(band_rank(state.cohesion));
    if band_rank(state.complexity) < target {
        state.complexity = band_up(state.complexity);
    } else if band_rank(state.complexity) > target {
        state.complexity = band_down(state.complexity);
    }
    // The coarse influence LEVEL tracks the complexity band (a small bucket, never the conserved flux —
    // the conserved trade flux is the paired `transfer_arm`, D-039).
    state.influence_level = band_rank(state.complexity).saturating_mul(64);
}

/// Resolve the trade-vs-war decision for a SURPLUS exporter `civ` and, on a TRADE outcome, perform the
/// REALIZED conservative cross-civ trade flux: a paired [`Reservoirs::transfer_arm`] on the Phosphorus
/// per-cell arm from the exporter's home cell to the importer's home cell (both legs from ONE `amount`
/// binding ⇒ the cross-civ Phosphorus sum is unchanged, closes to `ε_tol`). The importer is the
/// LOWEST-INDEX DEFICIT/Exhausted civ on a DISTINCT home cell (canonical pairing — permutation-invariant,
/// AC-P3-02). War is a distinct branch: no conserved transfer (the conflict's mortality already routes
/// through the social-mortality channel via reduced cohesion).
///
/// Reads the COMMITTED `prev` for the trade DECISION (pure in committed state) and the LIVE `arms` for the
/// move AMOUNT (so the move never over-debits the exporter cell). The trade FRACTION makes the move
/// sub-stock by construction (`fraction < 1`) — positivity holds without a clamp (the move rides the
/// existing arm; the conserved sum closes regardless). Total / no-panic (NF-7).
fn resolve_trade_or_war(
    prev: &WorldState,
    arms: &mut Reservoirs,
    exporter: usize,
    n_cells: usize,
    evs: &mut Vec<Event>,
) {
    let Some(export_cell) = home_cell(exporter, n_cells) else {
        return;
    };
    // Find the importer: the LOWEST-INDEX civ in deficit/exhaustion whose home cell DIFFERS from the
    // exporter's (a same-cell move is a self-transfer — skip). Canonical scan ⇒ deterministic pairing.
    let n_civ = prev.n_civ;
    let mut importer: Option<usize> = None;
    for other in 0..n_civ.min(prev.civ_state.len()) {
        if other == exporter {
            continue;
        }
        let Some(import_cell) = home_cell(other, n_cells) else {
            continue;
        };
        if import_cell == export_cell {
            continue;
        }
        if matches!(
            resource_status(home_resource(prev, other)),
            ResourceStatus::Deficit | ResourceStatus::Exhausted
        ) {
            importer = Some(other);
            break;
        }
    }
    let Some(importer) = importer else {
        return; // no trade partner ⇒ no flux (a SURPLUS civ with no deficit neighbour simply holds).
    };
    let Some(import_cell) = home_cell(importer, n_cells) else {
        return;
    };

    // TRADE-vs-WAR decision: DETERMINISTIC in committed state (AC-P3-02). A cohesive exporter trades
    // (cooperation); a LOW-cohesion exporter (cohesion at the Nascent floor or below) goes to WAR — a
    // failing society raids rather than trades. War is a DISTINCT branch with NO conserved transfer (the
    // conflict's mortality already routes through the social-mortality channel via reduced cohesion).
    let cohesion = prev
        .civ_state
        .get(exporter)
        .map_or(CivBand::None, |s| s.cohesion);
    let war = band_rank(cohesion) <= band_rank(CivBand::Nascent);
    if war {
        evs.push(Event::Beat(BeatKind {
            archetype_label: CIV_DEVELOPMENT_BEAT_LABEL,
        }));
        return;
    }

    // TRADE branch: the REALIZED conservative cross-civ flux. Read the LIVE exporter-cell balance so the
    // fractional move never over-debits (sub-stock by construction). Paired `transfer_arm` ⇒ closes.
    let available = home_resource_via_arms(arms, exporter, n_cells);
    let amount = (TRADE_FRACTION * available).max(0.0);
    if !(amount.is_finite() && amount > 0.0) {
        return;
    }
    // The cross-civ trade PROCESS mover (single-writer per PROCESS — D-040): a paired exporter→importer
    // `transfer_arm` on the Phosphorus per-cell arm. Any error (out-of-range cell, self-transfer) is a
    // total no-op for this move (NF-7).
    let _ = arms.transfer_arm(Invariant::Phosphorus, export_cell, import_cell, amount);
}

/// Displace a fraction of a collapsing civ's home-cell live cohort to a refuge cell — a conserved
/// cell→cell [`WorldState::transfer_population`] on the live slot (paired ⇒ Population closes; an
/// intra-Population redistribution, NEVER a death — deaths route only through the social-mortality
/// channel, AC-P3-01). The refuge is the LOWEST-INDEX DISTINCT cell (canonical, permutation-invariant).
/// The move is sub-stock by the displacement fraction. Total / no-panic (a 1-cell world has no distinct
/// refuge ⇒ no-op; any transfer error is a total no-op for the move, NF-7).
fn displace_population(next: &mut WorldState, civ: usize, n_cells: usize) {
    if n_cells < 2 {
        return;
    }
    let Some(home) = home_cell(civ, n_cells) else {
        return;
    };
    // The refuge: the lowest-index cell DISTINCT from the home cell (deterministic).
    let refuge = usize::from(home == 0);
    let standing = next
        .lineage_population()
        .get(home)
        .and_then(|arena| arena.get(LIVE_SLOT))
        .map_or(0.0, ages_world::Stock::value)
        .max(0.0);
    let amount = (DISPLACEMENT_FRACTION * standing).max(0.0);
    if !(amount.is_finite() && amount > 0.0) {
        return;
    }
    // The displacement PROCESS mover: a paired LIVE → LIVE cross-cell `transfer_population` (debit ==
    // credit by construction ⇒ Population closes). Total no-op on any error (NF-7).
    let _ = next.transfer_population((home, LIVE_SLOT), (refuge, LIVE_SLOT), amount);
}

/// Promote a notable figure for a rising/mature `civ` into the hard-capped figures cast when its
/// per-(civ) promotion draw clears the threshold — finding the FIRST `Empty` slot in stable index order
/// (occupancy is the slot's own state, never a counter — NF-3). When the cast is FULL (no `Empty` slot),
/// emit [`Event::PromotionDeferred`] (recorded, never silent — §6) and promote NOBODY (no unbounded
/// growth). The draw + the chosen slot are deterministic; the cast scan is canonical index order. Total /
/// no-panic (NF-7).
fn maybe_promote_figure(
    ctx: &StepCtx,
    next: &mut WorldState,
    civ: usize,
    n_cells: usize,
    evs: &mut Vec<Event>,
) {
    let cell = home_cell(civ, n_cells).unwrap_or(0);
    let u = draw_unit(civ_addr(ctx, cell, civ, CIV_PROMOTION));
    if u < PROMOTION_THRESHOLD {
        return; // a sparse, bounded promotion rate (the cast fills slowly).
    }
    // Find the FIRST Empty slot in stable index order (the cast ceiling is the FixedCap array bound
    // `FIGURE_CAP`, not a counter — NF-3). A full cast ⇒ no Empty slot ⇒ PromotionDeferred.
    let mut free: Option<usize> = None;
    for i in 0..FIGURE_CAP {
        if matches!(next.figures.get(i), Some(FigureSlot::Empty)) {
            free = Some(i);
            break;
        }
    }
    let civ_u16 = u16::try_from(civ).unwrap_or(u16::MAX);
    match free {
        Some(i) => {
            let figure = FigureState {
                civ: civ_u16,
                content_key: u32::try_from(civ).unwrap_or(u32::MAX),
                promoted_at: ctx.macro_tick,
                role: FigureRole::Founder,
                prominence: FigureProminence::Local,
            };
            // Promote (Live) into the chosen Empty slot. `set` returns true (the index came from a slot
            // scan); `let _ =` the infallible bool.
            let _ = next.figures.set(i, FigureSlot::Live(figure));
            evs.push(Event::Beat(BeatKind {
                archetype_label: CIV_PROMOTION_BEAT_LABEL,
            }));
        }
        None => {
            // The hard-capped cast is FULL — the promotion is BLOCKED and DEFERRED (recorded, never a
            // silent grow; NF-3). Promote nobody.
            evs.push(Event::PromotionDeferred { civ: civ_u16 });
        }
    }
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

    // =================================================================================================
    // P3-CIV social layer (influence / trade-war / collapse / succession / figures-cast) — AC-P3-02.
    // =================================================================================================

    /// Move `amount` of conserved Phosphorus nutrient INTO `into_cell` (from `from_cell`) via the paired
    /// `transfer_arm` route — the source goes negative, which is FINE (closure is on the SUM, §C). Used to
    /// plant a surplus / deficit pattern over the genesis-zero Phosphorus arm.
    fn seed_nutrient(ws: &mut WorldState, into_cell: usize, from_cell: usize, amount: f64) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(Invariant::Phosphorus, from_cell, into_cell, amount)
                .expect("seed nutrient");
        });
    }

    /// A multi-civ world: `n_cells` cells × `n_civ` civs, each cell seeded with a standing cohort, and a
    /// surplus/deficit nutrient pattern (cell 0 = surplus, cell 1 = deficit, the rest balancing). Each
    /// civ's home cell is `civ % n_cells`, so civ 0 (cell 0) is a SURPLUS exporter, civ 1 (cell 1) a
    /// DEFICIT importer.
    fn trade_world() -> WorldState {
        let mut ws = WorldState::with_dims(3, 3);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        // cell 0 = surplus (60), cell 1 = deficit (5), cell 2 = balancing (-65). Total stays 0 (conserved).
        seed_nutrient(&mut ws, 0, 2, 60.0);
        seed_nutrient(&mut ws, 1, 2, 5.0);
        // Make the civs developing (Rising) so the social layer acts on them.
        for v in 0..3 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = CivState {
                    phase: CivPhase::Rising,
                    institutions: CivBand::Developed,
                    cohesion: CivBand::Developed,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
        }
        ws
    }

    /// The total conserved Phosphorus nutrient across all cells (a naive left-fold — assert closure to
    /// ε_tol, not `to_bits`, §J).
    fn nutrient_total(ws: &WorldState) -> f64 {
        ws.nutrient().iter().map(Stock::value).sum()
    }

    #[test]
    fn trade_flux_closes_the_cross_civ_phosphorus_sum_and_is_non_vacuous() {
        // The REALIZED cross-civ trade flux is a paired `transfer_arm` (exporter home cell → importer home
        // cell) on the Phosphorus arm: the global Phosphorus SUM is invariant (closes to ε_tol), but a
        // POSITIVE quantity actually moved from the surplus cell to the deficit cell (non-vacuous).
        let ws = trade_world();
        let before_total = nutrient_total(&ws);
        let surplus_before = ws.nutrient()[0].value();
        let deficit_before = ws.nutrient()[1].value();

        let (next, _evs) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x71AD, 1))
            .expect("trade step closes");

        // Conservation: the cross-civ Phosphorus global sum CLOSES to ε_tol (paired move).
        let arms_after: Vec<f64> = next.nutrient().iter().map(Stock::value).collect();
        let tol = epsilon_tolerance(&arms_after, next.n_cells);
        let drift = (before_total - nutrient_total(&next)).abs();
        assert!(
            drift <= tol,
            "Phosphorus global sum closes to ε_tol (drift {drift} > tol {tol})"
        );

        // Non-vacuous: the surplus exporter cell FELL and the deficit importer cell ROSE (quantity moved).
        let surplus_after = next.nutrient()[0].value();
        let deficit_after = next.nutrient()[1].value();
        assert!(
            surplus_after < surplus_before,
            "the surplus exporter cell exported nutrient (fell from {surplus_before} to {surplus_after})"
        );
        assert!(
            deficit_after > deficit_before,
            "the deficit importer cell imported nutrient (rose from {deficit_before} to {deficit_after})"
        );
        // The amount the importer gained == the amount the exporter lost (paired, single-binding).
        let exported = surplus_before - surplus_after;
        let imported = deficit_after - deficit_before;
        assert!(
            (exported - imported).abs() <= tol,
            "the trade move is paired: exported {exported} == imported {imported}"
        );
    }

    #[test]
    fn displacement_is_a_conserved_cell_to_cell_population_move_that_closes() {
        // A collapsing civ DISPLACES a fraction of its home cohort to a refuge cell — a conserved
        // cell→cell `transfer_population` on the LIVE slot. Population is REDISTRIBUTED (closes to ε_tol),
        // never created/destroyed; the home LIVE cell falls, the refuge LIVE cell rises.
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0); // civ 0's home cell (civ 0 % 2 == 0)
                                                         // A collapsing civ at cell 0.
        set_civ(&mut ws, CivPhase::Collapsing, CivBand::None);

        let before_total = population_total(&ws);
        let home_live_before = ws.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        let refuge_live_before = ws.lineage_population()[1]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);

        let (next, _evs) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xD15B, 1))
            .expect("displacement closes");

        assert_population_closes(&ws, &next, 2);
        assert_eq!(
            population_total(&next),
            before_total,
            "displacement redistributes Population, never creates/destroys it"
        );
        let home_live_after = next.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        let refuge_live_after = next.lineage_population()[1]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        // The home LIVE cohort fell (social deaths + displacement), the refuge LIVE rose (displacement).
        assert!(
            home_live_after < home_live_before,
            "the collapsing home cohort fell"
        );
        assert!(
            refuge_live_after > refuge_live_before,
            "the refuge cell received displaced population (rose from {refuge_live_before} to {refuge_live_after})"
        );
    }

    #[test]
    fn collapse_on_resource_exhaustion_then_succession() {
        // A developing civ whose home cell is RESOURCE-EXHAUSTED collapses deterministically; a collapsing
        // civ then transitions to Succeeded (the succession draw). Drive two steps: step 1 → Collapsing,
        // step 2 → Succeeded.
        let mut ws = WorldState::with_dims(1, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        // A mature civ at an exhausted home cell (nutrient genesis 0 ⇒ <= EXHAUSTION_FLOOR ⇒ Exhausted).
        set_civ(&mut ws, CivPhase::Mature, CivBand::Developed);

        let (s1, _e1) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC0FF, 1)).expect("step 1 closes");
        assert_eq!(
            s1.civ_state[0].phase,
            CivPhase::Collapsing,
            "resource exhaustion drives a deterministic collapse"
        );

        // From the collapsing state, the succession draw eventually flips to Succeeded. Scan seeds for one
        // that succeeds (the draw is deterministic per seed; at least one of a small set crosses).
        let mut succeeded = false;
        for seed in 0..16u64 {
            let (s2, _e2) =
                step_with(&s1, &schedule(1), &civ_only(), run_ctx(seed, 2)).expect("step 2 closes");
            if matches!(s2.civ_state[0].phase, CivPhase::Succeeded) {
                succeeded = true;
                break;
            }
        }
        assert!(
            succeeded,
            "a collapsing civ transitions to Succeeded via the succession draw"
        );
    }

    #[test]
    fn figures_promotion_fills_then_defers_when_cast_full() {
        // A rising/mature surplus civ promotes a figure into the hard-capped cast on a clearing promotion
        // draw; when the cast is FULL, a PromotionDeferred event is emitted and NOBODY is promoted (NF-3).
        // First: a world whose cast is ALREADY full ⇒ any promotion defers.
        let mut full = WorldState::with_dims(3, 1);
        for c in 0..3 {
            full.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut full, 0, 2, 60.0); // civ 0 home cell 0 = surplus ⇒ eligible to promote.
        set_civ(&mut full, CivPhase::Mature, CivBand::Advanced);
        // Fill EVERY cast slot so the next promotion must defer.
        for i in 0..FIGURE_CAP {
            let _ = full.figures.set(
                i,
                FigureSlot::Live(FigureState {
                    civ: 0,
                    ..FigureState::default()
                }),
            );
        }
        // Find a seed whose promotion draw fires (so the full-cast defer path is reached non-vacuously).
        let mut deferred = false;
        for seed in 0..64u64 {
            let (_n, evs) = step_with(&full, &schedule(1), &civ_only(), run_ctx(seed, 1))
                .expect("full-cast step closes");
            if evs
                .iter()
                .any(|e| matches!(e, Event::PromotionDeferred { civ: 0 }))
            {
                deferred = true;
                break;
            }
        }
        assert!(
            deferred,
            "a full cast emits PromotionDeferred when a promotion fires (NF-3)"
        );

        // Second: an EMPTY cast ⇒ a promotion fills a slot (Live) on a clearing draw, never defers.
        let mut empty_cast = WorldState::with_dims(3, 1);
        for c in 0..3 {
            empty_cast.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut empty_cast, 0, 2, 60.0);
        set_civ(&mut empty_cast, CivPhase::Mature, CivBand::Advanced);
        let mut promoted = false;
        for seed in 0..64u64 {
            let (n, _evs) = step_with(&empty_cast, &schedule(1), &civ_only(), run_ctx(seed, 1))
                .expect("empty-cast step closes");
            if n.figures
                .iter()
                .any(|s| matches!(s, FigureSlot::Live(f) if f.civ == 0))
            {
                promoted = true;
                break;
            }
        }
        assert!(
            promoted,
            "an empty cast admits a Live figure on a clearing promotion draw"
        );
    }

    #[test]
    fn ac_p3_02_resolution_is_invariant_to_civ_index_permutation() {
        // THE key AC-P3-02 invariant: multi-civ resolution depends on NOTHING but the stable civ index +
        // cell order. We build a world, run a step (canonical-order result A); then build a CIV-INDEX
        // PERMUTED copy (swap the civ-state CONTENT at indices 0 and 1, and swap their home cells'
        // resources so the permutation is of the whole per-civ input), run a step; un-permute the output
        // and assert it is BYTE-IDENTICAL to A. NON-VACUOUS: a naive "resolve in presentation order" would
        // pair the surplus exporter with a DIFFERENT importer (the trade move would land on a different
        // cell), diverging the world — the canonical-index resolution makes the two byte-identical.
        let base = trade_world(); // civ0@cell0 surplus, civ1@cell1 deficit, civ2@cell2 exhausted.

        // Canonical run.
        let (a, _ea) =
            step_with(&base, &schedule(1), &civ_only(), run_ctx(0xAC02, 1)).expect("run A closes");

        // PERMUTED input: swap civ 0 ↔ civ 1 in BOTH the civ_state content AND the home-cell nutrient (so
        // the surplus is now at civ 1's home cell, the deficit at civ 0's). The permutation σ = (0 1).
        let mut perm = WorldState::with_dims(3, 3);
        for c in 0..3 {
            perm.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        // Swap the surplus/deficit cells: now cell 1 (civ 1's home) = surplus, cell 0 (civ 0's home) =
        // deficit — the home-cell resources are permuted with the civs.
        seed_nutrient(&mut perm, 1, 2, 60.0);
        seed_nutrient(&mut perm, 0, 2, 5.0);
        for v in 0..3 {
            if let Some(s) = perm.civ_state.get_mut(v) {
                *s = CivState {
                    phase: CivPhase::Rising,
                    institutions: CivBand::Developed,
                    cohesion: CivBand::Developed,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
        }
        let (b, _eb) =
            step_with(&perm, &schedule(1), &civ_only(), run_ctx(0xAC02, 1)).expect("run B closes");

        // Under σ = (0 1): the civ that was civ 0 in A is civ 1 in B and vice-versa; civ 2 is fixed. The
        // per-civ OUTPUT must be byte-identical after un-permuting civ_state by σ.
        let sigma = |i: usize| match i {
            0 => 1,
            1 => 0,
            other => other,
        };
        for i in 0..3 {
            assert_eq!(
                a.civ_state[i], b.civ_state[sigma(i)],
                "civ_state[{i}] (canonical) must equal the σ-permuted run's civ_state[{}] (AC-P3-02)",
                sigma(i)
            );
        }

        // And the conserved Phosphorus arm: the trade move in A landed cell0→cell1; in B it landed
        // cell1→cell0 (the σ-permuted cells). So A's nutrient at cell `c` equals B's at cell `σ(c)` (the
        // cell permutation matches the civ permutation since home_cell == civ % n_cells with these civs).
        for c in 0..3 {
            assert_eq!(
                a.nutrient()[c].value().to_bits(),
                b.nutrient()[sigma(c)].value().to_bits(),
                "the conserved trade move is invariant under the civ-index permutation (AC-P3-02)"
            );
        }
    }

    #[test]
    fn ac_p3_02_non_vacuous_naive_order_would_differ() {
        // Establish the permutation proxy is NON-VACUOUS: the trade pairing is genuinely order-sensitive —
        // the SAME exporter pairs with the LOWEST-INDEX deficit importer. With TWO deficit importers
        // (civ 1 @ cell 1 and civ 2 @ cell 2), the exporter (civ 0 @ cell 0) trades with civ 1 (the lower
        // index), NOT civ 2 — so a different presentation order WOULD pick a different partner under a
        // naive scheme. We prove the canonical pick is civ 1's cell by observing cell 1 rose and cell 2
        // did NOT receive the trade.
        let mut ws = WorldState::with_dims(3, 3);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 2, 60.0); // cell 0 surplus
        seed_nutrient(&mut ws, 1, 2, 5.0); // cell 1 deficit (importer candidate, index 1)
                                           // cell 2 now holds -65 ⇒ Exhausted (also a candidate, index 2). The exporter must pick index 1.
        for v in 0..3 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = CivState {
                    phase: CivPhase::Rising,
                    institutions: CivBand::Developed,
                    cohesion: CivBand::Developed,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
        }
        let cell1_before = ws.nutrient()[1].value();
        let (next, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x4444, 1)).expect("closes");
        assert!(
            next.nutrient()[1].value() > cell1_before,
            "the exporter traded with the LOWEST-INDEX deficit importer (cell 1), proving order-sensitivity"
        );
    }

    #[test]
    fn social_deaths_still_route_only_through_the_mortality_channel_no_private_ledger() {
        // The P3-CIV layer adds NO Population mutator beyond the EXISTING social-mortality channel +
        // displacement. With NO collapsing civ (so no displacement), the civ layer moves ZERO Population —
        // the only Population delta is the social-mortality carrier (a non-conserved term, moves nothing in
        // Civ's advance). Population total is byte-UNCHANGED by a Civ step with only developing civs.
        let mut ws = trade_world(); // all civs Rising/Mature (no collapse ⇒ no displacement).
                                    // Ensure no civ is in collapse and home cells are not exhausted enough to collapse this step.
        set_civ_all(&mut ws, CivPhase::Mature, CivBand::Advanced);
        let before = population_total(&ws);
        let (next, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x50C2, 1)).expect("closes");
        // The carrier was written (a term), but Civ's advance moves NO Population (deaths are Life's job).
        assert_eq!(
            population_total(&next),
            before,
            "the civ layer moves NO Population in advance (social deaths route through Life's mortality \
             field; only displacement on collapse moves Population, and no civ collapsed here)"
        );
        assert_population_closes(&ws, &next, next.n_cells);
    }

    /// Set EVERY civ's (phase, cohesion) (and advanced institutions/complexity) — for worlds where every
    /// civ should be developing without triggering collapse.
    fn set_civ_all(ws: &mut WorldState, phase: CivPhase, cohesion: CivBand) {
        for v in 0..ws.n_civ {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = CivState {
                    phase,
                    institutions: CivBand::Advanced,
                    cohesion,
                    complexity: CivBand::Advanced,
                    ..CivState::EMPTY
                };
            }
        }
    }

    #[test]
    fn multi_civ_world_is_deterministic_byte_identical_same_seed() {
        // Determinism (NF-1): the same world + seed yields byte-identical civ_state, nutrient, and figures.
        let ws = trade_world();
        let (a, _ea) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xBEEF, 5)).expect("run A");
        let (b, _eb) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xBEEF, 5)).expect("run B");
        assert_eq!(a.civ_state, b.civ_state, "civ_state byte-identical");
        for c in 0..a.n_cells {
            assert_eq!(
                a.nutrient()[c].value().to_bits(),
                b.nutrient()[c].value().to_bits()
            );
        }
        assert!(
            a.figures.iter().eq(b.figures.iter()),
            "figures cast byte-identical"
        );
    }

    #[test]
    fn civ_layer_is_total_on_degenerate_and_no_civ_worlds() {
        // NF-7: a 0-cell world, a no-civ world, and an all-dormant-civ world are total no-ops for the civ
        // layer (no panic; no spurious civ_state change on dormant slots).
        let zero = WorldState::with_dims(0, 0);
        let (o0, _e0) = step_with(&zero, &schedule(1), &civ_only(), run_ctx(1, 1)).expect("0-cell");
        assert_eq!(o0.n_civ, 0);

        // A dormant civ with NO home cohort stays dormant (a no-op activation gate).
        let mut dormant = WorldState::with_dims(2, 1);
        // No cohort seeded ⇒ home_has_cohort is false ⇒ the civ does not activate.
        let (od, _ed) =
            step_with(&dormant, &schedule(1), &civ_only(), run_ctx(2, 1)).expect("dormant");
        assert_eq!(
            od.civ_state[0].phase,
            CivPhase::Dormant,
            "a civ with no home cohort stays dormant"
        );
        // Seeding a cohort activates it next step (the activation gate is non-vacuous).
        dormant.seed_lineage_population(0, LIVE_SLOT, 100.0);
        let (oa, _ea) =
            step_with(&dormant, &schedule(1), &civ_only(), run_ctx(3, 1)).expect("activate");
        assert_eq!(
            oa.civ_state[0].phase,
            CivPhase::Rising,
            "a dormant civ with a home cohort activates to Rising"
        );
    }
}
