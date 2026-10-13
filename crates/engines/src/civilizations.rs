//! Engine 9 (CONCEPTUAL) / REGISTER `const ID = 10` — the **Civilizations** engine (Fast tier), M5/P3,
//! BACKLOG `P3-CIV` + `P3D-CIV-DEEPEN`, M5-PLAN §2, DECISIONS D-039/D-041/D-044. The engine carries: the
//! Civilizations↔Life **social-mortality named-term interface contract** (AC-P3-01), the multi-civ social
//! layer (influence / trade-vs-war / collapse / succession / figures-cast, AC-P3-02), and the M5-DEEPEN
//! Wave-1 deepening (this task, `P3D-CIV-DEEPEN`):
//!
//! * **(F-M5-3)** Territory is a per-(cell, civ) area-normalized NON-conserved INFLUENCE FIELD
//!   ([`WorldState::influence`], `0..=INFLUENCE_LEVEL_MAX`, D-044) advanced by a TOTAL-PRESERVING
//!   cell-to-cell gradient FLUX: surplus BEHIND the frontier drives advance, scarcity AHEAD checks it,
//!   sign/shape mind-type- and mobility-conditioned, may travel the trade-route link. The gradient move
//!   debits and credits ONE bound binding (transport-conservative — a civ's field total changes ONLY via
//!   the explicit surplus/scarcity SEED driver, never via the transport). It is NON-conserved (D-044): NO
//!   new `Invariant`, NO new arm, `conserved_arm_magnitudes()` is BYTE-IDENTICAL.
//! * **(F-M5-4)** A TRADE outcome ALSO moves KNOWLEDGE-GRAPH NODES between the two peoples' arenas (a
//!   deterministic canonical content-key-order node flow along the contact link via [`ages_science::graph`]
//!   ops over `next.knowledge` — NON-conserved, NO `transfer_*`), ALONGSIDE the existing Phosphorus
//!   `transfer_arm`.
//! * **(F-M5-5)** Collapse is a MULTI-PRESSURE stress-vs-resilience model (famine / war / stagnation /
//!   zealotry / plague[Life disease] / resource-exhaustion[true per-cell mineral stock] / disaster[impact /
//!   LIP path] vs resilience = surplus reserve + cohesion/complexity + belief-flexibility); only COMPOUNDING
//!   pressure collapses. At collapse it WRITES the four named scalars into [`WorldState::collapse`]: SEVERITY
//!   (accumulated stress-vs-resilience ratio), SURVIVOR FRACTION (post/pre population in vacated cells from
//!   the conserved Life reservoir AFTER mortality), the RANKED DOMINANT-PRESSURE VECTOR (pressures ordered
//!   by accumulated stress, ties by fixed enum order), and FINAL POPULATION — read downstream by Knowledge's
//!   inheritance partition.
//! * **(F-M5-7)** Per-civ-PAIR STANDING-RELATIONS are a leaky accumulator ([`WorldState::standing_relations`],
//!   `0..=STANDING_RELATIONS_MAX`, genesis-NEUTRAL): warms with trade, cools with war, drains toward neutral
//!   on lapse, STEP-SIZE-INDEPENDENT, one stance per directional pair — READ back as a TILT on subsequent
//!   encounters (never overriding the resource+distance reading).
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
use ages_engine::{Engine, EngineSet, EngineSetError, Grid, RateClass, Reservoirs, StepCtx};
use ages_numerics::{accumulate, draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, BeliefIntensity, CivBand, CivPhase, CivState, CollapseScalar, CollapseSeverity,
    ConfirmationState, ContentKey, Event, FigureProminence, FigureRole, FigureSlot, FigureState,
    FinalPopulation, Invariant, LifeExpectancyBand, MindType, Node, PressureKind, QualBand,
    QualSign, StepError, SurplusReserveBand, SurvivorFraction, WorldState, CAUSE_COHESION_FRACTURE,
    CAUSE_COMPOUNDING_PRESSURE, CAUSE_DYNASTY, CAUSE_NONE, CAUSE_RESOURCE_DEFICIT,
    CAUSE_RESOURCE_EXHAUSTION, CAUSE_SUCCESSION, CAUSE_WAR, CIV_CEILING, CIV_ELITE_MAX, FIGURE_CAP,
    FOUNDING_TICK_UNFOUNDED, INFLUENCE_LEVEL_MAX, NO_SUBJECT_CIV, N_PRESSURES,
    STANDING_RELATIONS_MAX, STANDING_RELATIONS_NEUTRAL,
};

mod breakaway;
mod cohesion;
mod lifecycle;
mod war;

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
    /// `purpose_tag` for the stochastic trade-vs-war draw (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL
    /// richness seam). The trade-vs-war decision is DETERMINISTIC in committed cohesion at the neutral
    /// lever (`civ_stochastic_seam_strength == 0`); when the lever > 0 this PRE-RESERVED draw MODULATES the
    /// borderline-cohesion cutoff so a civ sometimes trades, sometimes wars (seed-addressed, NF-1). Pinned
    /// at draw-schema v2 (consuming the pre-reserved tag adds no new coordinate — no draw-schema bump).
    pub(super) const CIV_TRADE_WAR: u16 = 1;
    /// `purpose_tag` for the stochastic collapse-timing draw (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL
    /// richness seam). Collapse is DETERMINISTIC in committed resource/cohesion at the neutral lever
    /// (`civ_stochastic_seam_strength == 0`); when the lever > 0 this PRE-RESERVED draw MODULATES the
    /// borderline-deficit collapse onset so a stressed civ collapses a little earlier/later (seed-addressed,
    /// NF-1). Pinned at draw-schema v2 (consuming the pre-reserved tag adds no new coordinate — no bump).
    pub(super) const CIV_COLLAPSE: u16 = 2;
    /// `purpose_tag` RESERVED for a future stochastic succession draw (P3-CIV). The collapse→succession
    /// transition is DETERMINISTIC in committed content today (a pure function of the civ's committed
    /// retained-institutions band — `SUCCESSION_INSTITUTION_BAND` — so the `phase` output travels with a
    /// civ-index relabel, AC-P3-02 / D-041(A)), so the tag is pinned but UNUSED. Demoted from a live draw
    /// to a reserved seam (the SAME pattern as influence/trade-war/collapse) to make succession
    /// content-equivariant; the coordinate is preserved (DrawAddr schema stability, NF-1 / §B).
    #[allow(dead_code)]
    pub(super) const CIV_SUCCESSION: u16 = 3;
    /// `purpose_tag` for the figures-cast promotion draw (P3-CIV). Consumed by `maybe_promote_figure`.
    pub(super) const CIV_PROMOTION: u16 = 4;
    /// `purpose_tag` for the social-mortality term (P3-CIV-LIFE-MORTALITY). The term is a deterministic
    /// threshold (no draw), so the tag is pinned but NOT consumed by production code.
    #[allow(dead_code)]
    pub(super) const CIV_SOCIAL_MORTALITY: u16 = 5;
    /// `purpose_tag` for the R5 CIVILIZATION-EMERGENCE soft-hazard draw (M7E-CIV-EMERGENCE — the FINAL
    /// emergence-ladder rung). The per-cell `civ_emergence_hazard` accumulator is fired against this
    /// per-cell draw to allocate a new Dormant civilization slot (`emerge_civilization`). The whole
    /// emergence draw set was reserved at `draw_schema_version == 2` (M7E-SCHEMA); this is the LOCAL
    /// definition of THIS rung's tag (no draw-schema bump). Next free index after `CIV_SOCIAL_MORTALITY`.
    pub(super) const CIV_EMERGENCE: u16 = 6;
}
use purpose_tags::{CIV_COLLAPSE, CIV_EMERGENCE, CIV_PROMOTION, CIV_TRADE_WAR};
#[cfg(test)]
use purpose_tags::{CIV_INFLUENCE, CIV_SOCIAL_MORTALITY, CIV_SUCCESSION};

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

/// The [`WorldState::civ_elite`] level at/above which an over-large extractive elite ERODES social
/// cohesion INDEPENDENT of resource status (cliodynamic elite-overproduction → internal fracture). Set
/// below [`CIV_ELITE_MAX`] (8) so a sustained-surplus civ accumulates elites for several steps before
/// the structural-demographic strain begins to bite — a slow secular pressure, not an instant penalty.
/// PROVISIONAL.
const CIV_ELITE_THRESHOLD: u8 = 6;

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

// --- R5 (M7E-CIV-EMERGENCE) provisional hazard constants (D-006 — DIRECTIONALLY sensible, NOT
//     P5-calibrated; the binding scarcity is the `civ_emergence_rate` lever, NOT these shapers).
//     ★ The civ-emergence MAINTENANCE FLOOR + surplus SCALE (formerly the engine consts
//     `CIV_EMERGENCE_MAINTENANCE_FLOOR`/`CIV_EMERGENCE_SURPLUS_SCALE`, both pinned to the 50.0
//     `SURPLUS_THRESHOLD`) were PROMOTED to sanctioned GPP-scale levers at M7-CIV-SURPLUS-GPP (D-094
//     GAP A) when the EMERGENCE surplus proxy was re-wired off the always-empty `nutrient()` onto the
//     populated `gpp` (D-093). They now live in the constants table + the `WorldState` mirrors
//     `civ_emergence_maintenance_floor` (0.19) / `civ_emergence_surplus_scale` (0.05), read by
//     `civ_emergence_surplus_gain`. The collapse/trade `SURPLUS_THRESHOLD` (50.0, Phosphorus scale) is
//     a SEPARATE band edge that STAYS — see `home_resource`. ---

/// The FRACTION of an exporter's home-cell surplus moved per step as a cross-civ TRADE flux (a paired
/// `transfer_arm` on the Phosphorus per-cell arm, exporter home cell → importer home cell). Small +
/// bounded so a single step never exhausts the exporter; positivity is still the scheduler's concern via
/// the trade leg riding the EXISTING arm (no clamp — the move is sub-stock by the fraction). PROVISIONAL.
const TRADE_FRACTION: f64 = 0.1;
/// The bounded REPRIEVE WINDOW for the M75-STOCHASTIC-SEAMS (D-101) borderline-collapse seam: the maximum
/// fraction of borderline-collapse steps the seam draw can DEFER at full `civ_stochastic_seam_strength`
/// (reprieve probability = `strength · CIV_COLLAPSE_SEAM_REPRIEVE`). Bounded `< 1` so even at full strength
/// a borderline civ still collapses on most steps (the clear-cut Exhausted/None-cohesion drivers always
/// bind as the deficit deepens), giving collapse-TIMING variety without ever PREVENTING collapse. PROVISIONAL.
const CIV_COLLAPSE_SEAM_REPRIEVE: f64 = 0.5;

/// The SUCCESSION recovery band edge: a Collapsing civ transitions to `Succeeded` once its COMMITTED
/// retained-institutions band clears this threshold (`band_rank(institutions) >= SUCCESSION_INSTITUTION_BAND`
/// ⇒ `Developed`) — a deterministic function of committed content (F-M5W2b-C1/C6), NO draw. Provisional
/// (labelled, NOT P5-calibrated); a successor re-forms from the wreckage only where enough institutional
/// continuity survived. Distinct from the former trade-decision threshold (it no longer overloads the
/// trade gate, C6).
const SUCCESSION_INSTITUTION_BAND: u8 = 2; // == band_rank(CivBand::Developed)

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
/// Beat archetype label for a cross-civ WAR beat (a low-cohesion surplus exporter raids rather than
/// trades — no conserved transfer; the conflict's mortality already routes through the social-mortality
/// channel via reduced cohesion). Distinct from `CIV_DEVELOPMENT_BEAT_LABEL` (F-M5W2b-C5: the war branch
/// previously mislabelled itself a development beat). PROVISIONAL (frozen at P4).
const CIV_WAR_BEAT_LABEL: u16 = 0x5104;

// --- P3D-CIV-DEEPEN constants (M5-DEEPEN Wave 1; F-M5-3/4/5/7). These CONSTANTS + the engine's own maps
//     are RATIONAL (no transcendental, NF-1) — EXCEPT the leaky accumulators (the standing-relations stance
//     and the civ-emergence hazard), which route through `ages_numerics::accumulate`, the ONE sanctioned
//     transcendental-equivalent (it calls `exp`/`exp_m1`; see that module's NF-1 note + same-build
//     determinism scope). All bands/levels are bounded coarse buckets (anti-omniscience). ---

/// The per-step INFLUENCE FLUX rate cap (F-M5-3): the maximum per-(cell,civ) influence LEVEL a single
/// gradient move may transport between two adjacent cells in one firing (a saturating one-level step — the
/// frontier advances/recedes ONE level per firing, never a jump). PROVISIONAL. The flux is TOTAL-PRESERVING
/// (D-044): debit and credit share ONE bound binding, so a civ's field total changes ONLY via the explicit
/// surplus/scarcity DRIVER (the SEED below), never via the transport itself.
const INFLUENCE_FLUX_STEP: u8 = 1;
/// The per-step influence SEED (F-M5-3 driver): the influence LEVEL a SURPLUS home cell injects into the
/// per-civ field per firing (the explicit non-conserved driver — the ONLY way a civ's field total grows).
/// A SCARCITY (Exhausted) home cell DRAINS the same magnitude (the field total falls). Saturating one-level
/// step. PROVISIONAL. This is the legitimate non-conservation of the area-normalized field (D-044): the
/// gradient TRANSPORT preserves the total; the surplus/scarcity SEED is the sole total-changing term.
const INFLUENCE_SEED_STEP: u8 = 1;

/// TECH-EXPAND — the hard cap on the tech-lifted surplus influence-seed step ([`influence_seed_step`]). An
/// advanced civ can inject up to this many influence levels per firing at a surplus home (vs the base
/// [`INFLUENCE_SEED_STEP`] of 1); kept modest so expansion is faster, not instantaneous. PROVISIONAL.
const MAX_SEED_STEP: u8 = 3;

/// TECH-EXPAND — the half-saturation breadth `K` in the trade-volume ramp `breadth/(breadth + K)`
/// ([`trade_mult`]): a civ with ~K realized capabilities trades at half the `tech_expansion_lift` lift.
/// PROVISIONAL.
const EXPANSION_BREADTH_HALF: f64 = 8.0;

/// TECH-EXPAND — the cap on the trade-volume multiplier, keeping the conserved trade move SUB-STOCK
/// (`TRADE_FRACTION 0.1 · mult ≤ 0.5 < 1` ⇒ positivity holds without a clamp). PROVISIONAL.
const TRADE_MULT_CAP: f64 = 5.0;

/// The per-war TERRITORIAL-CONQUEST step (P3-CIV DEEPEN): the influence LEVEL a victorious raider
/// ANNEXES from its victim at the victim's home cell on a war encounter. The seizure is a true cross-civ
/// TRANSFER of the influence field — the loser's territory level falls by exactly what the winner's
/// rises (the winner clamped at [`ages_world::INFLUENCE_LEVEL_MAX`], the loser floored at 0) — so a war
/// REDRAWS the map rather than minting or erasing influence. NON-conserved field (D-044: no `Stock`, no
/// arm), bounded one level/war. PROVISIONAL.
const INFLUENCE_CONQUEST_STEP: u8 = 1;

/// TECH-WAR — the hard cap on how many influence levels a single war can seize once the raider's
/// technological advantage is folded in ([`conquest_step`]). A tech-dominant attacker can overrun up to
/// this many levels in one encounter (vs the base [`INFLUENCE_CONQUEST_STEP`] of 1); kept well under
/// [`ages_world::INFLUENCE_LEVEL_MAX`] (8) so conquest is decisive but never total in a single step.
/// PROVISIONAL.
const MAX_CONQUEST_STEP: u8 = 3;

/// The "founded fresh — no dynastic predecessor" sentinel for a [`WorldState::civ_predecessor`] entry —
/// a local mirror of `ages_world::NO_CIV_PREDECESSOR` (`u16::MAX`, which is not re-exported at the crate
/// root). A real predecessor index is `< CIV_CEILING` ≪ `u16::MAX`, so it never collides. Used by the
/// (#41) DYNASTIC-INHERITANCE gate to distinguish a successor from a fresh founding.
const NO_CIV_PREDECESSOR: u16 = u16::MAX;

/// The per-pair STANDING-RELATIONS leaky-accumulator WARMING step on a trade encounter (F-M5-7): the
/// per-unit-time rate at which a pair's stance rises toward [`STANDING_RELATIONS_MAX`] on cooperation.
/// A RATE (per unit time), integrated over `dt` — STEP-SIZE-INDEPENDENT (the accumulator composes the same
/// over n steps of dt as 1 step of n·dt, within the rounding of the bounded `u8` band). PROVISIONAL.
const STANDING_WARM_RATE: f64 = 2.0;
/// The per-pair standing-relations COOLING step on a war encounter (F-M5-7): the per-unit-time rate the
/// stance falls toward 0 (hostility) on conflict. A RATE, integrated over `dt`. PROVISIONAL.
const STANDING_COOL_RATE: f64 = 2.0;
/// The per-pair standing-relations LEAK rate toward neutral on a LAPSE (no encounter this step, F-M5-7): the
/// per-unit-time rate a stance drains back toward [`STANDING_RELATIONS_NEUTRAL`] when neither warmed nor
/// cooled (relations decay toward indifference absent contact). A RATE, integrated over `dt`. PROVISIONAL.
/// All three rates are INTEGER-per-unit-time so the bounded-`u8` accumulator composes step-size-independently
/// for any `dt` whose `rate·dt` is integral (the production schedule + the n=2/dt=0.5 halving the test uses).
const STANDING_LEAK_RATE: f64 = 1.0;

/// Beat archetype label for a cross-civ knowledge-transfer beat (F-M5-4 — a trade outcome ALSO moved
/// knowledge-graph nodes between the two peoples' arenas). PROVISIONAL (frozen at P4).
const CIV_KNOWLEDGE_TRADE_BEAT_LABEL: u16 = 0x5105;

/// Beat archetype label for a STANDING-RELATIONS WARM-band crossing (BEATS-EMIT): a directed civ-pair's
/// leaky stance accumulator FIRST rises across the allied edge (`NEUTRAL + MAX/4`) — the two peoples reach
/// a standing PEACE / alliance (the warm half of the contact/peace/standing-change beat the §G audit names
/// as missing). Emitted ONCE per upward crossing (gated on prev-below / next-at-or-above), DISTINCT from the
/// per-firing trade/knowledge beats. PROVISIONAL (frozen at P4).
const CIV_RELATIONS_WARM_BEAT_LABEL: u16 = 0x5106;
/// Beat archetype label for a STANDING-RELATIONS COOL-band crossing (BEATS-EMIT): a directed civ-pair's
/// stance FIRST falls across the hostile edge (`NEUTRAL - MAX/4`) — relations sour into standing hostility
/// (the cool half of the standing-change beat). Emitted ONCE per downward crossing (prev-above / next-at-or-
/// below). DISTINCT from `CIV_WAR_BEAT_LABEL` (a single war encounter): this marks the accumulated band
/// transition, not the per-firing raid. PROVISIONAL (frozen at P4).
const CIV_RELATIONS_COOL_BEAT_LABEL: u16 = 0x5107;
/// Beat archetype label for a DYNASTIC SUCCESSION (P3-CIV DEEPEN): a NEW civ emerges on a cell where an
/// already-FALLEN (Collapsing/Succeeded) civ was homed — "Babylon rose where Sumer had been"
/// (REQUIREMENTS L2266). DISTINCT from `CIV_SUCCESSION_BEAT_LABEL` (a single civ SLOT recovering its own
/// collapse in place): this marks a GENUINELY NEW civilization inheriting a fallen predecessor's place,
/// recorded as the `WorldState::civ_predecessor` dynastic link. Emitted ONCE, at the successor's
/// emergence. PROVISIONAL (frozen at P4).
const CIV_DYNASTY_BEAT_LABEL: u16 = 0x5108;
/// Beat archetype label: a civ pair goes to war (`BeatKind::civ_pair`, V1 civ-detail port, D-136).
const CIV_WAR_DECLARED_BEAT_LABEL: u16 = 0x5109;
/// Beat archetype label: a battle in an ongoing war flips a contested cell (D-136).
const CIV_BATTLE_BEAT_LABEL: u16 = 0x510A;
/// Beat archetype label: a civ pair at war makes peace (D-136).
const CIV_PEACE_BEAT_LABEL: u16 = 0x510B;
/// Beat archetype label: a child civ breaks away from its parent (`object_civ` = parent, D-136).
const CIV_BREAKAWAY_BEAT_LABEL: u16 = 0x510C;
/// Beat archetype label: an allied pair's standing cools out of alliance (D-136).
const CIV_ALLIANCE_DISSOLVED_BEAT_LABEL: u16 = 0x510D;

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
    fn worst_social_mortality(prev: &WorldState, war: &[f64]) -> Option<(f64, f64)> {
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
            let war_frac = war.get(cell).copied().unwrap_or(0.0);
            let rate = social_mortality_rate(prev, cell, n_civ, standing, war_frac);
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

    /// The committed Population arm BALANCES paired with [`CivilizationsEngine::propose_fluxes`] when
    /// feeding [`ages_schedule::plan_step_with_fluxes`] (the AC-P1-02b analogue). The social-death
    /// [`Flux`] is on the live-cohort arm ([`LIVE_SLOT`], index 0), so `balances[0]` is the standing stock
    /// the positivity probe projects against (`standing + (-rate)·dt >= 0`). A PURE function of `prev`.
    /// Empty when no over-mortality social rate is proposed.
    ///
    /// CLEANUP-DEAD-PUB (D-127): demoted from `pub` to a `#[cfg(test)]` test-only helper — the production
    /// step drives admissibility through `plan_step`, not this balance vector (no production caller, audit
    /// §A), but the flagship AC-P3-01 step-shrink test builds it end-to-end, so it is kept as a private
    /// test constructor (coverage preserved, production surface removed) rather than deleted.
    #[cfg(test)]
    #[must_use]
    fn social_mortality_arm_balances(prev: &WorldState) -> Vec<f64> {
        match Self::worst_social_mortality(prev, &[]) {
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
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        let n = next.n_cells;
        let n_civ = prev.n_civ;
        let dt = if ctx.dt.is_finite() {
            ctx.dt.max(0.0)
        } else {
            0.0
        };
        // The war rate is a per-macro-tick intent but Life debits the carrier on every Fast firing, so
        // split it across the `n_sub` firings; `propose_fluxes` keeps the whole-tick rate (D-136).
        let per_firing = 1.0 / f64::from(sched.n_sub.max(1));
        let war: Vec<f64> = war::casualty_field(prev, ctx.grid)
            .into_iter()
            .map(|r| r * per_firing)
            .collect();
        for cell in 0..n {
            // The committed standing live cohort + civ cohesion → the social-death RATE. Read from `prev`
            // (the committed state); the carrier is written into `next` (the disjoint new state). The
            // realized AMOUNT over the step is `rate·dt` clamped to the standing stock (it never exceeds
            // the cohort — the over-depletion case is resolved upstream by the `propose_fluxes` shrink).
            let standing = standing_at(prev, cell);
            let war_frac = war.get(cell).copied().unwrap_or(0.0);
            let rate = social_mortality_rate(prev, cell, n_civ, standing, war_frac);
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
        // The trade-vs-war layer records TERRITORIAL CONQUESTS (a winning raider annexes a step of its
        // victim's home territory) into this buffer — decided ONCE here against committed `prev` (so the
        // stochastic-seam draw is consumed exactly once) and APPLIED to `next.influence` AFTER PHASE 3,
        // which rebuilds the field from `prev` and would otherwise clobber a write made here.
        let mut conquests: Vec<Conquest> = Vec::new();
        // V1 civ-detail port (D-136): the named collapse-reason clocks run first so a completed streak
        // collapses the civ through `resolve_civ_layer`'s own collapse path; then continuous cohesion,
        // then multi-tick wars (after the standing-relations pass inside `resolve_civ_layer`; their cell
        // flips join `conquests`).
        let reasons = lifecycle::collapse_reasons(ctx, prev, next);
        resolve_civ_layer(ctx, prev, next, arms, evs, &mut conquests, &reasons);
        cohesion::drift(ctx, prev, next, sched.n_sub);
        war::pass(ctx, prev, next, evs, &mut conquests);

        // PHASE 3 — the per-(cell, civ) INFLUENCE FIELD (F-M5-3 / D-044). A TOTAL-PRESERVING cell-to-cell
        // gradient FLUX (surplus behind the frontier drives advance, scarcity ahead checks it) plus the
        // explicit surplus/scarcity SEED (the SOLE per-civ-total-changing term). NON-conserved (no
        // `transfer_*`, no new arm — `conserved_arm_magnitudes()` byte-identical, D-044). Resolved in
        // CANONICAL civ-index then stable cell order, reading the COMMITTED `prev.influence` and writing the
        // disjoint `next.influence` (read-old/write-new, D-041 R2). Keeps the coarse `next.civ_state[civ]
        // .influence_level` summary CONSISTENT with the field (no harness enforces it — Civ OWNS it, L57).
        advance_influence_field(ctx, prev, next);

        // PHASE 3b — TERRITORIAL CONQUEST: apply the wars' territorial seizures to the JUST-REBUILT
        // `next.influence` (after PHASE 3, so they survive the read-old/write-new field rebuild). Each
        // seizure transfers one influence level from the loser to the winner at the loser's home cell —
        // a war REDRAWS the map. NON-conserved field (D-044). A no-war step leaves the buffer empty (no-op).
        apply_territorial_conquest(next, &conquests, n, n_civ);

        // PHASE 4 — the R5 CIVILIZATION-EMERGENCE soft hazard (M7E-CIV-EMERGENCE — the FINAL emergence-
        // ladder rung). A per-cell leaky-accumulator (closed-form `accumulate`, sub-step invariant
        // AC-MR-00) whose SOURCE is a SUSTAINED energy/biomass surplus-ABOVE-maintenance over the
        // (proto-)influence territory, gated on a MIND-BEARING cohort (`prev.mind_type[cell] != None` —
        // the R4 order parameter). On a fire it allocates a Dormant civ slot via the SOLE `n_civ` grower
        // `emerge_civilization`; the EXISTING Dormant->Rising machine rises it next step. Additive behind
        // the lever (D-075 OD-7): at `civ_emergence_rate == 0` (every `with_dims` world) the phase
        // early-returns touching NO accumulator + consuming NO new-tag draw ⇒ byte-identical. NON-conserved
        // (`n_civ` growth + the SoA resize are non-conserved, D-040/D-044; the accumulator is a D-044
        // internal order parameter — `conserved_arm_magnitudes()` stays byte-identical, NO new arm).
        advance_civ_emergence(ctx, prev, next, evs);

        // V1 civ-detail port (D-136): breakaway runs LAST so a child founded here sees the fully
        // resolved parent territory.
        breakaway::pass(ctx, prev, next, evs);
        Ok(())
    }

    /// Declare Civilizations' social-mortality outflow as a proposed [`Flux`] (the admissibility wiring —
    /// the AC-P1-02b analogue for social deaths). A PURE function of the COMMITTED `prev`: it derives the
    /// BINDING cell's social-death RATE ([`CivilizationsEngine::worst_social_mortality`]) — the SAME rate
    /// `advance` integrates into the carrier — and reports it as a NEGATIVE additive [`Flux`]
    /// ([`CivilizationsEngine::social_mortality_flux`]) on the live-cohort Population arm. It reads no
    /// `arms` handle, mutates nothing, moves no Population.
    ///
    /// When paired with the standing-stock balances and fed to
    /// [`ages_schedule::plan_step_with_fluxes`]: if the integrated outflow `rate·dt` would exceed the
    /// standing stock, [`ages_conserve::admissible`] reports
    /// [`ages_conserve::Admissibility::WouldGoNegative`] and the scheduler SHRINKS `dt` so the projected
    /// Population stays non-negative — social deaths shrink the step, never clamp it. A benign (healthy
    /// civ) committed state yields a small rate that does NOT exceed the stock at the base step ⇒ no
    /// shrink (non-vacuous). At most ONE flux (the binding cell) is reported ⇒ the flux `Vec` order is
    /// trivially fixed (AC-P1-05 determinism).
    fn propose_fluxes(&self, prev: &WorldState, ctx: &StepCtx) -> Vec<Flux> {
        let war = war::casualty_field(prev, ctx.grid);
        match Self::worst_social_mortality(prev, &war) {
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

/// Map any input to a finite, non-negative value (`NaN` / `∞` → `0.0`). Keeps the R5 hazard maps TOTAL
/// (NF-7) — an infinite input must not produce a `NaN` ratio or escape a bounded threshold test.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// The R5 civ-emergence hazard SOURCE-GAIN ∈ [0, 1) from the SUSTAINED energy/biomass surplus ABOVE
/// MAINTENANCE over the (proto-)influence territory (REQUIREMENTS L2223-2228 — civilizations arise from
/// PLENTY). The "surplus" proxy is the home-cell GPP (gross primary productivity, `prev.gpp[cell]` — the
/// POPULATED per-cell productivity signal Life writes, ~0.2 on a sustained biosphere). This is the D-094
/// GAP A / D-093 re-wire: the EMERGENCE proxy formerly read the per-cell Phosphorus `nutrient()`, which
/// is IDENTICALLY ~0 across the real 64-cell census (genesis-zero, never rises) — so against the (then
/// hardcoded 50.0) maintenance floor `s ≡ 0 ⇒ gain ≡ 0 ⇒ r̄ ≡ 0` and NO civ EVER emerged at ANY
/// `civ_emergence_rate` (the FLAT-census Intelligence tripwire, D-093). Reading the populated `gpp`
/// against the GPP-scale promoted `floor`/`scale` levers OPENS the source on the productive sustained
/// tail. The drive is the RATIONAL saturation `s/(s + scale)` of the surplus `s = max(0, gpp − floor)`
/// (bounded, no transcendental — NF-1). A cell merely at subsistence (gpp ≤ floor) yields `0` — the
/// source is shut, the hazard only drains.
///
/// `floor`/`scale` are the committed [`WorldState::civ_emergence_maintenance_floor`] /
/// [`WorldState::civ_emergence_surplus_scale`] mirrors (`from_header`-written from the sanctioned levers;
/// promoted from the former engine consts `CIV_EMERGENCE_MAINTENANCE_FLOOR`/`CIV_EMERGENCE_SURPLUS_SCALE`,
/// D-094 GAP A — the floor 0.19 sits just under the productive gpp band so only the MOST productive cells
/// clear it, a natural rarity amplifier keeping Intelligence the exception, L1713).
///
/// DISTINCTNESS FROM COLLAPSE (the no-funnel guarantee, L2231-2234): this drive is strictly positive ONLY
/// for `gpp > floor` (the productive end), whereas the collapse trigger keys on the civ-ADDRESSED home
/// `nutrient()` `Exhausted`/`Deficit` cell state (at/below `EXHAUSTION_FLOOR`/`DEFICIT_THRESHOLD`) — a
/// DIFFERENT, still-Phosphorus-keyed signal ([`home_resource`], UNCHANGED by D-094). The emergence proxy
/// (gpp) and the collapse proxy (nutrient) are now distinct populated/committed reads, so a freshly-
/// emerged civ does NOT rise-and-immediately-fall.
fn civ_emergence_surplus_gain(home_resource: f64, floor: f64, scale: f64) -> f64 {
    let resource = finite_nonneg(home_resource);
    let floor = finite_nonneg(floor);
    // SCALE must be strictly positive so the denominator is positive even at surplus 0 (gain 0); a
    // degenerate (non-finite / ≤ 0) scale falls back to the provisional GPP-scale default (NF-7).
    let scale = {
        let s = finite_nonneg(scale);
        if s > 0.0 {
            s
        } else {
            0.05
        }
    };
    let surplus = (resource - floor).max(0.0);
    // RATIONAL saturation s/(s + scale) ∈ [0, 1): bounded, finite, no transcendental (NF-1).
    surplus / (surplus + scale)
}

/// The R5 focal-species DENSITY SECONDARY co-factor ∈ {0, 1} (REQUIREMENTS L2231-2234): density is a
/// MULTIPLICATIVE NECESSARY co-factor, NOT the trigger. Returns `1.0` iff the home-cell standing live
/// cohort clears the `civ_density_secondary_threshold` (a sufficient breeding population to convert the
/// surplus into a society), else `0.0` (the source is gated shut — surplus alone cannot accrue without
/// the people to realize it). CRITICALLY this reads density-as-PRESENCE (above a floor), NOT
/// density-AT-CAPACITY (the famine state the collapse path keys on) — so emergence and collapse read
/// OPPOSITE cell states (no funnel). Total (NF-7).
fn civ_emergence_density_cofactor(standing: f64, threshold: f64) -> f64 {
    let density = finite_nonneg(standing);
    let floor = finite_nonneg(threshold);
    // A non-positive threshold makes the co-factor TRIVIALLY open for ANY positive cohort (mirrors the
    // L96 oxidant-gate neutrality trick — but the emergence route is already shut at the neutral RATE, so
    // this only matters when the rate is raised; a calibrated threshold > 0 is the binding co-factor).
    if density > floor || (floor <= 0.0 && density > 0.0) {
        1.0
    } else {
        0.0
    }
}

/// One leaky-accumulator step of the per-cell R5 civ-emergence hazard (M7E-CIV-EMERGENCE): integrate the
/// committed `prev_hazard` by the CLOSED-FORM [`accumulate`] (NOT Euler — AC-MR-00) with SOURCE
/// `r̄ = civ_emergence_rate · surplus_gain · density_cofactor · mind_gate` and DRAIN
/// `λ = civ_surplus_accumulator_drain` (the R5 lever owns its OWN drain — NOT the shared `complexity_drain`
/// the R3/R4 hazards reused, because M7E-SCHEMA already provisioned `civ_surplus_accumulator_drain`).
/// SYMMETRIC with [`focal_hazard_step`] / [`mind_hazard_step`]: because it is `accumulate`'s exact
/// `dA/dt = r̄ − λA` solution, a fixed-source span integrated at 1×/4×/16× sub-steps agrees to `ε_tol`
/// (sub-step-refinement invariant, AC-MR-00) — a per-sub-step MEMORYLESS Bernoulli (`rate > draw`) would
/// instead get `n_sub` firing opportunities and its realized incidence would SCALE with the sub-step
/// count. The steady-state ceiling is the SUB-LINEAR, FINITE `r̄/λ` (a marginal world does NOT drift to
/// certainty by waiting). Finite + non-negative (NF-7). At the neutral lever (`civ_emergence_rate == 0`)
/// the source is 0 ⇒ the accumulator stays 0 (D-075 OD-7).
fn civ_emergence_hazard_step(
    prev_hazard: f64,
    rate: f64,
    surplus_gain: f64,
    density_cofactor: f64,
    mind_gate: f64,
    drain: f64,
    dt: f64,
) -> f64 {
    let a0 = finite_nonneg(prev_hazard);
    let r_bar = finite_nonneg(rate)
        * finite_nonneg(surplus_gain).min(1.0)
        * finite_nonneg(density_cofactor).min(1.0)
        * finite_nonneg(mind_gate).min(1.0);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// PHASE 4 (M7E-CIV-EMERGENCE / R5): the per-cell civilization-emergence SOFT HAZARD. Advance each cell's
/// `civ_emergence_hazard` accumulator by the closed-form [`civ_emergence_hazard_step`] and, on a
/// MIND-BEARING SURPLUS cell whose accumulated hazard crosses its OWN per-cell draw, allocate a Dormant
/// civilization slot homed at that cell via [`WorldState::emerge_civilization`] (the SOLE `n_civ` grower).
/// The EXISTING Dormant->Rising machine (`resolve_civ_layer`) rises the new civ on a SUBSEQUENT step once
/// its home cohort persists — this phase writes NO activation code.
///
/// **The MIND-BEARING GATE** (the orchestrator-pinned R5 condition): the accumulator only FILLS while
/// `prev.mind_type[cell] != MindType::None` — a cohort that has crossed the R4 mind-emergence order
/// parameter. Off the gate the source is 0 (the hazard only drains). The rate lever is the BINDING
/// scarcity, NOT the gate: even on a mind-bearing surplus cell the rate (≈1e-6) keeps a civilization the
/// EXCEPTION on a THIN fraction of worlds (the anti-tautology constraint, L1713/L1722-1726).
///
/// **SURPLUS (plenty) is what ACCUMULATES; DENSITY is a SECONDARY NECESSARY co-factor** (L2223-2228 /
/// L2231-2234): the source is `civ_emergence_surplus_gain(gpp, floor, scale)` (the sustained GPP-surplus-
/// above-maintenance — PLENTY, D-094 GAP A) MULTIPLIED by `civ_emergence_density_cofactor` (a necessary
/// breeding-population
/// floor — NOT the trigger) MULTIPLIED by the mind gate. Because the surplus drive is strictly positive
/// ONLY on the `Surplus` cell state and the COLLAPSE trigger keys on the OPPOSITE `Exhausted`/`Deficit`
/// state, a newly-emerged civ does NOT rise-and-immediately-fall (no funnel).
///
/// **OD-7 neutrality (D-075):** at the neutral lever (`civ_emergence_rate == 0` — every `with_dims` world)
/// the function EARLY-RETURNS before touching ANY accumulator slot or consuming a new-tag draw, so a
/// `with_dims` world is byte-identical to pre-M7E-CIV-EMERGENCE (no draw consumed, no accumulator written,
/// no civ emerged, `n_civ` unchanged). Total (NF-7): a missing slot is a no-op; every map is rational +
/// bounded; the cell loop never panics. Determinism (NF-1): cells resolved in stable ASCENDING index
/// order; the per-cell draw + ceiling-guarded `emerge_civilization` are pure functions of `(seed, tick,
/// cell, committed prev)` — no RNG outside the addressed draw, no allocation-order dependence.
///
/// **Same-tick precedence (L97/D-078):** there is NO live incumbent civ-founding route — pre-M7 civs were
/// created only via genesis (`n_civ == 0` at `from_header`) and test fixtures; `emerge_civilization` is
/// the SOLE grower. So this is the SOLE founding route (fill-only is vacuously satisfied — nothing else
/// founds a civ this tick to override).
fn advance_civ_emergence(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    evs: &mut Vec<Event>,
) {
    // ADDITIVE-BEHIND-THE-LEVER (D-075 OD-7): at the neutral operating point (`civ_emergence_rate == 0` —
    // every `with_dims` world) do NOTHING — leave every accumulator at its genesis value, consume no
    // new-tag draw, emerge no civ, so the engine output is byte-identical to pre-M7E-CIV-EMERGENCE. This
    // early return is the structural neutrality guarantee (the L95 pattern). A non-finite (degenerate)
    // rate also short-circuits here (`finite_nonneg` maps it to 0.0), keeping the phase inert (NF-7).
    let active_rate = finite_nonneg(prev.civ_emergence_rate);
    if active_rate <= 0.0 {
        return;
    }
    let dt = if ctx.dt.is_finite() {
        ctx.dt.max(0.0)
    } else {
        0.0
    };
    let n_cells = prev.n_cells;
    let nomad_env =
        crate::life::nomads::active(prev).then(|| crate::life::nomads::CapEnv::of(prev));
    for cell in 0..n_cells {
        let Ok(coord) = u32::try_from(cell) else {
            continue;
        };
        // D-136 nomad founding gates (V1): `None` with the nomad levers off ⇒ the old path verbatim.
        let founding = nomad_env
            .as_ref()
            .and_then(|env| crate::life::nomads::founding(ctx, prev, env, cell));
        if let Some(f) = founding {
            if let Some(slot) = next.nomad_sustain_since.get_mut(cell) {
                *slot = f.since;
            }
        }
        let founding_gate = founding.map_or(1.0, |f| f.gate);
        // The MIND-BEARING gate (the R5 firing precondition): a cohort that has crossed the R4 mind-
        // emergence order parameter. The accumulator fills ONLY while it holds (else the source is 0 — the
        // hazard only drains). Read the committed `prev.mind_type` (the R4 route committed it earlier).
        let mind_bearing = !matches!(
            prev.mind_type.get(cell).copied().unwrap_or(MindType::None),
            MindType::None
        );
        let mind_gate = if mind_bearing { founding_gate } else { 0.0 };

        // SOURCE shapers (computed even off the gate so the accumulator DRAINS consistently — the gate,
        // not the gain, shuts the source). SURPLUS (plenty) is what accumulates; DENSITY is a secondary
        // necessary co-factor (NOT the trigger). The surplus proxy is the committed home-cell GPP (the
        // POPULATED productivity signal — D-094 GAP A re-wired it off the always-empty `nutrient()`,
        // D-093) against the GPP-scale floor/scale lever mirrors; the density proxy is the committed
        // standing live cohort (the focal-species density).
        let resource = home_resource_at(prev, cell);
        let surplus_gain = civ_emergence_surplus_gain(
            resource,
            prev.civ_emergence_maintenance_floor,
            prev.civ_emergence_surplus_scale,
        );
        let density = if founding.is_some() {
            crate::life::nomads::focal_at(prev, cell)
        } else {
            standing_at(prev, cell)
        };
        let density_cofactor =
            civ_emergence_density_cofactor(density, prev.civ_density_secondary_threshold);

        // Advance the accumulator by the closed-form `accumulate` (sub-step invariant, AC-MR-00). DRAIN is
        // the R5-OWNED `civ_surplus_accumulator_drain` lever (NOT the shared `complexity_drain`).
        let prev_haz = prev.civ_emergence_hazard.get(cell).copied().unwrap_or(0.0);
        let haz = civ_emergence_hazard_step(
            prev_haz,
            active_rate,
            surplus_gain,
            density_cofactor,
            mind_gate,
            prev.civ_surplus_accumulator_drain,
            dt,
        );
        if let Some(slot) = next.civ_emergence_hazard.get_mut(cell) {
            *slot = haz;
        }

        // FIRE iff (gate) ∧ (accumulated hazard > the per-cell draw) ∧ (room under the ceiling). The draw
        // genuinely GATES (a different seed ⇒ a different yes/no at the same accumulated hazard; the
        // ensemble over seeds is a graded onset fraction — NF-1). The `n_civ < CIV_CEILING` pre-guard
        // avoids a futile `emerge_civilization` attempt at the cap (which would return `None` anyway —
        // belt-and-braces, the grower is the real ceiling authority, NF-7).
        if mind_bearing && founding_gate > 0.0 && next.n_civ < CIV_CEILING {
            let draw = draw_unit(cell_addr(ctx, coord, CIV_EMERGENCE));
            if haz > clamp_unit_draw(draw) {
                // Allocate a Dormant civ slot homed at THIS cell (the SOLE `n_civ` grower; ceiling-guarded;
                // moves no conserved quantity — `conserved_arm_magnitudes()` byte-identical, D-040/D-044).
                // The Dormant->Rising machine rises it next step. A `None` (somehow at the cap) is a total
                // no-op (NF-7).
                if let Some(new_index) = next.emerge_civilization(cell) {
                    // DYNASTIC SUCCESSION (P3-CIV DEEPEN): if an already-FALLEN civ was homed at THIS cell,
                    // the newcomer rises as its successor — "Babylon rose where Sumer had been". Record the
                    // predecessor's stable index as the dynastic link and emit the one-shot dynasty beat.
                    // The scan reads the COMMITTED `prev` (the fallen civs are committed Collapsing/Succeeded),
                    // so the choice is content-deterministic and travels with a civ-index permutation (AC-P3-02).
                    if let Some(pred) = dynastic_predecessor(prev, cell) {
                        if let Some(slot) = next.civ_predecessor.get_mut(new_index) {
                            *slot = pred;
                        }
                        evs.push(Event::Beat(BeatKind::civ(
                            CIV_DYNASTY_BEAT_LABEL,
                            ctx.macro_tick,
                            u16::try_from(new_index).unwrap_or(NO_SUBJECT_CIV),
                            CAUSE_DYNASTY,
                        )));
                    }
                }
            }
        }
    }
}

/// The DYNASTIC PREDECESSOR for a civ newly emerging on `home_cell` (P3-CIV DEEPEN): the stable index of
/// an already-FALLEN civ (committed phase `Collapsing` or `Succeeded`) homed at the SAME cell, or `None`
/// if the cell hosts no fallen civ (the newcomer is then founded fresh). Among multiple fallen civs at
/// the cell the MOST RECENT dynasty wins (greatest committed `founding_tick` — the immediate
/// predecessor), tie-broken to the LOWEST stable index. The choice is a PURE function of committed
/// content (home cell + phase + founding tick), so it is invariant to a civ-index permutation of the
/// input (AC-P3-02 — the stored index travels with the permutation). Returned as a `u16`
/// (`< CIV_CEILING` ≪ `u16::MAX`, so it never collides with the `NO_CIV_PREDECESSOR` sentinel). Total /
/// no-panic (NF-7): every read is a total `.get(..)`; an out-of-range civ is skipped.
fn dynastic_predecessor(prev: &WorldState, home_cell: usize) -> Option<u16> {
    let mut best: Option<(u32, usize)> = None; // (founding_tick, civ_index)
    for civ in 0..prev.n_civ {
        if prev.civ_home_cell(civ) != Some(home_cell) {
            continue;
        }
        let Some(state) = prev.civ_state.get(civ) else {
            continue;
        };
        if !matches!(state.phase, CivPhase::Collapsing | CivPhase::Succeeded) {
            continue;
        }
        let tick = state.founding_tick;
        // Most recent dynasty wins (greatest founding tick); ascending iteration keeps the lowest index
        // on a tie (a later equal-tick civ never displaces the first-seen one).
        let take = match best {
            None => true,
            Some((bt, _)) => tick > bt,
        };
        if take {
            best = Some((tick, civ));
        }
    }
    best.and_then(|(_, civ)| u16::try_from(civ).ok())
}

/// The committed home-cell EMERGENCE surplus proxy at `cell`: the per-cell GPP (gross primary
/// productivity, `prev.gpp[cell]` — the POPULATED productivity signal Life writes, ~0.2 on a sustained
/// biosphere), read read-only from `prev` (finite + non-negative; missing cells read `0.0`, NF-7). The
/// CELL-addressed twin of [`home_resource`] (which is civ-addressed) — the R5 emergence hazard keys on a
/// CELL before any civ exists there.
///
/// ★ D-094 GAP A / D-093 RE-WIRE: this EMERGENCE read formerly returned the per-cell Phosphorus
/// `nutrient()`, which is IDENTICALLY ~0 across the real 64-cell census (genesis-zero, never rises) — so
/// the surplus gain was ≡ 0 and NO civ ever emerged at ANY `civ_emergence_rate` (the FLAT-census
/// Intelligence tripwire, D-093). It now reads the POPULATED `gpp` so the source OPENS on the productive
/// sustained tail. NO-FUNNEL DISTINCTNESS: only this EMERGENCE-keyed read moves to gpp; the civ-addressed
/// [`home_resource`] (the collapse/trade physics) STAYS on `nutrient()` (a DIFFERENT committed signal),
/// so emergence and collapse remain distinct cell reads.
fn home_resource_at(prev: &WorldState, cell: usize) -> f64 {
    let v = prev.gpp.get(cell).copied().unwrap_or(0.0);
    finite_nonneg(v)
}

/// True iff the M75-STOCHASTIC-SEAMS (D-101) seam lever is ACTIVE (finite AND strictly positive). At the
/// neutral `0.0` (or a non-finite value) this is `false`, so the seam draws are NOT issued and the
/// trade-vs-war / collapse decisions stay the deterministic cutoff (byte-identical; the `DrawAddr` stream is
/// unchanged — NF-1). The POSITIVE-gated inert-at-neutral pattern (avoids `clippy::neg_cmp_op_on_partial_ord`).
fn seam_active(strength: f64) -> bool {
    strength.is_finite() && strength > 0.0
}

/// Clamp a draw into the finite band `[0, 1]` (a non-finite draw maps to `0.0` — defensive, NF-7). The R5
/// hazard fire-compare is `hazard > clamp_unit_draw(draw)`, so a degenerate draw never spuriously fires.
fn clamp_unit_draw(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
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
///
/// `war_frac` is the cell's multi-tick war death fraction per unit time ([`war::casualty_field`], D-136;
/// `0.0` with no war) — war casualties ride this same carrier + flux, never a direct Population move.
fn social_mortality_rate(
    prev: &WorldState,
    cell: usize,
    n_civ: usize,
    standing: f64,
    war_frac: f64,
) -> f64 {
    let standing = if standing.is_finite() {
        standing.max(0.0)
    } else {
        0.0
    };
    if standing <= 0.0 {
        return 0.0;
    }
    // Cohesion stress in [0, 1]: 0 for a maximally-cohesive society, rising to 1 as cohesion collapses.
    // (#42) LOCAL to this cell: the cohesion of the civ that CLAIMS this cell (or its home civ); a no-civ
    // or un-claimed cell has no stress.
    let stress = cohesion_stress(prev, cell, n_civ);
    let mut fraction =
        (SOCIAL_MORTALITY_BASE_FRACTION + SOCIAL_MORTALITY_COLLAPSE_GAIN * stress).max(0.0);
    // Positive-gated so a war-free cell keeps the exact pre-D-136 bits.
    if war_frac.is_finite() && war_frac > 0.0 {
        fraction += war_frac;
    }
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
/// `1.0` as a civ collapses. (#42) LOCALIZED: reads the cohesion of the civ that actually CLAIMS this cell
/// — the one with `prev.influence[cell * n_civ + civ] > 0`, or failing any claimant the civ HOMED at the
/// cell — so the social-mortality stress is LOCAL to each civ's own territory, not a single global worst.
/// When multiple civs claim the cell the most-stressed claimant drives the deaths (scanned in stable civ
/// index order — determinism). A cell with NO claimant (and no home civ) has no society ⇒ `0.0` (bare
/// baseline mortality), as does a no-civ world (`n_civ == 0`). Pure in `prev`; total / no-panic (every
/// read is `.get(..)`).
fn cohesion_stress(prev: &WorldState, cell: usize, n_civ: usize) -> f64 {
    if n_civ == 0 {
        return 0.0;
    }
    let mut worst = 0.0_f64;
    let mut any_claimant = false;
    // The CLAIMANTS of this cell: civs with strictly-positive influence here. Scan in stable civ index
    // order (the array position is the stable index) ⇒ deterministic. The most-stressed claimant drives
    // the local social deaths.
    for civ in 0..n_civ.min(prev.civ_state.len()) {
        let claims_here = arena_idx(cell, civ, prev.n_cells, n_civ)
            .and_then(|i| prev.influence.get(i).copied())
            .unwrap_or(0)
            > 0;
        if !claims_here {
            continue;
        }
        any_claimant = true;
        let stress = civ_cohesion_stress(prev, civ);
        if stress > worst {
            worst = stress;
        }
    }
    // No influence claimant: fall back to the civ HOMED at this cell (a young civ may hold its home cell
    // before its influence field has seeded). Still LOCAL (this cell's own civ), never the global worst.
    if !any_claimant {
        for civ in 0..n_civ.min(prev.civ_state.len()) {
            if prev.civ_home_cell(civ) == Some(cell) {
                let stress = civ_cohesion_stress(prev, civ);
                if stress > worst {
                    worst = stress;
                }
            }
        }
    }
    worst.clamp(0.0, 1.0)
}

/// The cohesion-stress contribution in `[0, 1]` of a SINGLE civ (its phase + cohesion band): `0.0` for a
/// maximally-cohesive active society, rising toward `1.0` as it collapses. A DORMANT (un-seeded) civ is not
/// a stressed society ⇒ `0.0`. Pure in `prev`; total / no-panic (`.get(..)`).
fn civ_cohesion_stress(prev: &WorldState, civ: usize) -> f64 {
    use ages_world::{CivBand, CivPhase};
    let Some(state) = prev.civ_state.get(civ) else {
        return 0.0;
    };
    // A collapsing phase is maximal stress; otherwise stress falls with the cohesion band. Closed
    // enums → a small `match` (NOT a float coefficient — anti-omniscience qualitative bands, §J).
    let phase_stress: f64 = match state.phase {
        CivPhase::Collapsing => 1.0,
        // A just-succeeded society carries RESIDUAL post-collapse instability (a successor inherits the
        // predecessor's unrest — half-max, between an active collapse and a settled phase). This is a
        // provisional band; P3-CIV owns the succession phase machine and may refine it.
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
    if matches!(state.phase, CivPhase::Dormant) {
        0.0
    } else {
        phase_stress.max(cohesion_gap)
    }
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
// AC-P3-02 (the determinism invariant, per the D-041 R2 ruling) — the SPEC clause "invariant to nothing
// BUT the stable civ index and stable cell order" is an EXCLUSION clause: it PERMITS dependence on the
// stable index / cell order and forbids dependence on everything else (HashMap / registration / address /
// iteration / thread order, FP reassociation — NF-1's nondeterminism set). `resolve_civ_layer` iterates
// civs in CANONICAL ASCENDING civ-index order (`for civ in 0..n_civ`), reads/writes the per-civ
// `civ_state` array at the stable civ index, and resolves EVERY multi-civ interaction (trade pairing,
// collapse, succession, figures promotion) against the COMMITTED `prev` snapshot — so the result depends
// on NOTHING but the stable civ index + the stable cell order. There is NO `HashMap` iteration and NO
// registration-order dependence; same world + seed ⇒ byte-identical (NF-1 fully satisfied).
//
// TWO consequences of the index carve-out (R2), both BY DESIGN and TESTED, not dodged:
//   * Every ASSERTED SEMANTIC OUTPUT is made a deterministic function of committed CONTENT so it TRAVELS
//     with a civ-index relabel σ (content-equivariant): institution/cohesion/complexity evolution,
//     collapse, AND succession (`succeeds_from_collapse`, D-041(A) — succession no longer flips on an
//     index-addressed draw). On a world with distinct home cells (`n_civ <= n_cells`), permuting the
//     per-civ input (content + home-cell resource together) un-permutes to the byte-identical canonical
//     result (the `ac_p3_02_resolution_is_invariant_to_civ_index_permutation` proxy — scoped to that
//     content-equivariant regime).
//   * The CO-LOCATED (`n_civ > n_cells`) Phosphorus trade split is a function of the STABLE CIV INDEX
//     (the canonical-order scan picks the lowest-index deficit importer / drains a shared exporter cell
//     sequentially). This is PERMITTED by AC-P3-02's "nothing but the stable index" (D-041 R2 / D-040
//     single-writer-per-process; conservation closes regardless) and is NOT equivariant under a
//     permutation that REORDERS co-located civs — BY DESIGN (the index IS the one axis the SPEC lets the
//     split depend on). This index-keyed tie-break is pinned explicitly by
//     `ac_p3_02_colocated_civs_split_is_index_keyed_and_deterministic` (C1 note, D-041(B)).
//
// REAL-GRID ADJACENCY & THE L64 CELL-KEYED CARVE (D-048#4 / OQ-4 — DOC-ONLY): the influence flux now
// advances over the REAL 2-D grid neighbor adjacency (`ctx.grid.neighbors`, replacing the 1-D chain) but
// this does NOT change the AC-P3-02 equivariance class. The per-cell influence FIELD was always
// CELL-ADDRESSED — it is the one per-civ output the SPEC carve never required to be civ-index-equivariant
// (and the permutation proxy above deliberately asserts equivariance ONLY of `civ_state` content + the
// conserved Phosphorus arm, never the influence field). The flux stays SAFELY inside the carve because:
// (i) it is PER-CIV (each civ advances its OWN influence column, no same-step cross-civ field coupling);
// (ii) it is TOTAL-PRESERVING transport (paired debit/credit) reading the COMMITTED `prev.influence`
// (read-old / write-new — never a same-step mid-write); (iii) `home_cell = civ % n_cells` is unchanged;
// and (iv) `Grid::neighbors` is a pure deterministic function of `n_cells` in a FIXED canonical role order
// (NF-1 — no HashMap, no draw, no discovery order). Grid adjacency is NOT symmetric under an arbitrary
// CELL relabel (cell 0 is the south pole), but no equivariance obligation rides on the cell-addressed
// influence field, so the carve is exactly as wide as before — only the topology under it changed.
// =====================================================================================================

/// A civ's stable HOME cell — read from the COMMITTED per-civ `civ_home_cell` array (the OD-4 single
/// source of truth, M7E-CIV-EMERGENCE), with the historical `civ % n_cells` fold as the total fallback.
///
/// **OD-4 SEAM (M7E-CIV-EMERGENCE):** this replaced the implicit `civ % n_cells` fold with a read of the
/// committed [`WorldState::civ_home_cell`] field so an EMERGED civ (allocated by `emerge_civilization`,
/// which pushes the cell it emerged AT) is homed at its real founding cell, NOT a fold of its index. The
/// fold is preserved byte-for-byte for every PRE-EXISTING civ because `with_dims` now genesis-initializes
/// `civ_home_cell[civ] = civ % n_cells` for the initial civs — so the seam closure is a NO-OP for any
/// world built the old way (pinned by `home_cell_reads_committed_field_byte_identically`). The
/// `unwrap_or(civ % n_cells)` keeps the read TOTAL + bounds-safe (NF-7): a missing entry (or a civ index
/// past the slice) falls back to the old fold; `None` only on a 0-cell world.
fn home_cell(home_cells: &[usize], civ: usize, n_cells: usize) -> Option<usize> {
    if n_cells == 0 {
        None
    } else {
        Some(home_cells.get(civ).copied().unwrap_or(civ % n_cells))
    }
}

/// The committed home-cell resource (the OBSERVABLE per-cell resource availability) of `civ`, read
/// read-only from `prev`'s committed arrays (finite + non-negative; missing cells read 0.0). PURE in
/// committed state — the qualitative influence/collapse decisions key on THIS (so they are a pure
/// function of `prev`, AC-P3-02), while the conserved trade move reads the LIVE `arms` for the amount.
///
/// ★ M75-CIV-PERSISTENCE (D-101 — A2): the COLLAPSE-side resource read is `nutrient()[home] +
/// civ_collapse_resource_gpp_scale · gpp[home]` — the A2 completion of the D-094 GAP-A re-wire. The
/// always-empty `nutrient()` reservoir (genesis-zero, never rises — the SAME empty reservoir D-094 found;
/// D-094 re-wired ONLY the cell-addressed EMERGENCE read [`home_resource_at`] to gpp, NOT this collapse
/// read) left this `home_resource ≡ 0 ≤ EXHAUSTION_FLOOR` ⇒ `resource_status ≡ Exhausted` ⇒ every
/// just-risen civ collapsed at founding+2 (~2-3 tick lifespan). At the NEUTRAL/default lever `0.0` the
/// gpp term vanishes ⇒ this returns EXACTLY the `nutrient()` value ⇒ collapse behavior is BYTE-IDENTICAL
/// to pre-M75-CIV-PERSISTENCE (the OD-7 inert anchor is the `0.0` neutral — the gpp term is
/// multiplicatively suppressed). The `civ_rich` profile sets the scale (~100) so the populated gpp (~0.2)
/// lifts `home_resource` into the survivable band (`gpp·scale ≈ 20` ∈ [`DEFICIT_THRESHOLD` 10,
/// `SURPLUS_THRESHOLD` 50) ⇒ `Stable`). NO new draw (a committed-state read swap, NF-1).
fn home_resource(prev: &WorldState, civ: usize) -> f64 {
    let Some(cell) = home_cell(&prev.civ_home_cell, civ, prev.n_cells) else {
        return 0.0;
    };
    let nutrient = prev
        .nutrient()
        .get(cell)
        .map_or(0.0, ages_world::Stock::value);
    let scale = finite_nonneg(prev.civ_collapse_resource_gpp_scale);
    // The gpp term is multiplicatively suppressed at the neutral scale `0.0` (the byte-identity anchor).
    let gpp_term = scale * prev.gpp.get(cell).copied().unwrap_or(0.0);
    finite_nonneg(nutrient) + finite_nonneg(gpp_term)
}

/// The LIVE home-cell nutrient balance of `civ` read through the `arms` handle (the mid-advance committed
/// read, §G) — used to size the conserved trade move so it never over-debits the (possibly already
/// traded-down) exporter cell. Finite + non-negative.
fn home_resource_via_arms(
    arms: &Reservoirs,
    home_cells: &[usize],
    civ: usize,
    n_cells: usize,
) -> f64 {
    let Some(cell) = home_cell(home_cells, civ, n_cells) else {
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

/// Map a qualitative civ development band to its collapse-distortion bucket (the 1:1 rank-preserving map
/// from the 4-level [`CivBand`] to the 4-level [`ages_world::CollapseTag`]): the higher the band a
/// collapsing civ reached, the stronger the myth / corruption its knowledge leaves behind.
fn civband_to_collapse_tag(b: CivBand) -> ages_world::CollapseTag {
    use ages_world::CollapseTag;
    match b {
        CivBand::None => CollapseTag::Unknown,
        CivBand::Nascent => CollapseTag::Low,
        CivBand::Developed => CollapseTag::Medium,
        CivBand::Advanced => CollapseTag::High,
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

/// The per-CELL [`DrawAddr`] for purpose `tag` (civ-index `0` — the address is keyed by the CELL, not a
/// civ, because the R5 civ-emergence hazard fires on a cell BEFORE any civ exists there). SYMMETRIC with
/// the `cell_addr` helpers the other engines use (life.rs / senses_minds.rs). Distinct coordinate per
/// cell/purpose (AC-P0-04) so changing one cell's emergence draw perturbs no other.
fn cell_addr(ctx: &StepCtx, cell: u32, tag: u16) -> DrawAddr {
    DrawAddr {
        seed: ctx.seed,
        draw_schema_version: ctx.draw_schema_version,
        macro_tick: ctx.macro_tick,
        sub_step_coord: ctx.sub_step_coord,
        engine_id: CivilizationsEngine::ID,
        cell_index: cell,
        civ_index: 0,
        purpose_tag: tag,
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

/// The high / low per-capita DEATH-RATE thresholds the per-civ life-expectancy band reads (PROVISIONAL
/// band edges, D-006). The aggregate is a claimed-cell mean PER-CAPITA death fraction (deaths / standing
/// population), NOT an absolute death magnitude — a populous healthy cell and a tiny hamlet with the SAME
/// fraction read the same band (longevity, decoupled from population SIZE). A mean per-capita death
/// fraction `> HIGH` ⇒ a LOW life-expectancy band (a large slice of the people dies each firing); `> LOW`
/// ⇒ MEDIUM; otherwise HIGH (a long-lived people). PROVISIONAL, demographically-sized: HIGH = 10% of the
/// standing cohort dying per firing, LOW = 2% (a per-capita FRACTION is a far smaller scale than the old
/// absolute magnitude these edges were tuned for — D-006, P5-calibrated, OQ-3).
const LIFE_EXPECTANCY_DEATH_RATE_HIGH: f64 = 0.10;
/// The low per-capita DEATH-RATE threshold (the MEDIUM/HIGH life-expectancy band edge). PROVISIONAL (D-006).
const LIFE_EXPECTANCY_DEATH_RATE_LOW: f64 = 0.02;

/// Map a civ's committed home-cell resource STATUS into the qualitative [`SurplusReserveBand`] (D-062).
/// A pure total function of the committed `ResourceStatus` (itself a pure function of `prev` — so the
/// band write is deterministic and content-equivariant, AC-P3-02). NON-conserved (a band, not a `Stock`).
fn surplus_reserve_band(status: ResourceStatus) -> SurplusReserveBand {
    match status {
        ResourceStatus::Exhausted => SurplusReserveBand::Exhausted,
        ResourceStatus::Deficit => SurplusReserveBand::Deficit,
        ResourceStatus::Stable => SurplusReserveBand::Stable,
        ResourceStatus::Surplus => SurplusReserveBand::Surplus,
    }
}

/// The civ's qualitative [`LifeExpectancyBand`] (D-062): aggregated from a committed per-cell PER-CAPITA
/// death RATE over the civ's CLAIMED cells (claimed = committed `prev.influence[cell * n_civ + civ] > 0`,
/// the same claimed predicate the renderer's `claimed_cell_count` uses). For each claimed cell the rate is
/// `deaths / population` where `deaths = prev.mortality[cell]` (the ONE committed death field = TOTAL
/// realized deaths this firing, an absolute MAGNITUDE — `life.rs`) and `population` = Σ over the cell's `K`
/// lineage slots of `prev.lineage_population()[cell]` (the SAME per-cell biosphere population the per-civ
/// `population` render field sums in `project_civ`). Aggregating the per-capita RATE (not the absolute
/// magnitude) decouples longevity from population SIZE: a populous healthy cell with many absolute deaths
/// but a LOW death FRACTION now reads HIGH life-expectancy (the old absolute-magnitude band got this case
/// backwards — it read Low); a tiny dying hamlet with a HIGH fraction reads Low. A LOW mean rate maps to a
/// HIGH band (a long-lived people); a HIGH mean rate maps to a LOW band.
///
/// ZERO-POPULATION GUARD (demographically-sound): a claimed cell with `population == 0` but `deaths > 0`
/// (a cohort wiped out — the worst longevity signal there is) contributes the WORST (LOW-band) rate; a
/// claimed cell with `population == 0` AND `deaths == 0` (a truly empty claimed cell) carries no longevity
/// signal and is SKIPPED. The mean is over the contributing claimed cells; if NONE contribute (all claimed
/// cells empty, or no claimed cells at all) the civ reads the genesis-neutral [`LifeExpectancyBand::Medium`].
///
/// PURE in committed state (reads only `prev.mortality` / `prev.lineage_population()` / `prev.influence`) ⇒
/// deterministic (NF-1); total / no-panic (every read is a total `.get(..)`, non-finite reads as `0.0`).
fn life_expectancy_band(
    prev: &WorldState,
    civ: usize,
    n_cells: usize,
    n_civ: usize,
) -> LifeExpectancyBand {
    // A per-capita death fraction above this is the WORST (LOW-band) signal — used as the contribution of a
    // wiped-out claimed cell (population 0, deaths > 0), one tick past the LOW/MEDIUM HIGH edge.
    let worst_rate = LIFE_EXPECTANCY_DEATH_RATE_HIGH + 1.0;
    let lineage = prev.lineage_population();
    let mut sum = 0.0f64;
    let mut contributing = 0u32;
    for cell in 0..n_cells {
        let claimed_here = arena_idx(cell, civ, n_cells, n_civ)
            .and_then(|i| prev.influence.get(i).copied())
            .unwrap_or(0)
            > 0;
        if !claimed_here {
            continue;
        }
        let deaths = prev
            .mortality
            .get(cell)
            .copied()
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .max(0.0);
        // Per-cell standing population = Σ over the K lineage slots (mirrors `project_civ`'s per-civ sum).
        let population: f64 = lineage.get(cell).map_or(0.0, |arena| {
            (0..ages_world::K)
                .map(|s| arena.get(s).map_or(0.0, ages_world::Stock::value))
                .sum::<f64>()
                .max(0.0)
        });
        let rate = if population > 0.0 {
            deaths / population
        } else if deaths > 0.0 {
            // Wiped-out claimed cell (no standing population, yet deaths) — the worst longevity signal.
            worst_rate
        } else {
            // A truly empty claimed cell (no population, no deaths): no longevity signal — skip it.
            continue;
        };
        contributing += 1;
        sum += rate;
    }
    if contributing == 0 {
        // No contributing claimed cells (un-territoried, or every claimed cell empty): the neutral band.
        return LifeExpectancyBand::Medium;
    }
    let mean = sum / f64::from(contributing);
    if mean > LIFE_EXPECTANCY_DEATH_RATE_HIGH {
        LifeExpectancyBand::Low
    } else if mean > LIFE_EXPECTANCY_DEATH_RATE_LOW {
        LifeExpectancyBand::Medium
    } else {
        LifeExpectancyBand::High
    }
}

/// The collapse→`Succeeded` SUCCESSION predicate — a PURE DETERMINISTIC function of the civ's COMMITTED
/// CONTENT (the in-scope band/resource inputs only), NO draw (D-041(A) / F-M5W2b-C1). A collapsing civ
/// re-forms under a successor iff EITHER recovery band is met:
///   1. its home-cell resource RECOVERED out of `Exhausted`/`Deficit` (`status` is `Stable`/`Surplus` — a
///      reconstituted resource base supports a successor), OR
///   2. enough institutional continuity survived — the COMMITTED retained-institutions band clears
///      `SUCCESSION_INSTITUTION_BAND` (`band_rank(committed.institutions) >= …` ⇒ `Developed`+), so the
///      wreckage still carries the scaffolding a successor inherits.
///
/// Both inputs (`status` from `home_resource(prev, civ)`; `committed` = `prev.civ_state[civ]`) are content
/// carried BY THE STABLE CIV INDEX, so the resulting `phase` write is CONTENT-EQUIVARIANT: a civ-index
/// relabel carries the successor fate with the civ (the asserted output travels with σ — AC-P3-02). This
/// REPLACES the prior `draw_unit(civ_addr(.., CIV_SUCCESSION)) >= 0.5` gate (the draw is
/// addressed by `civ_index`, so it would FLIP under a relabel — exactly the F-M5W2b-C1 defect); the
/// `CIV_SUCCESSION` tag is now RESERVED `#[allow(dead_code)]` (the coordinate layout is preserved, NF-1).
fn succeeds_from_collapse(status: ResourceStatus, committed: CivState) -> bool {
    matches!(status, ResourceStatus::Stable | ResourceStatus::Surplus)
        || band_rank(committed.institutions) >= SUCCESSION_INSTITUTION_BAND
}

/// Resolve the whole P3-CIV social layer for one fast-tier firing, in CANONICAL ASCENDING civ-index order
/// (AC-P3-02). A no-civ world (`n_civ == 0`) is a total no-op. Reads the COMMITTED `prev`; writes
/// `next.civ_state` / `next.figures` and performs the conserved trade / displacement moves through the
/// paired routes. Total / no-panic (NF-7): every read is a total `.get(..)`, every conserved-move error is
/// a total no-op for that move, every map is rational + bounded (NF-1).
#[allow(clippy::too_many_lines)]
fn resolve_civ_layer(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    arms: &mut Reservoirs,
    evs: &mut Vec<Event>,
    conquests: &mut Vec<Conquest>,
    reasons: &[Option<u16>],
) {
    let n_civ = prev.n_civ;
    if n_civ == 0 {
        return;
    }
    let n_cells = prev.n_cells;
    let cohesion_bands = !cohesion::enabled(prev);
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
            if cohesion_bands {
                state.cohesion = band_up(state.cohesion);
            }
            // (#41) DYNASTIC INHERITANCE: a successor rising on the ruins of a DEVELOPED predecessor inherits
            // a fraction of its legacy — "a dynasty rises faster on the ruins of a developed one". When this
            // civ slot carries a real `civ_predecessor` (set at emergence; the `NO_CIV_PREDECESSOR` sentinel
            // means founded fresh) AND the predecessor's COMMITTED retained-institutions band was high
            // (clears `SUCCESSION_INSTITUTION_BAND` — Developed+), bump the successor's starting institutions
            // ONE further band above the fresh-founding level (so it starts Developed, not Nascent). A
            // BOUNDED band bump (NON-conserved — `band_up` saturates at Advanced), pure in committed `prev`
            // (the predecessor's `prev.civ_state[pred]` carried by the stable index ⇒ AC-P3-02). INERT when
            // there is no predecessor (sentinel) or the predecessor was under-developed, and INERT at the
            // genesis anchor (every slot's predecessor is the sentinel) ⇒ byte-identity holds (OD-7).
            if let Some(pred) = prev.civ_predecessor(civ) {
                if pred != NO_CIV_PREDECESSOR {
                    let inherited_high = prev.civ_state.get(usize::from(pred)).is_some_and(|ps| {
                        band_rank(ps.institutions) >= SUCCESSION_INSTITUTION_BAND
                    });
                    if inherited_high {
                        state.institutions = band_up(state.institutions);
                    }
                }
            }
            // FOUNDING (D-062): stamp the committed macro-tick this civ SLOT was FOUNDED at, set ONCE at
            // its own Dormant→Rising activation. A Dormant slot carried `FOUNDING_TICK_UNFOUNDED` (the
            // sentinel); we overwrite it ONLY here (activation is the unique Dormant→Rising edge —
            // `was_developing` is false this step, so a freshly-activated civ never re-enters this arm).
            // Each civ SLOT founds exactly ONCE: `Succeeded` is a TERMINAL phase never re-entered, so once
            // set `state = committed` carries the tick forward verbatim and no other write touches it.
            //
            // A REQUIREMENTS-style succession (REQUIREMENTS L2266 "Babylon rose where Sumer had been";
            // L2334-2335 "a succession is a surplus-gated RE-founding") is a NEW civilization rising where
            // an old one fell — its founding YEAR is its OWN, NOT the predecessor's inherited tick. That
            // is realized as a DIFFERENT civ slot's own Dormant→Rising (which correctly stamps its OWN
            // founding tick here), NOT as the same slot keeping an inherited tick. If/when P3-CIV ever
            // makes a `Succeeded` slot re-rise IN PLACE, it MUST re-found (a fresh tick at the re-rising
            // edge), never inherit. (Whether the engine spawns a genuine successor SLOT — the succession-
            // as-new-civ identity — is a P3-CIV concern flagged for the milestone auditor, not decided
            // here; the founding-tick WRITE is correct either way: one tick per slot, at its own rise.)
            //
            // Overflowing macro-ticks clamp to `u32::MAX - 1` so the sentinel is never a false positive
            // (a year is a number, not a band — D-062).
            state.founding_tick =
                u32::try_from(ctx.macro_tick).unwrap_or(FOUNDING_TICK_UNFOUNDED.saturating_sub(1));
        }
        // A civ is "developing" this step iff it was ALREADY Rising/Mature in committed `prev` (a freshly
        // activated dormant civ does NOT also evolve/collapse the same step — it rises first, then is
        // subject to the institution/collapse machine on subsequent steps). BY-DESIGN LAG (F-M5W2b-C7): a
        // just-activated dormant civ's `complexity` / `influence_level` therefore lag one step — it only
        // rises (phase Dormant→Rising + a one-band institutions/cohesion bump) this step and first runs
        // `evolve_institutions` (which writes complexity/influence) on the NEXT step, once `committed.phase`
        // is Rising. Pinned by `activation_then_evolution_lags_one_step`.
        let was_developing = matches!(committed.phase, CivPhase::Rising | CivPhase::Mature);
        if was_developing {
            evolve_institutions(&mut state, status, cohesion_bands);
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

        // --- (1b) ELITE ACCUMULATION (cliodynamic structural-demographic driver): prosperity breeds an
        //     extractive elite. A developing civ running a sustained SURPLUS RAISES its elite level; any
        //     other state DRAINS it. Once the elite clears `CIV_ELITE_THRESHOLD`, the over-large elite
        //     ERODES social cohesion by one band INDEPENDENT of resource status — Turchin's elite
        //     overproduction → internal fracture — so a long-prosperous civ can fracture from inequality,
        //     not only from scarcity, feeding the social-fracture collapse axis (and the deepened #39
        //     trigger). PURE in committed `prev` (AC-P3-02): the elite level is the stable-index-carried
        //     `prev.civ_elite[civ]`; a bounded `u8` band (NON-conserved). Inert with no civ ⇒ byte-
        //     identical at the dry anchor (OD-7).
        // SUB-STEP INVARIANCE (AC-MR-00): the elite LEVEL is a once-per-MACRO-STEP secular accumulator —
        // advanced ONLY on the first fine sub-step (`sub_step_coord == 0`) and carried forward unchanged on
        // the rest — otherwise a per-firing `+1` would scale with `n_sub` (4× under the production
        // schedule), saturating in two macro-steps.
        let prev_elite = prev.civ_elite(civ).unwrap_or(0);
        let new_elite = if ctx.sub_step_coord == 0 {
            if was_developing && matches!(status, ResourceStatus::Surplus) {
                prev_elite.saturating_add(1).min(CIV_ELITE_MAX)
            } else {
                prev_elite.saturating_sub(1)
            }
        } else {
            prev_elite // carry forward on the non-first sub-steps (no double counting)
        };
        // The cohesion effect is an IDEMPOTENT CAP, not a per-firing decrement: once the elite clears
        // `CIV_ELITE_THRESHOLD`, social cohesion is CAPPED at Nascent regardless of how prosperity raised
        // it — so a long-prosperous civ becomes structurally FRAGILE (elite overproduction). A cap is
        // idempotent, so applying it every sub-step is sub-step-invariant AND cannot be undone by
        // `evolve_institutions`' per-sub-step surplus cohesion gain. Fragility is not auto-collapse: the
        // existing triggers (resource Deficit + Nascent → borderline; compounding under resource stress)
        // finish a fragile civ once a real stress hits — the secular crisis. A civ in eternal surplus
        // (no resource trigger) simply persists at the capped cohesion. (Turchin's structural-demographic
        // mechanism: overproduction breeds instability that a shock then realizes.)
        if new_elite >= CIV_ELITE_THRESHOLD
            && band_rank(state.cohesion) > band_rank(CivBand::Nascent)
        {
            state.cohesion = CivBand::Nascent;
        }
        if let Some(slot) = next.civ_elite.get_mut(civ) {
            *slot = new_elite;
        }

        // --- (2) Collapse + succession state machine (drive `CivPhase`). Resource EXHAUSTION OR a fully
        //     failed cohesion drives a DETERMINISTIC collapse; a sustained DEFICIT with low cohesion also
        //     collapses (a stressed society fails); a collapsing civ SUCCEEDS deterministically once its
        //     committed content recovers (a recovery band — see below). ALL the collapse AND succession
        //     predicates are DETERMINISTIC in committed state (pure function of the civ's own bands + home
        //     resource) ⇒ AC-P3-02 index-permutation-invariant (the `phase` output travels with σ).
        let collapsing_now = matches!(state.phase, CivPhase::Collapsing);
        // The MULTI-PRESSURE stress-vs-resilience model (F-M5-5): a pure function of collapse-time committed
        // state, yielding the four named scalars (`assess`) written into `next.collapse[civ]` at the collapse
        // transition. (#39) `assess.compounding` (≥ 2 distinct pressure axes whose total stress strictly
        // exceeds resilience) is now an ACTUAL collapse TRIGGER — the model's 5-axis read decides onset, not
        // merely the recorded severity. The CLEAR-CUT drivers (resource EXHAUSTION, fully-failed cohesion)
        // remain sufficient on their own (a strict SUPERSET of the old predicate — nothing that collapsed
        // before stops), and the borderline (Deficit + Nascent) driver keeps its seam modulation. `assess`
        // is pure-in-committed-`prev` and consumes NO draw, so the multi-civ conservation/determinism
        // harnesses stay closed/byte-identical at the genesis anchor (the L60 whole-workspace process rule).
        let assess = assess_collapse(prev, civ, committed, status);
        // The CLEAR-CUT collapse drivers (resource EXHAUSTION or a fully-failed cohesion) fire
        // DETERMINISTICALLY — these are unambiguous failures, NOT modulated. The BORDERLINE driver (a
        // sustained DEFICIT with merely-Nascent cohesion — a STRESSED-but-not-doomed society) is the
        // genuinely marginal case M75-STOCHASTIC-SEAMS (D-101) modulates: at the neutral lever it fires
        // deterministically (NO draw → byte-identical); at `civ_stochastic_seam_strength > 0` a PRE-RESERVED
        // seed-addressed `CIV_COLLAPSE` draw shifts the borderline onset so a stressed civ collapses a
        // little earlier/later (per-civ variety; seed-addressed ⇒ same seed reproduces — NF-1).
        let clear_cut_collapse =
            matches!(status, ResourceStatus::Exhausted) || matches!(state.cohesion, CivBand::None);
        let borderline_collapse =
            matches!(status, ResourceStatus::Deficit) && matches!(state.cohesion, CivBand::Nascent);
        // (#39) THE MULTI-PRESSURE MODEL IS NOW A TRIGGER. `assess.compounding` (≥ 2 distinct pressure axes
        // whose total stress strictly exceeds resilience — F-M5-5) collapses a civ overwhelmed on multiple
        // coupled fronts even when no single CLEAR-CUT driver has fired — BUT ONLY when the civ is also
        // under genuine RESOURCE STRESS (home status Deficit/Exhausted). A resource-HEALTHY (Surplus /
        // Stable) civ is immune to compounding collapse: it would otherwise fracture spuriously when the
        // upstream environmental/disease proxies are merely UNPOPULATED (genesis-zero in a civ-only world)
        // rather than genuinely bad. A prosperous civ can still fail — but via the cohesion-None clear-cut
        // path (e.g. #40 elite overproduction), not from environmental noise. The clear-cut drivers
        // (resource Exhausted / cohesion None) REMAIN sufficient on their own. The borderline (Deficit +
        // Nascent) driver keeps its M75-STOCHASTIC-SEAMS modulation. `assess` is a PURE function of
        // committed `prev`, consumes NO draw, genesis-inert; determinism + byte-identity hold (AC-P3-02 / OD-7).
        let resource_stressed =
            matches!(status, ResourceStatus::Deficit | ResourceStatus::Exhausted);
        let stress_collapse = was_developing
            && (clear_cut_collapse
                || (assess.compounding && resource_stressed)
                || (borderline_collapse && borderline_collapse_fires(ctx, prev, civ)));
        // A completed V1 streak (D-136) collapses through this same path; when the stress model also
        // fires, its cause wins the beat.
        let v1_reason = reasons.get(civ).copied().flatten();
        let drive_collapse = stress_collapse || (was_developing && v1_reason.is_some());
        if drive_collapse {
            state.phase = CivPhase::Collapsing;
        } else if collapsing_now && succeeds_from_collapse(status, committed) {
            // A collapsing civ transitions to Succeeded when its COMMITTED CONTENT meets the recovery band
            // (D-041(A) / F-M5W2b-C1): the home-cell resource recovered out of Exhausted/Deficit OR the
            // retained-institutions band still clears `SUCCESSION_INSTITUTION_BAND` — a PURE function of the
            // in-scope band/resource content carried by the stable civ index. NO draw (the `CIV_SUCCESSION`
            // tag is RESERVED `#[allow(dead_code)]`), so the `phase` write is content-equivariant: a
            // civ-index relabel carries the successor fate with it (AC-P3-02). The succession Beat is now
            // emitted on this content-deterministic transition.
            state.phase = CivPhase::Succeeded;
            evs.push(Event::Beat(BeatKind::civ(
                CIV_SUCCESSION_BEAT_LABEL,
                ctx.macro_tick,
                u16::try_from(civ).unwrap_or(NO_SUBJECT_CIV),
                CAUSE_SUCCESSION,
            )));
        }

        // --- (1c) The per-civ RENDER scalars (D-062): the qualitative surplus-reserve + life-expectancy
        //     bands, written EVERY firing as a pure function of committed `prev` (so they are deterministic
        //     and content-equivariant, AC-P3-02; NON-conserved — bands, never a `Stock`). surplus_reserve
        //     reads the home-cell resource STATUS (`resource_status` / `SURPLUS_THRESHOLD`); life_expectancy
        //     aggregates the committed per-cell `mortality` over the civ's CLAIMED cells (`prev.influence`).
        state.surplus_reserve = surplus_reserve_band(status);
        state.life_expectancy = life_expectancy_band(prev, civ, n_cells, n_civ);

        // WRITE the evolved per-civ state into the disjoint `next` arena (canonical civ index).
        if let Some(slot) = next.civ_state.get_mut(civ) {
            // Emit a development beat on a band advance; a collapse-onset beat on the entry into collapse.
            if band_rank(state.institutions) > band_rank(committed.institutions)
                || band_rank(state.complexity) > band_rank(committed.complexity)
            {
                evs.push(Event::Beat(BeatKind::civ(
                    CIV_DEVELOPMENT_BEAT_LABEL,
                    ctx.macro_tick,
                    u16::try_from(civ).unwrap_or(NO_SUBJECT_CIV),
                    CAUSE_NONE,
                )));
            }
            if matches!(state.phase, CivPhase::Collapsing)
                && !matches!(committed.phase, CivPhase::Collapsing)
            {
                // WHY this civ fell, in priority of the drive_collapse drivers above: a fully-spent
                // resource, then a failed cohesion (incl. #40 elite overproduction), then compounding
                // multi-pressure (#39), else the borderline sustained deficit that tipped it.
                let cause = if let (false, Some(reason)) = (stress_collapse, v1_reason) {
                    reason
                } else if matches!(status, ResourceStatus::Exhausted) {
                    CAUSE_RESOURCE_EXHAUSTION
                } else if matches!(state.cohesion, CivBand::None) {
                    CAUSE_COHESION_FRACTURE
                } else if assess.compounding && resource_stressed {
                    CAUSE_COMPOUNDING_PRESSURE
                } else {
                    CAUSE_RESOURCE_DEFICIT
                };
                evs.push(Event::Beat(BeatKind::civ(
                    CIV_COLLAPSE_BEAT_LABEL,
                    ctx.macro_tick,
                    u16::try_from(civ).unwrap_or(NO_SUBJECT_CIV),
                    cause,
                )));
            }
            *slot = state;
        }

        // --- (2b) WRITE the four named collapse scalars into `next.collapse[civ]` (F-M5-5) at the collapse
        //     transition (entry into Collapsing this firing). A deterministic function of collapse-time
        //     committed state (`assess`): SEVERITY (accumulated stress-vs-resilience ratio band), the RANKED
        //     dominant-pressure VECTOR, SURVIVOR FRACTION (post/pre population in vacated cells from the
        //     conserved Life reservoir — re-read from `next` AFTER any mortality this firing), and FINAL
        //     POPULATION. Knowledge's inheritance partition READS these (the F-M5-5 writer/reader split).
        if matches!(state.phase, CivPhase::Collapsing)
            && !matches!(committed.phase, CivPhase::Collapsing)
        {
            let scalar = collapse_scalar_of(&assess, prev, next, civ, n_cells);
            if let Some(slot) = next.collapse.get_mut(civ) {
                *slot = scalar;
            }
            // KNOWLEDGE-DISTORTION TAGS (F-M5-5 companion): stamp the collapsing civ's CONFIRMED knowledge
            // corpus with the two collapse buckets derived from its committed development bands —
            // institutional BREADTH from `institutions` (how broadly the knowledge was embedded), and
            // infrastructure DEPENDENCE from `complexity` (how much it leaned on maintained infrastructure).
            // Knowledge (id 12, after Civ id 10 this sub-step) reads these from `next.knowledge` at the SAME
            // collapse boundary — the within-sub-step writer/reader pattern the collapse scalar uses — so
            // its inheritance partition can MYTHOLOGIZE (breadth × severity) and CORRUPT (dependence) the
            // corpus. Without this stamp both tags stay `Unknown` and the mythologize/corrupt beat can never
            // fire. Deterministic (a pure map of committed bands; no draw). Runs once, at the transition.
            let breadth = civband_to_collapse_tag(state.institutions);
            let infra = civband_to_collapse_tag(state.complexity);
            let n_civ = next.n_civ;
            for cell in 0..n_cells {
                let Some(idx) = arena_idx(cell, civ, n_cells, n_civ) else {
                    continue;
                };
                // Only pay the copy-on-write clone (`Arc::make_mut`) for arenas that actually hold a
                // confirmed node to tag (M75-CLONE-COW, D-102).
                let has_confirmed = next
                    .knowledge
                    .get(idx)
                    .is_some_and(|a| ages_science::graph::has_confirmed_node(a));
                if !has_confirmed {
                    continue;
                }
                if let Some(arc) = next.knowledge.get_mut(idx) {
                    let arena = std::sync::Arc::make_mut(arc);
                    let _ =
                        ages_science::graph::set_collapse_tags_on_confirmed(arena, breadth, infra);
                }
            }
        }

        // --- (3) Trade-vs-war + REALIZED conservative cross-civ trade flux (paired `transfer_arm`) + the
        //     cross-civ KNOWLEDGE-NODE flow (F-M5-4) + the per-pair STANDING-RELATIONS leaky accumulator
        //     (F-M5-7). A SURPLUS civ (exporter) trades to the LOWEST-INDEX DEFICIT civ on a DISTINCT home
        //     cell — the pairing is by canonical civ index (deterministic, permutation-invariant). War is a
        //     distinct branch (no transfer; the unrest already raised social stress via cohesion). On a TRADE
        //     outcome knowledge-graph nodes flow exporter→importer arena; the pair's stance WARMS; on a WAR
        //     outcome the stance COOLS. The stance is READ BACK as a tilt that can flip a borderline
        //     trade/war decision (never overriding the resource+distance reading).
        if matches!(status, ResourceStatus::Surplus)
            && matches!(state.phase, CivPhase::Rising | CivPhase::Mature)
        {
            resolve_trade_or_war(ctx, prev, next, arms, civ, n_cells, evs, conquests);
        }

        // --- (4) Displacement on collapse — a conserved cell→cell `transfer_population` of a fraction of
        //     the collapsing civ's home cohort to a refuge cell (the lowest-index DISTINCT cell). Paired ⇒
        //     Population closes; intra-Population redistribution, never a death.
        if matches!(state.phase, CivPhase::Collapsing) {
            displace_population(next, &prev.civ_home_cell, civ, n_cells);
        }

        // --- (5) Figures-cast promotion (Live into the hard-capped cast; `PromotionDeferred` when full).
        //     The promoted figure's ARCHETYPE (role) + PROMINENCE band are DERIVED deterministically from
        //     the civ's EVOLVED committed context (phase / institution + complexity bands / resource status
        //     / home-cell belief), so each cast member carries an individual arc, not a flat `Founder/Local`
        //     census stamp (DEPTH-FIGURE-ARCS). Pure function of committed state — see `maybe_promote_figure`.
        if matches!(state.phase, CivPhase::Rising | CivPhase::Mature) {
            maybe_promote_figure(ctx, prev, next, &state, status, civ, n_cells, evs);
        }
    }

    // --- (6) The per-pair STANDING-RELATIONS leaky accumulator (F-M5-7): warm with trade, cool with war,
    //     drain toward neutral on lapse. A SEPARATE pure pass over ALL directed pairs in canonical
    //     (a-major, b-minor) order, reading the COMMITTED `prev` for the per-pair encounter classification +
    //     the prev stance, writing `next.standing_relations`. STEP-SIZE-INDEPENDENT (the warm/cool/leak are
    //     per-unit-time RATES integrated over `dt`). Read-old/write-new (D-041 R2). Emits a band-crossing
    //     beat (warm → allied / cool → hostile) on the committed prev-vs-next stance transition (BEATS-EMIT).
    advance_standing_relations(prev, next, ctx.dt, ctx.macro_tick, evs);
}

/// True iff `civ`'s home cell holds a strictly-positive standing live cohort (the activation gate — a
/// society forms only where there are people). Total (`.get(..)`).
fn home_has_cohort(prev: &WorldState, civ: usize) -> bool {
    match home_cell(&prev.civ_home_cell, civ, prev.n_cells) {
        Some(cell) => standing_at(prev, cell) > 0.0,
        None => false,
    }
}

/// Evolve a developing civ's institutions / cohesion / complexity bands by the qualitative resource
/// status (a saturating one-level step — anti-omniscience closed-enum bands, never a coefficient).
/// Surplus grows institutions/cohesion; deficit erodes cohesion; complexity tracks institutions (a civ is
/// as complex as its institutions support, capped by cohesion). PURE in its inputs. With `cohesion_bands`
/// false the continuous `civ_cohesion` owns cohesion (its target already carries food security), so the
/// band is left alone here.
fn evolve_institutions(state: &mut CivState, status: ResourceStatus, cohesion_bands: bool) {
    match status {
        ResourceStatus::Surplus => {
            state.institutions = band_up(state.institutions);
            if cohesion_bands {
                state.cohesion = band_up(state.cohesion);
            }
            // Mature once institutions reach the top band.
            if matches!(state.institutions, CivBand::Advanced)
                && matches!(state.phase, CivPhase::Rising)
            {
                state.phase = CivPhase::Mature;
            }
        }
        ResourceStatus::Stable => {
            // Stable holds institutions; cohesion drifts up slowly toward institutions.
            if cohesion_bands && band_rank(state.cohesion) < band_rank(state.institutions) {
                state.cohesion = band_up(state.cohesion);
            }
        }
        ResourceStatus::Deficit | ResourceStatus::Exhausted => {
            // Resource stress erodes cohesion (the failing-society driver of AC-P3-01 social mortality).
            if cohesion_bands {
                state.cohesion = band_down(state.cohesion);
            }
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

/// The canonical importer pairing for a SURPLUS exporter `civ`: the LOWEST-INDEX DEFICIT/Exhausted civ on a
/// DISTINCT home cell (the resource+distance reading — pure in committed `prev`, permutation-invariant). A
/// same-cell move is a self-transfer (skipped). `None` ⇒ no trade partner. This is the read the
/// standing-relations TILT may NEVER override (F-M5-7).
fn trade_partner(prev: &WorldState, exporter: usize, n_cells: usize) -> Option<usize> {
    let export_cell = home_cell(&prev.civ_home_cell, exporter, n_cells)?;
    let n_civ = prev.n_civ;
    for other in 0..n_civ.min(prev.civ_state.len()) {
        if other == exporter {
            continue;
        }
        let Some(import_cell) = home_cell(&prev.civ_home_cell, other, n_cells) else {
            continue;
        };
        if import_cell == export_cell {
            continue;
        }
        if matches!(
            resource_status(home_resource(prev, other)),
            ResourceStatus::Deficit | ResourceStatus::Exhausted
        ) {
            return Some(other);
        }
    }
    None
}

/// The DIRECTIONAL standing-relations index `a * n_civ + b` (the FULL `n_civ*n_civ` matrix, idx per L57 —
/// `[a][b]` and `[b][a]` INDEPENDENT). `None` on a degenerate (out-of-range / `n_civ == 0`) address.
fn standing_idx(a: usize, b: usize, n_civ: usize) -> Option<usize> {
    if n_civ == 0 || a >= n_civ || b >= n_civ {
        return None;
    }
    Some(a * n_civ + b)
}

/// The committed directional standing-relations stance `a → b`, read read-only from `prev` (genesis-NEUTRAL
/// when absent — total, NF-7). The leaky accumulator the F-M5-7 encounter tilt reads back.
fn standing_of(prev: &WorldState, a: usize, b: usize, n_civ: usize) -> u8 {
    standing_idx(a, b, n_civ)
        .and_then(|i| prev.standing_relations.get(i).copied())
        .unwrap_or(STANDING_RELATIONS_NEUTRAL)
}

/// The TRADE-vs-WAR sub-decision for a SURPLUS exporter toward its importer — the cohesion BASE reading
/// TILTED (never overridden) by the committed per-pair standing stance (F-M5-7). The BASE is deterministic
/// in committed cohesion (a LOW-cohesion exporter — cohesion at/below Nascent — raids; a cohesive one
/// trades). The TILT shifts ONLY the BORDERLINE band: a strongly-ALLIED pair (stance well above neutral)
/// trades even at the Nascent boundary; a strongly-HOSTILE pair (stance well below neutral) wars even at the
/// Developed band. It is a one-band shift of the cohesion threshold, NOT an override of the resource+distance
/// pairing (which `trade_partner` already fixed) — the spec's "read back as a tilt, never overriding the
/// resource+distance reading." Pure in committed state ⇒ AC-P3-02 (the stance is carried by the stable civ
/// index, so the decision travels with σ).
fn is_war(prev: &WorldState, exporter: usize, importer: usize, n_civ: usize) -> bool {
    let cohesion = prev
        .civ_state
        .get(exporter)
        .map_or(CivBand::None, |s| s.cohesion);
    // Base cohesion threshold: war iff cohesion <= Nascent. The TILT shifts this threshold by one band.
    let stance = standing_of(prev, exporter, importer, n_civ);
    // Allied (stance strictly above the high-band edge) LOWERS the war threshold (a borderline Nascent civ
    // still trades with a trusted ally); hostile (stance strictly below the low-band edge) RAISES it (a
    // borderline Developed civ raids a long-time rival). The edges are fixed fractions of the band ceiling.
    let allied = relations_allied(stance);
    let hostile = relations_hostile(stance);
    let base = band_rank(cohesion) <= band_rank(CivBand::Nascent);
    if allied && band_rank(cohesion) == band_rank(CivBand::Nascent) {
        false // an ally tips a borderline Nascent exporter to TRADE (tilt, not override).
    } else if hostile && band_rank(cohesion) == band_rank(CivBand::Developed) {
        true // a rival tips a borderline Developed exporter to WAR.
    } else {
        base
    }
}

/// The SEAM-MODULATED trade-vs-war decision (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL richness seam).
///
/// At the NEUTRAL lever (`prev.civ_stochastic_seam_strength <= 0`) this is EXACTLY [`is_war`] — the
/// deterministic cohesion cutoff — and consumes NO draw, so the run is BYTE-IDENTICAL to
/// pre-M75-STOCHASTIC-SEAMS AND the `DrawAddr` stream is unchanged (NF-1). When the lever is `> 0` and the
/// exporter sits on the BORDERLINE cohesion band (`Nascent`/`Developed` — the one-band flip zone the tilt
/// already identifies), a PRE-RESERVED seed-addressed `CIV_TRADE_WAR` draw (keyed by the exporter's home
/// cell + the exporter civ index — a DISTINCT coordinate per civ, AC-P0-04) is consumed and FLIPS the
/// deterministic outcome with probability `min(strength, 1)`: so two civs at the SAME borderline band can
/// split trade/war, adding per-civ variety. CLEAR-CUT bands stay deterministic (cohesion `None` always
/// wars, `Advanced` always trades — the seam only perturbs the genuinely marginal decision). Seed-addressed
/// (NF-1): the draw is a pure function of seed + coordinate, so the SAME seed reproduces the SAME outcomes
/// (deterministic, not random-each-run). Total / no-panic.
///
/// CONSERVATION (NF-2): the seam changes only the trade-vs-war CHOICE — a flip to WAR skips the paired
/// `transfer_arm` (no conserved move); a flip to TRADE performs the paired (debit==credit) Phosphorus move.
/// Either branch is conserved (`conserved_arm_magnitudes()` closes), so the choice never moves a conserved
/// total.
fn is_war_seamed(
    ctx: &StepCtx,
    prev: &WorldState,
    exporter: usize,
    importer: usize,
    n_civ: usize,
) -> bool {
    let deterministic = is_war(prev, exporter, importer, n_civ);
    // OD-7 byte-identity anchor: at the neutral (or non-finite) lever NO draw is issued ⇒ the `DrawAddr`
    // stream is unchanged. Gated POSITIVELY (finite AND strictly positive) — the inert-at-neutral pattern.
    if !seam_active(prev.civ_stochastic_seam_strength) {
        return deterministic;
    }
    let strength = prev.civ_stochastic_seam_strength;
    // Only the BORDERLINE cohesion bands flip — the clear-cut `None` (always war) / `Advanced` (always
    // trade) decisions stay deterministic so the seam perturbs only the genuinely marginal outcome.
    let cohesion = prev
        .civ_state
        .get(exporter)
        .map_or(CivBand::None, |s| s.cohesion);
    let borderline = matches!(cohesion, CivBand::Nascent | CivBand::Developed);
    if !borderline {
        return deterministic;
    }
    // The seed-addressed seam draw, keyed by the exporter (home cell + civ index) — a distinct coordinate
    // per civ (AC-P0-04). FLIP the deterministic decision iff the draw lands under the (clamped) strength.
    let Some(export_cell) = home_cell(&prev.civ_home_cell, exporter, prev.n_cells) else {
        return deterministic;
    };
    let u = clamp_unit_draw(draw_unit(civ_addr(
        ctx,
        export_cell,
        exporter,
        CIV_TRADE_WAR,
    )));
    let flip_prob = strength.clamp(0.0, 1.0);
    if u < flip_prob {
        !deterministic
    } else {
        deterministic
    }
}

/// The SEAM-MODULATED borderline-collapse onset decision (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL
/// richness seam). Applies ONLY to the genuinely marginal collapse driver (a sustained DEFICIT with
/// merely-Nascent cohesion — a stressed-but-not-doomed society); the clear-cut drivers (resource
/// EXHAUSTION, fully-failed cohesion) are decided deterministically by the caller and never reach here.
///
/// At the NEUTRAL lever (`prev.civ_stochastic_seam_strength <= 0`) this returns `true` (the borderline
/// collapse fires deterministically, EXACTLY as before) and consumes NO draw ⇒ BYTE-IDENTICAL + the
/// DrawAddr stream is unchanged (NF-1). When the lever is `> 0` a PRE-RESERVED seed-addressed `CIV_COLLAPSE`
/// draw (keyed by the civ's home cell + civ index — a distinct coordinate per civ, AC-P0-04) can SUPPRESS
/// the borderline collapse this step with probability `min(strength, 1) · CIV_COLLAPSE_SEAM_REPRIEVE` — so a
/// borderline civ that another civ collapsed at gets a reprieve this step (a little later collapse onset),
/// adding per-civ timing variety. Seed-addressed (NF-1) ⇒ same seed reproduces. The reprieve is bounded so
/// even at full strength a borderline civ collapses eventually (the deterministic clear-cut drivers still
/// bind as the deficit deepens to Exhausted). Total / no-panic.
///
/// CONSERVATION (NF-2): the seam shifts only the `phase` TRANSITION TIMING — collapse's conserved moves (the
/// paired `displace_population` redistribution) ride the SAME route whenever the civ IS collapsing, so a
/// later onset simply defers that paired (debit==credit) move; no conserved total moves.
fn borderline_collapse_fires(ctx: &StepCtx, prev: &WorldState, civ: usize) -> bool {
    let strength = prev.civ_stochastic_seam_strength;
    // OD-7 byte-identity anchor: at the neutral (or non-finite) lever NO draw is issued ⇒ the `DrawAddr`
    // stream is unchanged. A non-active lever fires the borderline collapse deterministically (as before).
    if !seam_active(strength) {
        return true;
    }
    let Some(home) = home_cell(&prev.civ_home_cell, civ, prev.n_cells) else {
        return true;
    };
    let u = clamp_unit_draw(draw_unit(civ_addr(ctx, home, civ, CIV_COLLAPSE)));
    // Reprieve probability = strength × the bounded reprieve window. A draw under it DEFERS this step's
    // borderline collapse (returns false ⇒ the civ holds); otherwise it fires deterministically.
    let reprieve = strength.clamp(0.0, 1.0) * CIV_COLLAPSE_SEAM_REPRIEVE;
    u >= reprieve
}

/// Resolve the trade-vs-war decision for a SURPLUS exporter `civ` and, on a TRADE outcome, perform BOTH the
/// REALIZED conservative cross-civ Phosphorus flux AND the cross-civ KNOWLEDGE-NODE flow.
///
/// * TRADE (resources): a paired [`Reservoirs::transfer_arm`] on the Phosphorus per-cell arm (exporter home
///   cell → importer home cell) — both legs from ONE `amount` binding ⇒ the cross-civ Phosphorus sum is
///   unchanged (closes to `ε_tol`). The importer is the canonical [`trade_partner`] (resource+distance
///   reading). Sub-stock by [`TRADE_FRACTION`] (positivity holds without a clamp).
/// * TRADE (knowledge — F-M5-4): ALONGSIDE the resource flux, [`flow_knowledge_nodes`] copies CONFIRMED
///   knowledge-graph nodes from the exporter's arena to the importer's arena in CANONICAL content-key order
///   (deterministic; NON-conserved — NO `transfer_*`). The same cell-to-cell knowledge spread within a
///   people now crosses between two.
/// * WAR: a DISTINCT branch (the dedicated [`CIV_WAR_BEAT_LABEL`]) with NO conserved transfer and NO
///   knowledge flow (the conflict's mortality already routes through the social-mortality channel via
///   reduced cohesion).
///
/// The TRADE-vs-WAR decision ([`is_war`]) is the cohesion base TILTED by the committed standing stance
/// (F-M5-7) — pure in committed `prev` (AC-P3-02). Reads the LIVE `arms` / `next` only for the move AMOUNT /
/// the arenas. Total / no-panic (NF-7).
#[allow(clippy::too_many_arguments)]
fn resolve_trade_or_war(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    arms: &mut Reservoirs,
    exporter: usize,
    n_cells: usize,
    evs: &mut Vec<Event>,
    conquests: &mut Vec<Conquest>,
) {
    let Some(export_cell) = home_cell(&prev.civ_home_cell, exporter, n_cells) else {
        return;
    };
    let n_civ = prev.n_civ;
    let Some(importer) = trade_partner(prev, exporter, n_cells) else {
        return; // no trade partner ⇒ no flux (a SURPLUS civ with no deficit neighbour simply holds).
    };
    let Some(import_cell) = home_cell(&prev.civ_home_cell, importer, n_cells) else {
        return;
    };
    // A pair already in a multi-tick war (D-136) neither trades nor raids: the war closes the route
    // (V1) and its own battles redraw the map, so a raid would double-count the conquest.
    if war::at_war(prev, exporter, importer) {
        return;
    }

    // TRADE-vs-WAR decision: the cohesion base TILTED by the committed standing stance (F-M5-7), pure in
    // committed state (AC-P3-02). War is a DISTINCT branch with NO conserved transfer + NO knowledge flow.
    // M75-STOCHASTIC-SEAMS (D-101): at the neutral lever the decision is EXACTLY `is_war` (the deterministic
    // cohesion cutoff, NO draw consumed → byte-identical); at `civ_stochastic_seam_strength > 0` the
    // PRE-RESERVED `CIV_TRADE_WAR` draw MODULATES the BORDERLINE-cohesion outcome so two civs at the same
    // borderline band can split trade/war (per-civ variety). Seed-addressed (NF-1) ⇒ same seed reproduces.
    if is_war_seamed(ctx, prev, exporter, importer, n_civ) {
        evs.push(Event::Beat(BeatKind::civ(
            CIV_WAR_BEAT_LABEL,
            ctx.macro_tick,
            u16::try_from(exporter).unwrap_or(NO_SUBJECT_CIV),
            CAUSE_WAR,
        )));
        // TERRITORIAL CONQUEST (P3-CIV DEEPEN): the raider (exporter) annexes a step of its victim's
        // (importer's) home territory. Recorded here against committed `prev` and applied to
        // `next.influence` after the PHASE-3 field rebuild (which would clobber a write made now). The
        // winner/loser/cell are pure functions of committed state ⇒ AC-P3-02 (they travel with σ).
        // TECH-WAR: how much territory this war seizes is decided HERE against committed `prev` by the
        // raider's technological advantage over its victim (neutral lever ⇒ exactly 1, byte-identical).
        conquests.push(Conquest {
            winner: exporter,
            loser: importer,
            cell: import_cell,
            step: conquest_step(prev, exporter, importer, n_cells, n_civ),
            flip: false,
        });
        return;
    }

    // TRADE branch — (a) the REALIZED conservative cross-civ Phosphorus flux. Read the LIVE exporter-cell
    // balance so the fractional move never over-debits (sub-stock by construction). Paired `transfer_arm` ⇒
    // closes. The cross-civ trade PROCESS mover (single-writer per PROCESS — D-040). Any error (out-of-range
    // cell, self-transfer) is a total no-op for this move (NF-7).
    let available = home_resource_via_arms(arms, &prev.civ_home_cell, exporter, n_cells);
    // TECH-EXPAND: an advanced exporter moves MORE along its trade routes (neutral lever ⇒ mult 1.0,
    // byte-identical). The multiplier is bounded so `TRADE_FRACTION · mult < 1` ⇒ still sub-stock.
    let amount = (TRADE_FRACTION * trade_mult(prev, exporter, n_cells, n_civ) * available).max(0.0);
    if amount.is_finite() && amount > 0.0 {
        let _ = arms.transfer_arm(Invariant::Phosphorus, export_cell, import_cell, amount);
    }

    // TRADE branch — (b) the cross-civ KNOWLEDGE-NODE flow (F-M5-4): copy CONFIRMED knowledge-graph nodes
    // from the exporter's arena to the importer's arena in CANONICAL content-key order. NON-conserved (no
    // `transfer_*`, no new arm — `conserved_arm_magnitudes()` byte-identical). A trade beat is emitted iff at
    // least one node actually flowed (recorded, never silent — §6).
    let flowed = flow_knowledge_nodes(
        ctx,
        next,
        export_cell,
        exporter,
        import_cell,
        importer,
        n_cells,
    );
    if flowed > 0 {
        evs.push(Event::Beat(BeatKind::civ(
            CIV_KNOWLEDGE_TRADE_BEAT_LABEL,
            ctx.macro_tick,
            u16::try_from(exporter).unwrap_or(NO_SUBJECT_CIV),
            CAUSE_NONE,
        )));
    }
}

/// Move a FLOW of KNOWLEDGE-GRAPH NODES from the exporter people's arena to the importer people's arena
/// along the contact (trade-route) link (F-M5-4) — the same cell-to-cell knowledge spread within a people
/// now crossing between two. CONFIRMED nodes the importer does NOT already hold (by content key) are copied
/// in CANONICAL content-key order into the importer arena via the science-graph ops (`insert_node` +
/// `confirm_node` over `next.knowledge`). NON-conserved (NO `transfer_*`). Returns the number of nodes that
/// actually flowed.
///
/// Determinism (NF-1): the source arena's CONFIRMED nodes are gathered into a fixed-size buffer, sorted by
/// the canonical content-key tuple `(sense, phenomenon, relation-type-id)` (a total order, never slot index
/// / allocation order), de-duplicated against the importer arena by content key, and inserted in that order.
/// At most one node flows per firing per content key (the importer arena's cap bounds the count, NF-3).
/// Total / no-panic: an out-of-range arena index / a full importer arena (`AtCapacity`) simply flows fewer
/// nodes. The flow magnitude is gated by a sparse per-(pair) draw so the spread is bounded (a contact does
/// not teleport an entire corpus in one tick — a measured diffusion).
fn flow_knowledge_nodes(
    ctx: &StepCtx,
    next: &mut WorldState,
    export_cell: usize,
    exporter: usize,
    import_cell: usize,
    importer: usize,
    n_cells: usize,
) -> usize {
    use ages_science::graph;
    let n_civ = next.n_civ;
    let Some(src_idx) = arena_idx(export_cell, exporter, n_cells, n_civ) else {
        return 0;
    };
    let Some(dst_idx) = arena_idx(import_cell, importer, n_cells, n_civ) else {
        return 0;
    };
    if src_idx == dst_idx {
        return 0; // a self-flow (same arena) moves nothing.
    }
    // Gather the source arena's CONFIRMED nodes (content key + band + sign), de-duplicated against the
    // importer arena by content key, into a bounded buffer. Read-only scans (no aliasing — separate borrows
    // released before the mutable insert pass).
    let mut candidates: Vec<(ContentKey, QualBand, QualSign)> = Vec::new();
    {
        let Some(src) = next.knowledge.get(src_idx) else {
            return 0;
        };
        for slot in &src.nodes {
            if let Node::Live {
                content_key,
                band,
                sign,
                confirmation: ConfirmationState::Confirmed,
                ..
            } = slot
            {
                candidates.push((*content_key, *band, *sign));
            }
        }
    }
    if candidates.is_empty() {
        return 0;
    }
    // Drop content keys the importer ALREADY holds (the cross-people spread is additive, never a duplicate).
    {
        let Some(dst) = next.knowledge.get(dst_idx) else {
            return 0;
        };
        candidates.retain(|(ck, _, _)| !arena_holds_key(dst, *ck));
    }
    // CANONICAL content-key order (NF-1): a total order over the content-key tuple — NEVER slot/alloc order.
    candidates.sort_unstable_by(|a, b| content_key_order(a.0, b.0));
    candidates.dedup_by(|a, b| content_key_eq(a.0, b.0));
    if candidates.is_empty() {
        return 0;
    }
    // A sparse per-(pair) draw bounds the per-firing flow magnitude (a measured diffusion, not a teleport):
    // flow the leading `1 + floor(u * remaining)` nodes in canonical order (≥1 once any candidate exists).
    let u = draw_unit(civ_addr(ctx, import_cell, importer, CIV_PROMOTION));
    let max_flow = candidates.len();
    // `max_flow - 1` is a small node count (bounded by the arena cap `H` < 2^53) → a lossless `as f64`.
    let remaining = small_count_to_f64(max_flow.saturating_sub(1));
    let take = (1 + f64_to_count(u * remaining)).min(max_flow);
    let mut flowed = 0usize;
    // M75-CLONE-COW (D-102): `make_mut` lazily deep-clones this one arena only while it is still
    // shared with the prior clone, then hands out a unique `&mut` (so the write never aliases `prev`).
    let Some(dst) = next
        .knowledge
        .get_mut(dst_idx)
        .map(std::sync::Arc::make_mut)
    else {
        return 0;
    };
    for (ck, band, sign) in candidates.into_iter().take(take) {
        match graph::insert_node(dst, ck, band, sign) {
            graph::InsertOutcome::Inserted(id) => {
                // The flowed node arrives CONFIRMED in the importer's corpus (a transferred, established
                // relation — the importer now holds it as known knowledge). Confirming is total (the id came
                // from the insert).
                let _ = graph::confirm_node(dst, id);
                flowed += 1;
            }
            graph::InsertOutcome::AtCapacity => break, // importer arena full ⇒ flow fewer (NF-3).
        }
    }
    flowed
}

/// The per-(cell, civ) knowledge-arena index `cell * n_civ + civ` (the L57 keying), or `None` on a
/// degenerate address (total, NF-7).
fn arena_idx(cell: usize, civ: usize, n_cells: usize, n_civ: usize) -> Option<usize> {
    if n_civ == 0 || cell >= n_cells || civ >= n_civ {
        return None;
    }
    Some(cell * n_civ + civ)
}

/// TECH-WAR — a civilization's TECH BREADTH: the PEAK realized capability count (popcount) across the
/// civ's per-cell committed `tech_capability` bitsets (the same per-(cell, civ) `cell * n_civ + civ`
/// layout `arena_idx` addresses). A civ's most technologically advanced frontier sets how decisively it
/// fights. Total scan in stable order (NF-1 / NF-7); 0 for a civ that has realized no capability.
fn civ_tech_breadth(prev: &WorldState, civ: usize, n_cells: usize, n_civ: usize) -> u32 {
    let mut peak: u32 = 0;
    for cell in 0..n_cells {
        let Some(idx) = arena_idx(cell, civ, n_cells, n_civ) else {
            continue;
        };
        if let Some(set) = prev.tech_capability.get(idx) {
            let pop: u32 = set.bits.iter().map(|w| w.count_ones()).sum();
            if pop > peak {
                peak = pop;
            }
        }
    }
    peak
}

/// TECH-WAR — the influence levels a war seizes, scaled by the raider's technological advantage over its
/// victim: `clamp(INFLUENCE_CONQUEST_STEP + floor(tech_war_strength · (raider_breadth − victim_breadth)),
/// 0, MAX_CONQUEST_STEP)`. A tech-dominant raider overruns MORE land; a raider that is the weaker party is
/// REPELLED (step 0). At the NEUTRAL lever (`tech_war_strength <= 0` / non-finite) the floor term vanishes
/// ⇒ step is EXACTLY [`INFLUENCE_CONQUEST_STEP`] (1) ⇒ BYTE-IDENTICAL to pre-TECH-WAR. A pure integer/floor
/// fn of the committed capability bitsets + the lever (no draw, no transcendental — NF-1). Total (NF-7).
fn conquest_step(
    prev: &WorldState,
    raider: usize,
    victim: usize,
    n_cells: usize,
    n_civ: usize,
) -> u8 {
    #![allow(
        clippy::neg_cmp_op_on_partial_ord,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    let lever = prev.tech_war_strength;
    if !(lever > 0.0) {
        return INFLUENCE_CONQUEST_STEP; // NEUTRAL / non-finite ⇒ exact base step ⇒ byte-identical.
    }
    let adv = i64::from(civ_tech_breadth(prev, raider, n_cells, n_civ))
        - i64::from(civ_tech_breadth(prev, victim, n_cells, n_civ));
    // floor(lever · adv): a deterministic rational reduction (no transcendental). `adv` is a small i64
    // (bounded by the capability basis), `lever` is a bounded lever ⇒ no overflow on the i64 fold.
    let scaled = (lever * adv as f64).floor() as i64;
    (i64::from(INFLUENCE_CONQUEST_STEP) + scaled).clamp(0, i64::from(MAX_CONQUEST_STEP)) as u8
}

/// TECH-EXPAND — the SURPLUS influence-seed step for `civ`, lifted by its realized capability breadth:
/// `clamp(INFLUENCE_SEED_STEP + floor(tech_expansion_lift · breadth), INFLUENCE_SEED_STEP, MAX_SEED_STEP)`.
/// An advanced civ claims ground FASTER from a surplus home. At the NEUTRAL lever (`tech_expansion_lift <=
/// 0` / non-finite) this is EXACTLY [`INFLUENCE_SEED_STEP`] (1) ⇒ byte-identical. Pure integer/floor fn of
/// the committed capability bitsets (no draw, no transcendental — NF-1). Total (NF-7). Only the GROWTH
/// (surplus injection) is lifted; the scarcity drain keeps the base step (tech does not slow decline).
fn influence_seed_step(prev: &WorldState, civ: usize, n_cells: usize, n_civ: usize) -> u8 {
    #![allow(
        clippy::neg_cmp_op_on_partial_ord,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    let lever = prev.tech_expansion_lift;
    if !(lever > 0.0) {
        return INFLUENCE_SEED_STEP; // NEUTRAL / non-finite ⇒ exact base step ⇒ byte-identical.
    }
    let breadth = i64::from(civ_tech_breadth(prev, civ, n_cells, n_civ));
    let scaled = (lever * breadth as f64).floor() as i64;
    (i64::from(INFLUENCE_SEED_STEP) + scaled)
        .clamp(i64::from(INFLUENCE_SEED_STEP), i64::from(MAX_SEED_STEP)) as u8
}

/// TECH-EXPAND — the TRADE-volume multiplier (≥ 1.0) for exporter `civ`: `1 + tech_expansion_lift ·
/// breadth/(breadth + EXPANSION_BREADTH_HALF)`, where breadth is the civ's realized capability count — an
/// advanced civ moves MORE along its trade routes. At the NEUTRAL lever (`tech_expansion_lift <= 0` /
/// non-finite) this is EXACTLY 1.0 ⇒ the trade flux is byte-identical to pre-TECH-EXPAND. Clamped so
/// `TRADE_FRACTION · mult < 1` (the move stays sub-stock — positivity holds without a clamp). A pure,
/// total, rational fn of the committed capability bitsets (denominator ≥ HALF > 0 — NF-1 / NF-7).
fn trade_mult(prev: &WorldState, civ: usize, n_cells: usize, n_civ: usize) -> f64 {
    #![allow(clippy::neg_cmp_op_on_partial_ord)]
    let lever = prev.tech_expansion_lift;
    if !(lever > 0.0) {
        return 1.0;
    }
    let breadth = f64::from(civ_tech_breadth(prev, civ, n_cells, n_civ));
    let ramp = breadth / (breadth + EXPANSION_BREADTH_HALF); // [0, 1)
    (1.0 + lever * ramp).clamp(1.0, TRADE_MULT_CAP)
}

/// True iff the arena already holds a LIVE node with content key `ck` (the cross-people dedup — additive
/// flow, never a duplicate). Scans in stable slot order (total, NF-7).
fn arena_holds_key<const H: usize, const E: usize, const D: usize>(
    arena: &ages_world::KnowledgeArena<H, E, D>,
    ck: ContentKey,
) -> bool {
    arena.nodes.iter().any(
        |slot| matches!(slot, Node::Live { content_key, .. } if content_key_eq(*content_key, ck)),
    )
}

/// A hand-written relation-type id (mirrors `ages_science::ordering::relation_type_id` — the FROZEN
/// discriminant order, §J/L106) so the canonical content-key order is stable against a future enum reorder
/// (caught by a test, not silently re-keyed). NOT `enum as u16`.
fn relation_type_id(r: ages_world::RelationType) -> u16 {
    use ages_world::RelationType;
    match r {
        RelationType::None => 0,
        RelationType::MonotoneIncreasing => 1,
        RelationType::MonotoneDecreasing => 2,
        RelationType::Threshold => 3,
        RelationType::Conservation => 4,
        RelationType::Periodic => 5,
    }
}

/// The CANONICAL content-key total order over `(sense, phenomenon, relation-type-id)` — integer ids + the
/// hand-written relation-type id (NF-1: ordering by content, never slot index). The cross-people node flow
/// (F-M5-4) inserts in THIS order so the importer arena's resulting node set is byte-reproducible.
fn content_key_order(a: ContentKey, b: ContentKey) -> std::cmp::Ordering {
    // `SenseId` / `PhenomenonId` are `u16` newtypes WITHOUT a derived `Ord` — compare the inner ids.
    a.sense
        .0
        .cmp(&b.sense.0)
        .then(a.phenomenon.0.cmp(&b.phenomenon.0))
        .then(relation_type_id(a.relation).cmp(&relation_type_id(b.relation)))
}

/// Content-key EQUALITY over the canonical tuple (the dedup key for the cross-people flow).
fn content_key_eq(a: ContentKey, b: ContentKey) -> bool {
    content_key_order(a, b) == std::cmp::Ordering::Equal
}

/// Convert a non-negative finite `f64` count to a `usize` (range-clamped before the single cast — NF-1 /
/// no UB). Used to bound the per-firing knowledge-flow magnitude. Total: non-finite / negative ⇒ 0.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn f64_to_count(x: f64) -> usize {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    x.floor().min(f64::from(u32::MAX)) as usize
}

/// Convert a SMALL count (bounded by a knowledge-arena cap `H` < 2^53, NF-3) to `f64` losslessly. Clamped to
/// the 2^53 lossless range as defence in depth before the single cast.
#[allow(clippy::cast_precision_loss)]
fn small_count_to_f64(n: usize) -> f64 {
    const LOSSLESS_MAX: usize = 1 << 53;
    (n.min(LOSSLESS_MAX)) as f64
}

/// Displace a fraction of a collapsing civ's home-cell live cohort to a refuge cell — a conserved
/// cell→cell [`WorldState::transfer_population`] on the live slot (paired ⇒ Population closes; an
/// intra-Population redistribution, NEVER a death — deaths route only through the social-mortality
/// channel, AC-P3-01). The refuge is the LOWEST-INDEX DISTINCT cell (canonical, permutation-invariant).
/// The move is sub-stock by the displacement fraction. Total / no-panic (a 1-cell world has no distinct
/// refuge ⇒ no-op; any transfer error is a total no-op for the move, NF-7).
fn displace_population(next: &mut WorldState, home_cells: &[usize], civ: usize, n_cells: usize) {
    if n_cells < 2 {
        return;
    }
    let Some(home) = home_cell(home_cells, civ, n_cells) else {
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
#[allow(clippy::too_many_arguments)]
fn maybe_promote_figure(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    state: &CivState,
    status: ResourceStatus,
    civ: usize,
    n_cells: usize,
    evs: &mut Vec<Event>,
) {
    let cell = home_cell(&prev.civ_home_cell, civ, n_cells).unwrap_or(0);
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
            // DERIVE the figure's ROLE/ARCHETYPE + PROMINENCE band deterministically from the civ's evolved
            // committed context (no new state field — both descriptors already exist on `FigureState`). The
            // derivation is a PURE function of committed bands + the home-cell belief read (DEPTH-FIGURE-ARCS).
            let role = derive_figure_role(prev, state, status, civ, cell);
            let prominence = derive_figure_prominence(state, status);
            let figure = FigureState {
                civ: civ_u16,
                content_key: u32::try_from(civ).unwrap_or(u32::MAX),
                promoted_at: ctx.macro_tick,
                role,
                prominence,
            };
            // Promote (Live) into the chosen Empty slot. `set` returns true (the index came from a slot
            // scan); `let _ =` the infallible bool.
            let _ = next.figures.set(i, FigureSlot::Live(figure));
            evs.push(Event::Beat(BeatKind::civ(
                CIV_PROMOTION_BEAT_LABEL,
                ctx.macro_tick,
                civ_u16,
                CAUSE_NONE,
            )));
        }
        None => {
            // The hard-capped cast is FULL — the promotion is BLOCKED and DEFERRED (recorded, never a
            // silent grow; NF-3). Promote nobody.
            evs.push(Event::PromotionDeferred { civ: civ_u16 });
        }
    }
}

/// Derive the promoted figure's qualitative cultural ROLE/ARCHETYPE deterministically from the civ's
/// EVOLVED committed context (DEPTH-FIGURE-ARCS). A PURE function of committed bands + the home-cell
/// belief read — NO draw, NO clock, NO new state field. The label reflects what is DRIVING the civ at
/// promotion time (a content-meaningful archetype, not a flat `Founder` census stamp), evaluated in a
/// FIXED priority order so the mapping is total and unambiguous:
///
/// * a young (Rising, not-yet-Developed-institutions) civ → [`FigureRole::Founder`] (it is still being
///   built);
/// * a civ whose home people hold an entrenched (dogmatism ≥ Moderate) crystallized religion →
///   [`FigureRole::Prophet`] (belief is the dominant force);
/// * a knowledge-deep civ (complexity ≥ Developed and ≥ its institutions) → [`FigureRole::Sage`];
/// * a stressed civ (Deficit/Exhausted home OR merely-Nascent cohesion) → [`FigureRole::Rebel`]
///   (a disruptor rises under strain);
/// * otherwise a developed, stable polity → [`FigureRole::Ruler`].
///
/// Deterministic + content-equivariant (AC-P3-02): it reads only the civ's own committed bands + its
/// home cell's committed belief, so a civ-index relabel carries the archetype with it.
fn derive_figure_role(
    prev: &WorldState,
    state: &CivState,
    status: ResourceStatus,
    civ: usize,
    cell: usize,
) -> FigureRole {
    // A still-rising civ that has not yet developed its institutions is being FOUNDED.
    if matches!(state.phase, CivPhase::Rising)
        && matches!(state.institutions, CivBand::None | CivBand::Nascent)
    {
        return FigureRole::Founder;
    }
    // A home people holding an entrenched, crystallized religion → a Prophet leads (belief drives). The
    // per-(cell, civ) belief descriptor is indexed `cell * n_civ + civ` (the canonical Belief layout —
    // see `belief.rs`), so a missing/short Vec reads as `None` (no Prophet) — total (NF-7).
    let belief = prev.belief.get(cell * prev.n_civ + civ).copied();
    let religious = belief.is_some_and(|b| {
        b.religion != 0
            && matches!(
                b.dogmatism,
                BeliefIntensity::Moderate | BeliefIntensity::High
            )
    });
    if religious {
        return FigureRole::Prophet;
    }
    // A knowledge-deep civ (complexity at least Developed and not behind its institutions) → a Sage.
    if band_rank(state.complexity) >= band_rank(CivBand::Developed)
        && band_rank(state.complexity) >= band_rank(state.institutions)
    {
        return FigureRole::Sage;
    }
    // A stressed civ (resource-strained home OR merely-Nascent cohesion) → a Rebel/disruptor rises.
    if matches!(status, ResourceStatus::Deficit | ResourceStatus::Exhausted)
        || matches!(state.cohesion, CivBand::Nascent)
    {
        return FigureRole::Rebel;
    }
    // Otherwise a developed, resource-stable polity is led by a Ruler.
    FigureRole::Ruler
}

/// Derive the promoted figure's qualitative PROMINENCE band deterministically from the civ's evolved
/// committed reach (DEPTH-FIGURE-ARCS). A PURE function of the civ's institutional depth + phase +
/// resource status (NO draw / NO new state field). A coarse band, NEVER a numeric score (anti-omniscience):
///
/// * an `Epochal` figure rises from a MATURE civ with `Advanced` institutions on a `Surplus` home
///   (a reach remembered across ages — the inheritance/myth descriptors feed off this band);
/// * a `Regional` figure from a civ that has `Developed`+ institutions (reach across the civilization);
/// * otherwise `Local` (one cell / institution — the baseline).
fn derive_figure_prominence(state: &CivState, status: ResourceStatus) -> FigureProminence {
    if matches!(state.phase, CivPhase::Mature)
        && matches!(state.institutions, CivBand::Advanced)
        && matches!(status, ResourceStatus::Surplus)
    {
        return FigureProminence::Epochal;
    }
    if band_rank(state.institutions) >= band_rank(CivBand::Developed) {
        return FigureProminence::Regional;
    }
    FigureProminence::Local
}

// =====================================================================================================
// F-M5-3 — the per-(cell, civ) INFLUENCE FIELD (a NON-conserved area-normalized transported field, D-044).
//
// Territory is a per-(cell, civ) bounded influence intensity `0..=INFLUENCE_LEVEL_MAX`. It advances/recedes
// by a TOTAL-PRESERVING cell-to-cell gradient FLUX (the transport) PLUS an explicit surplus/scarcity SEED
// (the SOLE per-civ-total-changing term). The transport debits one cell and credits a neighbour by the SAME
// bound binding, so the per-civ field total is INVARIANT under the gradient move alone — it changes ONLY by
// the SEED. NON-conserved (D-044): NO new Invariant, NO arm, `conserved_arm_magnitudes()` byte-identical.
//
// ADJACENCY (D-048#4 / OQ-2): the host lends the REAL equal-area 2-D cell `Grid` inside `StepCtx<'g>`,
// so the flux advances over `ctx.grid.neighbors(c)` — the canonical, stable neighbor adjacency of the
// actual spherical tessellation (ARCHITECTURE §3.5) — replacing the old 1-D linear cell-index chain
// (`c↔c±1`). The home-cell trade-route link (the contact link D-044 names) is STILL appended after the
// grid neighbors, in fixed order. `Grid::neighbors` is a pure function of `n_cells` (radius-independent)
// emitting a FIXED ROLE ORDER, so the adjacency stays fully deterministic (NF-1 — no HashMap, no draw, no
// discovery order). Frontiers are GRADIENTS in this field; influence flows DOWN the gradient (toward
// lower-influence neighbours) — surplus BEHIND the frontier drives the advance, scarcity AHEAD checks it.
// Sign/shape is MIND-TYPE- and MOBILITY-conditioned (a mobile / expansive mind pushes the front harder).
// Resolved in CANONICAL civ-index then ascending-cell-then-stable-neighbor order, reading the COMMITTED
// `prev.influence` and writing the disjoint `next.influence` (read-old/write-new).
// =====================================================================================================

/// Advance the per-(cell, civ) influence FIELD one firing (F-M5-3 / D-044). For each civ in canonical index
/// order: (1) the SEED driver — a SURPLUS home cell injects influence (the per-civ total grows), a SCARCITY
/// (Exhausted) home cell drains it (the total falls); (2) the TOTAL-PRESERVING gradient FLUX — influence
/// flows down the gradient to lower-influence REAL-GRID neighbours (`ctx.grid.neighbors`, D-048#4) + the
/// home-cell trade-route link, each move a paired debit/credit sharing ONE bound binding (the per-civ total
/// is invariant under transport). Reads `prev.influence`, writes `next.influence` (read-old/write-new).
/// Finally re-derives the coarse `next.civ_state[civ].influence_level` summary from the field (keeping it
/// CONSISTENT — Civ OWNS it, L57).
/// Total / no-panic (NF-7): a no-civ / 0-cell world is a no-op; every read is a total `.get(..)`.
/// A single TERRITORIAL CONQUEST decided by the trade-vs-war layer (P3-CIV DEEPEN): the victorious
/// raider (`winner`) annexes a step of the victim's (`loser`'s) influence at the victim's home `cell`.
/// All three are STABLE civ/cell indices read from committed `prev`, so the record travels with a
/// civ-index permutation (AC-P3-02). `Copy` POD — no `Stock`, no conserved quantity.
#[derive(Clone, Copy)]
struct Conquest {
    /// The victorious raider (the surplus, low-cohesion exporter) — gains territory.
    winner: usize,
    /// The defeated victim (the deficit trade-partner) — cedes territory.
    loser: usize,
    /// The contested cell (the victim's home cell) where the seizure lands.
    cell: usize,
    /// TECH-WAR: the influence levels this war seizes, scaled by the raider's tech advantage over the
    /// victim ([`conquest_step`]). At the neutral lever this is EXACTLY [`INFLUENCE_CONQUEST_STEP`] (1);
    /// `0` means the raid was REPELLED (a tech-superior defender), which also spares the defender the
    /// cohesion casualty.
    step: u8,
    /// A multi-tick war cell FLIP (D-136, [`war::pass`]) rather than a raid: the loser's whole claim at
    /// `cell` passes to the winner, applied as an order-independent batch after the raids, with no
    /// cohesion cost (war casualties already ride the social-mortality carrier).
    flip: bool,
}

/// Apply the recorded TERRITORIAL CONQUESTS to the JUST-REBUILT `next.influence` (P3-CIV DEEPEN). Each
/// seizure moves up to [`INFLUENCE_CONQUEST_STEP`] influence levels from the loser's column to the
/// winner's column at the contested cell — a TRUE transfer (the loser falls by exactly what the winner
/// rises, the winner clamped at [`INFLUENCE_LEVEL_MAX`], the loser floored at 0), so a war REDRAWS the
/// territorial map without minting or erasing influence. Applied in the canonical order the wars were
/// decided (ascending raider index), SEQUENTIALLY against the live field (so chained seizures compose
/// deterministically). After each seizure the two affected civs' coarse `influence_level` summaries are
/// re-derived to stay consistent with the field (L57 — Civ OWNS the summary). NON-conserved field
/// (D-044: no `Stock`, no arm — `conserved_arm_magnitudes()` byte-identical). Total / no-panic (NF-7):
/// every index is a checked `arena_idx` + `.get(..)`; an out-of-range entry is a no-op.
///
/// WAR CASUALTY COST (#38): each entry ALSO erodes the loser's cohesion by one band (a war's human cost) —
/// a NON-conserved band write applied here (after the main loop's `next.civ_state` writes, so it survives
/// the loser's read-old/write-new iteration) and BEFORE the territory early-continue (so a war costs the
/// loser cohesion even when no territory was seizable). Lower cohesion raises the victim's social-mortality
/// stress NEXT step (Life's paired transfer realizes the deaths). Inert at the no-civ genesis anchor.
fn apply_territorial_conquest(
    next: &mut WorldState,
    conquests: &[Conquest],
    n_cells: usize,
    n_civ: usize,
) {
    for c in conquests.iter().filter(|c| !c.flip) {
        // WAR CASUALTY COST (#38): a lost war erodes the VICTIM's cohesion by ONE band — the conflict's
        // human cost. Every `Conquest` entry is a WAR outcome (trade never records one), so this fires on
        // exactly the civs that lost a war. A NON-conserved band write (cohesion is a closed-enum band,
        // never a `Stock`), applied here — AFTER the main civ loop has fully written `next.civ_state`, so it
        // is NOT clobbered by the loser's own read-old/write-new iteration (which writes from committed
        // `prev`). Deterministic: the conquest list was decided in canonical raider-index order against
        // committed `prev`, so the band_down travels with a civ-index permutation (AC-P3-02). Lowering
        // cohesion is the intended CAUSAL path — it raises the victim's social-mortality stress NEXT step
        // (which Life realizes via the paired social-mortality transfer), NOT a Population move made here.
        // Applied BEFORE the territory-seizure early-continue below so a war ALWAYS costs the loser cohesion
        // even when no territory was seizable. INERT at the dry genesis anchor: no civs ⇒ no wars ⇒ empty
        // buffer ⇒ no-op (OD-7 byte-identity holds).
        // TECH-WAR: a REPELLED raid (step 0 — a tech-superior defender turned the attacker back) costs the
        // defender NO cohesion; otherwise a lost war erodes the victim's cohesion by one band as before.
        // At the neutral lever step is always 1, so this gate is byte-identical to the unconditional #38 cost.
        if c.step > 0 {
            cohesion::war_loss(next, c.loser);
        }
        let (Some(loser_idx), Some(winner_idx)) = (
            arena_idx(c.cell, c.loser, n_cells, n_civ),
            arena_idx(c.cell, c.winner, n_cells, n_civ),
        ) else {
            continue;
        };
        let loser_level = next.influence.get(loser_idx).copied().unwrap_or(0);
        let winner_level = next.influence.get(winner_idx).copied().unwrap_or(0);
        // The seizable amount: the TECH-WAR-scaled step (`c.step`; neutral lever ⇒ 1), capped by what the
        // loser holds AND the winner's headroom — a true transfer (never mints past MAX, never drains below 0).
        let headroom = INFLUENCE_LEVEL_MAX.saturating_sub(winner_level);
        let amount = c.step.min(loser_level).min(headroom);
        if amount == 0 {
            continue;
        }
        if let Some(slot) = next.influence.get_mut(loser_idx) {
            *slot = slot.saturating_sub(amount);
        }
        if let Some(slot) = next.influence.get_mut(winner_idx) {
            *slot = (*slot).saturating_add(amount).min(INFLUENCE_LEVEL_MAX);
        }
        // Keep each affected civ's coarse `influence_level` digest consistent with its field column.
        for civ in [c.winner, c.loser] {
            let peak = (0..n_cells)
                .filter_map(|cell| arena_idx(cell, civ, n_cells, n_civ))
                .filter_map(|i| next.influence.get(i).copied())
                .max()
                .unwrap_or(0);
            if let Some(cs) = next.civ_state.get_mut(civ) {
                cs.influence_level = peak;
            }
        }
    }
    apply_war_flips(next, conquests, n_cells, n_civ);
}

/// Apply the multi-tick war cell FLIPS (D-136) as one ORDER-INDEPENDENT batch, so the result does not
/// depend on the pair order the flips were queued in (civ-index permutation invariance): every flip's
/// loser level is read BEFORE any write; every loser column at its cell is zeroed; each winner rises to
/// the max of its own level and the levels it seized, unless it is itself a loser at that cell. The
/// affected civs' coarse `influence_level` digests are re-derived from the field.
fn apply_war_flips(next: &mut WorldState, conquests: &[Conquest], n_cells: usize, n_civ: usize) {
    let flips: Vec<&Conquest> = conquests.iter().filter(|c| c.flip).collect();
    if flips.is_empty() {
        return;
    }
    let level_at = |ws: &WorldState, cell: usize, civ: usize| {
        arena_idx(cell, civ, n_cells, n_civ)
            .and_then(|i| ws.influence.get(i).copied())
            .unwrap_or(0)
    };
    let seized: Vec<u8> = flips
        .iter()
        .map(|c| level_at(next, c.cell, c.loser))
        .collect();
    for c in &flips {
        if let Some(slot) =
            arena_idx(c.cell, c.loser, n_cells, n_civ).and_then(|i| next.influence.get_mut(i))
        {
            *slot = 0;
        }
    }
    for (c, &level) in flips.iter().zip(seized.iter()) {
        let winner_also_lost = flips
            .iter()
            .any(|o| o.cell == c.cell && o.loser == c.winner);
        if winner_also_lost {
            continue;
        }
        if let Some(slot) =
            arena_idx(c.cell, c.winner, n_cells, n_civ).and_then(|i| next.influence.get_mut(i))
        {
            *slot = (*slot).max(level).min(INFLUENCE_LEVEL_MAX);
        }
    }
    for c in &flips {
        for civ in [c.winner, c.loser] {
            let peak = (0..n_cells)
                .filter_map(|cell| arena_idx(cell, civ, n_cells, n_civ))
                .filter_map(|i| next.influence.get(i).copied())
                .max()
                .unwrap_or(0);
            if let Some(cs) = next.civ_state.get_mut(civ) {
                cs.influence_level = peak;
            }
        }
    }
}

fn advance_influence_field(ctx: &StepCtx<'_>, prev: &WorldState, next: &mut WorldState) {
    let n_civ = prev.n_civ;
    let n_cells = prev.n_cells;
    if n_civ == 0 || n_cells == 0 {
        return;
    }
    for civ in 0..n_civ {
        // Only an ALREADY-developing civ (committed phase Rising/Mature) advances its influence field — a
        // just-activating dormant civ's influence LAGS one step BY DESIGN (the same `was_developing` gate the
        // institution/complexity evolution uses, F-M5W2b-C7). A dormant/collapsed civ holds its field
        // (carried forward by the host's snapshot copy; we write it through unchanged below).
        let developing = prev
            .civ_state
            .get(civ)
            .is_some_and(|s| matches!(s.phase, CivPhase::Rising | CivPhase::Mature));
        if !developing {
            // The field (and the coarse `influence_level`) carry forward UNCHANGED — the host's snapshot copy
            // already made `next.influence` == `prev.influence` for this civ's column, and a non-developing
            // civ does not re-derive its level. A no-op for the lag (and for dormant/collapsed civs).
            continue;
        }
        // Read the COMMITTED per-cell influence column for this civ (stable cell order) into a working buffer
        // (read-old). The buffer IS the per-cell field; we mutate it then write it back into `next` (the
        // disjoint write-new). The per-civ total is tracked so we can assert/maintain total-preservation.
        let mut field: Vec<i32> = (0..n_cells)
            .map(|cell| {
                let level = arena_idx(cell, civ, n_cells, n_civ)
                    .and_then(|i| prev.influence.get(i).copied())
                    .unwrap_or(0)
                    .min(INFLUENCE_LEVEL_MAX);
                i32::from(level)
            })
            .collect();

        // (1) SEED driver (the SOLE total-changing term): a SURPLUS home cell injects influence; a SCARCITY
        //     (Exhausted) home cell drains it. The mind-type at the home cell conditions the seed MAGNITUDE
        //     (a more expansive / mobile mind seeds harder) — sign/shape mind-type-conditioned (F-M5-3).
        if let Some(home) = home_cell(&prev.civ_home_cell, civ, n_cells) {
            let status = resource_status(home_resource(prev, civ));
            let push = mind_mobility_push(prev, home);
            match status {
                ResourceStatus::Surplus => {
                    // TECH-EXPAND: the GROWTH step is lifted by the civ's tech breadth (neutral lever ⇒
                    // exactly INFLUENCE_SEED_STEP, byte-identical) — advanced civs claim ground faster.
                    let step = influence_seed_step(prev, civ, n_cells, n_civ);
                    let seed = i32::from(step) * push;
                    field[home] = (field[home] + seed).min(i32::from(INFLUENCE_LEVEL_MAX));
                }
                ResourceStatus::Exhausted => {
                    // The scarcity DRAIN keeps the base step — technology does not slow a society's decline.
                    let seed = i32::from(INFLUENCE_SEED_STEP) * push;
                    field[home] = (field[home] - seed).max(0);
                }
                ResourceStatus::Deficit | ResourceStatus::Stable => {}
            }
        }

        // (2) TOTAL-PRESERVING gradient FLUX (the transport). For each DIRECTED adjacency (from, to) in a
        //     fixed canonical order — the REAL-GRID neighbors (`ctx.grid.neighbors(c)`, ascending `c`) plus
        //     the home trade-route link — move
        //     INFLUENCE_FLUX_STEP DOWN the gradient (from the higher-influence cell to the lower) iff a
        //     gradient exists AND the destination is not scarcity-blocked. Surplus BEHIND drives, scarcity
        //     AHEAD checks. Each move debits `from` and credits `to` by the SAME amount (ONE binding) ⇒ the
        //     per-civ field total is INVARIANT under the transport (the total-preservation proof). The moves
        //     are applied SEQUENTIALLY to the working buffer in canonical order (deterministic; the field is
        //     re-read each move so an over-large move shrinks against the live buffer — never goes negative).
        let push = home_cell(&prev.civ_home_cell, civ, n_cells)
            .map_or(1, |home| mind_mobility_push(prev, home));
        gradient_flux(&mut field, ctx.grid, prev, civ, n_cells, push);

        // WRITE the evolved field back into `next.influence` (write-new, stable cell order) + re-derive the
        // coarse `influence_level` summary so it stays CONSISTENT with the field (L57 — Civ OWNS this).
        let mut peak: u8 = 0;
        for (cell, &raw) in field.iter().enumerate() {
            let level = i32_to_level(raw);
            if let Some(i) = arena_idx(cell, civ, n_cells, n_civ) {
                if let Some(slot) = next.influence.get_mut(i) {
                    *slot = level;
                }
            }
            peak = peak.max(level);
        }
        // The coarse per-civ `influence_level` summary = the civ's PEAK per-cell influence (a small bucket
        // over the field, consistent by construction — the field is the source of truth, the level a digest).
        if let Some(cs) = next.civ_state.get_mut(civ) {
            cs.influence_level = peak;
        }
    }
}

/// Clamp a working-buffer influence value to a valid level (`0..=INFLUENCE_LEVEL_MAX`) before the single
/// cast — no truncation / sign loss (the buffer is `i32`; the field is `u8`). Total.
#[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
fn i32_to_level(raw: i32) -> u8 {
    raw.clamp(0, i32::from(INFLUENCE_LEVEL_MAX)) as u8
}

/// The MIND-TYPE / MOBILITY push factor at `cell` (F-M5-3 — sign/shape mind-type- and mobility-conditioned).
/// A bounded small integer ≥ 1: a more EXPANSIVE / mobile group mind pushes the influence frontier harder.
/// Reads the per-cell `mind_type` (engine 6, per-cell) — a closed enum (anti-omniscience, no coefficient).
/// Total / no-panic (`.get(..)`).
fn mind_mobility_push(prev: &WorldState, cell: usize) -> i32 {
    match prev.mind_type.get(cell).copied().unwrap_or(MindType::None) {
        // A diffuse / distributed mind OR a hive spreads territory aggressively (a collective with no single
        // locus to defend pushes the frontier hardest); a solitary or pre-cognitive cell expands modestly.
        MindType::Diffuse | MindType::Hive => 2,
        MindType::Solitary | MindType::None => 1,
    }
}

/// Apply the TOTAL-PRESERVING gradient FLUX to a civ's per-cell influence `field` in place (F-M5-3). Moves
/// `step·push`-bounded influence DOWN each directed adjacency gradient (the REAL-GRID neighbor adjacency
/// `grid.neighbors`, D-048#4, + home trade-route link), in a FIXED canonical adjacency order. Each move
/// debits `from` and credits `to` by the SAME amount ⇒ the field total is INVARIANT (the transport-
/// conservative property). Surplus behind drives the advance; scarcity ahead (a destination at/below the
/// deficit-blocked floor) checks it. Sequential against the live buffer so a move never drives a cell
/// negative (sub-buffer by the gradient). Deterministic.
fn gradient_flux(
    field: &mut [i32],
    grid: &Grid,
    prev: &WorldState,
    civ: usize,
    n_cells: usize,
    push: i32,
) {
    // The directed adjacency list in a FIXED canonical order (NF-1): for each cell `c` in ASCENDING index
    // order, every REAL-GRID neighbor `nb` (in the grid's stable role order — `Grid::neighbors`, a pure fn
    // of `n_cells`) as the directed pair `(c, nb)`. Grid adjacency is symmetric (`ages_grid`
    // `neighbor_relation_is_symmetric`), so scanning every `c`'s neighbors yields each undirected edge in
    // BOTH directions exactly once — the same bidirectional coverage the old chain had, now over the 2-D
    // topology. We then append the home trade-route link (the contact link D-044 names). Each entry is a
    // directed (from, to) pair; we move influence DOWN the gradient (only if `from` has strictly more).
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for c in 0..n_cells {
        let Ok(cu) = u32::try_from(c) else {
            continue;
        };
        for &nb in grid.neighbors(cu) {
            edges.push((c, nb as usize));
        }
    }
    // The home trade-route link (the contact link): a directed edge from the civ's home cell to its canonical
    // trade partner's home cell (if distinct) — influence may travel the trade-route link (D-044 / L2262).
    if let Some(home) = home_cell(&prev.civ_home_cell, civ, n_cells) {
        if let Some(partner) = trade_partner(prev, civ, n_cells) {
            if let Some(pcell) = home_cell(&prev.civ_home_cell, partner, n_cells) {
                if pcell != home {
                    edges.push((home, pcell));
                }
            }
        }
    }
    let step = i32::from(INFLUENCE_FLUX_STEP) * push.max(1);
    for (from, to) in edges {
        if from >= field.len() || to >= field.len() {
            continue;
        }
        let gradient = field[from] - field[to];
        if gradient <= 0 {
            continue; // influence flows DOWN the gradient only (no uphill transport).
        }
        // Move at most `step`, at most half the gradient (so the move never INVERTS the gradient — a stable
        // frontier diffusion), at most the source's standing level (never negative), AND at most the
        // destination's HEADROOM below the cap (so the credit never saturates and silently destroys
        // influence — the cap must NEVER break total-preservation). Surplus BEHIND (`from` higher) drives;
        // scarcity AHEAD is already encoded (a scarce `to` is low ⇒ a large gradient ⇒ influence flows IN —
        // the front advances into empty/low territory, checked by the half-gradient).
        let headroom = i32::from(INFLUENCE_LEVEL_MAX) - field[to];
        let move_amt = step
            .min(gradient / 2 + gradient % 2)
            .min(field[from])
            .min(headroom)
            .max(0);
        if move_amt <= 0 {
            continue;
        }
        // The TOTAL-PRESERVING paired move: debit `from`, credit `to` by the SAME `move_amt` (one binding).
        // Bounded by `headroom` above ⇒ the credit never clamps ⇒ debit == credit EXACTLY ⇒ the per-civ field
        // total is invariant under the transport (the total-preservation proof).
        field[from] -= move_amt;
        field[to] += move_amt;
    }
}

// =====================================================================================================
// F-M5-7 — the per-civ-PAIR STANDING-RELATIONS leaky accumulator.
//
// A FULL DIRECTIONAL `n_civ*n_civ` matrix (idx `a*n_civ+b`, L57; `[a][b]`/`[b][a]` INDEPENDENT), each entry
// a bounded `u8` in `0..=STANDING_RELATIONS_MAX` (genesis-NEUTRAL). It WARMS toward the ceiling with trade,
// COOLS toward 0 with war, and DRAINS toward neutral on lapse. STEP-SIZE-INDEPENDENT: the warm/cool/leak are
// per-unit-time RATES integrated over `dt`, so n steps of dt compose the same as 1 step of n·dt (within the
// bounded `u8` rounding). Read back as the encounter TILT (`is_war`), never overriding resource+distance.
// =====================================================================================================

/// Advance the per-pair STANDING-RELATIONS leaky accumulator one firing (F-M5-7). For every DIRECTED pair
/// `(a, b)` (a ≠ b) in canonical (a-major, b-minor) order, classify `a`'s committed encounter toward `b`
/// (TRADE / WAR / lapse — a pure function of `prev`) and move the stance by the corresponding per-unit-time
/// RATE integrated over `dt` (warm toward `MAX`, cool toward `0`, leak toward `NEUTRAL`). Reads `prev`,
/// writes `next.standing_relations` (read-old/write-new). Total / no-panic (NF-7): a `n_civ < 2` world is a
/// no-op.
fn advance_standing_relations(
    prev: &WorldState,
    next: &mut WorldState,
    dt: f64,
    macro_tick: u64,
    evs: &mut Vec<Event>,
) {
    let n_civ = prev.n_civ;
    if n_civ < 2 {
        return;
    }
    let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    let n_cells = prev.n_cells;
    for a in 0..n_civ {
        // PERF (O(n^3) -> O(n^2), BYTE-IDENTICAL): `classify_encounter(a, b)` was called for ALL n_civ^2
        // pairs, and it contains `trade_partner(prev, a)` which is itself O(n_civ) — so the loop was
        // O(n_civ^3) (it dominated the civ engine + made extended-tick / saturated-n_civ runs crawl).
        // But the encounter is NON-`Lapse` for AT MOST ONE `b` per `a` (the committed `trade_partner`),
        // and that classification depends ONLY on `a` — so HOIST it out of the inner loop (computed once).
        // For every other `b` the encounter is provably `Lapse`; and `step_standing(NEUTRAL, Lapse)` is a
        // no-op (the leak rests at neutral), so a `Lapse` on an already-neutral stance can be SKIPPED
        // (`next` is the committed clone of `prev`, so the slot already holds `prev_stance == NEUTRAL`).
        // The realized `next_stance` is therefore IDENTICAL to the old all-pairs form for every pair.
        let status = resource_status(home_resource(prev, a));
        let developing = prev
            .civ_state
            .get(a)
            .is_some_and(|s| matches!(s.phase, CivPhase::Rising | CivPhase::Mature));
        let partner = if matches!(status, ResourceStatus::Surplus) && developing {
            trade_partner(prev, a, n_cells) // the SOLE non-Lapse contact this step — O(n_civ), now once per `a`
        } else {
            None
        };
        for b in 0..n_civ {
            if a == b {
                continue;
            }
            let Some(idx) = standing_idx(a, b, n_civ) else {
                continue;
            };
            let prev_stance = prev
                .standing_relations
                .get(idx)
                .copied()
                .unwrap_or(STANDING_RELATIONS_NEUTRAL);
            // A pair in a multi-tick war (D-136) cools every step, whoever its trade partner is.
            let encounter = if war::at_war(prev, a, b) {
                Encounter::War
            } else if partner == Some(b) {
                if is_war(prev, a, b, n_civ) {
                    Encounter::War
                } else {
                    Encounter::Trade
                }
            } else {
                Encounter::Lapse
            };
            // BYTE-IDENTICAL fast path: a `Lapse` on an already-neutral stance is a no-op (skip the write).
            // It also keeps the alliance terms below to pairs that have met (a non-neutral stance).
            if encounter == Encounter::Lapse && prev_stance == STANDING_RELATIONS_NEUTRAL {
                continue;
            }
            let mut next_stance = step_standing(prev_stance, encounter, dt);
            // D-136 alliance stance terms (V2 single-stance rule): belief affinity warms, divergence
            // cools, on top of the encounter step. Not applied to a pair at war.
            if encounter != Encounter::War {
                if let Some(term) = war::affinity_encounter(prev, a, b) {
                    next_stance = step_standing(next_stance, term, dt);
                }
            }
            if let Some(slot) = next.standing_relations.get_mut(idx) {
                *slot = next_stance;
            }
            // STANDING-RELATIONS band-crossing beats (BEATS-EMIT). A directed pair's committed stance just
            // moved prev_stance → next_stance (a deterministic transition in canonical (a, b) order — NO
            // draw). Emit ONCE on the FIRST crossing of the allied edge (warm → PEACE/alliance) or the
            // hostile edge (cool → standing hostility); a stance already in-band fires nothing (gated on the
            // edge, not the band membership). DISTINCT from the per-firing CIV_WAR / knowledge-trade beats.
            if !relations_allied(prev_stance) && relations_allied(next_stance) {
                evs.push(Event::Beat(BeatKind::civ(
                    CIV_RELATIONS_WARM_BEAT_LABEL,
                    macro_tick,
                    u16::try_from(a).unwrap_or(NO_SUBJECT_CIV),
                    CAUSE_NONE,
                )));
            } else if !relations_hostile(prev_stance) && relations_hostile(next_stance) {
                evs.push(Event::Beat(BeatKind::civ(
                    CIV_RELATIONS_COOL_BEAT_LABEL,
                    macro_tick,
                    u16::try_from(a).unwrap_or(NO_SUBJECT_CIV),
                    CAUSE_NONE,
                )));
            }
            // The renderer's "allied" band is exactly `relations_allied` (tellings `stance_band` >= 13),
            // so leaving it is the alliance dissolving. Lever-gated: the neutral run emits nothing new.
            if war::alliance_terms_active(prev)
                && relations_allied(prev_stance)
                && !relations_allied(next_stance)
            {
                evs.push(Event::Beat(BeatKind::civ_pair(
                    CIV_ALLIANCE_DISSOLVED_BEAT_LABEL,
                    macro_tick,
                    u16::try_from(a).unwrap_or(NO_SUBJECT_CIV),
                    u16::try_from(b).unwrap_or(NO_SUBJECT_CIV),
                    CAUSE_NONE,
                )));
            }
        }
    }
}

/// True iff a standing stance sits in the ALLIED band — strictly above the high edge
/// (`STANDING_RELATIONS_NEUTRAL + STANDING_RELATIONS_MAX / 4`), the SAME edge `is_war`'s tilt reads. A
/// crossing INTO this band marks a standing peace/alliance (the warm band-crossing beat). Total.
fn relations_allied(stance: u8) -> bool {
    stance > STANDING_RELATIONS_NEUTRAL + STANDING_RELATIONS_MAX / 4
}

/// True iff a standing stance sits in the HOSTILE band — strictly below the low edge
/// (`STANDING_RELATIONS_NEUTRAL - STANDING_RELATIONS_MAX / 4`, saturating). A crossing INTO this band marks
/// relations souring into standing hostility (the cool band-crossing beat). Total.
fn relations_hostile(stance: u8) -> bool {
    stance < STANDING_RELATIONS_NEUTRAL.saturating_sub(STANDING_RELATIONS_MAX / 4)
}

/// The committed encounter kind from `a` toward `b` this step (a pure function of `prev`, F-M5-7): TRADE if
/// `a` is a SURPLUS exporter whose canonical partner is `b` and the (untilted) decision is not war; WAR if
/// that same pairing goes to war; otherwise LAPSE (no encounter). Deterministic in committed content.
///
/// ★ This is the readable CANONICAL per-pair semantics + the unit-test spec. `advance_standing_relations`
/// does NOT call it per pair (that was O(n_civ^3) via the inner `trade_partner`): it HOISTS the per-`a`
/// part (status / developing / `trade_partner`) out of the inner loop and inlines this exact decision for
/// the single partner `b` (everyone else is `Lapse`). The inline there MUST match this function.
#[allow(dead_code)] // production hoists/inlines this (see advance_standing_relations); retained as the spec the test guards.
fn classify_encounter(prev: &WorldState, a: usize, b: usize, n_cells: usize) -> Encounter {
    if war::at_war(prev, a, b) {
        return Encounter::War;
    }
    let status = resource_status(home_resource(prev, a));
    let developing = prev
        .civ_state
        .get(a)
        .is_some_and(|s| matches!(s.phase, CivPhase::Rising | CivPhase::Mature));
    if !(matches!(status, ResourceStatus::Surplus) && developing) {
        return Encounter::Lapse;
    }
    if trade_partner(prev, a, n_cells) != Some(b) {
        return Encounter::Lapse; // `a`'s canonical contact this step is someone else (or nobody).
    }
    if is_war(prev, a, b, prev.n_civ) {
        Encounter::War
    } else {
        Encounter::Trade
    }
}

/// The kind of per-pair encounter that drives the standing-relations accumulator (F-M5-7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Encounter {
    /// A cooperative trade — WARMS the stance toward the ceiling.
    Trade,
    /// A conflict — COOLS the stance toward 0.
    War,
    /// No encounter — the stance LEAKS toward neutral.
    Lapse,
}

/// Step the bounded `u8` standing stance by the encounter's per-unit-time RATE integrated over `dt`
/// (STEP-SIZE-INDEPENDENT — the rate × dt is the level delta, so n·(rate·dt) over n steps == rate·(n·dt) over
/// one step, within the bounded `u8` rounding). WARM rises toward `STANDING_RELATIONS_MAX`, WAR falls toward
/// `0`, LAPSE drains toward `STANDING_RELATIONS_NEUTRAL`. The delta is rounded to the nearest level and
/// clamped to the band. Total / no-panic.
fn step_standing(stance: u8, encounter: Encounter, dt: f64) -> u8 {
    let cur = f64::from(stance);
    let next = match encounter {
        Encounter::Trade => {
            let target = f64::from(STANDING_RELATIONS_MAX);
            let delta = (STANDING_WARM_RATE * dt).max(0.0);
            (cur + delta).min(target)
        }
        Encounter::War => {
            let delta = (STANDING_COOL_RATE * dt).max(0.0);
            (cur - delta).max(0.0)
        }
        Encounter::Lapse => {
            let neutral = f64::from(STANDING_RELATIONS_NEUTRAL);
            let drain = (STANDING_LEAK_RATE * dt).max(0.0);
            if cur > neutral {
                (cur - drain).max(neutral)
            } else if cur < neutral {
                (cur + drain).min(neutral)
            } else {
                neutral
            }
        }
    };
    // Round to the nearest band level (round half DOWN via `(x - 0.5).ceil()` so a half-unit drain off a
    // saturated stance still MOVES — deterministic, no transcendental) and clamp to `0..=MAX`. With the
    // integer rates above, `rate·dt` is integral for the production / n=2 schedules ⇒ no rounding occurs and
    // the accumulator composes EXACTLY (step-size-independent); fractional dt rounds within ±1 (the tolerance).
    let rounded = (next - 0.5).ceil().max(0.0);
    let level = f64_to_count(rounded).min(usize::from(STANDING_RELATIONS_MAX));
    u8::try_from(level).unwrap_or(STANDING_RELATIONS_MAX)
}

// =====================================================================================================
// F-M5-5 — the MULTI-PRESSURE stress-vs-resilience collapse model + the four named collapse scalars.
//
// Collapse is driven by ACCUMULATED stress across MULTIPLE coupled pressures (famine / war / stagnation /
// zealotry / plague[Life disease] / resource-exhaustion[TRUE per-cell mineral stock] / disaster[impact/LIP
// path]) RELATIVE to RESILIENCE (surplus reserve + cohesion/complexity + belief-flexibility). A single shock
// is survivable; only COMPOUNDING (total stress strictly exceeding resilience, with ≥2 distinct pressures
// contributing) brings collapse. At collapse the model WRITES the four named scalars (D-044/F-M5-5):
// SEVERITY (stress-vs-resilience ratio band), SURVIVOR FRACTION (post/pre population in vacated cells from
// the conserved Life reservoir AFTER mortality), the RANKED dominant-pressure VECTOR (pressures ordered by
// accumulated stress, ties by fixed enum order), FINAL POPULATION. All deterministic fns of collapse-time
// state. Resource-exhaustion reads the TRUE per-cell mineral stock (a CONSEQUENCE may read truth, L AUDIT);
// plague reads Life's disease mortality; disaster reads the impact/LIP path.
// =====================================================================================================

/// The accumulated per-pressure stress contributions (one bounded score per [`PressureKind`] axis) + the
/// resilience score + whether the pressure is COMPOUNDING (the collapse trigger). A pure function of
/// collapse-time committed state. Scores are small bounded integers (qualitative pressure WEIGHTS, never a
/// continuous omniscient quantity — they rank the pressures, they are not a true value).
struct CollapseAssessment {
    /// Per-pressure accumulated stress, indexed by the [`PressureKind`] enum order (skipping `None`). A
    /// fixed-width array so the ranking is over a fixed pressure set (NF-3).
    stress: [u32; PRESSURE_AXES],
    /// The resilience score (surplus reserve + cohesion/complexity + belief-flexibility), bounded.
    resilience: u32,
    /// True iff the accumulated stress COMPOUNDS past resilience (≥ 2 distinct pressures contribute AND total
    /// stress strictly exceeds resilience) — the deepened collapse trigger (single shocks are survivable).
    compounding: bool,
}

/// The number of NAMED pressure axes (the [`PressureKind`] variants other than `None`). The collapse stress
/// vector ranks over these.
const PRESSURE_AXES: usize = 5;

/// A small banded stress score: `2` if `high`, else `1` if `mid`, else `0` (a coarse three-level pressure
/// weight — anti-omniscience, never a continuous quantity). The two predicates are pre-computed by the
/// caller (`high` should imply `mid`).
fn band_2_1_0(high: bool, mid: bool) -> u32 {
    if high {
        2
    } else {
        u32::from(mid)
    }
}

/// The [`PressureKind`] for stress-vector axis `i` (the fixed enum order — the tie-break basis). Total.
fn pressure_axis(i: usize) -> PressureKind {
    match i {
        0 => PressureKind::Environmental,
        1 => PressureKind::ResourceDepletion,
        2 => PressureKind::SocialFracture,
        3 => PressureKind::External,
        _ => PressureKind::Disease,
    }
}

/// Assess the MULTI-PRESSURE collapse model for `civ` at collapse-time committed state (F-M5-5). Reads the
/// civ's home-cell observable fields (the TRUE per-cell mineral stock for resource-exhaustion — a consequence
/// may read truth; Life's disease/mortality for plague; the impact/LIP path for disaster), its qualitative
/// bands (cohesion/complexity → social fracture + resilience), and the standing stance (external pressure).
/// Pure / total (NF-7): every read is a total `.get(..)`; scores are bounded.
fn assess_collapse(
    prev: &WorldState,
    civ: usize,
    committed: CivState,
    status: ResourceStatus,
) -> CollapseAssessment {
    let home = home_cell(&prev.civ_home_cell, civ, prev.n_cells);
    let mut stress = [0u32; PRESSURE_AXES];

    // ENVIRONMENTAL / famine pressure (axis 0): a DEFICIT/Exhausted home resource + a habitability proxy
    // (high surface temperature stress at the home cell) — a degrading resource base / climate.
    let env = match status {
        ResourceStatus::Exhausted => 2,
        ResourceStatus::Deficit => 1,
        _ => 0,
    };
    stress[0] = env;

    // RESOURCE-DEPLETION pressure (axis 1): reads the TRUE per-cell MINERAL STOCK (a depleted reservoir the
    // civ depended on — a CONSEQUENCE legitimately reads truth, distinct from the gated knowledge channels).
    let mineral = home
        .and_then(|c| prev.mineral_stocks.get(c).copied())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    // A near-zero mineral stock is exhaustion pressure; a healthy stock is none (rational threshold compare).
    stress[1] = band_2_1_0(mineral <= 0.05, mineral <= 0.2);

    // SOCIAL-FRACTURE pressure (axis 2): low cohesion / dogmatic rigidity / factional fracture — the civ's
    // own qualitative cohesion band (None = full fracture). STAGNATION (no complexity) + ZEALOTRY also fold
    // here (a rigid, stagnant society fractures internally).
    stress[2] = match committed.cohesion {
        CivBand::None => 2,
        CivBand::Nascent => 1,
        _ => 0,
    } + u32::from(matches!(committed.complexity, CivBand::None)); // stagnation adds one

    // EXTERNAL pressure (axis 3): conquest / hostility from another civ — the WORST (lowest) directional
    // standing stance TOWARD this civ across all other civs (a strongly-hostile neighbour is external
    // pressure). Reads the committed standing-relations matrix (genesis-neutral when absent).
    let n_civ = prev.n_civ;
    let mut worst_inbound = STANDING_RELATIONS_NEUTRAL;
    for other in 0..n_civ {
        if other == civ {
            continue;
        }
        let s = standing_of(prev, other, civ, n_civ);
        if s < worst_inbound {
            worst_inbound = s;
        }
    }
    stress[3] = u32::from(
        worst_inbound < STANDING_RELATIONS_NEUTRAL.saturating_sub(STANDING_RELATIONS_MAX / 4),
    );

    // DISEASE / plague pressure (axis 4): reads Life's DISEASE mortality at the home cell (the `mortality`
    // field — the realized mortality wave) AND the DISASTER (impact / LIP) path via the tectonic mode (a
    // mobile-tectonic / LIP regime raises the disaster pressure that folds into the demographic wave). A
    // mortality wave the civ could not absorb.
    let mortality = home
        .and_then(|c| prev.mortality.get(c).copied())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    let plague = band_2_1_0(mortality > 5.0, mortality > 1.0);
    // DISASTER (impact / LIP path): a mobile-tectonic regime is the LIP/impact-active path (the disaster
    // driver the spec names) — it adds to the demographic pressure axis.
    let disaster = u32::from(matches!(
        prev.tectonic_mode,
        ages_world::TectonicMode::Mobile
    ));
    stress[4] = plague + disaster;

    // RESILIENCE = surplus reserve + cohesion/complexity + belief-flexibility (inverse dogmatism). Higher
    // institutions/complexity/cohesion + a surplus home + a flexible belief raise resilience (a civ absorbs
    // more shocks). All qualitative bands (anti-omniscience). Belief-flexibility is the INVERSE of the
    // dogmatism accumulator at the home cell (a low-dogmatism civ is belief-flexible ⇒ more resilient).
    let surplus_reserve = u32::from(matches!(
        status,
        ResourceStatus::Surplus | ResourceStatus::Stable
    ));
    let cohesion_r = u32::from(band_rank(committed.cohesion));
    let complexity_r = u32::from(band_rank(committed.complexity));
    let dogmatism = home
        .and_then(|c| arena_idx(c, civ, prev.n_cells, n_civ))
        .and_then(|i| prev.dogmatism_accumulator.get(i).copied())
        .unwrap_or(0);
    // Belief-flexibility = (DOGMATISM_MAX - dogmatism) bucketed: a low accumulator ⇒ high flexibility.
    let flexibility = u32::from(dogmatism <= 4);
    let resilience = surplus_reserve + cohesion_r + complexity_r + flexibility;

    // COMPOUNDING: total stress strictly exceeds resilience AND at least TWO distinct pressure axes
    // contribute (a single shock — one axis — is survivable; only compounding brings collapse).
    let total: u32 = stress.iter().sum();
    let active_axes = stress.iter().filter(|&&s| s > 0).count();
    let compounding = total > resilience && active_axes >= 2;

    CollapseAssessment {
        stress,
        resilience,
        compounding,
    }
}

/// Build the four named [`CollapseScalar`] descriptors from a [`CollapseAssessment`] + the pre/post
/// population at collapse time (F-M5-5). SEVERITY = the stress-vs-resilience RATIO band; SURVIVOR FRACTION =
/// the LITERAL post/pre population ratio in the vacated cells from the conserved Life reservoir (post read
/// from `next` AFTER mortality, pre read from `prev` BEFORE this step's mortality — the SAME reservoir source
/// the final-population scalar reads); FINAL POPULATION = the post-collapse standing band; RANKED
/// dominant-pressure VECTOR = pressures ordered by accumulated stress DESC, ties by the fixed enum order
/// (`pressure_axis` index). Deterministic / total.
fn collapse_scalar_of(
    assess: &CollapseAssessment,
    prev: &WorldState,
    next: &WorldState,
    civ: usize,
    n_cells: usize,
) -> CollapseScalar {
    let total: u32 = assess.stress.iter().sum();
    // SEVERITY: the stress-vs-resilience RATIO band (the F-M5-5 "accumulated stress-vs-resilience ratio").
    // Use a cross-multiplied band compare (no division): ratio = total / (resilience + 1) bucketed. A
    // COMPOUNDING collapse (≥ 2 coupled pressures overwhelming resilience — the model's "single shock
    // survivable" property) raises the severity floor by one band (a deeper collapse), so a multi-pressure
    // failure is never recorded as merely Mild. A behaviour-neutral read of `assess.compounding` (it shapes
    // only the NON-conserved scalar, never the conserved trigger).
    let denom = assess.resilience + 1; // +1 so a zero-resilience civ is well-defined.
    let base_severity = if total >= denom * 3 {
        CollapseSeverity::Severe
    } else if total >= denom * 2 {
        CollapseSeverity::Moderate
    } else {
        CollapseSeverity::Mild
    };
    let severity = if assess.compounding {
        match base_severity {
            CollapseSeverity::Mild => CollapseSeverity::Moderate,
            other => other,
        }
    } else {
        base_severity
    };

    // FINAL POPULATION + SURVIVOR FRACTION read the SAME conserved-Life-reservoir live cohort at the civ's
    // home cell (its vacated cell-set — `home_cell`). FINAL POPULATION = the POST-collapse standing band read
    // from `next` (AFTER this firing's mortality terms). SURVIVOR FRACTION = the LITERAL post/pre ratio
    // (REQUIREMENTS L2340-2342): the SAME `next` (post-mortality) cohort over the `prev` (pre-collapse)
    // cohort in those cells — a true demographic remnant, NOT a severity proxy.
    let live_at = |ws: &WorldState| {
        home_cell(&prev.civ_home_cell, civ, n_cells)
            .and_then(|c| ws.lineage_population().get(c))
            .and_then(|arena| arena.get(LIVE_SLOT))
            .map_or(0.0, ages_world::Stock::value)
            .max(0.0)
    };
    let post = live_at(next); // POST-collapse (next, after mortality) — the surviving remnant.
    let pre = live_at(prev); // PRE-collapse (prev, before this step's mortality terms).
    let standing = post;
    let final_population = if standing <= 1.0 {
        FinalPopulation::Negligible
    } else if standing <= 25.0 {
        FinalPopulation::Low
    } else if standing <= 100.0 {
        FinalPopulation::Moderate
    } else {
        FinalPopulation::High
    };
    // SURVIVOR FRACTION: the LITERAL post/pre population ratio banded into the closed enum, NOT a severity
    // proxy. Cross-multiplied band edges (NF-1 / L60 — no division, matching the severity ratio's style):
    //   post/pre ≤ 1/4  ⇒ Few (small remnant);  ≤ 1/2 ⇒ Some (partial remnant);  > 1/2 ⇒ Most (shallow).
    // A non-positive pre-collapse cohort has no collapse semantics to report (no people vacated) ⇒ `None`
    // (the genesis baseline), keeping the scalar a total deterministic fn of collapse-time reservoir state.
    let survivor_fraction = if pre <= 0.0 {
        SurvivorFraction::None
    } else if post * 4.0 <= pre {
        SurvivorFraction::Few
    } else if post * 2.0 <= pre {
        SurvivorFraction::Some
    } else {
        SurvivorFraction::Most
    };

    // RANKED dominant-pressure VECTOR: order the pressure axes by accumulated stress DESC, ties broken by the
    // FIXED enum order (the axis index — `pressure_axis`). Only axes with positive stress enter the ranking;
    // the rest are `None` padding. A fixed-width sort over a small array (NF-1, no HashMap).
    let mut indexed: Vec<(usize, u32)> =
        (0..PRESSURE_AXES).map(|i| (i, assess.stress[i])).collect();
    // Sort by stress DESC, then axis index ASC (the fixed enum-order tie-break).
    indexed.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut pressures = [PressureKind::None; N_PRESSURES];
    let ranked: Vec<PressureKind> = indexed
        .into_iter()
        .filter(|&(_, score)| score > 0)
        .take(N_PRESSURES)
        .map(|(axis, _)| pressure_axis(axis))
        .collect();
    for (slot, kind) in pressures.iter_mut().zip(ranked) {
        *slot = kind;
    }

    CollapseScalar {
        severity,
        survivor_fraction,
        final_population,
        pressures,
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
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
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

    /// A leaked default fixture [`Grid`] for ctx-builders whose code path does NOT traverse the grid
    /// (the `proposed_fluxes` admissibility tests, knowledge-flow / draw-coordinate tests). The grid
    /// topology is irrelevant there — only the scalar coordinate fields are read — so a single small
    /// leaked grid (test-only, no per-call alloc churn) satisfies the `&'static Grid` borrow and keeps
    /// the helper's signature `sub_ctx(seed, tick)`. Influence-flux tests that DO traverse adjacency
    /// build an explicit `Grid` sized to their cells and call `gradient_flux`/`advance_influence_field`
    /// directly (or `sub_ctx_grid`).
    fn fixture_grid() -> &'static Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<Grid> = OnceLock::new();
        GRID.get_or_init(|| Grid::new(8, 1.0))
    }

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
        sub_ctx_grid(seed, macro_tick, fixture_grid())
    }

    /// `sub_ctx` over an EXPLICIT grid — used by the influence-flux tests that exercise real-grid
    /// adjacency through `advance_influence_field` (which reads `ctx.grid`).
    fn sub_ctx_grid(seed: u64, macro_tick: u64, grid: &Grid) -> StepCtx<'_> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid,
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
            CivilizationsEngine::worst_social_mortality(&ws, &[]).expect("a positive rate exists");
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
            let rate = social_mortality_rate(&over, cell, over.n_civ, standing, 0.0);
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
        assert!(CivilizationsEngine::worst_social_mortality(&empty, &[]).is_none());
    }

    #[test]
    fn social_mortality_rate_and_realized_are_total_on_non_finite_inputs() {
        // NF-7: a non-finite standing cohort yields a finite, non-negative rate (no NaN escape); the
        // realized-amount integrator is likewise total on non-finite rate / dt / standing.
        let ws = WorldState::with_dims(1, 0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, f64::NAN, 0.0), 0.0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, f64::INFINITY, 0.0), 0.0);
        assert_eq!(social_mortality_rate(&ws, 0, 0, -5.0, 0.0), 0.0);
        assert_eq!(realized_social_deaths(f64::NAN, 10.0, 1.0), 0.0);
        assert_eq!(realized_social_deaths(1.0, 10.0, f64::INFINITY), 0.0);
        assert_eq!(realized_social_deaths(1.0, f64::NAN, 1.0), 0.0);
        // The realized amount is clamped to the standing stock (`min(rate·dt, standing)`).
        assert_eq!(realized_social_deaths(100.0, 5.0, 1.0), 5.0);
        assert_eq!(realized_social_deaths(2.0, 100.0, 1.0), 2.0);
    }

    #[test]
    fn cohesion_stress_is_local_to_the_claiming_civ_not_a_global_worst() {
        // (#42) LOCALIZED cohesion_stress: a cell's social stress reads the cohesion of the civ that CLAIMS
        // that cell (influence > 0, else the home civ), NOT a single global worst across all civs. Two civs
        // on a 2-cell grid: civ 0 (Collapsing — maximal stress) homed at cell 0, civ 1 (Advanced cohesion —
        // zero stress) homed at cell 1. Cell 0 reports civ 0's high stress; cell 1 reports civ 1's zero
        // stress — the collapse does NOT leak into the cohesive civ's territory (the pre-#42 global-worst
        // read would have stamped cell 1 with civ 0's 1.0).
        let mut ws = WorldState::with_dims(2, 2);
        *ws.civ_state.get_mut(0).expect("slot") = CivState {
            phase: CivPhase::Collapsing,
            cohesion: CivBand::None,
            ..CivState::EMPTY
        };
        *ws.civ_state.get_mut(1).expect("slot") = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Advanced,
            ..CivState::EMPTY
        };
        // Each civ CLAIMS its own home cell (influence > 0): civ 0 @ cell 0, civ 1 @ cell 1.
        if let Some(i) = arena_idx(0, 0, 2, 2) {
            ws.influence[i] = 4;
        }
        if let Some(i) = arena_idx(1, 1, 2, 2) {
            ws.influence[i] = 4;
        }
        assert_eq!(
            cohesion_stress(&ws, 0, 2),
            1.0,
            "cell 0 (claimed by the Collapsing civ) carries maximal cohesion stress"
        );
        assert_eq!(
            cohesion_stress(&ws, 1, 2),
            0.0,
            "cell 1 (claimed by the Advanced-cohesion civ) carries ZERO stress — the collapse does NOT \
             leak across territories (LOCAL, not the global worst)"
        );

        // No claimant + no home civ ⇒ stress 0 (total). Drop the influence claims and re-home both civs off
        // a third probe cell: that cell has neither a claimant nor a home civ.
        let mut bare = WorldState::with_dims(3, 2);
        *bare.civ_state.get_mut(0).expect("slot") = CivState {
            phase: CivPhase::Collapsing,
            cohesion: CivBand::None,
            ..CivState::EMPTY
        };
        bare.civ_home_cell[0] = 0;
        bare.civ_home_cell[1] = 1;
        assert_eq!(
            cohesion_stress(&bare, 2, 2),
            0.0,
            "an un-claimed, un-homed cell has NO society ⇒ zero stress (total)"
        );
        // The Collapsing civ's OWN home cell (no influence seeded) still reports its stress via the home-civ
        // fallback (a young civ holds its home cell before its influence field seeds).
        assert_eq!(
            cohesion_stress(&bare, 0, 2),
            1.0,
            "the home-cell fallback localizes stress to the civ homed there even with no influence yet"
        );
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
        // M7E-CIV-EMERGENCE (R5): the civ-emergence draw tag is the next free index after the social-
        // mortality tag (no draw-schema bump — the whole emergence set was reserved at draw_schema_version
        // == 2). It IS consumed by production code (the per-cell emergence draw), unlike the reserved tags.
        assert_eq!(CIV_EMERGENCE, 6);
        let all = [
            CIV_INFLUENCE,
            CIV_TRADE_WAR,
            CIV_COLLAPSE,
            CIV_SUCCESSION,
            CIV_PROMOTION,
            CIV_SOCIAL_MORTALITY,
            CIV_EMERGENCE,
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
        // F-M5W2b-C8: in the CIV-ONLY set Civ moves NO Population for social deaths (it only WRITES the
        // social-mortality carrier; the conserved LIVE→DEATH move is Life's job — AC-P3-01). So the home
        // LIVE fall here is PURELY displacement (a LIVE→LIVE redistribution), NOT social deaths; the refuge
        // LIVE rose by exactly that displaced amount (the global Population total is unchanged).
        assert!(
            home_live_after < home_live_before,
            "the collapsing home cohort fell — purely from displacement (no social deaths in the civ-only set)"
        );
        assert!(
            refuge_live_after > refuge_live_before,
            "the refuge cell received displaced population (rose from {refuge_live_before} to {refuge_live_after})"
        );
    }

    #[test]
    fn collapse_on_resource_exhaustion_then_succession() {
        // F-M5W2b-C1/C4 (D-041(A)): succession is now a PURE function of committed CONTENT (no draw), so we
        // pin it at a SINGLE FIXED SEED (no `for seed in 0..16` scan) from a committed state meeting the
        // recovery band. Step 1: a mature civ at a RESOURCE-EXHAUSTED home cell collapses deterministically.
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

        // POSITIVE arm: a Collapsing civ whose COMMITTED retained-institutions band clears
        // `SUCCESSION_INSTITUTION_BAND` (Developed) succeeds deterministically — at ONE fixed seed (the
        // outcome is seed-INDEPENDENT now; the same seed value is irrelevant). Build the committed state
        // directly so the recovery band is met (institutions Developed survives the wreckage).
        let mut collapsing_recovers = WorldState::with_dims(1, 1);
        collapsing_recovers.seed_lineage_population(0, LIVE_SLOT, 100.0);
        if let Some(s) = collapsing_recovers.civ_state.get_mut(0) {
            *s = CivState {
                phase: CivPhase::Collapsing,
                institutions: CivBand::Developed, // >= SUCCESSION_INSTITUTION_BAND ⇒ a successor re-forms.
                cohesion: CivBand::None,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
        }
        let (s2, e2) = step_with(
            &collapsing_recovers,
            &schedule(1),
            &civ_only(),
            run_ctx(0xC0FF, 2),
        )
        .expect("succession step closes");
        assert_eq!(
            s2.civ_state[0].phase,
            CivPhase::Succeeded,
            "a Collapsing civ whose retained-institutions band clears SUCCESSION_INSTITUTION_BAND \
             succeeds deterministically (content-deterministic, no draw)"
        );
        // The succession Beat is emitted on the content-deterministic transition.
        assert!(
            e2.iter().any(|ev| matches!(
                ev,
                Event::Beat(BeatKind {
                    archetype_label: CIV_SUCCESSION_BEAT_LABEL,
                    ..
                })
            )),
            "the succession transition emits the succession Beat"
        );

        // NEGATIVE arm (F-M5W2b-C4): a Collapsing civ BELOW the recovery band (institutions below
        // `SUCCESSION_INSTITUTION_BAND` AND home resource still Exhausted/Deficit) STAYS Collapsing — no
        // draw can flip it, the content predicate is false.
        let mut collapsing_stays = WorldState::with_dims(1, 1);
        collapsing_stays.seed_lineage_population(0, LIVE_SLOT, 100.0);
        if let Some(s) = collapsing_stays.civ_state.get_mut(0) {
            *s = CivState {
                phase: CivPhase::Collapsing,
                institutions: CivBand::Nascent, // < SUCCESSION_INSTITUTION_BAND.
                cohesion: CivBand::None,
                complexity: CivBand::None,
                ..CivState::EMPTY
            };
        }
        // Home nutrient genesis 0 ⇒ status Exhausted ⇒ resource recovery band also false.
        let (s3, _e3) = step_with(
            &collapsing_stays,
            &schedule(1),
            &civ_only(),
            run_ctx(0xC0FF, 3),
        )
        .expect("non-succession step closes");
        assert_eq!(
            s3.civ_state[0].phase,
            CivPhase::Collapsing,
            "a Collapsing civ below the recovery band stays Collapsing (no draw flips it — F-M5W2b-C4)"
        );
    }

    #[test]
    fn dynastic_predecessor_links_a_successor_only_to_a_fallen_civ_at_its_cell() {
        // Two civ slots both homed at cell 0: civ 0 is Collapsing (fallen), civ 1 is Mature (alive). A
        // newcomer at cell 0 inherits the FALLEN civ (civ 0), never the living one; a cell with no fallen
        // civ yields no predecessor (the newcomer is founded fresh).
        let mut ws = WorldState::with_dims(2, 2);
        ws.civ_home_cell[0] = 0;
        ws.civ_home_cell[1] = 0;
        ws.civ_state[0].phase = CivPhase::Collapsing;
        ws.civ_state[0].founding_tick = 5;
        ws.civ_state[1].phase = CivPhase::Mature;
        ws.civ_state[1].founding_tick = 9;
        assert_eq!(
            dynastic_predecessor(&ws, 0),
            Some(0),
            "a newcomer at cell 0 inherits the only FALLEN civ homed there (civ 0), not the living civ 1"
        );
        assert_eq!(
            dynastic_predecessor(&ws, 1),
            None,
            "a cell with no civ homed on it has no dynastic predecessor"
        );
    }

    #[test]
    fn dynastic_predecessor_prefers_the_most_recent_fallen_dynasty() {
        // Three FALLEN civs at the same cell: the MOST RECENT (greatest founding_tick) is the immediate
        // predecessor the newcomer inherits.
        let mut ws = WorldState::with_dims(1, 3); // n_cells == 1 ⇒ every civ is genesis-homed at cell 0.
        ws.civ_state[0].phase = CivPhase::Succeeded;
        ws.civ_state[0].founding_tick = 3;
        ws.civ_state[1].phase = CivPhase::Collapsing;
        ws.civ_state[1].founding_tick = 12; // the most recent fallen dynasty.
        ws.civ_state[2].phase = CivPhase::Succeeded;
        ws.civ_state[2].founding_tick = 7;
        assert_eq!(
            dynastic_predecessor(&ws, 0),
            Some(1),
            "the immediate predecessor is the most-recently-founded fallen civ at the cell"
        );
    }

    #[test]
    fn emergence_links_and_beats_a_dynasty_when_a_successor_rises_where_one_fell() {
        // Drive a real emergence on a cell that already hosts a FALLEN civ, and assert the successor is
        // dynastically LINKED (its `civ_predecessor` carries the fallen index) AND the dynasty Beat fires.
        // A high `civ_emergence_rate` + a saturated accumulator + a mind-bearing surplus cell make the
        // emergence draw fire deterministically at the seed.
        let mut ws = WorldState::with_dims(1, 1);
        // The pre-existing civ is FALLEN (Collapsing) and homed at cell 0 (genesis fold).
        ws.civ_state[0].phase = CivPhase::Collapsing;
        ws.civ_state[0].founding_tick = 2;
        // Open the emergence source: a mind-bearing cohort, productive surplus, and a saturated hazard.
        ws.mind_type[0] = MindType::Solitary;
        ws.gpp[0] = 5.0;
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws.civ_emergence_rate = 1.0;
        ws.civ_emergence_maintenance_floor = 0.0;
        ws.civ_emergence_surplus_scale = 1.0;
        ws.civ_density_secondary_threshold = 0.0;
        ws.civ_emergence_hazard[0] = 1.0; // already saturated ⇒ exceeds nearly any unit draw.

        let mut next = ws.clone();
        let mut evs: Vec<Event> = Vec::new();
        advance_civ_emergence(&sub_ctx(0xDADD, 1), &ws, &mut next, &mut evs);

        // A new civ slot emerged at cell 0 (n_civ grew) and is dynastically linked to the fallen civ 0.
        assert_eq!(
            next.n_civ, 2,
            "a successor civ emerged on the fallen civ's cell"
        );
        assert_eq!(
            next.civ_predecessor.get(1).copied(),
            Some(0),
            "the successor (index 1) is linked to its fallen predecessor (index 0)"
        );
        assert!(
            evs.iter().any(|ev| matches!(
                ev,
                Event::Beat(BeatKind {
                    archetype_label: CIV_DYNASTY_BEAT_LABEL,
                    ..
                })
            )),
            "a dynasty Beat fires when a successor rises where a civ had fallen"
        );
    }

    #[test]
    fn prolonged_prosperity_breeds_an_elite_that_eventually_fractures_cohesion() {
        // CLIODYNAMICS (#40): a developing civ on a SUSTAINED SURPLUS home cell accumulates an extractive
        // elite (civ_elite rises to the cap); once saturated, the elite overproduction NETS a cohesion
        // decline even though prosperity rewards cohesion — so a long-prosperous civ fractures from
        // INEQUALITY, not scarcity. Asserts the elite reaches the threshold and cohesion falls below its
        // (Developed) start across the run.
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        seed_nutrient(&mut ws, 0, 1, 100.0); // home cell 0 is SURPLUS (and stays so: no trade partner)
        *ws.civ_state.get_mut(0).expect("slot") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        let mut cur = ws;
        let mut peak_elite = 0u8;
        let start_cohesion = band_rank(CivBand::Developed);
        let mut min_cohesion = start_cohesion;
        for t in 0..16u64 {
            let (next, _) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xE117E, t + 1))
                .expect("closes");
            peak_elite = peak_elite.max(next.civ_elite(0).unwrap_or(0));
            min_cohesion = min_cohesion.min(band_rank(next.civ_state[0].cohesion));
            cur = next;
        }
        assert!(
            peak_elite >= CIV_ELITE_THRESHOLD,
            "a sustained-surplus civ accumulates an extractive elite (peak {peak_elite})"
        );
        assert!(
            min_cohesion < start_cohesion,
            "elite overproduction eventually erodes cohesion below its prosperous start \
             (min {min_cohesion} < {start_cohesion})"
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
    fn figure_archetype_is_derived_from_the_civ_context_not_a_flat_founder_stamp() {
        // DEPTH-FIGURE-ARCS: the promoted figure's role/prominence are DERIVED deterministically from the
        // civ's evolved committed context (a content-meaningful archetype + reach band), not the old flat
        // `Founder`/`Local` census stamp. Each clause is a PURE function of committed bands + belief.
        let mut ws = WorldState::with_dims(1, 1);
        // Genesis belief default = secular (religion 0, no dogmatism) ⇒ never a Prophet by default.
        let civ = 0usize;
        let cell = 0usize;

        // (1) A still-rising, undeveloped-institutions civ → FOUNDER (it is being built).
        let rising = CivState {
            phase: CivPhase::Rising,
            institutions: CivBand::Nascent,
            ..CivState::EMPTY
        };
        assert_eq!(
            derive_figure_role(&ws, &rising, ResourceStatus::Stable, civ, cell),
            FigureRole::Founder
        );
        assert_eq!(
            derive_figure_prominence(&rising, ResourceStatus::Stable),
            FigureProminence::Local,
            "a nascent-institutions civ has only LOCAL reach"
        );

        // (2) A knowledge-deep civ (complexity Developed, ahead of institutions) → SAGE / REGIONAL.
        let sage_civ = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            complexity: CivBand::Developed,
            cohesion: CivBand::Developed,
            ..CivState::EMPTY
        };
        assert_eq!(
            derive_figure_role(&ws, &sage_civ, ResourceStatus::Stable, civ, cell),
            FigureRole::Sage
        );
        assert_eq!(
            derive_figure_prominence(&sage_civ, ResourceStatus::Stable),
            FigureProminence::Regional
        );

        // (3) A developed, resource-stable polity whose complexity LAGS institutions → RULER.
        let ruler_civ = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            complexity: CivBand::Nascent,
            cohesion: CivBand::Developed,
            ..CivState::EMPTY
        };
        assert_eq!(
            derive_figure_role(&ws, &ruler_civ, ResourceStatus::Stable, civ, cell),
            FigureRole::Ruler
        );

        // (4) A stressed civ (Deficit home) → REBEL/disruptor.
        assert_eq!(
            derive_figure_role(&ws, &ruler_civ, ResourceStatus::Deficit, civ, cell),
            FigureRole::Rebel
        );

        // (5) An entrenched crystallized religion in the home cell → PROPHET (belief drives).
        if let Some(b) = ws.belief.get_mut(cell) {
            b.religion = 7;
            b.dogmatism = BeliefIntensity::High;
        }
        assert_eq!(
            derive_figure_role(&ws, &ruler_civ, ResourceStatus::Stable, civ, cell),
            FigureRole::Prophet
        );

        // (6) An Advanced-institution MATURE civ on a SURPLUS home → an EPOCHAL figure (remembered).
        let epochal_civ = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            ..CivState::EMPTY
        };
        assert_eq!(
            derive_figure_prominence(&epochal_civ, ResourceStatus::Surplus),
            FigureProminence::Epochal
        );
    }

    #[test]
    fn ac_p3_02_resolution_is_invariant_to_civ_index_permutation() {
        // AC-P3-02 invariance in the CONTENT-EQUIVARIANT REGIME (`n_civ <= n_cells`, DISTINCT home cells —
        // 3 civs on 3 cells here): every per-civ semantic output is a deterministic function of committed
        // CONTENT, so permuting the per-civ input (content + home-cell resource together) un-permutes to the
        // BYTE-IDENTICAL canonical result. This is the regime where the relabel σ carries the whole input;
        // the CO-LOCATED (`n_civ > n_cells`) index-keyed tie-break is a SEPARATE, by-design carve-out pinned
        // by `ac_p3_02_colocated_civs_split_is_index_keyed_and_deterministic` (D-041(B) R2 — NOT equivariant
        // under a co-located reorder). We build a world, run a step (canonical-order result A); then build a
        // CIV-INDEX PERMUTED copy (swap the civ-state CONTENT at indices 0 and 1, and swap their home cells'
        // resources so the permutation is of the whole per-civ input), run a step; un-permute the output and
        // assert it is BYTE-IDENTICAL to A. NON-VACUOUS: a naive "resolve in presentation order" would pair
        // the surplus exporter with a DIFFERENT importer (the trade move would land on a different cell),
        // diverging the world — the canonical-index resolution makes the two byte-identical.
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
    fn ac_p3_02_succession_phase_travels_with_the_civ_index_permutation() {
        // F-M5W2b-C1 (D-041(A)): the permutation proxy now REACHES SUCCESSION (the old test dodged it by
        // using only Rising civs). A Collapsing civ that SUCCEEDS has its `phase` output (an ASSERTED
        // semantic output) computed from committed CONTENT (`succeeds_from_collapse`, no index-addressed
        // draw), so the `phase` TRAVELS with the relabel σ — this would FAIL on the old draw-gated
        // succession (a `civ_index`-addressed draw flips Succeeded↔Collapsing under σ). We swap a SUCCEEDING
        // Collapsing civ's index with another (distinct home cells, `n_civ <= n_cells`), permuting content
        // AND home-cell resource together, and assert `a.civ_state[i].phase == b.civ_state[σ(i)].phase`.
        //
        // World: 3 cells × 3 civs. civ 0 (cell 0) = Collapsing with Developed institutions ⇒ SUCCEEDS this
        // step (institutional recovery band). civ 1 (cell 1) = a benign Rising developed civ. civ 2 (cell 2)
        // = Dormant (inert). σ = (0 2): swap civ 0 ↔ civ 2.
        let build = |succ_at: usize, other_at: usize| -> WorldState {
            let mut ws = WorldState::with_dims(3, 3);
            for c in 0..3 {
                ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            }
            // The SUCCEEDING civ: Collapsing + Developed institutions (clears SUCCESSION_INSTITUTION_BAND).
            if let Some(s) = ws.civ_state.get_mut(succ_at) {
                *s = CivState {
                    phase: CivPhase::Collapsing,
                    institutions: CivBand::Developed,
                    cohesion: CivBand::None,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
            // A benign Rising civ at the OTHER swapped index (a distinct content so the swap is observable).
            if let Some(s) = ws.civ_state.get_mut(other_at) {
                *s = CivState {
                    phase: CivPhase::Rising,
                    institutions: CivBand::Nascent,
                    cohesion: CivBand::Nascent,
                    complexity: CivBand::Nascent,
                    ..CivState::EMPTY
                };
            }
            ws
        };
        // Canonical: succeeding civ at index 0, benign at index 2.
        let canonical = build(0, 2);
        // σ-permuted: the SAME two contents swapped (succeeding civ now at index 2, benign at index 0). The
        // home-cell resources are genesis-0 on both (no nutrient to permute), so σ = (0 2) carries the WHOLE
        // per-civ input.
        let permuted = build(2, 0);

        let (a, _ea) = step_with(&canonical, &schedule(1), &civ_only(), run_ctx(0x5CC1, 1))
            .expect("canonical run closes");
        let (b, _eb) = step_with(&permuted, &schedule(1), &civ_only(), run_ctx(0x5CC1, 1))
            .expect("permuted run closes");

        let sigma = |i: usize| match i {
            0 => 2,
            2 => 0,
            other => other,
        };
        // The succeeding civ's `phase` (and the whole per-civ state) TRAVELS with σ: a.civ_state[i] equals
        // the σ-permuted run's civ_state[σ(i)]. This is the content-equivariance that the draw-gated
        // succession LACKED (the C1 defect).
        for i in 0..3 {
            assert_eq!(
                a.civ_state[i].phase,
                b.civ_state[sigma(i)].phase,
                "phase output travels with σ: a.phase[{i}] == b.phase[{}] (AC-P3-02 / D-041(A))",
                sigma(i)
            );
        }
        // And non-vacuously, the succeeding civ DID reach Succeeded (the test exercises the real transition).
        assert_eq!(
            a.civ_state[0].phase,
            CivPhase::Succeeded,
            "the Collapsing civ with retained institutions succeeded (the transition is reached)"
        );
        assert_eq!(
            b.civ_state[2].phase,
            CivPhase::Succeeded,
            "the same civ at the permuted index 2 also succeeded (the fate followed the relabel)"
        );
    }

    #[test]
    fn ac_p3_02_non_vacuous_naive_order_would_differ() {
        // F-M5W2b-C3 (strengthened): this test PROVES the trade PAIRING is genuinely order-sensitive — the
        // exporter pairs with the LOWEST-INDEX deficit importer, so RESOLVING THE SAME logical civs in a
        // different INDEX ORDER lands the Phosphorus on a DIFFERENT cell, and the CANONICAL (lowest-index)
        // order recovers the deterministic invariant. (This is the C3 "pairing order-sensitivity" the
        // permutation proxy relies on for non-vacuity — NOT a canonical-vs-naive byte divergence; the
        // pairing is the order-sensitive axis.) Both deficit importers are valid partners; only the stable
        // index decides which one wins — exactly the index-keyed carve-out (D-041 R2).
        //
        // Helper: a 3-cell, 3-civ world; cell 0 is the surplus exporter, and the cell named `deficit_cell`
        // holds the LOWER-index deficit importer (the other importable cell is surplus, so it is NOT a
        // partner). Reordering which cell holds the low-index deficit moves the trade landing.
        let build = |deficit_cell: usize| -> WorldState {
            let mut ws = WorldState::with_dims(3, 3);
            for c in 0..3 {
                ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            }
            seed_nutrient(&mut ws, 0, 2, 60.0); // cell 0 surplus exporter
                                                // Make ONLY `deficit_cell` a deficit importer; the other non-exporter cell stays surplus (not a
                                                // partner). With deficit_cell=1: civ 1 (index 1) is the partner. With deficit_cell=2: civ 1 is
                                                // surplus, so civ 2 (index 2) becomes the lowest-index deficit partner.
            if deficit_cell == 1 {
                seed_nutrient(&mut ws, 1, 2, 5.0); // cell1 deficit (index 1, low) ; cell2 = -65 deficit
            } else {
                // cell1 STABLE (between deficit and surplus ⇒ neither importer nor exporter) so it is NOT a
                // partner and does NOT itself export; cell2 deficit (index 2) is then the low-index partner.
                seed_nutrient(&mut ws, 1, 2, 20.0);
            }
            for v in 0..3 {
                *ws.civ_state.get_mut(v).expect("civ slot") = CivState {
                    phase: CivPhase::Rising,
                    institutions: CivBand::Developed,
                    cohesion: CivBand::Developed,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
            ws
        };

        // CANONICAL pairing: the low-index deficit is civ 1 (cell 1) ⇒ the trade lands on cell 1, NOT cell 2.
        let w1 = build(1);
        let (n1, _e1) =
            step_with(&w1, &schedule(1), &civ_only(), run_ctx(0x4444, 1)).expect("closes");
        assert!(
            n1.nutrient()[1].value() > w1.nutrient()[1].value(),
            "the exporter paired with the LOWEST-INDEX deficit importer (cell 1)"
        );
        assert_eq!(
            n1.nutrient()[2].value().to_bits(),
            w1.nutrient()[2].value().to_bits(),
            "cell 2 (the HIGHER-index deficit) did NOT receive the trade — the pairing is index-keyed"
        );

        // REORDERED pairing: the low-index deficit is now civ 2 (cell 2) ⇒ the SAME exporter lands its
        // Phosphorus on a DIFFERENT cell (cell 2). This is the order-sensitivity the proxy depends on.
        let w2 = build(2);
        let (n2, _e2) =
            step_with(&w2, &schedule(1), &civ_only(), run_ctx(0x4444, 1)).expect("closes");
        assert!(
            n2.nutrient()[2].value() > w2.nutrient()[2].value(),
            "with the low-index deficit on cell 2, the trade lands on cell 2 — the Phosphorus landing \
             DIFFERS purely by the stable-index pairing order (proving pairing order-sensitivity)"
        );
        assert_eq!(
            n2.nutrient()[1].value().to_bits(),
            w2.nutrient()[1].value().to_bits(),
            "cell 1 (now surplus, not a partner) received nothing — the canonical index pairing decides"
        );
    }

    /// Build the co-located trade world: `n_cells=2`, `n_civ=4` (civs 0,2 co-locate on cell 0; civs 1,3 on
    /// cell 1). Cell 0 is a big SURPLUS (the two co-located exporters civ 0 + civ 2 compete to drain it);
    /// cell 1 is a DEFICIT they both supply. `surplus` is the cell-0 surplus magnitude (>= the surplus
    /// threshold) so both co-located civ 0 + civ 2 are surplus exporters competing for the shared cell.
    fn colocated_trade_world(surplus: f64) -> WorldState {
        let mut ws = WorldState::with_dims(2, 4);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        // cell0 = `surplus` (>= SURPLUS_THRESHOLD), cell1 = `surplus` negated ⇒ <=0 ⇒ Exhausted (a deficit
        // importer on a DISTINCT cell). The conserved Phosphorus sum stays 0 (paired seed).
        seed_nutrient(&mut ws, 0, 1, surplus);
        let dev = CivState {
            phase: CivPhase::Rising,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        for v in 0..4 {
            *ws.civ_state.get_mut(v).expect("civ slot") = dev;
        }
        ws
    }

    #[test]
    fn ac_p3_02_colocated_civs_split_is_index_keyed_and_deterministic() {
        // F-M5W2b-C2 / D-041(B): the DODGED case made explicit. With `n_civ > n_cells` (n_cells=2, n_civ=4)
        // TWO co-located surplus exporters (civ 0 + civ 2 on cell 0) compete to drain the SHARED cell 0,
        // sequentially in CANONICAL index order (civ 0 reads the full live balance, civ 2 reads the
        // already-drained balance ⇒ civ 2 exports a STRICTLY SMALLER amount). This index-order split is
        // PERMITTED by AC-P3-02's "nothing but the stable index" (D-041 R2 / D-040 single-writer-per-process)
        // and is a function of the STABLE CIV INDEX — NOT equivariant under a permutation that reorders the
        // co-located exporters, BY DESIGN. We pin BOTH halves of the carve-out:
        //   (i)  DETERMINISM + CONSERVATION: two identical runs are BYTE-IDENTICAL (`to_bits`) and the
        //        conserved Phosphorus sum CLOSES to ε_tol.
        //   (ii) the split is REAL/index-keyed (not dodged): the SECOND co-located exporter (higher index)
        //        exports STRICTLY LESS than the first because it reads the drained shared cell — so a
        //        co-located reorder (which civ scans first) genuinely changes the per-exporter split. We
        //        observe this index-keyed sequential drain directly via the LIVE balance the scan exposes.

        // (i) DETERMINISM: two identical runs byte-identical, conservation closes.
        let ws = colocated_trade_world(80.0);
        let before_total = nutrient_total(&ws);
        let (a, _ea) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC01D, 1)).expect("run A closes");
        let (b, _eb) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC01D, 1)).expect("run B closes");
        for c in 0..ws.n_cells {
            assert_eq!(
                a.nutrient()[c].value().to_bits(),
                b.nutrient()[c].value().to_bits(),
                "co-located trade is byte-identical across identical runs (cell {c})"
            );
        }
        let arms_after: Vec<f64> = a.nutrient().iter().map(Stock::value).collect();
        let tol = epsilon_tolerance(&arms_after, a.n_cells);
        let drift = (before_total - nutrient_total(&a)).abs();
        assert!(
            drift <= tol,
            "conservation closes for the co-located split (drift {drift} > tol {tol})"
        );

        // (ii) The SPLIT is index-keyed and REAL (not dodged): in CANONICAL order, civ 0 (lower index)
        // drains the shared cell 0 FIRST (full balance), then civ 2 reads the drained balance ⇒ civ 2's
        // export is STRICTLY SMALLER. We re-derive the two sequential exports the canonical scan produces
        // and assert the first > the second — i.e., WHICH co-located exporter exports more is keyed to the
        // stable civ index; a co-located reorder would swap the larger share (not equivariant, by design).
        let b0 = 80.0_f64; // cell0 live surplus at the start of the firing
        let first_export = TRADE_FRACTION * b0; // civ 0 reads the full balance
        let second_export = TRADE_FRACTION * (b0 - first_export); // civ 2 reads the drained balance
        assert!(
            first_export > second_export,
            "the lower-index co-located exporter trades a STRICTLY LARGER share (index-keyed sequential \
             drain: {first_export} > {second_export}) — the split is NOT equivariant under a co-located \
             reorder, by design (D-041(B) R2 carve-out)"
        );
        // And the realized cell-0 drain matches BOTH sequential exports having fired (cell 0 fell by the sum
        // of the two index-ordered exports — proving both co-located exporters drained the shared cell).
        let cell0_after = a.nutrient()[0].value();
        let expected_after = b0 - first_export - second_export;
        assert!(
            (cell0_after - expected_after).abs() <= tol,
            "the shared cell 0 was drained by BOTH co-located exporters in index order \
             (after {cell0_after} ≈ {expected_after})"
        );
        // The whole drained quantity landed on the shared deficit cell 1 (the lowest-index distinct-cell
        // deficit importer — the index-keyed pairing): cell 1 rose by the same sum.
        let cell1_gain = a.nutrient()[1].value() - ws.nutrient()[1].value();
        assert!(
            (cell1_gain - (first_export + second_export)).abs() <= tol,
            "the shared importer cell 1 received both co-located exporters' trades (index-keyed pairing)"
        );
    }

    #[test]
    fn low_cohesion_surplus_exporter_goes_to_war_no_transfer_and_war_beat() {
        // F-M5W2b-C5: the WAR branch (previously entirely UNTESTED, and mislabelled as a DEVELOPMENT beat).
        // A SURPLUS exporter with LOW cohesion (cohesion at the Nascent floor or below) RAIDS rather than
        // trades: a DISTINCT war branch with (1) NO conserved Phosphorus transfer (the raid's mortality
        // already routes through the social-mortality channel via reduced cohesion) and (2) the dedicated
        // `CIV_WAR_BEAT_LABEL` (no longer the development beat). We build a surplus exporter (civ 0 @ cell 0)
        // with Nascent cohesion + a deficit importer (civ 1 @ cell 1) so the trade-vs-war branch is reached.
        let mut ws = WorldState::with_dims(2, 2);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 surplus (exporter), cell1 = -60 ⇒ Exhausted (importer)
                                            // civ 0: Mature, Advanced institutions (so it is developing + surplus-classified), but NASCENT
                                            // cohesion ⇒ the war branch fires. civ 1: a plain developing importer.
        *ws.civ_state.get_mut(0).expect("civ slot") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Nascent, // <= Nascent ⇒ WAR
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        *ws.civ_state.get_mut(1).expect("civ slot") = CivState {
            phase: CivPhase::Rising,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };

        let surplus_before = ws.nutrient()[0].value();
        let deficit_before = ws.nutrient()[1].value();
        let (next, evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x44A2, 1)).expect("war step closes");

        // (1) NO conserved Phosphorus transfer on the trade arm: the exporter cell and importer cell are
        // BYTE-UNCHANGED (war moves nothing). (The Phosphorus sum trivially closes — nothing moved.)
        assert_eq!(
            next.nutrient()[0].value().to_bits(),
            surplus_before.to_bits(),
            "WAR moves NO Phosphorus out of the exporter cell"
        );
        assert_eq!(
            next.nutrient()[1].value().to_bits(),
            deficit_before.to_bits(),
            "WAR delivers NO Phosphorus to the would-be importer cell"
        );
        // (2) the WAR beat label is emitted (the dedicated label), NOT silently the development beat.
        assert!(
            evs.iter().any(|ev| matches!(
                ev,
                Event::Beat(BeatKind {
                    archetype_label: CIV_WAR_BEAT_LABEL,
                    ..
                })
            )),
            "the war branch emits the dedicated CIV_WAR_BEAT_LABEL (F-M5W2b-C5)"
        );
    }

    #[test]
    fn war_seizes_a_step_of_the_loser_home_territory_for_the_winner() {
        // TERRITORIAL CONQUEST (P3-CIV DEEPEN), isolated by an A/B on the raider's COHESION only: Nascent
        // ⇒ war + conquest, Developed ⇒ trade + no conquest. The influence field's seed reads the
        // COMMITTED (pre-this-step) resource and never reads cohesion, so the field is IDENTICAL across
        // the two runs within this single step — the ONLY difference is the conquest, which plants the
        // winner's flag on the loser's home cell and cedes a level of the loser's territory there.
        let build = |raider_cohesion: CivBand| {
            let mut ws = WorldState::with_dims(2, 2);
            for c in 0..2 {
                ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            }
            seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 surplus exporter; cell1 Exhausted importer.
                                                // The victim (civ 1) holds developed territory on its home cell 1 (something to seize).
            if let Some(i) = arena_idx(1, 1, 2, 2) {
                ws.influence[i] = 6;
            }
            *ws.civ_state.get_mut(0).expect("slot") = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Advanced,
                cohesion: raider_cohesion,
                complexity: CivBand::Advanced,
                ..CivState::EMPTY
            };
            *ws.civ_state.get_mut(1).expect("slot") = CivState {
                phase: CivPhase::Rising,
                institutions: CivBand::Developed,
                cohesion: CivBand::Developed,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
            let (next, evs) =
                step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x44A2, 1)).expect("step closes");
            let winner_terr = arena_idx(1, 0, 2, 2)
                .and_then(|i| next.influence.get(i).copied())
                .unwrap_or(0);
            let loser_terr = arena_idx(1, 1, 2, 2)
                .and_then(|i| next.influence.get(i).copied())
                .unwrap_or(0);
            let war = evs.iter().any(|e| {
                matches!(
                    e,
                    Event::Beat(BeatKind {
                        archetype_label: CIV_WAR_BEAT_LABEL,
                        ..
                    })
                )
            });
            (winner_terr, loser_terr, war)
        };
        let (war_winner, war_loser, war_fired) = build(CivBand::Nascent); // war ⇒ conquest
        let (trade_winner, trade_loser, trade_war) = build(CivBand::Developed); // trade ⇒ no conquest
        assert!(war_fired, "the Nascent-cohesion raider goes to war");
        assert!(!trade_war, "the cohesive raider trades rather than raiding");
        assert_eq!(
            war_winner,
            trade_winner + INFLUENCE_CONQUEST_STEP,
            "conquest plants the winner's flag on the loser's home cell (one extra level vs the no-war \
             baseline): war={war_winner}, trade-baseline={trade_winner}"
        );
        assert_eq!(
            trade_loser - war_loser,
            INFLUENCE_CONQUEST_STEP,
            "conquest cedes exactly one level of the loser's home territory: war={war_loser}, \
             trade-baseline={trade_loser}"
        );
    }

    #[test]
    fn war_lowers_the_raided_victim_cohesion_by_one_band() {
        // (#38) WAR CASUALTY COST: a lost war erodes the VICTIM's (importer's) cohesion by one band — the
        // conflict's human cost. An A/B on the RAIDER's cohesion isolates it: Nascent ⇒ war (victim's
        // cohesion falls), Developed ⇒ trade (victim's cohesion is NOT cut by a war). The victim civ 1
        // starts at Developed cohesion in both runs; only the war run cedes a band. The casualty is applied
        // to the COMMITTED `next.civ_state[victim]` (after the main loop), so it survives the victim's own
        // read-old/write-new iteration. Deterministic + INERT with no war.
        let build = |raider_cohesion: CivBand| {
            let mut ws = WorldState::with_dims(2, 2);
            for c in 0..2 {
                ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            }
            seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 surplus exporter; cell1 Exhausted importer (victim).
            *ws.civ_state.get_mut(0).expect("slot") = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Advanced,
                cohesion: raider_cohesion,
                complexity: CivBand::Advanced,
                ..CivState::EMPTY
            };
            // The victim (civ 1): a developing importer starting at DEVELOPED cohesion (something to lose).
            *ws.civ_state.get_mut(1).expect("slot") = CivState {
                phase: CivPhase::Rising,
                institutions: CivBand::Developed,
                cohesion: CivBand::Developed,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
            let (next, evs) =
                step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x44C0, 1)).expect("step closes");
            let war = evs.iter().any(|e| {
                matches!(
                    e,
                    Event::Beat(BeatKind {
                        archetype_label: CIV_WAR_BEAT_LABEL,
                        ..
                    })
                )
            });
            (next.civ_state[1].cohesion, war)
        };
        let (war_victim_cohesion, war_fired) = build(CivBand::Nascent); // war ⇒ casualty
        let (trade_victim_cohesion, trade_war) = build(CivBand::Developed); // trade ⇒ no casualty
        assert!(war_fired, "the Nascent-cohesion raider goes to war");
        assert!(!trade_war, "the cohesive raider trades (no war)");
        // The TRADE-run victim keeps its committed Developed cohesion (its own evolution holds it under a
        // Deficit/Exhausted home — it does NOT rise, but the war casualty did not touch it).
        assert!(
            band_rank(war_victim_cohesion) < band_rank(trade_victim_cohesion),
            "a lost war drops the victim's committed cohesion BELOW the no-war baseline: \
             war={war_victim_cohesion:?}, trade-baseline={trade_victim_cohesion:?}"
        );
        assert_eq!(
            war_victim_cohesion,
            band_down(trade_victim_cohesion),
            "the war casualty is exactly ONE band of cohesion (band_down on the victim)"
        );
    }

    #[test]
    fn activation_then_evolution_lags_one_step() {
        // F-M5W2b-C7: a just-activated dormant civ's complexity/influence_level lag ONE step by design (the
        // `was_developing` gate reads `committed.phase`). Step 1: a Dormant civ with a home cohort ACTIVATES
        // to Rising (a one-band institutions/cohesion bump) but does NOT run `evolve_institutions` (which
        // writes complexity/influence) — so complexity/influence stay at genesis this step. Step 2: now that
        // committed.phase is Rising, evolution runs and complexity/influence advance.
        // A surplus home cell so once developing the civ evolves complexity/influence upward.
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 (civ0 home) surplus
                                            // civ 0 starts DORMANT (genesis EMPTY) with a home cohort ⇒ it activates step 1.
        let (s1, _e1) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xA111, 1)).expect("activation step");
        assert_eq!(
            s1.civ_state[0].phase,
            CivPhase::Rising,
            "the dormant civ activated to Rising"
        );
        assert_eq!(
            s1.civ_state[0].complexity,
            CivBand::None,
            "complexity LAGS: it is still genesis (None) the activation step (was_developing gate)"
        );
        assert_eq!(
            s1.civ_state[0].influence_level, 0,
            "influence_level LAGS: still 0 the activation step"
        );
        // Step 2: now committed.phase is Rising ⇒ evolution runs ⇒ complexity/influence advance.
        let (s2, _e2) =
            step_with(&s1, &schedule(1), &civ_only(), run_ctx(0xA111, 2)).expect("evolution step");
        assert!(
            band_rank(s2.civ_state[0].complexity) > band_rank(s1.civ_state[0].complexity)
                || s2.civ_state[0].influence_level > s1.civ_state[0].influence_level,
            "after activation, the NEXT step evolves complexity/influence (the lag is exactly one step)"
        );
    }

    #[test]
    fn dynastic_successor_with_a_developed_predecessor_starts_more_developed() {
        // (#41) DYNASTIC INHERITANCE: a successor ACTIVATING (Dormant->Rising) with a recorded predecessor
        // whose retained institutions were HIGH (Developed+) inherits a head start — its starting
        // institutions are bumped ONE band above the fresh-founding level. A/B on the predecessor link only:
        // a fresh founding rises to Nascent institutions; a dynasty on a Developed predecessor rises to
        // Developed. Two civs: civ 0 is the FALLEN predecessor (homed at cell 0); civ 1 is the Dormant
        // successor (homed at cell 1, with its own home cohort so it activates). The successor's predecessor
        // LINK is the only difference between the two runs.
        let build = |link_predecessor: bool, pred_institutions: CivBand| {
            let mut ws = WorldState::with_dims(2, 2);
            ws.seed_lineage_population(1, LIVE_SLOT, 100.0); // the successor's home cohort (cell 1).
                                                             // civ 0: the FALLEN predecessor (Collapsing) homed at cell 0, carrying `pred_institutions`.
            *ws.civ_state.get_mut(0).expect("slot") = CivState {
                phase: CivPhase::Collapsing,
                institutions: pred_institutions,
                cohesion: CivBand::None,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
            // civ 1: a Dormant successor (genesis EMPTY) — it activates this step (home cohort at cell 1).
            // Genesis civ_home_cell[1] = 1 % 2 = 1 (its own distinct cell).
            if link_predecessor {
                ws.civ_predecessor[1] = 0; // the dynastic link to the fallen civ 0.
            }
            let (next, _e) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xD7A5, 1))
                .expect("activation step closes");
            assert_eq!(
                next.civ_state[1].phase,
                CivPhase::Rising,
                "the successor activated to Rising"
            );
            next.civ_state[1].institutions
        };
        // FRESH founding (no link): institutions rise None -> Nascent (the one-band activation bump).
        let fresh = build(false, CivBand::Developed);
        assert_eq!(
            fresh,
            CivBand::Nascent,
            "a fresh founding (no predecessor) starts at Nascent institutions"
        );
        // DYNASTY on a DEVELOPED predecessor: an extra band ⇒ starts at Developed (a dynasty rises faster).
        let dynasty = build(true, CivBand::Developed);
        assert!(
            band_rank(dynasty) > band_rank(fresh),
            "a successor of a Developed-institution predecessor starts MORE developed than a fresh \
             founding: dynasty={dynasty:?}, fresh={fresh:?}"
        );
        assert_eq!(
            dynasty,
            CivBand::Developed,
            "the dynastic head start is exactly one band above the fresh-founding level"
        );
        // INERT when the predecessor was UNDER-developed (below SUCCESSION_INSTITUTION_BAND): a dynasty on a
        // mere Nascent predecessor inherits NO head start — it founds like a fresh civ.
        let weak_dynasty = build(true, CivBand::Nascent);
        assert_eq!(
            weak_dynasty, fresh,
            "a successor of an UNDER-developed (Nascent) predecessor inherits no head start (inert)"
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

    // =================================================================================================
    // P3D-CIV-DEEPEN — F-M5-3 (influence flux), F-M5-4 (cross-civ knowledge flow), F-M5-5 (collapse
    // scalars), F-M5-7 (standing-relations leaky accumulator).
    // =================================================================================================

    /// The TOTAL of a single civ's per-cell influence field (a naive sum over its column — small bounded
    /// `u8`s, exact).
    fn influence_total(ws: &WorldState, civ: usize) -> u32 {
        let n_civ = ws.n_civ;
        (0..ws.n_cells)
            .filter_map(|cell| arena_idx(cell, civ, ws.n_cells, n_civ))
            .filter_map(|i| ws.influence.get(i).copied())
            .map(u32::from)
            .sum()
    }

    /// All conserved-arm magnitude bits FLATTENED across the 9 invariants (each maps to a `Vec<f64>` of
    /// per-cell/per-slot arm values). Used to assert the deepening moves NO conserved quantity (byte-identity).
    fn arm_bits(ws: &WorldState) -> Vec<u64> {
        ws.conserved_arm_magnitudes()
            .iter()
            .flat_map(|(_, arms)| arms.iter().map(|v| v.to_bits()))
            .collect()
    }

    /// A developing (Rising) civ at every slot with the given surplus/deficit nutrient pattern, a cohort in
    /// every cell, and an explicit per-cell mind type (so the influence push is non-trivial).
    fn influence_world(n_cells: usize, n_civ: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
            if let Some(m) = ws.mind_type.get_mut(c) {
                *m = MindType::Solitary;
            }
        }
        for v in 0..n_civ {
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

    #[test]
    fn influence_field_seed_grows_total_then_gradient_flux_preserves_it() {
        // F-M5-3 / D-044: the SEED driver (a surplus home cell) is the SOLE term that changes the per-civ
        // field total; the gradient FLUX is TOTAL-PRESERVING. We drive a surplus civ from a genesis-zero
        // field: step 1 the seed injects influence (total > 0); thereafter the gradient transport REDISTRIBUTES
        // it across cells WITHOUT changing the total (assert pre-flux total == post-flux total per civ).
        let mut ws = influence_world(3, 1);
        seed_nutrient(&mut ws, 0, 2, 60.0); // cell 0 (civ 0 home) = surplus exporter (drives the seed).
        assert_eq!(influence_total(&ws, 0), 0, "genesis field is empty");

        let (s1, _e1) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x1F1E, 1))
            .expect("influence step 1 closes");
        let t1 = influence_total(&s1, 0);
        assert!(
            t1 > 0,
            "the surplus SEED injected influence (the per-civ total grew from 0 to {t1})"
        );
        // The coarse `influence_level` summary is CONSISTENT with the field (the field's peak level, L57).
        let peak: u8 = (0..s1.n_cells)
            .filter_map(|c| arena_idx(c, 0, s1.n_cells, s1.n_civ))
            .filter_map(|i| s1.influence.get(i).copied())
            .max()
            .unwrap_or(0);
        assert_eq!(
            s1.civ_state[0].influence_level, peak,
            "influence_level == field peak (consistent)"
        );

        // Now NEUTRALIZE the seed driver: make the home cell STABLE (between deficit and surplus) so the SEED
        // does NOT fire — only the gradient transport runs. Assert the per-civ total is PRESERVED across the
        // step (pre == post, ABSENT the driver — the total-preservation proof for the gradient move, D-044).
        let mut stable = s1.clone();
        // Drain cell 0 from surplus(60) down into the STABLE band (10 < x < 50): move 35 out ⇒ cell0 = 25.
        seed_nutrient(&mut stable, 2, 0, 35.0);
        assert!(matches!(
            resource_status(home_resource(&stable, 0)),
            ResourceStatus::Stable
        ));
        let before = influence_total(&stable, 0);
        let (s2, _e2) = step_with(&stable, &schedule(1), &civ_only(), run_ctx(0x1F1E, 2))
            .expect("influence step 2 closes");
        let after = influence_total(&s2, 0);
        assert_eq!(
            before, after,
            "absent the surplus/scarcity SEED, the gradient FLUX is TOTAL-PRESERVING (pre {before} == post {after})"
        );
    }

    #[test]
    fn influence_flux_advances_the_frontier_into_a_lower_neighbour() {
        // F-M5-3: surplus BEHIND the frontier drives the advance; influence flows DOWN the gradient into a
        // lower-influence neighbour cell (the front advances). We plant a steep gradient (cell 0 high, cell 1
        // zero) on a STABLE home (no seed) and assert the gradient flux moved influence cell0 → cell1 while
        // preserving the total.
        let mut ws = influence_world(3, 1);
        // STABLE home cell 0 (no seed): nutrient between deficit and surplus.
        seed_nutrient(&mut ws, 0, 2, 25.0);
        // Plant a steep influence gradient for civ 0: cell 0 = MAX, cells 1/2 = 0.
        if let Some(i) = arena_idx(0, 0, ws.n_cells, ws.n_civ) {
            ws.influence[i] = INFLUENCE_LEVEL_MAX;
        }
        let before_total = influence_total(&ws, 0);
        let c0_before = ws.influence[arena_idx(0, 0, ws.n_cells, ws.n_civ).expect("idx")];
        let c1_before = ws.influence[arena_idx(1, 0, ws.n_cells, ws.n_civ).expect("idx")];
        assert_eq!(c1_before, 0);

        let (s1, _e1) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x1F2E, 1))
            .expect("flux step closes");
        let c0_after = s1.influence[arena_idx(0, 0, s1.n_cells, s1.n_civ).expect("idx")];
        let c1_after = s1.influence[arena_idx(1, 0, s1.n_cells, s1.n_civ).expect("idx")];
        assert!(
            c0_after < c0_before,
            "the high cell lost influence down the gradient ({c0_before} → {c0_after})"
        );
        assert!(
            c1_after > c1_before,
            "the frontier advanced into the lower neighbour ({c1_before} → {c1_after})"
        );
        assert_eq!(
            before_total,
            influence_total(&s1, 0),
            "the frontier advance is TOTAL-PRESERVING (gradient transport, D-044)"
        );
    }

    #[test]
    fn influence_field_is_deterministic_under_cell_order_and_conserved_arms_unchanged() {
        // F-M5-3 / D-044: the influence advance is byte-identical run-to-run (NF-1), and it adds NO conserved
        // arm — `conserved_arm_magnitudes()` is BYTE-IDENTICAL across an influence-driving step (influence is
        // NON-conserved, no `transfer_*`).
        let mut ws = influence_world(4, 2);
        seed_nutrient(&mut ws, 0, 3, 60.0);
        // The civ deepening registers no conserved invariant; the count is 10 (incl. the Silicate
        // invariant from DEPTH-INTERIOR-DIFFERENTIATION, D-113 — unaffected by this civ-only path).
        assert_eq!(
            ws.conserved_arm_magnitudes().len(),
            10,
            "10 conserved invariants (civ adds none; Silicate unchanged here)"
        );
        let (a, _ea) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x1F3E, 1)).expect("run A");
        let (b, _eb) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x1F3E, 1)).expect("run B");
        assert_eq!(
            a.influence, b.influence,
            "influence field byte-identical run-to-run (NF-1)"
        );
        // The arm magnitudes are UNCHANGED by the influence advance. A NO-TRADE, NO-COLLAPSE world (single civ
        // ⇒ no trade partner ⇒ no Phosphorus move; a STABLE home ⇒ no collapse ⇒ no displacement Population
        // move) leaves the conserved arm bits BYTE-IDENTICAL across an influence step (the only mover would be
        // trade/displacement, both absent here — so any arm change would be a spurious influence-side leak).
        let mut no_trade = influence_world(4, 1);
        seed_nutrient(&mut no_trade, 0, 3, 25.0); // STABLE home cell 0 (10 < 25 < 50 ⇒ no collapse).
        if let Some(i) = arena_idx(0, 0, no_trade.n_cells, no_trade.n_civ) {
            no_trade.influence[i] = 4; // a non-trivial field so the flux actually runs.
        }
        let before: Vec<u64> = arm_bits(&no_trade);
        let (nt, _e) = step_with(&no_trade, &schedule(1), &civ_only(), run_ctx(0x1F3F, 1))
            .expect("no-trade run");
        let after: Vec<u64> = arm_bits(&nt);
        assert_eq!(
            before, after,
            "the influence advance moves NO conserved quantity (arms byte-identical, D-044)"
        );
    }

    /// Build a single CONFIRMED knowledge node in the arena at `idx` (a planted corpus for the trade-flow
    /// test). Returns the node id.
    fn plant_confirmed_node(ws: &mut WorldState, idx: usize, sense: u16, phenom: u16) {
        use ages_science::graph;
        use ages_world::{PhenomenonId, RelationType, SenseId};
        let arena = std::sync::Arc::make_mut(ws.knowledge.get_mut(idx).expect("arena"));
        let key = ContentKey {
            sense: SenseId(sense),
            phenomenon: PhenomenonId(phenom),
            relation: RelationType::Periodic,
        };
        let graph::InsertOutcome::Inserted(id) =
            graph::insert_node(arena, key, QualBand::Strong, QualSign::Positive)
        else {
            panic!("insert");
        };
        assert!(graph::confirm_node(arena, id));
    }

    #[test]
    fn trade_moves_knowledge_nodes_into_the_partner_arena_canonical_and_nonconserved() {
        // F-M5-4: a TRADE outcome ALSO moves CONFIRMED knowledge-graph nodes from the exporter's arena into
        // the importer's arena (the cross-people spread), ALONGSIDE the existing Phosphorus transfer. The flow
        // is canonical-order, NON-conserved (no `transfer_*`), and deterministic.
        let mut ws = trade_world(); // civ0@cell0 surplus exporter, civ1@cell1 deficit importer.
        let src_idx = arena_idx(0, 0, ws.n_cells, ws.n_civ).expect("src"); // exporter arena
        let dst_idx = arena_idx(1, 1, ws.n_cells, ws.n_civ).expect("dst"); // importer arena
                                                                           // Plant TWO confirmed nodes in the exporter arena, NONE in the importer arena.
        plant_confirmed_node(&mut ws, src_idx, 1, 1);
        plant_confirmed_node(&mut ws, src_idx, 2, 2);
        let dst_before = ages_science::graph::live_node_count(&ws.knowledge[dst_idx]);
        assert_eq!(dst_before, 0, "the importer arena starts empty");
        let arms_before: Vec<u64> = arm_bits(&ws);

        let (a, evs) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x4B0F, 1))
            .expect("knowledge-trade step closes");

        // (1) at least one CONFIRMED node flowed into the importer arena (non-vacuous cross-people spread).
        let dst_after = ages_science::graph::live_node_count(&a.knowledge[dst_idx]);
        assert!(
            dst_after > dst_before,
            "knowledge nodes flowed into the partner arena ({dst_before} → {dst_after})"
        );
        // (2) the flow is NON-conserved: the exporter arena KEEPS its nodes (a copy, not a move) and the
        //     conserved arms (apart from the existing Phosphorus trade) are unaffected by the node flow.
        let src_after = ages_science::graph::live_node_count(&a.knowledge[src_idx]);
        assert_eq!(
            src_after, 2,
            "the exporter keeps its corpus (knowledge spread is a COPY, non-conserved)"
        );
        // (3) the knowledge-trade beat was emitted (recorded, never silent).
        assert!(
            evs.iter().any(|ev| matches!(
                ev,
                Event::Beat(BeatKind {
                    archetype_label: CIV_KNOWLEDGE_TRADE_BEAT_LABEL,
                    ..
                })
            )),
            "a knowledge-trade beat is emitted when nodes flow"
        );
        // (4) determinism: a second identical run yields the same importer corpus size.
        let (b, _eb) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x4B0F, 1)).expect("run B");
        assert_eq!(
            ages_science::graph::live_node_count(&b.knowledge[dst_idx]),
            dst_after,
            "the cross-civ node flow is deterministic (NF-1)"
        );
        // (5) the conserved arm COUNT is unchanged (no new arm for the knowledge flow).
        let arms_after: Vec<u64> = arm_bits(&a);
        assert_eq!(
            arms_before.len(),
            arms_after.len(),
            "no new conserved arm (count stable across the step)"
        );
    }

    #[test]
    fn knowledge_flow_dedups_against_the_importer_corpus() {
        // F-M5-4: the cross-people flow is ADDITIVE, never a duplicate — a content key the importer ALREADY
        // holds does not flow again. Plant the SAME content key in BOTH arenas; assert the importer's node
        // COUNT is unchanged by the trade (the duplicate is dropped by the content-key dedup).
        let mut ws = trade_world();
        let src_idx = arena_idx(0, 0, ws.n_cells, ws.n_civ).expect("src");
        let dst_idx = arena_idx(1, 1, ws.n_cells, ws.n_civ).expect("dst");
        plant_confirmed_node(&mut ws, src_idx, 1, 1); // exporter has (1,1)
        plant_confirmed_node(&mut ws, dst_idx, 1, 1); // importer ALREADY has (1,1)
        let dst_before = ages_science::graph::live_node_count(&ws.knowledge[dst_idx]);
        let (a, _evs) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x4B1F, 1)).expect("dedup step");
        assert_eq!(
            ages_science::graph::live_node_count(&a.knowledge[dst_idx]),
            dst_before,
            "a content key the importer already holds does NOT flow again (additive, deduped)"
        );
    }

    #[test]
    fn collapse_writes_the_four_named_scalars_deterministically() {
        // F-M5-5: at collapse, the four named scalars are written into `next.collapse[civ]` as deterministic
        // functions of collapse-time state. A mature civ at a RESOURCE-EXHAUSTED home cell (genesis-0 nutrient
        // + near-zero mineral stock + a mortality wave) collapses with a multi-pressure profile.
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws.mineral_stocks[0] = 0.0; // resource-depletion pressure (TRUE per-cell mineral stock)
        ws.mortality[0] = 6.0; // a disease/mortality wave (plague pressure)
        set_civ(&mut ws, CivPhase::Mature, CivBand::None); // cohesion None ⇒ social-fracture pressure

        let (s1, _e1) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC0A1, 1))
            .expect("collapse step closes");
        assert_eq!(
            s1.civ_state[0].phase,
            CivPhase::Collapsing,
            "the civ collapsed"
        );
        let scalar = s1.collapse[0];
        // SEVERITY: a multi-pressure collapse is at least Moderate (the compounding floor), never None.
        assert_ne!(
            scalar.severity,
            CollapseSeverity::None,
            "severity is recorded at collapse"
        );
        assert_ne!(
            scalar.severity,
            CollapseSeverity::Mild,
            "a compounding multi-pressure collapse is at least Moderate (the model's severity floor)"
        );
        // RANKED dominant-pressure VECTOR: at least the dominant pressure is named (non-None), and the trailing
        // slots past the active pressures are None padding (a fixed-width ranked array).
        assert_ne!(
            scalar.pressures[0],
            PressureKind::None,
            "the dominant pressure is ranked first"
        );
        // SURVIVOR FRACTION + FINAL POPULATION are recorded bands (non-None at collapse).
        assert_ne!(
            scalar.survivor_fraction,
            SurvivorFraction::None,
            "survivor fraction recorded"
        );
        // Determinism: the scalar is byte-identical run-to-run.
        let (s1b, _e) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC0A1, 1)).expect("run B");
        assert_eq!(
            scalar, s1b.collapse[0],
            "the four collapse scalars are deterministic (NF-1)"
        );
    }

    #[test]
    fn collapse_stamps_the_confirmed_knowledge_corpus_with_distortion_tags() {
        // Fix 3 (distortion): at collapse the Civ engine STAMPS the collapsing civ's CONFIRMED knowledge
        // corpus with collapse tags derived from its committed development bands, so Knowledge's
        // inheritance partition can MYTHOLOGIZE / CORRUPT it. Without this the tags stay `Unknown` and the
        // mythologize/corrupt beat can NEVER fire (the dead code the audit found). Non-vacuity for the
        // PRODUCER: a well-developed civ (Advanced institutions ⇒ High breadth, Developed complexity ⇒
        // Medium infra) at a resource-exhausted home cell collapses; its planted confirmed node must come
        // out tagged High / Medium, not Unknown.
        use ages_world::CollapseTag;
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws.mineral_stocks[0] = 0.0; // resource-depletion pressure
        ws.mortality[0] = 6.0; // a mortality wave
        if let Some(state) = ws.civ_state.get_mut(0) {
            *state = CivState {
                phase: CivPhase::Mature,
                cohesion: CivBand::None, // ⇒ social-fracture pressure drives the collapse
                institutions: CivBand::Advanced,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
        }
        let idx = arena_idx(0, 0, 2, 1).expect("arena");
        plant_confirmed_node(&mut ws, idx, 1, 1);

        let (s1, _e) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x00D1_5702, 1))
            .expect("collapse step closes");
        assert_eq!(
            s1.civ_state[0].phase,
            CivPhase::Collapsing,
            "the civ collapsed"
        );

        // The tags reflect the COMMITTED collapse-time bands (the engine re-computes the bands at
        // collapse — e.g. complexity falls — so read them back rather than the seeded values).
        let committed = s1.civ_state[0];
        let expect_breadth = civband_to_collapse_tag(committed.institutions);
        let expect_infra = civband_to_collapse_tag(committed.complexity);
        let mut tagged = 0;
        for slot in &s1.knowledge[idx].nodes {
            if let Node::Live {
                confirmation: ConfirmationState::Confirmed,
                institutional_breadth,
                infrastructure_dependence,
                ..
            } = slot
            {
                assert_eq!(
                    *institutional_breadth, expect_breadth,
                    "breadth tag matches the committed institutions band"
                );
                assert_eq!(
                    *infrastructure_dependence, expect_infra,
                    "infra tag matches the committed complexity band"
                );
                tagged += 1;
            }
        }
        assert_eq!(tagged, 1, "the confirmed corpus was stamped at collapse");
        // NON-VACUITY: an established civ (Advanced institutions survive to collapse) leaves a REAL
        // (non-Unknown) breadth tag — so mythologize (breadth × severity) can now fire, where before the
        // hardcoded `Unknown` made it dead. (A trivial all-Unknown stamp would keep mythologize dead.)
        assert_ne!(
            expect_breadth,
            CollapseTag::Unknown,
            "a developed civ leaves a non-Unknown breadth tag — mythologize is reachable now"
        );
    }

    #[test]
    fn collapse_pressure_vector_ranks_by_stress_then_enum_order() {
        // F-M5-5: the ranked dominant-pressure vector orders pressures by accumulated stress DESC, ties broken
        // by the FIXED enum order. We build an assessment with a KNOWN stress profile and assert the ranking +
        // tie-break directly (a pure-fn test of the ranking, no engine run).
        // stress = [Environmental=1, ResourceDepletion=2, SocialFracture=2, External=0, Disease=1].
        let assess = CollapseAssessment {
            stress: [1, 2, 2, 0, 1],
            resilience: 0,
            compounding: true,
        };
        let dummy = WorldState::with_dims(1, 1);
        let scalar = collapse_scalar_of(&assess, &dummy, &dummy, 0, 1);
        // The two highest (2,2) come first in ENUM order (ResourceDepletion before SocialFracture — axes 1<2),
        // then the two 1s in enum order (Environmental axis 0 before Disease axis 4), then the 0 is dropped.
        assert_eq!(
            scalar.pressures[0],
            PressureKind::ResourceDepletion,
            "dominant: higher stress, lower axis"
        );
        assert_eq!(
            scalar.pressures[1],
            PressureKind::SocialFracture,
            "tie at 2 broken by enum order"
        );
        assert_eq!(
            scalar.pressures[2],
            PressureKind::Environmental,
            "next stress 1, lowest axis"
        );
        assert_eq!(
            scalar.pressures[3],
            PressureKind::Disease,
            "tie at 1 broken by enum order"
        );
        // External (stress 0) is dropped — only positive-stress axes are ranked.
        assert!(
            !scalar.pressures.contains(&PressureKind::External),
            "zero-stress pressure is not ranked"
        );
    }

    #[test]
    fn survivor_fraction_is_literal_post_over_pre_population_ratio() {
        // F-M5-5 / REQUIREMENTS L2340-2342: SURVIVOR FRACTION is the LITERAL post-collapse over pre-collapse
        // per-cell live cohort in the vacated cells (home cell), read from the conserved Life reservoir — NOT
        // a severity proxy. Verbatim-mirror the band edges with KNOWN pre/post populations on the home cell
        // (cell 0 for civ 0). Severity is held FIXED across all cases so any band change is from the ratio.
        let assess = CollapseAssessment {
            stress: [3, 0, 0, 0, 0],
            resilience: 0,
            compounding: false,
        };
        // A helper: build pre/post worlds with the given home-cell live cohorts and read the survivor band.
        let band = |pre_pop: f64, post_pop: f64| -> SurvivorFraction {
            let mut prev = WorldState::with_dims(1, 1);
            let mut next = WorldState::with_dims(1, 1);
            prev.seed_lineage_population(0, LIVE_SLOT, pre_pop);
            next.seed_lineage_population(0, LIVE_SLOT, post_pop);
            collapse_scalar_of(&assess, &prev, &next, 0, 1).survivor_fraction
        };
        // post/pre ≤ 1/4 ⇒ Few. (20/100 = 0.20)
        assert_eq!(
            band(100.0, 20.0),
            SurvivorFraction::Few,
            "ratio ≤ 1/4 ⇒ Few"
        );
        // EXACT lower edge of Some: post*4 == pre (25/100 = 0.25) is still Few (≤ 1/4 is Few).
        assert_eq!(
            band(100.0, 25.0),
            SurvivorFraction::Few,
            "post*4 == pre is the Few edge"
        );
        // 1/4 < post/pre ≤ 1/2 ⇒ Some. (40/100 = 0.40)
        assert_eq!(
            band(100.0, 40.0),
            SurvivorFraction::Some,
            "1/4 < r ≤ 1/2 ⇒ Some"
        );
        // EXACT lower edge of Most: post*2 == pre (50/100 = 0.50) is still Some (≤ 1/2 is Some).
        assert_eq!(
            band(100.0, 50.0),
            SurvivorFraction::Some,
            "post*2 == pre is the Some edge"
        );
        // post/pre > 1/2 ⇒ Most. (75/100 = 0.75)
        assert_eq!(band(100.0, 75.0), SurvivorFraction::Most, "r > 1/2 ⇒ Most");
        // A non-positive pre-collapse cohort reports no survivor semantics ⇒ None (the genesis baseline).
        assert_eq!(
            band(0.0, 0.0),
            SurvivorFraction::None,
            "no pre-collapse cohort ⇒ None"
        );
    }

    #[test]
    fn survivor_fraction_tracks_population_ratio_not_severity() {
        // F-M5-5: the FIX — survivor fraction is the post/pre population ratio, NOT a function of severity.
        // Two collapses with the SAME `assess` (hence the SAME severity) but DIFFERENT pre/post ratios MUST
        // yield DIFFERENT survivor-fraction bands (the old code derived it from severity, so it could not).
        let assess = CollapseAssessment {
            stress: [3, 0, 0, 0, 0],
            resilience: 0,
            compounding: false,
        };
        // Confirm the severity is identical across both cases (same `assess`).
        let sev = |prev: &WorldState, next: &WorldState| {
            collapse_scalar_of(&assess, prev, next, 0, 1).severity
        };
        // Case A: deep mortality (10/100 = 0.10 ⇒ Few).
        let mut prev_a = WorldState::with_dims(1, 1);
        let mut next_a = WorldState::with_dims(1, 1);
        prev_a.seed_lineage_population(0, LIVE_SLOT, 100.0);
        next_a.seed_lineage_population(0, LIVE_SLOT, 10.0);
        // Case B: shallow mortality (90/100 = 0.90 ⇒ Most), SAME pre-collapse population.
        let mut prev_b = WorldState::with_dims(1, 1);
        let mut next_b = WorldState::with_dims(1, 1);
        prev_b.seed_lineage_population(0, LIVE_SLOT, 100.0);
        next_b.seed_lineage_population(0, LIVE_SLOT, 90.0);

        assert_eq!(
            sev(&prev_a, &next_a),
            sev(&prev_b, &next_b),
            "the two collapses share the SAME severity band (same assess)"
        );
        let frac_a = collapse_scalar_of(&assess, &prev_a, &next_a, 0, 1).survivor_fraction;
        let frac_b = collapse_scalar_of(&assess, &prev_b, &next_b, 0, 1).survivor_fraction;
        assert_eq!(frac_a, SurvivorFraction::Few, "deep mortality ⇒ Few");
        assert_eq!(frac_b, SurvivorFraction::Most, "shallow mortality ⇒ Most");
        assert_ne!(
            frac_a, frac_b,
            "same severity, different pre/post ratio ⇒ DIFFERENT survivor fraction (tracks ratio, not severity)"
        );
    }

    #[test]
    fn relation_type_id_mirrors_canonical_science_ordering() {
        // Item-2 honesty: the local `relation_type_id` MUST mirror the canonical `ages_science::ordering`
        // discriminant order for EVERY `RelationType` variant. A reorder of the frozen enum in either crate
        // is caught HERE (the docstring's promised test), rather than silently re-keying the content-key flow.
        use ages_world::RelationType;
        for r in [
            RelationType::None,
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
            RelationType::Periodic,
        ] {
            assert_eq!(
                relation_type_id(r),
                ages_science::ordering::relation_type_id(r),
                "local relation_type_id mirrors the canonical ages_science ordering for {r:?}"
            );
        }
    }

    #[test]
    fn collapse_single_shock_is_survivable_only_compounding_collapses() {
        // F-M5-5: a single shock is survivable; only COMPOUNDING (≥ 2 coupled pressures overwhelming
        // resilience) collapses. We assess a civ with ONE pressure axis active + ample resilience → NOT
        // compounding; then add a SECOND pressure → compounding.
        let mut single = WorldState::with_dims(1, 1);
        single.seed_lineage_population(0, LIVE_SLOT, 100.0);
        single.mineral_stocks[0] = 1.0; // healthy mineral (no resource-depletion)
        single.mortality[0] = 0.0; // no plague
                                   // A Developed-cohesion, Advanced-complexity civ on a STABLE home: resilient, ONE mild pressure at most.
        let resilient = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Developed,
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        let a_single = assess_collapse(&single, 0, resilient, ResourceStatus::Stable);
        assert!(
            !a_single.compounding,
            "a resilient civ with no real pressure does NOT compound"
        );

        // Now compound: cohesion None (social fracture) + exhausted resource (environmental) + depleted
        // mineral — multiple coupled pressures overwhelming a weak resilience ⇒ compounding.
        single.mineral_stocks[0] = 0.0;
        let fragile = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Nascent,
            cohesion: CivBand::None,
            complexity: CivBand::None,
            ..CivState::EMPTY
        };
        let a_compound = assess_collapse(&single, 0, fragile, ResourceStatus::Exhausted);
        assert!(
            a_compound.compounding,
            "multiple coupled pressures past resilience COMPOUND (collapse)"
        );
    }

    #[test]
    fn standing_relations_warm_with_trade_step_size_independent() {
        // F-M5-7: the per-pair standing accumulator WARMS with trade and is STEP-SIZE-INDEPENDENT — warming
        // over N steps of dt agrees (within the bounded u8 rounding) with 1 step of N·dt. We isolate the
        // accumulator's pure step fn (`step_standing`) to test the step-size-independence exactly, then a
        // world run to prove a trading pair genuinely warms above neutral.
        // Pure step fn: warm over n steps of dt vs 1 step of n·dt from the same start. With integer rates the
        // accumulator composes EXACTLY for an integral `rate·dt`; we use the natural n=2/dt=0.5 halving (and a
        // longer n=4/dt=0.5 ladder) — `rate·dt = 1` each — and also a fractional dt=0.25 ladder asserted
        // within the ±1 rounding tolerance the spec allows.
        let mut multi2 = STANDING_RELATIONS_NEUTRAL;
        for _ in 0..2 {
            multi2 = step_standing(multi2, Encounter::Trade, 0.5);
        }
        let single = step_standing(STANDING_RELATIONS_NEUTRAL, Encounter::Trade, 1.0);
        assert_eq!(
            multi2, single,
            "warming composes EXACTLY for integral rate·dt (2×0.5 == 1×1.0: {multi2} == {single})"
        );
        // A fractional-dt ladder stays within the ±1 rounding tolerance of the single big step over the same
        // total time (4×0.5 total 2.0 vs 1×2.0).
        let mut multi4 = STANDING_RELATIONS_NEUTRAL;
        for _ in 0..4 {
            multi4 = step_standing(multi4, Encounter::Trade, 0.5);
        }
        let single2 = step_standing(STANDING_RELATIONS_NEUTRAL, Encounter::Trade, 2.0);
        assert!(
            multi4.abs_diff(single2) <= 1,
            "warming is step-size-independent within ±1 (4×0.5 = {multi4} vs 1×2.0 = {single2})"
        );
        // Operationally: a persistently-trading pair warms above neutral over a few steps. Build a world where
        // civ 0 (cell 0) is a large surplus exporter and civ 1 (cell 1) is DEEPLY exhausted (stays a deficit
        // importer across steps so the pair trades every step — the stance accumulates upward).
        let mut ws = WorldState::with_dims(2, 2);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 1, 500.0); // cell0 = 500 (surplus), cell1 = -500 (deeply exhausted importer)
        for v in 0..2 {
            if let Some(s) = ws.civ_state.get_mut(v) {
                *s = CivState {
                    phase: CivPhase::Mature,
                    institutions: CivBand::Advanced,
                    cohesion: CivBand::Advanced, // high cohesion ⇒ trades (not war)
                    complexity: CivBand::Advanced,
                    ..CivState::EMPTY
                };
            }
        }
        let mut cur = ws.clone();
        for tick in 1..=3u64 {
            let (n, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0x57A1, tick))
                .expect("warm step");
            cur = n;
        }
        let stance = standing_of(&cur, 0, 1, cur.n_civ);
        assert!(
            stance > STANDING_RELATIONS_NEUTRAL,
            "the persistently-trading pair (0 → 1) warmed above neutral ({stance} > {STANDING_RELATIONS_NEUTRAL})"
        );
    }

    #[test]
    fn standing_relations_leak_toward_neutral_on_lapse_and_cool_on_war() {
        // F-M5-7: WAR cools the stance toward 0; a LAPSE (no encounter) drains it back toward neutral. Pure
        // step-fn tests of the three encounter dynamics + bounds.
        // WAR cools below neutral.
        let cooled = step_standing(STANDING_RELATIONS_NEUTRAL, Encounter::War, 1.0);
        assert!(
            cooled < STANDING_RELATIONS_NEUTRAL,
            "war cools the stance ({cooled} < neutral)"
        );
        // A high (allied) stance LEAKS DOWN toward neutral on lapse; a low (hostile) stance leaks UP.
        let high_lapse = step_standing(STANDING_RELATIONS_MAX, Encounter::Lapse, 1.0);
        assert!(
            (STANDING_RELATIONS_NEUTRAL..STANDING_RELATIONS_MAX).contains(&high_lapse),
            "a high stance drains toward neutral on lapse ({high_lapse})"
        );
        let low_lapse = step_standing(0, Encounter::Lapse, 1.0);
        assert!(
            (1..=STANDING_RELATIONS_NEUTRAL).contains(&low_lapse),
            "a low stance drains toward neutral on lapse ({low_lapse})"
        );
        // Bounds: warming saturates at MAX, cooling at 0 (never wraps).
        assert_eq!(
            step_standing(STANDING_RELATIONS_MAX, Encounter::Trade, 100.0),
            STANDING_RELATIONS_MAX
        );
        assert_eq!(step_standing(0, Encounter::War, 100.0), 0);
        // A stance exactly at neutral on lapse stays at neutral.
        assert_eq!(
            step_standing(STANDING_RELATIONS_NEUTRAL, Encounter::Lapse, 1.0),
            STANDING_RELATIONS_NEUTRAL
        );
    }

    #[test]
    fn standing_tilt_flips_a_borderline_decision_without_overriding_resource_distance() {
        // F-M5-7: the stance is read back as a TILT on the trade-vs-war decision — it flips a BORDERLINE
        // (Nascent / Developed cohesion) case but NEVER overrides the resource+distance reading (the
        // exporter+importer pairing). We build a Nascent-cohesion exporter (base ⇒ WAR) and show a strongly
        // ALLIED stance tips it to TRADE; and the pairing (which importer) is the SAME regardless of stance.
        let mut ws = WorldState::with_dims(2, 2);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 surplus exporter, cell1 deficit importer.
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Nascent, // base ⇒ WAR
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        *ws.civ_state.get_mut(1).expect("c1") = CivState {
            phase: CivPhase::Rising,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        // The resource+distance pairing is INVARIANT to the stance (always civ 1 — the canonical partner).
        assert_eq!(
            trade_partner(&ws, 0, 2),
            Some(1),
            "the resource+distance pairing is civ 1"
        );

        // Base stance (neutral): a Nascent exporter goes to WAR (no Phosphorus moves).
        let surplus_before = ws.nutrient()[0].value();
        let (war_run, _e) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x7117, 1)).expect("war run");
        assert_eq!(
            war_run.nutrient()[0].value().to_bits(),
            surplus_before.to_bits(),
            "at neutral stance the borderline Nascent exporter WARS (no trade)"
        );

        // ALLIED stance (0 → 1 well above neutral): the tilt flips the SAME borderline case to TRADE.
        let mut allied = ws.clone();
        if let Some(i) = standing_idx(0, 1, allied.n_civ) {
            allied.standing_relations[i] = STANDING_RELATIONS_MAX; // strongly allied
        }
        let (trade_run, _e2) =
            step_with(&allied, &schedule(1), &civ_only(), run_ctx(0x71A7, 1)).expect("trade run");
        assert!(
            trade_run.nutrient()[0].value() < surplus_before,
            "a strongly-ALLIED stance tips the borderline exporter to TRADE (the tilt, not an override)"
        );
        // The trade still landed on the SAME importer cell (resource+distance pairing NOT overridden).
        assert!(
            trade_run.nutrient()[1].value() > allied.nutrient()[1].value(),
            "trade landed on the canonical importer cell 1"
        );
    }

    // =================================================================================================
    // M5-DEEPEN MUTATION HARDENING — boundary + exact-value edge-sweep tests for the deepened ARITHMETIC
    // feeding the coarse enum BANDS (assess_collapse / collapse_scalar_of / gradient_flux /
    // advance_influence_field / step_standing / is_war / classify_encounter / standing_idx / arena_idx /
    // flow_knowledge_nodes / f64_to_count / small_count_to_f64 / pressure_axis). Each kills an
    // operator/boundary mutation by pinning the EXACT band/index at and just-off each edge, where existing
    // band-property tests used inputs away from the boundary. CONSTANTS pinned: STANDING_RELATIONS_MAX = 16,
    // NEUTRAL = 8, MAX/4 = 4 (allied edge 12, hostile edge 4); INFLUENCE_LEVEL_MAX = 8; warm/cool/leak rates
    // 2/2/1; PRESSURE_AXES = 5, N_PRESSURES = 4; thresholds EXHAUSTION 1.0, DEFICIT 10.0, SURPLUS 50.0.
    // =================================================================================================

    // ---- standing_idx (1059 ||→&&, ||→&&; 1062 *→/) — exact index + degenerate-address arithmetic. ----
    #[test]
    fn standing_idx_exact_value_and_degenerate_guards() {
        // EXACT index `a * n_civ + b` for a known (a, b, n_civ). With n_civ = 3: (2, 1) ⇒ 2*3+1 = 7.
        // `*→/` would give 2/3 + 1 = 1 (≠ 7); `+→…` not present here. Pin a value where * and / differ AND
        // where a != b so a*n_civ+b is unambiguous.
        assert_eq!(
            standing_idx(2, 1, 3),
            Some(7),
            "2*3+1 = 7 (kills *→/ : 2/3+1 = 1)"
        );
        assert_eq!(
            standing_idx(1, 2, 3),
            Some(5),
            "1*3+2 = 5 (directional, distinct from (2,1))"
        );
        // Degenerate guards: `n_civ == 0 || a >= n_civ || b >= n_civ` ⇒ None. The `||→&&` mutants only
        // return None when ALL three hold simultaneously — so each SINGLE failing condition (with the others
        // false) must still yield None, which only the original `||` produces.
        assert_eq!(standing_idx(0, 0, 0), None, "n_civ == 0 ⇒ None");
        assert_eq!(
            standing_idx(3, 1, 3),
            None,
            "a >= n_civ (a out of range) ⇒ None"
        );
        assert_eq!(
            standing_idx(1, 3, 3),
            None,
            "b >= n_civ (b out of range) ⇒ None"
        );
        // In-range non-degenerate ⇒ Some (the guard does NOT fire for a valid address).
        assert_eq!(
            standing_idx(0, 0, 1),
            Some(0),
            "valid 1-civ address ⇒ 0*1+0 = 0"
        );
    }

    // ---- arena_idx (1281 ||→&&, ||→&&; 1284 *→/, *→+) — exact index + degenerate-address arithmetic. ----
    #[test]
    fn arena_idx_exact_value_and_degenerate_guards() {
        // EXACT index `cell * n_civ + civ`. n_cells = 4, n_civ = 3: (cell 2, civ 1) ⇒ 2*3+1 = 7.
        // `*→+` gives 2+3+1 = 6; `*→/` gives 2/3+1 = 1. Both differ from 7.
        assert_eq!(
            arena_idx(2, 1, 4, 3),
            Some(7),
            "2*3+1 = 7 (kills *→+ : 6, *→/ : 1)"
        );
        assert_eq!(arena_idx(3, 2, 4, 3), Some(11), "3*3+2 = 11");
        // Degenerate guards (`n_civ == 0 || cell >= n_cells || civ >= n_civ`) — each single condition ⇒ None.
        assert_eq!(arena_idx(0, 0, 4, 0), None, "n_civ == 0 ⇒ None");
        assert_eq!(arena_idx(4, 0, 4, 3), None, "cell >= n_cells ⇒ None");
        assert_eq!(arena_idx(0, 3, 4, 3), None, "civ >= n_civ ⇒ None");
        assert_eq!(arena_idx(0, 0, 1, 1), Some(0), "valid 1×1 address ⇒ 0");
    }

    // ---- pressure_axis (1787 delete match arm 3) — each axis maps to its DISTINCT PressureKind. ----
    #[test]
    fn pressure_axis_maps_each_index_to_its_distinct_kind() {
        // Verbatim mirror of the fixed enum order. Deleting arm `3 => External` would make index 3 fall to
        // the `_ => Disease` default, so axis 3 must be EXACTLY External (and axis 4 Disease, distinctly).
        assert_eq!(pressure_axis(0), PressureKind::Environmental);
        assert_eq!(pressure_axis(1), PressureKind::ResourceDepletion);
        assert_eq!(pressure_axis(2), PressureKind::SocialFracture);
        assert_eq!(
            pressure_axis(3),
            PressureKind::External,
            "axis 3 is External (kills delete-arm-3)"
        );
        assert_eq!(
            pressure_axis(4),
            PressureKind::Disease,
            "axis 4 is Disease (the default arm)"
        );
    }

    // ---- f64_to_count (1334 ||→&&) — non-finite OR non-positive ⇒ 0. ----
    #[test]
    fn f64_to_count_guards_nonfinite_or_nonpositive() {
        // `if !x.is_finite() || x <= 0.0 { return 0 }`. The `||→&&` mutant only returns 0 when BOTH hold
        // (non-finite AND <= 0), so a FINITE non-positive value (negative / zero) exposes it: the mutant
        // falls through to `x.floor().min(..) as usize` — a huge or wrong count.
        assert_eq!(
            f64_to_count(-1.0),
            0,
            "finite negative ⇒ 0 (kills ||→&& : would wrap to huge)"
        );
        assert_eq!(f64_to_count(0.0), 0, "zero ⇒ 0");
        assert_eq!(f64_to_count(f64::NAN), 0, "NaN ⇒ 0");
        assert_eq!(f64_to_count(f64::INFINITY), 0, "non-finite positive ⇒ 0");
        // A normal positive value floors through (the guard does NOT fire) — anchors the happy path.
        assert_eq!(f64_to_count(3.9), 3, "3.9 floors to 3");
    }

    // ---- small_count_to_f64 (1344 <<→>>) — lossless cast of a small count. ----
    #[test]
    fn small_count_to_f64_is_lossless_for_small_counts() {
        // `LOSSLESS_MAX = 1 << 53`. The `<<→>>` mutant makes it `1 >> 53 == 0`, so `n.min(0) == 0` ⇒ every
        // count collapses to 0.0. A small positive count must round-trip its exact value.
        assert_eq!(
            small_count_to_f64(5),
            5.0,
            "5 ⇒ 5.0 (kills <<→>> : would give 0.0)"
        );
        assert_eq!(small_count_to_f64(0), 0.0, "0 ⇒ 0.0");
        assert_eq!(small_count_to_f64(1), 1.0, "1 ⇒ 1.0");
    }

    // ---- is_war (1092/1093/1097) — cohesion base TILTED by the standing stance at the band edges. ----
    /// A 2-civ world where civ 0 (exporter) has cohesion `coh` and the directional stance 0→1 is `stance`.
    fn is_war_world(coh: CivBand, stance: u8) -> WorldState {
        let mut ws = WorldState::with_dims(2, 2);
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            cohesion: coh,
            ..CivState::EMPTY
        };
        if let Some(i) = standing_idx(0, 1, ws.n_civ) {
            ws.standing_relations[i] = stance;
        }
        ws
    }
    #[test]
    fn is_war_tilt_boundaries_allied_hostile_and_band_match() {
        // allied = stance > NEUTRAL + MAX/4 = 8 + 4 = 12 (strict). hostile = stance < NEUTRAL - MAX/4 = 4
        // (strict). Tilt fires ONLY at the matching cohesion band: allied tips a NASCENT exporter to TRADE;
        // hostile tips a DEVELOPED exporter to WAR.
        //
        // (A) ALLIED edge at NASCENT cohesion (base ⇒ WAR since rank(Nascent) <= rank(Nascent)).
        //   stance 13 (> 12) ⇒ allied ⇒ TRADE (war = false). stance 12 (== 12, NOT > 12) ⇒ NOT allied ⇒
        //   base WAR. This pins the `>` (kills `>=`, which would treat 12 as allied) AND `/` in MAX/4
        //   (kills `%` ⇒ edge 8: 12 would then be allied) at line 1092.
        assert!(
            !is_war(&is_war_world(CivBand::Nascent, 13), 0, 1, 2),
            "stance 13 > 12 ⇒ allied ⇒ TRADE"
        );
        assert!(
            is_war(&is_war_world(CivBand::Nascent, 12), 0, 1, 2),
            "stance 12 NOT > 12 ⇒ base WAR"
        );
        // (B) HOSTILE edge at DEVELOPED cohesion (base ⇒ TRADE since rank(Developed) > rank(Nascent)).
        //   stance 3 (< 4) ⇒ hostile ⇒ WAR (war = true). stance 4 (== 4, NOT < 4) ⇒ NOT hostile ⇒ base
        //   TRADE. Pins `<` (kills `==`/`<=`: 4 would become hostile) at 1093 AND `/` in MAX/4
        //   (kills `%`/`*` ⇒ wrong edge) — at 4 the original is NOT hostile, a shifted edge would flip it.
        assert!(
            is_war(&is_war_world(CivBand::Developed, 3), 0, 1, 2),
            "stance 3 < 4 ⇒ hostile ⇒ WAR"
        );
        assert!(
            !is_war(&is_war_world(CivBand::Developed, 4), 0, 1, 2),
            "stance 4 NOT < 4 ⇒ base TRADE"
        );
        // (C) The tilt is BAND-GATED (line 1095/1097 `== band`). An allied stance does NOT tip a DEVELOPED
        //   exporter (already trading) and a hostile stance does NOT tip a NASCENT exporter (already warring)
        //   — so the `==`→`!=` mutant at 1097 (hostile && rank == Developed) is killed: with `!=`, a hostile
        //   NASCENT exporter (rank != Developed) would be forced to WAR — but it ALREADY wars (base), so we
        //   instead pin a hostile ADVANCED exporter: base TRADE, rank(Advanced) != Developed. Original: the
        //   hostile arm needs rank == Developed, so Advanced does NOT war ⇒ TRADE. Mutant `!=`: Advanced
        //   rank != Developed ⇒ the hostile arm FIRES ⇒ WAR. So Advanced+hostile distinguishes them.
        assert!(
            !is_war(&is_war_world(CivBand::Advanced, 0), 0, 1, 2),
            "a hostile ADVANCED exporter still TRADES (base) — the hostile arm is gated to rank == Developed (kills ==→!=)"
        );
        // And a NEUTRAL-stance exporter follows pure base on each side of the cohesion threshold.
        assert!(
            is_war(&is_war_world(CivBand::None, 8), 0, 1, 2),
            "None cohesion ⇒ base WAR at neutral stance"
        );
        assert!(
            !is_war(&is_war_world(CivBand::Developed, 8), 0, 1, 2),
            "Developed cohesion ⇒ base TRADE at neutral stance"
        );
    }

    // ---- step_standing (1712/1713/1717/1718/1720) — exact post-step level for each encounter at edges. ----
    #[test]
    fn step_standing_exact_levels_per_encounter() {
        // WARM: cur + warm_rate*dt, capped at MAX. From 8 with dt 1.0: 8 + 2*1 = 10. `*→+` ⇒ 2+1 = 3 ⇒
        // 8+3 = 11; `*→/` ⇒ 2/1 = 2 (same as *here* — see EQUIVALENT note below). So pin dt = 2.0 where
        // `*` (2*2=4 ⇒ 12) differs from `+` (2+2=4 ⇒ same!) — also degenerate. Use dt = 3.0: `*` ⇒ 6 ⇒ 14;
        // `+` ⇒ 5 ⇒ 13; `/` ⇒ 2/3 → 0.66 ⇒ round 8+0.66 = 8 (via (x-0.5).ceil) ⇒ differs. Pin all three.
        assert_eq!(
            step_standing(8, Encounter::Trade, 3.0),
            14,
            "8 + 2*3 = 14 (kills 1708 *→+ : 13, *→/ : ~8)"
        );
        // COOL (line 1712 *→+/→*, 1713 -→/): cur - cool_rate*dt, floored at 0. From 10 with dt 3.0:
        // 10 - 2*3 = 4. `*→+` ⇒ 2+3 = 5 ⇒ 10-5 = 5; `*→/` ⇒ 2/3 ⇒ 10-0.66 ≈ 9; `-→/` ⇒ 10 / 6 ≈ 1.66 ⇒ 2.
        assert_eq!(
            step_standing(10, Encounter::War, 3.0),
            4,
            "10 - 2*3 = 4 (kills 1712 *→+ : 5, *→/ : ~9; 1713 -→/ : ~2)"
        );
        // LAPSE drain DOWN toward neutral (line 1717 *→+/→*, 1718 >). From 12 (> neutral 8) with dt 3.0:
        // 12 - leak_rate*3 = 12 - 1*3 = 9, max(neutral 8) ⇒ 9. `*→+` ⇒ 1+3 = 4 ⇒ 12-4 = 8; `*→/` ⇒ 1/3 ⇒
        // 12-0.33 ≈ 12 (rounds to 11 via the half-down). Pin 9.
        assert_eq!(
            step_standing(12, Encounter::Lapse, 3.0),
            9,
            "12 - 1*3 = 9 (kills 1717 *→+ : 8, *→/ : ~11)"
        );
        // LAPSE branch SELECTION at line 1718 `cur > neutral`: at cur EXACTLY neutral (8) ⇒ stays 8 (the
        // else-if/else). `>→==` would take the DOWN-drain branch only at 8 (and never above) — pin cur = 12
        // takes DOWN (above), cur = 8 stays. `>→>=` would drain DOWN at cur == neutral (8) — but at 8 the
        // down-drain is 8-3 max(8) = 8, indistinguishable; instead pin cur = 4 (< neutral) drains UP to
        // catch `>→<`/`>→>=` mis-routing (4 + 1*3 = 7, min(neutral 8) ⇒ 7).
        assert_eq!(
            step_standing(8, Encounter::Lapse, 3.0),
            8,
            "cur == neutral on lapse stays neutral (line 1718/1720 boundary)"
        );
        // LAPSE drain UP toward neutral (line 1720 `cur < neutral`): from 4 (< 8) with dt 3.0: 4 + 1*3 = 7,
        // min(neutral 8) ⇒ 7. `<→==` only drains up at cur == 8 (false here ⇒ no up-drain, falls to else 8);
        // `<→>` drains up only above neutral (4 is not > 8 ⇒ else 8); `<→<=` would also drain up at 8.
        assert_eq!(
            step_standing(4, Encounter::Lapse, 3.0),
            7,
            "4 + 1*3 = 7 (kills 1720 <→==/<→> : would give 8)"
        );
    }
    // Note on STANDING_WARM_RATE * dt at dt = 1.0: `*` and `/` coincide (2*1 == 2/1), which is why the test
    // above deliberately uses dt = 3.0 so `*`, `+`, `/` all give DISTINCT results.
    // EQUIVALENT MUTANT (civilizations.rs:1718 `>→>=`): the lapse branch selector `if cur > neutral`. The
    // `>=` variant differs ONLY at `cur == neutral`, where it takes the DOWN-drain arm `(neutral - drain)
    // .max(neutral)` — which evaluates to `neutral` for any non-negative drain (neutral - drain < neutral ⇒
    // the max floors it back to neutral). The original `>` takes the `else` arm ⇒ also exactly `neutral`. So
    // both yield `neutral` at the boundary and are identical for every other `cur` ⇒ observationally
    // equivalent for all valid stances.
    // EQUIVALENT MUTANT (civilizations.rs:1720 `<→<=`): the `else if cur < neutral` selector. The `<=`
    // variant differs ONLY at `cur == neutral` (reachable only when the prior `cur > neutral` is false). There
    // `<=` takes the UP-drain arm `(neutral + drain).min(neutral)` = `neutral` (neutral + drain > neutral ⇒
    // the min floors it back), while the original `<` falls to the `else` arm ⇒ also `neutral`. Identical for
    // all valid stances ⇒ equivalent.

    // ---- gradient_flux (1572/1582/1588/1590/1603/1605) — directed total-preserving diffusion arithmetic. ----
    /// A bare developing 1-civ world over `n_cells` cells, STABLE home (no seed), used to drive gradient_flux
    /// directly on a planted influence field.
    fn flux_world(n_cells: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, 1);
        for c in 0..n_cells {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Rising,
            ..CivState::EMPTY
        };
        ws
    }
    #[test]
    fn gradient_flux_exact_move_amount_and_edge_construction() {
        // step = INFLUENCE_FLUX_STEP(1) * push.max(1). With push = 1 ⇒ step = 1. move_amt =
        // step.min(gradient/2 + gradient%2).min(field[from]).min(headroom).max(0). Plant cell0 = 5, cell1 = 0
        // on a 2-cell world. gradient (0→1) = 5: half-ceil = 3, but step caps at 1 ⇒ move 1 ⇒ cell0 4, cell1 1.
        let ws = flux_world(2);
        // Grid::new(2) topology is `0:[1], 1:[0]` — IDENTICAL to the old 1-D chain for a 2-cell world, so
        // the exact-move arithmetic assertions below are unchanged by the chain→grid rewrite (D-048#4).
        let grid2 = Grid::new(2, 1.0);
        let mut field = vec![5, 0];
        gradient_flux(&mut field, &grid2, &ws, 0, 2, 1);
        assert_eq!(
            field,
            vec![4, 1],
            "step caps the move at 1 unit down the gradient (5→0 becomes 4→1)"
        );
        // Total preserved (the transport invariant — kills 1605/1603 arithmetic that would break the pairing).
        assert_eq!(
            field.iter().sum::<i32>(),
            5,
            "gradient flux is total-preserving"
        );

        // Line 1605 `gradient / 2 + gradient % 2` (round-UP half). Exercised UNCAPPED via a large push. Use
        // an EVEN gradient [4, 0] so the half is exact and the reverse edge cannot mask the result: original
        // move = 4/2 + 4%2 = 2 + 0 = 2 ⇒ [2, 2], reverse gradient 0 ⇒ no back-move. Mutants that ENLARGE the
        // inner term drain the source then the reverse edge drains it all back ⇒ [4, 0]:
        //   `/→*` (1605:27) ⇒ 4*2 + 0 = 8 (capped to 4) ⇒ full drain ⇒ [4, 0];
        //   `%→/` (1605:42) ⇒ 4/2 + 4/2 = 2 + 2 = 4 ⇒ full drain ⇒ [4, 0];
        //   `%→+` (1605:42) ⇒ 2 + (4 + 2 = 6) = 8 (capped 4) ⇒ [4, 0].
        let mut field2 = vec![4, 0];
        gradient_flux(&mut field2, &grid2, &ws, 0, 2, 100);
        assert_eq!(
            field2,
            vec![2, 2],
            "even-gradient half-move of 2 (kills 1605 /→* , %→/ , %→+ : all give [4,0])"
        );
        assert_eq!(field2.iter().sum::<i32>(), 4, "still total-preserving");

        // Line 1605:31 `+` (between the two half-terms). Use an ODD gradient with STEP = 1 so the `+ gradient%2`
        // rounding contribution is the only thing keeping the inner term >= 1. [3, 0], push 1: original move =
        // min(1, 3/2 + 3%2 = 2, 3, headroom) = 1 ⇒ [2, 1] (reverse gradient 1-2 < 0 ⇒ no back-move).
        //   `+→-` ⇒ inner term 3/2 - 3%2 = 1 - 1 = 0 ⇒ move min(1, 0, ..) = 0 ⇒ NO move ⇒ [3, 0].
        let mut field3 = vec![3, 0];
        gradient_flux(&mut field3, &grid2, &ws, 0, 2, 1);
        assert_eq!(
            field3,
            vec![2, 1],
            "odd-gradient capped move of 1 (kills 1605 +→- : inner term 0 ⇒ no move ⇒ [3,0])"
        );

        // The grid-neighbor edge builder emits `(c, nb)` for each grid neighbor. A 2-cell world has grid
        // topology `0:[1], 1:[0]` ⇒ the (0,1)/(1,0) edges exist, so a move occurs (the degenerate
        // 1-cell case — no neighbors — is covered by the engine-level influence tests).
        let mut field4 = vec![3, 0];
        gradient_flux(&mut field4, &grid2, &ws, 0, 2, 1);
        assert_eq!(
            field4,
            vec![2, 1],
            "the grid neighbor edge (0,1) exists for a 2-cell world (move occurs)"
        );
    }
    // EQUIVALENT MUTANT (civilizations.rs:1636 `-→+`): headroom = INFLUENCE_LEVEL_MAX - field[to]. For any
    // VALID field (0..=INFLUENCE_LEVEL_MAX), the half-gradient cap `gradient/2 + gradient%2` already bounds
    // the move so the destination never exceeds the cap; `MAX + field[to]` only LOOSENS an upper bound that
    // is never the binding `.min(..)` term for in-range fields (the field is clamped into 0..=MAX before the
    // flux), so the move_amt is unchanged for all valid inputs. (Killable only via an out-of-range planted
    // field, which the engine never produces — `i32_to_level` clamps before write-back.)
    // EQUIVALENT MUTANT (civilizations.rs:1636 `-→/`): same reasoning — `MAX / field[to]` is a small positive
    // bound that, like the `+` variant, never becomes the binding minimum below the half-gradient term for
    // in-range fields, so move_amt is unobservably unchanged.

    #[test]
    fn gradient_flux_no_uphill_and_partner_edge() {
        // Length guard / partner-edge `pcell != home`. With no gradient (equal cells) NO move.
        let ws = flux_world(3);
        // Grid::new(3) topology is `0:[1], 1:[0,2], 2:[1]` — the linear chain, so the no-move assertion
        // is unchanged by the rewrite.
        let grid3 = Grid::new(3, 1.0);
        let mut flat = vec![4, 4, 4];
        gradient_flux(&mut flat, &grid3, &ws, 0, 3, 1);
        assert_eq!(
            flat,
            vec![4, 4, 4],
            "no gradient ⇒ no transport (gradient <= 0 continue)"
        );
        // The trade-route (contact) edge (home → partner home cell) is added ONLY when distinct. Grid::new(4)
        // topology is `0:[1,2], 1:[2,0,3], 2:[1,0,3], 3:[1,2]` — cell 0's grid neighbors are {1, 2}, so cell 3
        // is NOT a grid neighbor of cell 0. We build a 4-cell, 4-civ world whose canonical trade partner for
        // civ 0 is civ 3 (home cell 3 — NON-grid-adjacent to cell 0): civ 1 (cell 1) and civ 2 (cell 2) are
        // both made SURPLUS (skipped as partners — they need Deficit/Exhausted), civ 3 (cell 3) is genesis-0
        // EXHAUSTED ⇒ the lowest-index deficit partner on a distinct cell.
        let grid4 = Grid::new(4, 1.0);
        let mut prev = WorldState::with_dims(4, 4);
        for c in 0..4 {
            prev.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        // `seed_nutrient(ws, into, from, amount)` is a paired (conserving) move INTO `into` FROM `from`.
        // Make cells 1 and 2 SURPLUS (>= 50) by donating from cell 3; cell 3 ends NEGATIVE (clamps to 0
        // ⇒ EXHAUSTED ⇒ the partner). Cell 0 stays genesis-0 (its own status is irrelevant to partner
        // selection — `trade_partner` scans the OTHER civs).
        seed_nutrient(&mut prev, 1, 3, 60.0); // cell1 surplus (not a deficit partner)
        seed_nutrient(&mut prev, 2, 3, 60.0); // cell2 surplus (not a deficit partner)
        for v in 0..4 {
            *prev.civ_state.get_mut(v).expect("civ") = CivState {
                phase: CivPhase::Rising,
                ..CivState::EMPTY
            };
        }
        assert_eq!(
            trade_partner(&prev, 0, 4),
            Some(3),
            "civ 0's canonical partner is civ 3 (home cell 3, NOT a grid neighbor of cell 0)"
        );
        // Plant field [8, 0, 0, 0]. Cell 3 is NOT a grid neighbor of cell 0, so the ONLY directed edge from
        // a high cell into cell 3 that the grid produces is via cells 1/2 (which drain back), while the
        // DIRECT partner edge (0 → 3) delivers durably. With `!=` (original): cell3 ends > 0 via the partner
        // edge. With `==` (the partner edge dropped): cell3 stays 0 (it only ever gets transient grid
        // deliveries that the reverse edges drain back in the same pass).
        let mut field = vec![8, 0, 0, 0];
        // Discriminator: run WITHOUT the partner edge by using a world with no deficit partner — every other
        // cell made SURPLUS (donated from cell 0) so `trade_partner` returns None ⇒ no partner edge appended.
        let mut no_partner = WorldState::with_dims(4, 4);
        for c in 0..4 {
            no_partner.seed_lineage_population(c, LIVE_SLOT, 100.0);
            if let Some(cs) = no_partner.civ_state.get_mut(c) {
                *cs = CivState {
                    phase: CivPhase::Rising,
                    ..CivState::EMPTY
                };
            }
        }
        seed_nutrient(&mut no_partner, 1, 0, 60.0); // cell1 surplus
        seed_nutrient(&mut no_partner, 2, 0, 60.0); // cell2 surplus
        seed_nutrient(&mut no_partner, 3, 0, 60.0); // cell3 surplus ⇒ no deficit partner
        assert_eq!(trade_partner(&no_partner, 0, 4), None, "no deficit partner");
        let mut field_no_partner = vec![8, 0, 0, 0];
        gradient_flux(&mut field_no_partner, &grid4, &no_partner, 0, 4, 1);
        assert_eq!(
            field_no_partner[3], 0,
            "WITHOUT the partner edge, cell 3 (non-grid-neighbor of home) receives no durable influence"
        );
        gradient_flux(&mut field, &grid4, &prev, 0, 4, 1);
        assert!(
            field[3] > 0,
            "the partner edge is the SOLE durable delivery to the non-grid-adjacent partner cell (kills 1582 !=→== : would stay 0)"
        );
        assert_eq!(
            field.iter().sum::<i32>(),
            8,
            "still total-preserving with the partner edge"
        );
    }

    #[test]
    fn gradient_flux_reaches_grid_only_neighbor() {
        // GRID-vs-CHAIN non-vacuity discriminator (D-048#4): on a 4-cell grid the topology is
        // `0:[1,2], 1:[2,0,3], 2:[1,0,3], 3:[1,2]`, so cell 2 is a GRID neighbor of cell 0 but NOT a
        // 1-D chain neighbor (the chain neighbor of 0 is only cell 1). Plant influence at cell 0 with a
        // big push so a move occurs, and assert cell 2 receives influence DIRECTLY (the (0,2) grid edge).
        // The OLD chain builder had NO (0,2) edge, so cell 2 could only ever be reached via cell 1 — proving
        // the rewrite genuinely advances over the 2-D adjacency, not the 1-D chain.
        let ws = flux_world(4);
        let grid4 = Grid::new(4, 1.0);
        // Sanity: cell 2 is a grid neighbor of cell 0 but cell 0's only chain neighbor is cell 1.
        assert!(
            grid4.neighbors(0).contains(&2),
            "cell 2 IS a grid neighbor of cell 0 (the 2-D adjacency)"
        );
        // Plant [9, 0, 0, 0]; push 9 so the move is gradient-bounded (half-ceil), not step-capped, and a
        // single pass delivers to BOTH grid neighbors {1, 2} of cell 0.
        let mut field = vec![9, 0, 0, 0];
        gradient_flux(&mut field, &grid4, &ws, 0, 4, 9);
        assert!(
            field[2] > 0,
            "influence reached cell 2 — a GRID-only neighbor of cell 0 (NOT a chain neighbor): {field:?}"
        );
        assert_eq!(
            field.iter().sum::<i32>(),
            9,
            "grid transport is total-preserving"
        );
    }

    #[test]
    fn gradient_flux_total_preserved_under_grid_transport() {
        // The transport (absent the seed driver) preserves the per-civ field total EXACTLY under the real
        // grid adjacency, at every tested grid size and an arbitrary planted field. This is the D-044
        // total-preservation invariant carried verbatim from chain to grid: each move is a paired
        // debit/credit of ONE bound `move_amt`, headroom-bounded so the credit never clamps.
        for &n in &[2usize, 3, 4, 6, 8, 12] {
            let ws = flux_world(n);
            let grid = Grid::new(n, 1.0);
            // A non-trivial planted field (deterministic, within 0..=INFLUENCE_LEVEL_MAX).
            let mut field: Vec<i32> = (0..n)
                .map(|c| {
                    let k = i32::try_from(c % 3).unwrap_or(0);
                    i32::from(INFLUENCE_LEVEL_MAX) * k / 2
                })
                .collect();
            let before: i32 = field.iter().sum();
            gradient_flux(&mut field, &grid, &ws, 0, n, 3);
            let after: i32 = field.iter().sum();
            assert_eq!(
                before, after,
                "n={n}: grid transport preserves the per-civ field total (D-044)"
            );
            // No cell ever goes negative or over the cap (the bounds carried from the chain logic).
            for (c, &v) in field.iter().enumerate() {
                assert!(
                    (0..=i32::from(INFLUENCE_LEVEL_MAX)).contains(&v),
                    "n={n} cell={c} value {v} out of range"
                );
            }
        }
    }

    #[test]
    fn gradient_flux_advances_frontier_to_real_grid_neighbor() {
        // The frontier advances DOWN-gradient to a REAL grid neighbor: plant a high cell and assert that
        // EVERY grid neighbor it has a positive gradient toward receives influence (and that no NON-neighbor
        // of the source is touched directly in a single 2-cell-isolated case). On a 4-cell grid, cell 0's
        // grid neighbors are {1, 2}; both should receive from a planted [6,0,0,0] with a moderate push.
        let ws = flux_world(4);
        let grid4 = Grid::new(4, 1.0);
        let mut field = vec![6, 0, 0, 0];
        gradient_flux(&mut field, &grid4, &ws, 0, 4, 9);
        for &nb in grid4.neighbors(0) {
            assert!(
                field[nb as usize] > 0,
                "frontier advanced to real grid neighbor {nb} of cell 0: {field:?}"
            );
        }
        assert_eq!(field.iter().sum::<i32>(), 6, "still total-preserving");
    }

    // GRID-vs-CHAIN edge builder (D-048#4): the edge set is now `(c, nb)` for each `c` ascending and each
    // grid neighbor `nb` (`grid.neighbors`), replacing the old `(c, c±1)` chain. The grid-neighbor delivery
    // to a NON-chain neighbor is the non-vacuity proof pinned by `gradient_flux_reaches_grid_only_neighbor`
    // (cell 0 → cell 2 on a 4-cell grid, where 2 is a grid neighbor of 0 but NOT a chain neighbor).
    // EQUIVALENT MUTANT (the per-move bounds guard `if from >= field.len() || to >= field.len() { continue }`):
    // the `&&` variant only skips a move when BOTH endpoints are out of range. But `Grid::neighbors` only ever
    // emits IN-RANGE cell indices (`ages_grid` `every_neighbor_is_in_range`) and the partner edge uses valid
    // home/partner cells, so for the WELL-FORMED fields the engine produces (`field.len() == n_cells`, every
    // built edge index < n_cells) NEITHER endpoint is ever out of range — the guard never fires and `||` vs
    // `&&` are observationally identical (both fall through to the move). Killable only via a malformed
    // shorter-than-n_cells field, which `advance_influence_field` never constructs.
    // EQUIVALENT MUTANT (civilizations.rs:1843 `<→<=`): `if s < worst_inbound { worst_inbound = s }` is a
    // running-MINIMUM. Replacing `<` with `<=` only changes whether an EQUAL value re-assigns `worst_inbound`
    // to the same value — the final minimum is byte-identical for any input sequence, so the resulting
    // `stress[3]` band is unchanged for all valid standing matrices.

    // ---- advance_influence_field (1497 *→+/→*, 1503 -→+/→/) — seed inject/drain arithmetic at home cell. ----
    #[test]
    fn influence_seed_injects_and_drains_exact_at_home() {
        // SEED: seed = INFLUENCE_SEED_STEP(1) * push. A SURPLUS home injects seed; an EXHAUSTED home drains
        // it. Use a DIFFUSE mind (push = 2) so seed = 1*2 = 2 and the `*`/`+`/`/` variants differ:
        //   `*` ⇒ 1*2 = 2; `+` ⇒ 1+2 = 3; `/` ⇒ 1/2 = 0 (no injection). With a 2-cell world, a SURPLUS home
        // (nutrient >= 50) ⇒ field[home] = 0 + seed (capped at MAX 8); the gradient flux is total-preserving,
        // so the per-civ TOTAL equals the seed exactly.
        let mut w2 = WorldState::with_dims(2, 1);
        for c in 0..2 {
            w2.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        if let Some(m) = w2.mind_type.get_mut(0) {
            *m = MindType::Diffuse; // push = 2 at the home cell
        }
        *w2.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Rising,
            ..CivState::EMPTY
        };
        seed_nutrient(&mut w2, 0, 1, 60.0); // cell0 = 60 (SURPLUS), cell1 = -60 (exhausted)
                                            // Genesis influence is 0 everywhere. After one advance, the home cell (0) = seed = 2 BEFORE the
                                            // gradient pushes some to cell1; the per-civ TOTAL equals the seed (2) since the flux is
                                            // total-preserving. So influence_total == 2 pins seed = 1*2 (kills 1497 *→+ ⇒ total 3, *→/ ⇒ total 0).
                                            // Grid::new(2) is the chain `0:[1], 1:[0]`, so seed arithmetic + total are unchanged by the rewrite.
        let grid2 = Grid::new(2, 1.0);
        let ctx2 = sub_ctx_grid(0, 0, &grid2);
        let mut next = w2.clone();
        advance_influence_field(&ctx2, &w2, &mut next);
        assert_eq!(
            influence_total(&next, 0),
            2,
            "surplus seed = INFLUENCE_SEED_STEP * push = 1*2 (kills 1497 *→+ : 3, *→/ : 0)"
        );

        // DRAIN (line 1503 `field[home] - seed`): an EXHAUSTED home drains the field toward 0. Plant the home
        // field at 5 and make the home EXHAUSTED ⇒ field[home] = 5 - seed = 5 - 2 = 3 (then the flux may move
        // some, but the per-civ total = 3). `-→+` ⇒ 5 + 2 = 7; `-→/` ⇒ 5 / 2 = 2. Pin total = 3.
        let mut w3 = WorldState::with_dims(2, 1);
        for c in 0..2 {
            w3.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        if let Some(m) = w3.mind_type.get_mut(0) {
            *m = MindType::Diffuse; // push = 2
        }
        *w3.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Rising,
            ..CivState::EMPTY
        };
        // EXHAUSTED home: leave cell0 nutrient at genesis 0 (<= EXHAUSTION_FLOOR ⇒ Exhausted).
        if let Some(i) = arena_idx(0, 0, w3.n_cells, w3.n_civ) {
            w3.influence[i] = 5; // planted home field
        }
        // cell1 influence stays 0; the home drain happens before the flux. Total before = 5.
        let grid2b = Grid::new(2, 1.0);
        let ctx2b = sub_ctx_grid(0, 0, &grid2b);
        let mut next3 = w3.clone();
        advance_influence_field(&ctx2b, &w3, &mut next3);
        assert_eq!(
            influence_total(&next3, 0),
            3,
            "exhausted home drains 5 - 1*2 = 3 (kills 1503 -→+ : 7, -→/ : 2)"
        );
    }
    // EQUIVALENT MUTANT (civilizations.rs:1478 `||→&&`): the guard `if n_civ == 0 || n_cells == 0 { return }`
    // protects the per-cell field allocation/indexing. The `&&` mutant only returns early when BOTH are zero.
    // BUT `WorldState::with_dims` constructs `influence`/`civ_state` sized by n_civ and n_cells; a world with
    // n_civ > 0 and n_cells == 0 has empty per-cell vectors, so the `for civ` loop's `home_cell`/`arena_idx`
    // all return None and the `0..n_cells` field is empty ⇒ the body is a total no-op either way. Likewise
    // n_civ == 0 ⇒ the `for civ in 0..0` loop never runs. So the early-return is observationally redundant
    // for all WELL-FORMED worlds (the only ones the engine produces) — NOT relied on; see the killing test:
    #[test]
    fn advance_influence_field_zero_dims_is_noop() {
        // A 0-civ world: the loop body never runs; influence stays empty. (Pins the guard's no-op contract;
        // the `||→&&` mutant is equivalent for well-formed worlds per the note above.)
        let prev = WorldState::with_dims(3, 0);
        let grid3 = Grid::new(3, 1.0);
        let ctx = sub_ctx_grid(0, 0, &grid3);
        let mut next = prev.clone();
        advance_influence_field(&ctx, &prev, &mut next);
        assert_eq!(
            next.influence, prev.influence,
            "0-civ world ⇒ influence unchanged"
        );
    }

    // ---- assess_collapse — the multi-pressure stress/resilience BAND logic (the bulk). ----
    /// A 1-cell, 1-civ world with explicit mineral / mortality / tectonic fields for assess_collapse.
    fn collapse_world(mineral: f64, mortality: f64, mobile: bool) -> WorldState {
        let mut ws = WorldState::with_dims(1, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws.mineral_stocks[0] = mineral;
        ws.mortality[0] = mortality;
        ws.tectonic_mode = if mobile {
            ages_world::TectonicMode::Mobile
        } else {
            ages_world::TectonicMode::Stagnant
        };
        ws
    }
    #[test]
    fn assess_collapse_env_axis_match_arms() {
        // Line 1808/1809/1810: env stress from ResourceStatus. Exhausted ⇒ 2, Deficit ⇒ 1, else ⇒ 0.
        // Deleting the Exhausted arm would fall to the `_ => 0` (mutant env 0); deleting Deficit likewise.
        // A flexible-but-otherwise-clean civ so only the env axis carries stress (isolate axis 0).
        let ws = collapse_world(1.0, 0.0, false); // healthy mineral (> 0.2), no plague, stable tectonics
        let clean = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Advanced,
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        let exhausted = assess_collapse(&ws, 0, clean, ResourceStatus::Exhausted);
        assert_eq!(
            exhausted.stress[0], 2,
            "Exhausted ⇒ env stress 2 (kills delete-Exhausted-arm ⇒ 0)"
        );
        let deficit = assess_collapse(&ws, 0, clean, ResourceStatus::Deficit);
        assert_eq!(
            deficit.stress[0], 1,
            "Deficit ⇒ env stress 1 (kills delete-Deficit-arm ⇒ 0)"
        );
        let stable = assess_collapse(&ws, 0, clean, ResourceStatus::Stable);
        assert_eq!(
            stable.stress[0], 0,
            "Stable ⇒ env stress 0 (the default arm)"
        );
    }
    #[test]
    fn assess_collapse_mineral_axis_band_edges() {
        // Line 1822: stress[1] = band_2_1_0(mineral <= 0.05, mineral <= 0.2). The two `<=` edges. Isolate
        // axis 1 with a clean civ + status Surplus (env 0) so stress[1] is the visible signal.
        let clean = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Advanced,
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        let band = |mineral: f64| {
            assess_collapse(
                &collapse_world(mineral, 0.0, false),
                0,
                clean,
                ResourceStatus::Surplus,
            )
            .stress[1]
        };
        // EXACT high edge 0.05: `<= 0.05` ⇒ high (2). 0.05 ⇒ 2; just above (0.06) ⇒ not high but <= 0.2 ⇒ 1.
        assert_eq!(
            band(0.05),
            2,
            "mineral == 0.05 ⇒ high (2) (kills 1822:36 <=→> : 0.05 would not be high)"
        );
        assert_eq!(
            band(0.06),
            1,
            "mineral 0.06 ⇒ mid (1) (just above the high edge)"
        );
        // EXACT mid edge 0.2: `<= 0.2` ⇒ mid (1). 0.2 ⇒ 1; just above (0.21) ⇒ 0.
        assert_eq!(
            band(0.2),
            1,
            "mineral == 0.2 ⇒ mid (1) (kills 1822:53 <=→> : 0.2 would be 0)"
        );
        assert_eq!(
            band(0.21),
            0,
            "mineral 0.21 ⇒ none (0) (just above the mid edge)"
        );
    }
    #[test]
    fn assess_collapse_social_fracture_axis_arms_and_addition() {
        // Line 1827-1831: stress[2] = (cohesion band: None⇒2, Nascent⇒1, _⇒0) + (complexity None ⇒ +1).
        // The `+` at 1831 (kills `+→*`: 2*1 = 2 vs 2+1 = 3 for None cohesion + None complexity), and the
        // delete-arm mutants for CivBand::None / CivBand::Nascent (1828/1829).
        let ws = collapse_world(1.0, 0.0, false); // clean mineral/plague so only axis 2 carries stress
        let mk = |coh: CivBand, cx: CivBand| {
            assess_collapse(
                &ws,
                0,
                CivState {
                    phase: CivPhase::Mature,
                    cohesion: coh,
                    complexity: cx,
                    ..CivState::EMPTY
                },
                ResourceStatus::Surplus,
            )
            .stress[2]
        };
        // None cohesion (2) + None complexity (+1) = 3. `+→*` ⇒ 2*1 = 2.
        assert_eq!(
            mk(CivBand::None, CivBand::None),
            3,
            "None coh (2) + stagnation (1) = 3 (kills 1831 +→* : 2)"
        );
        // None cohesion (2) + Developed complexity (+0) = 2. Pins the None arm (kills delete-None ⇒ 0+0 = 0).
        assert_eq!(
            mk(CivBand::None, CivBand::Developed),
            2,
            "None cohesion ⇒ 2 (kills delete-None-arm)"
        );
        // Nascent cohesion (1) + Developed complexity (0) = 1. Pins the Nascent arm (kills delete ⇒ 0).
        assert_eq!(
            mk(CivBand::Nascent, CivBand::Developed),
            1,
            "Nascent cohesion ⇒ 1 (kills delete-Nascent-arm)"
        );
        // Developed cohesion (0) + Developed complexity (0) = 0 (the default arm).
        assert_eq!(
            mk(CivBand::Developed, CivBand::Developed),
            0,
            "Developed cohesion + complexity ⇒ 0"
        );
    }
    #[test]
    fn assess_collapse_external_axis_worst_inbound_edges() {
        // Lines 1839/1843/1848: stress[3] = (worst inbound standing < NEUTRAL - MAX/4 = 4). Build a 2-civ
        // world; civ 0 is the subject. The inbound stance other→civ0 is varied. The threshold is strict `<`.
        let mk = |inbound: u8| {
            let mut ws = WorldState::with_dims(1, 2);
            ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
            ws.mineral_stocks[0] = 1.0;
            // inbound stance 1 → 0 (other = civ 1 toward subject civ 0).
            if let Some(i) = standing_idx(1, 0, ws.n_civ) {
                ws.standing_relations[i] = inbound;
            }
            let clean = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Advanced,
                cohesion: CivBand::Advanced,
                complexity: CivBand::Advanced,
                ..CivState::EMPTY
            };
            assess_collapse(&ws, 0, clean, ResourceStatus::Surplus).stress[3]
        };
        // EXACT edge 4: `< 4` ⇒ external pressure. inbound 3 (< 4) ⇒ 1; inbound 4 (NOT < 4) ⇒ 0.
        assert_eq!(mk(3), 1, "inbound 3 < 4 ⇒ external pressure 1 (kills 1848 <→==/<→<=/>; /→%//→* shifting the edge)");
        assert_eq!(
            mk(4),
            0,
            "inbound 4 NOT < 4 ⇒ no external pressure 0 (the strict-< edge)"
        );
        // Line 1843 `s < worst_inbound` (the running-min). With other == civ skip (1839 `==`). A genesis
        // neutral (8) inbound ⇒ worst stays NEUTRAL (8) ⇒ not < 4 ⇒ 0. (Pins the min loop reads the OTHER civ.)
        assert_eq!(
            mk(8),
            0,
            "neutral inbound ⇒ worst_inbound stays neutral ⇒ no external pressure"
        );
    }
    #[test]
    fn assess_collapse_disease_axis_band_edges_and_disaster() {
        // Line 1859: plague = band_2_1_0(mortality > 5.0, mortality > 1.0). The two `>` edges (strict).
        // Line 1866: stress[4] = plague + disaster (kills `+→-`/`+→*`). disaster = 1 iff tectonic Mobile.
        let clean = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Advanced,
            cohesion: CivBand::Advanced,
            complexity: CivBand::Advanced,
            ..CivState::EMPTY
        };
        let stress4 = |mortality: f64, mobile: bool| {
            assess_collapse(
                &collapse_world(1.0, mortality, mobile),
                0,
                clean,
                ResourceStatus::Surplus,
            )
            .stress[4]
        };
        // EXACT high edge 5.0: `> 5.0` ⇒ high. 5.0 (NOT > 5.0) ⇒ mid (since 5.0 > 1.0) ⇒ 1; 5.01 ⇒ high ⇒ 2.
        assert_eq!(
            stress4(5.01, false),
            2,
            "mortality 5.01 > 5.0 ⇒ plague high 2 (kills 1859:39 >→==/>=/<)"
        );
        assert_eq!(
            stress4(5.0, false),
            1,
            "mortality == 5.0 NOT > 5.0 ⇒ plague mid 1 (the strict-> high edge)"
        );
        // EXACT mid edge 1.0: `> 1.0` ⇒ mid. 1.0 (NOT > 1.0) ⇒ 0; 1.01 ⇒ mid ⇒ 1.
        assert_eq!(
            stress4(1.01, false),
            1,
            "mortality 1.01 > 1.0 ⇒ plague mid 1 (kills 1859:56 >→==/>=/<)"
        );
        assert_eq!(
            stress4(1.0, false),
            0,
            "mortality == 1.0 NOT > 1.0 ⇒ plague 0 (the strict-> mid edge)"
        );
        // disaster: Mobile tectonics adds 1. plague mid (mortality 2.0 ⇒ 1) + disaster 1 = 2. `+→-` ⇒ 0;
        // `+→*` ⇒ 1*1 = 1. So 2 is unique.
        assert_eq!(
            stress4(2.0, true),
            2,
            "plague 1 + disaster 1 = 2 (kills 1866 +→- : 0, +→* : 1)"
        );
        assert_eq!(stress4(2.0, false), 1, "no disaster ⇒ plague 1 alone");
    }
    #[test]
    #[allow(clippy::too_many_lines)]
    fn assess_collapse_resilience_and_compounding_edges() {
        // Lines 1883/1884/1889/1890: resilience = surplus_reserve + cohesion_r + complexity_r + flexibility;
        // compounding = total > resilience && active_axes >= 2.
        // (A) flexibility edge (1883 `dogmatism <= 4`): build a world where dogmatism at home is controlled.
        let mk_flex = |dog: u8| {
            let mut ws = WorldState::with_dims(1, 1);
            ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
            ws.mineral_stocks[0] = 1.0;
            if let Some(i) = arena_idx(0, 0, ws.n_cells, ws.n_civ) {
                ws.dogmatism_accumulator[i] = dog;
            }
            // A None/None civ on Exhausted status so resilience is just surplus_reserve(0) + 0 + 0 + flex.
            let bare = CivState {
                phase: CivPhase::Mature,
                cohesion: CivBand::None,
                complexity: CivBand::None,
                ..CivState::EMPTY
            };
            assess_collapse(&ws, 0, bare, ResourceStatus::Exhausted).resilience
        };
        // dogmatism 4 (<= 4) ⇒ flexibility 1 ⇒ resilience = 0 + 0 + 0 + 1 = 1. dogmatism 5 ⇒ flex 0 ⇒ 0.
        assert_eq!(
            mk_flex(4),
            1,
            "dogmatism == 4 ⇒ flexible (resilience 1) (kills 1883 <=→> : 4 would be 0)"
        );
        assert_eq!(mk_flex(5), 0, "dogmatism 5 ⇒ not flexible (resilience 0)");
        // (B) resilience SUM (1884 +→*): surplus_reserve(1 on Stable) + cohesion_r(Nascent=1) +
        //   complexity_r(Nascent=1) + flexibility(1) = 4. With three `+`s replaced by `*` the product 1*1*1*1
        //   = 1 ≠ 4. Make all four terms 1 so the sum (4) and any product (1) differ.
        let mut wsr = WorldState::with_dims(1, 1);
        wsr.seed_lineage_population(0, LIVE_SLOT, 100.0);
        wsr.mineral_stocks[0] = 1.0; // axis 1 = 0
                                     // dogmatism 0 ⇒ flexible (1). cohesion Nascent (rank 1), complexity Nascent (rank 1).
        let civ_r = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Nascent,
            complexity: CivBand::Nascent,
            ..CivState::EMPTY
        };
        let r = assess_collapse(&wsr, 0, civ_r, ResourceStatus::Stable).resilience;
        assert_eq!(
            r, 4,
            "resilience 1+1+1+1 = 4 (kills 1884 +→* at all three sites : product 1)"
        );
        // (C) compounding (1889 `s > 0` axis-count, 1890 `total > resilience && active >= 2`). To kill the
        //   `&&→||` mutant (1890:42) we need EXACTLY ONE conjunct true (then `&&` is false, `||` is true).
        //   Build TWO WEAK axes against a HIGH resilience: `active_axes >= 2` is TRUE but `total > resilience`
        //   is FALSE.
        //     env axis 0 = 1 (Deficit) + social axis 2 = 1 (Nascent cohesion, Developed complexity) ⇒ total 2,
        //     two active axes. Resilience: Deficit ⇒ surplus_reserve 0; cohesion Nascent (rank 1); complexity
        //     Developed (rank 2); dogmatism 0 ⇒ flexibility 1 ⇒ resilience 0 + 1 + 2 + 1 = 4.
        //   total 2 > resilience 4 FALSE, active 2 >= 2 TRUE. Original `&&` ⇒ false; mutant `||` ⇒ true ⇒ caught.
        let mut ws1 = WorldState::with_dims(1, 1);
        ws1.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws1.mineral_stocks[0] = 1.0; // axis 1 = 0
        let two_weak = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Nascent, // social stress 1, cohesion_r 1
            complexity: CivBand::Developed, // no stagnation, complexity_r 2
            ..CivState::EMPTY
        };
        let a1 = assess_collapse(&ws1, 0, two_weak, ResourceStatus::Deficit);
        assert_eq!(
            a1.stress.iter().filter(|&&s| s > 0).count(),
            2,
            "two active axes (the `>= 2` conjunct is true)"
        );
        let total_a1: u32 = a1.stress.iter().sum();
        assert!(
            total_a1 <= a1.resilience,
            "total {total_a1} <= resilience {} (the `total > resilience` conjunct is false)",
            a1.resilience
        );
        assert!(
            !a1.compounding,
            "two weak axes vs high resilience: && false (kills 1890:42 &&→|| ⇒ || true)"
        );
        // 1890:29 `>→>=`: build total EXACTLY EQUAL to resilience with >= 2 active axes. Then `>` ⇒ not
        //   compounding (equal is survivable); `>=` ⇒ compounding ⇒ caught. Stress: Deficit ⇒ env axis 0 = 1;
        //   mineral 0.0 ⇒ axis 1 = 2 ⇒ total 3 over TWO active axes. Resilience: Deficit ⇒ surplus_reserve 0;
        //   cohesion Developed (rank 2); complexity Nascent (rank 1); dogmatism > 4 ⇒ flexibility 0 ⇒
        //   resilience 0 + 2 + 1 + 0 = 3. So total 3 == resilience 3. (Developed cohesion + non-None
        //   complexity ⇒ social axis 2 = 0, so the two active axes are env + mineral.)
        let mut wseq = WorldState::with_dims(1, 1);
        wseq.seed_lineage_population(0, LIVE_SLOT, 100.0);
        wseq.mineral_stocks[0] = 0.0; // axis 1 = 2
        if let Some(i) = arena_idx(0, 0, wseq.n_cells, wseq.n_civ) {
            wseq.dogmatism_accumulator[i] = 10; // > 4 ⇒ flexibility 0
        }
        let edge_civ = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Developed, // rank 2, social stress 0
            complexity: CivBand::Nascent, // rank 1, no stagnation
            ..CivState::EMPTY
        };
        let aeq = assess_collapse(&wseq, 0, edge_civ, ResourceStatus::Deficit);
        let total_eq: u32 = aeq.stress.iter().sum();
        assert_eq!(total_eq, 3, "env 1 + mineral 2 = 3");
        assert_eq!(
            aeq.resilience, 3,
            "resilience 0 + 2 + 1 + 0 = 3 (total == resilience)"
        );
        assert!(
            aeq.stress.iter().filter(|&&s| s > 0).count() >= 2,
            "two+ active axes at the equal-total boundary"
        );
        assert!(
            !aeq.compounding,
            "total == resilience is SURVIVABLE (strict >): not compounding (kills 1890:29 >→>= ⇒ would compound)"
        );
        // total > resilience with >= 2 axes ⇒ compounding (the true case, pins 1890 `>` direction).
        let mut ws2 = collapse_world(0.0, 6.0, false); // axis1 = 2, axis4 = 2 ⇒ two axes, total 4
        ws2.mineral_stocks[0] = 0.0;
        let fragile = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::None,
            complexity: CivBand::None,
            ..CivState::EMPTY
        };
        let a2 = assess_collapse(&ws2, 0, fragile, ResourceStatus::Exhausted);
        assert!(
            a2.stress.iter().filter(|&&s| s > 0).count() >= 2,
            "two+ active axes"
        );
        assert!(
            a2.compounding,
            "total > resilience AND >= 2 axes ⇒ compounding (pins 1890:29 > and active>=2)"
        );
    }

    // ---- collapse_scalar_of (1920/1921/1923/1952/1954/1956) — severity ratio + final-population bands. ----
    #[test]
    fn collapse_scalar_severity_ratio_band_edges() {
        // Lines 1920/1921/1923: base_severity by cross-multiplied ratio. denom = resilience + 1.
        //   total >= denom*3 ⇒ Severe; else total >= denom*2 ⇒ Moderate; else Mild.
        // Use resilience = 1 ⇒ denom = 2. Severe edge: total >= 6; Moderate edge: total >= 4. Set
        // compounding = false so the compounding floor does NOT mask the band.
        let sev = |total_axis0: u32, resilience: u32| {
            let assess = CollapseAssessment {
                stress: [total_axis0, 0, 0, 0, 0],
                resilience,
                compounding: false,
            };
            let dummy = WorldState::with_dims(1, 1);
            collapse_scalar_of(&assess, &dummy, &dummy, 0, 1).severity
        };
        // resilience 1 ⇒ denom 2. EXACT Severe edge total == 6 (== 2*3) ⇒ Severe; 5 ⇒ Moderate.
        assert_eq!(
            sev(6, 1),
            CollapseSeverity::Severe,
            "total 6 == denom*3 ⇒ Severe (kills 1921:34 >=→<)"
        );
        assert_eq!(
            sev(5, 1),
            CollapseSeverity::Moderate,
            "total 5 < denom*3 but >= denom*2 ⇒ Moderate"
        );
        // EXACT Moderate edge total == 4 (== 2*2) ⇒ Moderate; 3 ⇒ Mild.
        assert_eq!(
            sev(4, 1),
            CollapseSeverity::Moderate,
            "total 4 == denom*2 ⇒ Moderate (kills 1923:21 >=→<)"
        );
        assert_eq!(
            sev(3, 1),
            CollapseSeverity::Mild,
            "total 3 < denom*2 ⇒ Mild"
        );
        // The `denom*3` / `denom*2` arithmetic (1921:43, 1923:30 *→+//): with resilience 1, denom 2:
        //   *→+ ⇒ 2+3 = 5 (Severe edge would move to 5) — total 5 then Severe (wrong). Our total == 5 is
        //   Moderate under the original (2*3 = 6 > 5), so the *→+ mutant flips it to Severe ⇒ caught above.
        //   For 1923 denom*2: *→+ ⇒ 2+2 = 4 (same as 2*2!). Use resilience 2 ⇒ denom 3: Moderate edge
        //   original 3*2 = 6; *→+ ⇒ 3+2 = 5; *→/ ⇒ 3/2 = 1. total 5 ⇒ original 5 < 6 ⇒ Mild; mutant *→+
        //   ⇒ 5 >= 5 ⇒ Moderate (caught); mutant *→/ ⇒ 5 >= 1 ⇒ Moderate (caught).
        assert_eq!(
            sev(5, 2),
            CollapseSeverity::Mild,
            "denom 3: total 5 < 3*2=6 ⇒ Mild (kills 1923:30 *→+ : 5>=5, *→/ : 5>=1)"
        );
        // For 1921:43 denom*3 with resilience 2 ⇒ denom 3: Severe edge 3*3 = 9; *→+ ⇒ 3+3 = 6; *→/ ⇒ 1.
        //   total 6 ⇒ original 6 < 9 ⇒ (6 >= 3*2=6) Moderate; mutant *→+ ⇒ 6 >= 6 ⇒ Severe (caught).
        assert_eq!(
            sev(6, 2),
            CollapseSeverity::Moderate,
            "denom 3: total 6 < 3*3=9 ⇒ Moderate (kills 1921:43 *→+ : 6>=6 Severe)"
        );
        // Line 1920 `denom = resilience + 1` (kills +→*): resilience 0 ⇒ denom 1 (so a 0-resilience civ is
        //   well-defined). `+→*` ⇒ 0*1 = 0 ⇒ denom 0 ⇒ total >= 0 always ⇒ ALWAYS Severe. With resilience 0
        //   and total 1: original denom 1, 1 >= 3? no; 1 >= 2? no ⇒ Mild. Mutant: denom 0, 1 >= 0 ⇒ Severe.
        assert_eq!(
            sev(1, 0),
            CollapseSeverity::Mild,
            "resilience 0 ⇒ denom 1 ⇒ total 1 is Mild (kills 1920 +→* : denom 0 ⇒ Severe)"
        );
    }
    #[test]
    fn collapse_scalar_final_population_band_edges() {
        // Lines 1952/1954/1956: final_population by post (standing) thresholds:
        //   <= 1.0 ⇒ Negligible; <= 25.0 ⇒ Low; <= 100.0 ⇒ Moderate; else High. Survivor-fraction is held
        // away from interaction by a fixed pre (we only read final_population). pre large so the survivor
        // band never short-circuits (it does not affect final_population anyway).
        let fpop = |post: f64| {
            let assess = CollapseAssessment {
                stress: [1, 0, 0, 0, 0],
                resilience: 0,
                compounding: false,
            };
            let mut prev = WorldState::with_dims(1, 1);
            let mut next = WorldState::with_dims(1, 1);
            prev.seed_lineage_population(0, LIVE_SLOT, 1000.0);
            next.seed_lineage_population(0, LIVE_SLOT, post);
            collapse_scalar_of(&assess, &prev, &next, 0, 1).final_population
        };
        // EXACT edge 1.0: `<= 1.0` ⇒ Negligible. 1.0 ⇒ Negligible; 1.5 ⇒ Low.
        assert_eq!(
            fpop(1.0),
            FinalPopulation::Negligible,
            "post == 1.0 ⇒ Negligible (kills 1952 <=→> : would be Low)"
        );
        assert_eq!(
            fpop(1.5),
            FinalPopulation::Low,
            "post 1.5 ⇒ Low (just above the Negligible edge)"
        );
        // EXACT edge 25.0: `<= 25.0` ⇒ Low. 25.0 ⇒ Low; 26.0 ⇒ Moderate.
        assert_eq!(
            fpop(25.0),
            FinalPopulation::Low,
            "post == 25.0 ⇒ Low (kills 1954 <=→> : would be Moderate)"
        );
        assert_eq!(
            fpop(26.0),
            FinalPopulation::Moderate,
            "post 26.0 ⇒ Moderate (just above the Low edge)"
        );
        // EXACT edge 100.0: `<= 100.0` ⇒ Moderate. 100.0 ⇒ Moderate; 101.0 ⇒ High.
        assert_eq!(
            fpop(100.0),
            FinalPopulation::Moderate,
            "post == 100.0 ⇒ Moderate (kills 1956 <=→> : would be High)"
        );
        assert_eq!(
            fpop(101.0),
            FinalPopulation::High,
            "post 101.0 ⇒ High (just above the Moderate edge)"
        );
    }

    // ---- classify_encounter (1674 &&→||) — TRADE/WAR only for a SURPLUS developing exporter. ----
    #[test]
    fn classify_encounter_requires_surplus_and_developing() {
        // Line 1674 `!(matches!(status, Surplus) && developing)` ⇒ Lapse. The `&&→||` mutant makes it
        // `!(Surplus || developing)`, so a SURPLUS-but-DORMANT civ (Surplus true, developing false) would no
        // longer Lapse. Build a 2-civ world: civ 0 surplus home but DORMANT phase ⇒ must Lapse.
        let mut ws = WorldState::with_dims(2, 2);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 1, 60.0); // cell0 surplus, cell1 exhausted
                                            // civ 0: SURPLUS home but DORMANT (not Rising/Mature) ⇒ not developing.
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Dormant,
            cohesion: CivBand::Developed,
            ..CivState::EMPTY
        };
        *ws.civ_state.get_mut(1).expect("c1") = CivState {
            phase: CivPhase::Rising,
            ..CivState::EMPTY
        };
        assert_eq!(
            classify_encounter(&ws, 0, 1, 2),
            Encounter::Lapse,
            "a SURPLUS but DORMANT civ Lapses (kills 1674 &&→|| : would not lapse)"
        );
        // A SURPLUS + developing exporter whose partner IS civ 1 and base trades ⇒ Trade (the positive arm).
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            cohesion: CivBand::Developed,
            ..CivState::EMPTY
        };
        assert_eq!(
            classify_encounter(&ws, 0, 1, 2),
            Encounter::Trade,
            "a SURPLUS developing exporter toward its partner with a trade base ⇒ Trade"
        );
        // A DEFICIT (non-surplus) developing civ Lapses (the other half of the &&).
        let mut deficit = ws.clone();
        seed_nutrient(&mut deficit, 1, 0, 120.0); // flip: cell0 now deficit
        assert!(matches!(
            resource_status(home_resource(&deficit, 0)),
            ResourceStatus::Deficit | ResourceStatus::Exhausted
        ));
        assert_eq!(
            classify_encounter(&deficit, 0, 1, 2),
            Encounter::Lapse,
            "a non-surplus developing civ Lapses"
        );
    }

    // ---- advance_standing_relations (1638 <→>) — the n_civ < 2 no-op guard. ----
    #[test]
    fn advance_standing_relations_single_civ_is_noop() {
        // Line 1638 `if n_civ < 2 { return }`. A 1-civ world has no pairs ⇒ no-op. The `<→>` mutant makes it
        // `n_civ > 2 { return }`, so a 1-civ world would NOT early-return and instead run the loop (which is
        // an empty 0..1 × 0..1 minus diagonal ⇒ still no write) — but a 2-civ world WOULD early-return under
        // the mutant (2 > 2 false ⇒ runs; actually 2 is not > 2 so it runs too). The observable difference:
        // `n_civ < 2` returns for n_civ ∈ {0,1}; `n_civ > 2` returns for n_civ >= 3. For n_civ == 1 both run
        // the (empty) loop ⇒ no write either way. So pin via a 1-civ world's standing vector staying genesis.
        let prev = {
            let mut ws = WorldState::with_dims(1, 1);
            ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
            ws
        };
        let mut next = prev.clone();
        advance_standing_relations(&prev, &mut next, 1.0, 0, &mut Vec::new());
        assert_eq!(
            next.standing_relations, prev.standing_relations,
            "1-civ world ⇒ standing unchanged"
        );
    }
    // EQUIVALENT MUTANT (civilizations.rs:1638 `<→>`): `n_civ < 2` vs `n_civ > 2` as an EARLY-RETURN guard.
    // The loop body only writes for DIRECTED pairs (a, b) with a != b. For n_civ ∈ {0, 1} both predicates and
    // the loop produce no writes (no off-diagonal pairs exist), so the guard is observationally identical
    // there. For n_civ >= 2 the original RUNS the loop (correct) while `> 2` would skip it ONLY for n_civ ==
    // exactly... 2 is not > 2, so n_civ == 2 still runs under both; n_civ >= 3 runs under `<` (original) but
    // is SKIPPED under `>` — that IS observable. The killing witness is the 2-civ warm test
    // (`standing_relations_warm_with_trade_step_size_independent`, which uses n_civ == 2 — both run) does NOT
    // distinguish; but the 3-civ behaviour does. NOT classifying as equivalent — see the killing test below.
    #[test]
    fn advance_standing_relations_three_civ_world_writes_pairs() {
        // A 3-civ trading world: the `<→>` mutant would SKIP the loop (3 > 2 ⇒ early return) leaving standing
        // at genesis-neutral; the original runs it and a trading pair's stance moves off neutral. This is the
        // killing witness for 1638 `<→>` (n_civ == 3 distinguishes `< 2` (run) from `> 2` (skip)).
        let mut ws = WorldState::with_dims(3, 3);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 2, 500.0); // cell0 huge surplus, cell2 deeply exhausted
        seed_nutrient(&mut ws, 1, 2, 0.0); // cell1 stays genesis (exhausted) — a deficit importer for civ 0
        for v in 0..3 {
            *ws.civ_state.get_mut(v).expect("civ") = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Advanced,
                cohesion: CivBand::Advanced,
                complexity: CivBand::Advanced,
                ..CivState::EMPTY
            };
        }
        let mut next = ws.clone();
        advance_standing_relations(&ws, &mut next, 1.0, 0, &mut Vec::new());
        assert_ne!(
            next.standing_relations, ws.standing_relations,
            "a 3-civ world's standing accumulator MOVES off genesis (kills 1638 <→> : mutant would skip the loop)"
        );
    }

    #[test]
    fn standing_relations_warm_crossing_emits_one_warm_beat() {
        // BEATS-EMIT: as a trading pair's stance accumulates toward the allied band, the WARM band-crossing
        // beat (0x5106) fires EXACTLY ONCE on the firing the stance first crosses the allied edge
        // (`NEUTRAL + MAX/4` = 12 strictly), and NOT on the prior sub-allied firings nor the later sustained-
        // allied firings. We drive `advance_standing_relations` read-old/write-new over successive firings,
        // collecting events, and assert exactly one warm beat across the whole warm trajectory.
        let mut ws = WorldState::with_dims(3, 3);
        for c in 0..3 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 2, 500.0); // cell0 huge surplus, cell2 exhausted (deficit importer)
        seed_nutrient(&mut ws, 1, 2, 0.0);
        for v in 0..3 {
            *ws.civ_state.get_mut(v).expect("civ") = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Advanced,
                cohesion: CivBand::Advanced,
                complexity: CivBand::Advanced,
                ..CivState::EMPTY
            };
        }

        let mut prev = ws;
        let mut warm_beats = 0usize;
        let mut saw_allied = false;
        for _ in 0..8 {
            let mut next = prev.clone();
            let mut evs = Vec::new();
            advance_standing_relations(&prev, &mut next, 1.0, 0, &mut evs);
            warm_beats += evs
                .iter()
                .filter(|e| {
                    matches!(e, Event::Beat(BeatKind { archetype_label, .. })
                    if *archetype_label == CIV_RELATIONS_WARM_BEAT_LABEL)
                })
                .count();
            // Any directed pair reaching the allied band marks the trajectory crossed.
            if next.standing_relations.iter().any(|&s| relations_allied(s)) {
                saw_allied = true;
            }
            prev = next;
        }
        assert!(
            saw_allied,
            "a trading pair's stance reaches the allied band"
        );
        assert_eq!(
            warm_beats, 1,
            "the warm band-crossing beat fires EXACTLY once over the warm trajectory"
        );
    }

    // ---- flow_knowledge_nodes (1258 +→-/*→+/*→/) — the per-firing take count `1 + floor(u*remaining)`. ----
    #[test]
    fn flow_knowledge_take_count_exact_against_the_draw() {
        // Line 1258 `take = (1 + f64_to_count(u * remaining)).min(max_flow)` with `remaining =
        // small_count_to_f64(max_flow - 1)`. We plant MANY (N = 10) distinct CONFIRMED content keys so
        // remaining = 9 is large enough that `floor(u * 9)` is a NON-trivial draw-dependent count — then the
        // three operator mutants give DIFFERENT takes:
        //   original `1 + floor(u*9)`; `+→-` ⇒ `1 - floor(u*9)`; `*→+` ⇒ `1 + floor(u+9)` (huge ⇒ capped at
        //   10); `*→/` ⇒ `1 + floor(u/9)` = 1. We compute the EXACT expected take from the SAME draw the
        //   engine uses (`draw_unit(civ_addr(ctx, import_cell, importer, CIV_PROMOTION))`) and assert it
        //   verbatim — pinning the live arithmetic.
        const N: u16 = 10;
        let mut ws = trade_world();
        let src_idx = arena_idx(0, 0, ws.n_cells, ws.n_civ).expect("src");
        let dst_idx = arena_idx(1, 1, ws.n_cells, ws.n_civ).expect("dst");
        for k in 0..N {
            plant_confirmed_node(&mut ws, src_idx, k + 1, k + 1);
        }
        let ctx = sub_ctx(0x4B0F, 1);
        // Mirror the engine's draw + take computation EXACTLY (import_cell = 1, importer = 1).
        let u = draw_unit(civ_addr(&ctx, 1, 1, CIV_PROMOTION));
        let max_flow = usize::from(N);
        let remaining = small_count_to_f64(max_flow - 1);
        let expected_take = (1 + f64_to_count(u * remaining)).min(max_flow);
        // Sanity: the chosen seed exercises the draw (floor(u*9) >= 1) so `+→-`/`*→/` would give a DIFFERENT
        // take than the original (i.e. the test has discriminating power, not a degenerate floor==0 case).
        assert!(
            f64_to_count(u * remaining) >= 1,
            "the seed draws a non-trivial take (floor(u*9) = {} >= 1 ⇒ operator mutants diverge)",
            f64_to_count(u * remaining)
        );
        let mut next = ws.clone();
        let flowed = flow_knowledge_nodes(&ctx, &mut next, 0, 0, 1, 1, ws.n_cells);
        assert_eq!(
            flowed, expected_take,
            "exact take = 1 + floor(u * (N-1)) = {expected_take} (kills 1258 +→-, *→+, *→/)"
        );
        assert_eq!(
            ages_science::graph::live_node_count(&next.knowledge[dst_idx]),
            flowed,
            "the take count equals nodes inserted into the importer arena"
        );
        // A SINGLE candidate flows EXACTLY 1 (remaining 0 ⇒ the `1 +` base alone) — anchors the floor-at-1.
        let mut ws1 = trade_world();
        let src1 = arena_idx(0, 0, ws1.n_cells, ws1.n_civ).expect("src");
        plant_confirmed_node(&mut ws1, src1, 1, 1);
        let mut next1 = ws1.clone();
        let flowed1 =
            flow_knowledge_nodes(&sub_ctx(0x4B0F, 1), &mut next1, 0, 0, 1, 1, ws1.n_cells);
        assert_eq!(
            flowed1, 1,
            "a single candidate flows exactly 1 node (the `1 +` base)"
        );
    }

    // ---- resolve_civ_layer (937 &&→||) — the collapse-scalar write fires only on the collapse TRANSITION. ----
    #[test]
    fn collapse_scalar_written_only_on_transition_not_each_step() {
        // Line 936/937 `state.phase == Collapsing && !committed.phase == Collapsing`. The scalar is written
        // ONLY at the ENTRY transition into Collapsing. The `&&→||` mutant would also write when committed is
        // ALREADY Collapsing (entering OR already in), re-deriving the scalar every step. We drive a civ that
        // is ALREADY Collapsing (committed == Collapsing) and stays so: the scalar slot must NOT be re-written
        // from a hand-planted sentinel (under the original, no transition ⇒ no write).
        let mut ws = WorldState::with_dims(2, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        ws.mineral_stocks[0] = 0.0;
        ws.mortality[0] = 6.0;
        // ALREADY collapsing (committed phase == Collapsing) so this step is NOT an entry transition.
        set_civ(&mut ws, CivPhase::Collapsing, CivBand::None);
        // Plant a SENTINEL scalar the original must leave untouched (no transition this step).
        let sentinel = CollapseScalar {
            severity: CollapseSeverity::Mild,
            survivor_fraction: SurvivorFraction::Most,
            final_population: FinalPopulation::High,
            pressures: [PressureKind::None; N_PRESSURES],
        };
        ws.collapse[0] = sentinel;
        let (s1, _e) = step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xC0FF, 1))
            .expect("already-collapsing step");
        assert_eq!(
            s1.collapse[0], sentinel,
            "an ALREADY-collapsing civ does NOT re-write its collapse scalar (kills 937 &&→|| : would overwrite)"
        );
    }

    // ---- resolve_trade_or_war (1157 &&→||, 1157 >→>=) — the trade amount fires only for a positive finite move. ----
    #[test]
    fn trade_amount_requires_finite_and_strictly_positive() {
        // Line 1157 `if amount.is_finite() && amount > 0.0`. amount = (TRADE_FRACTION * available).max(0.0).
        // For a SURPLUS exporter with a positive home balance the amount is positive ⇒ a move occurs (the
        // nutrient at the exporter cell drops). The `>→>=` mutant changes the strict edge at 0 — observable
        // only when amount == 0 (a zero-balance home), where the original does NOTHING and the mutant ALSO
        // does nothing (0.0 transferred is a no-op move). So `>→>=` is benign at the realized-amount level;
        // see EQUIVALENT note. The `&&→||` mutant would attempt a transfer for a NON-finite amount — but
        // `available` from a finite reservoir is finite, so amount is finite ⇒ the `||` short-circuits the
        // same way. We pin the POSITIVE path (a real surplus moves a positive quantity) as the anchor.
        let ws = trade_world(); // civ0 surplus exporter, civ1 deficit importer
        let before = ws.nutrient()[0].value();
        let (s1, _e) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x7A11, 1)).expect("trade step");
        assert!(
            s1.nutrient()[0].value() < before,
            "a positive surplus moves a positive trade amount (the finite && >0 path)"
        );
    }
    // EQUIVALENT MUTANT (civilizations.rs:1157 `&&→||`): amount = (TRADE_FRACTION * home_resource_via_arms).
    // `home_resource_via_arms` reads a finite reservoir arm, so `amount` is ALWAYS finite ⇒ `is_finite()` is
    // always true ⇒ `true && (amount>0)` == `true || (amount>0)` for the only reachable (finite) amounts.
    // The `||` would differ only for a NON-finite amount, which the conserved reservoir never produces.
    // EQUIVALENT MUTANT (civilizations.rs:1157 `>→>=`): the guard wraps `transfer_arm(.., amount)`. At
    // amount == 0.0 (the only value where `>` and `>=` differ), `transfer_arm` of 0.0 is a no-op move (a
    // paired zero debit/credit), so the realized state is byte-identical whether the guard fires or not.

    // =================================================================================================
    // CIV-RENDER-SCALARS (D-062): the 3 committed per-civ render scalars the engine writes —
    // founding_tick (Dormant→Rising), surplus_reserve (from resource status), life_expectancy (from a
    // claimed-cell per-capita death RATE). population is DERIVED in `project_civ` (tested in ages-world /
    // ages-edge).
    // =================================================================================================

    #[test]
    fn founding_tick_is_set_at_dormant_to_rising_then_stays() {
        // A Dormant civ slot carries the unfounded sentinel; once it ACTIVATES (Dormant→Rising, a home
        // cohort present) the engine stamps the committed macro-tick ONCE and it stays set thereafter.
        let mut ws = WorldState::with_dims(1, 1);
        ws.seed_lineage_population(0, LIVE_SLOT, 100.0);
        // Genesis: a Dormant slot ⇒ the unfounded sentinel.
        assert_eq!(
            ws.civ_state[0].founding_tick, FOUNDING_TICK_UNFOUNDED,
            "a dormant un-seeded civ carries the unfounded founding-tick sentinel"
        );
        assert_eq!(ws.civ_state[0].phase, CivPhase::Dormant);

        // Step at macro_tick 7: the civ activates (Dormant→Rising) and is founded AT tick 7.
        let (s1, _e1) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xF00D, 7)).expect("activation step");
        assert_eq!(s1.civ_state[0].phase, CivPhase::Rising, "the civ activated");
        assert_eq!(
            s1.civ_state[0].founding_tick, 7,
            "founding_tick is stamped to the committed macro_tick at the Dormant→Rising activation"
        );

        // A later step (macro_tick 99) must NOT re-found — the founding tick is set ONCE and carried.
        let (s2, _e2) =
            step_with(&s1, &schedule(1), &civ_only(), run_ctx(0xF00D, 99)).expect("later step");
        assert_eq!(
            s2.civ_state[0].founding_tick, 7,
            "founding_tick stays at the original founding tick on a later firing (set ONCE)"
        );
    }

    #[test]
    fn surplus_reserve_band_tracks_resource_status() {
        // A SURPLUS home cell ⇒ a Surplus reserve band; an EXHAUSTED home cell ⇒ an Exhausted reserve band.
        // (The civ must be developing so the band write runs over a non-trivial state — it is written every
        // firing regardless, but a Mature civ exercises the realistic path.)
        // --- SURPLUS arm.
        let mut sur = WorldState::with_dims(2, 1);
        for c in 0..2 {
            sur.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut sur, 0, 1, 80.0); // home cell 0 >= SURPLUS_THRESHOLD (50) ⇒ Surplus
        *sur.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        let (s_sur, _) =
            step_with(&sur, &schedule(1), &civ_only(), run_ctx(0x5EED, 1)).expect("surplus step");
        assert_eq!(
            s_sur.civ_state[0].surplus_reserve,
            SurplusReserveBand::Surplus,
            "a surplus home cell drives a Surplus reserve band"
        );

        // --- EXHAUSTED arm (home cell at genesis 0 ⇒ <= EXHAUSTION_FLOOR ⇒ Exhausted).
        let mut exh = WorldState::with_dims(1, 1);
        exh.seed_lineage_population(0, LIVE_SLOT, 100.0);
        *exh.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        let (s_exh, _) =
            step_with(&exh, &schedule(1), &civ_only(), run_ctx(0x5EED, 1)).expect("exhausted step");
        assert_eq!(
            s_exh.civ_state[0].surplus_reserve,
            SurplusReserveBand::Exhausted,
            "an exhausted home cell drives an Exhausted reserve band"
        );
        assert_ne!(
            s_sur.civ_state[0].surplus_reserve, s_exh.civ_state[0].surplus_reserve,
            "the surplus-reserve band moves with resource status"
        );
    }

    #[test]
    fn life_expectancy_band_tracks_claimed_cell_mortality() {
        // life_expectancy aggregates a PER-CAPITA death RATE (deaths / standing population) over the civ's
        // CLAIMED cells (`prev.influence[cell*n_civ+civ] > 0`): a LOW rate → a HIGH band, a HIGH rate → a
        // LOW band. The rate (NOT the absolute death magnitude) is what decouples longevity from population
        // SIZE. Build worlds identical except the home-cell standing population + the home-cell mortality.
        fn world(pop_home: f64, deaths_home: f64) -> WorldState {
            let mut ws = WorldState::with_dims(2, 1);
            // Home cell (cell 0): the controlled standing population. Cell 1 (unclaimed) carries population
            // too, but its mortality must NOT leak into the band.
            ws.seed_lineage_population(0, LIVE_SLOT, pop_home);
            ws.seed_lineage_population(1, LIVE_SLOT, 100.0);
            // Claim the home cell (cell 0) by planting influence; cell 1 stays unclaimed (influence 0).
            if let Some(i) = arena_idx(0, 0, ws.n_cells, ws.n_civ) {
                ws.influence[i] = 4;
            }
            ws.mortality[0] = deaths_home;
            ws.mortality[1] = 1000.0; // a HUGE mortality on the UNCLAIMED cell — must NOT leak into the band.
            *ws.civ_state.get_mut(0).expect("c0") = CivState {
                phase: CivPhase::Mature,
                institutions: CivBand::Developed,
                cohesion: CivBand::Developed,
                complexity: CivBand::Developed,
                ..CivState::EMPTY
            };
            ws
        }
        // THE MAJOR-1 CASE the old absolute-magnitude code got BACKWARDS: a POPULOUS, healthy cell with MANY
        // absolute deaths but a LOW per-capita rate. pop 2000, deaths 20 ⇒ rate 0.01 (< LOW 0.02) ⇒ HIGH
        // life-expectancy. Under the old absolute mean (20.0 > HIGH 5.0) this read LOW — exactly inverted.
        let populous_healthy = world(2000.0, 20.0);
        let (s_pop, _) = step_with(
            &populous_healthy,
            &schedule(1),
            &civ_only(),
            run_ctx(0x11FE, 1),
        )
        .expect("populous step");
        assert_eq!(
            s_pop.civ_state[0].life_expectancy,
            LifeExpectancyBand::High,
            "a POPULOUS healthy cell with MANY absolute deaths but a LOW per-capita death rate reads HIGH \
             life-expectancy (the old absolute-magnitude band read this case LOW — the MAJOR-1 inversion)"
        );
        // A tiny dying hamlet: FEWER absolute deaths (10 < the 20 above) but a HIGH per-capita rate. pop 50,
        // deaths 10 ⇒ rate 0.20 (> HIGH 0.10) ⇒ LOW life-expectancy. So with FEWER absolute deaths than the
        // populous case it reads WORSE — proving the band tracks the RATE, not the death MAGNITUDE.
        let tiny_dying = world(50.0, 10.0);
        let (s_tiny, _) = step_with(&tiny_dying, &schedule(1), &civ_only(), run_ctx(0x1FE, 1))
            .expect("hamlet step");
        assert_eq!(
            s_tiny.civ_state[0].life_expectancy,
            LifeExpectancyBand::Low,
            "a tiny hamlet with FEWER absolute deaths but a HIGH per-capita death rate reads LOW \
             life-expectancy"
        );
        assert_ne!(
            s_pop.civ_state[0].life_expectancy, s_tiny.civ_state[0].life_expectancy,
            "the populous-low-rate civ and the tiny-high-rate civ land in OPPOSITE bands despite the \
             populous one having MORE absolute deaths (the per-capita rate, not the magnitude, drives it)"
        );
        // A claimed cell wiped out (population 0 yet deaths > 0) is the WORST longevity signal ⇒ LOW band.
        let wiped = world(0.0, 5.0);
        let (s_wiped, _) =
            step_with(&wiped, &schedule(1), &civ_only(), run_ctx(0xBEEF, 1)).expect("wiped step");
        assert_eq!(
            s_wiped.civ_state[0].life_expectancy,
            LifeExpectancyBand::Low,
            "a claimed cell with zero standing population but non-zero deaths reads LOW (the zero-population \
             guard's worst-signal arm)"
        );
    }

    #[test]
    fn render_scalars_do_not_add_a_conserved_arm() {
        // The 3 new CivState fields are NON-conserved descriptors (bands + a tick): a civ step must leave
        // the 9 conserved arm magnitudes BYTE-IDENTICAL to a baseline run with no civ writes (§C/D-044).
        // Drive a real surplus civ (which writes all 3 scalars) and compare the conserved arms vs the input.
        let mut ws = WorldState::with_dims(2, 1);
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        seed_nutrient(&mut ws, 0, 1, 80.0);
        *ws.civ_state.get_mut(0).expect("c0") = CivState {
            phase: CivPhase::Mature,
            institutions: CivBand::Developed,
            cohesion: CivBand::Developed,
            complexity: CivBand::Developed,
            ..CivState::EMPTY
        };
        let before = ws.conserved_arm_magnitudes();
        let (s1, _) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0xA12C, 1)).expect("step closes");
        // The scalars were written (non-vacuity).
        assert_eq!(s1.civ_state[0].surplus_reserve, SurplusReserveBand::Surplus);
        // No NEW arm appeared and the SET of conserved arms is identical (same invariants, same order).
        let after = s1.conserved_arm_magnitudes();
        assert_eq!(
            before.len(),
            after.len(),
            "no new conserved arm was added (the 9 P0/P1 invariants only)"
        );
        for ((i_b, _), (i_a, _)) in before.iter().zip(after.iter()) {
            assert_eq!(
                i_b, i_a,
                "the conserved-arm invariant set + order is byte-identical"
            );
        }
    }

    // =====================================================================================================
    // R5 (M7E-CIV-EMERGENCE) — the FINAL emergence-ladder rung: civilization emergence from a sustained
    // surplus over a mind-bearing cohort. The hazard mirrors R4 (closed-form leaky accumulator, additive
    // behind the lever, sub-step invariant, neutral byte-identical). The OD-4 seam closes `home_cell`.
    // =====================================================================================================

    /// Build a SINGLE-cell world that is mind-bearing, surplus, and has a positive density co-factor, with
    /// the R5 levers raised to the given `rate`. Cell 0 is the home of a Dormant civ-emergence draw. The
    /// EMERGENCE surplus proxy is the per-cell `gpp` (the POPULATED productivity signal — D-094 GAP A
    /// re-wired the emergence read off the always-empty `nutrient()`, D-093), so `surplus` is set as cell
    /// 0's `gpp` (well above the GPP-scale maintenance floor). The floor/scale lever mirrors carry the
    /// provisional GPP-scale values (0.19/0.05).
    fn emergence_world(rate: f64, mind: MindType, surplus: f64) -> WorldState {
        // 2 cells (the historical donor shape); cell 0 is the emergence target.
        let mut ws = WorldState::with_dims(2, 0);
        ws.seed_lineage_population(0, LIVE_SLOT, 1000.0); // a dense focal cohort (density co-factor open).
        ws.gpp[0] = surplus; // cell 0 GPP = the surplus proxy (>> the 0.19 GPP-scale maintenance floor).
        ws.mind_type[0] = mind;
        ws.civ_emergence_rate = rate;
        ws.civ_surplus_accumulator_drain = 1.0e-2; // the provisional R5 drain (finite ceiling r̄/λ).
        ws.civ_density_secondary_threshold = 0.4; // the provisional density floor (1000 >> 0.4 ⇒ open).
        ws.civ_emergence_maintenance_floor = 0.19; // the provisional GPP-scale floor (re-wired proxy).
        ws.civ_emergence_surplus_scale = 0.05; // the provisional GPP-scale saturation scale.
        ws
    }

    #[test]
    fn civ_emergence_purpose_tag_is_six_and_distinct() {
        // The R5 draw tag is the next free index after CIV_SOCIAL_MORTALITY (no draw-schema bump — the
        // emergence set was reserved at draw_schema_version == 2). Distinct from all reserved tags.
        assert_eq!(CIV_EMERGENCE, 6);
        for t in [
            CIV_INFLUENCE,
            CIV_TRADE_WAR,
            CIV_COLLAPSE,
            CIV_SUCCESSION,
            CIV_PROMOTION,
            CIV_SOCIAL_MORTALITY,
        ] {
            assert_ne!(
                t, CIV_EMERGENCE,
                "CIV_EMERGENCE distinct from every reserved tag"
            );
        }
    }

    #[test]
    fn civ_emergence_hazard_is_sub_step_refinement_invariant() {
        // AC-MR-00: because the accumulator is `accumulate`'s exact `dA/dt = r̄ − λA` solution for a FIXED
        // committed source, integrating a span as 1× vs 4× vs 16× sub-steps agrees to ε_tol — a memoryless
        // per-step Bernoulli would NOT (it would get n_sub firing opportunities). Hold the source fixed
        // (rate/gain/cofactor/gate/drain constant) and advance the SAME committed accumulator over equal
        // total time at three refinements; the closed-form value must match to ε_tol. Mirrors the R4 test.
        let a0 = 0.123_f64;
        let rate = 1.0e-3;
        let surplus_gain = 0.5;
        let cofactor = 1.0;
        let gate = 1.0;
        let drain = 1.0e-2;
        let total_dt = 1.0;
        // Reference: ONE step over the full span.
        let one =
            civ_emergence_hazard_step(a0, rate, surplus_gain, cofactor, gate, drain, total_dt);
        // Compose n sub-steps of dt = total/n, carrying the accumulator forward (FIXED source per L48).
        let compose = |n: u32| {
            let dt = total_dt / f64::from(n);
            let mut a = a0;
            for _ in 0..n {
                a = civ_emergence_hazard_step(a, rate, surplus_gain, cofactor, gate, drain, dt);
            }
            a
        };
        let four = compose(4);
        let sixteen = compose(16);
        // ε_tol over the accumulator MAGNITUDE with the established `.max(1e-12)` floor (SYMMETRIC with the
        // R3/R4 sub-step tests — a bare `epsilon_tolerance` of a single tiny value can round to 0).
        let mag = one.abs().max(four.abs()).max(sixteen.abs());
        let tol = epsilon_tolerance(&[mag], 2).max(1e-12);
        assert!(
            (one - four).abs() <= tol && (one - sixteen).abs() <= tol,
            "civ-emergence accumulator sub-step invariant (1×={one}, 4×={four}, 16×={sixteen}, tol={tol})"
        );
    }

    #[test]
    fn civ_emergence_neutral_lever_is_byte_identical_and_emerges_no_civ() {
        // OD-7 (D-075): at `civ_emergence_rate == 0` (every `with_dims` world) the PHASE-4 overlay
        // early-returns — no accumulator touched, no new-tag draw consumed, no civ emerges, n_civ
        // unchanged, the conserved arms byte-identical. Drive a world that WOULD emerge at a positive rate
        // (mind-bearing + surplus + dense) but with the rate at the neutral 0 (a Dormant civ already
        // present, to stress the byte-identity). The rate stays the with_dims default 0.0.
        let ws = {
            let mut w = WorldState::with_dims(2, 1);
            w.seed_lineage_population(0, LIVE_SLOT, 1000.0);
            seed_nutrient(&mut w, 0, 1, 200.0);
            w.mind_type[0] = MindType::Solitary;
            w
        };
        let before_arms = ws.conserved_arm_magnitudes();
        let before_n_civ = ws.n_civ;
        let before_haz: Vec<u64> = ws
            .civ_emergence_hazard
            .iter()
            .map(|h| h.to_bits())
            .collect();

        let (next, _e) =
            step_with(&ws, &schedule(1), &civ_only(), run_ctx(0x5E1F, 1)).expect("neutral step");

        assert_eq!(
            next.n_civ, before_n_civ,
            "no civ emerges at the neutral rate"
        );
        let after_haz: Vec<u64> = next
            .civ_emergence_hazard
            .iter()
            .map(|h| h.to_bits())
            .collect();
        assert_eq!(
            after_haz, before_haz,
            "the emergence accumulator stays genesis-zero (byte-identical) at the neutral lever"
        );
        // The conserved arms are byte-identical (NF-2): same set, same order, same bits.
        let after_arms = next.conserved_arm_magnitudes();
        assert_eq!(before_arms.len(), after_arms.len(), "no new conserved arm");
        for ((inv_before, mags_before), (inv_after, mags_after)) in
            before_arms.iter().zip(after_arms.iter())
        {
            assert_eq!(
                inv_before, inv_after,
                "conserved-arm invariant set + order byte-identical"
            );
            let bits_before: Vec<u64> = mags_before.iter().map(|x| x.to_bits()).collect();
            let bits_after: Vec<u64> = mags_after.iter().map(|x| x.to_bits()).collect();
            assert_eq!(
                bits_before, bits_after,
                "conserved-arm magnitudes byte-identical (NF-2)"
            );
        }

        // (c) LOAD-BEARING witness (mirrors R4's `r4_neutral_lever_is_byte_identical_no_new_route_fires`
        // live-rate control): the neutral early-return is only meaningful if the SAME mind-bearing /
        // surplus / dense cohort, with the rate lever LIVE, would actually emerge a civ. Flip the rate to
        // the unit-demonstration 0.5 and assert the accumulator advances above 0 AND a civ emerges — so the
        // rate-0 inertness above is the early-return SUPPRESSING an otherwise-firing route, not a vacuous
        // no-op. If the neutral guard were deleted, the accumulator at rate 0 would still be untouched only
        // because the source is 0; this witness pins that the route is genuinely live at a positive rate.
        let live = emergence_world(0.5, MindType::Solitary, 200.0);
        let mut cur = live;
        let mut emerged = false;
        for tick in 1..=8 {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0x5E1F, tick))
                .expect("live step");
            assert!(
                next.civ_emergence_hazard.iter().any(|h| *h > 0.0),
                "the emergence accumulator advances above 0 at the LIVE rate (tick {tick})"
            );
            if next.n_civ > cur.n_civ {
                emerged = true;
                break;
            }
            cur = next;
        }
        assert!(
            emerged,
            "with the rate lever LIVE the SAME qualifying cohort DOES emerge a civ — so the rate-0 \
             inertness above is the early-return at work, not a vacuous test"
        );
    }

    #[test]
    fn civ_emerges_only_on_a_mind_bearing_surplus_cohort() {
        // The R5 route fires ONLY on a MIND-BEARING SURPLUS cell. Three controls vs the positive case:
        //   (a) mind-bearing + surplus + dense, rate > 0 ⇒ a civ EVENTUALLY emerges (n_civ grows, Dormant).
        //   (b) NON-mind cell (mind_type None) ⇒ NO emergence (the gate is shut — source 0).
        //   (c) LOW-surplus cell (at subsistence, ≤ maintenance floor) ⇒ NO emergence (surplus gain 0).
        // Run enough steps for the accumulator to cross a draw at a generous rate.
        let rate = 0.5; // generous so the accumulator crosses within a few steps (a UNIT demonstration).

        // (a) positive: mind-bearing, surplus well above the maintenance floor, dense.
        let pos = emergence_world(rate, MindType::Solitary, 200.0);
        let mut cur = pos;
        let mut emerged = false;
        for tick in 1..=8 {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xE13E, tick))
                .expect("emergence step");
            if next.n_civ > cur.n_civ {
                emerged = true;
                // The newly emerged civ is Dormant + homed at the emergence cell (cell 0).
                let new_idx = next.n_civ - 1;
                assert_eq!(
                    next.civ_state[new_idx].phase,
                    CivPhase::Dormant,
                    "the emerged civ slot is Dormant (the activation machine rises it next step)"
                );
                assert_eq!(
                    next.civ_home_cell(new_idx),
                    Some(0),
                    "the emerged civ is homed at the cell it emerged on (cell 0)"
                );
                break;
            }
            cur = next;
        }
        assert!(
            emerged,
            "a mind-bearing surplus cohort eventually emerges a civilization"
        );

        // (b) NON-mind cell ⇒ no emergence ever (the mind gate is shut).
        let no_mind = emergence_world(rate, MindType::None, 200.0);
        let mut cur = no_mind;
        for tick in 1..=8 {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xE13E, tick))
                .expect("no-mind step");
            assert_eq!(
                next.n_civ, 0,
                "a NON-mind cell never emerges a civ (gate shut)"
            );
            cur = next;
        }

        // (c) LOW-surplus cell (gpp 0 ⇒ at/below the GPP-scale maintenance floor) ⇒ no emergence. The
        // floor/scale mirrors carry the with_dims GPP-scale defaults (0.19/0.05), so gpp 0 < 0.19 ⇒
        // surplus gain 0 (D-094 GAP A — the emergence proxy now reads gpp, not the empty nutrient).
        let mut low = WorldState::with_dims(2, 0);
        low.seed_lineage_population(0, LIVE_SLOT, 1000.0);
        low.mind_type[0] = MindType::Solitary;
        low.civ_emergence_rate = rate;
        low.civ_surplus_accumulator_drain = 1.0e-2;
        low.civ_density_secondary_threshold = 0.4;
        // gpp stays genesis 0 ⇒ surplus gain 0.
        let mut cur = low;
        for tick in 1..=8 {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xE13E, tick))
                .expect("low-surplus step");
            assert_eq!(
                next.n_civ, 0,
                "a low-surplus (subsistence) cell never emerges a civ (surplus gain 0)"
            );
            cur = next;
        }
    }

    #[test]
    fn emerged_dormant_civ_activates_via_the_existing_machine_next_step() {
        // The R5 phase only ALLOCATES a Dormant slot; the EXISTING Dormant->Rising machine (resolve_civ_
        // layer) rises it the NEXT step once its home cohort persists (`home_has_cohort`). No new
        // activation code. Emerge a civ, then run one more step and assert the Dormant->Rising edge.
        let rate = 0.5;
        let start = emergence_world(rate, MindType::Solitary, 200.0);
        // Step until a civ emerges (Dormant).
        let mut cur = start;
        let mut tick = 1u64;
        loop {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xAC71, tick))
                .expect("emerge step");
            tick += 1;
            if next.n_civ > 0 {
                assert_eq!(
                    next.civ_state[next.n_civ - 1].phase,
                    CivPhase::Dormant,
                    "freshly emerged ⇒ Dormant"
                );
                cur = next;
                break;
            }
            cur = next;
            assert!(tick < 16, "a civ should emerge within the budget");
        }
        // The emerged civ's home cell (cell 0) carries a standing cohort (seeded 1000), so the activation
        // machine rises it the next step (Dormant -> Rising).
        let new_idx = cur.n_civ - 1;
        let (after, _e2) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0xAC71, tick))
            .expect("activation step");
        assert_eq!(
            after.civ_state[new_idx].phase,
            CivPhase::Rising,
            "the EXISTING Dormant->Rising machine rose the emerged civ next step (no new activation code)"
        );
    }

    /// A civ-PERSISTENCE probe world (M75-CIV-PERSISTENCE, D-101): a small grid whose home cell carries
    /// a dense focal cohort + a REALISTIC populated gpp (~0.2, the census-sustained band) but an EMPTY
    /// `nutrient()` reservoir (genesis-zero, untouched by the civ-only engine set — the bug condition the
    /// COLLAPSE-side `home_resource` reads). The civ levers are the CIV-RICH band (rate ≤ 0.005, density
    /// threshold 0.05) so a civ emerges EARLY; `collapse_gpp_scale` is the A2 lever under test (NEUTRAL
    /// 0.0 ⇒ home_resource ≡ 0 ⇒ Exhausted ⇒ fast collapse; civ-rich 100.0 ⇒ home_resource ≈ gpp·100 ≈
    /// 20 ∈ [DEFICIT 10, SURPLUS 50) ⇒ Stable ⇒ survives).
    fn persistence_probe_world(collapse_gpp_scale: f64) -> WorldState {
        let mut ws = WorldState::with_dims(2, 0);
        ws.seed_lineage_population(0, LIVE_SLOT, 1000.0); // dense focal cohort (density co-factor open).
        ws.gpp[0] = 0.2; // REALISTIC census-sustained gpp (NOT the unit-demo 200) — the home resource source.
        ws.mind_type[0] = MindType::Solitary;
        // (#39) Seed a HEALTHY mineral stock so this RESOURCE-persistence probe isolates the resource axis.
        // The deepened collapse trigger (the multi-pressure `assess.compounding` model) now reads the TRUE
        // per-cell `mineral_stocks`, whose genesis-zero default (untracked in this civ-only harness — geology
        // never runs here, though the real census populates it) the model legitimately scores as MAXIMAL
        // mineral-depletion pressure. Left untracked, that artifact would compound with the civ's transient
        // early-formative low cohesion and collapse the civ-rich civ regardless of its survivable food base —
        // confounding THIS probe's claim (the `collapse_gpp_scale` A2 lever makes the RESOURCE status
        // survivable). Seeding a healthy stock (> the 0.2 mineral-pressure edge) keeps the mineral axis quiet
        // so the probe tests resource-persistence in isolation; the NEUTRAL arm still collapses via the
        // clear-cut resource-Exhaustion driver (mineral-independent), so its expectation is unchanged.
        for c in 0..ws.n_cells {
            ws.mineral_stocks[c] = 1.0;
        }
        // CIV-RICH levers (mirror `ConstantsTable::civ_rich`): a SMALL rate (≤ 0.005, L115) so a civ
        // emerges EARLY without saturating n_civ; the realized-band density threshold 0.05.
        ws.civ_emergence_rate = 5.0e-3;
        ws.civ_surplus_accumulator_drain = 1.0e-2;
        ws.civ_density_secondary_threshold = 0.05;
        ws.civ_emergence_maintenance_floor = 0.19; // the GPP-scale floor (gpp 0.2 > 0.19 ⇒ surplus gain > 0).
        ws.civ_emergence_surplus_scale = 0.05;
        // The A2 lever under test: the collapse-side gpp scale (0.0 neutral / 100.0 civ-rich).
        ws.civ_collapse_resource_gpp_scale = collapse_gpp_scale;
        ws
    }

    /// Drive the persistence probe at a given `collapse_gpp_scale` for `cap_ticks` and return
    /// `(founding_tick, collapse_tick)` of the FIRST emerged civ — `collapse_tick` is the macro-tick it
    /// first enters `Collapsing`, or `None` if it never collapses within the cap. EARLY-STOP bounded.
    fn run_persistence_probe(
        collapse_gpp_scale: f64,
        cap_ticks: u64,
    ) -> (Option<u64>, Option<u64>) {
        let mut cur = persistence_probe_world(collapse_gpp_scale);
        let mut founding_tick: Option<u64> = None;
        let mut collapse_tick: Option<u64> = None;
        for tick in 1..=cap_ticks {
            let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(0x9C1F, tick))
                .expect("persistence probe step closes");
            // Record the first civ's founding tick once it rises (founding_tick stamped at Dormant->Rising).
            if founding_tick.is_none() && next.n_civ > 0 {
                let ft = next.civ_state[0].founding_tick;
                if ft != FOUNDING_TICK_UNFOUNDED {
                    founding_tick = Some(u64::from(ft));
                }
            }
            // Record the first tick the founded civ enters Collapsing (its lifespan endpoint).
            if founding_tick.is_some()
                && collapse_tick.is_none()
                && next
                    .civ_state
                    .first()
                    .is_some_and(|c| matches!(c.phase, CivPhase::Collapsing))
            {
                collapse_tick = Some(tick);
            }
            cur = next;
        }
        (founding_tick, collapse_tick)
    }

    /// ★ M75-CIV-PERSISTENCE (D-101 — A1+A2) ACCEPTANCE PROBE: emerged civs EMERGE EARLY and PERSIST a
    /// normal tick span at the CIV-RICH lever set, where the NEUTRAL collapse-lever reproduces today's
    /// collapse-at-founding+2 (~2-3 tick lifespan). Small grid + small civ_rate + EARLY STOP (cap 50
    /// ticks) so it runs in milliseconds (NOT the O(n_civ²) saturated census, L115). Deterministic.
    #[test]
    fn m75_civ_persistence_civ_rich_emerges_early_and_persists() {
        // Cap big enough that the post-founding span we measure (~CAP - founding) is itself a substantial
        // tick count; still milliseconds (single civ, no n_civ saturation — NOT the O(n_civ²) census, L115).
        const CAP: u64 = 80;
        // A persistence span (post-founding ticks alive) that is unambiguously >> the founding+2 bug.
        const PERSIST_MIN: u64 = 20;

        // (A) NEUTRAL collapse lever (0.0): the collapse-side `home_resource` reads the EMPTY nutrient()
        // verbatim ⇒ Exhausted ⇒ the civ collapses ~2-3 ticks after founding (TODAY's behavior — the bug
        // the A2 lever completes the D-094 GAP-A re-wire for). The A1 density threshold (0.05) is already
        // civ-rich here, so a civ STILL EMERGES (A1 and A2 are independent) — it just collapses fast.
        let (founding_neutral, collapse_neutral) = run_persistence_probe(0.0, CAP);
        let founding_neutral =
            founding_neutral.expect("a civ emerges (A1 density threshold is civ-rich)");
        let collapse_neutral = collapse_neutral
            .expect("at the NEUTRAL collapse lever the civ collapses (home_resource ≡ 0)");
        let neutral_lifespan = collapse_neutral.saturating_sub(founding_neutral);
        println!(
            "M75 PERSISTENCE — NEUTRAL collapse lever (0.0): founding_tick = {founding_neutral}, \
             collapse_tick = {collapse_neutral}, lifespan = {neutral_lifespan} ticks (the bug: ~2-3)"
        );
        assert!(
            neutral_lifespan <= 4,
            "NEUTRAL lever must reproduce today's fast collapse (lifespan {neutral_lifespan} ticks, \
             expected the ~2-3 collapse-at-founding+2 bug)"
        );

        // (B) CIV-RICH collapse lever (100.0): the collapse-side `home_resource` reads the populated gpp
        // (0.2·100 = 20 ∈ [DEFICIT 10, SURPLUS 50)) ⇒ Stable ⇒ the civ does NOT collapse at founding+2.
        // The collapse lever does NOT affect EMERGENCE (a different cell read), so the civ-rich civ founds
        // at the SAME tick as the neutral one — the ONLY difference is its post-founding fate.
        let (founding_rich, collapse_rich) = run_persistence_probe(100.0, CAP);
        let founding_rich = founding_rich.expect("a civ emerges at the civ-rich lever set");
        println!(
            "M75 PERSISTENCE — CIV-RICH collapse lever (100.0): founding_tick = {founding_rich}, \
             collapse_tick = {collapse_rich:?} (cap {CAP})"
        );

        // (a) EMERGES EARLY (the diagnosis was "civs emerge ~never"): the civ founds WITHIN the bounded
        // run with comfortable room (≥ PERSIST_MIN ticks) to then persist. The A1 density threshold (0.05)
        // is what makes the hazard non-zero at all — at the old 0.4 the density cofactor ≡ 0 ⇒ hazard ≡ 0
        // ⇒ NO civ ever emerged at any rate (the A1 multiplicative-zero the civ-rich profile clears).
        assert!(
            founding_rich + PERSIST_MIN <= CAP,
            "CIV-RICH: the civ must emerge EARLY enough to leave room to persist (founding_tick \
             {founding_rich} + {PERSIST_MIN} <= {CAP}) — at the old density threshold 0.4 the cofactor ≡ 0 \
             and NO civ ever emerged"
        );

        // (b) PERSISTS a substantial span: it does NOT collapse at founding+2 — it survives ≥ PERSIST_MIN
        // ticks past founding (>> the neutral ~2-3). Either it never enters Collapsing within the cap (the
        // expected Stable-band outcome — `collapse_rich == None`), or (defensively) it lives far longer.
        let rich_lifespan =
            collapse_rich.map_or(CAP - founding_rich, |c| c.saturating_sub(founding_rich));
        println!(
            "M75 PERSISTENCE — CIV-RICH realized lifespan ≈ {rich_lifespan} ticks \
             (neutral was {neutral_lifespan}) — collapse {collapse_rich:?}"
        );
        assert!(
            rich_lifespan >= PERSIST_MIN && rich_lifespan > neutral_lifespan * 4,
            "CIV-RICH: the civ must PERSIST a substantial span (lifespan {rich_lifespan} >= {PERSIST_MIN} \
             AND >> neutral {neutral_lifespan}) — the A2 collapse-resource re-wire did not make \
             resource_status survivable"
        );
    }

    /// A STOCHASTIC-SEAM probe world (M75-STOCHASTIC-SEAMS, D-101): `n_pairs` SURPLUS exporter civs, each
    /// homed on its OWN distinct surplus cell at the BORDERLINE Nascent cohesion band (which DETERMINISTIC-
    /// ALLY wars — `is_war` base), each paired with a DEFICIT importer civ on its own distinct cell (so
    /// `trade_partner` finds a partner ⇒ the trade-vs-war branch is reached). With the seam lever NEUTRAL
    /// every exporter wars (deterministic cutoff); with the lever > 0 the per-civ `CIV_TRADE_WAR` draw
    /// FLIPS ~half of the borderline exporters to TRADE — the variety the probe demonstrates. Cells:
    /// exporter `k` at cell `2k` (surplus), importer at cell `2k+1` (deficit). Balancing on the last cell.
    fn seam_trade_war_world(n_pairs: usize, seam_strength: f64) -> WorldState {
        let n_cells = 2 * n_pairs + 1; // +1 balancing cell so the Phosphorus sum stays conserved.
        let n_civ = 2 * n_pairs;
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        // Per pair: a surplus exporter cell (60, > SURPLUS_THRESHOLD 50) and a deficit importer cell
        // (5, < DEFICIT_THRESHOLD 10). All drawn from the LAST (balancing) cell so the sum stays 0.
        let balance = n_cells - 1;
        for k in 0..n_pairs {
            seed_nutrient(&mut ws, 2 * k, balance, 60.0);
            seed_nutrient(&mut ws, 2 * k + 1, balance, 5.0);
        }
        for v in 0..n_civ {
            if let Some(s) = ws.civ_state.get_mut(v) {
                // Exporters (even index): Mature + Advanced institutions (developing + surplus-classified)
                // at the BORDERLINE Nascent cohesion (deterministic WAR). Importers (odd): plain developing.
                *s = if v % 2 == 0 {
                    CivState {
                        phase: CivPhase::Mature,
                        institutions: CivBand::Advanced,
                        cohesion: CivBand::Nascent, // borderline ⇒ deterministic war, seam-flippable
                        complexity: CivBand::Advanced,
                        ..CivState::EMPTY
                    }
                } else {
                    CivState {
                        phase: CivPhase::Rising,
                        institutions: CivBand::Developed,
                        cohesion: CivBand::Developed,
                        complexity: CivBand::Developed,
                        ..CivState::EMPTY
                    }
                };
            }
        }
        ws.civ_stochastic_seam_strength = seam_strength;
        ws
    }

    /// Count the cross-civ WAR beats emitted in one civ-only step (one per exporter that went to WAR).
    fn count_war_beats(evs: &[Event]) -> usize {
        evs.iter()
            .filter(|ev| {
                matches!(
                    ev,
                    Event::Beat(BeatKind {
                        archetype_label: CIV_WAR_BEAT_LABEL,
                        ..
                    })
                )
            })
            .count()
    }

    /// ★ M75-STOCHASTIC-SEAMS (D-101) VARIETY + DETERMINISM PROBE (the trade-vs-war seam). Demonstrates:
    /// (1) at the NEUTRAL seam lever every borderline-cohesion exporter wars (the uniform deterministic
    /// cutoff — all identical); (2) at the civ-rich seam lever (0.5) the per-civ `CIV_TRADE_WAR` draw
    /// SPLITS the SAME-cohesion exporters into a MIX of war + trade (variety — NOT all identical); (3) the
    /// SAME seed under civ-rich reproduces the SAME mix bit-for-bit (seed-addressed, NF-1 — deterministic,
    /// not random-each-run); (4) a DIFFERENT seed gives a (generally) different split (the variety is
    /// genuinely seed-addressed, not a fixed pattern). Bounded: a small grid, ONE step, no civ saturation.
    #[test]
    fn m75_stochastic_seams_trade_war_variety_and_seed_determinism() {
        const N_PAIRS: usize = 16; // 16 borderline exporters — enough to see a clear split.
        let sched = schedule(1);
        let civ = civ_only();

        // (1) NEUTRAL seam (0.0): every borderline Nascent exporter wars (deterministic cutoff) — NO draw
        // consumed, the uniform outcome. All N_PAIRS exporters emit a war beat; ZERO trade.
        let neutral = seam_trade_war_world(N_PAIRS, 0.0);
        let (_n_next, neutral_evs) = step_with(&neutral, &sched, &civ, run_ctx(0x5EA3, 1))
            .expect("neutral seam step closes");
        let neutral_wars = count_war_beats(&neutral_evs);
        println!("M75 SEAMS — NEUTRAL (0.0): {neutral_wars}/{N_PAIRS} exporters war (deterministic cutoff)");
        assert_eq!(
            neutral_wars, N_PAIRS,
            "at the neutral seam lever every borderline exporter wars (the uniform deterministic cutoff)"
        );

        // (2) CIV-RICH seam (0.5): the per-civ CIV_TRADE_WAR draw flips ~half of the SAME-cohesion
        // exporters to TRADE ⇒ a genuine MIX (some war, some trade) — the per-civ variety. Strictly
        // BETWEEN 0 and N_PAIRS (not all-war, not all-trade) at this strength + civ count.
        let rich = seam_trade_war_world(N_PAIRS, 0.5);
        let (_r_next, rich_evs) =
            step_with(&rich, &sched, &civ, run_ctx(0x5EA3, 1)).expect("civ-rich seam step closes");
        let rich_wars = count_war_beats(&rich_evs);
        println!(
            "M75 SEAMS — CIV-RICH (0.5), seed 0x5EA3: {rich_wars}/{N_PAIRS} war, \
             {}/{N_PAIRS} trade (per-civ variety)",
            N_PAIRS - rich_wars
        );
        assert!(
            rich_wars > 0 && rich_wars < N_PAIRS,
            "the seam SPLITS same-cohesion exporters into a MIX of war ({rich_wars}) + trade \
             ({}) — NOT the uniform deterministic cutoff",
            N_PAIRS - rich_wars
        );

        // (3) SAME seed under civ-rich reproduces the SAME mix bit-for-bit (seed-addressed, NF-1 — the
        // variety is DETERMINISTIC given the seed, NOT random-each-run).
        let rich_again = seam_trade_war_world(N_PAIRS, 0.5);
        let (_r2, rich_evs_again) = step_with(&rich_again, &sched, &civ, run_ctx(0x5EA3, 1))
            .expect("civ-rich seam re-run closes");
        assert_eq!(
            count_war_beats(&rich_evs_again),
            rich_wars,
            "the SAME seed under civ-rich reproduces the SAME war/trade split (seed-addressed, NF-1)"
        );

        // (4) a DIFFERENT seed gives a (generally) different split — the variety is genuinely seed-keyed,
        // not a fixed pattern. (A small chance two seeds coincide; the assert is on inequality of the
        // PER-CIV pattern via the count, which differs with overwhelming probability at N_PAIRS=16.)
        let rich_other_seed = seam_trade_war_world(N_PAIRS, 0.5);
        let (_r3, other_evs) = step_with(&rich_other_seed, &sched, &civ, run_ctx(0xBEEF, 1))
            .expect("civ-rich other-seed step closes");
        let other_wars = count_war_beats(&other_evs);
        println!(
            "M75 SEAMS — CIV-RICH (0.5), seed 0xBEEF: {other_wars}/{N_PAIRS} war (a different \
             seed-addressed split)"
        );
        assert!(
            other_wars > 0 && other_wars < N_PAIRS,
            "the second seed also yields a MIX (variety is seed-addressed across the ensemble)"
        );
    }

    /// A STOCHASTIC-SEAM COLLAPSE probe world (M75-STOCHASTIC-SEAMS, D-101): `n_civ` developing civs each
    /// homed on its OWN distinct DEFICIT cell (resource ∈ (EXHAUSTION_FLOOR 1, DEFICIT_THRESHOLD 10)) at
    /// the BORDERLINE Nascent cohesion — the marginal "stressed-but-not-doomed" collapse driver the seam
    /// modulates. At the NEUTRAL lever every such civ collapses deterministically; with the lever > 0 the
    /// per-civ `CIV_COLLAPSE` draw REPRIEVES ~half of them this step (collapse-timing variety). Each civ at
    /// cell `k` (deficit 5); the last cell balances the Phosphorus sum.
    fn seam_collapse_world(n_civ: usize, seam_strength: f64) -> WorldState {
        let n_cells = n_civ + 1;
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            ws.seed_lineage_population(c, LIVE_SLOT, 100.0);
        }
        let balance = n_cells - 1;
        for k in 0..n_civ {
            // Deficit (5 ∈ (1, 10)) ⇒ ResourceStatus::Deficit — the borderline collapse driver (NOT
            // Exhausted, which would be the clear-cut deterministic driver the seam does NOT modulate).
            seed_nutrient(&mut ws, k, balance, 5.0);
            if let Some(s) = ws.civ_state.get_mut(k) {
                // Committed cohesion DEVELOPED: under a Deficit `evolve_institutions` erodes it ONE band
                // (Developed -> Nascent), so the post-evolution `state.cohesion` is Nascent at the
                // `drive_collapse` check ⇒ the BORDERLINE driver (Deficit + Nascent — the seam-modulated
                // marginal case). A committed Nascent would erode to None (the clear-cut, un-modulated
                // driver), so we start one band higher to LAND on the borderline.
                *s = CivState {
                    phase: CivPhase::Rising, // developing ⇒ collapse-assessed
                    institutions: CivBand::Developed,
                    cohesion: CivBand::Developed,
                    complexity: CivBand::Developed,
                    ..CivState::EMPTY
                };
            }
        }
        ws.civ_stochastic_seam_strength = seam_strength;
        ws
    }

    /// Count the civs that entered `Collapsing` in one civ-only step.
    fn count_collapsing(ws: &WorldState) -> usize {
        ws.civ_state
            .iter()
            .take(ws.n_civ)
            .filter(|c| matches!(c.phase, CivPhase::Collapsing))
            .count()
    }

    /// ★ M75-STOCHASTIC-SEAMS (D-101) COLLAPSE-SEAM VARIETY + DETERMINISM PROBE. Demonstrates: (1) at the
    /// NEUTRAL lever every borderline-deficit Nascent civ collapses (the uniform deterministic onset); (2)
    /// at the civ-rich lever (0.5) the per-civ `CIV_COLLAPSE` draw REPRIEVES some this step ⇒ a MIX of
    /// collapsed + still-standing (collapse-TIMING variety); (3) the same seed reproduces the same mix
    /// (seed-addressed, NF-1). Bounded: small grid, ONE step.
    #[test]
    fn m75_stochastic_seams_collapse_variety_and_seed_determinism() {
        const N_CIV: usize = 16;
        let sched = schedule(1);
        let civ = civ_only();

        // (1) NEUTRAL (0.0): every borderline civ collapses this step (deterministic onset, NO draw).
        let neutral = seam_collapse_world(N_CIV, 0.0);
        let (n_next, _e) = step_with(&neutral, &sched, &civ, run_ctx(0xC07A, 1))
            .expect("neutral collapse step closes");
        let neutral_collapsed = count_collapsing(&n_next);
        println!(
            "M75 SEAMS COLLAPSE — NEUTRAL (0.0): {neutral_collapsed}/{N_CIV} collapse (deterministic onset)"
        );
        assert_eq!(
            neutral_collapsed, N_CIV,
            "at the neutral lever every borderline-deficit civ collapses (the uniform deterministic onset)"
        );

        // (2) CIV-RICH (0.5): the per-civ CIV_COLLAPSE draw reprieves some this step ⇒ a MIX.
        let rich = seam_collapse_world(N_CIV, 0.5);
        let (r_next, _e) = step_with(&rich, &sched, &civ, run_ctx(0xC07A, 1))
            .expect("civ-rich collapse step closes");
        let rich_collapsed = count_collapsing(&r_next);
        println!(
            "M75 SEAMS COLLAPSE — CIV-RICH (0.5): {rich_collapsed}/{N_CIV} collapse this step, \
             {} reprieved (timing variety)",
            N_CIV - rich_collapsed
        );
        assert!(
            rich_collapsed > 0 && rich_collapsed < N_CIV,
            "the seam SPLITS same-band civs into collapsed ({rich_collapsed}) + reprieved ({}) — \
             collapse-timing variety, NOT the uniform deterministic onset",
            N_CIV - rich_collapsed
        );

        // (3) same seed reproduces the same mix (seed-addressed, NF-1).
        let rich_again = seam_collapse_world(N_CIV, 0.5);
        let (r2, _e) = step_with(&rich_again, &sched, &civ, run_ctx(0xC07A, 1))
            .expect("civ-rich collapse re-run closes");
        assert_eq!(
            count_collapsing(&r2),
            rich_collapsed,
            "the SAME seed reproduces the SAME collapse split (seed-addressed, NF-1)"
        );
    }

    #[test]
    fn emergence_and_collapse_key_off_opposite_cell_states_no_funnel() {
        // L2231-2234 distinctness: emergence reads SURPLUS (plenty); collapse reads density-at-capacity /
        // resource EXHAUSTION (famine). This is a WHITE-BOX test on the pure source shapers + the
        // `resource_status` bands ONLY: it asserts the surplus-drive and the collapse-trigger key on
        // DISJOINT resource-status bands (Surplus vs Exhausted). It does NOT step an actually-emerged civ
        // through a collapse assessment — a freshly-emerged civ is Dormant and is not collapse-assessed
        // until risen (that rise/no-immediate-fall edge is covered by the activation/emergence step tests),
        // so the claim here is band-disjointness, not an end-to-end no-funnel run.
        //
        // (1) The emergence surplus gain (now keyed on GPP against the promoted floor/scale levers, D-094
        //     GAP A) is strictly POSITIVE only above the maintenance floor and ZERO at subsistence — the
        //     OPPOSITE end from the collapse trigger. Use the provisional GPP-scale floor/scale (0.19/0.05).
        let floor = 0.19_f64; // the provisional civ_emergence_maintenance_floor (GPP scale).
        let scale = 0.05_f64; // the provisional civ_emergence_surplus_scale (GPP scale).
        assert_eq!(
            civ_emergence_surplus_gain(0.0, floor, scale).to_bits(),
            0.0_f64.to_bits(),
            "subsistence (gpp 0) ⇒ surplus gain 0 (no emergence)"
        );
        assert_eq!(
            civ_emergence_surplus_gain(floor, floor, scale).to_bits(),
            0.0_f64.to_bits(),
            "exactly at the maintenance floor ⇒ surplus gain 0 (no surplus yet)"
        );
        assert!(
            civ_emergence_surplus_gain(floor + 0.05, floor, scale) > 0.0,
            "above the maintenance floor ⇒ positive surplus gain (emergence drive)"
        );
        // (2) The collapse trigger keys on the SEPARATE civ-addressed `nutrient()` `resource_status`
        //     (UNCHANGED, Phosphorus scale): a cell >= SURPLUS_THRESHOLD is `ResourceStatus::Surplus`,
        //     which the collapse trigger NEVER fires on (it fires only on Exhausted / Deficit-with-low-
        //     cohesion). The emergence proxy (gpp) and the collapse proxy (nutrient) are now DISTINCT
        //     populated/committed reads (the no-funnel distinctness D-094 GAP A preserves).
        let surplus_resource = SURPLUS_THRESHOLD + 100.0;
        assert!(
            matches!(resource_status(surplus_resource), ResourceStatus::Surplus),
            "the emergence band is the Surplus status"
        );
        // Below the exhaustion floor is the collapse status — disjoint from Surplus.
        assert!(
            matches!(resource_status(EXHAUSTION_FLOOR), ResourceStatus::Exhausted),
            "the collapse band is the Exhausted status (the OPPOSITE cell state)"
        );
        // (3) DENSITY is a NECESSARY co-factor, NOT the trigger: with surplus + mind but density BELOW the
        //     threshold the source is gated shut (cofactor 0) so no emergence accrues; raising density
        //     opens it. This proves density gates whether the surplus CONVERTS, but plenty is what fires.
        assert_eq!(
            civ_emergence_density_cofactor(0.0, 0.4).to_bits(),
            0.0_f64.to_bits(),
            "below the density floor ⇒ co-factor 0 (surplus cannot convert)"
        );
        assert!(
            civ_emergence_density_cofactor(1.0, 0.4) > 0.0,
            "above the density floor ⇒ co-factor open (the necessary breeding population)"
        );
    }

    #[test]
    fn civ_emergence_is_deterministic_in_seed() {
        // NF-1: the SAME seed ⇒ identical n_civ + civ_home_cell after an emergence run; a DIFFERENT seed
        // may differ (the draw genuinely gates). Run the SAME world twice at one seed → bit-identical.
        let rate = 0.5;
        let run = |seed: u64| {
            let mut cur = emergence_world(rate, MindType::Solitary, 200.0);
            for tick in 1..=6 {
                let (next, _e) = step_with(&cur, &schedule(1), &civ_only(), run_ctx(seed, tick))
                    .expect("det step");
                cur = next;
            }
            (cur.n_civ, cur.civ_home_cell.clone())
        };
        let (n_first, home_first) = run(0x5EED);
        let (n_second, home_second) = run(0x5EED);
        assert_eq!(n_first, n_second, "same seed ⇒ identical n_civ");
        assert_eq!(
            home_first, home_second,
            "same seed ⇒ identical civ_home_cell"
        );
    }

    #[test]
    fn home_cell_reads_committed_field_byte_identically() {
        // OD-4 seam: for a world built the OLD way (`with_dims`, n_civ > 0), `home_cell` must equal the old
        // `civ % n_cells` fold for EVERY pre-existing civ — the seam closure is a NO-OP. And an emerged
        // civ's home_cell equals the cell it emerged at (the committed field is the single source of truth).
        let n_cells = 5usize;
        let n_civ = 7usize;
        let ws = WorldState::with_dims(n_cells, n_civ);
        for civ in 0..n_civ {
            assert_eq!(
                home_cell(&ws.civ_home_cell, civ, n_cells),
                Some(civ % n_cells),
                "the OD-4 seam is a no-op for pre-existing civ {civ} (home == civ % n_cells)"
            );
        }
        // A 0-cell world ⇒ None (total / bounds-safe).
        let zero = WorldState::with_dims(0, 3);
        assert_eq!(home_cell(&zero.civ_home_cell, 0, 0), None, "0-cell ⇒ None");
        // An emerged civ is homed at its emergence cell.
        let mut grow = WorldState::with_dims(n_cells, 0);
        let idx = grow.emerge_civilization(3).expect("emerge at cell 3");
        assert_eq!(
            home_cell(&grow.civ_home_cell, idx, grow.n_cells),
            Some(3),
            "an emerged civ's home_cell equals the cell it emerged at"
        );
    }
}
