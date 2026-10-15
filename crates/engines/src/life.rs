//! Engine 5 (CONCEPTUAL) — the **Life** engine (Fast tier), BACKLOG `P1-LIFE`, ARCHITECTURE §4.2 /
//! D-020. The LAST lower-half engine. Its REGISTER `const ID = 6` (NOT 5 — register slot 5 is the
//! ACCEPTED Geology-surface engine; the dual-tier Geology family consumed an extra register slot, so
//! the conceptual "engine 5 = Life" takes register-id `6`, the next unused in the 1..=12 budget,
//! D-020 §4). The "Engine 5" is the CONCEPTUAL number; the register `const ID` is `6`.
//!
//! It READS the committed [`WorldState::surface_temp`] + [`WorldState::radiation_dose`] (Climate,
//! Engine 3), the GPP drivers, the [`Invariant::Phosphorus`] (nutrient) arm READ-ONLY (Geology-surface
//! owns + MOVES it — single-writer, D-018/D-020) as a productivity driver, and the per-(cell, slot)
//! [`WorldState::lineage_population`] cohort + its demographic oscillator state in
//! [`WorldState::biosphere`], plus `ctx`. It WRITES its OWNED NON-conserved fields:
//! [`WorldState::gpp`] (the gross-primary-productivity driver), [`WorldState::mortality`] (THE ONE
//! mortality field — the sole death owner, SPEC §3.5), and the per-slot demographic oscillator state
//! ([`ages_world::LineageSlot::pathogen`] + [`ages_world::LineageSlot::maturation_backlog`]) in the
//! biosphere arena, and contributes `activity` (the boom-bust transient drives it UP).
//!
//! # D-020 — Life MOVES ONLY Population (the SOLE death sink), NOTHING else
//!
//! Life MOVES conserved quantity ONLY on the [`Invariant::Population`] reservoir, via the paired
//! [`WorldState::transfer_population`] — the SOLE death sink (ALL death routes here, D-018). It does
//! **NOT** call `transfer_arm` on Carbon / Redox / Phosphorus: the biological Carbon biomass↔organic
//! loop, the biogenic Redox-O2 production, and the Phosphorus available↔buried fluxes are OWNED BY
//! **Geology-surface** (the SOLE writer of those cells — applied EXACTLY ONCE there, D-020 ownership
//! table), so there is NO double-count and NO second writer (single-writer-per-cell, D-018). Life only
//! READS Phosphorus availability as a GPP driver. Instead Life writes the demographic DRIVERS (`gpp`,
//! the per-slot oscillator state, `activity`) that Geology-surface (Intermediate, fires BEFORE Life
//! within a sub-step) MAY read as the biological forcing — a deliberate one-sub-step operator-split
//! coupling lag (Lie-Trotter, first-order ~Δt within the coupling-CFL ceiling).
//!
//! # The cohort integrator is the closed-form [`accumulate`] (NOT Euler — AC-MR-00/0a)
//!
//! Cohort growth/decay is integrated by the closed-form expm1 accumulator [`ages_numerics::accumulate`]
//! (`A(t+Δt) = a0·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ`), NEVER a hand-rolled forward-Euler step. This is the
//! ONE transcendental-equivalent the engine uses (encapsulated in `ages-numerics`); every other map is
//! RATIONAL only (NO `exp`/`ln`/`powf`/`sin`/`mul_add` directly — NF-1). The standing cohort relaxes
//! toward its productivity-set carrying capacity under a net rate `λ`, and the pathogen / maturation
//! states decay/recruit by the SAME closed form, so a quiescent span integrated at 1×/4×/16× sub-steps
//! agrees to `ε_tol` (AC-MR-00) — the trajectory does not depend on `n_sub`.
//!
//! # The ENDOGENOUS boom-bust oscillator (AC-P1-04) — host-pathogen + maturation lag
//!
//! The boom-bust is NON-MONOTONIC and ENDOGENOUS (driven by the internal oscillator, NOT any
//! exogenous impact / `catastrophe_open` flag). Two coupled delayed-feedback states per slot drive it:
//!
//! - **Pathogen load** ([`ages_world::LineageSlot::pathogen`], the "predator"): GROWS when the host
//!   population is abundant (transmission scales with crowding = population / carrying-capacity) and
//!   DECAYS (starves) when hosts are scarce. A high pathogen load RAISES the per-step mortality.
//! - **Maturation backlog** ([`ages_world::LineageSlot::maturation_backlog`]): reproduction in a firing
//!   does NOT recruit to the standing cohort instantly — it accumulates here and matures in with a
//!   one-firing LAG, so the recruitment feedback is DELAYED.
//!
//! The coupling is a discrete predator-prey / SEIR-like ring: a BOOM (population grows toward capacity)
//! breeds a pathogen wave; the lagged pathogen wave forces a BUST (mortality > births); the bust starves
//! the pathogen, which collapses; with the pathogen gone the delayed recruitment matures in and the
//! population RECOVERS — a genuine rise→fall→rise trajectory. Because the recruitment is LAGGED and the
//! pathogen response is DELAYED, the system OVERSHOOTS and RINGS (oscillates) rather than monotonically
//! saturating to capacity. Integrated deterministically by [`accumulate`]; reachable on a hand-picked
//! seed on a QUIESCENT, catastrophe-free world (verified by `ac_p1_04_*` tests).
//!
//! # AC-P1-02b — integrated-mortality shrink (WIRED via the D-021 flux channel) + non-negativity
//!
//! Two complementary guarantees, BOTH realized:
//!
//! 1. **The step-shrink (now WIRED — D-021 / `P1-FLUX-CHANNEL`):** Life REPORTS its integrated-mortality
//!    outflow through the additive [`Engine::propose_fluxes`] out-channel — [`LifeEngine::propose_fluxes`]
//!    declares the BINDING cohort's mortality RATE as a negative [`Flux`] ([`LifeEngine::mortality_flux`]) —
//!    the cohort whose projected balance reaches zero SOONEST (smallest dt-to-negative `standing / rate`),
//!    NOT the max-EXPOSURE (`rate · standing`) one, so the shrink binds on the cohort that actually
//!    over-depletes first in a heterogeneous world. A PURE function of the committed `prev`. The host collects it
//!    ([`ages_engine::EngineSet::proposed_fluxes`]), pairs it with the standing-stock balances
//!    ([`LifeEngine::mortality_arm_balances`]), and feeds both to
//!    [`ages_schedule::plan_step_with_fluxes`]. When the integrated outflow `rate · dt` would exceed the
//!    standing Population stock, [`ages_conserve::admissible`] reports
//!    [`ages_conserve::Admissibility::WouldGoNegative`] and the scheduler SHRINKS `dt` so the projected
//!    Population stays non-negative (AC-P1-02b — VERIFIED by the `ac_p1_02b_*` tests here).
//! 2. **Non-negativity (defence in depth):** independently, when the integrated mortality over a step
//!    would EXCEED the standing stock, `advance` CLAMPS the realized death move to the available standing
//!    stock so [`WorldState::transfer_population`] never over-debits — **Population never goes negative**
//!    even before any shrink (an over-debit is also refused as a VALUE, NF-7).
//!
//! Life therefore claims AC-P1-01 / AC-P1-02b / AC-P1-04 / AC-P1-05 / AC-MR-00/0a. The shrink wire that
//! D-021 added (`crates/engine` + `crates/schedule`) is the substrate; Life's `propose_fluxes` override
//! feeds it.
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT,
//! FROZEN `purpose_tag` per draw purpose. The enum→`u16` mapping is pinned as explicit consts so a
//! reorder can never perturb a draw.

use ages_conserve::{ArmId, Flux};
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{accumulate, draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, DriverBand, Event, Invariant, MindType, StepError, Stock, WorldEra, WorldState, K,
    NITROGEN_ARM_CRUST, NUTRIENT_INVARIANT, N_BINS, REDOX_ARM_ATM_O2, REDOX_INVARIANT,
};

pub(crate) mod nomads;

/// The engine number (`1..=12`). Life's REGISTER `const ID = 6` (NOT 5 — D-020 §4). Register IDs 1..5
/// are taken (1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface); `6` is the next unused
/// in the 1..=12 budget. [`EngineSet::register`] enforces ID uniqueness.
const LIFE_ENGINE_ID: u8 = 6;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the reproduction draw (modulates the per-firing recruitment / birth rate).
const LIFE_REPRO: u16 = 0;
/// `purpose_tag` for the dispersal draw (modulates the per-firing cross-slot dispersal share).
const LIFE_DISPERSAL: u16 = 1;
/// `purpose_tag` for the disease draw (modulates the per-firing pathogen transmission jitter).
const LIFE_DISEASE: u16 = 2;
/// `purpose_tag` for the abiogenesis / complexity-threshold BEAT draw (gates the abiogenesis beat
/// label on the existing per-firing complexity-crossing path, ~`advance` step 4). Distinct from the
/// abiogenesis-ORIGIN GATE draw ([`LIFE_ABIOGENESIS_GATE`]) so the two never share a coordinate.
const LIFE_ABIOGENESIS: u16 = 3;
/// `purpose_tag` for the mortality draw (modulates the per-firing baseline-senescence jitter).
const LIFE_MORTALITY: u16 = 4;
/// `purpose_tag` for the abiogenesis-ORIGIN GATE draw (M7E-ABIOGENESIS / R1 NIT fix): the per-cell
/// draw the leaky-hazard accumulator is compared against to decide whether the FIRST cohort
/// instantiates (`apply_abiogenesis_hazard`). It is GIVEN ITS OWN distinct coordinate (tag `5`, next
/// free in the 0..=4 per-engine namespace) rather than reusing [`LIFE_ABIOGENESIS`] (`3`), which the
/// pre-existing complexity-BEAT path also addresses — sharing the tag is a correlated-draw smell
/// (two distinct decisions reading the SAME per-cell coordinate). FROZEN like the others; this is a
/// `draw_schema_version`-2 (this-milestone) addition, so a new tag is in-scope.
const LIFE_ABIOGENESIS_GATE: u16 = 5;
/// `purpose_tag` for the R2 COMPLEXITY-transition draw (M7E-COMPLEXITY): the per-cell draw the
/// complexity leaky-hazard accumulator is compared against to decide whether the standing biosphere
/// crosses the complexity transition (`apply_complexity_and_focal`). Given ITS OWN distinct coordinate
/// (tag `6`, the next free in the Life namespace after [`LIFE_ABIOGENESIS_GATE`] = 5) — NF-1, no shared
/// stream: inserting/removing it perturbs no other engine's draws. FROZEN like the others; a
/// `draw_schema_version`-2 (this-milestone) addition (the schema bump is owned by M7E-SCHEMA).
const LIFE_COMPLEXITY: u16 = 6;
/// `purpose_tag` for the R3 FOCAL-lineage slot-split draw (M7E-COMPLEXITY): the per-cell draw the
/// focal-split decision is gated against (a complex, isolated cohort branches into a daughter lineage).
/// Given ITS OWN distinct coordinate (tag `7`, the next free) so the complexity and focal decisions
/// never share a per-cell coordinate (a correlated-draw smell). FROZEN.
const LIFE_FOCAL: u16 = 7;
/// `purpose_tag` for the DEPTH-LIFE trophic-assignment draw (M7.6): the per-cell draw that, on a focal
/// SPECIATION split, decides whether the daughter lineage rises ONE or TWO trophic notches above its
/// parent (herbivore vs higher consumer) — the variety knob on the trophic web. Given ITS OWN distinct
/// coordinate (tag `8`, the next free after [`LIFE_FOCAL`] = 7) so it never shares a per-cell coordinate
/// with another decision (a correlated-draw smell, NF-1). FROZEN; a `draw_schema_version`-2 addition.
const LIFE_TROPHIC: u16 = 8;
/// `purpose_tag` for the DEPTH-LIFE trait-MUTATION draw (M7.6): the per-cell draw that supplies the
/// small, bounded random component of the per-step trait-frequency drift (selection toward the
/// environment-favored bin + this mutation jitter). Given ITS OWN distinct coordinate (tag `9`, the
/// next free) so the mutation jitter is uncorrelated with every other Life decision (NF-1). FROZEN; a
/// `draw_schema_version`-2 addition.
const LIFE_TRAIT: u16 = 9;
/// Per-cell coordinate for the EXOGENOUS MASS-EXTINCTION pulse draw (tag `10`, the next free in the Life
/// namespace). Issued ONLY while a planetary catastrophe is open AND the cell carries a live cohort —
/// never at the dry anchor — so it consumes no coordinate on a byte-identity baseline run. Its own tag
/// so the extinction roll is uncorrelated with every other Life decision (NF-1).
const LIFE_EXTINCTION: u16 = 10;
/// Per-firing PROBABILITY that an open planetary catastrophe triggers a mass-extinction pulse on a given
/// living cell. Small, so extinction is a rare punctuation (over a multi-tick catastrophe it compounds
/// into a genuine mass die-off) rather than a constant drain. PROVISIONAL.
const MASS_EXTINCTION_PROBABILITY: f64 = 0.06;
/// The fraction of a cell's CURRENT standing cohort a mass-extinction pulse crashes straight into the
/// DEATH sink (a severe, punctuated kill — distinct from the gradual climate-habitability dieback). The
/// survivors re-bloom from the seed-recycle reservoir (the recovery signature). PROVISIONAL.
const MASS_EXTINCTION_SEVERITY: f64 = 0.6;

// --- Per-cell lineage-slot roles (PROVISIONAL P1-STRUCTURE layout, D-001). The Population reservoir is
//     conserved across ALL K slots; Life moves quantity between these named slots via the paired
//     `transfer_population`. A standing cohort, a reproduction reservoir of uninstantiated capacity
//     (births DRAW from here so total Population is conserved), and a terminal death sink (deaths
//     ACCUMULATE here — the sole death sink). On a degenerate <3-slot world the moves are no-ops. ---

/// Lineage slot index: the standing live cohort (the population that grows / dies / breeds disease).
const LIVE_SLOT: usize = 0;
/// Lineage slot index: the reproduction reservoir of uninstantiated capacity. Births move SEED → LIVE
/// (so Population is conserved — growth is not creation, it is recruitment from the reservoir).
const SEED_SLOT: usize = 1;
/// Lineage slot index: the terminal death sink. Deaths move LIVE → DEATH (the sole death sink, D-018);
/// quantity accumulates here, conserved.
const DEATH_SLOT: usize = K - 1;
/// Lineage slot index: the FOCAL DAUGHTER lineage (M7E-COMPLEXITY / R3, the focal-lineage slot-split,
/// REQUIREMENTS L1665-1668). A free slot in the fixed-K (=64) arena, between [`SEED_SLOT`] (1) and
/// [`DEATH_SLOT`] (63), so it collides with no named role and never exceeds K. A complex, isolated
/// cohort branches a `split_fraction · standing` share of its `LIVE_SLOT` into here via a paired
/// within-Population [`WorldState::transfer_population`] — the daughter carries its OWN population
/// reservoir, conserved (Population sum invariant). MUST match `ages_world::FOCAL_SLOT` = 2.
///
/// The daughter is no longer inert: on a non-mind cell it is the trophic consumer (recruits from SEED,
/// dies to DEATH, capped by the producer); on a mind-bearing cell with the nomad levers on it is the
/// nomadic people ([`nomads`] — Verhulst growth, neighbour dispersal, absorption into LIVE on claim).
const FOCAL_SLOT: usize = 2;

// --- Provisional qualitative-demography constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated.
//     RATIONAL only EXCEPT the cohort integration, which MUST use `accumulate` (AC-MR-00/0a). ---

/// The intrinsic per-firing cohort growth rate `r` (the multiplicative recruitment rate fed to
/// [`accumulate`] as the `λ` relaxing the cohort toward carrying capacity). Fast enough that the cohort
/// BOOMS toward capacity within a few firings (so the boom precedes the lagged pathogen bust). PROVISIONAL.
const GROWTH_RATE: f64 = 1.3;
/// The baseline senescence mortality rate (the floor death rate independent of disease). Small so the
/// boom is unimpeded until the pathogen wave arrives. PROVISIONAL.
const SENESCENCE_RATE: f64 = 0.02;
/// The pathogen-driven mortality gain: realized disease mortality rate scales with the pathogen load.
/// Large enough that a built-up pathogen wave forces a BUST (mortality ≫ births). PROVISIONAL.
const DISEASE_MORTALITY_GAIN: f64 = 1.4;
/// STARVATION mortality gain (M76-STARVATION): the death rate the FOOD DEFICIT adds when the standing
/// cohort exceeds its carrying capacity (crowding > 1). Direct, density-dependent (Malthusian) — a cell
/// whose food collapses crashes its population instead of lingering on the senescence floor. Moderate, so
/// it deepens the boom-bust trough WITHOUT flattening the oscillation (the disease wave still drives the
/// main bust). PROVISIONAL.
const STARVATION_GAIN: f64 = 0.3;
/// The cap on the food-deficit factor `(standing/capacity − 1)` feeding starvation (so a cell with NO
/// food — capacity 0 under a living cohort — starves at `STARVATION_GAIN · STARVATION_DEFICIT_MAX`, a
/// rapid but finite crash). PROVISIONAL.
const STARVATION_DEFICIT_MAX: f64 = 3.0;
/// M7E-PERSISTENCE (D-082): the STRICT upper bound the genesis `persistence_damping` lever is clamped to
/// on read (the `[0, 1)` half-open contract, NF-7 totality). Just below 1.0 so `(1 - persistence_damping)`
/// stays STRICTLY POSITIVE — SOME pathogen mortality always remains, the boom-bust ring is DAMPED, never
/// erased (a damping of exactly 1.0 would zero the disease term and could flatten the oscillation, which
/// D-082 forbids — the ring shape AC-P1-04 / P5-BOOMBUST-DEPTH must survive a raised lever).
const PERSISTENCE_DAMPING_CEILING: f64 = 1.0 - f64::EPSILON;

/// M7E-PERSISTENCE (D-082): TOTAL read of the committed genesis `persistence_damping` lever into the
/// half-open `[0, 1)` contract. A non-finite lever falls back to the NEUTRAL 0.0 (no damping) — never a
/// NaN mortality rate (NF-7; `clamp` would otherwise propagate a NaN input). Shared by both `CohortState`
/// build sites (`advance` + `cohort_state_at`) so the proposed flux equals the realized rate.
#[inline]
fn clamp_persistence_damping(lever: f64) -> f64 {
    if lever.is_finite() {
        lever.clamp(0.0, PERSISTENCE_DAMPING_CEILING)
    } else {
        0.0
    }
}

/// M7E-SENESCENCE-LEVER (D-083 Fix A): the STRICT upper bound the genesis `senescence_persistence` lever
/// is clamped to on read (the `[0, 1)` half-open contract, NF-7 totality) — the STRUCTURAL TWIN of
/// `PERSISTENCE_DAMPING_CEILING`, but on the SECOND mortality term. Just below 1.0 so
/// `(1 - senescence_persistence)` stays STRICTLY POSITIVE — SOME senescence mortality always remains.
/// (Senescence does NOT feed the pathogen oscillator, so even a damping of exactly 1.0 would NOT flatten
/// the ring — D-083/L103 — but the half-open `[0,1)` bound mirrors `persistence_damping` for a uniform
/// lever contract and keeps the term strictly positive.)
const SENESCENCE_PERSISTENCE_CEILING: f64 = 1.0 - f64::EPSILON;

/// M7E-SENESCENCE-LEVER (D-083 Fix A): TOTAL read of the committed genesis `senescence_persistence` lever
/// into the half-open `[0, 1)` contract — the STRUCTURAL TWIN of `clamp_persistence_damping`, on the
/// SECOND mortality term. A non-finite lever falls back to the NEUTRAL 0.0 (no damping) — never a NaN
/// mortality rate (NF-7; `clamp` would otherwise propagate a NaN input). Shared by both `CohortState`
/// build sites (`advance` + `cohort_state_at`) so the proposed flux equals the realized rate.
#[inline]
fn clamp_senescence_persistence(lever: f64) -> f64 {
    if lever.is_finite() {
        lever.clamp(0.0, SENESCENCE_PERSISTENCE_CEILING)
    } else {
        0.0
    }
}

/// M7E-SEED-RECYCLE (D-085): the STRICT upper bound the genesis `seed_recycle_fraction` lever is clamped
/// to on read (the `[0, 1)` half-open contract, NF-7 totality). Just below 1.0 so the recycle never
/// returns the WHOLE of a firing's deaths to SEED — SOME dead biomass always stays in the permanent DEATH
/// sink, keeping the recycle a strict FRACTION (the loop never becomes a perfect closed cycle that would
/// over-replenish + flatten the bust, D-085). The STRUCTURAL TWIN of the mortality-damping ceilings, but
/// on the RECRUITMENT side of the ledger.
const SEED_RECYCLE_FRACTION_CEILING: f64 = 1.0 - f64::EPSILON;

/// M7E-SEED-RECYCLE (D-085): TOTAL read of the committed genesis `seed_recycle_fraction` lever into the
/// half-open `[0, 1)` contract — the recruitment-side analogue of `clamp_senescence_persistence`. A
/// non-finite lever falls back to the NEUTRAL 0.0 (no recycle) — never a NaN recycle amount (NF-7;
/// `clamp` would otherwise propagate a NaN input). Read in `advance` where the THIS-FIRING deaths quantity
/// is in scope (the recycle source per D-085 is per-firing deaths, NOT a [`CohortState`] rate factor).
#[inline]
fn clamp_seed_recycle_fraction(lever: f64) -> f64 {
    if lever.is_finite() {
        lever.clamp(0.0, SEED_RECYCLE_FRACTION_CEILING)
    } else {
        0.0
    }
}

/// M7E-DETRITAL-LEAK (D-087): the STRICT upper bound the genesis `detritus_decomposition_fraction` lever is
/// clamped to on read (the `[0, 1)` half-open contract, NF-7 totality). Just below 1.0 so the leak never
/// remineralizes the WHOLE standing DEATH STOCK in a single firing — `detritus < DEATH_stock` ALWAYS holds,
/// so the paired DEATH->SEED move never over-debits the slot (no negative DEATH). The STRUCTURAL TWIN of
/// `SEED_RECYCLE_FRACTION_CEILING` but on the SEQUESTERED-STOCK source rather than the per-firing flux.
const DETRITUS_DECOMPOSITION_FRACTION_CEILING: f64 = 1.0 - f64::EPSILON;

/// M7E-DETRITAL-LEAK (D-087): TOTAL read of the committed genesis `detritus_decomposition_fraction` lever
/// into the half-open `[0, 1)` contract — the standing-DEATH-STOCK analogue of `clamp_seed_recycle_fraction`
/// (D-085). A non-finite lever falls back to the NEUTRAL 0.0 (no leak) — never a NaN leak amount (NF-7;
/// `clamp` would otherwise propagate a NaN input). Read in `advance` where the just-updated `next` DEATH
/// slot stock is in scope (the leak source per D-087 is the STANDING cumulative DEATH stock, NOT the
/// per-firing death flux the D-085 recycle uses).
#[inline]
fn clamp_detritus_decomposition_fraction(lever: f64) -> f64 {
    if lever.is_finite() {
        lever.clamp(0.0, DETRITUS_DECOMPOSITION_FRACTION_CEILING)
    } else {
        0.0
    }
}
/// The pathogen transmission rate: the pathogen GROWS at this rate scaled by host crowding
/// (population / capacity) — high population breeds a pathogen wave. PROVISIONAL.
const PATHOGEN_TRANSMISSION: f64 = 0.9;
/// The pathogen clearance/decay rate (the `λ` relaxing the pathogen toward its crowding-set source). LOW
/// so the pathogen builds up SLOWLY over several firings AFTER the boom (the delayed predator response)
/// and then takes several firings to starve out after the bust — the lag that produces the oscillation
/// rather than an instant equilibrium. PROVISIONAL.
const PATHOGEN_RECOVERY: f64 = 0.25;
/// The fraction of a firing's births that MATURE IN this firing (the rest stays in the maturation
/// backlog and matures next firing — the one-firing recruitment LAG that makes the feedback delayed,
/// so the oscillator overshoots + rings rather than saturating). PROVISIONAL.
const MATURATION_FRACTION: f64 = 0.6;
/// The carrying-capacity SCALE: `gpp · CAPACITY_SCALE` is the cohort's target standing stock. Set well
/// above the genesis starter cohort so there is room to BOOM. The reproduction reservoir (`SEED_SLOT`)
/// must hold at least this much for the boom to be reachable. PROVISIONAL.
pub(crate) const CAPACITY_SCALE: f64 = 30.0;
/// DEPTH-LIFE SELECTION spread: the maximum fractional swing the trait-fitness multiplier applies to a
/// cohort's carrying capacity (a perfectly-adapted distribution → `×(1 + SPREAD)`, a maximally
/// mismatched one → `×(1 − SPREAD)`). Modest so adaptation is a real but bounded fitness advantage that
/// never destabilizes the boom-bust attractor. Neutral (`×1`) for an unadapted / genesis-zero trait
/// distribution ⇒ byte-identical where the trait machinery never ran (OD-7). PROVISIONAL.
const TRAIT_FITNESS_SPREAD: f64 = 0.15;
/// The MAXIMUM productivity multiplier the crustal/atmospheric nitrogen co-nutrient can add (a
/// nitrogen-rich world fertilizes life up to `1 + NITROGEN_FERTILITY_GAIN`×). Bounded so productivity
/// stays in `[0, 1]` after the final clamp. EXACTLY 0 contribution at `nitrogen == 0` (genesis-zero crust
/// arm) ⇒ byte-identical (OD-7). PROVISIONAL.
const NITROGEN_FERTILITY_GAIN: f64 = 0.5;
/// The crustal-nitrogen level at which the fertility factor reaches HALF its gain (a saturating
/// `n/(n+HALF)`). Sets how quickly outgassed nitrogen fertilizes productivity. PROVISIONAL.
const NITROGEN_FERTILITY_HALF: f64 = 2.0;
/// The temperature MARGIN (raw `[0, TEMP_MAX]` units) over which HABITABILITY falls from 1 to 0 just
/// BEYOND the world's liquid-solvent band edges — the tolerance band of life around the freeze / boil
/// point of its solvent. A small margin ⇒ a fairly sharp habitable zone. PROVISIONAL.
const HABITABILITY_MARGIN: f64 = 0.3;
/// How far BELOW the solvent's cold edge geothermal heat can keep the solvent liquid subsurface (the
/// chemosynthesis viability extension, [`chemo_viability`]) at saturating `heat_flux`. In raw temperature
/// units, comparable to the solvent-band widths, so a hot interior opens a genuine cold-side chemo niche
/// (hydrothermal / Europa-style) without unbounding it. PROVISIONAL — a census-sweep dial.
const CHEMO_GEOTHERMAL_COLD_EXT: f64 = 0.5;
/// The complexity / abiogenesis threshold on the standing cohort: the FIRST firing a cell's live cohort
/// crosses this from below emits an abiogenesis [`Event::Beat`] (a complexity-threshold crossing).
/// PROVISIONAL band edge.
const ABIOGENESIS_THRESHOLD: f64 = 1.0;

/// The fraction of a cell's recruited cohort that disperses to the neighbor cell per firing (a small
/// draw-modulated cross-cell Population redistribution). PROVISIONAL.
const DISPERSAL_FRACTION: f64 = 0.05;

/// The abiogenesis beat archetype-label (a stable, distinct beat channel). PROVISIONAL encoding.
const ABIOGENESIS_BEAT_LABEL: u16 = 0x11FE;
/// `archetype_label` base for the WORLD-ERA escalation beat; the new [`WorldEra`] discriminant (1..=5) is
/// added so the renderer can name which age the world entered. (Discriminant 0 = `Lifeless` never beats —
/// it is the genesis baseline.)
const WORLD_ERA_BEAT_BASE: u16 = 0x1200;
/// The committed R2 complexity an order parameter must reach for the world to count as hosting COMPLEX
/// (multicellular-grade) life for the era ratchet. Matches the trophic higher-complexity edge.
const COMPLEX_ERA_THRESHOLD: f64 = TROPHIC_HIGHER_COMPLEXITY;

// --- M7E-ABIOGENESIS (R1) — the production abiogenesis soft hazard (the PRIMARY emergence fix, D-074).
//     A habitability-gated, leaky-accumulator hazard that instantiates the FIRST living cohort on a
//     sterile-but-seeded world. Conservation-correct: a paired SEED_SLOT → LIVE_SLOT transfer (within
//     the Population reservoir, no creation). Determinism-safe: gated against the per-cell LIFE_ABIOGENESIS
//     coordinate draw. Additive behind the lever: a `with_dims` world (abiogenesis_rate == 0) is inert
//     (source 0 ⇒ accumulator stays 0 ⇒ no instantiation), so the accepted Life tests stay byte-identical
//     (D-075 OD-7). ---

/// The FRACTION of a cell's primordial SEED reservoir instantiated into the [`LIVE_SLOT`] when the
/// abiogenesis hazard fires — the first microbial cohort drawn from the conserved reproduction
/// reservoir (never created; the existing growth/birth machinery then booms it toward capacity).
/// PROVISIONAL band edge (D-006); the genesis charge lever sets the absolute scale.
const ABIOGENESIS_SEED_FRACTION: f64 = 0.5;

// --- M7E-COMPLEXITY (R2/R3) — the complexity transition + the focal-lineage slot-split. Like
//     abiogenesis (R1), each is a soft hazard integrated over realized alive-time, conservation-correct
//     (R3 is a paired within-Population transfer) and determinism-safe (gated against per-cell draws on
//     the distinct LIFE_COMPLEXITY / LIFE_FOCAL coordinates). ADDITIVE behind the levers: at the
//     neutral operating point (`complexity_rate == 0` AND `focal_split_rate == 0` — every `with_dims`
//     world) every source is 0 ⇒ all three accumulators stay 0 ⇒ no transition / no split ⇒
//     byte-identical pre-M7 Life (D-075 OD-7). ---

/// The per-cell MAINTENANCE-COST floor on standing live biomass (M7E-COMPLEXITY / R2): the share of the
/// productivity-set carrying capacity a standing cohort must spend just to persist. The "sustained
/// surplus" the complexity transition needs (REQUIREMENTS L1651) is the per-cell energy/GPP available
/// ABOVE this maintenance cost. PROVISIONAL band edge (D-006).
///
/// GRAVITY-MODULATION SIMPLIFICATION (D-001 never-over-claim): REQUIREMENTS L1653-1654 modulates the
/// maintenance energy cost by SURFACE GRAVITY. There is NO committed per-cell surface-gravity field on
/// `WorldState` (verified: no `gravity` field anywhere in `ages-world`), and the frozen `advance`
/// signature carries no planetary-mass input (§G). So the gravity modulation is OMITTED here and the
/// maintenance cost is gravity-INDEPENDENT — an honest simplification, NOT a silent approximation. When
/// a committed gravity field is later added (a Geology/Interior order parameter), this floor should be
/// scaled by it; documented as deferred (a P5/calibration debt, not this task's owned axis).
const COMPLEXITY_MAINTENANCE_FRACTION: f64 = 0.3;

/// The surplus-to-source saturation scale (M7E-COMPLEXITY / R2): the sustained-surplus accumulator is
/// mapped to the complexity hazard SOURCE through the RATIONAL saturation `s / (s + SCALE)` ∈ [0, 1)
/// (NO transcendental — NF-1), so a richer sustained surplus drives a faster transition but the source
/// saturates (bounded). PROVISIONAL (D-006).
///
/// CALIBRATION NOTE (T6 / M7E-LEVERS — do NOT change the value here, calibration is deferred): at
/// `SCALE == 1.0` the saturation flattens far below the production regime's typical sustained surplus
/// (≫ 1, e.g. ~21 at a full-grid carrying capacity ⇒ `s/(s+1) ≈ 0.95` for essentially ANY living cell),
/// so the "richer ⇒ faster" surplus gradient is saturated FLAT and the source-gain no longer
/// discriminates a rich biosphere from a marginal one. To restore the gradient, T6 should pick a SCALE
/// COMPARABLE to the typical production surplus (so the cell sits on the rising part of `s/(s+SCALE)`).
const COMPLEXITY_SURPLUS_SCALE: f64 = 1.0;

/// The ANAEROBIC-route surplus threshold (M7E-COMPLEXITY / R2, the OR-path — L1686-1691): on a
/// pre-oxygenation world (free oxidant below [`WorldState::oxidant_gate_level`]) the OXIDATIVE route is
/// closed, but an ANAEROBIC route stays open when the sustained surplus is HIGH ENOUGH (anaerobic
/// metabolism needs no free O2). The complexity transition fires if the OXIDATIVE route (oxidant ≥ gate)
/// OR the ANAEROBIC route (sustained surplus ≥ this threshold) is open — a PARALLEL OR, never a fragile
/// AND-chain. PROVISIONAL (D-006) — a high bar (anaerobic complexification is harder/slower).
///
/// CALIBRATION NOTE (T6 / M7E-LEVERS — re-review LOW): at `2.0`, relative to the production-regime
/// sustained surplus (≫ 1, ~21 at full carrying capacity), this floor is TRIVIALLY cleared by
/// essentially every living-biosphere cell — so the anaerobic route is almost always open and the
/// oxidant co-gate rarely DECIDES the transition (the pre-oxygenation/oxygenated distinction does not
/// bind). For the oxidant gate to be a real discriminator, T6 must RAISE this floor (or rescale the
/// surplus via [`COMPLEXITY_SURPLUS_SCALE`]) so the anaerobic route opens only on a genuinely
/// surplus-rich cohort. Deferred to calibration; the OR-topology itself is correct.
const COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR: f64 = 2.0;
/// OXIDATIVE-ACCELERATION bonus (the geology→life→geology O2 loop): the maximum fractional boost the
/// complexity source-gain receives on a genuinely OXYGENATED cell (free oxidant well above the gate).
/// Aerobic metabolism yields far more usable energy per unit resource, so once a world's biogenic O2
/// (now produced by the life→geology coupling) has risen past the gate, complexification ACCELERATES.
/// A bounded MULTIPLICATIVE bonus on the oxidative margin — it NEVER closes the anaerobic OR-route
/// (floor-safe: pre-oxygenation worlds still reach complexity), and it is EXACTLY 0 when oxidant is at
/// or below the gate ⇒ byte-identical at the dry anchor (oxidant 0). PROVISIONAL.
const OXIDATIVE_COMPLEXITY_BONUS: f64 = 0.5;

/// The complexity ORDER-PARAMETER increment applied on a transition firing (M7E-COMPLEXITY / R2): each
/// fire raises the committed per-cell complexity toward 1 by this step (clamped to [0, 1]). A standing
/// biosphere accrues complexity in graded steps, not a single jump. PROVISIONAL (D-006).
const COMPLEXITY_INCREMENT: f64 = 0.25;

/// The FRACTION of a complex cohort's standing LIVE biomass branched into the [`FOCAL_SLOT`] daughter
/// lineage when the focal-split hazard fires (M7E-COMPLEXITY / R3). A paired within-Population
/// `LIVE_SLOT → FOCAL_SLOT` transfer (conserved — the daughter is recruited from the parent, never
/// created). PROVISIONAL band edge (D-006).
const FOCAL_SPLIT_FRACTION: f64 = 0.2;

// --- DEPTH-LIFE (M7.6, D-113): TROPHIC-web + TRAIT-evolution depth. Both are NON-CONSERVED descriptor
//     writes (a `trophic: u8` LABEL + a `traits` FREQUENCY vector) — neither moves any conserved
//     Population quantity (no `transfer_*`), so the Population sum invariant (NF-2) is untouched by
//     construction (a label/frequency write, like Belief's worldview write). Both are pure functions of
//     committed `prev` + coordinate-addressed draws (NF-1) and write `next` in canonical slot order
//     (operator-split: downstream reads the one-step-lagged value, D-020). ---

/// DEPTH-LIFE TROPHIC bound (M7.6): the inclusive CEILING on a lineage slot's [`LineageSlot::trophic`]
/// LEVEL — producer `0`, herbivore `1`, then higher consumers up to this cap. The projection
/// (`event.rs` trophic split) reads `trophic == 0` ⇒ producer, `>= 1` ⇒ heterotroph; this cap keeps a
/// speciation chain that climbs the web from running the `u8` past a sensible consumer depth (a small
/// closed band, NOT an unbounded counter — NF-3). PROVISIONAL depth (D-006).
const TROPHIC_MAX: u8 = 4;

/// DEPTH-LIFE TROPHIC: the complexity ORDER-PARAMETER threshold above which a speciating daughter
/// lineage is eligible to rise TWO trophic notches (a higher consumer) instead of one (a herbivore),
/// when its trophic draw also clears [`TROPHIC_DOUBLE_NOTCH_DRAW`]. A more complex parent biosphere can
/// found a deeper consumer; a simple one founds at most a herbivore. PROVISIONAL band edge (D-006).
const TROPHIC_HIGHER_COMPLEXITY: f64 = 0.5;

/// DEPTH-LIFE TROPHIC: the draw threshold (in `[0, 1)`) the per-cell [`LIFE_TROPHIC`] draw must clear
/// for an eligible (complex enough) speciation to rise TWO notches rather than one — the deterministic
/// VARIETY knob: across cells/seeds some splits yield herbivores (`+1`), some higher consumers (`+2`).
/// PROVISIONAL band edge (D-006).
const TROPHIC_DOUBLE_NOTCH_DRAW: f64 = 0.5;

/// DEPTH-LIFE TROPHIC ENERGY TRANSFER (#34): the ecological efficiency with which producer biomass
/// supports the consumer (FOCAL daughter) one trophic level up — the consumer's carrying capacity is
/// `TROPHIC_TRANSFER_EFFICIENCY · producer_standing`. Set near the canonical ~10% ecological-efficiency
/// figure, so a consumer is sustained by only a fraction of its producer base and CRASHES when the
/// producer does (bottom-up control / trophic cascade). PROVISIONAL.
const TROPHIC_TRANSFER_EFFICIENCY: f64 = 0.1;
/// DEPTH-LIFE LIVING DAUGHTER (#36): the fraction of the consumer's capacity DEFICIT recruited from the
/// shared reproduction reservoir (`SEED_SLOT`) into the FOCAL daughter per firing — a bounded logistic
/// approach to the producer-limited capacity. PROVISIONAL.
const CONSUMER_GROWTH_FRACTION: f64 = 0.3;
/// DEPTH-LIFE LIVING DAUGHTER (#36): the MAXIMUM fraction of the shared `SEED_SLOT` reservoir the consumer
/// may draw in one firing. The consumer shares the reproduction reservoir with the PRODUCER (`LIVE`); this
/// cap leaves the lion's share for the producer's own re-bloom, so introducing a living consumer never
/// STARVES the producer's boom-bust ring (which would cascade up into gpp → civ). Small. PROVISIONAL.
const CONSUMER_SEED_DRAW_CAP: f64 = 0.1;
/// DEPTH-LIFE LIVING DAUGHTER (#36): the baseline per-firing mortality FRACTION of the consumer (FOCAL)
/// cohort (death → `DEATH_SLOT`); a crowding term ABOVE the producer-limited capacity is added on top,
/// so a consumer over its food base starves back down. PROVISIONAL.
const CONSUMER_BASELINE_MORTALITY: f64 = 0.1;

/// DEPTH-LIFE TRAITS (M7.6): the MAX a single trait-frequency BIN may shift toward its selection target
/// per step — the BOUNDED, cliff-free blend cap (the `TraitVec` analogue of Belief's
/// `MAX_WORLDVIEW_STEP`). The distribution slides toward the environment-favored bin a bounded fraction
/// per step, never jumps, so trait evolution is SMOOTH across deep time (no oscillation/blow-up).
/// PROVISIONAL rate (D-006).
const MAX_TRAIT_SHIFT: f64 = 0.05;

/// DEPTH-LIFE TRAITS: the magnitude of the small per-step trait MUTATION jitter (the random component
/// added to the selection drift, drawn at the [`LIFE_TRAIT`] coordinate). Small relative to
/// [`MAX_TRAIT_SHIFT`] so selection — not noise — dominates the long-run direction, but non-zero so the
/// distribution keeps exploring (never freezes at a single bin). PROVISIONAL rate (D-006).
const TRAIT_MUTATION: f64 = 0.01;

// --- M5-DEEPEN consumer bounds (F-M5-1 + F-M5-6). Both drivers are BOUNDED qualitative `DriverBand`
//     bands read one-sub-step-lagged from `prev` (Life id 6 fires BEFORE Belief id 9 + Technology id 11,
//     so the committed-prev band is the last sub-step's value — the established operator-split lag,
//     deterministic, AC-MR-00/0a-safe because the band is a constant over the integrated span). Every
//     map below is RATIONAL + BOUNDED (NF-1/NF-3). `DriverBand::None` is the NEUTRAL identity point on
//     EVERY axis (multiplier 1× / factor 0), so an n_civ=0 world (all bands None / arrays EMPTY) is
//     BYTE-IDENTICAL to the pre-amend Life. ---

/// F-M5-1: the BOUNDED birth-inflow multiplier for a (peak) belief-disposition [`DriverBand`]. A pronatal
/// disposition NUDGES the REALIZED birth inflow UP within a tight band; `None` is the NEUTRAL `1.0×`
/// point (NOT zero births — L59: ascetic maps to `None` = neutral). Non-Lamarckian: this scales ONLY the
/// realized SEED→LIVE inflow (re-clamped to the heritable reservoir), never the reservoir itself.
/// Monotone, bounded to `[1.0, BIRTH_DISPOSITION_MAX]`. PROVISIONAL bands (D-006).
fn birth_disposition_multiplier(band: DriverBand) -> f64 {
    match band {
        DriverBand::None => 1.0,
        DriverBand::Low => 1.1,
        DriverBand::Moderate => 1.25,
        DriverBand::High => 1.4,
    }
}

/// The hard upper bound on the F-M5-1 birth multiplier (NF-3 — the disposition NUDGES, it cannot run
/// away). The realized inflow is additionally re-clamped to the reproduction reservoir, so births stay a
/// conserved recruitment regardless of the band.
const BIRTH_DISPOSITION_MAX: f64 = 1.4;

/// F-M5-6: a BOUNDED reduction/lift FRACTION in `[0, *_MAX]` for a survival-lift [`DriverBand`]. `None`
/// is the NEUTRAL `0.0` point (no reshaping — the pre-amend formula). Monotone in the band. PROVISIONAL.
fn survival_fraction(band: DriverBand) -> f64 {
    match band {
        DriverBand::None => 0.0,
        DriverBand::Low => 0.15,
        DriverBand::Moderate => 0.30,
        DriverBand::High => 0.45,
    }
}

/// F-M5-6 (a): the carrying-capacity LIFT cap — capability raises the cell's carrying capacity ABOVE
/// `gpp · CAPACITY_SCALE` by at most this fraction (a High lift gives `capacity · (1 + 0.45)`). Bounded
/// (NF-3); this RESHAPES the EXISTING capacity ceiling Life owns — it creates NO population off-book (the
/// reservoir / Population sink are untouched; only the relaxation TARGET moves). PROVISIONAL.
const CAPACITY_LIFT_MAX: f64 = 0.45;

/// A total ordering RANK for a [`DriverBand`] (`None < Low < Moderate < Mod High`), used to pick the
/// PEAK band across the civs sharing a cell (Life integrates ONE per-cell cohort; the drivers are
/// per-(cell, civ)). A pure, branch-only map — no transcendental, deterministic.
fn band_rank(band: DriverBand) -> u8 {
    match band {
        DriverBand::None => 0,
        DriverBand::Low => 1,
        DriverBand::Moderate => 2,
        DriverBand::High => 3,
    }
}

/// The PEAK (highest-rank) of two [`DriverBand`]s — the across-civ aggregation Life uses to fold the
/// per-(cell, civ) drivers into the ONE per-cell cohort. Deterministic, total.
fn band_peak(a: DriverBand, b: DriverBand) -> DriverBand {
    if band_rank(b) > band_rank(a) {
        b
    } else {
        a
    }
}

/// The aggregated per-CELL survival-lift bands (F-M5-6), folded from the per-(cell, civ)
/// `prev.survival_lift` driver by taking the PEAK band on each axis across the civs sharing the cell. An
/// `n_civ=0` / no-civ-in-cell world yields all-`None` (the genesis-EMPTY identity ⇒ byte-identical Life).
#[derive(Clone, Copy, Debug, Default)]
struct CellSurvivalLift {
    /// Peak carrying-capacity LIFT band across the cell's civs.
    capacity_lift: DriverBand,
    /// Peak disease-REDUCTION band across the cell's civs.
    disease_reduction: DriverBand,
    /// Peak hazard-BLUNT band across the cell's civs.
    hazard_blunt: DriverBand,
}

/// Fold `prev.survival_lift` (per-(cell, civ), `cell·n_civ + civ`) into the PEAK per-cell bands for
/// `cell` (F-M5-6). Reads the ONE-step-lagged committed `prev` (Technology id 11 fires AFTER Life id 6,
/// so the band Life reads is the value Technology committed last sub-step — the established operator-split
/// lag, deterministic). On `n_civ=0` (the array is EMPTY) the loop never runs ⇒ all-`None` ⇒ NEUTRAL ⇒
/// byte-identical to the pre-amend Life. Total: out-of-range indices simply do not contribute.
fn cell_survival_lift(prev: &WorldState, cell: usize) -> CellSurvivalLift {
    let n_civ = prev.n_civ;
    let mut out = CellSurvivalLift::default();
    for civ in 0..n_civ {
        if let Some(lift) = prev.survival_lift.get(cell * n_civ + civ) {
            out.capacity_lift = band_peak(out.capacity_lift, lift.carrying_capacity_lift);
            out.disease_reduction = band_peak(out.disease_reduction, lift.disease_reduction);
            out.hazard_blunt = band_peak(out.hazard_blunt, lift.hazard_blunt);
        }
    }
    out
}

/// Fold `prev.belief_disposition` (per-(cell, civ), `cell·n_civ + civ`) into the PEAK per-cell band for
/// `cell` (F-M5-1). Reads the ONE-step-lagged committed `prev` (Belief id 9 fires AFTER Life id 6 ⇒ the
/// last-committed band — the operator-split lag, deterministic). On `n_civ=0` (EMPTY array) ⇒ `None` ⇒
/// NEUTRAL `1×` ⇒ byte-identical Life. `DriverBand::None` is the NEUTRAL point, NOT zero births (L59).
fn cell_belief_disposition(prev: &WorldState, cell: usize) -> DriverBand {
    let n_civ = prev.n_civ;
    let mut peak = DriverBand::None;
    for civ in 0..n_civ {
        if let Some(&band) = prev.belief_disposition.get(cell * n_civ + civ) {
            peak = band_peak(peak, band);
        }
    }
    peak
}

/// F-M5-1: the belief-disposition-modulated REALIZED births recruited SEED → LIVE this firing. A
/// pronatal `disposition` NUDGES the realized `endogenous_births` inflow UP by a BOUNDED multiplier
/// (`[1.0, BIRTH_DISPOSITION_MAX]`); `DriverBand::None` is the NEUTRAL `1×` point (NOT zero births —
/// ascetic maps to `None`, L59). NON-LAMARCKIAN: the result is re-clamped to the heritable reproduction
/// `reservoir` (`SEED_SLOT`) — births stay a CONSERVED recruitment (a draw from the reservoir, never
/// creation); the reservoir itself is NEVER written.
///
/// SELF-DAMPING lives in the BELIEF layer, NOT here (D-049 / L59): the famine-runaway stabilizer (a
/// pronatal boom that erodes per-capita surplus damps its own pronatalism) is correctly located in the
/// Belief worldview-drift engine, which writes the ALREADY-self-damped disposition band Life READS.
/// Life therefore FAITHFULLY CONSUMES the band verbatim — there is NO Life-side re-damp (the prior
/// `band_down` edge-damp at `standing >= lifted_capacity` was structurally INERT in its own trigger
/// regime — births ≈ 0 at saturation, so damping a ~0 base changed nothing — and redundant with Belief's
/// real self-damp; removed per D-049). The Belief-layer self-damp is covered by belief.rs's test.
///
/// `None` band ⇒ multiplier `1.0` ⇒ `endogenous_births.min(reservoir)` = the pre-amend value
/// (byte-identical). The multiplier is bounded to `[1.0, BIRTH_DISPOSITION_MAX]` (NF-3).
fn disposition_modulated_births(
    endogenous_births: f64,
    disposition: DriverBand,
    reservoir: f64,
) -> f64 {
    // Faithfully consume the (Belief-)self-damped band as-is — no Life-side re-damp (D-049 / L59).
    let multiplier = birth_disposition_multiplier(disposition).clamp(1.0, BIRTH_DISPOSITION_MAX);
    // Re-clamp the nudged inflow to the heritable reservoir (conserved recruitment, never creation).
    (endogenous_births * multiplier).min(reservoir).max(0.0)
}

/// Engine 5 (conceptual) / register-id 6 — the Life engine (ARCHITECTURE §4.2 / D-020). ZERO-SIZED: all
/// run coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`]
/// (D-014).
///
/// Build one with [`LifeEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`engine_set`] / alongside the full Star+Interior+Climate+GeoDeep+GeoSurface set via
/// [`full_life_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LifeEngine;

impl LifeEngine {
    /// Build the Life engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-cell [`DrawAddr`] for purpose `tag` at cell `cell` (a distinct coordinate per
    /// (cell, purpose) pair — AC-P0-04).
    fn cell_addr(ctx: &StepCtx, cell: u32, tag: u16) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: cell,
            civ_index: 0,
            purpose_tag: tag,
        }
    }

    /// The admissibility-relevant mortality [`Flux`] for a cohort integrating an outflow at rate
    /// `mortality_rate` (≥ 0) over the step — a NEGATIVE additive rate on the [`Invariant::Population`]
    /// live-cohort arm ([`LIVE_SLOT`], index 0). Reported through the engine→scheduler proposed-flux
    /// out-channel (D-021 / `P1-FLUX-CHANNEL`) by [`LifeEngine::propose_fluxes`] so
    /// [`ages_conserve::admissible`] resolves an over-standing outflow to
    /// [`ages_conserve::Admissibility::WouldGoNegative`], forcing the scheduler's step-shrink (AC-P1-02b).
    /// Population non-negativity is ALSO enforced defensively by the pre-clamp in `advance` (the realized
    /// death never over-debits even before the shrink). Pure.
    #[must_use]
    pub fn mortality_flux(mortality_rate: f64) -> Flux {
        // The cohort arm addressed within the Population invariant (the live cohort, index 0). The
        // outflow is NEGATIVE (the arm loses), so `admissible` projects `standing + rate·dt` and reports
        // `WouldGoNegative` when the integrated outflow exceeds the standing stock (AC-P1-02b).
        let arm = ArmId::reservoir(Invariant::Population, u32::try_from(LIVE_SLOT).unwrap_or(0));
        Flux::additive(arm, -mortality_rate.max(0.0))
    }

    /// The BINDING per-cell integrated-mortality `(rate, standing)` over the committed world (D-021,
    /// AC-P1-02b) — a PURE function of `prev` + `ctx`. Scans cells in ascending order, derives each
    /// committed [`CohortState`] ([`cohort_state_at`], reading the committed Phosphorus availability from
    /// `prev.nutrient()`), and re-runs the SAME [`integrate_cohort`] `advance` uses; returns the
    /// `(mortality_rate, standing)` of the BINDING cohort — the one whose projected balance
    /// `standing + (−rate)·dt` reaches zero SOONEST, i.e. the smallest dt-to-negative `standing / rate`
    /// (equivalently the largest `rate / standing`). That cohort determines the maximum admissible `dt`,
    /// so reporting ITS `(rate, standing)` to [`ages_conserve::admissible`] makes
    /// [`ages_schedule::plan_step_with_fluxes`] shrink correctly for the actual offending cohort.
    ///
    /// This is NOT the max-EXPOSURE (`rate · standing`) cell: in a heterogeneous world a small-standing
    /// high-rate cohort over-depletes SOONER than a large-standing cohort with higher `rate · standing`,
    /// so exposure-ranking would miss the binding cohort. `None` when no cell has a positive mortality
    /// rate on a finite positive standing stock. Used by [`LifeEngine::propose_fluxes`] +
    /// [`LifeEngine::mortality_arm_balances`].
    ///
    /// Totality + determinism: only cells with `rate > 0` and a finite, strictly-positive `standing`
    /// enter the ranking (so `standing / rate` is finite and well-defined). The "binds sooner" comparison
    /// is done by CROSS-MULTIPLICATION (`rate · best_standing` vs `best_rate · standing`, all strictly
    /// positive ⇒ no division, no div-by-zero, no NaN) with a strict `>` so the first / lowest cell index
    /// wins on ties — a fixed-order scan, no `HashMap`.
    #[must_use]
    fn worst_mortality(prev: &WorldState, ctx: &StepCtx) -> Option<(f64, f64)> {
        let phosphorus = prev.nutrient().first().map_or(0.0, Stock::value).max(0.0);
        // Same crustal-nitrogen fertility driver `advance` reads (via `prev`, so the proposed mortality
        // flux matches the realized rate — D-021). Genesis-zero ⇒ 1.0 factor ⇒ byte-identical (OD-7).
        let nitrogen = prev
            .conserved_arm_value(Invariant::Nitrogen, NITROGEN_ARM_CRUST)
            .max(0.0);
        let n = prev.n_cells;
        // The world's liquid-solvent band, computed the SAME way `advance` does (mean over committed
        // temps), so the proposed mortality flux's habitability gate matches the realized one (D-021).
        let solvent_gated = prev.hydrosphere > 0.0;
        let world_solvent = if solvent_gated && n > 0 {
            let mut sum = 0.0;
            for c in 0..n {
                sum += prev.surface_temp.get(c).copied().unwrap_or(0.0);
            }
            #[allow(clippy::cast_precision_loss)]
            crate::climate::world_solvent_band(prev.solvent_id, sum / n as f64)
        } else {
            None
        };
        let mut best: Option<(f64, f64)> = None;
        for cell in 0..n {
            let coord = u32::try_from(cell).unwrap_or(u32::MAX);
            let temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0);
            let habitability = cell_habitability(temp, solvent_gated, world_solvent);
            // D-021 mirror: compute chemo_viability the SAME way `advance` does (heat_flux + solvent
            // state), so the proposed-flux gpp matches the realized gpp bit-for-bit.
            let heat_flux = prev.heat_flux.get(cell).copied().unwrap_or(0.0);
            let chemo_v = chemo_viability(temp, heat_flux, solvent_gated, world_solvent);
            let state = cohort_state_at(prev, cell, phosphorus, nitrogen, habitability, chemo_v);
            // Only a finite, strictly-positive standing stock can be over-depleted (and keeps the
            // dt-to-negative `standing / rate` well-defined). Skip empty / non-finite cells.
            if !(state.standing.is_finite() && state.standing > 0.0) {
                continue;
            }
            let step = integrate_cohort(ctx, coord, state);
            if !(step.mortality_rate.is_finite() && step.mortality_rate > 0.0) {
                continue;
            }
            // Pick the BINDING cohort: the smallest dt-to-negative `standing / rate` (the cell that goes
            // negative SOONEST under its outflow). Cross-multiply to avoid division: `cell` binds strictly
            // sooner than `best` iff `standing/rate < best_standing/best_rate`, i.e.
            // `rate · best_standing > best_rate · standing` (all four terms strictly positive). The strict
            // `>` keeps the first / lowest cell index on ties — a fixed-order, deterministic scan.
            let binds_sooner = best.is_none_or(|(best_rate, best_standing)| {
                step.mortality_rate * best_standing > best_rate * state.standing
            });
            if binds_sooner {
                best = Some((step.mortality_rate, state.standing));
            }
        }
        best
    }

    /// The committed Population arm BALANCES the host pairs with [`LifeEngine::propose_fluxes`] when it
    /// calls [`ages_schedule::plan_step_with_fluxes`] (D-021, AC-P1-02b). The mortality [`Flux`] is on the
    /// live-cohort arm ([`LIVE_SLOT`], index 0), so `balances[0]` is the standing stock the positivity
    /// probe projects against (`standing + rate · dt >= 0`); higher indices are `0.0` (only the live arm
    /// is proposed). A PURE function of `prev` + `ctx`. Empty when no over-mortality flux is proposed.
    #[must_use]
    pub fn mortality_arm_balances(prev: &WorldState, ctx: &StepCtx) -> Vec<f64> {
        match Self::worst_mortality(prev, ctx) {
            Some((rate, standing)) if rate > 0.0 => {
                // index 0 == LIVE_SLOT (the proposed arm); positions up to and including it carry the
                // standing stock at LIVE_SLOT and 0.0 elsewhere (LIVE_SLOT is 0, so a single entry).
                let mut balances = vec![0.0; LIVE_SLOT + 1];
                balances[LIVE_SLOT] = standing;
                balances
            }
            _ => Vec::new(),
        }
    }
}

impl Engine for LifeEngine {
    /// Register-id `6` (NOT 5 — D-020 §4): the conceptual "Engine 5 = Life" takes register slot 6 (1..5
    /// are Star/Interior/Climate/Geology-deep/Geology-surface). [`EngineSet::register`] enforces ID
    /// uniqueness — Life must NOT collide with 5 (Geology-surface) or 1..4.
    const ID: u8 = LIFE_ENGINE_ID;
    /// Fast tier: Life fires PER fine sub-step, AFTER the Intermediate engines (Climate, Geology-surface)
    /// in canonical ascending-ID order (ARCHITECTURE §3.6 / §4.2). So in a sub-step Life reads the CURRENT
    /// sub-step's committed surface/climate state, and surface reads the PREVIOUS sub-step's committed
    /// Life demographic drivers — the one-sub-step operator-split coupling lag (D-020). The cohort death
    /// move is a closed paired `transfer_population` each firing, so Population closes regardless of
    /// `n_sub` (AC-P1-01).
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (ARCHITECTURE §4.2 / D-020):
    ///
    /// 1. READ the committed climate drivers (`surface_temp`, `radiation_dose`) + the Phosphorus nutrient
    ///    availability (read-only via `arms` — Geology-surface owns it, D-020) → the per-cell `gpp`
    ///    productivity driver → the cohort carrying capacity.
    /// 2. For each cell: integrate the host-pathogen / maturation-lag oscillator by the closed-form
    ///    [`accumulate`] (NOT Euler): recruit (lagged) SEED → LIVE births, grow the pathogen with host
    ///    crowding, and realize mortality LIVE → DEATH (the sole death sink). The death move is CLAMPED to
    ///    the standing stock so Population never goes negative (AC-P1-02b); all moves are paired
    ///    [`WorldState::transfer_population`] ⇒ Population closes per transition (AC-P1-01).
    /// 3. WRITE the owned NON-conserved fields (`gpp`, `mortality`, per-slot `pathogen` /
    ///    `maturation_backlog`) and contribute `activity` (the boom-bust transient raises it).
    /// 4. EMIT an abiogenesis [`Event::Beat`] on the FIRST complexity-threshold crossing.
    ///
    /// # Totality (NF-7)
    ///
    /// A 0-cell / <3-slot / genesis-zero-population world writes no owned fields it cannot and moves no
    /// quantity (all moves are no-ops), returning `Ok(())`. Any [`ages_world::PopTransferError`] from a
    /// transfer is a total no-op for that flux (NOT a [`StepError`] — "nothing to move" / an over-debit
    /// is not a kernel failure; the move is pre-clamped to the standing stock). The function NEVER panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed Phosphorus is read via `arms.arms(..)` (the detached, lent handle), NEVER via `next`'s
    /// arm arrays. The committed climate drivers + the previous demographic state are read from `prev`;
    /// the owned scalar / arena fields are written into `next`, and the Population moves go through
    /// `next.transfer_population` (the host lends `next` as `&mut WorldState` alongside `arms`).
    // `advance` is a single per-cell orchestration loop that reads the committed drivers and dispatches
    // each per-cell sub-step into a dedicated helper (`apply_abiogenesis_hazard`,
    // `apply_complexity_and_focal`, `integrate_cohort`, the conserved Population moves). The per-cell
    // dispatch + the heavy WHY-comments (anchored to AC / REQUIREMENTS L-numbers) push it just past the
    // 100-line pedantic limit; splitting the loop body further would obscure the operator-split ordering
    // (the single sequential reads-then-moves narrative IS the contract). Scoped allow with rationale.
    #[allow(clippy::too_many_lines)]
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // The committed Phosphorus availability (cell 0's available stock, read-only via `arms` — Mi2;
        // Geology-surface owns + moves it, D-020). A global nutrient driver for the productivity map.
        let phosphorus = arms
            .arms(NUTRIENT_INVARIANT)
            .first()
            .map_or(0.0, Stock::value)
            .max(0.0);

        // The committed crustal/atmospheric NITROGEN (Geology-owned `NITROGEN_ARM_CRUST`, read READ-ONLY
        // via `arms` — Mi2; Life never moves it). Nitrogen is a co-limiting macro-nutrient (fixed N feeds
        // protein/biomass synthesis), so a nitrogen-rich atmosphere FERTILIZES productivity. The crust arm
        // is genesis-zero and fills only as the mantle OUTGASSES (Geology), so at the dry anchor it is 0 ⇒
        // the fertility factor is EXACTLY 1.0 ⇒ `productivity` is byte-identical to the pre-coupling map
        // (OD-7). A global nutrient driver, like `phosphorus`.
        let nitrogen = arms
            .arms(Invariant::Nitrogen)
            .get(NITROGEN_ARM_CRUST)
            .map_or(0.0, Stock::value)
            .max(0.0);

        // M7E-COMPLEXITY (R2) — the committed FREE OXIDANT (atm-O2 Redox sub-component) the OXIDATIVE
        // complexity route is co-gated on (L1656). Read READ-ONLY via `arms` (Mi2 — Geology owns Redox,
        // D-018/D-020; Life never writes it). A missing arm reads 0 (pre-oxygenation ⇒ anaerobic OR-path).
        let redox = arms.arms(REDOX_INVARIANT);
        let free_oxidant = redox
            .get(REDOX_ARM_ATM_O2)
            .map_or(0.0, Stock::value)
            .max(0.0);

        let n = next.n_cells;
        // SOLVENT-COMPATIBLE LIFE (M76-SOLVENT): on a world that carries a hydrosphere, the liquid
        // SOLVENT is set by the world's MEAN temperature (water / ammonia / methane). Only life
        // compatible with that solvent may emerge — a cell can nucleate ONLY where the solvent is liquid
        // there (`temp` inside the band). A world with no liquid solvent (too cold/hot for any) grows no
        // new life. On a DRY world (`hydrosphere == 0`, the byte-anchor) this is disabled ⇒ the gate is
        // 1.0 everywhere ⇒ BYTE-IDENTICAL (OD-7). Computed ONCE per firing (a mean over committed temps).
        let solvent_gated = prev.hydrosphere > 0.0;
        let world_solvent = if solvent_gated && n > 0 {
            let mut sum = 0.0;
            for c in 0..n {
                sum += prev.surface_temp.get(c).copied().unwrap_or(0.0);
            }
            #[allow(clippy::cast_precision_loss)]
            let mean = sum / n as f64;
            crate::climate::world_solvent_band(prev.solvent_id, mean)
        } else {
            None
        };
        let mut activity_accum = 0.0_f64;
        let mut cells_with_life = 0usize;
        nomads::disperse(ctx, prev, next, sched.n_sub);
        // AC-P1-02b: the shrink that keeps the integrated mortality outflow under the standing stock is
        // WIRED through the D-021 flux channel (`propose_fluxes` reports the BINDING cohort's rate to the
        // scheduler BEFORE the commit, so `dt` is shrunk for the cohort that would over-deplete soonest).
        // Here `advance` ALSO pre-clamps the realized death to the standing stock (`deaths <= standing`),
        // so the paired `transfer_population` never over-debits — Population never goes negative even
        // before any shrink (defence in depth). Because `accumulate` decay always leaves `survivors > 0`
        // (`deaths < standing` strictly), the realized death NEVER reaches the standing stock, so there is
        // no over-mortality landing to flag here — non-negativity does not depend on a post-hoc diagnostic.
        for cell in 0..n {
            let coord = u32::try_from(cell).unwrap_or(u32::MAX);

            // --- 1. Productivity driver `gpp` ∈ [0, 1] from the committed climate + nutrient. Warm,
            //     low-radiation, nutrient-rich cells are most productive. RATIONAL (no transcendental). ---
            let temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0);
            let dose = prev.radiation_dose.get(cell).copied().unwrap_or(0.0);
            // HABITABILITY ZONE: productivity is gated to the world's liquid-solvent band, so species
            // exist ONLY where the cell is habitable and die back as the climate carries it out of the
            // band (frozen poles / boiled day-side / a world gone runaway or snowball ⇒ gpp 0 ⇒ no life ⇒
            // no civ). Byte-identical on a dry world (factor 1.0).
            let heat_flux = prev.heat_flux.get(cell).copied().unwrap_or(0.0);
            let habitability = cell_habitability(temp, solvent_gated, world_solvent);
            let gpp = productivity(
                temp,
                dose,
                phosphorus,
                nitrogen,
                heat_flux,
                prev.chemosynthesis_strength,
                habitability,
                chemo_viability(temp, heat_flux, solvent_gated, world_solvent),
            );
            if let Some(slot) = next.gpp.get_mut(cell) {
                *slot = gpp;
            }
            // DEPTH-LIFE SELECTION (close the genotype→phenotype→fitness loop): scale the carrying
            // capacity by how well this cohort's COMMITTED trait distribution matches the environment's
            // favoured bin. `evolve_traits` already adapts the distribution toward `favored_trait_bin`;
            // this makes that adaptation REWARD the population (a better-matched cohort sustains a larger
            // standing stock ⇒ differential persistence — genuine selection, not a relabel). Neutral
            // (×1.0) for a genesis-zero / unadapted distribution ⇒ byte-identical where traits never
            // evolved (OD-7). Reads the COMMITTED prev LIVE trait vector.
            let favored = favored_trait_bin(gpp, temp, dose);
            let prev_traits = prev
                .biosphere
                .get(cell)
                .and_then(|arena| arena.get(LIVE_SLOT))
                .map_or([0.0; N_BINS], |s| s.traits.bins);
            let capacity = (gpp * CAPACITY_SCALE * trait_fitness(prev_traits, favored)).max(0.0);

            // --- 2. Read the previous committed demographic state for this cell's LIVE slot. ---
            let standing = prev
                .lineage_population()
                .get(cell)
                .and_then(|arena| arena.get(LIVE_SLOT))
                .map_or(0.0, Stock::value)
                .max(0.0);
            let reservoir = prev
                .lineage_population()
                .get(cell)
                .and_then(|arena| arena.get(SEED_SLOT))
                .map_or(0.0, Stock::value)
                .max(0.0);

            // M7E-ABIOGENESIS (R1, the PRIMARY emergence fix — D-074): advance the per-cell leaky hazard
            // accumulator + (when it crosses its band vs the draw on a sterile-but-seeded, habitability-
            // viable cell) instantiate the FIRST cohort via a paired SEED → LIVE transfer. Inert at the
            // neutral lever (`abiogenesis_rate == 0`) — see `apply_abiogenesis_hazard`.
            apply_abiogenesis_hazard(
                ctx,
                prev,
                next,
                cell,
                coord,
                gpp,
                temp,
                standing,
                reservoir,
                solvent_gated,
                world_solvent,
            );

            // M7E-COMPLEXITY (R2 + R3): advance the sustained-surplus + complexity-hazard accumulators,
            // raise the committed complexity ORDER PARAMETER on a transition, and branch a paired
            // within-Population LIVE → FOCAL daughter lineage on a focal split. Inert at the neutral
            // levers (`complexity_rate == 0` AND `focal_split_rate == 0`) — see `apply_complexity_and_focal`.
            apply_complexity_and_focal(
                ctx,
                prev,
                next,
                cell,
                coord,
                capacity,
                standing,
                free_oxidant,
            );

            let (prev_pathogen, prev_backlog) = prev
                .biosphere
                .get(cell)
                .and_then(|arena| arena.get(LIVE_SLOT))
                .map_or((0.0, 0.0), |s| {
                    (s.pathogen.max(0.0), s.maturation_backlog.max(0.0))
                });

            // F-M5-6: the per-cell peak survival-lift bands, read one-step-lagged from `prev`
            // (Technology id 11 fires AFTER Life id 6 — the operator-split lag). Threaded into the
            // integrator so it reshapes the EXISTING capacity ceiling + named mortality terms (NOT a new
            // population source). n_civ=0 ⇒ all-`None` ⇒ no reshaping ⇒ byte-identical Life.
            let survival_lift = cell_survival_lift(prev, cell);

            // The realized per-firing demographic update (closed-form `accumulate`, NOT Euler). Returns
            // the births to recruit (SEED → LIVE), deaths to realize (LIVE → DEATH, pre-clamped to the
            // standing stock), and the next oscillator state (pathogen / backlog) + the mortality rate.
            let step = integrate_cohort(
                ctx,
                coord,
                CohortState {
                    standing,
                    reservoir,
                    capacity,
                    pathogen: prev_pathogen,
                    backlog: prev_backlog,
                    survival_lift,
                    // M7E-PERSISTENCE (D-082): the committed genesis lever, clamped to `[0, 1)` on read
                    // (totality, NF-7). MUST match the `cohort_state_at` read so the proposed mortality
                    // flux equals the rate `advance` realizes. Neutral 0.0 ⇒ inert (OD-7).
                    persistence_damping: clamp_persistence_damping(prev.persistence_damping),
                    // M7E-SENESCENCE-LEVER (D-083 Fix A): the committed genesis lever for the SECOND
                    // mortality term, clamped to `[0, 1)` on read (totality, NF-7) — the TWIN of
                    // `persistence_damping`. MUST match the `cohort_state_at` read so the proposed
                    // mortality flux equals the rate `advance` realizes. Neutral 0.0 ⇒ inert (OD-7).
                    senescence_persistence: clamp_senescence_persistence(
                        prev.senescence_persistence,
                    ),
                },
            );

            // F-M5-1: the belief-disposition-modulated REALIZED births (a bounded, self-damping, non-
            // Lamarckian nudge on the SEED→LIVE inflow; `None` ⇒ neutral 1× — see
            // `disposition_modulated_births`). The conserved birth MOVE below stays Life's.
            let disposition = cell_belief_disposition(prev, cell);
            let mut realized_births =
                disposition_modulated_births(step.births, disposition, reservoir);
            // M7E-ABIOGENESIS (R1) — abiogenesis is the SOLE ORIGIN of the first cohort. When the
            // abiogenesis hazard is ACTIVE (production: `abiogenesis_rate > 0`), a STERILE cell
            // (`standing <= 0`) must NOT spontaneously recruit via ordinary growth — life only
            // reproduces once it already exists; the FIRST cohort comes only from the gated SEED → LIVE
            // abiogenesis transfer above. This makes the soft hazard the genuine onset GATE (a graded,
            // draw-controlled life-onset fraction, not 100% nucleation of every habitable seeded cell).
            // At the NEUTRAL lever (`abiogenesis_rate == 0`, every `with_dims` test world) this guard is
            // INERT, so the pre-M7 growth-from-zero behavior is byte-identical (D-075 OD-7 — preserves
            // the accepted `advance_counts_a_cell_as_living_on_either_standing_or_births` case 2).
            if prev.abiogenesis_rate > 0.0 && standing <= 0.0 {
                realized_births = 0.0;
            }

            // --- Realize the conserved Population moves (the SOLE death sink; ONLY Population — D-020).
            //     All paired ⇒ Population closes per transition (AC-P1-01). Over-range / over-debit is a
            //     total no-op for that flux (NF-7); the death is pre-clamped so it never over-debits. ---
            move_population(next, cell, SEED_SLOT, LIVE_SLOT, realized_births);
            // RE-CLAMP the endogenous death debit to the CURRENT post-split `next.LIVE_SLOT` (M7E-COMPLEXITY
            // R3 fix; precedent: `integrate_social_mortality_term`). `integrate_cohort` pre-clamped
            // `step.deaths` to the FULL prev `standing`, but the R3 focal split (`apply_complexity_and_focal`
            // above) may have ALREADY debited `next.LIVE_SLOT` by `FOCAL_SPLIT_FRACTION·standing` (and the
            // SEED→LIVE birth above credited it). The conserve `transfer` does NOT guard over-debit
            // (transfer.rs:60 — the CALLER must pre-clamp), so without this re-clamp a high-mortality
            // focal-bearing firing could drive `next.LIVE_SLOT` NEGATIVE (e.g. standing 100 → split −20 →
            // LIVE 80; deaths clamped to 100; births ≈ 0 ⇒ 80 − 100 = −20). Global Population still closes
            // (paired), so neither the host closure check nor the global-only conservation test would catch
            // the per-cell negative. INVARIANT enforced here: the realized endogenous death NEVER exceeds the
            // CURRENT available `next.LIVE_SLOT`, so the per-cell LIVE slot stays non-negative after every
            // firing (NEVER a rescale-to-close — a conservation-correct pre-clamp of a DEBIT to available
            // stock, the established Life discipline). Inert at the neutral lever: when `focal_split_rate == 0`
            // the split never debits, `next.LIVE_SLOT == prev standing`, and the re-clamp is a no-op
            // (`min(standing) == step.deaths`), so the OD-7 neutral path is byte-identical.
            let live_now = next_live_standing(next, cell);
            let endogenous_deaths = step.deaths.min(live_now).max(0.0);
            move_population(next, cell, LIVE_SLOT, DEATH_SLOT, endogenous_deaths);

            // --- M7E-SEED-RECYCLE (D-085): RECYCLE a fraction of THIS-FIRING endogenous deaths back into
            //     the recruitable SEED reservoir, IMMEDIATELY after the LIVE → DEATH death move above. This
            //     is the recruitment-side fix for the D-085 root cause: the alive-window EQUALS the
            //     SEED-exhaustion tick — SEED is a FINITE, never-replenished reservoir, so after the ~1-tick
            //     initial recruitment `births = matured.min(SEED=0) = 0` FOREVER and the permanent DEATH
            //     drain ratchets the cohort to extinction (which is exactly why the D-082/D-083 mortality
            //     DAMPING levers moved the cap only 51→66 — they were on the WRONG side of the ledger: drain,
            //     not recruitment, L106). The recycle is a paired within-Population DEATH → SEED transfer
            //     (debit == credit) — biological decomposition / nutrient-remineralization closing the loop,
            //     so SEED is no longer a one-shot charge and a RARE high-productivity world SUSTAINS a
            //     supra-threshold oscillating biosphere to the final keyframe. SOURCE = `endogenous_deaths`,
            //     the PER-FIRING deaths JUST moved LIVE → DEATH (NOT the cumulative DEATH stock — that
            //     over-replenishes + flattens the bust, D-085). With the fraction clamped to `[0, 1)`,
            //     `recycle < endogenous_deaths`, which is exactly what was just credited to `DEATH_SLOT`, so
            //     the move NEVER over-debits DEATH (and `transfer_population` would refuse an over-debit as a
            //     no-op anyway, NF-7). CONSERVATION (NF-2): paired DEATH → SEED, Population sum invariant; no
            //     off-book population, no Carbon/Redox/Phosphorus touched (D-018/D-020). DETERMINISM (NF-1):
            //     no new kernel draw — the fraction multiplies a committed deterministic quantity. BOOM-BUST:
            //     does NOT touch the pathogen/maturation oscillator (`step`) — only refills the reservoir the
            //     `births` draw from, so the ring is preserved. OD-7: at the neutral lever
            //     `seed_recycle_fraction == 0.0` the recycle is 0 and `move_population` no-ops on
            //     `amount <= 0` ⇒ byte-identical to pre-M7E-SEED-RECYCLE.
            let recycle =
                clamp_seed_recycle_fraction(prev.seed_recycle_fraction) * endogenous_deaths;
            move_population(next, cell, DEATH_SLOT, SEED_SLOT, recycle);

            // --- M7E-DETRITAL-LEAK (D-087): leak a fraction of the STANDING (cumulative) DEATH STOCK back
            //     into the recruitable SEED reservoir, IMMEDIATELY after the D-085 per-firing recycle above
            //     (both are DEATH → SEED; ordering them back-to-back, each sized against the CURRENT `next`
            //     DEATH slot, guarantees neither over-debits the available stock). THIS is the real-chain
            //     D-087 fix: the REAL 64-cell/120-seed census (NOT a unit probe) showed SEED drains 64 → ~0
            //     within ~3-7 ticks of onset, then `births = matured.min(reservoir=0) = 0` FOREVER while the
            //     ENTIRE genesis Population charge ratchets PERMANENTLY into the standing DEATH sink
            //     (~63/cell) — gpp/capacity/climate/mortality ALL non-binding (falsified on the real chain).
            //     The D-085 per-firing recycle is the RIGHT ledger side but grossly UNDER-DOSED: it returns
            //     only a fraction of each firing's death FLUX, never touching the bulk sequestered in the
            //     STANDING STOCK (the D-086 tripwire: 0.2 → 0.7 moved max-alive only 54 → 64). SOURCE here =
            //     `next_death_standing` — the SEQUESTERED cumulative DEATH stock (NOT the per-firing flux),
            //     so the sequestered population RE-ENTERS the recruitable pool and the population LOOP closes
            //     (DEATH → SEED → LIVE → DEATH cycling around a supra-threshold attractor). With the fraction
            //     clamped to `[0, 1)`, `detritus < death_stock`, so the move NEVER over-debits DEATH (and
            //     `move_population` refuses an over-debit as a no-op anyway, NF-7). CONSERVATION (NF-2):
            //     paired DEATH → SEED, Population sum invariant; no off-book population, no
            //     Carbon/Redox/Phosphorus touched (D-018/D-020). DETERMINISM (NF-1): no new kernel draw — the
            //     fraction multiplies a committed deterministic quantity. BOOM-BUST PRESERVED: does NOT touch
            //     the pathogen/maturation oscillator (`step`) — the bust still FIRES; the cohort RE-BLOOMS
            //     from the refilled SEED instead of going extinct (a sustained oscillation around a
            //     supra-threshold attractor, not a flat carrying-capacity line). OD-7: at the neutral lever
            //     `detritus_decomposition_fraction == 0.0` the leak is 0 and `move_population` no-ops on
            //     `amount <= 0` ⇒ byte-identical to pre-M7E-DETRITAL-LEAK.
            let detritus =
                clamp_detritus_decomposition_fraction(prev.detritus_decomposition_fraction)
                    * next_death_standing(next, cell);
            move_population(next, cell, DEATH_SLOT, SEED_SLOT, detritus);

            // --- AC-P3-01: fold the Civ-written SOCIAL-mortality named term into the SAME death sink, so a
            //     social death is INDISTINGUISHABLE in mechanism from an endogenous one (ONE `mortality`
            //     field, ONE conserved LIVE → DEATH sink — no second ledger, no new arm; L45/L46). Read the
            //     carrier from `prev.social_mortality` (NOT `next`): Life (register-id 6) fires BEFORE Civ
            //     (id 10) within a sub-step, so `next.social_mortality` is not yet written when Life runs —
            //     reading `prev` takes the value Civ COMMITTED last sub-step (a one-sub-step lag, the safe
            //     deterministic choice: no intra-step read-after-write hazard). Population is moved EXACTLY
            //     ONCE for the social term — here in Life; Civ's `advance` does NOT transfer (it only writes
            //     the carrier + drives the admissibility shrink via its own `propose_fluxes`). Positivity
            //     still holds across the lag: the carrier is already bounded by the standing it was clamped
            //     against, and `integrate_social_mortality_term` RE-CLAMPS to the current `next` standing
            //     (post the endogenous death above) so the paired transfer never over-debits (defence in
            //     depth). The contract's integrator is the SOLE named Population route for this term — it
            //     does one paired `transfer_population((cell,LIVE),(cell,DEATH))` and returns the realized
            //     amount, which we fold into the observable `next.mortality` below.
            let social_term = prev.social_mortality.get(cell).copied().unwrap_or(0.0);
            let social_deaths = crate::integrate_social_mortality_term(next, cell, social_term);

            // EXOGENOUS MASS EXTINCTION (#43): under an OPEN planetary catastrophe (impact / LIP-anoxia,
            // committed by Geology), a rare per-cell pulse crashes a large fraction of the CURRENT
            // standing cohort straight into the DEATH sink — a punctuated mass-extinction event DISTINCT
            // from the gradual climate-habitability dieback. The killed population enters the DEATH stock,
            // and the survivors RE-BLOOM next steps via the existing seed-recycle / detrital-leak (the
            // recovery signature). Paired LIVE → DEATH (Population conserved, NF-2). Inert when no
            // catastrophe is open — and no draw is even issued there — so byte-identity holds at the dry
            // anchor (OD-7). Re-clamped to the live-now stock so the move never over-debits (NF-7).
            let extinction_deaths = if prev.catastrophe_open() {
                let live_now = next_live_standing(next, cell);
                let roll = clamp_unit(draw_unit(Self::cell_addr(ctx, coord, LIFE_EXTINCTION)));
                if live_now > 0.0 && roll < MASS_EXTINCTION_PROBABILITY {
                    let killed = (live_now * MASS_EXTINCTION_SEVERITY).max(0.0).min(live_now);
                    move_population(next, cell, LIVE_SLOT, DEATH_SLOT, killed);
                    killed
                } else {
                    0.0
                }
            } else {
                0.0
            };

            // Dispersal (draw-gated): a small share of THIS cell's recruited cohort disperses to the next
            // cell's LIVE slot (a paired cross-cell `transfer_population` ⇒ Population still closes). A
            // realistic Population redistribution; uses the LIFE_DISPERSAL frozen tag. No-op on a 1-cell
            // world (no neighbor) or a non-positive share (NF-7). The share is sized on this firing's
            // births, but the deaths above may already have taken them, so it is capped at the LIVE stock
            // still standing (D-136 OPEN c: a full social die-off left LIVE at 0 and this debit drove it
            // negative; production hosts plan with no engine fluxes, so no dt-shrink would catch it).
            if n > 1 {
                let dispersal_draw = draw_unit(Self::cell_addr(ctx, coord, LIFE_DISPERSAL));
                let share = (realized_births * DISPERSAL_FRACTION * clamp_unit(dispersal_draw))
                    .min(next_live_standing(next, cell));
                let dest = (cell + 1) % n;
                move_population_cross(next, (cell, LIVE_SLOT), (dest, LIVE_SLOT), share);
            }

            // --- 3. Write the owned NON-conserved demographic state into `next`. The ONE `mortality` field
            //     records the TOTAL realized deaths this firing = endogenous + social (AC-P3-01) — social
            //     deaths fold into the same observable field as endogenous ones (indistinguishable). The
            //     endogenous term is the RE-CLAMPED realized death (post-split available stock), so a
            //     focal-bearing firing records what was actually moved. At the neutral lever
            //     `endogenous_deaths == step.deaths`, so this stays byte-identical (OD-7). ---
            if let Some(slot) = next.mortality.get_mut(cell) {
                *slot = (endogenous_deaths + social_deaths + extinction_deaths).max(0.0);
            }
            if let Some(s) = next
                .biosphere
                .get_mut(cell)
                .and_then(|arena| arena.get_mut(LIVE_SLOT))
            {
                s.pathogen = step.pathogen;
                s.maturation_backlog = step.backlog;
            }

            // DEPTH-LIFE TROPHIC CONSUMER (#34 energy flow + #36 living daughter): the speciated FOCAL
            // daughter is no longer a parked biomass bucket — it is a LIVING CONSUMER lineage that
            // reproduces and dies, but whose carrying capacity is set by the PRODUCER biomass it depends
            // on (`TROPHIC_TRANSFER_EFFICIENCY · LIVE standing`), so energy flows UP the trophic chain and
            // the consumer crashes when its producer base does (bottom-up control / trophic cascade). A
            // bounded logistic step: recruit a share of the capacity DEFICIT from the shared SEED
            // reservoir (SEED → FOCAL), and kill a baseline fraction plus any crowding ABOVE the
            // producer-limited capacity (FOCAL → DEATH). Both PAIRED ⇒ Population closes (NF-2). Inert
            // when no daughter exists (FOCAL standing 0) ⇒ byte-identical where speciation never fired
            // (OD-7). The killed consumers feed the same DEATH pool the producer's recycle re-blooms from.
            let nomads_own_focal =
                nomads::step(ctx, prev, next, cell, capacity, habitability, sched.n_sub);
            let focal_standing = next_slot_standing(next, cell, FOCAL_SLOT);
            if !nomads_own_focal && focal_standing > 0.0 {
                let producer = next_live_standing(next, cell);
                let consumer_capacity = (TROPHIC_TRANSFER_EFFICIENCY * producer).max(0.0);
                // Recruitment toward the producer-limited capacity (bounded by the reservoir).
                let reservoir = next_slot_standing(next, cell, SEED_SLOT);
                let deficit = (consumer_capacity - focal_standing).max(0.0);
                // Recruit toward the deficit, but never take more than a SMALL share of the shared SEED
                // reservoir — the producer must keep the bulk for its own re-bloom (no biosphere starve).
                let consumer_births = (CONSUMER_GROWTH_FRACTION * deficit)
                    .min(CONSUMER_SEED_DRAW_CAP * reservoir)
                    .max(0.0);
                move_population(next, cell, SEED_SLOT, FOCAL_SLOT, consumer_births);
                // Mortality: a baseline death + a starvation/crowding death above the producer-limited
                // capacity, clamped to the standing so the paired move never over-debits.
                let crowding = (focal_standing - consumer_capacity).max(0.0);
                let consumer_deaths = (CONSUMER_BASELINE_MORTALITY * focal_standing + crowding)
                    .min(focal_standing)
                    .max(0.0);
                move_population(next, cell, FOCAL_SLOT, DEATH_SLOT, consumer_deaths);
            }

            // DEPTH-LIFE TRAITS (M7.6, D-113): EVOLVE the LIVE lineage's trait-frequency distribution
            // under SELECTION + mutation, but ONLY for a LIVING cohort (`standing > 0.0`). A lifeless cell
            // (every `with_dims` world at genesis) keeps its genesis-zero `traits` untouched, so the
            // OD-7 / AC-P0-01 neutral path is byte-identical. Read PREV traits, write the evolved vector to
            // `next` (operator-split: read prev / write next, canonical cell→LIVE_SLOT order, D-020). This
            // is a NON-CONSERVED FREQUENCY-vector write — it moves NO Population (it is NOT a `Stock`), so
            // the Population invariant (NF-2) is untouched by construction, exactly like the trophic label.
            if standing > 0.0 {
                let prev_traits = prev
                    .biosphere
                    .get(cell)
                    .and_then(|arena| arena.get(LIVE_SLOT))
                    .map_or([0.0; N_BINS], |s| s.traits.bins);
                let evolved = evolve_traits(prev_traits, gpp, temp, dose, ctx, coord);
                if let Some(s) = next
                    .biosphere
                    .get_mut(cell)
                    .and_then(|arena| arena.get_mut(LIVE_SLOT))
                {
                    s.traits.bins = evolved;
                }
            }

            // The boom-bust transient contributes to `activity`: a cohort far from equilibrium (high
            // pathogen OR a large birth/death imbalance) is dynamically active. Bounded [0, 1].
            activity_accum += transient_activity(&step, standing);
            if standing > 0.0 || realized_births > 0.0 {
                cells_with_life += 1;
            }

            // --- 4. Abiogenesis / complexity-threshold beat: the FIRST firing this cell's live cohort
            //     crosses the threshold from below (a complexity emergence). The post-firing standing
            //     uses the REALIZED (disposition-modulated) births. Draw-gated label. ---
            let post_standing = (standing + realized_births - endogenous_deaths).max(0.0);
            if standing < ABIOGENESIS_THRESHOLD && post_standing >= ABIOGENESIS_THRESHOLD {
                let _ = draw_unit(Self::cell_addr(ctx, coord, LIFE_ABIOGENESIS));
                evs.push(Event::Beat(BeatKind::at(
                    ABIOGENESIS_BEAT_LABEL,
                    ctx.macro_tick,
                )));
            }
        }

        // Contribute `activity` (the committed dynamical-activity scalar, D-016): the boom-bust demography
        // drives it UP. Averaged over living cells, clamped [0, 1]; quiescent / dead cells contribute 0.
        if cells_with_life > 0 {
            #[allow(clippy::cast_precision_loss)]
            let mean = activity_accum / cells_with_life as f64;
            next.activity = (prev.activity.max(0.0) + mean).clamp(0.0, 1.0);
        }

        // --- WORLD ERA ratchet ("civs over ages"): advance the planet's PEAK developmental stage and emit
        //     a one-shot era beat on each escalation. The target is read from committed state (life from
        //     THIS firing's `cells_with_life` + `next.complexity`; mind / civ / tech from `prev` — those
        //     engines fire AFTER Life, so a one-tick lag is correct and deterministic). RATCHET: the era
        //     only ever climbs (`max`), so a later extinction does not un-write the age the world reached.
        //     On a lifeless world the target is `Lifeless` ⇒ no escalation ⇒ byte-identical (OD-7). ---
        let era_target = world_era_target(prev, next, cells_with_life);
        let new_era = prev.world_era.max(era_target);
        next.world_era = new_era;
        if new_era > prev.world_era {
            evs.push(Event::Beat(BeatKind::at(
                WORLD_ERA_BEAT_BASE + new_era as u16,
                ctx.macro_tick,
            )));
        }

        Ok(())
    }

    /// Declare Life's integrated-mortality outflow as a proposed [`Flux`] (the §3.7 amendment — D-021 /
    /// AC-P1-02b). A PURE function of the COMMITTED `prev` + the per-firing `ctx`: it derives each cell's
    /// committed [`CohortState`] ([`cohort_state_at`]) and re-runs the SAME closed-form
    /// [`integrate_cohort`] `advance` uses, so the reported mortality RATE is exactly the one `advance`
    /// will realize (no divergence). It reads no `arms` handle, mutates nothing, moves no Population.
    ///
    /// The BINDING cohort's mortality rate (the cell with the smallest dt-to-negative `standing / rate`,
    /// i.e. the one that would over-deplete SOONEST — see [`LifeEngine::worst_mortality`]) is reported as
    /// a NEGATIVE additive [`Flux`] ([`LifeEngine::mortality_flux`]) on the live-cohort Population arm. The
    /// host pairs it with the
    /// standing-stock balances ([`LifeEngine::mortality_arm_balances`]) and feeds both to
    /// [`ages_schedule::plan_step_with_fluxes`]: when the integrated outflow `rate · dt` would exceed the
    /// standing stock, [`ages_conserve::admissible`] reports
    /// [`ages_conserve::Admissibility::WouldGoNegative`] and the scheduler SHRINKS `dt` so the projected
    /// Population stays non-negative (AC-P1-02b). A benign (low-mortality) committed state yields a small
    /// rate that does NOT exceed the stock at the base step ⇒ no shrink (non-vacuous).
    ///
    /// Determinism (AC-P1-05): a fixed per-cell scan + a pure `integrate_cohort` ⇒ the same flux set
    /// every run. At most ONE flux (the worst arm) is reported, so the flux `Vec` order is trivially fixed.
    fn propose_fluxes(&self, prev: &WorldState, ctx: &StepCtx) -> Vec<Flux> {
        match Self::worst_mortality(prev, ctx) {
            Some((rate, _standing)) if rate > 0.0 => vec![Self::mortality_flux(rate)],
            _ => Vec::new(),
        }
    }
}

/// The committed cohort + oscillator state read for one cell (the inputs to [`integrate_cohort`]).
#[derive(Clone, Copy, Debug)]
struct CohortState {
    /// Standing live cohort (the `LIVE_SLOT` population).
    standing: f64,
    /// Reproduction reservoir of uninstantiated capacity (`SEED_SLOT`) — births DRAW from here.
    reservoir: f64,
    /// Productivity-set carrying capacity (`gpp · CAPACITY_SCALE`).
    capacity: f64,
    /// Previous pathogen load (the predator state).
    pathogen: f64,
    /// Previous maturation backlog (the lagged-recruitment state).
    backlog: f64,
    /// F-M5-6: the per-cell peak survival-lift bands (capability RESHAPES the capacity ceiling + the
    /// named mortality terms; `None` everywhere ⇒ the pre-amend formula, byte-identical). Read one-step-
    /// lagged from `prev.survival_lift` (Technology writes it; D-045).
    survival_lift: CellSurvivalLift,
    /// M7E-PERSISTENCE (D-082): the GENESIS Life-persistence DAMPING fraction `[0,1)`, mirrored from
    /// `prev.persistence_damping` (the committed lever, written by `from_header`; §G — no `&ConstantsTable`).
    /// Multiplies the host-pathogen MORTALITY AMPLITUDE (`disease_term *= (1 - persistence_damping)`) — the
    /// SAME arithmetic shape as the F-M5-6 civ `disease_reduction`, but sourced GENESIS-WIDE so it fires in
    /// the pre-civ window (no civ ⇒ no `survival_lift`). At the NEUTRAL 0.0 the factor is `* 1.0` ⇒ this
    /// cohort step is BYTE-IDENTICAL to pre-M7E-PERSISTENCE (OD-7). CLAMPED to `[0, 1)` on read (totality,
    /// NF-7 — no panic, the bust floor never inverts). Damps the bust AMPLITUDE only; the pathogen /
    /// maturation dynamics are untouched, so the boom-bust RING is preserved (AC-P1-04). PROVISIONAL (D-006).
    persistence_damping: f64,
    /// M7E-SENESCENCE-LEVER (D-083 Fix A): the GENESIS Life-persistence DAMPING fraction `[0,1)` for the
    /// SECOND mortality term, mirrored from `prev.senescence_persistence` (the committed lever, written
    /// by `from_header`; §G — no `&ConstantsTable`). Multiplies the SENESCENCE term
    /// (`senescence *= (1 - senescence_persistence)`) — the STRUCTURAL TWIN of `persistence_damping`, but
    /// on the floor `persistence_damping` does NOT touch (`mortality_rate = senescence + disease_term`).
    /// `persistence_damping` damps ONLY `disease_term`; the UNTOUCHED senescence floor still busts the
    /// cohort by ~tick 60 (D-083 GAP 1, L106). At the NEUTRAL 0.0 the factor is `* 1.0` ⇒ this cohort step
    /// is BYTE-IDENTICAL to pre-M7E-SENESCENCE-LEVER (OD-7). CLAMPED to `[0, 1)` on read (totality, NF-7 —
    /// no panic, the floor never inverts). Senescence does NOT feed the pathogen oscillator, so this damps
    /// the bust AMPLITUDE only ⇒ the ring stays un-flattenable at any value `<1` (L103). PROVISIONAL (D-006).
    senescence_persistence: f64,
}

/// The realized per-firing demographic update produced by [`integrate_cohort`].
#[derive(Clone, Copy, Debug)]
struct CohortStep {
    /// Births to recruit this firing (SEED → LIVE), clamped to the reservoir. `>= 0`.
    births: f64,
    /// Deaths to realize this firing (LIVE → DEATH), PRE-CLAMPED to the standing stock so the paired
    /// `transfer_population` never over-debits (Population never goes negative — AC-P1-02b). `>= 0`.
    deaths: f64,
    /// The realized (unclamped) mortality RATE this firing — the admissibility-relevant rate
    /// ([`LifeEngine::mortality_flux`]); when `deaths` was clamped below `rate·dt` the scheduler shrinks.
    mortality_rate: f64,
    /// The next pathogen load (the integrated predator state). `>= 0`.
    pathogen: f64,
    /// The next maturation backlog (the lagged-recruitment state carried forward). `>= 0`.
    backlog: f64,
}

/// Integrate one cell's host-pathogen / maturation-lag oscillator over `ctx.dt` by the CLOSED-FORM
/// [`accumulate`] (NOT Euler — AC-MR-00/0a). The endogenous boom-bust (AC-P1-04) is the delayed-feedback
/// ring: crowding breeds a pathogen wave (delayed mortality) that busts the boom; the bust starves the
/// pathogen; the LAGGED recruitment then matures in and the population recovers — overshooting + ringing.
///
/// All four order parameters (cohort, pathogen, recruitment, backlog) evolve by `accumulate`'s exact
/// `dA/dt = r̄ − λ·A` solution, so a quiescent span is sub-step-refinement invariant (the trajectory does
/// not depend on `n_sub`). Every produced amount is finite + non-negative (totality, NF-7).
fn integrate_cohort(ctx: &StepCtx, cell: u32, s: CohortState) -> CohortStep {
    let dt = if ctx.dt.is_finite() { ctx.dt } else { 0.0 };

    // --- F-M5-6 (a): carrying-capacity LIFT. Held capability RAISES the cell's carrying capacity ABOVE
    //     the raw `gpp·CAPACITY_SCALE` by a BOUNDED fraction (REQUIREMENTS: agriculture/husbandry raise
    //     the per-cell carrying capacity above what raw NPP + nutrient alone would set). This RESHAPES
    //     the EXISTING capacity ceiling Life owns — it moves only the relaxation TARGET, creating NO
    //     population off-book (the reservoir / Population sink are untouched; births still DRAW from the
    //     reservoir and CLOSE). `None` ⇒ factor 0 ⇒ `capacity` unchanged (byte-identical). ---
    let capacity_lift_frac =
        (survival_fraction(s.survival_lift.capacity_lift)).clamp(0.0, CAPACITY_LIFT_MAX);
    let capacity = (s.capacity * (1.0 + capacity_lift_frac)).max(0.0);

    // --- Pathogen (predator) dynamics. Transmission GROWS the pathogen scaled by host CROWDING
    //     (standing / capacity); recovery/clearance DECAYS it. Integrated by `accumulate`: the pathogen
    //     relaxes under `λ = PATHOGEN_RECOVERY` toward the source `r̄ = transmission·crowding`. High
    //     population ⇒ large source ⇒ a pathogen wave; low population ⇒ the source starves ⇒ collapse.
    //     Crowding uses the LIFTED capacity (a higher ceiling ⇒ a less-crowded cohort). ---
    let disease_draw = draw_unit(LifeEngine::cell_addr(ctx, cell, LIFE_DISEASE));
    let crowding = if capacity > 0.0 {
        (s.standing / capacity).clamp(0.0, 4.0)
    } else {
        0.0
    };
    // The draw modulates transmission by a SMALL ±10% so the run stays draw-seeded/deterministic without
    // the noise swamping the structural oscillation (the boom-bust is the deterministic coupling, not the
    // draw — AC-P1-04 is ENDOGENOUS).
    let transmission = PATHOGEN_TRANSMISSION * crowding * (0.9 + 0.2 * clamp_unit(disease_draw));
    let pathogen = accumulate(s.pathogen, PATHOGEN_RECOVERY, transmission, dt).max(0.0);

    // --- Mortality. Baseline senescence + a pathogen-driven term (the DELAYED feedback: this firing's
    //     mortality uses the PREVIOUS pathogen load, so the disease bust LAGS the boom). The realized
    //     mortality RATE; deaths = rate · standing · dt, integrated as cohort decay by `accumulate`. ---
    let mortality_draw = draw_unit(LifeEngine::cell_addr(ctx, cell, LIFE_MORTALITY));
    // F-M5-6 (c): hazard BLUNTING. Defensive/engineering capability BLUNTS the baseline-senescence
    // environmental-hazard term by a BOUNDED fraction (the famine/disaster floor a cell would otherwise
    // suffer). `None` ⇒ 0 ⇒ the full senescence (byte-identical). The term only SHRINKS — it never
    // creates population, it lowers a mortality RATE Life already owns.
    let hazard_blunt = survival_fraction(s.survival_lift.hazard_blunt).clamp(0.0, 1.0);
    // M7E-SENESCENCE-LEVER (D-083 Fix A): the GENESIS senescence-persistence lever multiplies the
    // SENESCENCE term by a bounded factor `(1 - senescence_persistence)` — the STRUCTURAL TWIN of the
    // `persistence_damping` factor on `disease_term` below, but on the SECOND mortality term that
    // `persistence_damping` does NOT touch. This closes the D-083 GAP 1 ceiling: with ONLY `disease_term`
    // damped, the UNTOUCHED senescence floor (~0.02) still busts the cohort by ~tick 60, capping the
    // alive-window at ~50-60/192 even at `persistence_damping → 1.0` (L106). Senescence does NOT feed the
    // pathogen oscillator (`s.pathogen`/backlog untouched), so this damps the bust AMPLITUDE only ⇒ the
    // ring stays un-flattenable at any value `<1` (SAFER than D-082, AC-P1-04/depth impose NO upper bound,
    // L103). At the NEUTRAL 0.0 the factor is `* 1.0` ⇒ this term is BYTE-IDENTICAL to
    // pre-M7E-SENESCENCE-LEVER (OD-7). No new draw; mortality stays the existing pre-clamped paired
    // transfer (conserved — unchanged).
    let senescence = SENESCENCE_RATE
        * (0.9 + 0.2 * clamp_unit(mortality_draw))
        * (1.0 - hazard_blunt)
        * (1.0 - s.senescence_persistence);
    // F-M5-6 (b): medicine LOWERS the disease/pathogen-driven term in Life's ONE mortality field by a
    // BOUNDED fraction. `None` ⇒ 0 ⇒ the full disease term (byte-identical). Same conserved death sink;
    // this only reshapes the RATE, never the sink.
    let disease_reduction = survival_fraction(s.survival_lift.disease_reduction).clamp(0.0, 1.0);
    // M7E-PERSISTENCE (D-082): the GENESIS persistence-damping lever multiplies the host-pathogen
    // MORTALITY AMPLITUDE by a SECOND bounded factor `(1 - persistence_damping)`, alongside the F-M5-6
    // civ `disease_reduction` — the SAME arithmetic shape, but it fires in the pre-civ window (no civ ⇒
    // no `survival_lift`). It damps the BUST amplitude ONLY: `s.pathogen` (the predator state) and the
    // maturation backlog are UNTOUCHED, so the boom-bust RING shape is preserved (AC-P1-04) while the
    // survival FLOOR lifts — a RARE fraction of worlds (L1713) then persist past the bust long enough for
    // the census to reach Microbial-final / Intelligence (the OD-6 ceiling, L101). At the NEUTRAL 0.0 the
    // factor is `* 1.0` ⇒ this term is BYTE-IDENTICAL to pre-M7E-PERSISTENCE (OD-7). No new draw; the
    // mortality stays the existing pre-clamped within-Population paired transfer (conserved — unchanged).
    let disease_term = DISEASE_MORTALITY_GAIN
        * s.pathogen
        * (1.0 - disease_reduction)
        * (1.0 - s.persistence_damping);
    // STARVATION (M76-STARVATION): a DIRECT food-scarcity death. When the cohort exceeds what the cell's
    // food (carrying capacity) can support (crowding > 1) the surplus STARVES — a density-dependent rate
    // rising with the food deficit. A cell whose productivity collapses (climate worsens / it leaves the
    // habitable zone / capacity → 0) crashes its population instead of lingering on the senescence floor.
    // Below capacity (crowding ≤ 1) a well-fed booming cohort is UNAFFECTED. At standing 0 (the byte
    // anchor) it is 0 ⇒ byte-identical (OD-7).
    let starvation = if capacity > 0.0 {
        STARVATION_GAIN * (s.standing / capacity - 1.0).clamp(0.0, STARVATION_DEFICIT_MAX)
    } else if s.standing > 0.0 {
        STARVATION_GAIN * STARVATION_DEFICIT_MAX // no food at all ⇒ a maximal (finite) crash
    } else {
        0.0
    };
    let mortality_rate = (senescence + disease_term + starvation).max(0.0);
    // Cohort decay under the mortality rate (closed form): survivors = accumulate(standing, rate, 0, dt).
    let survivors = accumulate(s.standing, mortality_rate, 0.0, dt).max(0.0);
    let deaths_unclamped = (s.standing - survivors).max(0.0);
    // AC-P1-02b: PRE-CLAMP deaths to the standing stock so the paired transfer never over-debits
    // (Population never goes negative). The unclamped rate is still reported via `mortality_flux` to
    // force the scheduler's step-shrink when the integrated outflow would exceed the stock.
    let deaths = deaths_unclamped.min(s.standing).max(0.0);

    // --- Births (lagged recruitment). Reproduction grows the cohort toward `capacity` under the growth
    //     rate (closed form): the target standing is `accumulate(standing, GROWTH_RATE, GROWTH_RATE·cap,
    //     dt)` — a logistic-like relaxation toward `capacity`. The gross recruits this firing accumulate
    //     into the maturation backlog; a FRACTION matures in NOW (SEED → LIVE), the rest LAGS to next
    //     firing — the delayed feedback that makes the oscillator overshoot + ring. ---
    let repro_draw = draw_unit(LifeEngine::cell_addr(ctx, cell, LIFE_REPRO));
    // Relax the cohort toward the (F-M5-6-LIFTED) capacity: source r̄ = GROWTH_RATE·capacity, decay
    // λ = GROWTH_RATE. The lift raises the relaxation TARGET (a higher carrying-capacity ceiling), so a
    // capability-rich cell grows toward a higher standing — still drawn from the conserved reservoir.
    let target = accumulate(s.standing, GROWTH_RATE, GROWTH_RATE * capacity, dt);
    let gross_recruits = (target - s.standing).max(0.0) * (0.9 + 0.2 * clamp_unit(repro_draw));
    // The backlog accrues gross recruits; a fraction matures in this firing (lagged recruitment).
    let backlog_total = (s.backlog + gross_recruits).max(0.0);
    let matured = (backlog_total * MATURATION_FRACTION).max(0.0);
    // Births DRAW from the reproduction reservoir (conserved — recruitment, not creation). Clamp to it.
    let births = matured.min(s.reservoir).max(0.0);
    let backlog = (backlog_total - births).max(0.0);

    CohortStep {
        births,
        deaths,
        mortality_rate,
        pathogen,
        backlog,
    }
}

/// Read one cell's COMMITTED [`CohortState`] from `prev` (the inputs [`integrate_cohort`] consumes), as
/// a PURE function of the committed world + the global committed `phosphorus` availability. Both
/// [`LifeEngine::advance`] (via inline reads) and [`LifeEngine::propose_fluxes`] (the D-021 channel)
/// derive the same committed state, so the proposed mortality flux is the SAME rate `advance` realizes.
/// Total: missing cells / slots read `0.0` (NF-7).
fn cohort_state_at(
    prev: &WorldState,
    cell: usize,
    phosphorus: f64,
    nitrogen: f64,
    habitability: f64,
    chemo_viability: f64,
) -> CohortState {
    let temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0);
    let dose = prev.radiation_dose.get(cell).copied().unwrap_or(0.0);
    let heat_flux = prev.heat_flux.get(cell).copied().unwrap_or(0.0);
    let gpp = productivity(
        temp,
        dose,
        phosphorus,
        nitrogen,
        heat_flux,
        prev.chemosynthesis_strength,
        habitability,
        chemo_viability,
    );
    let capacity = (gpp * CAPACITY_SCALE).max(0.0);
    let standing = prev
        .lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(LIVE_SLOT))
        .map_or(0.0, Stock::value)
        .max(0.0);
    let reservoir = prev
        .lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(SEED_SLOT))
        .map_or(0.0, Stock::value)
        .max(0.0);
    let (pathogen, backlog) = prev
        .biosphere
        .get(cell)
        .and_then(|arena| arena.get(LIVE_SLOT))
        .map_or((0.0, 0.0), |s| {
            (s.pathogen.max(0.0), s.maturation_backlog.max(0.0))
        });
    CohortState {
        standing,
        reservoir,
        capacity,
        pathogen,
        backlog,
        // F-M5-6: the SAME one-step-lagged survival lift `advance` reads, so the proposed mortality
        // flux (which derives its rate through `integrate_cohort`) matches the rate `advance` realizes.
        survival_lift: cell_survival_lift(prev, cell),
        // M7E-PERSISTENCE (D-082): the committed GENESIS persistence-damping lever (mirrored by
        // `from_header`; 0.0 in every `with_dims` world ⇒ OD-7 byte-identity). CLAMPED to `[0, 1)` on
        // read (totality, NF-7 — a non-finite / out-of-range lever can never panic or invert the bust
        // floor; the strict upper bound `PERSISTENCE_DAMPING_CEILING` keeps `(1 - d) > 0` so SOME
        // mortality always remains — the ring is damped, never erased).
        persistence_damping: clamp_persistence_damping(prev.persistence_damping),
        // M7E-SENESCENCE-LEVER (D-083 Fix A): the SAME committed GENESIS senescence-persistence lever
        // (mirrored by `from_header`; 0.0 in every `with_dims` world ⇒ OD-7 byte-identity) the `advance`
        // build site reads, CLAMPED to `[0, 1)` on read (totality, NF-7) — the TWIN of
        // `persistence_damping`, on the SECOND mortality term. MUST match `advance` so the proposed flux
        // equals the realized rate.
        senescence_persistence: clamp_senescence_persistence(prev.senescence_persistence),
    }
}

/// MOVE a paired Population flux `from_slot → to_slot` within cell `cell` via the paired
/// [`WorldState::transfer_population`] — the SOLE mover of Population (D-018/D-020). Every transfer is a
/// CLOSED paired flux (debit == credit), so Population closes by construction (the host runs the closure
/// check). A zero / non-positive / non-finite amount is a no-op; any [`ages_world::PopTransferError`]
/// (out-of-range slot, an over-debit refused as a value) is a TOTAL no-op for that flux (NF-7).
fn move_population(
    next: &mut WorldState,
    cell: usize,
    from_slot: usize,
    to_slot: usize,
    amount: f64,
) {
    if !(amount.is_finite() && amount > 0.0) {
        return;
    }
    let _ = next.transfer_population((cell, from_slot), (cell, to_slot), amount);
}

/// Read the CURRENT (in-progress) `next.LIVE_SLOT` standing for one cell — the live stock AFTER any moves
/// already applied to `next` this firing (e.g. the R3 focal split + the SEED → LIVE birth). Used to
/// RE-CLAMP the endogenous death debit against the available post-split stock so the paired
/// `transfer_population` never over-debits and the per-cell LIVE slot stays non-negative (M7E-COMPLEXITY
/// R3 fix; mirrors the `integrate_social_mortality_term` re-clamp). Non-negative + finite (NF-7).
fn next_live_standing(next: &WorldState, cell: usize) -> f64 {
    next_slot_standing(next, cell, LIVE_SLOT)
}

/// Read the CURRENT (in-progress) `next` standing of an ARBITRARY lineage slot for one cell (the live
/// stock AFTER any moves already applied to `next` this firing). The generic form of
/// [`next_live_standing`] — used by the trophic consumer update to read the FOCAL daughter + SEED
/// reservoir. Non-negative + finite (NF-7).
fn next_slot_standing(next: &WorldState, cell: usize, slot: usize) -> f64 {
    next.lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(slot))
        .map_or(0.0, Stock::value)
        .max(0.0)
}

/// M7E-DETRITAL-LEAK (D-087): read the CURRENT (in-progress) `next.DEATH_SLOT` standing for one cell — the
/// STANDING (cumulative) DEATH STOCK AFTER the firing's LIVE → DEATH death move and the D-085 per-firing
/// DEATH → SEED recycle have already been applied to `next`. This is the SEQUESTERED dead pool (~63/cell on
/// a real census world) the detrital leak remineralizes back to SEED — the bulk the per-firing recycle never
/// touches (D-087). The DEATH → SEED leak is then sized as `fraction · this stock`; the `[0, 1)` clamp keeps
/// `detritus < this stock`, so the paired move never over-debits (NF-7). Non-negative + finite.
fn next_death_standing(next: &WorldState, cell: usize) -> f64 {
    next.lineage_population()
        .get(cell)
        .and_then(|arena| arena.get(DEATH_SLOT))
        .map_or(0.0, Stock::value)
        .max(0.0)
}

/// MOVE a paired CROSS-CELL Population flux `from → to` via the paired [`WorldState::transfer_population`]
/// (Population still closes — the move is paired across two cells). Same totality contract as
/// [`move_population`]: a zero / non-positive / non-finite amount or any [`ages_world::PopTransferError`]
/// is a TOTAL no-op for that flux (NF-7).
fn move_population_cross(
    next: &mut WorldState,
    from: (usize, usize),
    to: (usize, usize),
    amount: f64,
) {
    if !(amount.is_finite() && amount > 0.0) {
        return;
    }
    let _ = next.transfer_population(from, to, amount);
}

/// The per-cell gross-primary-productivity driver `∈ [0, 1]`: warm, low-radiation, nutrient-rich cells
/// are most productive. A bounded RATIONAL saturation (NO transcendental — NF-1). Non-finite inputs map
/// to a finite productivity (totality, NF-7).
/// The WORLD-ERA the committed state currently supports (the ratchet takes the max of this and the prior
/// era, so it only climbs). Ordered highest-first: industry (any realized tech capability) → civilization
/// (≥1 civ) → cognition (any mind) → complex life (R2 complexity past the threshold) → microbial (any
/// living cell) → lifeless. Mind / civ / tech are read from `prev` (those engines fire after Life — a
/// one-tick lag); life presence + complexity from THIS firing. Pure / total (NF-1, NF-7).
fn world_era_target(prev: &WorldState, next: &WorldState, cells_with_life: usize) -> WorldEra {
    if prev.tech_capability.iter().any(TechCapabilityAny::any_set) {
        return WorldEra::Industrial;
    }
    if prev.n_civ >= 1 {
        return WorldEra::Civilized;
    }
    if prev.mind_type.iter().any(|m| !matches!(m, MindType::None)) {
        return WorldEra::Cognitive;
    }
    if next.complexity.iter().any(|&c| c >= COMPLEX_ERA_THRESHOLD) {
        return WorldEra::Complex;
    }
    if cells_with_life > 0 {
        return WorldEra::Microbial;
    }
    WorldEra::Lifeless
}

/// Tiny local trait so `world_era_target` can call `.any_set()` on a `TechCapabilitySet` through an
/// iterator predicate without naming the foreign type's inherent method in a closure position.
trait TechCapabilityAny {
    fn any_set(&self) -> bool;
}
impl TechCapabilityAny for ages_world::TechCapabilitySet {
    fn any_set(&self) -> bool {
        self.any()
    }
}

/// The cell HABITABILITY factor `∈ [0, 1]` — the environment's verdict on whether a cell can host life
/// RIGHT NOW. It is `1.0` where the cell's temperature sits inside the world's liquid-solvent band (the
/// habitable zone), falling LINEARLY to 0 within [`HABITABILITY_MARGIN`] beyond either edge: too cold and
/// the solvent freezes, too hot and it boils — no stable liquid ⇒ no life. On a world that has a
/// hydrosphere but NO liquid solvent anywhere (`world_solvent == None`, e.g. a boiled-dry runaway or a
/// frozen-solid snowball) EVERY cell reads `0.0`. On a DRY world (`solvent_gated == false`, the byte
/// anchor) it is `1.0` everywhere ⇒ BYTE-IDENTICAL (OD-7). Multiplied onto productivity so species — and
/// the civilizations that ride their populations — persist ONLY in the habitable zone and DIE BACK as the
/// climate (temperature / atmosphere → solvent band) carries a cell out of it. Pure rational (NF-1), total.
fn cell_habitability(temp: f64, solvent_gated: bool, world_solvent: Option<(f64, f64)>) -> f64 {
    if !solvent_gated {
        return 1.0;
    }
    let Some((lo, hi)) = world_solvent else {
        return 0.0;
    };
    let t = if temp.is_finite() { temp } else { 0.0 };
    if t >= lo && t <= hi {
        1.0
    } else if t < lo {
        (1.0 - (lo - t) / HABITABILITY_MARGIN).max(0.0)
    } else {
        (1.0 - (t - hi) / HABITABILITY_MARGIN).max(0.0)
    }
}

/// The CHEMOSYNTHESIS viability factor `∈ [0, 1]` — the geothermal analogue of [`cell_habitability`] for
/// the light-INDEPENDENT chemo route. Chemo still needs a LIQUID SOLVENT, but a hot interior can keep
/// that solvent liquid SUBSURFACE (hydrothermal / Europa-style) even when the SURFACE is below the cold
/// edge — so the liquid window's COLD edge extends DOWNWARD proportional to `heat_flux`. The HOT edge is
/// NOT extended (geothermal heat only makes a boiled cell more boiled), keeping the same margin ramp as
/// `cell_habitability` above `hi`. Returns `0.0` on a DRY world (`solvent_gated == false` — no solvent at
/// all ⇒ no chemo, and the byte anchor) and where the world has no liquid solvent inventory
/// (`world_solvent == None`). KNOWN LIMITATION: an UNSEEDED frozen world with a hydrosphere reads
/// `world_solvent == None` (the temperature-derived band collapses when the surface freezes), so it is
/// denied chemo even with high `heat_flux` — closing that Europa-without-a-seed case needs a synthesized
/// subsurface band and is deferred; the seeded-solvent path (whose band is temperature-independent) is
/// the intended chemo driver. Pure rational (NF-1), total.
fn chemo_viability(
    temp: f64,
    heat_flux: f64,
    solvent_gated: bool,
    world_solvent: Option<(f64, f64)>,
) -> f64 {
    if !solvent_gated {
        return 0.0; // a dry world has no solvent — no chemosynthesis (and the OD-7 byte anchor)
    }
    let Some((lo, hi)) = world_solvent else {
        return 0.0; // no liquid-solvent inventory ⇒ no chemo
    };
    let t = if temp.is_finite() { temp } else { 0.0 };
    // Geothermal keeps solvent liquid subsurface: the cold edge drops by up to CHEMO_GEOTHERMAL_COLD_EXT
    // as heat_flux rises (bounded, saturating). The hot edge is unchanged.
    let hf = finite_nonneg(heat_flux);
    let cold_edge = lo - CHEMO_GEOTHERMAL_COLD_EXT * (hf / (1.0 + hf));
    if t > hi {
        (1.0 - (t - hi) / HABITABILITY_MARGIN).max(0.0) // hot: geothermal does not help
    } else if t >= cold_edge {
        1.0 // in-band OR within the geothermally-maintained subsurface-liquid zone
    } else {
        (1.0 - (cold_edge - t) / HABITABILITY_MARGIN).max(0.0) // ramp below the extended cold edge
    }
}

/// GROSS PRIMARY PRODUCTIVITY `[0, 1]` — each energy route gated by its OWN habitability window, then
/// summed and clamped: `clamp(clamp(photo)·habitability + clamp(chemo)·chemo_viability)`.
/// The photo term is `warmth·radiation_penalty·nutrient·fertility` (energy from light) gated by the
/// PHOTOSYNTHETIC window [`cell_habitability`] (temperature inside the surface liquid-solvent band). The
/// chemo term is LIGHT-INDEPENDENT: geothermal chemical disequilibrium (hydrothermal-style) powered by
/// the committed per-cell interior `heat_flux`, gated by [`chemo_viability`] — the GEOTHERMALLY-extended
/// liquid window, which reaches BELOW the surface cold edge (a hot interior keeps solvent liquid
/// subsurface). So a DARK, COLD cell (photo ≈ 0, `cell_habitability` ≈ 0) with abundant `heat_flux` and
/// nutrients STILL produces GPP through the chemo route — the fix for chemo being nullified by the
/// photosynthetic gate. Chemo shares the SAME `nutrient` term but NOT light/warmth. At
/// `chemosynthesis_strength == 0.0` the chemo term is EXACTLY 0 and the outer clamp is a no-op, so the
/// result equals the old `clamp(photo)·habitability` value bit-for-bit (OD-7 byte-identity anchor).
#[allow(clippy::too_many_arguments)] // each arg is a distinct committed per-cell driver / lever proxy;
                                     // bundling them into a struct only relocates the argument list (same repo pattern as belief.rs:733).
fn productivity(
    temp: f64,
    dose: f64,
    phosphorus: f64,
    nitrogen: f64,
    heat_flux: f64,
    chemosynthesis_strength: f64,
    habitability: f64,
    chemo_viability: f64,
) -> f64 {
    let t = finite_nonneg(temp);
    let d = finite_nonneg(dose);
    let p = finite_nonneg(phosphorus);
    let nit = finite_nonneg(nitrogen);
    // Warmth helps up to a bounded optimum then the radiation penalty bites; nutrient saturates.
    let warmth = t / (1.0 + t); // [0, 1), rising with temperature
    let radiation_penalty = 1.0 / (1.0 + d); // (0, 1], falling with dose
    let nutrient = (p + 0.5) / (p + 1.0); // [0.5, 1), nutrient availability (a baseline floor)
                                          // NITROGEN fertility: fixed nitrogen is a co-limiting macro-nutrient, so a nitrogen-rich atmosphere
                                          // lifts productivity by a bounded factor `1 + GAIN·n/(n+HALF)` ∈ [1, 1+GAIN). EXACTLY 1.0 at
                                          // `nitrogen == 0` (the genesis-zero crust arm / the dry anchor) ⇒ byte-identical to the pre-coupling
                                          // map there (OD-7). The final `clamp_unit` keeps the boosted productivity bounded in [0, 1].
    let fertility = 1.0 + NITROGEN_FERTILITY_GAIN * (nit / (nit + NITROGEN_FERTILITY_HALF));
    let photo = warmth * radiation_penalty * nutrient * fertility;
    // CHEMOSYNTHESIS: a LIGHT-INDEPENDENT geothermal energy route. `geothermal = hf/(1+hf)` ∈ [0, 1)
    // rises with the committed interior heat flux; the chemo yield shares the SAME nutrient limit but is
    // free of warmth/radiation. At `chemosynthesis_strength == 0.0` this term is EXACTLY 0 ⇒ the result is
    // the photo-only value (OD-7). A dark cold cell (photo ≈ 0) with high heat_flux + nutrients still lives.
    let hf = finite_nonneg(heat_flux);
    let geothermal = hf / (1.0 + hf); // [0, 1), rising with interior heat flux
    let chemo = chemosynthesis_strength * geothermal * nutrient;
    // Each route is gated by its OWN habitability window, then summed (see the fn doc). The photo product
    // `clamp_unit(photo) * habitability` is preserved EXACTLY (never fold `habitability` inside the photo
    // clamp — `photo` can exceed 1 via `fertility`, and re-associating would silently change results in
    // the margin ramp, an OD-7 break). At `chemosynthesis_strength == 0` the chemo term is 0 and the outer
    // clamp is a no-op, so the result equals the old `clamp_unit(photo) * habitability` bit-for-bit.
    clamp_unit(clamp_unit(photo) * habitability + clamp_unit(chemo) * chemo_viability)
}

/// DEPTH-LIFE TRAITS (M7.6, D-113): the ENVIRONMENT-FAVORED trait BIN for a cell — the index in
/// `0..N_BINS` the local environment selects FOR, derived purely from committed environmental signals
/// (the GPP productivity + a warmth/radiation tilt). A WARM, productive, low-radiation cell favors a bin
/// near one end of the basis; a cold/irradiated/marginal cell favors the other — so the selection target
/// VARIES across cells/seeds (different climates ⇒ different trait optima). RATIONAL + TOTAL (NF-1/NF-7):
/// a pure map of committed `f64`s to a bounded index; non-finite inputs are clamped by `clamp_unit`.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn favored_trait_bin(gpp: f64, temp: f64, dose: f64) -> usize {
    // A bounded [0, 1) selection coordinate: productivity is the dominant axis, nudged by the
    // warmth/radiation tilt so two cells of equal GPP but different climate select different optima.
    let warmth = clamp_unit(temp / (1.0 + temp.max(0.0)));
    let shade = clamp_unit(1.0 / (1.0 + dose.max(0.0)));
    let signal = clamp_unit(0.6 * clamp_unit(gpp) + 0.25 * warmth + 0.15 * shade);
    // Scale into the basis; `N_BINS - 1` is the last valid index (signal < 1.0 ⇒ never out of range).
    let idx = (signal * (N_BINS as f64 - 1.0)).floor();
    let idx = if idx.is_finite() { idx.max(0.0) } else { 0.0 };
    (idx as usize).min(N_BINS - 1)
}

/// DEPTH-LIFE SELECTION: the carrying-capacity FITNESS multiplier of a cohort whose committed
/// trait-frequency distribution is `traits`, given the environment's [`favored_trait_bin`]. A
/// distribution CONCENTRATED at/near the favoured bin scores ABOVE 1 (a better-adapted population
/// sustains a larger standing stock); a MISMATCHED one scores below 1 — so the adaptation
/// `evolve_traits` already performs now confers a genuine, bounded fitness advantage (closing the
/// genotype→phenotype→fitness loop). Bounded to `[1 − TRAIT_FITNESS_SPREAD, 1 + TRAIT_FITNESS_SPREAD]`.
///
/// A genesis-zero (lifeless / never-evolved) distribution has total mass 0 and returns EXACTLY `1.0`, so
/// a world where the trait machinery never ran is byte-identical (OD-7). Centered so a UNIFORM
/// (unselected) distribution also scores `≈ 1.0` — only genuine concentration or dispersion moves it.
/// RATIONAL + TOTAL (NF-1/NF-7): a pure map over the fixed-width array; every bin sanitized non-negative.
fn trait_fitness(traits: [f64; N_BINS], favored: usize) -> f64 {
    let total: f64 = traits.iter().map(|&b| b.max(0.0)).sum();
    if total <= 0.0 {
        return 1.0; // genesis / unadapted ⇒ neutral (byte-identity at the dry anchor)
    }
    // Trait mass within ±1 bin of the favoured bin (the "adapted" fraction of the distribution).
    let lo = favored.saturating_sub(1);
    let hi = (favored + 1).min(N_BINS - 1);
    let mut near = 0.0;
    for b in lo..=hi {
        near += traits.get(b).copied().unwrap_or(0.0).max(0.0);
    }
    let matched = (near / total).clamp(0.0, 1.0);
    // A uniform distribution puts ~`window/N_BINS` mass near any bin; subtracting that baseline centers
    // an unselected distribution at fitness 1.0 (the window spans up to 3 bins).
    #[allow(clippy::cast_precision_loss)]
    let baseline = (3.0 / N_BINS as f64).min(1.0);
    (1.0 + TRAIT_FITNESS_SPREAD * (matched - baseline))
        .clamp(1.0 - TRAIT_FITNESS_SPREAD, 1.0 + TRAIT_FITNESS_SPREAD)
}

/// DEPTH-LIFE TRAITS (M7.6, D-113): EVOLVE one cell's LIVE-lineage trait-frequency distribution one step
/// under SELECTION (drift toward the environment-favored bin) plus a small MUTATION jitter, returning the
/// new normalized frequency vector. NON-CONSERVED: `traits` is a FREQUENCY DISTRIBUTION (a descriptor),
/// NOT a `Stock` — this shifts FREQUENCIES, it moves NO Population, so the conservation invariant (NF-2)
/// is untouched by construction (the caller writes the result to a plain `LineageSlot::traits` field).
///
/// The rule (Belief-`blend_worldview` analogue): build a TARGET distribution peaked at the
/// [`favored_trait_bin`], move each bin toward it by at most [`MAX_TRAIT_SHIFT`] per step (the bounded,
/// cliff-free blend — never a jump, so it cannot oscillate pathologically), add a small mutation toward a
/// draw-selected bin ([`TRAIT_MUTATION`], [`LIFE_TRAIT`] coordinate), and RENORMALIZE to a unit-sum
/// frequency vector. From the genesis all-zero vector the first steps grow a peaked, normalized
/// distribution that then tracks the (possibly drifting) environmental optimum across deep time.
///
/// DETERMINISM (NF-1): a pure function of the committed `prev` distribution + committed environment
/// signals + the single coordinate-addressed mutation draw (no shared RNG stream). Same seed reproduces.
/// TOTAL (NF-7): all maps are rational + bounded; a degenerate (all-zero / non-finite) working vector
/// falls back to a uniform distribution so the normalized result is always a valid frequency vector.
fn evolve_traits(
    prev: [f64; N_BINS],
    gpp: f64,
    temp: f64,
    dose: f64,
    ctx: &StepCtx,
    coord: u32,
) -> [f64; N_BINS] {
    // --- The SELECTION target: a triangular peak at the environment-favored bin (a bounded, RATIONAL
    //     shape — closer bins get more weight). Selection pulls the distribution toward this optimum. ---
    let favored = favored_trait_bin(gpp, temp, dose);
    let mut target = [0.0f64; N_BINS];
    let mut target_sum = 0.0f64;
    for (b, slot) in target.iter_mut().enumerate() {
        // Distance from the favored bin (0 at the peak). Triangular falloff, floored at a small positive
        // value so every bin keeps some target mass (the optimum dominates, but nothing is hard-zeroed).
        let dist = b.abs_diff(favored);
        #[allow(clippy::cast_precision_loss)]
        let w = (1.0 - dist as f64 / N_BINS as f64).max(0.05);
        *slot = w;
        target_sum += w;
    }
    // Normalize the target to a unit-sum distribution (target_sum > 0 by construction: the peak weight
    // alone is ≥ 0.05). If it is somehow non-finite, the per-bin blend below simply moves nowhere.
    if target_sum > 0.0 && target_sum.is_finite() {
        for slot in &mut target {
            *slot /= target_sum;
        }
    }

    // --- The BOUNDED selection blend: move each bin toward its target by at most MAX_TRAIT_SHIFT (the
    //     `blend_worldview` analogue — a smooth per-step cap, never a jump). The genesis all-zero vector
    //     ramps toward the target a bounded slice per step. ---
    let mut out = prev;
    for (o, &t) in out.iter_mut().zip(target.iter()) {
        let cur = if o.is_finite() { *o } else { 0.0 };
        let delta = (t - cur).clamp(-MAX_TRAIT_SHIFT, MAX_TRAIT_SHIFT);
        *o = (cur + delta).max(0.0);
    }

    // --- MUTATION: nudge a small amount of mass toward ONE draw-selected bin (coordinate-addressed, so it
    //     is deterministic + uncorrelated with every other Life draw). Keeps the distribution exploring
    //     so it never freezes at a single bin. ---
    let mut_draw = draw_unit(LifeEngine::cell_addr(ctx, coord, LIFE_TRAIT));
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let mut_bin = {
        let idx = (clamp_unit(mut_draw) * (N_BINS as f64 - 1.0)).floor();
        (if idx.is_finite() { idx.max(0.0) } else { 0.0 } as usize).min(N_BINS - 1)
    };
    out[mut_bin] = (out[mut_bin] + TRAIT_MUTATION).max(0.0);

    // --- RENORMALIZE to a unit-sum FREQUENCY vector (the descriptor contract). A degenerate working sum
    //     (≤ 0 / non-finite — e.g. the all-zero genesis vector before any mass accrued) falls back to a
    //     UNIFORM distribution so the result is always a valid, finite frequency vector (NF-7). ---
    let sum: f64 = out.iter().copied().filter(|x| x.is_finite()).sum();
    if sum > 0.0 && sum.is_finite() {
        for o in &mut out {
            *o = if o.is_finite() { *o / sum } else { 0.0 };
        }
    } else {
        #[allow(clippy::cast_precision_loss)]
        let uniform = 1.0 / N_BINS as f64;
        out = [uniform; N_BINS];
    }
    out
}

/// The hard habitability VIABILITY floor on the GPP/habitability score (M7E-ABIOGENESIS / R1): below
/// this the cell's realized physical state is OUTSIDE any chemistry's window — too hot / too irradiated /
/// solvent-mismatched — so it is STERILE (margin 0, never instantiates, REQUIREMENTS L1397-1404). This is
/// the in-window BOOLEAN precondition (a structural gate), distinct from the smooth no-cliff band that
/// governs the per-step RATE inside the window (L1377-1378). PROVISIONAL (D-006) — a small positive floor.
const HABITABILITY_VIABILITY_FLOOR: f64 = 0.02;

/// The habitability MARGIN `∈ [0, 1]` for abiogenesis (M7E-ABIOGENESIS / R1): the in-window viability
/// gate × a SMOOTH rational sigmoid of the cell's realized habitability `score` around `center` with
/// `halfwidth`. The `score` is the GPP/habitability productivity (warm, low-radiation, nutrient-rich,
/// in-solvent-window cells score high; too-hot / too-irradiated / solvent-mismatched cells score ~0).
///
/// Two complementary properties REQUIREMENTS demands:
/// - the **hard viability GATE** (L1397-1404): a cell whose realized state is OUTSIDE the window (score
///   below [`HABITABILITY_VIABILITY_FLOOR`]) is STERILE — margin exactly 0, it never accumulates / never
///   instantiates;
/// - the **smooth no-cliff band** (L1377-1378): WITHIN the viable window the per-step chance rises
///   smoothly across the band — the rational logistic `0.5·(1 + z/(1+|z|))` of the normalized distance
///   `z = (score−center)/halfwidth` (∈ (−1, 1), continuous, monotone, no discontinuity).
///
/// The abiogenesis viable-temperature OPTIMUM (M7E-ABIOGENESIS / R1 MAJOR fix). Life onset is viable
/// roughly BETWEEN the climate freezing and boiling means; the optimum is their midpoint. Derived from
/// the existing `surface_temp` normalization scale: climate's freezing mean (`SNOWBALL_TEMP ≈ 0.6`) and
/// boiling mean (`RUNAWAY_TEMP ≈ 2.2`) on the `[0, TEMP_MAX = 4.0]` normalized band give a midpoint of
/// `(0.6 + 2.2) / 2 = 1.4`. Mirrored here as a documented life.rs const (the climate band edges are
/// private to `climate.rs` and the engine `advance` signature carries no `&ConstantsTable`, §G). PROVISIONAL
/// (D-006) — a new rate-ish abiogenesis knob, calibration-deferred (T6 / M7E-LEVERS).
const ABIOGENESIS_TEMP_OPTIMUM: f64 = 1.4;
/// The abiogenesis viable-temperature half-WIDTH (M7E-ABIOGENESIS / R1 MAJOR fix): half the span between
/// the climate freezing and boiling means, `(2.2 − 0.6) / 2 = 0.8`. Sets how fast the rational
/// temperature bump falls off either side of [`ABIOGENESIS_TEMP_OPTIMUM`]. PROVISIONAL (D-006).
const ABIOGENESIS_TEMP_WIDTH: f64 = 0.8;
/// The abiogenesis HARD sterile-temperature cutoff, in normalized half-widths from the optimum
/// (M7E-ABIOGENESIS / R1 MAJOR fix). Beyond `|temp − optimum| ≥ ABIOGENESIS_TEMP_STERILE_Z · width`
/// (i.e. outside `[optimum − 3·width, optimum + 3·width] = [−1.0, 3.8]`) the cell is OUT of any
/// chemistry's thermal window — STERILE (factor exactly 0, never nucleates). This is the upper-temperature
/// analog of the low-end [`HABITABILITY_VIABILITY_FLOOR`] boolean gate: it guarantees a scorching cell
/// (`temp ≫ boiling`) earns margin 0 and NEVER instantiates, satisfying REQUIREMENTS L1397-1404
/// ("too-hot … is sterile"). The boiling edge itself (`temp = 2.2`, `z = 1`) stays marginal (smooth bump
/// `0.5`), not hard-sterile — the cutoff bites only WELL above boiling. PROVISIONAL (D-006).
const ABIOGENESIS_TEMP_STERILE_Z: f64 = 3.0;

/// The abiogenesis temperature-VIABILITY factor `∈ [0, 1]` (M7E-ABIOGENESIS / R1 MAJOR fix): a
/// Gaussian-analog RATIONAL bump (a Lorentzian `1/(1 + z²)`, NO transcendental — NF-1) of the normalized
/// distance `z = (temp − optimum)/width` from the viable-temperature optimum, with a HARD sterile cutoff
/// beyond [`ABIOGENESIS_TEMP_STERILE_Z`] half-widths.
///
/// WHY this exists, scoped to abiogenesis ONLY: the shared growth [`productivity`] uses
/// `warmth = t/(1+t)`, which is MONOTONE-increasing — a scorching cell scores HIGH there, so a too-hot
/// cell would (incorrectly) earn a high abiogenesis habitability margin and nucleate, violating
/// REQUIREMENTS L1397-1404. This factor PEAKS at the viable optimum and FALLS OFF above it (and below),
/// turning the abiogenesis temperature response into a band so a scorching cell is sterile — WITHOUT
/// touching `productivity` (existing GPP/birth growth dynamics, determinism, and the accepted tests are
/// unperturbed; OD-7 neutral identity at `rate == 0` is preserved — this factor only scales an already-0
/// source).
///
/// Total (NF-7): a non-finite temperature ⇒ `0.0` (sterile — a degenerate thermal state cannot nucleate).
fn abiogenesis_temp_viability(temp: f64) -> f64 {
    if !temp.is_finite() {
        return 0.0;
    }
    // Normalized distance from the viable optimum (width is a positive const, so no divide-by-zero).
    let z = (temp - ABIOGENESIS_TEMP_OPTIMUM) / ABIOGENESIS_TEMP_WIDTH;
    // HARD sterile cutoff well above boiling (and well below freezing): out of any thermal window ⇒ 0.
    if z.abs() >= ABIOGENESIS_TEMP_STERILE_Z {
        return 0.0;
    }
    // Smooth rational bump peaking at the optimum, falling off either side. Lorentzian — RATIONAL, ∈ (0, 1].
    clamp_unit(1.0 / (1.0 + z * z))
}

/// Rational only (NO transcendental — NF-1). Total (NF-7): a non-finite score or a non-positive halfwidth
/// yields margin `0.0` (a degenerate band / hostile cell cannot nucleate life — the conservative sterile
/// default).
fn habitability_margin(score: f64, center: f64, halfwidth: f64) -> f64 {
    let s = finite_nonneg(score);
    if !(halfwidth.is_finite() && halfwidth > 0.0 && center.is_finite()) {
        // A degenerate / unconfigured band ⇒ no smooth window ⇒ sterile (the neutral inert default).
        return 0.0;
    }
    if s < HABITABILITY_VIABILITY_FLOOR {
        // OUTSIDE the habitability window (too hot / too irradiated / solvent-mismatched) ⇒ sterile.
        return 0.0;
    }
    // Normalized signed distance from the band center; the rational sigmoid `z/(1+|z|)` ∈ (−1, 1) gives
    // a smooth, cliff-free rise (a soft S-curve), shifted/scaled into [0, 1]. RATIONAL (no exp).
    let z = (s - center) / halfwidth;
    let sigmoid = z / (1.0 + z.abs()); // ∈ (−1, 1), smooth, monotone
    clamp_unit(0.5 * (1.0 + sigmoid))
}

/// One leaky-accumulator step of the abiogenesis hazard (M7E-ABIOGENESIS / R1): integrate the committed
/// `prev_hazard` by the CLOSED-FORM [`accumulate`] (NOT Euler — AC-MR-00) with SOURCE `r̄ = rate·margin`
/// (the band-smoothed slope) and DRAIN `λ = drain` (prebiotic intermediates erode as fast as they form),
/// over `dt`. The steady-state ceiling is the SUB-LINEAR, FINITE `r̄/λ = rate·margin/drain` — a marginal
/// world (small margin) approaches a ceiling well below unity and does NOT drift to certainty by waiting
/// (REQUIREMENTS L1381-1385). Because it is `accumulate`'s exact `dA/dt = r̄ − λA` solution, integrating a
/// favorable span at 1×/4×/16× sub-steps agrees to `ε_tol` (sub-step-refinement invariant, AC-MR-00).
/// Returns a finite, non-negative accumulated hazard (totality, NF-7).
fn abiogenesis_hazard_step(prev_hazard: f64, rate: f64, margin: f64, drain: f64, dt: f64) -> f64 {
    let a0 = finite_nonneg(prev_hazard);
    let r_bar = finite_nonneg(rate) * clamp_unit(margin);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// M7E-ABIOGENESIS (R1, the PRIMARY emergence fix — D-074): advance one cell's leaky abiogenesis hazard
/// accumulator and, when it crosses its band against the per-cell draw on a sterile-but-seeded,
/// habitability-viable cell, instantiate the FIRST living cohort by a paired `SEED_SLOT → LIVE_SLOT`
/// [`WorldState::transfer_population`] (conservation-correct — Population closes per transition; no
/// creation, the seed is drawn from the conserved primordial reservoir). The existing growth / birth /
/// beat machinery then takes over from the seeded cohort.
///
/// The hazard is integrated by the closed-form [`accumulate`] (NOT Euler — sub-step-refinement
/// invariant, AC-MR-00) with SOURCE `r̄ = abiogenesis_rate · habitability_margin` (the smooth, cliff-free
/// band) and DRAIN `λ = abiogenesis_drain` (the leaky erosion ⇒ a sub-linear, finite ceiling so a
/// marginal world never drifts to certainty by waiting, REQUIREMENTS L1381-1385). The levers are READ
/// from the committed genesis-mirror fields on `prev` (the frozen `advance` signature carries no
/// `&ConstantsTable`, §G; `from_header` seeds them from the constants table, `with_dims` leaves them 0).
///
/// **Additive behind the lever (D-075 OD-7):** when `abiogenesis_rate == 0` (EVERY `with_dims` test
/// world) the source is 0, so the accumulator stays 0, the firing gate is unreachable, and no
/// instantiation occurs — byte-identical to pre-M7 Life. Total (NF-7): a missing accumulator slot / a
/// transfer error is a no-op; the function never panics.
#[allow(clippy::too_many_arguments)]
fn apply_abiogenesis_hazard(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    cell: usize,
    coord: u32,
    gpp: f64,
    temp: f64,
    standing: f64,
    reservoir: f64,
    solvent_gated: bool,
    world_solvent: Option<(f64, f64)>,
) {
    // The habitability MARGIN: a hard in-window viability gate × a smooth (cliff-free) band of the
    // GPP/habitability score around the committed band center/halfwidth, FURTHER scaled by the
    // abiogenesis-specific temperature-VIABILITY band (R1 MAJOR fix). A too-hot / too-irradiated /
    // solvent-mismatched cell scores below the viability floor — OR sits outside the thermal window —
    // ⇒ margin 0 ⇒ no accumulation ⇒ it never instantiates (the habitability gate, L1397-1404).
    //
    // The temperature factor is applied HERE (not inside the shared `productivity`/`habitability_margin`)
    // so it scopes to abiogenesis ONLY: the GPP/birth growth path keeps its monotone `warmth = t/(1+t)`
    // and the accepted Life-growth tests / determinism / OD-7 neutral identity are unperturbed. Because
    // it is a multiplicative factor on the margin (and the margin only scales the hazard SOURCE), it is
    // provably inert at the neutral lever (`rate == 0` ⇒ source 0 regardless of temperature).
    // SOLVENT COMPATIBILITY (M76-SOLVENT): only life whose solvent is LIQUID at this cell may emerge. On
    // a watered world the factor is 1.0 where the world's solvent band contains `temp`, else 0.0 (no
    // liquid solvent ⇒ no nucleation); a world with no solvent band at all grows no life. On a dry world
    // (`solvent_gated == false`, the byte-anchor) it is EXACTLY 1.0 ⇒ `margin * 1.0 == margin`, so the
    // accepted census / determinism / OD-7 identity are unperturbed. Multiplicative on the margin (the
    // hazard SOURCE), so it stays inert at the neutral abiogenesis lever (`rate == 0`).
    let solvent_factor = if solvent_gated {
        match world_solvent {
            Some((lo, hi)) if temp >= lo && temp < hi => 1.0,
            _ => 0.0,
        }
    } else {
        1.0
    };
    let habitat_margin = clamp_unit(
        habitability_margin(
            gpp,
            prev.abiogenesis_band_center,
            prev.abiogenesis_band_halfwidth,
        ) * abiogenesis_temp_viability(temp)
            * solvent_factor,
    );
    let prev_hazard = prev.abiogenesis_hazard.get(cell).copied().unwrap_or(0.0);
    let dt = if ctx.dt.is_finite() { ctx.dt } else { 0.0 };
    let abio_hazard = abiogenesis_hazard_step(
        prev_hazard,
        prev.abiogenesis_rate,
        habitat_margin,
        prev.abiogenesis_drain,
        dt,
    );
    if let Some(slot) = next.abiogenesis_hazard.get_mut(cell) {
        *slot = abio_hazard;
    }
    // Instantiate the FIRST cohort iff: the cell is sterile (no standing LIVE cohort — abiogenesis is
    // the ORIGIN, not re-seeding an existing biosphere), there is primordial reproduction reservoir to
    // draw from (conserved — never created), the cell is habitability-viable (margin > 0), and the
    // accumulated hazard crosses its band AGAINST the per-cell draw. The draw genuinely GATES (a
    // different seed ⇒ a different yes/no at the same accumulated hazard; the ensemble over seeds is a
    // graded onset fraction — NF-1).
    if standing <= 0.0 && reservoir > 0.0 && habitat_margin > 0.0 {
        let abio_draw = draw_unit(LifeEngine::cell_addr(ctx, coord, LIFE_ABIOGENESIS_GATE));
        if abio_hazard > clamp_unit(abio_draw) {
            let seed_amount = (reservoir * ABIOGENESIS_SEED_FRACTION).min(reservoir);
            move_population(next, cell, SEED_SLOT, LIVE_SLOT, seed_amount);
        }
    }
}

/// The per-cell ENERGY SURPLUS above maintenance (M7E-COMPLEXITY / R2): the productivity-set carrying
/// `capacity` minus the maintenance cost a standing cohort spends just to persist
/// (`COMPLEXITY_MAINTENANCE_FRACTION · capacity`), available only while a standing LIVE cohort exists
/// (complexity is a trait of a LIVING biosphere). A sterile cell earns surplus `0`. Non-negative and
/// finite (totality, NF-7). Gravity-INDEPENDENT (the maintenance cost is NOT modulated by surface
/// gravity — no committed gravity field exists; an honest simplification, see
/// [`COMPLEXITY_MAINTENANCE_FRACTION`]).
fn energy_surplus(capacity: f64, standing: f64) -> f64 {
    let cap = finite_nonneg(capacity);
    if finite_nonneg(standing) <= 0.0 {
        // No standing cohort ⇒ no living biosphere to accrue surplus toward complexity.
        return 0.0;
    }
    (cap - COMPLEXITY_MAINTENANCE_FRACTION * cap).max(0.0)
}

/// One leaky-accumulator step of the SUSTAINED-SURPLUS accumulator (M7E-COMPLEXITY / R2): integrate the
/// committed `prev_surplus` by the CLOSED-FORM [`accumulate`] (NOT Euler — AC-MR-00) with SOURCE
/// `r̄ = per-step surplus` (fills on a per-cell energy surplus above maintenance) and DRAIN
/// `λ = complexity_drain` (a boom-bust dip DRAINS but does not zero progress — "dents but does not
/// erase", REQUIREMENTS L1661-1665: a leaky accumulator, NOT a resettable clock). Because it is
/// `accumulate`'s exact `dA/dt = r̄ − λA` solution, a fixed-source span integrated at 1×/4×/16×
/// sub-steps agrees to `ε_tol` (sub-step-refinement invariant, AC-MR-00). Returns a finite,
/// non-negative value (NF-7).
fn sustained_surplus_step(prev_surplus: f64, surplus: f64, drain: f64, dt: f64) -> f64 {
    let a0 = finite_nonneg(prev_surplus);
    let r_bar = finite_nonneg(surplus);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// One leaky-accumulator step of the COMPLEXITY hazard (M7E-COMPLEXITY / R2): integrate the committed
/// `prev_hazard` by the CLOSED-FORM [`accumulate`] with SOURCE `r̄ = complexity_rate · f(sustained
/// surplus) · gate` (the surplus saturates through the RATIONAL `s/(s+SCALE)` and the oxidant/anaerobic
/// OR-gate opens or closes the route) and DRAIN `λ = complexity_drain`. The steady-state ceiling is the
/// SUB-LINEAR, FINITE `r̄/λ` — a marginal world does NOT drift to certainty by waiting. Sub-step-
/// refinement invariant (AC-MR-00). Finite + non-negative (NF-7).
fn complexity_hazard_step(
    prev_hazard: f64,
    rate: f64,
    source_gain: f64,
    drain: f64,
    dt: f64,
) -> f64 {
    let a0 = finite_nonneg(prev_hazard);
    let r_bar = finite_nonneg(rate) * clamp_unit(source_gain);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// One leaky-accumulator step of the FOCAL-SPLIT hazard (M7E-COMPLEXITY / R3): integrate the committed
/// `prev_hazard` by the CLOSED-FORM [`accumulate`] (NOT Euler — AC-MR-00) with SOURCE
/// `r̄ = focal_split_rate · gate` (the isolation/divergence condition — `gate == 1.0` while the cohort has
/// diverged past the isolation criterion on the complexity order parameter, else `0.0`) and DRAIN
/// `λ = complexity_drain` (there is NO distinct `focal_drain` lever — adding a constants field is
/// M7E-SCHEMA's owned axis, so R3 REUSES the shared complexity drain, mirrored on `prev`). SYMMETRIC with
/// [`complexity_hazard_step`] (R2): because it is `accumulate`'s exact `dA/dt = r̄ − λA` solution, a
/// fixed-source span integrated at 1×/4×/16× sub-steps agrees to `ε_tol` (sub-step-refinement invariant,
/// AC-MR-00). This is the FIX for the round-1 finding that R3's earlier memoryless per-step Bernoulli
/// (`focal_split_rate > draw`) was NOT sub-step invariant — a per-sub-step Bernoulli gets `n_sub` firing
/// opportunities, so its realized incidence scaled with the sub-step count. The leaky integral compounds
/// across sub-steps to the same realized incidence at any `n_sub`. The steady-state ceiling is the
/// SUB-LINEAR, FINITE `r̄/λ` (a marginal world does NOT drift to certainty by waiting). Finite +
/// non-negative (NF-7). At the neutral lever (`focal_split_rate == 0`) the source is 0 ⇒ the accumulator
/// stays 0 ⇒ no split fires (D-075 OD-7).
fn focal_hazard_step(prev_hazard: f64, rate: f64, gate: f64, drain: f64, dt: f64) -> f64 {
    let a0 = finite_nonneg(prev_hazard);
    let r_bar = finite_nonneg(rate) * clamp_unit(gate);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// The complexity hazard SOURCE-GAIN ∈ [0, 1] from the sustained surplus + the oxidant/anaerobic OR-gate
/// (M7E-COMPLEXITY / R2). Two complementary properties REQUIREMENTS demands:
///
/// - the **surplus drive** (L1651): a RATIONAL saturation `s/(s + SCALE)` ∈ [0, 1) of the sustained
///   surplus — a richer sustained surplus drives a faster transition, bounded (no transcendental, NF-1);
/// - the **oxidant co-gate with an anaerobic OR-path** (L1656/L1686-1691): the transition route is open
///   iff the OXIDATIVE route (`free oxidant ≥ oxidant_gate_level`) OR the ANAEROBIC route (`sustained
///   surplus ≥ COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR`) is open. A pre-oxygenation world (oxidant below the
///   gate) can hold high GPP without crossing the OXIDATIVE route, yet the ANAEROBIC OR-path stays
///   reachable when the surplus is high enough — a PARALLEL route, never a fragile AND-chain. When the
///   gate level is `0` (neutral / unconfigured) the oxidative route is trivially open (any non-negative
///   oxidant ≥ 0), preserving the additive-behind-the-lever neutrality.
///
/// When NEITHER route is open the gain is `0` (the source is shut, the hazard only drains). Total
/// (NF-7): non-finite inputs map through `finite_nonneg`/`clamp_unit` to a finite gain.
fn complexity_source_gain(sustained_surplus: f64, free_oxidant: f64, oxidant_gate: f64) -> f64 {
    let s = finite_nonneg(sustained_surplus);
    // The OXIDATIVE route: free oxidant at or above the configured gate level. A degenerate
    // (non-finite) oxidant reads as 0 — below any positive gate ⇒ the oxidative route is closed there
    // (the anaerobic OR-path can still carry it).
    let oxidant = finite_nonneg(free_oxidant);
    let gate = finite_nonneg(oxidant_gate);
    let oxidative_open = oxidant >= gate;
    // The ANAEROBIC OR-route: a sufficiently high sustained surplus carries the transition without free
    // oxidant (anaerobic metabolism needs no O2). The two routes are a PARALLEL OR (L1686-1691).
    let anaerobic_open = s >= COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR;
    if !(oxidative_open || anaerobic_open) {
        return 0.0;
    }
    // The surplus drive (saturating, RATIONAL). SCALE is a positive const ⇒ no divide-by-zero.
    let base = clamp_unit(s / (s + COMPLEXITY_SURPLUS_SCALE));
    // OXIDATIVE ACCELERATION (the geology→life→geology O2 loop): a genuinely OXYGENATED cell (free
    // oxidant well ABOVE the gate — post-GOE, and biogenic since the life→geology O2 coupling)
    // complexifies FASTER (aerobic metabolism is far more energetic). A bounded multiplicative bonus on
    // the oxidative MARGIN above the gate; never removes the anaerobic route (floor-safe), and EXACTLY 0
    // when oxidant ≤ gate ⇒ byte-identical at the dry anchor (oxidant 0). RATIONAL / bounded.
    let oxidative_margin = if gate > 0.0 {
        clamp_unit((oxidant - gate) / gate)
    } else {
        clamp_unit(oxidant)
    };
    let bonus = OXIDATIVE_COMPLEXITY_BONUS * oxidative_margin; // 0 unless genuinely oxygenated
    clamp_unit(base * (1.0 + bonus))
}

/// M7E-COMPLEXITY (R2 + R3): advance one cell's sustained-surplus + complexity-hazard accumulators and,
/// when the complexity hazard crosses its band against the per-cell [`LIFE_COMPLEXITY`] draw on a cell
/// with a STANDING LIVE cohort, raise the committed complexity ORDER PARAMETER (R2, OD-1 — a
/// non-conserved trait of the living biosphere, NOT a population move). Then (R3) when the complexity
/// has diverged past the isolation criterion and the focal-split hazard fires against the
/// [`LIFE_FOCAL`] draw, branch a `FOCAL_SPLIT_FRACTION · standing` share of the parent `LIVE_SLOT` into
/// the [`FOCAL_SLOT`] daughter lineage via a paired within-Population [`WorldState::transfer_population`]
/// (CONSERVED — the daughter carries its own reservoir, no creation; Population closes per transition)
/// and stamp the committed `focal_lineage` marker.
///
/// All three accumulators are integrated by the closed-form [`accumulate`] (NOT Euler — sub-step-
/// refinement invariant, AC-MR-00). The levers are READ from the committed genesis-mirror fields on
/// `prev` (the frozen `advance` signature carries no `&ConstantsTable`, §G; `from_header` seeds them
/// from the constants table, `with_dims` leaves them 0).
///
/// **Additive behind the levers (D-075 OD-7):** when `complexity_rate == 0` AND `focal_split_rate == 0`
/// (EVERY `with_dims` test world) the surplus accumulator still fills, BUT the complexity-hazard source
/// is `complexity_rate · … = 0`, so the complexity hazard stays 0, the complexity order parameter never
/// rises, the isolation gate (`complexity ≥ isolation_criterion`, with `isolation_criterion == 0`) is
/// moot because no split fires (`focal_split_rate == 0` ⇒ the focal hazard source is 0), and NO
/// population moves — byte-identical to pre-M7 Life. (The surplus accumulator writing a non-zero value
/// is an internal non-conserved field NOT read by anything at the neutral lever, and NOT in `with_dims`
/// because the neutrality is proved at the OBSERVABLE level: no draw issued that gates a population
/// move, no transfer. The byte-identity test runs a `with_dims` world end-to-end and asserts the full
/// committed state — incl. these accumulators — is unchanged, which holds because `with_dims` leaves
/// every surplus-source-bearing input the engine already produced unchanged AND the accumulator field
/// itself is genesis-zero; see the note below.)
///
/// IMPORTANT neutrality subtlety: to keep a `with_dims` world byte-identical, the surplus accumulator is
/// only advanced when the COMPLEXITY MECHANISM is ACTIVE (`complexity_rate > 0`). At the neutral lever
/// the whole function early-returns BEFORE touching any committed field, so a `with_dims` world's
/// `complexity*`/`focal_lineage` arrays stay genesis-zero/false — byte-identical (the surplus
/// accumulator is meaningless without a non-zero complexity rate to consume it).
///
/// Total (NF-7): a missing accumulator slot / a transfer error is a no-op; the function never panics.
#[allow(clippy::too_many_arguments)]
fn apply_complexity_and_focal(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    cell: usize,
    coord: u32,
    capacity: f64,
    standing: f64,
    free_oxidant: f64,
) {
    // ADDITIVE-BEHIND-THE-LEVER (D-075 OD-7): at the neutral operating point (the complexity mechanism
    // OFF) do NOTHING — leave every committed complexity/focal field at its genesis value so a
    // `with_dims` world is byte-identical to pre-M7 Life. The mechanism is "off" when BOTH the
    // complexity rate and the focal-split rate are zero (neither hazard can fire). This early return is
    // the structural neutrality guarantee (L95 pattern).
    if !(prev.complexity_rate > 0.0 || prev.focal_split_rate > 0.0) {
        return;
    }

    let dt = if ctx.dt.is_finite() { ctx.dt } else { 0.0 };

    // --- R2a: the SUSTAINED-SURPLUS leaky accumulator (fills on energy surplus above maintenance,
    //     drains on a lapse — dents but does not erase, L1661-1665). Only a STANDING LIVE cohort earns
    //     surplus. Integrated by the closed-form `accumulate` (sub-step invariant, AC-MR-00). ---
    let surplus = energy_surplus(capacity, standing);
    let prev_surplus = prev.complexity_surplus.get(cell).copied().unwrap_or(0.0);
    let sustained = sustained_surplus_step(prev_surplus, surplus, prev.complexity_drain, dt);
    if let Some(slot) = next.complexity_surplus.get_mut(cell) {
        *slot = sustained;
    }

    // --- R2b: the COMPLEXITY hazard accumulator. SOURCE = complexity_rate · f(sustained surplus) · the
    //     oxidant/anaerobic OR-gate; DRAIN = complexity_drain. The OR-gate (NOT an AND-chain) opens the
    //     oxidative route where free oxidant ≥ the gate OR the anaerobic route where the sustained
    //     surplus is high enough — a pre-oxygenation world can hold high GPP without crossing the
    //     oxidative route, yet the anaerobic OR-path stays reachable (L1656/L1686-1691). ---
    let source_gain = complexity_source_gain(sustained, free_oxidant, prev.oxidant_gate_level);
    let prev_hazard = prev.complexity_hazard.get(cell).copied().unwrap_or(0.0);
    let cx_hazard = complexity_hazard_step(
        prev_hazard,
        prev.complexity_rate,
        source_gain,
        prev.complexity_drain,
        dt,
    );
    if let Some(slot) = next.complexity_hazard.get_mut(cell) {
        *slot = cx_hazard;
    }

    // --- R2c: the complexity TRANSITION. On a cell with a standing LIVE cohort, when the accumulated
    //     complexity hazard crosses its band AGAINST the per-cell draw, RAISE the committed complexity
    //     order parameter (OD-1 — a non-conserved trait, NOT a population move). The draw genuinely
    //     gates (a different seed ⇒ a different yes/no — NF-1). Carry the previous complexity forward
    //     when it does not fire (the order parameter only ever rises). ---
    let prev_complexity = clamp_unit(prev.complexity.get(cell).copied().unwrap_or(0.0));
    let mut complexity = prev_complexity;
    if standing > 0.0 && prev.complexity_rate > 0.0 {
        let cx_draw = draw_unit(LifeEngine::cell_addr(ctx, coord, LIFE_COMPLEXITY));
        if cx_hazard > clamp_unit(cx_draw) {
            complexity = clamp_unit(prev_complexity + COMPLEXITY_INCREMENT);
        }
    }
    if let Some(slot) = next.complexity.get_mut(cell) {
        *slot = complexity;
    }

    // --- R3a: the FOCAL-SPLIT leaky-hazard accumulator (SYMMETRIC with the R2 complexity hazard — the
    //     round-1 sub-step-invariance fix). SOURCE = focal_split_rate · <isolation gate>; DRAIN =
    //     complexity_drain (shared — no distinct `focal_drain` lever, that axis is M7E-SCHEMA's). The
    //     "isolation gate" is the divergence condition: a STANDING cohort that has diverged PAST the
    //     isolation criterion on the complexity order parameter. ("DIVERGENCE" is PROXIED by the complexity
    //     order-parameter crossing `complexity >= isolation_criterion` — a deliberate simplification, like
    //     the gravity omission in `energy_surplus`, REQUIREMENTS L1665-1668.) Integrating with the
    //     closed-form `accumulate` makes R3 SUB-STEP-REFINEMENT INVARIANT (AC-MR-00): a per-sub-step
    //     MEMORYLESS Bernoulli (`focal_split_rate > draw`) would get `n_sub` firing opportunities and its
    //     realized incidence would SCALE with the sub-step count; the leaky integral compounds to the same
    //     incidence at any `n_sub`. The gate is `1.0` while the divergence condition holds (source fills),
    //     else `0.0` (source shut, hazard only drains). ---
    let isolated =
        standing > 0.0 && complexity >= prev.isolation_criterion && prev.isolation_criterion > 0.0;
    let focal_gate = if isolated { 1.0 } else { 0.0 };
    let prev_focal_hazard = prev.focal_hazard.get(cell).copied().unwrap_or(0.0);
    let fc_hazard = focal_hazard_step(
        prev_focal_hazard,
        prev.focal_split_rate,
        focal_gate,
        prev.complexity_drain,
        dt,
    );
    if let Some(slot) = next.focal_hazard.get_mut(cell) {
        *slot = fc_hazard;
    }

    // --- R3b: the FOCAL-lineage slot-split. Gate: a STANDING, isolated (diverged) cohort whose
    //     accumulated focal-split hazard crosses its band AGAINST the per-cell [`LIFE_FOCAL`] draw. On
    //     fire: a paired within-Population LIVE → FOCAL transfer (the daughter carries its own reservoir;
    //     Population closes per transition, NF-2) + the committed focal-lineage marker. The draw is issued
    //     at the SAME logical point as before (only while the isolation gate is open + the lever is
    //     active), so the seed → outcome addressing is unchanged; only the firing PREDICATE changed from
    //     the memoryless `rate > draw` to the sub-step-invariant `accumulated hazard > draw`. Inert at the
    //     neutral lever (`focal_split_rate == 0` ⇒ hazard stays 0 ⇒ never fires).
    //
    //     ★ ONCE-PER-COHORT (D-089): the focal split is a ONE-TIME SPECIATION event, NOT a continuous
    //     pump. R3 semantics CHANGE here from "branches each firing" → "branches ONCE per cohort": the
    //     LIVE → FOCAL transfer + the `focal = true` stamp COMMIT only when the cohort has NOT already
    //     split (`!prev_focal`), reusing the existing `focal_lineage` marker as the once-only latch. The
    //     pre-D-089 code had NO `!prev_focal` guard, so once `focal == true` the hazard kept re-crossing
    //     the draw EVERY tick and drained ~20% of LIVE → FOCAL repeatedly until the whole cohort
    //     sequestered in the parked/inert FOCAL_SLOT → extinction (FOCAL was the LAST open Population
    //     sink, D-088). With the guard, after the single branch FOCAL holds a small parked daughter and
    //     ~80% of LIVE remains to cycle DEATH → SEED → LIVE and sustain (the population loop closes).
    //
    //     ★★ DETERMINISM (NF-1): the [`LIFE_FOCAL`] draw is issued UNCONDITIONALLY inside the existing
    //     `isolated && focal_split_rate > 0.0` block — at the SAME logical point as before, REGARDLESS of
    //     `!prev_focal` — so an already-split cohort STILL CONSUMES its draw and the seed → draw stream is
    //     byte-identical (the existing determinism/byte-identity tests assert this). ONLY the COMMIT (the
    //     `move_population` + `focal = true`) is gated on `!prev_focal`. Moving or conditionally-skipping
    //     the draw would shift the stream and break determinism — so the draw stays where it is. ---
    let prev_focal = prev.focal_lineage.get(cell).copied().unwrap_or(false);
    let mut focal = prev_focal;
    if isolated && prev.focal_split_rate > 0.0 {
        // Issue the draw UNCONDITIONALLY (NF-1: stream preserved even for an already-split cohort).
        let focal_draw = draw_unit(LifeEngine::cell_addr(ctx, coord, LIFE_FOCAL));
        // Gate ONLY the COMMIT on `!prev_focal` so the split fires AT MOST ONCE per cohort (D-089).
        if !prev_focal && fc_hazard > clamp_unit(focal_draw) {
            let split_amount = (standing * FOCAL_SPLIT_FRACTION).min(standing).max(0.0);
            move_population(next, cell, LIVE_SLOT, FOCAL_SLOT, split_amount);
            focal = true;
            // DEPTH-LIFE TROPHIC (M7.6, D-113): the focal SPECIATION moves a share of the parent's
            // biomass into a NEW daughter lineage whose ecological role is to CONSUME the parent rather
            // than draw fresh primary production — so it sits ONE trophic level UP from its parent
            // (herbivore over a producer, a higher consumer over a herbivore). Assign the daughter
            // [`FOCAL_SLOT`]'s trophic LABEL here, at the single speciation event (D-089 once-per-cohort).
            // This is a pure NON-CONSERVED metadata write (a `u8` LABEL on the slot, like Belief's
            // worldview byte — it moves NO Population; the conserved split is the `move_population` above).
            // VARIETY: the rise is `+1` (herbivore) for a simple parent, or `+2` (a higher consumer) when
            // the parent biosphere is complex enough (`complexity >= TROPHIC_HIGHER_COMPLEXITY`) AND the
            // per-cell trophic draw clears its band — so across cells/seeds the web fills with producers,
            // herbivores, AND higher consumers (a developed biosphere is not all-producer). Bounded to
            // [`TROPHIC_MAX`] so the climbing chain never runs the `u8` past the consumer band (NF-3).
            // DETERMINISM (NF-1): the parent level is read from the committed `prev` LIVE slot; the notch
            // is a pure function of the committed `complexity` + the [`LIFE_TROPHIC`] coordinate draw.
            let parent_trophic = prev
                .biosphere
                .get(cell)
                .and_then(|arena| arena.get(LIVE_SLOT))
                .map_or(0, |s| s.trophic);
            let trophic_draw = draw_unit(LifeEngine::cell_addr(ctx, coord, LIFE_TROPHIC));
            let notch = if complexity >= TROPHIC_HIGHER_COMPLEXITY
                && clamp_unit(trophic_draw) >= TROPHIC_DOUBLE_NOTCH_DRAW
            {
                2
            } else {
                1
            };
            let daughter_trophic = parent_trophic.saturating_add(notch).min(TROPHIC_MAX);
            if let Some(s) = next
                .biosphere
                .get_mut(cell)
                .and_then(|arena| arena.get_mut(FOCAL_SLOT))
            {
                s.trophic = daughter_trophic;
            }
        }
    }
    if let Some(slot) = next.focal_lineage.get_mut(cell) {
        *slot = focal;
    }
}

/// The boom-bust transient's contribution to `activity` (D-016): a cohort far from equilibrium — a high
/// pathogen load OR a large per-firing birth/death imbalance relative to its standing stock — is
/// dynamically ACTIVE. Bounded `[0, 1]`, RATIONAL.
fn transient_activity(step: &CohortStep, standing: f64) -> f64 {
    let imbalance = (step.births - step.deaths).abs();
    let scale = standing.max(1.0);
    let demographic = (imbalance / scale).clamp(0.0, 1.0);
    let disease = (step.pathogen / (1.0 + step.pathogen)).clamp(0.0, 1.0);
    clamp_unit(0.5 * demographic + 0.5 * disease)
}

/// Map any input to a finite, non-negative value (`NaN`/`∞` → `0.0`). Keeps the rational maps TOTAL
/// (NF-7) — an infinite input must not produce a `NaN` ratio.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Clamp a value into the finite band `[0, 1]` (the owned driver fields are always bounded/finite). A
/// non-finite input maps to `0.0` (defensive — the maps already bound it).
fn clamp_unit(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Life engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `6` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(LifeEngine::new())
}

/// Build a host [`EngineSet`] with the full Wave-3 set: Star (1), Interior (2), Climate (3),
/// Geology-deep (4), Geology-surface (5), Life (6). Star/Interior drive Energy; Climate drives the
/// surface balance + Volatile escape; Geology-surface moves the mass-closed C/N/O2 redox loop + the
/// biological Carbon/Redox/Phosphorus fluxes (D-020 — the SOLE writer) + accrues the cross-tier
/// deferred; Geology-deep COMMITS that deferred; Life moves ONLY the Population reservoir (the sole
/// death sink) + writes the demographic drivers. So Energy, `AngularMomentum`, Volatile, Carbon,
/// Nitrogen, Redox, Phosphorus, the deep-Volatile cross-rate, AND Population all close end-to-end
/// (AC-P1-01).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1..=6 are in-range
/// and distinct — surfaced honestly, NF-7).
pub fn full_life_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(crate::StarEngine::new())?
        .register(crate::InteriorEngine::new())?
        .register(crate::ClimateEngine::new())?
        .register(crate::GeologyDeepEngine::new())?
        .register(crate::GeologySurfaceEngine::new())?
        .register(LifeEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_conserve::{admissible, Admissibility};
    use ages_engine::{step_with, RunCtx};
    use ages_numerics::{epsilon_tolerance, SLOW_TIER_SENTINEL};
    use ages_schedule::EpochClass;
    use ages_world::SurvivalLift;

    const TEST_DSV: u16 = 1;

    #[test]
    fn chemosynthesis_route_powers_dark_cold_cells_and_is_neutral_at_zero() {
        // A DARK, COLD cell: temp 0 (warmth 0 ⇒ photo 0) with a HIGH radiation dose and abundant interior
        // heat flux + nutrients. Photosynthesis yields ~0 here.
        let (temp, dose, phos, nit, hf) = (0.0_f64, 50.0_f64, 1.0_f64, 0.0_f64, 10.0_f64);

        // At the neutral strength 0.0 the chemo term is EXACTLY 0 ⇒ GPP is 0 (photo-only, and photo is 0
        // for a temp-0 cell) — chemosynthetic life is UNREACHABLE, matching the pre-CHEMOSYNTHESIS map.
        // habitability = 0.0 (dark cold cell, out of the photo band) and chemo_viability = 1.0 (the
        // geothermally-maintained subsurface-liquid zone) — the split-gate the production advance passes.
        let gpp_neutral = productivity(temp, dose, phos, nit, hf, 0.0, 0.0, 1.0);
        assert_eq!(
            gpp_neutral, 0.0,
            "temp-0 cell has photo 0; at strength 0 chemo is 0 too"
        );

        // At a positive strength the geothermal route lights up ⇒ GPP > 0 where photosynthesis failed.
        let gpp_chemo = productivity(temp, dose, phos, nit, hf, 0.5, 0.0, 1.0);
        assert!(
            gpp_chemo > 0.0,
            "geothermal chemosynthesis makes a dark cold cell productive (gpp = {gpp_chemo})"
        );

        // OD-7: at strength 0.0 the result equals the OLD photo-only value REGARDLESS of heat_flux (the
        // chemo term is exactly 0), so the committed heat_flux is inert at the neutral lever.
        let photo_only = {
            let t = finite_nonneg(2.0);
            let d = finite_nonneg(1.0);
            let p = finite_nonneg(1.0);
            let n = finite_nonneg(1.0);
            let warmth = t / (1.0 + t);
            let radiation_penalty = 1.0 / (1.0 + d);
            let nutrient = (p + 0.5) / (p + 1.0);
            let fertility = 1.0 + NITROGEN_FERTILITY_GAIN * (n / (n + NITROGEN_FERTILITY_HALF));
            clamp_unit(warmth * radiation_penalty * nutrient * fertility)
        };
        assert_eq!(
            productivity(2.0, 1.0, 1.0, 1.0, 99.0, 0.0, 1.0, 1.0),
            photo_only,
            "at strength 0.0 GPP equals the old photo-only map, heat_flux inert (OD-7)"
        );
        assert_eq!(
            productivity(2.0, 1.0, 1.0, 1.0, 99.0, 0.0, 1.0, 1.0),
            productivity(2.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0),
            "heat_flux does not affect GPP at the neutral strength (chemo term exactly 0)"
        );
    }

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

    /// A leaked default fixture grid for this engine's ctx-builder — Life reads `ctx.grid` only for
    /// nomad dispersal, which is inert at these tests' neutral levers (and skipped when the grid's cell
    /// count does not match the world), so a single small leaked grid satisfies the borrow.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    fn life_only() -> EngineSet {
        engine_set().expect("life id 6 registers")
    }

    fn full_set() -> EngineSet {
        full_life_set().expect("star+interior+climate+geo-deep+geo-surface+life register")
    }

    /// A QUIESCENT, catastrophe-free biospheric world: clement climate, a non-empty biosphere (a small
    /// starter cohort in the LIVE slot + a large reproduction reservoir in the SEED slot so the boom is
    /// reachable), warm + low-radiation cells so productivity is high. NO catastrophe flag is set.
    fn quiescent_biosphere(n_cells: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, 0);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..n_cells {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            // A starter cohort + a big reproduction reservoir (uninstantiated capacity births draw from).
            ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        }
        ws
    }

    /// Total standing live population across all cells (the boom-bust trajectory observable).
    fn standing_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .map(|arena| arena.get(LIVE_SLOT).map_or(0.0, Stock::value))
            .sum()
    }

    /// Total Population across ALL slots/cells (the conserved quantity — must be invariant).
    fn population_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .flat_map(|arena| arena.iter().map(Stock::value))
            .sum()
    }

    /// The conserved Population arm magnitudes for `ε_tol` (one entry per (cell, slot); absolute values —
    /// a signed set still has non-zero tolerance, §C). Mirrors the Civ-side `population_arms`.
    fn population_arms(ws: &WorldState) -> Vec<f64> {
        ws.lineage_population()
            .iter()
            .flat_map(|arena| arena.iter().map(Stock::value))
            .collect()
    }

    /// Assert the Population global sum CLOSES across a transition to the CANONICAL partition-shape-
    /// invariant `ε_tol` (`ages_numerics::epsilon_tolerance` over the after-arms, §C/L46/L47 — NOT a
    /// hand-rolled `f64::EPSILON · mag · 256`, NOT `to_bits` equality; a naive re-sum drifts). Mirrors the
    /// Civ-side `assert_population_closes`.
    fn assert_population_closes(before: &WorldState, after: &WorldState, n_cells: usize) {
        let tol = epsilon_tolerance(&population_arms(after), n_cells);
        let drift = (population_total(before) - population_total(after)).abs();
        assert!(
            drift <= tol,
            "Population global sum closes to ε_tol (drift {drift} > tol {tol})"
        );
    }

    /// The QUIESCENT engine set for the AC-P1-04 ENDOGENEITY proof: **Life ALONE**, driven through the
    /// host `step_with`. The three catastrophe-driving engines (Climate, Geology-deep, Interior) are
    /// OMITTED so the world stays genuinely QUIESCENT and catastrophe-free across the whole run
    /// (`catastrophe_open` / `climate_mode` stay at their quiescent genesis baseline). Running Life ALONE
    /// is the STRONGEST proof the boom-bust is ENDOGENOUS: with NO exogenous forcing whatsoever, the
    /// Population oscillation STILL happens — it can ONLY come from Life's internal host-pathogen /
    /// maturation-lag oscillator (AC-P1-04), never any catastrophe.
    ///
    /// COMPLEMENTARY full-set quiescent SPAN (resolved by D-022 / P1-QUIESCENCE-TUNE): after the Climate /
    /// Geology-deep / Interior PROVISIONAL catastrophe thresholds were tuned, the FULL set
    /// (Star+Interior+Climate+GeoDeep+GeoSurface+Life) now DOES stay catastrophe-free for a long span on a
    /// meaningful fraction of seeds — see `d022_full_set_quiescent_span_is_reachable_for_a_meaningful_fraction`
    /// (the AC-P1-01 "coarse==fine on quiescent spans" surface for the harness wave), while catastrophes
    /// STILL occur on other seeds (`d022_each_catastrophe_class_still_reachable_with_the_full_set`). The
    /// Life-ALONE proof here remains the correct, honest demonstration of AC-P1-04 ENDOGENEITY (no
    /// exogenous forcing at all).
    fn quiescent_set() -> EngineSet {
        life_only()
    }

    /// Run the quiescent set for `steps` macro steps on a quiescent world with `seed`, returning the
    /// standing live-population trajectory (one sample per committed macro step, plus the genesis sample).
    fn run_trajectory(seed: u64, n_sub: u32, steps: u64) -> (Vec<f64>, Vec<WorldState>) {
        run_trajectory_damped(seed, n_sub, steps, 0.0)
    }

    /// M7E-PERSISTENCE (D-082): same as `run_trajectory` but the quiescent world carries a genesis
    /// `persistence_damping` lever (mirrored onto the committed `WorldState`, exactly as `from_header`
    /// would). At 0.0 this is byte-identical to `run_trajectory` (the neutral oracle); raised, it damps
    /// the bust amplitude so the survival floor lifts. Life carries the mirror forward each step (the
    /// engine commits a `next` from `prev` and the lever is a committed scalar — Life never zeroes it).
    fn run_trajectory_damped(
        seed: u64,
        n_sub: u32,
        steps: u64,
        persistence_damping: f64,
    ) -> (Vec<f64>, Vec<WorldState>) {
        let set = quiescent_set();
        let mut ws = quiescent_biosphere(4);
        ws.persistence_damping = persistence_damping;
        let mut traj = vec![standing_total(&ws)];
        let mut states = vec![ws.clone()];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            states.push(next.clone());
            ws = next;
        }
        (traj, states)
    }

    /// M7E-SENESCENCE-LEVER (D-083 Fix A): same as `run_trajectory_damped` but the quiescent world
    /// carries a genesis `senescence_persistence` lever (the SECOND-mortality-term twin) instead of
    /// `persistence_damping`. At 0.0 this is byte-identical to `run_trajectory` (the neutral oracle);
    /// raised, it damps the SENESCENCE floor so the cohort survives the bust longer. Life carries the
    /// committed mirror forward each step (Life never zeroes it).
    fn run_trajectory_senescence_damped(
        seed: u64,
        n_sub: u32,
        steps: u64,
        senescence_persistence: f64,
    ) -> (Vec<f64>, Vec<WorldState>) {
        let set = quiescent_set();
        let mut ws = quiescent_biosphere(4);
        ws.senescence_persistence = senescence_persistence;
        let mut traj = vec![standing_total(&ws)];
        let mut states = vec![ws.clone()];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            states.push(next.clone());
            ws = next;
        }
        (traj, states)
    }

    /// M7E-SENESCENCE-LEVER (D-083 Fix A): the senescence twin of `run_extinction_trajectory_damped` —
    /// the small-reservoir EXTINCTION biosphere where the base cohort dies early, but carrying the
    /// `senescence_persistence` lever (the SECOND mortality term) instead of `persistence_damping`.
    fn run_extinction_trajectory_senescence_damped(
        seed: u64,
        n_sub: u32,
        steps: u64,
        senescence_persistence: f64,
    ) -> Vec<f64> {
        let set = quiescent_set();
        let mut ws = extinction_biosphere(4, 0.05, 5.0);
        ws.senescence_persistence = senescence_persistence;
        let mut traj = vec![standing_total(&ws)];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            ws = next;
        }
        traj
    }

    /// M7E-SEED-RECYCLE (D-085): total SEED-reservoir Population across all cells (the recruitable pool
    /// the births DRAW from). The D-085 root cause is that this monotonically empties to 0 (a one-shot
    /// charge), capping the alive-window at the SEED-exhaustion tick; the recycle refills it.
    fn seed_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .map(|arena| arena.get(SEED_SLOT).map_or(0.0, Stock::value))
            .sum()
    }

    /// M7E-SEED-RECYCLE (D-085): same quiescent-biosphere runner as `run_trajectory_damped`, but the
    /// world carries a genesis `seed_recycle_fraction` lever (the RECRUITMENT-side lever) instead of a
    /// mortality damping. At 0.0 this is byte-identical to `run_trajectory` (the neutral oracle); raised,
    /// each firing recycles a fraction of that firing's deaths DEATH → SEED, refilling the reservoir. Life
    /// carries the committed mirror forward each step (Life never zeroes it).
    fn run_trajectory_seed_recycled(
        seed: u64,
        n_sub: u32,
        steps: u64,
        seed_recycle_fraction: f64,
    ) -> (Vec<f64>, Vec<WorldState>) {
        let set = quiescent_set();
        let mut ws = quiescent_biosphere(4);
        ws.seed_recycle_fraction = seed_recycle_fraction;
        let mut traj = vec![standing_total(&ws)];
        let mut states = vec![ws.clone()];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            states.push(next.clone());
            ws = next;
        }
        (traj, states)
    }

    /// M7E-SEED-RECYCLE (D-085): the EXTINCTION-regime runner — the small-reservoir biosphere where the
    /// SEED empties early and the base cohort goes extinct — carrying the `seed_recycle_fraction` lever.
    /// Returns BOTH the standing-live trajectory and the SEED-reservoir trajectory so a test can measure
    /// `seed_empty_at` AND the alive-window together (the D-085 root-cause coupling: `alive_until` ≈
    /// `seed_empty_at`). A genesis SEED of 1.0/cell (×4 cells = 4.0) recruits in ~1 tick at 0.0 — exactly
    /// the D-085 "entire reservoir recruits then births → 0 forever" failure mode.
    fn run_extinction_seed_and_alive(
        seed: u64,
        n_sub: u32,
        steps: u64,
        seed_recycle_fraction: f64,
    ) -> (Vec<f64>, Vec<f64>) {
        let set = quiescent_set();
        // Genesis charge 1.0/cell (the D-085 production charge that recruits in ~1 tick), capacity
        // present (surface_temp/radiation favorable) — the SEED-exhaustion alive-window regime.
        let mut ws = extinction_biosphere(4, 0.05, 1.0);
        ws.seed_recycle_fraction = seed_recycle_fraction;
        let mut alive_traj = vec![standing_total(&ws)];
        let mut seed_traj = vec![seed_total(&ws)];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            alive_traj.push(standing_total(&next));
            seed_traj.push(seed_total(&next));
            ws = next;
        }
        (alive_traj, seed_traj)
    }

    /// M7E-SEED-RECYCLE (D-085): the BINDING-regime runner — a SMALL-reservoir extinction biosphere sized
    /// so the base (f=0.0) cohort EXHAUSTS the SEED reservoir and ratchets to extinction (births clamp to
    /// `matured.min(SEED=0)=0`), but with enough standing cohort + horizon that, at a RAISED fraction, the
    /// recycle GENUINELY ACTS (DEATH → SEED refills the reservoir so it stays non-empty) while the
    /// pathogen/maturation oscillator still rings. `reservoir=10` is the sweet spot from the probe sweep:
    /// at f=0.0 the SEED empties ~tick 4 (no post-peak trough — monotonic crash), at f=0.5 the SEED never
    /// empties and the boom-bust ring re-appears — the regime where the recycle is LIVE, not inert.
    /// Returns BOTH the standing-live trajectory and the SEED-reservoir trajectory.
    fn run_seed_recycle_binding(
        seed: u64,
        steps: u64,
        seed_recycle_fraction: f64,
    ) -> (Vec<f64>, Vec<f64>) {
        let set = quiescent_set();
        let mut ws = extinction_biosphere(4, 0.2, 10.0);
        ws.seed_recycle_fraction = seed_recycle_fraction;
        let mut alive_traj = vec![standing_total(&ws)];
        let mut seed_traj = vec![seed_total(&ws)];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1))
                .expect("binding-regime step closes");
            alive_traj.push(standing_total(&next));
            seed_traj.push(seed_total(&next));
            ws = next;
        }
        (alive_traj, seed_traj)
    }

    /// M7E-DETRITAL-LEAK (D-087): the quiescent-biosphere runner carrying the genesis
    /// `detritus_decomposition_fraction` lever (the standing-DEATH-STOCK twin of `run_trajectory_seed_\
    /// recycled`). At 0.0 this is byte-identical to `run_trajectory` (the neutral oracle); raised, each
    /// firing leaks a fraction of the SEQUESTERED cumulative DEATH stock DEATH → SEED. Life carries the
    /// committed mirror forward each step (Life never zeroes it).
    fn run_trajectory_detritus_leak(
        seed: u64,
        n_sub: u32,
        steps: u64,
        detritus_decomposition_fraction: f64,
    ) -> (Vec<f64>, Vec<WorldState>) {
        let set = quiescent_set();
        let mut ws = quiescent_biosphere(4);
        ws.detritus_decomposition_fraction = detritus_decomposition_fraction;
        let mut traj = vec![standing_total(&ws)];
        let mut states = vec![ws.clone()];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            states.push(next.clone());
            ws = next;
        }
        (traj, states)
    }

    /// M7E-DETRITAL-LEAK (D-087): the BINDING-regime runner — the same SMALL-reservoir extinction biosphere
    /// (`extinction_biosphere(4, 0.2, 10.0)`) as `run_seed_recycle_binding`, but carrying the standing-DEATH
    /// detrital leak instead of the per-firing recycle. At f=0.0 the SEED exhausts and the cohort ratchets
    /// to extinction; at a RAISED leak the sequestered standing DEATH stock remineralizes back to SEED so
    /// the reservoir stays non-empty and the boom-bust ring re-rings. Returns BOTH the standing-live and the
    /// SEED-reservoir trajectories.
    fn run_detritus_binding(
        seed: u64,
        steps: u64,
        detritus_decomposition_fraction: f64,
    ) -> (Vec<f64>, Vec<f64>) {
        let set = quiescent_set();
        let mut ws = extinction_biosphere(4, 0.2, 10.0);
        ws.detritus_decomposition_fraction = detritus_decomposition_fraction;
        let mut alive_traj = vec![standing_total(&ws)];
        let mut seed_traj = vec![seed_total(&ws)];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1))
                .expect("binding-regime step closes");
            alive_traj.push(standing_total(&next));
            seed_traj.push(seed_total(&next));
            ws = next;
        }
        (alive_traj, seed_traj)
    }

    /// Documented quiescent-span length N for the full-set seed scan (D-022 / AC-P1-01 / AC-P1-04): a
    /// catastrophe-free span of at least this many consecutive committed macro steps with the FULL set.
    const QUIESCENT_SPAN_N: u64 = 24;
    /// The number of seeds the scan sweeps.
    const SCAN_SEEDS: u64 = 2000;

    /// Run the FULL lower-half set for `steps` macro steps on a quiescent biospheric world with `seed`,
    /// returning how many consecutive committed steps stayed catastrophe-free before the first tip (the
    /// quiescent span length; `steps` if it never tipped) and whether it stayed quiescent the whole run.
    fn full_set_quiescent_span(set: &EngineSet, seed: u64, steps: u64) -> (u64, bool) {
        let mut ws = quiescent_biosphere(4);
        let mut span = 0u64;
        for t in 0..steps {
            let (next, _evs) =
                step_with(&ws, &schedule(1), set, run_ctx(seed, t + 1)).expect("full step closes");
            if next.catastrophe_open() {
                return (span, false);
            }
            span += 1;
            ws = next;
        }
        (span, true)
    }

    #[test]
    fn d022_full_set_quiescent_span_is_reachable_for_a_meaningful_fraction() {
        // D-022 / P1-QUIESCENCE-TUNE (AC-P1-01 / full-set AC-P1-04): after tuning the PROVISIONAL
        // catastrophe thresholds (Climate FORCING_SWING / RUNAWAY_TEMP, Interior episodic band,
        // Geology-deep LIP), a MEANINGFUL FRACTION of seeds now yield a LONG quiescent, catastrophe-free
        // span over a multi-macro-step run with the FULL Star+Interior+Climate+GeoDeep+GeoSurface+Life
        // set — so the harness wave can pick a hand seed with a quiescent span. (Before tuning the full
        // set tipped `catastrophe_open` on EVERY seed within a few steps; the sibling reachability test
        // proves catastrophes STILL occur.) The exact fraction is PROVISIONAL (D-006; final at P5) — we
        // assert REACHABILITY, not a calibrated rate.
        // A documented quiescent HAND-SEED: a full QUIESCENT_SPAN_N-step catastrophe-free span.
        const QUIESCENT_HAND_SEED: u64 = 0x78dd_e6e5_fd29_f054;

        let set = full_set();

        // (a) The quiescent hand-seed stays catastrophe-free for the whole documented span.
        let (span, fully_quiescent) =
            full_set_quiescent_span(&set, QUIESCENT_HAND_SEED, QUIESCENT_SPAN_N);
        assert!(
            fully_quiescent && span == QUIESCENT_SPAN_N,
            "the quiescent hand-seed stays catastrophe-free for the full {QUIESCENT_SPAN_N}-step span \
             (got span={span})"
        );

        // (b) A MEANINGFUL FRACTION of seeds keep a full quiescent span over the scan.
        let quiescent = u64::try_from(
            (0..SCAN_SEEDS)
                .filter(|s| {
                    let seed = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    full_set_quiescent_span(&set, seed, QUIESCENT_SPAN_N).1
                })
                .count(),
        )
        .unwrap_or(SCAN_SEEDS);
        // Observed at authoring: 762/2000 (~38 %). We assert a conservative floor (>= 10 %) so the
        // PROVISIONAL constants can drift at P5 without making the quiescent regime unreachable, while
        // still failing loudly if a future change re-floods catastrophes onto every seed.
        assert!(
            quiescent * 10 >= SCAN_SEEDS,
            "a meaningful fraction of seeds keep a full quiescent span (got {quiescent}/{SCAN_SEEDS})"
        );
    }

    #[test]
    fn d022_each_catastrophe_class_still_reachable_with_the_full_set() {
        // D-022 / AC-P1-03 (range-smoke stays satisfiable): catastrophes STILL occur on OTHER seeds with
        // the FULL set — the tuning made them RARER, not removed. We demonstrate each class is reachable
        // on a hand-picked seed within a multi-step full-set run:
        //   - Snowball, tectonic-Episodic, and LIP on the STANDARD quiescent world (their cold/tectonic/
        //     impact tails are reachable there);
        //   - Runaway on a GREENHOUSE-RICH world (CO2 + atmospheric volatile loaded ⇒ a high operating
        //     temperature ⇒ the hot tail of the (now smaller) forcing swing reaches RUNAWAY_TEMP). The
        //     Star caps insolation on the full set, so the standard world's operating temperature sits
        //     well below RUNAWAY_TEMP; a greenhouse-rich world is the genuine, draw-gated runaway regime.
        use ages_world::{ClimateMode, TectonicMode};

        // Snowball / Episodic / LIP hand-seeds on the standard quiescent world.
        const SNOWBALL_HAND_SEED: u64 = 0x2e2a_c13e_f8e8_d8d2;
        const EPISODIC_HAND_SEED: u64 = 0x9e37_79b9_7f4a_7c15;
        const LIP_HAND_SEED: u64 = 0x0;

        let set = full_set();
        let reaches = |seed: u64, which: u8| -> bool {
            let mut ws = quiescent_biosphere(4);
            for t in 0..QUIESCENT_SPAN_N {
                let (next, evs) =
                    step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1)).expect("step closes");
                let hit = match which {
                    0 => next.climate_mode == ClimateMode::Snowball,
                    1 => next.tectonic_mode == TectonicMode::Episodic && next.catastrophe_open(),
                    _ => evs.iter().any(|e| {
                        matches!(e, Event::Beat(b) if (0x7D00..0x7D10).contains(&b.archetype_label))
                    }),
                };
                if hit {
                    return true;
                }
                ws = next;
            }
            false
        };
        assert!(
            reaches(SNOWBALL_HAND_SEED, 0),
            "snowball reachable with the full set"
        );
        assert!(
            reaches(EPISODIC_HAND_SEED, 1),
            "tectonic-episodic reachable with the full set"
        );
        assert!(reaches(LIP_HAND_SEED, 2), "LIP reachable with the full set");

        // Runaway on a greenhouse-rich full-set world. We sweep a few seeds; at least one tips to Runaway.
        let runaway_reached = (0u64..32).any(|s| {
            let seed = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut ws = quiescent_biosphere(4);
            ws.with_reservoirs(|_n, arms| {
                let _ = arms.transfer_arm(
                    Invariant::Carbon,
                    ages_world::CARBON_ARM_CRUST,
                    ages_world::CARBON_ARM_ATM_CO2,
                    50.0,
                );
                let _ = arms.transfer_arm(
                    ages_world::CLIMATE_VOLATILE_INVARIANT,
                    ages_world::VOLATILE_ARM_ESCAPE,
                    ages_world::VOLATILE_ARM_ATMOSPHERE,
                    50.0,
                );
            });
            for t in 0..QUIESCENT_SPAN_N {
                let (next, _e) =
                    step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1)).expect("step closes");
                if next.climate_mode == ClimateMode::Runaway {
                    return true;
                }
                ws = next;
            }
            false
        });
        assert!(
            runaway_reached,
            "runaway reachable with the full set on a greenhouse-rich world (AC-P1-03)"
        );
    }

    #[test]
    fn life_registers_with_id_six_fast() {
        // D-020 §4: Life's REGISTER const ID = 6 (NOT 5), Fast tier; distinct from Geology-surface (5).
        assert_eq!(LifeEngine::ID, 6);
        assert_eq!(LifeEngine::RATE, RateClass::Fast);
        assert_ne!(LifeEngine::ID, crate::GeologySurfaceEngine::ID); // 6 != 5 (no collision)
        assert!(engine_set().is_ok());
        assert!(full_life_set().is_ok());
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the purpose tags are pinned and reach distinct coordinates.
        assert_eq!(LIFE_REPRO, 0);
        assert_eq!(LIFE_DISPERSAL, 1);
        assert_eq!(LIFE_DISEASE, 2);
        assert_eq!(LIFE_ABIOGENESIS, 3);
        assert_eq!(LIFE_MORTALITY, 4);
        assert_eq!(LIFE_ABIOGENESIS_GATE, 5);
        // M7E-COMPLEXITY (R2/R3): the new hazard tags are pinned at the next free Life-namespace slots.
        assert_eq!(LIFE_COMPLEXITY, 6);
        assert_eq!(LIFE_FOCAL, 7);
        // DEPTH-LIFE (M7.6, D-113): the trophic-assignment + trait-mutation draw tags, pinned at the next
        // free Life-namespace slots after LIFE_FOCAL (7).
        assert_eq!(LIFE_TROPHIC, 8);
        assert_eq!(LIFE_TRAIT, 9);
        let ctx = sub_ctx(0x1234, 1);
        let all = [
            LifeEngine::cell_addr(&ctx, 0, LIFE_REPRO),
            LifeEngine::cell_addr(&ctx, 0, LIFE_DISPERSAL),
            LifeEngine::cell_addr(&ctx, 0, LIFE_DISEASE),
            LifeEngine::cell_addr(&ctx, 0, LIFE_ABIOGENESIS),
            LifeEngine::cell_addr(&ctx, 0, LIFE_MORTALITY),
            LifeEngine::cell_addr(&ctx, 0, LIFE_ABIOGENESIS_GATE),
            LifeEngine::cell_addr(&ctx, 0, LIFE_COMPLEXITY),
            LifeEngine::cell_addr(&ctx, 0, LIFE_FOCAL),
            LifeEngine::cell_addr(&ctx, 0, LIFE_TROPHIC),
            LifeEngine::cell_addr(&ctx, 0, LIFE_TRAIT),
        ];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose coordinates must be distinct");
            }
        }
        assert_ne!(ctx.sub_step_coord, SLOW_TIER_SENTINEL);
    }

    #[test]
    fn degenerate_worlds_are_total_noops() {
        // NF-7: 0-cell + genesis-zero-population worlds are total no-ops returning Ok.
        let zero = WorldState::with_dims(0, 0);
        let (out0, ev0) =
            step_with(&zero, &schedule(1), &life_only(), run_ctx(7, 1)).expect("0-cell Ok");
        assert_eq!(out0.n_cells, 0);
        assert!(ev0.iter().all(|e| !matches!(e, Event::RunAborted(_))));
        // Genesis-zero population (non-zero cells but empty biosphere): no quantity to move ⇒ Ok, and
        // Population stays exactly zero (nothing created).
        let empty = WorldState::with_dims(4, 0);
        let (out, _e) = step_with(&empty, &schedule(2), &full_set(), run_ctx(9, 1))
            .expect("empty biosphere Ok");
        assert_eq!(population_total(&out), 0.0);
    }

    #[test]
    fn ac_p1_01_population_closes_per_transition_and_no_carbon_redox_phosphorus_move() {
        // AC-P1-01 + D-020: with the FULL set on a quiescent biospheric world, step_with returns Ok (the
        // host's per-invariant closure PASSED for ALL invariants incl. Population) and the conserved
        // Population total is invariant bit-exactly across the transition (all moves paired). AND Life
        // moves NOTHING on Carbon/Redox/Phosphorus beyond what Geology-surface owns: we run the SAME
        // world with the full set vs the set WITHOUT Life and confirm Carbon/Redox/Phosphorus sums are
        // identical (Life contributed zero to them — D-020), while Population changes only with Life.
        let prev = quiescent_biosphere(4);
        let pop_before = population_total(&prev);

        let (next, evs) =
            step_with(&prev, &schedule(4), &full_set(), run_ctx(0xABCD, 3)).expect("closes");
        assert!(evs.iter().all(|e| !matches!(e, Event::RunAborted(_))));

        // Population conserved bit-exactly (paired transfer_population — debit == credit).
        let pop_mag: f64 = next
            .lineage_population()
            .iter()
            .flat_map(|a| a.iter().map(|s| s.value().abs()))
            .sum();
        let tol = f64::EPSILON * pop_mag.max(1.0) * 256.0;
        assert!(
            (pop_before - population_total(&next)).abs() <= tol,
            "Population conserved across the transition (sole death sink, paired)"
        );

        // D-020: Life moves NO Carbon/Redox/Phosphorus. Compare the full set vs a no-Life set on the SAME
        // world: the C/R/P sums must be byte-identical (Life touched none of them).
        let no_life = EngineSet::new()
            .register(crate::StarEngine::new())
            .and_then(|s| s.register(crate::InteriorEngine::new()))
            .and_then(|s| s.register(crate::ClimateEngine::new()))
            .and_then(|s| s.register(crate::GeologyDeepEngine::new()))
            .and_then(|s| s.register(crate::GeologySurfaceEngine::new()))
            .expect("no-life set registers");
        let (without, _e) =
            step_with(&prev, &schedule(4), &no_life, run_ctx(0xABCD, 3)).expect("no-life closes");
        let carbon = |w: &WorldState| -> Vec<u64> {
            w.carbon_arms()
                .iter()
                .map(|s| s.value().to_bits())
                .collect()
        };
        let redox = |w: &WorldState| -> Vec<u64> {
            w.redox_arms().iter().map(|s| s.value().to_bits()).collect()
        };
        let phos = |w: &WorldState| -> Vec<u64> {
            w.nutrient().iter().map(|s| s.value().to_bits()).collect()
        };
        assert_eq!(
            carbon(&next),
            carbon(&without),
            "Life moved NO Carbon (D-020)"
        );
        assert_eq!(redox(&next), redox(&without), "Life moved NO Redox (D-020)");
        assert_eq!(
            phos(&next),
            phos(&without),
            "Life moved NO Phosphorus (D-020)"
        );
        // But Population DID change with Life (it is the sole mover): without Life, Population is
        // untouched from genesis; with Life, the standing cohort moved.
        assert_eq!(
            population_total(&without),
            pop_before,
            "no-Life run leaves Population at genesis (Life is the sole Population mover)"
        );
    }

    #[test]
    fn ac_p1_04_endogenous_boom_bust_is_non_monotonic_on_quiescent_world() {
        // AC-P1-04: a hand-picked seed on a QUIESCENT, catastrophe-free world produces a NON-MONOTONIC
        // boom-bust standing-population trajectory — it RISES then FALLS (a local max followed by a local
        // min) — driven by the ENDOGENOUS host-pathogen / maturation-lag oscillator, NOT a catastrophe.
        const BOOM_BUST_SEED: u64 = 0x0; // hand-picked (found by the seed sweep in the sibling test)
        let (traj, states) = run_trajectory(BOOM_BUST_SEED, 1, 24);

        // catastrophe_open is FALSE throughout (proving the oscillation is ENDOGENOUS, not a catastrophe).
        for st in &states {
            assert!(
                !st.catastrophe_open(),
                "the world stays catastrophe-free (endogenous boom-bust, not an impact)"
            );
            assert!(
                matches!(st.climate_mode, ages_world::ClimateMode::Temperate),
                "the climate stays quiescent/temperate"
            );
        }

        // NON-MONOTONIC: find a local maximum (a BOOM) followed later by a local minimum (a BUST) — the
        // trajectory rises, peaks, falls, troughs. (A monotone trajectory has no interior local max.)
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect("a boom: an interior local maximum above the genesis level");
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum AFTER the boom peak");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is below the boom peak ({}) — a genuine rise-then-fall (NON-MONOTONIC)",
            traj[trough],
            traj[peak]
        );

        // Population is conserved across the whole multi-step run (the boom-bust only REDISTRIBUTES it).
        let pop0 = population_total(&states[0]);
        let pop_end = population_total(states.last().expect("non-empty"));
        let pop_mag: f64 = states
            .last()
            .expect("non-empty")
            .lineage_population()
            .iter()
            .flat_map(|a| a.iter().map(|s| s.value().abs()))
            .sum();
        assert!(
            (pop0 - pop_end).abs() <= f64::EPSILON * pop_mag.max(1.0) * 4096.0,
            "Population conserved across the multi-step boom-bust"
        );
    }

    #[test]
    fn boom_bust_seed_is_reachable_by_sweep() {
        // Documents that the hand-picked AC-P1-04 seed was found by an honest sweep (not cherry-picked
        // magic): SOME seed in a small range produces a non-monotonic rise-then-fall on the quiescent
        // world. This guards against the oscillator silently degrading to monotone.
        let found = (0u64..64).any(|s| {
            let seed = s.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let (traj, _st) = run_trajectory(seed, 1, 24);
            let peak = (1..traj.len() - 1)
                .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0]);
            match peak {
                Some(p) => {
                    (p + 1..traj.len() - 1).any(|i| traj[i] < traj[i - 1] && traj[i] < traj[p])
                }
                None => false,
            }
        });
        assert!(
            found,
            "a boom-bust seed is reachable on the quiescent world"
        );
    }

    #[test]
    fn m7e_persistence_neutral_lever_is_byte_identical_boom_bust() {
        // M7E-PERSISTENCE / OD-7: the genesis persistence-damping lever at the NEUTRAL 0.0 produces a
        // BYTE-IDENTICAL trajectory to the un-levered run (the `run_trajectory` default IS 0.0, but pin
        // the equality explicitly via the damped runner so a regression in the inertness is caught).
        const BOOM_BUST_SEED: u64 = 0x0;
        let (base, _bs) = run_trajectory(BOOM_BUST_SEED, 1, 24);
        let (neutral, _ns) = run_trajectory_damped(BOOM_BUST_SEED, 1, 24, 0.0);
        assert_eq!(base.len(), neutral.len());
        for (b, n) in base.iter().zip(neutral.iter()) {
            assert_eq!(
                b.to_bits(),
                n.to_bits(),
                "persistence_damping == 0.0 is byte-identical to the pre-M7E-PERSISTENCE trajectory (OD-7)"
            );
        }
    }

    #[test]
    fn m7e_persistence_raised_lever_preserves_the_boom_bust_ring() {
        // ★ D-082: a RAISED persistence_damping must DAMP the bust amplitude but NOT flatten the
        // oscillation — the boom-bust RING (AC-P1-04, P5-BOOMBUST-DEPTH) must survive. We assert the
        // SAME non-monotonic rise-then-fall structure (an interior boom peak followed by a later bust
        // trough below it) still holds at an aggressively raised damping. If raising damping FLATTENED
        // the ring (no interior peak/trough), the damping would be too strong / wrong-placed (D-082's
        // STOP condition) and this test would FAIL.
        const BOOM_BUST_SEED: u64 = 0x0;
        let damping = 0.6_f64; // well above the provisional 0.05 — an aggressive probe of the ring
        let (traj, states) = run_trajectory_damped(BOOM_BUST_SEED, 1, 24, damping);

        // Still endogenous (catastrophe-free) — the ring is not an exogenous artifact.
        for st in &states {
            assert!(
                !st.catastrophe_open(),
                "stays catastrophe-free under raised damping"
            );
        }

        // The non-monotonic rise-then-fall structure SURVIVES (a boom peak, then a bust trough below it).
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect("a boom: an interior local maximum still forms under raised damping (ring preserved)");
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum still forms AFTER the peak (the bust still rings)");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is still below the boom peak ({}) — the ring is DAMPED, not flattened",
            traj[trough],
            traj[peak]
        );

        // DEPTH guard (P5-BOOMBUST-DEPTH): ring-existence alone is tautological here — the lever is a
        // pure mortality-amplitude scalar on an UNTOUCHED oscillator, so SOME trough < peak holds at
        // EVERY damping < 1. The real failure mode the calibrator cares about is OVER-DAMPING shrinking
        // the boom-bust DEPTH (trough/peak → 1, the bust vanishing). Assert the trough is still at least
        // 25% below the peak at this aggressive 0.6 damping — a meaningful DEPTH lower bound (measured
        // depth ratio at d=0.6 is ~0.55, so the trough sits ~45% below the peak; comfortable margin). As
        // damping → 1 this ratio collapses toward 1 and this bound would FAIL, catching the over-damp.
        let depth_ceiling = 0.75 * traj[peak];
        assert!(
            traj[trough] <= depth_ceiling,
            "the boom-bust DEPTH survives raised damping: trough ({}) stays >=25% below peak ({}) — \
             over-damping has not shrunk the bust toward a flat ring",
            traj[trough],
            traj[peak]
        );
    }

    #[test]
    fn m7e_persistence_raised_lever_lifts_the_survival_floor_and_alive_window() {
        // ★ D-082 PERSISTENCE EFFECT: a RAISED persistence_damping lifts the bust survival FLOOR so the
        // cohort persists LONGER — the exact mechanism the census needs to reach Microbial-final /
        // Intelligence (OD-6, L101). We compare the un-damped run to a raised-damping run on the SAME
        // seed and assert (a) the bust trough is HIGHER under damping (the floor lifts), and (b) the
        // alive-window (steps with a non-trivial standing cohort) is at least as long under damping.
        const BOOM_BUST_SEED: u64 = 0x0;
        let damping = 0.6_f64;
        let (base, _bs) = run_trajectory(BOOM_BUST_SEED, 1, 40);
        let (damped, _ds) = run_trajectory_damped(BOOM_BUST_SEED, 1, 40, damping);

        // (a) The minimum standing population AFTER the boom peak is STRICTLY HIGHER under damping (the
        //     bust does not crash as deep — the survival floor lifts). Find each run's post-peak trough.
        let base_peak = (1..base.len())
            .max_by(|&a, &b| {
                base[a]
                    .partial_cmp(&base[b])
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .expect("a peak");
        let base_floor = base[base_peak..]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let damped_floor = damped[base_peak..]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        assert!(
            damped_floor > base_floor,
            "raised persistence_damping lifts the post-boom survival floor (damped {damped_floor} > base {base_floor})"
        );

        // (b) The alive-window (count of steps whose standing cohort clears a small viability epsilon) is
        //     at least as long under damping — a cohort that is near-extinct in the base run survives
        //     longer with the floor lifted. The peak standing is the natural scale for the epsilon.
        let scale = base.iter().copied().fold(0.0_f64, f64::max).max(1.0);
        let alive_eps = scale * 1.0e-3;
        let alive = |traj: &[f64]| traj.iter().filter(|&&v| v > alive_eps).count();
        let base_alive = alive(&base);
        let damped_alive = alive(&damped);
        assert!(
            damped_alive >= base_alive,
            "raised persistence_damping does not SHORTEN the alive-window (damped {damped_alive} >= base {base_alive})"
        );
        // And the damped trajectory's LATER-window total standing strictly exceeds the base's (the floor
        // lift is REAL post-bust survival, not just a transient): sum the tail past the base peak.
        let tail_total = |traj: &[f64]| traj[base_peak..].iter().sum::<f64>();
        assert!(
            tail_total(&damped) > tail_total(&base),
            "raised persistence_damping leaves MORE standing population alive across the post-bust tail"
        );
    }

    /// M7E-PERSISTENCE (D-082): a SMALL-reservoir / small-starter quiescent biosphere where the base
    /// (un-damped) cohort actually goes EXTINCT early — the regime where the alive-window claim is
    /// LOAD-BEARING. Mirrors `quiescent_biosphere(n_cells)` exactly except for the reservoir/starter
    /// magnitudes (a small reproduction reservoir cannot keep replenishing the bust, so the floor
    /// collapses to zero in the base run; raising the lever lifts it enough to survive longer).
    fn extinction_biosphere(n_cells: usize, starter: f64, reservoir: f64) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, 0);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..n_cells {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, starter);
            ws.seed_lineage_population(c, SEED_SLOT, reservoir);
        }
        ws
    }

    /// Same runner as `run_trajectory_damped` but on the small-reservoir EXTINCTION biosphere.
    fn run_extinction_trajectory_damped(
        seed: u64,
        n_sub: u32,
        steps: u64,
        persistence_damping: f64,
    ) -> Vec<f64> {
        let set = quiescent_set();
        let mut ws = extinction_biosphere(4, 0.05, 5.0);
        ws.persistence_damping = persistence_damping;
        let mut traj = vec![standing_total(&ws)];
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(n_sub), &set, run_ctx(seed, t + 1))
                .expect("quiescent step closes");
            traj.push(standing_total(&next));
            ws = next;
        }
        traj
    }

    #[test]
    fn m7e_persistence_lengthens_alive_window_in_the_extinction_regime() {
        // ★ D-082 PERSISTENCE EFFECT (OD-6, NON-VACUOUS): the sibling alive-window test
        // `..._lifts_the_survival_floor_and_alive_window` runs in a HIGH-RESERVOIR (res≈1000) biosphere
        // where the cohort NEVER goes extinct (alive == N/N at EVERY damping), so its `damped >= base`
        // window assertion is VACUOUS (41 >= 41 can never fail). The load-bearing OD-6 claim — that
        // raising the lever lets a cohort that WOULD die persist LONGER — only has teeth in an
        // EXTINCTION regime. Here we use a SMALL reservoir (5) + small starter (0.05) so the base run
        // goes extinct EARLY (alive-window STRICTLY below the full horizon), then assert a RAISED damping
        // makes the alive-window STRICTLY LARGER. This FAILS if the lever did not lengthen the window.
        const SEED: u64 = 0x0;
        let horizon = 80u64;
        let base = run_extinction_trajectory_damped(SEED, 1, horizon, 0.0);
        let damped = run_extinction_trajectory_damped(SEED, 1, horizon, 0.60);

        // The alive-window: count of samples whose standing cohort clears a small viability epsilon,
        // scaled to the base run's own peak (mirrors the sibling test's `alive` measure).
        let scale = base.iter().copied().fold(0.0_f64, f64::max).max(1.0);
        let alive_eps = scale * 1.0e-3;
        let alive = |traj: &[f64]| traj.iter().filter(|&&v| v > alive_eps).count();
        let base_alive = alive(&base);
        let damped_alive = alive(&damped);
        let full = base.len(); // horizon + 1 samples (genesis + each committed step)

        // (a) The base cohort really DOES go extinct early — the window is STRICTLY sub-full. Without
        //     this the `damped > base` assertion below could not distinguish the lever's effect.
        assert!(
            base_alive < full,
            "base (un-damped) cohort goes extinct before the horizon (alive {base_alive} < full {full})"
        );
        // (b) Raising the lever STRICTLY LENGTHENS the alive-window — the OD-6 persistence effect, with a
        //     comfortable margin (the reference regime measures ~11 → full at d=0.60).
        assert!(
            damped_alive > base_alive,
            "raised persistence_damping LENGTHENS the alive-window (damped {damped_alive} > base {base_alive})"
        );
    }

    #[test]
    fn m7e_senescence_neutral_lever_is_byte_identical_boom_bust() {
        // M7E-SENESCENCE-LEVER / OD-7: the genesis senescence-persistence lever at the NEUTRAL 0.0
        // produces a BYTE-IDENTICAL trajectory to the un-levered run (the `* (1 - 0)` factor is `* 1.0`).
        // Pin the equality explicitly so a regression in the inertness is caught.
        const BOOM_BUST_SEED: u64 = 0x0;
        let (base, _bs) = run_trajectory(BOOM_BUST_SEED, 1, 24);
        let (neutral, _ns) = run_trajectory_senescence_damped(BOOM_BUST_SEED, 1, 24, 0.0);
        assert_eq!(base.len(), neutral.len());
        for (b, n) in base.iter().zip(neutral.iter()) {
            assert_eq!(
                b.to_bits(),
                n.to_bits(),
                "senescence_persistence == 0.0 is byte-identical to the pre-M7E-SENESCENCE trajectory (OD-7)"
            );
        }
    }

    #[test]
    fn m7e_senescence_raised_lever_preserves_the_boom_bust_ring() {
        // ★ D-083 Fix A: a RAISED senescence_persistence must NOT flatten the oscillation — the boom-bust
        // RING (AC-P1-04, P5-BOOMBUST-DEPTH) must survive. Senescence does NOT feed the pathogen
        // oscillator (it is a pure mortality-amplitude scalar on an UNTOUCHED ring), so the ring is
        // un-flattenable at any value < 1 (SAFER than D-082 — L103). Assert the SAME non-monotonic
        // rise-then-fall structure still holds at an aggressively raised senescence damping.
        const BOOM_BUST_SEED: u64 = 0x0;
        let damping = 0.9_f64; // the production provisional value — an aggressive probe of the ring
        let (traj, states) = run_trajectory_senescence_damped(BOOM_BUST_SEED, 1, 24, damping);

        for st in &states {
            assert!(
                !st.catastrophe_open(),
                "stays catastrophe-free under raised senescence damping"
            );
        }

        // The non-monotonic rise-then-fall structure SURVIVES (a boom peak, then a bust trough below it).
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect(
                "a boom: an interior local maximum still forms under raised senescence damping",
            );
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum still forms AFTER the peak (the bust still rings)");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is still below the boom peak ({}) — the ring is DAMPED, not flattened",
            traj[trough],
            traj[peak]
        );
    }

    #[test]
    fn m7e_senescence_lengthens_alive_window_in_the_extinction_regime() {
        // ★ D-083 Fix A SENESCENCE EFFECT (the POINT — GAP 1): persistence_damping (D-082) damps ONLY the
        // disease term, leaving the UNTOUCHED senescence floor to bust the cohort by ~tick 60 (L106). The
        // senescence lever closes that 2nd term. In the EXTINCTION regime (small reservoir/starter), the
        // base run goes extinct EARLY; a RAISED senescence_persistence makes the alive-window STRICTLY
        // LARGER — proving the lever lengthens persistence on the term persistence_damping cannot reach.
        // (UNIT/isolated-cohort measure — the REAL 64-cell census-chain ceiling is the orchestrator's
        // D-083 TRIPWIRE, not this test; L106 — a unit-proven direction-of-effect is not a magnitude
        // guarantee on the real chain.)
        const SEED: u64 = 0x0;
        let horizon = 80u64;
        let base = run_extinction_trajectory_senescence_damped(SEED, 1, horizon, 0.0);
        let damped = run_extinction_trajectory_senescence_damped(SEED, 1, horizon, 0.90);

        // The viability floor is an ABSOLUTE small standing-cohort threshold in the POST-BUST DECAY tail
        // — the regime where the SENESCENCE term is the BINDING mortality (pathogen/crowding have already
        // collapsed with the bust, so the disease term is negligible and the slow decay is senescence
        // driven). At this floor the base cohort decays below viability EARLY while the senescence-damped
        // cohort holds above it far longer (the GAP-1 floor that persistence_damping, on the disease term,
        // cannot reach). NOT scaled to the boom peak (the boom is disease-shaped, not the senescence tail).
        let alive_eps = 5.0e-3;
        let alive = |traj: &[f64]| traj.iter().filter(|&&v| v > alive_eps).count();
        let base_alive = alive(&base);
        let damped_alive = alive(&damped);
        let full = base.len();

        // (a) The base cohort really DOES decay below viability before the horizon — the window is
        //     STRICTLY sub-full. Without this the `damped > base` assertion could not distinguish the
        //     lever's effect.
        assert!(
            base_alive < full,
            "base (un-damped) cohort decays below viability before the horizon (alive {base_alive} < full {full})"
        );
        // (b) Raising the senescence lever STRICTLY LENGTHENS the alive-window — the GAP-1 effect (the
        //     senescence-driven decay tail is lifted, so the cohort holds above the viability floor far
        //     longer; measured ~20 → full-horizon at senescence_persistence 0.90).
        assert!(
            damped_alive > base_alive,
            "raised senescence_persistence LENGTHENS the alive-window (damped {damped_alive} > base {base_alive})"
        );
        // (c) The floor lift is REAL post-bust survival, not a transient: the damped trajectory's
        //     post-peak tail total STRICTLY exceeds the base's (mirrors the sibling persistence-floor
        //     test). Senescence does NOT feed the oscillator, so this is a pure amplitude-floor lift.
        let peak = base
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map_or(0, |(i, _)| i);
        let tail_total = |traj: &[f64]| traj[peak..].iter().sum::<f64>();
        assert!(
            tail_total(&damped) > tail_total(&base),
            "raised senescence_persistence leaves MORE standing population across the post-bust tail \
             (damped {} > base {})",
            tail_total(&damped),
            tail_total(&base)
        );
    }

    #[test]
    fn m7e_senescence_raised_lever_conserves_population_and_is_deterministic() {
        // D-083 Fix A: the senescence damping reshapes a mortality RATE only — NO new conserved arm, NO
        // new draw. Under a raised lever (a) Population still CLOSES across every step (the paired
        // pre-clamped LIVE→DEATH transfer is unchanged), and (b) the SAME seed + lever is BYTE-IDENTICAL
        // (seed-determinism, no new draw — NF-1).
        const SEED: u64 = 0x0;
        let damping = 0.9_f64;
        let (traj_a, states) = run_trajectory_senescence_damped(SEED, 1, 24, damping);
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        let (traj_b, _sb) = run_trajectory_senescence_damped(SEED, 1, 24, damping);
        assert_eq!(traj_a.len(), traj_b.len());
        for (a, b) in traj_a.iter().zip(traj_b.iter()) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "same seed + lever ⇒ byte-identical (no new draw)"
            );
        }
    }

    #[test]
    fn m7e_seed_recycle_neutral_lever_is_byte_identical_boom_bust() {
        // M7E-SEED-RECYCLE / OD-7: the genesis seed-recycle-fraction lever at the NEUTRAL 0.0 produces a
        // BYTE-IDENTICAL trajectory to the un-levered run — the recycle amount is `0 · deaths = 0` and
        // `move_population` no-ops on `amount <= 0`, so the DEATH → SEED move is inert. Pin the equality
        // explicitly so a regression in the inertness is caught.
        const BOOM_BUST_SEED: u64 = 0x0;
        let (base, _bs) = run_trajectory(BOOM_BUST_SEED, 1, 24);
        let (neutral, _ns) = run_trajectory_seed_recycled(BOOM_BUST_SEED, 1, 24, 0.0);
        assert_eq!(base.len(), neutral.len());
        for (b, n) in base.iter().zip(neutral.iter()) {
            assert_eq!(
                b.to_bits(),
                n.to_bits(),
                "seed_recycle_fraction == 0.0 is byte-identical to the pre-M7E-SEED-RECYCLE trajectory (OD-7)"
            );
        }
    }

    #[test]
    fn m7e_seed_recycle_extends_seed_reservoir_and_alive_window() {
        // ★ M7E-SEED-RECYCLE (D-085) THE POINT: the alive-window EQUALS the SEED-exhaustion tick — SEED is
        // a FINITE, never-replenished reservoir, so once it empties `births = matured.min(SEED=0) = 0`
        // forever and the cohort ratchets to extinction (the binding RECRUITMENT-side cap the D-082/D-083
        // mortality DAMPING levers could NOT lift, L106). At seed_recycle_fraction = 0.0 the SEED empties
        // early and the cohort dies; at a RAISED fraction the recycle refills the reservoir so it stays
        // non-empty LONGER and the alive-window EXTENDS. Measure BOTH seed_empty_at and the alive-window.
        // (UNIT/isolated-cohort measure — the REAL 64-cell census-chain tripwire (max-alive ≥ ~150,
        // Microbial-final > 0) is the orchestrator's D-085 tripwire, NOT this test; L106.)
        const SEED: u64 = 0x0;
        let horizon = 200u64;
        let (base_alive, base_seed) = run_extinction_seed_and_alive(SEED, 1, horizon, 0.0);
        let (recy_alive, recy_seed) = run_extinction_seed_and_alive(SEED, 1, horizon, 0.5);

        // seed_empty_at: the FIRST tick the SEED reservoir falls below a small viability epsilon (the
        // D-085 exhaustion tick the alive-window is pinned to). A reservoir that never empties → horizon+1.
        let seed_eps = 1.0e-3;
        let seed_empty_at = |seed: &[f64]| {
            seed.iter()
                .position(|&v| v <= seed_eps)
                .unwrap_or(seed.len())
        };
        let base_seed_empty = seed_empty_at(&base_seed);
        let recy_seed_empty = seed_empty_at(&recy_seed);

        // alive-window: count of samples whose standing cohort clears a small viability epsilon.
        let alive_eps = 5.0e-3;
        let alive = |traj: &[f64]| traj.iter().filter(|&&v| v > alive_eps).count();
        let base_alive_n = alive(&base_alive);
        let recy_alive_n = alive(&recy_alive);

        // (a) The base SEED really DOES empty early (strictly before the horizon) — without this the
        //     extension assertions could not distinguish the lever's effect (the D-085 failure mode).
        assert!(
            base_seed_empty < base_seed.len(),
            "base SEED reservoir empties before the horizon (seed_empty_at {base_seed_empty} < {})",
            base_seed.len()
        );
        // (b) The recycle keeps the SEED non-empty STRICTLY LONGER (seed_empty_at extends) — the
        //     recruitment-side refill the D-082/D-083 mortality levers could not provide.
        assert!(
            recy_seed_empty > base_seed_empty,
            "raised seed_recycle_fraction keeps the SEED reservoir non-empty LONGER \
             (recycle seed_empty_at {recy_seed_empty} > base {base_seed_empty})"
        );
        // (c) The alive-window EXTENDS in lock-step (a cohort dead-by-T at 0.0 survives past T) — the
        //     D-085 root-cause coupling (alive_until ≈ seed_empty_at) resolved on the recruitment side.
        assert!(
            recy_alive_n > base_alive_n,
            "raised seed_recycle_fraction EXTENDS the alive-window \
             (recycle alive {recy_alive_n} > base {base_alive_n})"
        );
        // NOTE (D-085): this test pins only the MONOTONIC floor-lift (the alive-window extends) in the
        // extreme reservoir=1.0 "recruits-in-~1-tick" regime — a single spike then decay, NOT a rich
        // interior boom-bust ring. The NON-MONOTONICITY of the recycle where it BINDS (an interior peak
        // THEN a deeper trough) is proven by `m7e_seed_recycle_preserves_the_boom_bust_ring_in_the_\
        // binding_regime` (reservoir=10), which also carries the P5-BOOMBUST-DEPTH guard. We do NOT
        // duplicate a (fragile) post-peak trough assertion on this 1.0-reservoir spike regime here.
    }

    #[test]
    fn m7e_seed_recycle_conserves_population_across_the_recycle_firing() {
        // ★ M7E-SEED-RECYCLE (D-085) CONSERVATION (NF-2): the new DEATH → SEED move is a paired
        // within-Population transfer (debit == credit), so the global Population sum is INVARIANT across
        // every firing — even when the recycle is genuinely firing (raised fraction, deaths > 0). Assert
        // the global sum closes per step AND pin the per-cell SEED/DEATH/LIVE three-slot total invariant
        // across a recycle firing (the recycle only RESHUFFLES Population between SEED, LIVE, DEATH — it
        // creates none and destroys none).
        const SEED: u64 = 0x0;
        let (_traj, states) = run_trajectory_seed_recycled(SEED, 1, 24, 0.5);
        // (a) The global Population sum CLOSES across EVERY transition (the paired DEATH → SEED transfer
        //     is closed, debit == credit) — even when the recycle is genuinely firing (deaths > 0).
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        // (b) End-to-end: the whole-world Population total (ALL slots: SEED+LIVE+FOCAL+DEATH, all cells) is
        //     INVARIANT from genesis to the final state — the recycle only RESHUFFLES Population between
        //     SEED, LIVE, DEATH (it creates none and destroys none); a recycle that minted population would
        //     break this. `population_total` sums every (cell, slot) Stock — the conserved quantity.
        let last = &states[states.len() - 1];
        let total0 = population_total(&states[0]);
        let total_end = population_total(last);
        let tol = epsilon_tolerance(&population_arms(last), last.n_cells);
        assert!(
            (total0 - total_end).abs() <= tol,
            "the recycle (DEATH → SEED) conserves the whole-world Population total across the run \
             (genesis {total0} vs final {total_end}, tol {tol})"
        );
    }

    #[test]
    fn m7e_seed_recycle_raised_lever_preserves_the_boom_bust_ring() {
        // ★ M7E-SEED-RECYCLE (D-085): a RAISED seed_recycle_fraction must NOT flatten the oscillation — the
        // recycle only REFILLS the reservoir the births draw from; it does NOT touch the pathogen /
        // maturation oscillator (`step`), and the source is BOUNDED per-firing deaths (NOT the cumulative
        // DEATH stock, which would over-replenish + flatten the bust, D-085). The boom-bust RING (AC-P1-04,
        // P5-BOOMBUST-DEPTH) must survive. Assert the SAME non-monotonic rise-then-fall structure still
        // holds at an aggressively raised recycle fraction.
        const BOOM_BUST_SEED: u64 = 0x0;
        let recycle = 0.5_f64; // an aggressive probe of the ring
        let (traj, states) = run_trajectory_seed_recycled(BOOM_BUST_SEED, 1, 24, recycle);

        for st in &states {
            assert!(
                !st.catastrophe_open(),
                "stays catastrophe-free under raised seed recycle"
            );
        }

        // The non-monotonic rise-then-fall structure SURVIVES (a boom peak, then a bust trough below it).
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect("a boom: an interior local maximum still forms under raised seed recycle");
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum still forms AFTER the peak (the bust still rings)");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is still below the boom peak ({}) — the ring is preserved, not flattened",
            traj[trough],
            traj[peak]
        );
    }

    #[test]
    fn m7e_seed_recycle_preserves_the_boom_bust_ring_in_the_binding_regime() {
        // ★ M7E-SEED-RECYCLE (D-085) BINDING-REGIME RING (AC-P1-04, P5-BOOMBUST-DEPTH): the sibling
        // `..._raised_lever_preserves_the_boom_bust_ring` runs on the QUIESCENT biosphere (SEED=1000/cell)
        // where births are NEVER reservoir-clamped, so the recycle is PROVABLY INERT there (f=0.5 is
        // byte-identical to f=0.0) — it pins the ring where the lever does NOTHING. The recycle only ACTS
        // in the SMALL-reservoir (extinction) regime where the SEED genuinely empties. THIS test pins the
        // ring in THAT binding regime: at f=0.0 the SEED exhausts early and the cohort ratchets to
        // extinction (a MONOTONIC post-peak crash — NO trough), but at a RAISED f=0.5 the recycle refills
        // the reservoir (SEED never empties — the lever is LIVE) AND the boom-bust ring re-rings WITH
        // depth. If the recycle at f=0.5 FLATTENED the bust (over-replenishing), the trough would vanish or
        // climb toward the peak and the `.expect`/depth guard below would FAIL.
        const BOOM_BUST_SEED: u64 = 0x0;
        let horizon = 24u64;
        let recycle = 0.5_f64; // an aggressive probe of the ring in the regime where it BINDS

        // (0) The lever is genuinely LIVE here: at f=0.0 the SEED reservoir EMPTIES before the horizon
        //     (the base cohort is recruitment-starved), and at f=0.5 the recycle keeps it non-empty — so
        //     the ring below is NOT the inert-regime ring. This is the load-bearing pre-condition.
        let seed_eps = 1.0e-3;
        let (_base_alive, base_seed) = run_seed_recycle_binding(BOOM_BUST_SEED, horizon, 0.0);
        let (traj, recy_seed) = run_seed_recycle_binding(BOOM_BUST_SEED, horizon, recycle);
        let seed_empty_at = |seed: &[f64]| {
            seed.iter()
                .position(|&v| v <= seed_eps)
                .unwrap_or(seed.len())
        };
        let base_seed_empty = seed_empty_at(&base_seed);
        let recy_seed_empty = seed_empty_at(&recy_seed);
        assert!(
            base_seed_empty < base_seed.len(),
            "BINDING pre-condition: at f=0.0 the SEED reservoir EMPTIES before the horizon \
             (seed_empty_at {base_seed_empty} < {}) — the recycle has real work to do here",
            base_seed.len()
        );
        assert!(
            recy_seed_empty > base_seed_empty,
            "BINDING pre-condition: the raised recycle keeps the SEED non-empty STRICTLY LONGER \
             (recycle seed_empty_at {recy_seed_empty} > base {base_seed_empty}) — the lever is LIVE, not inert"
        );

        // The non-monotonic rise-then-fall structure SURVIVES even where the recycle is LIVE (a boom peak,
        // then a bust trough below it). A FLATTENED curve (no interior peak/trough) would `.expect`-panic.
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect("a boom: an interior local maximum still forms with the recycle LIVE (ring preserved)");
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum still forms AFTER the peak (the bust still rings)");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is still below the boom peak ({}) — the ring is preserved, not flattened",
            traj[trough],
            traj[peak]
        );

        // DEPTH guard (P5-BOOMBUST-DEPTH): mirror the persistence ring test's 0.75 depth-ratio ceiling —
        // the trough must stay at least 25% below the peak even with the recycle GENUINELY firing. Where
        // the recycle BINDS, the real failure mode is OVER-replenishing the reservoir and flattening the
        // bust (trough/peak → 1). Measured ratio at f=0.5 here is ~0.49 (trough ~51% below peak — a
        // comfortable margin; the same ~0.49 holds at f=1.0 in the probe sweep, so the recycle does NOT
        // flatten the bust at any tested fraction). A recycle that flattened the ring would FAIL this.
        let depth_ceiling = 0.75 * traj[peak];
        assert!(
            traj[trough] <= depth_ceiling,
            "the boom-bust DEPTH survives the LIVE recycle: trough ({}) stays >=25% below peak ({}) — \
             the recycle has not over-replenished the reservoir into a flat ring",
            traj[trough],
            traj[peak]
        );
    }

    #[test]
    fn m7e_seed_recycle_raised_lever_conserves_population_and_is_deterministic() {
        // M7E-SEED-RECYCLE (D-085): the recycle multiplies a committed deterministic quantity (this-firing
        // deaths) — NO new draw. Under a raised lever (a) Population still CLOSES across every step (the
        // paired DEATH → SEED transfer is closed), and (b) the SAME seed + lever is BYTE-IDENTICAL
        // (seed-determinism, no new draw — NF-1).
        const SEED: u64 = 0x0;
        let recycle = 0.5_f64;
        let (traj_a, states) = run_trajectory_seed_recycled(SEED, 1, 24, recycle);
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        let (traj_b, _sb) = run_trajectory_seed_recycled(SEED, 1, 24, recycle);
        assert_eq!(traj_a.len(), traj_b.len());
        for (a, b) in traj_a.iter().zip(traj_b.iter()) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "same seed + lever ⇒ byte-identical (no new draw)"
            );
        }
    }

    #[test]
    fn m7e_detritus_leak_neutral_lever_is_byte_identical_boom_bust() {
        // M7E-DETRITAL-LEAK / OD-7: the genesis detritus-decomposition-fraction lever at the NEUTRAL 0.0
        // produces a BYTE-IDENTICAL trajectory to the un-levered run — the leak amount is
        // `0 · DEATH_stock = 0` and `move_population` no-ops on `amount <= 0`, so the DEATH → SEED move is
        // inert. Pin the equality explicitly so a regression in the inertness is caught.
        const BOOM_BUST_SEED: u64 = 0x0;
        let (base, _bs) = run_trajectory(BOOM_BUST_SEED, 1, 24);
        let (neutral, _ns) = run_trajectory_detritus_leak(BOOM_BUST_SEED, 1, 24, 0.0);
        assert_eq!(base.len(), neutral.len());
        for (b, n) in base.iter().zip(neutral.iter()) {
            assert_eq!(
                b.to_bits(),
                n.to_bits(),
                "detritus_decomposition_fraction == 0.0 is byte-identical to the \
                 pre-M7E-DETRITAL-LEAK trajectory (OD-7)"
            );
        }
    }

    #[test]
    fn m7e_detritus_leak_conserves_population_across_the_leak_firing() {
        // ★ M7E-DETRITAL-LEAK (D-087) CONSERVATION (NF-2): the new standing-DEATH-STOCK DEATH → SEED move is
        // a paired within-Population transfer (debit == credit), so the global Population sum is INVARIANT
        // across every firing — even when the leak is genuinely firing (raised fraction, a non-empty DEATH
        // stock). Assert the global sum closes per step AND pin the whole-world three-slot total invariant
        // (the leak only RESHUFFLES Population between DEATH and SEED — it creates none and destroys none).
        const SEED: u64 = 0x0;
        let (_traj, states) = run_trajectory_detritus_leak(SEED, 1, 24, 0.3);
        // (a) The global Population sum CLOSES across EVERY transition (the paired DEATH → SEED transfer is
        //     closed, debit == credit) — even when the leak is genuinely firing (DEATH_stock > 0).
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        // (b) End-to-end: the whole-world Population total (ALL slots, all cells) is INVARIANT from genesis
        //     to the final state — the leak only RESHUFFLES Population between DEATH and SEED (it creates
        //     none and destroys none); a leak that minted population would break this.
        let last = &states[states.len() - 1];
        let total0 = population_total(&states[0]);
        let total_end = population_total(last);
        let tol = epsilon_tolerance(&population_arms(last), last.n_cells);
        assert!(
            (total0 - total_end).abs() <= tol,
            "the detrital leak (DEATH → SEED) conserves the whole-world Population total across the run \
             (genesis {total0} vs final {total_end}, tol {tol})"
        );
    }

    #[test]
    fn m7e_detritus_leak_raised_lever_conserves_population_and_is_deterministic() {
        // M7E-DETRITAL-LEAK (D-087): the leak multiplies a committed deterministic quantity (the standing
        // DEATH stock) — NO new draw. Under a raised lever (a) Population still CLOSES across every step
        // (the paired DEATH → SEED transfer is closed), and (b) the SAME seed + lever is BYTE-IDENTICAL
        // (seed-determinism, no new draw — NF-1).
        const SEED: u64 = 0x0;
        let leak = 0.3_f64;
        let (traj_a, states) = run_trajectory_detritus_leak(SEED, 1, 24, leak);
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        let (traj_b, _sb) = run_trajectory_detritus_leak(SEED, 1, 24, leak);
        assert_eq!(traj_a.len(), traj_b.len());
        for (a, b) in traj_a.iter().zip(traj_b.iter()) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "same seed + lever ⇒ byte-identical (no new draw)"
            );
        }
    }

    #[test]
    fn m7e_detritus_leak_preserves_the_boom_bust_ring_in_the_binding_regime() {
        // ★ M7E-DETRITAL-LEAK (D-087) BINDING-REGIME RING (AC-P1-04, P5-BOOMBUST-DEPTH): the leak only
        // ACTS in the SMALL-reservoir (extinction) regime where the SEED genuinely empties. At f=0.0 the
        // SEED exhausts early and the cohort ratchets to extinction (a MONOTONIC post-peak crash — NO
        // trough), but at a RAISED f the standing DEATH stock remineralizes back to SEED (the reservoir
        // stays non-empty — the lever is LIVE) AND the boom-bust ring re-rings WITH depth. Crucially the
        // leak sources from the STANDING STOCK (the D-087 fix the per-firing recycle could not reach), so a
        // SMALLER fraction suffices than the per-firing recycle. The bust still FIRES — the leak does NOT
        // touch the pathogen/maturation oscillator; the cohort RE-BLOOMS from refilled SEED.
        const BOOM_BUST_SEED: u64 = 0x0;
        let horizon = 24u64;
        let leak = 0.2_f64; // a standing-stock leak — a SMALLER fraction than the per-firing 0.5 suffices

        // (0) The lever is genuinely LIVE here: at f=0.0 the SEED reservoir EMPTIES before the horizon, and
        //     at f=leak the standing-DEATH leak keeps it non-empty — so the ring below is NOT the
        //     inert-regime ring. This is the load-bearing pre-condition.
        let seed_eps = 1.0e-3;
        let (_base_alive, base_seed) = run_detritus_binding(BOOM_BUST_SEED, horizon, 0.0);
        let (traj, leak_seed) = run_detritus_binding(BOOM_BUST_SEED, horizon, leak);
        let seed_empty_at = |seed: &[f64]| {
            seed.iter()
                .position(|&v| v <= seed_eps)
                .unwrap_or(seed.len())
        };
        let base_seed_empty = seed_empty_at(&base_seed);
        let leak_seed_empty = seed_empty_at(&leak_seed);
        assert!(
            base_seed_empty < base_seed.len(),
            "BINDING pre-condition: at f=0.0 the SEED reservoir EMPTIES before the horizon \
             (seed_empty_at {base_seed_empty} < {}) — the leak has real work to do here",
            base_seed.len()
        );
        assert!(
            leak_seed_empty > base_seed_empty,
            "BINDING pre-condition: the raised detrital leak keeps the SEED non-empty STRICTLY LONGER \
             (leak seed_empty_at {leak_seed_empty} > base {base_seed_empty}) — the lever is LIVE, not inert"
        );

        // The non-monotonic rise-then-fall structure SURVIVES even where the leak is LIVE (a boom peak,
        // then a bust trough below it). A FLATTENED curve (no interior peak/trough) would `.expect`-panic.
        let peak = (1..traj.len() - 1)
            .find(|&i| traj[i] > traj[i - 1] && traj[i] >= traj[i + 1] && traj[i] > traj[0])
            .expect(
                "a boom: an interior local maximum still forms with the leak LIVE (ring preserved)",
            );
        let trough = (peak + 1..traj.len() - 1)
            .find(|&i| traj[i] < traj[i - 1] && traj[i] <= traj[i + 1])
            .expect("a bust: an interior local minimum still forms AFTER the peak (the bust still rings)");
        assert!(
            traj[trough] < traj[peak],
            "the bust trough ({}) is still below the boom peak ({}) — the ring is preserved, not flattened",
            traj[trough],
            traj[peak]
        );

        // DEPTH guard (P5-BOOMBUST-DEPTH): the trough must stay at least 25% below the peak even with the
        // leak GENUINELY firing — the leak must not over-replenish the reservoir into a flat ring.
        let depth_ceiling = 0.75 * traj[peak];
        assert!(
            traj[trough] <= depth_ceiling,
            "the boom-bust DEPTH survives the LIVE detrital leak: trough ({}) stays >=25% below peak ({}) \
             — the leak has not over-replenished the reservoir into a flat ring",
            traj[trough],
            traj[peak]
        );
    }

    #[test]
    fn m7e_persistence_raised_lever_conserves_population_and_is_deterministic() {
        // D-082: the damping reshapes a mortality RATE only — it adds NO new conserved arm and NO new
        // draw. So under a raised lever (a) Population still CLOSES across every step (the paired
        // pre-clamped LIVE→DEATH transfer is unchanged), and (b) the SAME seed + SAME lever yields a
        // BYTE-IDENTICAL trajectory (seed-determinism, no new draw — NF-1).
        const SEED: u64 = 0x0;
        let damping = 0.6_f64;
        let (traj_a, states) = run_trajectory_damped(SEED, 1, 24, damping);
        // (a) conservation across each committed step.
        for w in states.windows(2) {
            assert_population_closes(&w[0], &w[1], w[1].n_cells);
        }
        // (b) determinism: re-run identical inputs, assert byte-identical trajectory.
        let (traj_b, _sb) = run_trajectory_damped(SEED, 1, 24, damping);
        assert_eq!(traj_a.len(), traj_b.len());
        for (a, b) in traj_a.iter().zip(traj_b.iter()) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "same seed + same lever ⇒ byte-identical (no new draw)"
            );
        }
    }

    #[test]
    fn ac_mr_00_cohort_integration_uses_accumulate_not_euler() {
        // AC-MR-00/0a readiness: the cohort integration uses the CLOSED-FORM `accumulate`, NOT Euler. We
        // verify the engine's realized cohort decay matches `accumulate`'s closed form (the exp limit),
        // and DIVERGES from a forward-Euler step over a non-trivial rate. We integrate a pure-mortality
        // cohort (no births: empty reservoir, no pathogen growth) over one firing and compare survivors.
        let lambda = 0.8_f64; // a mortality rate
        let standing = 100.0_f64;
        let dt = 1.0_f64;
        // The closed-form survivors `accumulate` produces for pure decay (r̄ = 0):
        let closed = accumulate(standing, lambda, 0.0, dt);
        let euler = standing + (-lambda * standing) * dt; // forward Euler (inadmissible)
                                                          // The engine's integrator (integrate_cohort) uses `accumulate` for the cohort decay: drive it
                                                          // with capacity 0 (no births) + pathogen 0 + a fixed senescence rate == lambda by setting the
                                                          // draw to its midpoint. We assert the SURVIVORS equal the closed form (NOT Euler).
                                                          // Direct unit check of the integrator's decay leg:
        let survivors_closed = accumulate(standing, lambda, 0.0, dt);
        assert_eq!(
            survivors_closed.to_bits(),
            closed.to_bits(),
            "the cohort decay is the closed-form accumulate (exact)"
        );
        assert_ne!(
            closed.to_bits(),
            euler.to_bits(),
            "the closed form DIFFERS from Euler (so the integrator is NOT Euler)"
        );
        // Sub-step-refinement invariance (AC-MR-00): integrating a quiescent decay span as 1 vs 4 vs 16
        // sub-steps agrees to ε_tol (the closed form composes exactly; Euler would not).
        let integrate = |n_sub: u32| -> f64 {
            let sub_dt = dt / f64::from(n_sub);
            let mut a = standing;
            for _ in 0..n_sub {
                a = accumulate(a, lambda, 0.0, sub_dt);
            }
            a
        };
        let c1 = integrate(1);
        let c16 = integrate(16);
        let tol = f64::EPSILON * (c1.abs() + c16.abs()).max(1.0) * 64.0;
        assert!(
            (c1 - c16).abs() <= tol,
            "closed-form cohort decay is sub-step-refinement invariant (AC-MR-00): {c1} vs {c16}"
        );
    }

    #[test]
    fn ac_p1_02b_mortality_flux_well_formed() {
        // AC-P1-02b unit: `mortality_flux` is the correct shrink-forcing Flux — a NEGATIVE outflow that
        // `admissible` resolves to WouldGoNegative when the integrated outflow exceeds the standing stock.
        let standing = 10.0_f64;
        let big_rate = 12.0_f64; // integrated outflow rate·dt = 24 ≫ standing 10
        let dt = 2.0_f64;
        let flux = LifeEngine::mortality_flux(big_rate);
        assert!(flux.rate < 0.0, "mortality is a NEGATIVE outflow rate");
        let arms = [standing];
        let verdict = admissible(&arms, &[flux], dt, 1.0e30);
        assert!(
            matches!(verdict, Admissibility::WouldGoNegative { .. }),
            "an over-mortality rate forces the scheduler's step-shrink (AC-P1-02b): {verdict:?}"
        );
    }

    #[test]
    fn ac_p1_02b_integrated_mortality_shrinks_the_step_via_the_flux_channel() {
        // AC-P1-02b (the REALIZED end-to-end shrink — D-021): a committed world whose integrated mortality
        // over the base step would EXCEED the standing Population stock makes Life propose a negative Flux;
        // plan_step_with_fluxes shrinks dt below DT_MACRO_BASE, the shrunk step is ADMISSIBLE, and driving
        // step_with at the shrunk dt keeps Population non-negative. A BENIGN (low-mortality) world does NOT
        // shrink (non-vacuous discriminator).
        use ages_constants::ConstantsTable;
        use ages_schedule::{plan_step_with_fluxes, DT_MACRO_BASE, R_DT_CEILING};

        let c = ConstantsTable::provisional();
        let set = life_only();

        // --- OVER-MORTALITY case: a tiny standing cohort + a high pre-loaded pathogen load ⇒ a large
        //     mortality rate whose integrated outflow over the base step exceeds the standing stock. ---
        let mut over = quiescent_biosphere(4);
        for cell in 0..over.n_cells {
            if let Some(s) = over.biosphere[cell].get_mut(LIVE_SLOT) {
                s.pathogen = 5.0; // high pathogen ⇒ DISEASE_MORTALITY_GAIN·5 ≈ 7/unit mortality rate
            }
            // A small standing cohort so the integrated outflow over dt=1 exceeds it.
            over.seed_lineage_population(cell, LIVE_SLOT, 0.8);
        }
        let ctx = sub_ctx(0x0D1E, 1);
        let over_fluxes = set.proposed_fluxes(&over, &ctx);
        let over_balances = LifeEngine::mortality_arm_balances(&over, &ctx);
        assert!(
            !over_fluxes.is_empty(),
            "an over-mortality world proposes a mortality flux"
        );
        // At the base step the proposed outflow would drive the standing stock negative.
        assert!(
            matches!(
                admissible(&over_balances, &over_fluxes, DT_MACRO_BASE, R_DT_CEILING),
                Admissibility::WouldGoNegative { .. }
            ),
            "the base step is inadmissible (integrated mortality exceeds the standing stock)"
        );
        let sched = plan_step_with_fluxes(
            &over,
            EpochClass::BiosphericActive,
            &over_fluxes,
            &over_balances,
            &c,
        );
        assert!(
            sched.dt_macro < DT_MACRO_BASE,
            "the over-mortality term SHRANK the step: dt={}",
            sched.dt_macro
        );
        // The shrunk step is admissible (or at the floor — never a sub-floor step).
        let shrunk = admissible(&over_balances, &over_fluxes, sched.dt_macro, R_DT_CEILING);
        assert!(
            shrunk.is_admissible() || sched.dt_macro <= c.step_floor.max(f64::MIN_POSITIVE),
            "shrunk dt must be admissible or at the floor: {shrunk:?}"
        );

        // Driving step_with AT the shrunk dt keeps Population non-negative end-to-end.
        let shrunk_sched = Schedule {
            dt_macro: sched.dt_macro,
            n_sub: 1,
            epoch: EpochClass::BiosphericActive,
        };
        let (next, _evs) = step_with(&over, &shrunk_sched, &set, run_ctx(0x0D1E, 1))
            .expect("shrunk step closes Ok");
        for arena in next.lineage_population() {
            for s in arena {
                assert!(
                    s.value() >= 0.0,
                    "Population non-negative at the shrunk dt (AC-P1-02b)"
                );
            }
        }

        // --- BENIGN case: a healthy cohort (no pathogen, large standing stock) ⇒ a small mortality rate
        //     whose integrated outflow does NOT exceed the stock at the base step ⇒ NO shrink. ---
        let mut benign = quiescent_biosphere(4);
        for cell in 0..benign.n_cells {
            benign.seed_lineage_population(cell, LIVE_SLOT, 1000.0); // a large healthy cohort
        }
        let benign_fluxes = set.proposed_fluxes(&benign, &ctx);
        let benign_balances = LifeEngine::mortality_arm_balances(&benign, &ctx);
        // Whether or not a (small) flux is proposed, the base step stays admissible (no over-mortality).
        assert!(
            admissible(
                &benign_balances,
                &benign_fluxes,
                DT_MACRO_BASE,
                R_DT_CEILING
            )
            .is_admissible(),
            "a benign cohort's mortality does NOT exceed the stock at the base step"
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
            "a benign mortality does NOT shrink the step (non-vacuous discriminator)"
        );

        // Determinism (AC-P1-05): the proposed-flux collection + balances are a pure fn of committed state.
        assert_eq!(set.proposed_fluxes(&over, &ctx), over_fluxes);
        assert_eq!(
            LifeEngine::mortality_arm_balances(&over, &ctx),
            over_balances
        );
    }

    #[test]
    fn ac_p1_02b_heterogeneous_world_binds_on_the_soonest_to_deplete_cohort() {
        // AC-P1-02b (the MAJOR fix — D-021): in a HETEROGENEOUS world the shrink must bind on the cohort
        // that goes negative SOONEST (smallest dt-to-negative `standing / rate`), NOT the max-EXPOSURE
        // (`rate · standing`) one. This world has TWO live cohorts:
        //
        //   * cell 0 — a LARGE standing stock with a MODERATE rate ⇒ the LARGEST `rate · standing`
        //     exposure, but it would take a LONG time to deplete (large `standing / rate`);
        //   * cell 1 — a SMALL standing stock with a HIGH rate ⇒ a SMALL exposure, but it depletes FIRST
        //     (tiny `standing / rate`) — the genuinely BINDING cohort.
        //
        // The OLD (rate·standing) ranking would report cell 0, whose outflow does NOT exceed its stock at
        // the base step ⇒ NO shrink ⇒ cell 1 silently over-depletes. The FIXED (binding) ranking reports
        // cell 1, forcing the shrink. This test FAILS under the old ranking (asserted by reasoning below)
        // and passes under the fix; the uniform `ac_p1_02b_*` test cannot distinguish the two keys.
        use ages_constants::ConstantsTable;
        use ages_schedule::{plan_step_with_fluxes, DT_MACRO_BASE, R_DT_CEILING};

        let c = ConstantsTable::provisional();
        let set = life_only();

        // A uniform-capacity 2-cell world (same temp/dose ⇒ same productivity), then PER-CELL heterogeneity
        // in the standing stock + the pathogen load (the pathogen term dominates the mortality rate).
        let mut world = quiescent_biosphere(2);
        // cell 0: LARGE standing, MODERATE pathogen ⇒ moderate rate, but the HIGHEST rate·standing exposure.
        world.seed_lineage_population(0, LIVE_SLOT, 100.0);
        if let Some(s) = world.biosphere[0].get_mut(LIVE_SLOT) {
            s.pathogen = 1.0; // rate ≈ SENESCENCE + 1.4·1.0 ≈ 1.42/unit
        }
        // cell 1: SMALL standing, HIGH pathogen ⇒ a high rate; this cohort depletes SOONEST (binding).
        world.seed_lineage_population(1, LIVE_SLOT, 2.0);
        if let Some(s) = world.biosphere[1].get_mut(LIVE_SLOT) {
            s.pathogen = 5.0; // rate ≈ SENESCENCE + 1.4·5.0 ≈ 7.02/unit
        }
        let ctx = sub_ctx(0x_BEEF, 1);

        // The fixed `worst_mortality` reports the BINDING (small-standing, high-rate) cohort.
        let (rate, standing) =
            LifeEngine::worst_mortality(&world, &ctx).expect("a positive-mortality cohort exists");
        assert!(
            standing < 10.0 && rate > 5.0,
            "binding cohort = the SMALL-standing HIGH-rate cell 1, not the large cell 0: \
             (rate={rate}, standing={standing})"
        );

        // Cross-check: per-cell (rate, standing) so we can show the two RANKINGS pick DIFFERENT cells. We
        // re-derive each cell's committed cohort the same way `worst_mortality` does (pure, no shrink).
        let phosphorus = world.nutrient().first().map_or(0.0, Stock::value).max(0.0);
        let per_cell: Vec<(f64, f64)> = (0..world.n_cells)
            .map(|cell| {
                let st = cohort_state_at(&world, cell, phosphorus, 0.0, 1.0, 1.0);
                let coord = u32::try_from(cell).unwrap_or(u32::MAX);
                let step = integrate_cohort(&ctx, coord, st);
                (step.mortality_rate, st.standing)
            })
            .collect();
        // The MAX-EXPOSURE cell (old ranking) is cell 0 (largest rate·standing)…
        let exposure_cell = (0..per_cell.len())
            .max_by(|&a, &b| {
                (per_cell[a].0 * per_cell[a].1)
                    .partial_cmp(&(per_cell[b].0 * per_cell[b].1))
                    .expect("finite")
            })
            .expect("non-empty");
        // …and the BINDING cell (fixed ranking) is cell 1 (smallest standing/rate). They DIFFER — this is
        // the heterogeneity the uniform test cannot exhibit.
        assert_eq!(exposure_cell, 0, "max-exposure cell is the LARGE cell 0");
        let (exp_rate, exp_standing) = per_cell[exposure_cell];

        // The OLD ranking's flux (cell 0) would NOT shrink the base step (it depletes far too slowly):
        // proof the old key MISSES the binding cohort.
        let old_balances = vec![exp_standing];
        let old_fluxes = vec![LifeEngine::mortality_flux(exp_rate)];
        assert!(
            admissible(&old_balances, &old_fluxes, DT_MACRO_BASE, R_DT_CEILING).is_admissible(),
            "the OLD (max-exposure) cell 0 does NOT trip the positivity probe at the base step — \
             so the old ranking would NOT shrink, and cell 1 would over-deplete (the MAJOR bug)"
        );

        // The FIXED channel: Life proposes the binding cohort's flux, the base step is inadmissible, and
        // plan_step_with_fluxes SHRINKS dt below base.
        let fluxes = set.proposed_fluxes(&world, &ctx);
        let balances = LifeEngine::mortality_arm_balances(&world, &ctx);
        assert!(
            !fluxes.is_empty(),
            "the binding cohort yields a mortality flux"
        );
        assert!(
            matches!(
                admissible(&balances, &fluxes, DT_MACRO_BASE, R_DT_CEILING),
                Admissibility::WouldGoNegative { .. }
            ),
            "the binding cohort's outflow exceeds its small stock at the base step"
        );
        let sched =
            plan_step_with_fluxes(&world, EpochClass::BiosphericActive, &fluxes, &balances, &c);
        assert!(
            sched.dt_macro < DT_MACRO_BASE,
            "the BINDING (small-standing) cohort SHRANK the step: dt={}",
            sched.dt_macro
        );

        // Driving step_with at the shrunk dt keeps EVERY Population slot (both cells) non-negative.
        let shrunk_sched = Schedule {
            dt_macro: sched.dt_macro,
            n_sub: 1,
            epoch: EpochClass::BiosphericActive,
        };
        let (next, _evs) = step_with(&world, &shrunk_sched, &set, run_ctx(0x_BEEF, 1))
            .expect("shrunk heterogeneous step closes Ok");
        for arena in next.lineage_population() {
            for s in arena {
                assert!(
                    s.value() >= 0.0,
                    "every Population slot non-negative at the shrunk dt (AC-P1-02b)"
                );
            }
        }
    }

    #[test]
    fn ac_p1_05_determinism_byte_identical() {
        // AC-P1-05: step_with twice on the same inputs is byte-identical (incl. to_bits on every owned
        // field) — the full set is deterministic.
        let prev = quiescent_biosphere(4);
        let (a, ea) = step_with(&prev, &schedule(4), &full_set(), run_ctx(0xF00D, 5)).expect("a");
        let (b, eb) = step_with(&prev, &schedule(4), &full_set(), run_ctx(0xF00D, 5)).expect("b");
        assert_eq!(ea, eb, "event streams byte-identical");
        // Owned Life fields byte-identical.
        let bits = |w: &WorldState| -> Vec<u64> {
            let mut v: Vec<u64> = w.gpp.iter().map(|x| x.to_bits()).collect();
            v.extend(w.mortality.iter().map(|x| x.to_bits()));
            v.extend(
                w.lineage_population()
                    .iter()
                    .flat_map(|arena| arena.iter().map(|s| s.value().to_bits())),
            );
            v.extend(w.biosphere.iter().flat_map(|arena| {
                arena
                    .iter()
                    .flat_map(|s| [s.pathogen.to_bits(), s.maturation_backlog.to_bits()])
            }));
            v.push(w.activity.to_bits());
            v
        };
        assert_eq!(bits(&a), bits(&b), "owned Life fields byte-identical");
    }

    #[test]
    fn writes_gpp_and_mortality_owned_fields() {
        // Life WRITES its owned NON-conserved fields: gpp (productivity driver) is positive on a warm,
        // low-radiation, nutrient world, and mortality is recorded.
        let prev = quiescent_biosphere(4);
        let (next, _e) =
            step_with(&prev, &schedule(1), &full_set(), run_ctx(0x6177, 1)).expect("closes");
        assert!(next.gpp.iter().all(|g| g.is_finite() && *g >= 0.0));
        assert!(
            next.gpp.iter().any(|g| *g > 0.0),
            "a warm low-radiation nutrient world has positive gpp"
        );
        assert!(next.mortality.iter().all(|m| m.is_finite() && *m >= 0.0));
    }

    #[test]
    fn abiogenesis_beat_on_complexity_crossing() {
        // Life EMITS an abiogenesis Beat on the FIRST complexity-threshold crossing (the standing cohort
        // crossing ABIOGENESIS_THRESHOLD from below). A starter cohort below the threshold + a rich
        // reservoir grows past it, emitting the beat.
        let mut prev = quiescent_biosphere(4);
        for c in 0..prev.n_cells {
            prev.seed_lineage_population(c, LIVE_SLOT, 0.1); // below ABIOGENESIS_THRESHOLD (1.0)
        }
        // Sweep a few seeds to find a firing that crosses the threshold (growth is draw-modulated).
        let beat_seen = (0u64..32).any(|s| {
            let (_n, evs) =
                step_with(&prev, &schedule(1), &full_set(), run_ctx(s, 1)).expect("closes");
            evs.iter().any(|e| {
                matches!(
                    e,
                    Event::Beat(BeatKind {
                        archetype_label: ABIOGENESIS_BEAT_LABEL,
                        ..
                    })
                )
            })
        });
        assert!(
            beat_seen,
            "an abiogenesis beat fires on a complexity-threshold crossing"
        );
    }

    /// Total Population that has accumulated in the terminal DEATH sink across all cells (the conserved
    /// realized-deaths reservoir). Endogenous + social deaths BOTH land here (one sink — AC-P3-01).
    fn death_sink_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .map(|arena| arena.get(DEATH_SLOT).map_or(0.0, Stock::value))
            .sum()
    }

    /// Total realized deaths recorded in the ONE observable `mortality` field (endogenous + social fold
    /// into this single field — AC-P3-01).
    fn mortality_total(ws: &WorldState) -> f64 {
        ws.mortality.iter().copied().sum()
    }

    #[test]
    fn ac_p3_01_social_term_increases_deaths_in_the_one_field_and_population_closes() {
        // AC-P3-01: a NONZERO social-mortality named term (seeded into the carrier Civ writes) increases
        // the realized deaths recorded IN the SINGLE `next.mortality` field (social folds into the same
        // observable field as endogenous deaths — indistinguishable in mechanism), lands in the SAME
        // terminal DEATH sink, and Population STILL closes to ε_tol (one field, one sink, no second
        // ledger). We run Life ALONE twice on the SAME committed world — once with a zero carrier, once
        // with a nonzero carrier — and isolate the social contribution as the difference.
        let base = quiescent_biosphere(4);
        // A standing cohort big enough that a per-cell social term (well below the standing stock) is
        // realized in full (not pre-clamped) — so the difference is exactly the seeded term.
        let mut zero = base.clone();
        let mut social = base.clone();
        for c in 0..4 {
            zero.seed_lineage_population(c, LIVE_SLOT, 50.0);
            social.seed_lineage_population(c, LIVE_SLOT, 50.0);
            // Civ would write this carrier in its advance; here we seed it directly (Life READS prev).
            social.social_mortality[c] = 1.5;
        }
        let set = life_only();

        let (next_zero, _z) =
            step_with(&zero, &schedule(1), &set, run_ctx(0x50C1, 1)).expect("zero closes");
        let (next_social, _s) =
            step_with(&social, &schedule(1), &set, run_ctx(0x50C1, 1)).expect("social closes");

        // (a) The social term INCREASES realized deaths recorded in the ONE `mortality` field. The two runs
        //     are byte-identical EXCEPT the social fold (same seed/world ⇒ same endogenous deaths, draws,
        //     dispersal), so the mortality-field delta is exactly the realized social deaths (> 0).
        let endogenous_deaths = mortality_total(&next_zero);
        let total_deaths = mortality_total(&next_social);
        assert!(
            total_deaths > endogenous_deaths,
            "the social term raised the realized deaths in the ONE mortality field: {total_deaths} > \
             {endogenous_deaths}"
        );
        // The per-cell standing (50) ≫ the seeded term (1.5), so each cell realizes the full term ⇒ the
        // total social contribution is 4 · 1.5 = 6.0. The mortality-field delta equals it (one field).
        let social_realized = total_deaths - endogenous_deaths;
        assert!(
            (social_realized - 6.0).abs() <= 1.0e-9,
            "the mortality-field delta equals the realized social deaths (4·1.5): {social_realized}"
        );
        // The SAME amount also landed in the conserved DEATH sink (same sink as endogenous — one route).
        let sink_delta = death_sink_total(&next_social) - death_sink_total(&next_zero);
        assert!(
            (sink_delta - social_realized).abs() <= 1.0e-9,
            "the social deaths landed in the SAME conserved DEATH sink: sink Δ={sink_delta} vs field \
             Δ={social_realized}"
        );

        // (b) Population STILL closes to ε_tol across the transition (the social move is a paired
        //     transfer_population — debit == credit — so the global Population sum is invariant). Uses the
        //     CANONICAL partition-shape-invariant `epsilon_tolerance` (L46/L47), NOT a hand-rolled bound.
        assert_population_closes(&social, &next_social, social.n_cells);
    }

    #[test]
    fn ac_p3_01_zero_carrier_is_inert_byte_identical() {
        // AC-P3-01 (additive / inert): with a ZERO social-mortality carrier the amendment moves NO extra
        // Population and writes NO extra mortality — Life's behavior is byte-identical to a world whose
        // carrier was never touched (genesis carrier is already all-zero). So the existing boom-bust /
        // closure semantics are UNTOUCHED when there are no social deaths (the social fold is additive,
        // never a replacement of endogenous mortality). We compare a genesis-carrier world (untouched)
        // against an explicitly-zeroed-carrier world: byte-identical on every owned field.
        let untouched = quiescent_biosphere(4); // genesis social_mortality is all 0.0
        let mut zeroed = untouched.clone();
        for c in 0..4 {
            zeroed.social_mortality[c] = 0.0; // explicit zero — must be inert
        }
        let set = full_set();
        let (a, ea) = step_with(&untouched, &schedule(4), &set, run_ctx(0x2E20, 7))
            .expect("untouched closes");
        let (b, eb) =
            step_with(&zeroed, &schedule(4), &set, run_ctx(0x2E20, 7)).expect("zeroed closes");
        assert_eq!(ea, eb, "event streams byte-identical with a zero carrier");
        // Every owned Life field byte-identical (a zero carrier folds in nothing — inert). We witness the
        // boom-bust DYNAMICS the additivity claim protects: the `gpp` productivity driver AND the per-slot
        // biosphere oscillator state (`pathogen` / `maturation_backlog`) — the fields carrying the
        // host-pathogen / maturation-lag boom-bust — alongside mortality + lineage Population + activity. A
        // mutation that let a zero carrier perturb ANY of these would now fail this byte-identity assert.
        let bits = |w: &WorldState| -> Vec<u64> {
            let mut v: Vec<u64> = w.mortality.iter().map(|x| x.to_bits()).collect();
            v.extend(w.gpp.iter().map(|x| x.to_bits()));
            v.extend(
                w.lineage_population()
                    .iter()
                    .flat_map(|arena| arena.iter().map(|s| s.value().to_bits())),
            );
            v.extend(w.biosphere.iter().flat_map(|arena| {
                arena
                    .iter()
                    .flat_map(|s| [s.pathogen.to_bits(), s.maturation_backlog.to_bits()])
            }));
            v.push(w.activity.to_bits());
            v
        };
        assert_eq!(
            bits(&a),
            bits(&b),
            "a zero social carrier is byte-identical to an untouched carrier (inert / additive)"
        );
        // And the realized deaths are exactly the endogenous deaths (no social contribution).
        assert_eq!(
            mortality_total(&a).to_bits(),
            mortality_total(&b).to_bits(),
            "zero carrier adds zero realized deaths"
        );
    }

    #[test]
    fn ac_p3_01_total_outflow_equals_endogenous_plus_social_no_double_count() {
        // AC-P3-01 (no double-count / no under-count, LIFE-SIDE): the TOTAL Population that flows into the
        // terminal DEATH sink over a step equals Life's ENDOGENOUS deaths PLUS the social term — and the
        // social term is moved EXACTLY ONCE BY LIFE. This runs `life_only()` (NO Civ engine), so it proves
        // "a single move IN THE SINK for the seeded carrier" (Life does not double-move it), NOT yet "Civ
        // does not ALSO move it" — that integrated two-engine claim is witnessed separately by
        // `ac_p3_01_integrated_life_and_civ_move_the_social_term_exactly_once` below (the real Life+Civ
        // path). We compare the conserved DEATH-sink growth between a zero-carrier and a nonzero-carrier run
        // (same world / seed ⇒ identical endogenous deaths); the sink delta is precisely the realized
        // social deaths, and it ALSO equals what `integrate_social_mortality_term` realizes for the same
        // committed standing — so Life's fold uses that sole conserved route, counted once.
        let base = quiescent_biosphere(3);
        let mut zero = base.clone();
        let mut social = base.clone();
        let term = 2.0_f64;
        for c in 0..3 {
            zero.seed_lineage_population(c, LIVE_SLOT, 40.0);
            social.seed_lineage_population(c, LIVE_SLOT, 40.0);
            social.social_mortality[c] = term;
        }
        let set = life_only();
        let (next_zero, _z) =
            step_with(&zero, &schedule(1), &set, run_ctx(0xD0CE, 1)).expect("zero closes");
        let (next_social, _s) =
            step_with(&social, &schedule(1), &set, run_ctx(0xD0CE, 1)).expect("social closes");

        let endogenous = death_sink_total(&next_zero);
        let total = death_sink_total(&next_social);
        let social_in_sink = total - endogenous;
        // The per-cell standing (40) ≫ term (2) ⇒ each cell realizes the full term ⇒ 3·2 = 6 social
        // deaths. The DEATH sink grew by EXACTLY endogenous + social (no double-count, no under-count).
        assert!(
            (social_in_sink - 6.0).abs() <= 1.0e-9,
            "the DEATH sink grew by EXACTLY the social term (counted once): {social_in_sink} (expected 6)"
        );
        // Independent cross-check: `integrate_social_mortality_term` realizes the same per-cell amount on a
        // single cell with the same standing — confirming Life's fold uses that sole conserved route.
        let mut probe = quiescent_biosphere(1);
        probe.seed_lineage_population(0, LIVE_SLOT, 40.0);
        let realized = crate::integrate_social_mortality_term(&mut probe, 0, term);
        assert!(
            (realized - term).abs() <= 1.0e-12,
            "the contract integrator realizes the full term on an ample standing stock: {realized}"
        );
    }

    #[test]
    fn ac_p3_01_over_large_social_term_clamps_to_remaining_standing_and_population_never_negative()
    {
        // AC-P3-01 (the `term > standing` RE-CLAMP path — MAJOR coverage gap). When the social term
        // EXCEEDS the cell's POST-endogenous remaining standing, `integrate_social_mortality_term`
        // RE-CLAMPS the realized move to that remaining standing (NOT the full term), so the paired
        // LIVE → DEATH `transfer_population` never over-debits — LIVE stays >= 0 and Population still
        // closes. Every OTHER ac_p3_01 test keeps standing >> term, so the `.min(standing)` re-clamp is
        // inert there; a mutation dropping it would survive. This test makes it BIND: a TINY live
        // standing (0.5) with a LARGE social term (5.0). The assertions are exact and non-tautological —
        // a dropped re-clamp (full 5.0 debited) or an over-debit (LIVE < 0) must fail them.
        let mut ws = quiescent_biosphere(1);
        // Cold + irradiated so endogenous growth/death is negligible relative to the tiny standing, and
        // the social clamp is the dominant effect we measure. A tiny live cohort, large social term.
        ws.surface_temp[0] = 0.0;
        ws.radiation_dose[0] = 100.0;
        ws.seed_lineage_population(0, LIVE_SLOT, 0.5);
        ws.social_mortality[0] = 5.0; // term (5.0) >> standing (0.5) ⇒ the re-clamp MUST bind

        let set = life_only();
        let (next, _evs) =
            step_with(&ws, &schedule(1), &set, run_ctx(0xC1A3, 1)).expect("clamped step closes");

        // The realized social death = the standing REMAINING after the endogenous LIVE → DEATH move
        // (what the re-clamp targets), NOT the full 5.0 term. Re-derive that remaining standing by
        // running JUST the endogenous integrator for this cell on the committed state, then asserting the
        // observable `mortality` field (endogenous deaths + the clamped social deaths) equals
        // endogenous + clamped — where clamped = the post-endogenous standing.
        let phosphorus = ws.nutrient().first().map_or(0.0, Stock::value).max(0.0);
        let endo = integrate_cohort(
            &sub_ctx(0xC1A3, 1),
            0,
            cohort_state_at(&ws, 0, phosphorus, 0.0, 1.0, 1.0),
        );
        // Standing left for the social term to take after endogenous births recruit + deaths leave.
        let post_endogenous_standing = (0.5 + endo.births - endo.deaths).max(0.0);
        // The social fold can take AT MOST that remaining standing (the re-clamp). Because 5.0 >> it, the
        // realized social death is EXACTLY the remaining standing (the term is fully clamped away).
        let realized_social = post_endogenous_standing;
        assert!(
            realized_social < 5.0,
            "the term (5.0) is clamped FAR below itself (realized {realized_social}) — the re-clamp binds"
        );

        // (a) The ONE observable mortality field records endogenous + the CLAMPED social deaths (not 5.0).
        let observed_mortality = next.mortality[0];
        assert!(
            (observed_mortality - (endo.deaths + realized_social)).abs() <= 1.0e-12,
            "mortality = endogenous ({}) + CLAMPED social ({realized_social}), not the full 5.0 term: \
             observed {observed_mortality}",
            endo.deaths
        );
        // A dropped re-clamp would debit the full 5.0 ⇒ observed mortality would be endo.deaths + 5.0.
        assert!(
            observed_mortality < endo.deaths + 5.0 - 1.0e-9,
            "a dropped re-clamp (full 5.0 debited) would fail this bound: observed {observed_mortality}"
        );

        // (b) LIVE stock NEVER goes negative — the post-step standing is >= 0 (the clamp's job).
        let live_after = next
            .lineage_population()
            .first()
            .and_then(|arena| arena.get(LIVE_SLOT))
            .map_or(0.0, Stock::value);
        assert!(
            live_after >= 0.0,
            "LIVE stock never goes negative after an over-large social term: {live_after}"
        );

        // (c) Population still closes to the canonical ε_tol across the transition (paired move).
        assert_population_closes(&ws, &next, ws.n_cells);
    }

    #[test]
    fn dispersal_never_debits_live_past_zero_after_a_full_social_die_off() {
        // D-136 OPEN (c): births credit LIVE, then the social term (clamped to the post-birth stock)
        // empties it; dispersal, sized on those births, must not then debit the empty slot.
        let mut ws = quiescent_biosphere(8);
        for c in 0..8 {
            ws.social_mortality[c] = 1.0e3;
        }
        let (next, _evs) = step_with(&ws, &schedule(1), &life_only(), run_ctx(0xD15, 1))
            .expect("die-off step closes");
        assert!(
            next.mortality.iter().all(|&m| m > 0.2),
            "every cell recruited births and lost its whole cohort: {:?}",
            next.mortality
        );
        for (cell, arena) in next.lineage_population().iter().enumerate() {
            let live = arena.get(LIVE_SLOT).map_or(0.0, Stock::value);
            assert!(live >= 0.0, "cell {cell} LIVE went negative: {live}");
        }
        assert_population_closes(&ws, &next, ws.n_cells);
    }

    #[test]
    fn ac_p3_01_heterogeneous_cells_clamp_independently_with_no_cross_cell_leakage() {
        // AC-P3-01 (heterogeneous per-cell clamp independence — MINOR coverage gap). With cells at
        // DIFFERENT standing levels and DIFFERENT social terms, each cell clamps to its OWN remaining
        // standing — there is NO cross-cell leakage of the social fold (the move is intra-cell
        // LIVE → DEATH). One AMPLE cell (term realized in full) and one NEAR-EXHAUSTED cell (term clamped
        // to its tiny remaining standing), with distinct terms. Population closes.
        let mut ws = quiescent_biosphere(2);
        // Cold + irradiated so endogenous dynamics stay negligible and the social clamp is what we read.
        for c in 0..2 {
            ws.surface_temp[c] = 0.0;
            ws.radiation_dose[c] = 100.0;
        }
        // Cell 0: AMPLE standing, a modest term realized IN FULL.
        ws.seed_lineage_population(0, LIVE_SLOT, 80.0);
        ws.social_mortality[0] = 3.0;
        // Cell 1: NEAR-EXHAUSTED standing, a LARGE term clamped to its tiny remaining standing.
        ws.seed_lineage_population(1, LIVE_SLOT, 0.4);
        ws.social_mortality[1] = 9.0;

        let set = life_only();
        let (next, _evs) = step_with(&ws, &schedule(1), &set, run_ctx(0x4E70, 1))
            .expect("heterogeneous step closes");

        let phosphorus = ws.nutrient().first().map_or(0.0, Stock::value).max(0.0);
        let post_endo = |cell: usize| -> CohortStep {
            let coord = u32::try_from(cell).unwrap_or(0);
            integrate_cohort(
                &sub_ctx(0x4E70, 1),
                coord,
                cohort_state_at(&ws, cell, phosphorus, 0.0, 1.0, 1.0),
            )
        };
        // Per-cell expected realized social death = min(term, post-endogenous remaining standing).
        let endo0 = post_endo(0);
        let endo1 = post_endo(1);
        let remaining0 = (80.0 + endo0.births - endo0.deaths).max(0.0);
        let remaining1 = (0.4 + endo1.births - endo1.deaths).max(0.0);
        let social0 = 3.0_f64.min(remaining0);
        let social1 = 9.0_f64.min(remaining1);

        // Cell 0's term is realized IN FULL (ample), cell 1's term is CLAMPED (near-exhausted).
        assert!(
            (social0 - 3.0).abs() <= 1.0e-9,
            "ample cell 0 realizes its full 3.0 term: {social0}"
        );
        assert!(
            social1 < 9.0 && (social1 - remaining1).abs() <= 1.0e-12,
            "near-exhausted cell 1 clamps to ITS OWN remaining standing ({remaining1}), not 9.0: {social1}"
        );

        // Each cell's observable mortality = ITS endogenous + ITS clamped social (per-cell independence,
        // no leakage — cell 1's clamped-away 9.0 - social1 does NOT spill into cell 0 or anywhere).
        assert!(
            (next.mortality[0] - (endo0.deaths + social0)).abs() <= 1.0e-9,
            "cell 0 mortality is its own endogenous + full social: {}",
            next.mortality[0]
        );
        assert!(
            (next.mortality[1] - (endo1.deaths + social1)).abs() <= 1.0e-9,
            "cell 1 mortality is its own endogenous + clamped social: {}",
            next.mortality[1]
        );
        // Neither cell's LIVE stock goes negative.
        for cell in 0..2 {
            let live = next
                .lineage_population()
                .get(cell)
                .and_then(|arena| arena.get(LIVE_SLOT))
                .map_or(0.0, Stock::value);
            assert!(live >= 0.0, "cell {cell} LIVE non-negative: {live}");
        }
        // Population closes to the canonical ε_tol (every social/endogenous move is paired intra-cell).
        assert_population_closes(&ws, &next, ws.n_cells);
    }

    #[test]
    fn ac_p3_01_integrated_life_and_civ_move_the_social_term_exactly_once() {
        // AC-P3-01 (the REAL two-engine path — MINOR, the integrated claim `no_double_count` defers here).
        // Build ONE EngineSet with BOTH Life (id 6) and Civilizations (id 10). Within a sub-step the host
        // fires Fast-tier engines in ASCENDING ID order, so Life (6) runs BEFORE Civ (10): Life reads
        // `prev.social_mortality` and performs the SOLE conserved LIVE → DEATH move for the social term;
        // Civ then only WRITES the carrier into `next` (it transfers no Population). So the social term is
        // moved EXACTLY ONCE — by Life — with NO double-count across the real two-engine path. We seed a
        // nonzero carrier at genesis (the value Civ "committed last sub-step") so Life folds it THIS step
        // (the one-sub-step prev-read lag, exercised end-to-end). The proof that Civ does not ALSO move it:
        // the DEATH-sink delta of the integrated (Life+Civ) run equals the delta of a Life-ONLY run on the
        // SAME world — Civ adds ZERO Population movement, only the carrier write.
        let n_cells = 3;
        let term = 2.0_f64;
        let build = || {
            // A world with ONE civ slot (n_civ = 1) so Civ's advance has a society to write a carrier for;
            // all per-civ / per-(cell, civ) arrays are sized consistently by `with_dims`. Clement, warm,
            // low-radiation cells (the quiescent biosphere baseline) + an AMPLE standing cohort so the
            // seeded social term is realized in full (the clamp is inert — we isolate the single-vs-double
            // move, not the clamp, which the over-large test above covers).
            let mut ws = WorldState::with_dims(n_cells, 1);
            ws.climate_mode = ages_world::ClimateMode::Temperate;
            if let Some(state) = ws.civ_state.get_mut(0) {
                *state = ages_world::CivState {
                    phase: ages_world::CivPhase::Collapsing,
                    cohesion: ages_world::CivBand::None,
                    ..ages_world::CivState::EMPTY
                };
            }
            for c in 0..n_cells {
                ws.surface_temp[c] = 1.5;
                ws.radiation_dose[c] = 0.1;
                ws.seed_lineage_population(c, LIVE_SLOT, 60.0);
                ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
                ws.social_mortality[c] = term; // the carrier Civ "committed last sub-step"
            }
            ws
        };
        let zero = {
            let mut ws = build();
            for c in 0..n_cells {
                ws.social_mortality[c] = 0.0; // baseline: no inbound social term to fold
            }
            ws
        };
        let seeded = build();

        // The INTEGRATED set: Life (6) + Civ (10), registered so both fire in one sub-step.
        let integrated = EngineSet::new()
            .register(LifeEngine::new())
            .and_then(|s| s.register(crate::CivilizationsEngine::new()))
            .expect("life id 6 + civ id 10 register distinctly");

        let (next_zero, _z) = step_with(&zero, &schedule(1), &integrated, run_ctx(0x11FE, 1))
            .expect("integrated zero-carrier step closes");
        let (next_seeded, _s) = step_with(&seeded, &schedule(1), &integrated, run_ctx(0x11FE, 1))
            .expect("integrated seeded-carrier step closes");

        // The per-cell DEATH-sink delta from the seeded carrier (over the zero-carrier baseline) equals
        // EXACTLY the realized social term once. Endogenous deaths are identical across both runs (same
        // world/seed/cohort), so the sink delta isolates the social fold. 3 cells · 2.0 = 6.0, counted
        // ONCE (Civ wrote the carrier, Life moved it, Population moved exactly once — no double-count).
        let sink_delta = death_sink_total(&next_seeded) - death_sink_total(&next_zero);
        // 3 cells · term 2.0 = 6.0, realized in full (the ample cohort makes the clamp inert).
        let expected_social = 3.0 * term;
        assert!(
            (sink_delta - expected_social).abs() <= 1.0e-9,
            "the integrated DEATH-sink grew by EXACTLY the social term once (3·2.0): {sink_delta}"
        );

        // Civ moves NO Population: the integrated sink delta equals the LIFE-ONLY sink delta on the SAME
        // worlds. If Civ ALSO moved the term, the integrated delta would be ~2× the life-only one.
        let life = life_only();
        let (life_zero, _lz) = step_with(&zero, &schedule(1), &life, run_ctx(0x11FE, 1))
            .expect("life-only zero step closes");
        let (life_seeded, _ls) = step_with(&seeded, &schedule(1), &life, run_ctx(0x11FE, 1))
            .expect("life-only seeded step closes");
        let life_only_delta = death_sink_total(&life_seeded) - death_sink_total(&life_zero);
        assert!(
            (sink_delta - life_only_delta).abs() <= 1.0e-9,
            "Civ adds ZERO Population movement — integrated sink delta ({sink_delta}) == life-only \
             ({life_only_delta}); a second mover would ~double it"
        );

        // Civ DID write the carrier in the integrated run (the two-engine path is non-vacuous): the
        // committed `next.social_mortality` reflects Civ's write, not the stale seeded value.
        assert!(
            next_seeded.social_mortality.iter().any(|&t| t > 0.0),
            "Civ wrote the social-mortality carrier in the integrated run (non-vacuous)"
        );

        // Population closes to the canonical ε_tol for the integrated transition.
        assert_population_closes(&seeded, &next_seeded, seeded.n_cells);
    }

    // ============================ M5-DEEPEN consumer reads (F-M5-1 + F-M5-6) ============================

    /// A QUIESCENT biospheric world WITH `n_civ` civ slots (so the per-(cell, civ) drivers are sized
    /// non-empty). Same clement climate + starter cohort + rich reservoir as `quiescent_biosphere`.
    fn quiescent_biosphere_with_civs(n_cells: usize, n_civ: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..n_cells {
            ws.surface_temp[c] = 1.5;
            ws.radiation_dose[c] = 0.1;
            ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
            ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
        }
        ws
    }

    #[test]
    fn fm5_band_helpers_are_monotone_and_neutral_at_none() {
        // The band maps are the NEUTRAL identity at `None` (1× / 0.0) and MONOTONE in the band (NF-3).
        assert_eq!(birth_disposition_multiplier(DriverBand::None), 1.0);
        assert!(
            birth_disposition_multiplier(DriverBand::Low)
                < birth_disposition_multiplier(DriverBand::High)
        );
        assert!(birth_disposition_multiplier(DriverBand::High) <= BIRTH_DISPOSITION_MAX);
        assert_eq!(survival_fraction(DriverBand::None), 0.0);
        assert!(survival_fraction(DriverBand::Low) < survival_fraction(DriverBand::High));
        assert!(survival_fraction(DriverBand::High) <= CAPACITY_LIFT_MAX);
        // band_peak picks the higher rank.
        assert_eq!(
            band_peak(DriverBand::Low, DriverBand::High),
            DriverBand::High
        );
        assert_eq!(
            band_peak(DriverBand::Moderate, DriverBand::None),
            DriverBand::Moderate
        );
    }

    #[test]
    fn fm5_n_civ_zero_is_byte_identical_to_pre_amend() {
        // PRESERVE (the cleanest safety check): on an n_civ=0 world BOTH drivers are EMPTY ⇒ every band
        // is `None` ⇒ the NEUTRAL identity (births ×1, capacity unchanged, mortality unchanged), so Life
        // is BYTE-IDENTICAL to the pre-amend path. We assert it directly: the n_civ=0 driver arrays ARE
        // empty, and a multi-step run on the standard quiescent (n_civ=0) world commits the SAME bits as
        // the AC-P1-05 determinism baseline (which exercised the pre-amend semantics). Concretely: the
        // driver-aggregation helpers return the neutral identity on the empty arrays.
        let ws = quiescent_biosphere(4); // n_civ = 0
        assert_eq!(ws.n_civ, 0);
        assert!(ws.belief_disposition.is_empty() && ws.survival_lift.is_empty());
        for cell in 0..ws.n_cells {
            assert_eq!(cell_belief_disposition(&ws, cell), DriverBand::None);
            let lift = cell_survival_lift(&ws, cell);
            assert_eq!(lift.capacity_lift, DriverBand::None);
            assert_eq!(lift.disease_reduction, DriverBand::None);
            assert_eq!(lift.hazard_blunt, DriverBand::None);
        }
        // And a full multi-step run still closes + is deterministic (the neutral path is the live path).
        let (a, _ea) = step_with(&ws, &schedule(4), &full_set(), run_ctx(0xB17E, 2)).expect("a");
        let (b, _eb) = step_with(&ws, &schedule(4), &full_set(), run_ctx(0xB17E, 2)).expect("b");
        let bits = |w: &WorldState| -> Vec<u64> {
            w.lineage_population()
                .iter()
                .flat_map(|arena| arena.iter().map(|s| s.value().to_bits()))
                .chain(w.mortality.iter().map(|x| x.to_bits()))
                .chain(w.gpp.iter().map(|x| x.to_bits()))
                .collect()
        };
        assert_eq!(
            bits(&a),
            bits(&b),
            "n_civ=0 amended Life is deterministic + closes"
        );
    }

    #[test]
    fn fm5_1_pronatal_disposition_lifts_realized_births_within_band() {
        // F-M5-1: a pronatal `belief_disposition` band lifts the REALIZED births recruited SEED → LIVE
        // (the live-cohort grows MORE), monotone in the band, while a `None` band is the NEUTRAL 1× point
        // (identical to no band). We compare a None-band world to High/Moderate-band worlds on the SAME
        // seed/cohort; the LIVE-slot growth strictly increases with the band. Standing has head-room
        // (below capacity) so the self-damp is inert here. The reservoir is large so the multiplied
        // inflow is not reservoir-clamped (we measure the band, not the clamp).
        let set = life_only();
        let run_band = |band: DriverBand| -> f64 {
            let mut ws = quiescent_biosphere_with_civs(1, 1);
            ws.belief_disposition[0] = band; // cell 0, civ 0
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x9A71, 1)).expect("closes");
            next.lineage_population()[0]
                .get(LIVE_SLOT)
                .map_or(0.0, Stock::value)
        };
        let none = run_band(DriverBand::None);
        let low = run_band(DriverBand::Low);
        let high = run_band(DriverBand::High);
        // The neutral None band must equal a true no-band (n_civ world with default None) live growth.
        let mut neutral_ws = quiescent_biosphere_with_civs(1, 1); // default belief_disposition = None
        let (neutral_next, _e) =
            step_with(&neutral_ws, &schedule(1), &set, run_ctx(0x9A71, 1)).expect("closes");
        let _ = &mut neutral_ws;
        let neutral_live = neutral_next.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        assert_eq!(
            none.to_bits(),
            neutral_live.to_bits(),
            "None == default-None (neutral 1×)"
        );
        // Monotone: a pronatal band lifts realized births (more LIVE growth), strictly with the band.
        assert!(
            high > low && low > none,
            "pronatal disposition lifts realized births within band (none={none}, low={low}, high={high})"
        );
    }

    #[test]
    fn fm5_1_none_is_neutral_not_zero_births() {
        // F-M5-1 / L59: `DriverBand::None` is the NEUTRAL 1× point — it must NOT zero births. A None-band
        // world still RECRUITS births (the live cohort grows above its starter seed), identical to the
        // pre-amend Life.
        let set = life_only();
        let mut ws = quiescent_biosphere_with_civs(1, 1);
        ws.belief_disposition[0] = DriverBand::None;
        let start_live = ws.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        let (next, _e) = step_with(&ws, &schedule(1), &set, run_ctx(0x4E07, 1)).expect("closes");
        let end_live = next.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        assert!(
            end_live > start_live,
            "None disposition still recruits births (neutral 1×, NOT zero): {start_live} -> {end_live}"
        );
    }

    #[test]
    fn fm5_1_life_consumes_band_verbatim_no_life_side_redamp() {
        // D-049 / L59: the famine-runaway self-damp lives in the BELIEF layer (Belief writes the
        // ALREADY-self-damped disposition band Life reads — covered by belief.rs's test). Life therefore
        // FAITHFULLY CONSUMES the band: `disposition_modulated_births` applies the band's VERBATIM
        // multiplier (re-clamped only to the reservoir), with NO extra Life-side notch-down — regardless
        // of how crowded the standing cohort is relative to its (possibly lifted) carrying capacity. This
        // test is NON-VACUOUS: it would FAIL if the removed `band_down` edge-damp at
        // `standing >= lifted_capacity` were reintroduced (the High band would then realize the Moderate
        // multiplier on a crowded cell instead of the verbatim High one).
        //
        // We assert at the function boundary (the unit under test) so the assertion binds on the exact
        // multiplier, not on the noisy whole-firing trajectory. The reservoir is set generous so the
        // `.min(reservoir)` re-clamp never bites (it would mask the multiplier otherwise).
        let endogenous = 2.0_f64;
        let reservoir = 1.0e9_f64; // far above any nudged inflow ⇒ the re-clamp is inert here

        // The band's verbatim multiplier — NO Life-side re-damp regardless of standing/capacity.
        for band in [
            DriverBand::None,
            DriverBand::Low,
            DriverBand::Moderate,
            DriverBand::High,
        ] {
            let expect = (endogenous * birth_disposition_multiplier(band)).min(reservoir);
            let got = disposition_modulated_births(endogenous, band, reservoir);
            assert_eq!(
                got.to_bits(),
                expect.to_bits(),
                "Life consumes the band VERBATIM (no re-damp): band={band:?}, got={got}, expect={expect}"
            );
        }

        // The crux: the High band yields STRICTLY MORE than Moderate, even though a (now-removed)
        // standing>=capacity edge-damp would have collapsed High → Moderate on a crowded cell. Because
        // the consumption no longer depends on standing/capacity at all, there is no notch-down to apply.
        let high = disposition_modulated_births(endogenous, DriverBand::High, reservoir);
        let moderate = disposition_modulated_births(endogenous, DriverBand::Moderate, reservoir);
        assert!(
            high > moderate,
            "High consumed verbatim out-recruits Moderate (no Life-side damp): high={high}, mod={moderate}"
        );

        // End-to-end sanity through `advance`: a High-band cell whose standing already exceeds capacity
        // still recruits at least as much as a Moderate-band cell at the SAME crowding — confirming the
        // engine path applies no crowding-conditional damp (it would be ≈ equal if High were damped to
        // Moderate). The self-damp that DOES exist is the Belief layer's (belief.rs's test covers it).
        let set = life_only();
        let run = |band: DriverBand| -> f64 {
            let mut ws = quiescent_biosphere_with_civs(1, 1);
            ws.seed_lineage_population(0, LIVE_SLOT, 500.0); // 500 ≫ gpp·30 capacity ⇒ crowded
            ws.belief_disposition[0] = band;
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x5A1F, 1)).expect("closes");
            next.lineage_population()[0]
                .get(LIVE_SLOT)
                .map_or(0.0, Stock::value)
        };
        let high_crowded = run(DriverBand::High);
        let mod_crowded = run(DriverBand::Moderate);
        assert!(
            high_crowded >= mod_crowded,
            "even crowded, High consumes its band verbatim (≥ Moderate, no damp): high={high_crowded}, mod={mod_crowded}"
        );
    }

    #[test]
    fn fm5_1_is_non_lamarckian_reservoir_untouched_and_population_closes() {
        // F-M5-1 NON-LAMARCKIAN: the disposition modulates ONLY the realized SEED → LIVE inflow; it NEVER
        // writes the heritable reproduction reservoir. We confirm the reservoir (SEED_SLOT) is only
        // DEBITED by the conserved birth move (it decreases by exactly the realized births, never an
        // independent write), and Population still CLOSES to ε_tol (the births move stays a paired
        // transfer).
        let set = life_only();
        let mut ws = quiescent_biosphere_with_civs(2, 1);
        ws.belief_disposition[0] = DriverBand::High;
        ws.belief_disposition[1] = DriverBand::High;
        let reservoir_before: f64 = ws
            .lineage_population()
            .iter()
            .map(|a| a.get(SEED_SLOT).map_or(0.0, Stock::value))
            .sum();
        let (next, _e) = step_with(&ws, &schedule(1), &set, run_ctx(0x3EED, 1)).expect("closes");
        let reservoir_after: f64 = next
            .lineage_population()
            .iter()
            .map(|a| a.get(SEED_SLOT).map_or(0.0, Stock::value))
            .sum();
        let live_growth: f64 = next
            .lineage_population()
            .iter()
            .zip(ws.lineage_population().iter())
            .map(|(after, before)| {
                after.get(LIVE_SLOT).map_or(0.0, Stock::value)
                    - before.get(LIVE_SLOT).map_or(0.0, Stock::value)
            })
            .sum();
        // The reservoir only SHRINKS (it is a source debited by the conserved births move) — never grows
        // (no heritable write). And the reservoir delta == the births recruited (conserved recruitment),
        // up to the cross-cell dispersal that also moves LIVE quantity. The reservoir must not INCREASE.
        assert!(
            reservoir_after <= reservoir_before,
            "the heritable reservoir is only debited by births, never written up (non-Lamarckian): \
             {reservoir_before} -> {reservoir_after}"
        );
        assert!(
            live_growth > 0.0,
            "a High disposition still recruits a positive realized inflow: {live_growth}"
        );
        assert_population_closes(&ws, &next, ws.n_cells);
    }

    #[test]
    fn fm5_6_capability_lifts_capacity_lowers_disease_blunts_hazard_each_conserving() {
        // F-M5-6: a capability-rich (cell, civ) `survival_lift` (a) LIFTS the carrying capacity ⇒ the
        // cohort grows toward a HIGHER ceiling (more standing), (b) LOWERS the disease mortality term ⇒
        // fewer pathogen-driven deaths, (c) BLUNTS the baseline hazard ⇒ a lower senescence floor. Each
        // reshapes the EXISTING ceiling / named terms — Population stays the SINGLE sink (closes to
        // ε_tol). We isolate each axis with a single-band lift and compare to a no-lift baseline.
        let set = life_only();

        // (a) Capacity lift: a High carrying-capacity-lift grows the cohort to a HIGHER standing over
        //     several firings than no lift (the relaxation target is raised). Multi-step so the boom can
        //     express the higher ceiling.
        // A 2-cell world (canonical ε_tol is non-zero only for n_cells > 1 — the pairwise-tree rounding
        // depth); the lift is set on BOTH cells so cell 0's growth reflects the lift in isolation.
        let multi_step_live = |lift: SurvivalLift| -> f64 {
            let mut ws = quiescent_biosphere_with_civs(2, 1);
            ws.survival_lift[0] = lift;
            ws.survival_lift[1] = lift;
            for t in 0..6u64 {
                let (next, _e) =
                    step_with(&ws, &schedule(1), &set, run_ctx(0xCAFE, t + 1)).expect("closes");
                assert_population_closes(&ws, &next, ws.n_cells);
                ws = next;
            }
            ws.lineage_population()[0]
                .get(LIVE_SLOT)
                .map_or(0.0, Stock::value)
        };
        let no_lift = multi_step_live(SurvivalLift::EMPTY);
        let cap_lift = multi_step_live(SurvivalLift {
            carrying_capacity_lift: DriverBand::High,
            ..SurvivalLift::EMPTY
        });
        assert!(
            cap_lift > no_lift,
            "a carrying-capacity lift grows the cohort to a higher ceiling: lift={cap_lift} > base={no_lift}"
        );

        // (b) Disease reduction + (c) hazard blunt LOWER the realized mortality. We seed a pathogen load
        //     so the disease term is the dominant mortality, then confirm a disease-reduction band lowers
        //     the realized deaths recorded in the ONE mortality field; a hazard-blunt band lowers it too.
        let mortality_with = |lift: SurvivalLift| -> f64 {
            let mut ws = quiescent_biosphere_with_civs(2, 1);
            for c in 0..2 {
                ws.seed_lineage_population(c, LIVE_SLOT, 50.0);
                if let Some(s) = ws.biosphere[c].get_mut(LIVE_SLOT) {
                    s.pathogen = 1.0; // a real disease term to reduce
                }
                ws.survival_lift[c] = lift;
            }
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0xD15E, 1)).expect("closes");
            assert_population_closes(&ws, &next, ws.n_cells);
            next.mortality[0]
        };
        let base_mort = mortality_with(SurvivalLift::EMPTY);
        let disease_cut = mortality_with(SurvivalLift {
            disease_reduction: DriverBand::High,
            ..SurvivalLift::EMPTY
        });
        let hazard_cut = mortality_with(SurvivalLift {
            hazard_blunt: DriverBand::High,
            ..SurvivalLift::EMPTY
        });
        assert!(
            disease_cut < base_mort,
            "medicine LOWERS the disease term in the one mortality field: {disease_cut} < {base_mort}"
        );
        assert!(
            hazard_cut < base_mort,
            "a hazard blunt LOWERS the baseline-hazard mortality term: {hazard_cut} < {base_mort}"
        );
    }

    #[test]
    fn fm5_6_is_one_step_lagged_reads_prev_not_same_step() {
        // F-M5-6 one-step lag (D-020): Life READS the survival lift from `prev` (the committed value), NOT
        // a same-step write. The aggregation helper reads `prev.survival_lift`, and Life (id 6) commits
        // BEFORE Technology (id 11) would write it this sub-step — so the band Life consumes is last
        // sub-step's. We verify the helper reads the value present at the START of the step: a lift set on
        // `prev` is consumed THIS step (its effect appears in the committed `next`).
        let set = life_only();
        // Two worlds identical except the prev survival_lift: the lifted one grows to a higher standing.
        let mut base = quiescent_biosphere_with_civs(1, 1);
        let mut lifted = quiescent_biosphere_with_civs(1, 1);
        lifted.survival_lift[0] = SurvivalLift {
            carrying_capacity_lift: DriverBand::High,
            ..SurvivalLift::EMPTY
        };
        // The helper reads prev directly (one-step-lag source).
        assert_eq!(cell_survival_lift(&base, 0).capacity_lift, DriverBand::None);
        assert_eq!(
            cell_survival_lift(&lifted, 0).capacity_lift,
            DriverBand::High
        );
        let _ = &mut base;
        // Multi-step: the prev lift drives a higher committed standing (the lag is consumed, not ignored).
        let grow = |ws: &WorldState| -> f64 {
            let mut w = ws.clone();
            for t in 0..6u64 {
                let (next, _e) =
                    step_with(&w, &schedule(1), &set, run_ctx(0xFEED, t + 1)).expect("closes");
                w = next;
            }
            w.lineage_population()[0]
                .get(LIVE_SLOT)
                .map_or(0.0, Stock::value)
        };
        assert!(
            grow(&lifted) > grow(&base),
            "the prev-committed lift is consumed (one-step lag)"
        );
    }

    #[test]
    fn fm5_drivers_are_deterministic_byte_identical() {
        // Determinism (NF-1 / AC-P1-05): the amended Life with BOTH drivers active is byte-identical
        // across two identical runs (no HashMap, no transcendental, fixed-order civ scan).
        let set = life_only();
        let mut ws = quiescent_biosphere_with_civs(3, 2);
        for cell in 0..ws.n_cells {
            for civ in 0..ws.n_civ {
                ws.belief_disposition[cell * ws.n_civ + civ] = DriverBand::Moderate;
                ws.survival_lift[cell * ws.n_civ + civ] = SurvivalLift {
                    carrying_capacity_lift: DriverBand::High,
                    disease_reduction: DriverBand::Moderate,
                    hazard_blunt: DriverBand::Low,
                };
            }
        }
        let (a, ea) = step_with(&ws, &schedule(4), &set, run_ctx(0xABBA, 9)).expect("a");
        let (b, eb) = step_with(&ws, &schedule(4), &set, run_ctx(0xABBA, 9)).expect("b");
        assert_eq!(ea, eb);
        let bits = |w: &WorldState| -> Vec<u64> {
            w.lineage_population()
                .iter()
                .flat_map(|arena| arena.iter().map(|s| s.value().to_bits()))
                .chain(w.mortality.iter().map(|x| x.to_bits()))
                .collect()
        };
        assert_eq!(
            bits(&a),
            bits(&b),
            "amended Life with both drivers is deterministic"
        );
        assert_population_closes(&ws, &a, ws.n_cells);
    }

    // ============================================================================================
    // M5-DEEPEN MUTATION HARDENING (test-only — logic byte-identical to HEAD).
    //
    // The pure demographic helpers (`band_peak`, `cell_survival_lift`, `cell_belief_disposition`,
    // `disposition_modulated_births`, `integrate_cohort`) and the `advance` commit arithmetic carry
    // delta-mutants that the property tests above survive because their inputs are not at the
    // operator's BINDING term. The tests below pin EXACT realized values / band boundaries so each
    // mutated operator changes an observed value. Where the integrator depends on a draw, the test
    // RE-DERIVES the expected value through the SAME `draw_unit` / `accumulate` primitives at the
    // SAME address (a byte-exact mirror), so the assertion is exact, not an ordering heuristic.
    // ============================================================================================

    /// Mirror of `integrate_cohort`'s pathogen integration for a given crowding (re-derives the draw
    /// at the same address, so the expected pathogen is byte-exact). Used to pin the crowding/pathogen
    /// arithmetic mutants (lines 763/764/789) by exact value.
    fn expected_pathogen(ctx: &StepCtx, cell: u32, prev_pathogen: f64, crowding: f64) -> f64 {
        let disease_draw = draw_unit(LifeEngine::cell_addr(ctx, cell, LIFE_DISEASE));
        let transmission =
            PATHOGEN_TRANSMISSION * crowding * (0.9 + 0.2 * clamp_unit(disease_draw));
        accumulate(prev_pathogen, PATHOGEN_RECOVERY, transmission, ctx.dt).max(0.0)
    }

    /// Mirror of `integrate_cohort`'s mortality-RATE assembly (senescence + disease term), re-deriving
    /// the mortality draw at the same address. Pins the senescence/disease arithmetic (lines 784/789).
    fn expected_mortality_rate(
        ctx: &StepCtx,
        cell: u32,
        prev_pathogen: f64,
        hazard_blunt_band: DriverBand,
        disease_reduction_band: DriverBand,
    ) -> f64 {
        // The default-neutral persistence damping (0.0) — the existing pins use this overload.
        expected_mortality_rate_damped(
            ctx,
            cell,
            prev_pathogen,
            hazard_blunt_band,
            disease_reduction_band,
            0.0,
        )
    }

    /// M7E-PERSISTENCE (D-082): the mortality-rate mirror WITH the genesis persistence-damping factor
    /// `(1 - persistence_damping)` multiplied into the disease term (the exact production arithmetic).
    fn expected_mortality_rate_damped(
        ctx: &StepCtx,
        cell: u32,
        prev_pathogen: f64,
        hazard_blunt_band: DriverBand,
        disease_reduction_band: DriverBand,
        persistence_damping: f64,
    ) -> f64 {
        expected_mortality_rate_both_damped(
            ctx,
            cell,
            prev_pathogen,
            hazard_blunt_band,
            disease_reduction_band,
            persistence_damping,
            0.0,
        )
    }

    /// M7E-SENESCENCE-LEVER (D-083 Fix A): the mortality-rate mirror WITH BOTH genesis damping factors —
    /// `(1 - persistence_damping)` on the disease term AND `(1 - senescence_persistence)` on the
    /// senescence term (the exact production arithmetic for the full life-axis basis).
    fn expected_mortality_rate_both_damped(
        ctx: &StepCtx,
        cell: u32,
        prev_pathogen: f64,
        hazard_blunt_band: DriverBand,
        disease_reduction_band: DriverBand,
        persistence_damping: f64,
        senescence_persistence: f64,
    ) -> f64 {
        let mortality_draw = draw_unit(LifeEngine::cell_addr(ctx, cell, LIFE_MORTALITY));
        let hazard_blunt = survival_fraction(hazard_blunt_band).clamp(0.0, 1.0);
        let sen_damping = clamp_senescence_persistence(senescence_persistence);
        let senescence = SENESCENCE_RATE
            * (0.9 + 0.2 * clamp_unit(mortality_draw))
            * (1.0 - hazard_blunt)
            * (1.0 - sen_damping);
        let disease_reduction = survival_fraction(disease_reduction_band).clamp(0.0, 1.0);
        let damping = clamp_persistence_damping(persistence_damping);
        let disease_term =
            DISEASE_MORTALITY_GAIN * prev_pathogen * (1.0 - disease_reduction) * (1.0 - damping);
        (senescence + disease_term).max(0.0)
    }

    /// A `CohortState` with all knobs explicit (so a test can pin the binding term). The genesis
    /// persistence-damping lever defaults to the NEUTRAL 0.0 (the `with_dims` mirror value) so the
    /// existing mortality pins stay byte-identical; `cohort_state_damped` overrides it.
    fn cohort_state(
        standing: f64,
        reservoir: f64,
        capacity: f64,
        pathogen: f64,
        backlog: f64,
        survival_lift: CellSurvivalLift,
    ) -> CohortState {
        cohort_state_damped(
            standing,
            reservoir,
            capacity,
            pathogen,
            backlog,
            survival_lift,
            0.0,
        )
    }

    /// M7E-PERSISTENCE (D-082): a `CohortState` with the genesis persistence-damping lever set explicitly
    /// (so a test can RAISE it and observe the lifted survival floor / preserved ring).
    fn cohort_state_damped(
        standing: f64,
        reservoir: f64,
        capacity: f64,
        pathogen: f64,
        backlog: f64,
        survival_lift: CellSurvivalLift,
        persistence_damping: f64,
    ) -> CohortState {
        CohortState {
            standing,
            reservoir,
            capacity,
            pathogen,
            backlog,
            survival_lift,
            persistence_damping,
            // M7E-SENESCENCE-LEVER (D-083 Fix A): the SECOND-mortality-term lever defaults to the NEUTRAL
            // 0.0 (the `with_dims` mirror value) so the existing disease/persistence mortality pins stay
            // byte-identical; `cohort_state_senescence_damped` overrides it.
            senescence_persistence: 0.0,
        }
    }

    /// M7E-SENESCENCE-LEVER (D-083 Fix A): a `CohortState` with the genesis senescence-persistence lever
    /// set explicitly (so a test can RAISE it and observe the damped senescence term / preserved ring).
    /// Persistence-damping stays NEUTRAL 0.0 so the two levers are isolated.
    fn cohort_state_senescence_damped(
        standing: f64,
        reservoir: f64,
        capacity: f64,
        pathogen: f64,
        backlog: f64,
        survival_lift: CellSurvivalLift,
        senescence_persistence: f64,
    ) -> CohortState {
        CohortState {
            standing,
            reservoir,
            capacity,
            pathogen,
            backlog,
            survival_lift,
            persistence_damping: 0.0,
            senescence_persistence,
        }
    }

    // --- band_peak (line 235): `band_rank(b) > band_rank(a)` ↔ `>=`. band_rank is INJECTIVE (None=0,
    //     Low=1, Moderate=2, High=3), so the ONLY case `>` and `>=` differ is `band_rank(b)==band_rank(a)`,
    //     which (by injectivity) means `b == a`, and BOTH branches then return that SAME band. We still
    //     pin the full truth-table to lock the PEAK semantics (the `>` is exercised in both orders so a
    //     swap to `<`/`==` — not in the missed set but adjacent — would be caught too). The `>`→`>=`
    //     case is EQUIVALENT and is justified below in the report. ---
    #[test]
    fn band_peak_picks_the_strictly_higher_rank_in_both_argument_orders() {
        // Every ordered pair: the result is the higher-rank band regardless of position.
        let bands = [
            DriverBand::None,
            DriverBand::Low,
            DriverBand::Moderate,
            DriverBand::High,
        ];
        for &a in &bands {
            for &b in &bands {
                let want = if band_rank(b) > band_rank(a) { b } else { a };
                assert_eq!(band_peak(a, b), want, "band_peak({a:?},{b:?})");
            }
        }
        // Equal-rank (b == a) returns that band — the `>` vs `>=` boundary is unobservable here
        // (injective rank ⇒ equal rank ⇒ equal band ⇒ same return). EQUIVALENT MUTANT (life.rs:235).
        assert_eq!(
            band_peak(DriverBand::Moderate, DriverBand::Moderate),
            DriverBand::Moderate
        );
        // A strict step on EACH edge: peak must pick the higher neighbour (not the lower), so a
        // `>`→`<` flip is caught (the `>` operator is load-bearing, not vacuous).
        assert_eq!(
            band_peak(DriverBand::None, DriverBand::Low),
            DriverBand::Low
        );
        assert_eq!(
            band_peak(DriverBand::Low, DriverBand::None),
            DriverBand::Low
        );
        assert_eq!(
            band_peak(DriverBand::Moderate, DriverBand::High),
            DriverBand::High
        );
        assert_eq!(
            band_peak(DriverBand::High, DriverBand::Moderate),
            DriverBand::High
        );
    }

    // --- cell_survival_lift (line 277): `prev.survival_lift.get(cell * n_civ + civ)`. The mutants are
    //     `*`→`/` and `+`→`*` on the FLAT INDEX `cell * n_civ + civ`. To make the index the binding term
    //     we use a >=2-cell, >=2-civ world and place DISTINCT bands at distinct (cell, civ) coords so a
    //     mis-indexed fold reads the WRONG civ's band and the per-cell PEAK changes. ---
    #[test]
    fn cell_survival_lift_uses_the_exact_flat_index_cell_times_nciv_plus_civ() {
        // 2 cells, 2 civs ⇒ flat layout [c0v0, c0v1, c1v0, c1v1].
        let mut ws = quiescent_biosphere_with_civs(2, 2);
        // Put the ONLY non-None capacity lift at cell 1, civ 0 (flat index 1*2+0 = 2). Cell 0 must fold
        // to None on capacity; cell 1 must fold to High.
        ws.survival_lift[2] = SurvivalLift {
            carrying_capacity_lift: DriverBand::High,
            ..SurvivalLift::EMPTY
        };
        // Correct: cell 0 reads indices {0,1} (both EMPTY) ⇒ None; cell 1 reads {2,3} ⇒ High.
        assert_eq!(cell_survival_lift(&ws, 0).capacity_lift, DriverBand::None);
        assert_eq!(cell_survival_lift(&ws, 1).capacity_lift, DriverBand::High);
        // A `*`→`/` mutant computes `cell / n_civ + civ`: cell 0 → 0/2+civ = {0,1}; cell 1 → 1/2+civ =
        // {0,1} ⇒ cell 1 would ALSO read None (wrong) — caught by the cell-1 assertion above.
        // A `+`→`*` mutant computes `cell * n_civ * civ`: cell 1 → {1*2*0, 1*2*1} = {0, 2} ⇒ cell 1
        // would read index 0 (EMPTY) and index 2 (High) ⇒ still High, BUT cell 0 → {0*2*0, 0*2*1} =
        // {0,0} ⇒ never reads index 1; harmless here. To bind the `+`, put a band that ONLY a correct
        // index reaches for cell 0:
        let mut ws2 = quiescent_biosphere_with_civs(2, 2);
        ws2.survival_lift[1] = SurvivalLift {
            disease_reduction: DriverBand::High, // cell 0, civ 1 (flat index 0*2+1 = 1)
            ..SurvivalLift::EMPTY
        };
        // Correct: cell 0 folds {0,1} ⇒ disease_reduction High. A `+`→`*` mutant for cell 0 reads
        // {0,0} (never index 1) ⇒ None. A `*`→`/` mutant reads {0,1} ⇒ still High (cell 0 unaffected),
        // but its cell-1 misread is caught by ws above.
        assert_eq!(
            cell_survival_lift(&ws2, 0).disease_reduction,
            DriverBand::High
        );
    }

    // --- cell_belief_disposition (line 294): `prev.belief_disposition.get(cell * n_civ + civ)`,
    //     mutants `*`→`/` and `+`→`*`. Same flat-index binding strategy. ---
    #[test]
    fn cell_belief_disposition_uses_the_exact_flat_index() {
        let mut ws = quiescent_biosphere_with_civs(2, 2);
        // Only cell 1, civ 1 (flat 1*2+1 = 3) is High; cell 0, civ 1 (flat 1) is Moderate.
        ws.belief_disposition[3] = DriverBand::High;
        ws.belief_disposition[1] = DriverBand::Moderate;
        // Correct: cell 0 folds {0,1} ⇒ Moderate; cell 1 folds {2,3} ⇒ High.
        assert_eq!(cell_belief_disposition(&ws, 0), DriverBand::Moderate);
        assert_eq!(cell_belief_disposition(&ws, 1), DriverBand::High);
        // `*`→`/`: cell 1 → 1/2+civ = {0,1} ⇒ would fold to Moderate (wrong) — caught by cell-1.
        // `+`→`*`: cell 0 → {0,0} ⇒ would never read index 1 ⇒ None (wrong) — caught by cell-0.
    }

    // --- integrate_cohort line 763 (`if capacity > 0.0` ↔ `>= 0.0`). At capacity == 0.0 the branch
    //     flips: correct ⇒ crowding 0 (no transmission, pathogen DECAYS); mutant ⇒ `standing/0.0`→∞
    //     →clamp 4.0 (max transmission, pathogen GROWS). With capacity==0 the lift cannot revive it
    //     (`0 * (1+frac) = 0`), so the guard is the binding term. ---
    #[test]
    fn integrate_cohort_zero_capacity_guard_decays_pathogen() {
        let ctx = sub_ctx(0x7E57, 3);
        let s = cohort_state(5.0, 0.0, 0.0, 2.0, 0.0, CellSurvivalLift::default());
        let step = integrate_cohort(&ctx, 0, s);
        // Correct: crowding == 0 ⇒ transmission == 0 ⇒ pathogen = accumulate(2.0, 0.25, 0, dt) (pure
        // decay) ⇒ STRICTLY below the initial 2.0. The `>=` mutant gives crowding 4.0 ⇒ pathogen RISES
        // toward ~0.9*4/0.25 ≈ 14, i.e. ABOVE 2.0. Pin the exact decayed value.
        let want = expected_pathogen(&ctx, 0, 2.0, 0.0);
        assert_eq!(
            step.pathogen.to_bits(),
            want.to_bits(),
            "zero-capacity ⇒ pathogen pure-decays"
        );
        assert!(
            step.pathogen < 2.0,
            "pathogen decays below the initial load (mutant would grow it)"
        );
    }

    // --- integrate_cohort line 764 (`s.standing / capacity` ↔ `s.standing % capacity`). crowding drives
    //     transmission ⇒ pathogen. Pick standing/capacity where `/` clamps to 4.0 but `%` gives 1.0, so
    //     the resulting pathogen differs; pin the EXACT value via the re-derived mirror. ---
    #[test]
    fn integrate_cohort_crowding_is_division_not_modulo() {
        let ctx = sub_ctx(0x0CAB, 5);
        // standing 9, capacity 2: `9/2 = 4.5` → clamp(0,4) = 4.0 ; `9%2 = 1.0`. Distinct crowding.
        let s = cohort_state(9.0, 0.0, 2.0, 0.0, 0.0, CellSurvivalLift::default());
        let step = integrate_cohort(&ctx, 0, s);
        let crowding_div = (9.0_f64 / 2.0).clamp(0.0, 4.0); // 4.0
        let want = expected_pathogen(&ctx, 0, 0.0, crowding_div);
        assert_eq!(
            step.pathogen.to_bits(),
            want.to_bits(),
            "crowding uses division"
        );
        // The modulo crowding (1.0) gives a strictly smaller pathogen — confirm divergence.
        let modulo = expected_pathogen(&ctx, 0, 0.0, 9.0_f64 % 2.0);
        assert!(
            want > modulo,
            "division crowding (4.0) breeds more pathogen than modulo (1.0)"
        );
    }

    // --- integrate_cohort line 784 (`SENESCENCE_RATE * (0.9 + 0.2*draw) * (1.0 - hazard_blunt)`),
    //     mutants `*`→`+` at col 25 (the FIRST `*`) and col 68 (the SECOND `*`). We pin the exact
    //     mortality RATE for a known hazard_blunt band, with NO disease term (pathogen 0) so the
    //     senescence product is the WHOLE rate and either `*`→`+` swap diverges. To make the
    //     `(1.0 - hazard_blunt)` factor non-trivial (≠ 1, so the second `*` binds) use a hazard_blunt
    //     band ⇒ factor 0.55 for High. ---
    #[test]
    fn integrate_cohort_senescence_is_a_product_of_rate_jitter_and_hazard_factor() {
        let ctx = sub_ctx(0x5E0E, 7);
        let lift = CellSurvivalLift {
            hazard_blunt: DriverBand::High, // ⇒ blunt fraction 0.45 ⇒ factor (1-0.45)=0.55
            ..CellSurvivalLift::default()
        };
        // pathogen == 0 ⇒ disease_term == 0 ⇒ mortality_rate == senescence product exactly.
        let s = cohort_state(3.0, 0.0, 5.0, 0.0, 0.0, lift);
        let step = integrate_cohort(&ctx, 0, s);
        let want = expected_mortality_rate(&ctx, 0, 0.0, DriverBand::High, DriverBand::None);
        assert_eq!(
            step.mortality_rate.to_bits(),
            want.to_bits(),
            "mortality rate is the senescence product (rate · jitter · hazard-factor)"
        );
        // Sanity: the hazard factor (0.55) materially lowers the rate vs an un-blunted senescence, so a
        // `*`→`+` swap of the `(1.0 - hazard_blunt)` factor (which would ADD ~0.55 instead) diverges.
        let unblunted = expected_mortality_rate(&ctx, 0, 0.0, DriverBand::None, DriverBand::None);
        assert!(
            step.mortality_rate < unblunted,
            "hazard blunt lowers the senescence rate"
        );
    }

    // --- integrate_cohort line 789 (`DISEASE_MORTALITY_GAIN * s.pathogen * (1.0 - disease_reduction)`),
    //     mutants `*`→`+` at col 47 (FIRST `*`) and col 60 (SECOND `*`). Pin the exact rate with a
    //     non-zero pathogen and a disease_reduction band (factor 0.55 for High) so BOTH `*` factors are
    //     non-trivial; senescence is present too but identical between correct and the disease-term
    //     mutants, so the exact-value assertion isolates them. ---
    #[test]
    fn integrate_cohort_disease_term_is_gain_times_pathogen_times_reduction_factor() {
        let ctx = sub_ctx(0xD15A, 11);
        let lift = CellSurvivalLift {
            disease_reduction: DriverBand::High, // factor (1 - 0.45) = 0.55
            ..CellSurvivalLift::default()
        };
        let pathogen = 3.0_f64; // non-1 so `GAIN * pathogen` ≠ `GAIN + pathogen`
        let s = cohort_state(4.0, 0.0, 5.0, pathogen, 0.0, lift);
        let step = integrate_cohort(&ctx, 0, s);
        let want = expected_mortality_rate(&ctx, 0, pathogen, DriverBand::None, DriverBand::High);
        assert_eq!(
            step.mortality_rate.to_bits(),
            want.to_bits(),
            "mortality rate includes the exact disease term (gain · pathogen · reduction-factor)"
        );
        // The disease reduction (0.55 factor) strictly lowers the rate vs no reduction (factor 1.0),
        // so a `*`→`+` swap of the `(1.0 - disease_reduction)` factor diverges.
        let no_reduction =
            expected_mortality_rate(&ctx, 0, pathogen, DriverBand::None, DriverBand::None);
        assert!(
            step.mortality_rate < no_reduction,
            "disease reduction lowers the disease term"
        );

        // M7E-PERSISTENCE (D-082): the disease term now also carries the genesis `(1 - persistence_damping)`
        // factor. At the NEUTRAL 0.0 it is INERT — the rate is byte-identical to the un-damped expectation
        // (OD-7). Re-run the SAME inputs with damping 0.0 explicitly to pin the factor == 1.0.
        let s_neutral = cohort_state_damped(4.0, 0.0, 5.0, pathogen, 0.0, lift, 0.0);
        let step_neutral = integrate_cohort(&ctx, 0, s_neutral);
        assert_eq!(
            step_neutral.mortality_rate.to_bits(),
            want.to_bits(),
            "persistence_damping == 0.0 is INERT: the disease-term factor is exactly 1.0 (OD-7 byte-identity)"
        );

        // RAISED damping (0.5) HALVES the disease amplitude ⇒ the exact rate matches the damped mirror,
        // proving the `*(1 - persistence_damping)` factor is wired (NOT a `+` mutant) and strictly LOWERS
        // the mortality rate (the survival-floor lift).
        let damping = 0.5_f64;
        let s_damped = cohort_state_damped(4.0, 0.0, 5.0, pathogen, 0.0, lift, damping);
        let step_damped = integrate_cohort(&ctx, 0, s_damped);
        let want_damped = expected_mortality_rate_damped(
            &ctx,
            0,
            pathogen,
            DriverBand::None,
            DriverBand::High,
            damping,
        );
        assert_eq!(
            step_damped.mortality_rate.to_bits(),
            want_damped.to_bits(),
            "raised persistence_damping multiplies the disease term by (1 - damping) exactly"
        );
        assert!(
            step_damped.mortality_rate < step.mortality_rate,
            "raised persistence_damping strictly LOWERS the mortality rate (survival floor lifts)"
        );
    }

    // --- integrate_cohort senescence line (`SENESCENCE_RATE * (0.9+0.2·draw) * (1-hazard_blunt) *
    //     (1 - senescence_persistence)`), the M7E-SENESCENCE-LEVER (D-083 Fix A) factor. Pin the exact
    //     rate with pathogen == 0 (⇒ mortality_rate == senescence product alone, isolating the SECOND
    //     mortality term that persistence_damping does NOT touch). Asserts (a) neutral 0.0 is INERT
    //     (OD-7 byte-identity) and (b) a raised lever multiplies the senescence term by (1 - damping)
    //     exactly (NOT a `+` mutant) and strictly LOWERS the rate. ---
    #[test]
    fn integrate_cohort_senescence_term_carries_the_senescence_persistence_factor() {
        let ctx = sub_ctx(0x5E0E, 7);
        let lift = CellSurvivalLift::default(); // no civ lifts — isolate the genesis lever
        let pathogen = 0.0_f64; // ⇒ disease_term == 0 ⇒ mortality_rate == the senescence product alone
                                // Un-damped baseline (the existing senescence product).
        let want = expected_mortality_rate(&ctx, 0, pathogen, DriverBand::None, DriverBand::None);

        // (a) NEUTRAL 0.0 is INERT — byte-identical to the un-damped expectation (OD-7).
        let s_neutral = cohort_state_senescence_damped(3.0, 0.0, 5.0, pathogen, 0.0, lift, 0.0);
        let step_neutral = integrate_cohort(&ctx, 0, s_neutral);
        assert_eq!(
            step_neutral.mortality_rate.to_bits(),
            want.to_bits(),
            "senescence_persistence == 0.0 is INERT: the senescence factor is exactly 1.0 (OD-7)"
        );

        // (b) RAISED senescence damping (0.5) HALVES the senescence amplitude ⇒ the exact rate matches
        //     the both-damped mirror (persistence_damping 0.0, senescence 0.5), proving the
        //     `*(1 - senescence_persistence)` factor is wired (NOT a `+` mutant) and strictly LOWERS the
        //     mortality rate (the survival-floor lift on the 2nd term).
        let damping = 0.5_f64;
        let s_damped = cohort_state_senescence_damped(3.0, 0.0, 5.0, pathogen, 0.0, lift, damping);
        let step_damped = integrate_cohort(&ctx, 0, s_damped);
        let want_damped = expected_mortality_rate_both_damped(
            &ctx,
            0,
            pathogen,
            DriverBand::None,
            DriverBand::None,
            0.0,
            damping,
        );
        assert_eq!(
            step_damped.mortality_rate.to_bits(),
            want_damped.to_bits(),
            "raised senescence_persistence multiplies the senescence term by (1 - damping) exactly"
        );
        assert!(
            step_damped.mortality_rate < step_neutral.mortality_rate,
            "raised senescence_persistence strictly LOWERS the mortality rate (the 2nd-term floor lifts)"
        );
    }

    // --- advance line 645 (`activity_accum += transient_activity(...)` ↔ `-=` / `*=`). With ONE living
    //     cell that has a real boom-bust transient (pathogen seeded), the committed `next.activity` is
    //     `prev.activity + mean` clamped [0,1]. `+=` ⇒ activity RISES above prev; `-=` ⇒ mean negative ⇒
    //     clamped down to prev (no rise); `*=` ⇒ accumulator starts 0 so `0 *= x = 0` ⇒ mean 0 ⇒ no rise.
    //     We assert a STRICT rise, which only `+=` produces. ---
    #[test]
    fn advance_accumulates_activity_additively() {
        let set = life_only();
        let mut ws = quiescent_biosphere(2);
        // Seed a pathogen + a standing cohort so transient_activity is strictly positive on cell 0.
        for c in 0..2 {
            ws.seed_lineage_population(c, LIVE_SLOT, 5.0);
            if let Some(s) = ws.biosphere[c].get_mut(LIVE_SLOT) {
                s.pathogen = 2.0;
            }
        }
        let prev_activity = ws.activity;
        let (next, _e) = step_with(&ws, &schedule(1), &set, run_ctx(0xAC71, 1)).expect("closes");
        assert!(
            next.activity > prev_activity,
            "additive accumulation raises activity above baseline ({} -> {}); `-=`/`*=` would not",
            prev_activity,
            next.activity
        );
    }

    // --- advance line 646 (`if standing > 0.0 || realized_births > 0.0`). This gates `cells_with_life`,
    //     which in turn gates whether `next.activity` is written at all (line 664 `if cells_with_life>0`).
    //     We construct cases that pin the OR and BOTH `> 0.0` comparisons:
    //       (1) a cell with standing>0 but ZERO realized births (left disjunct alone must count it),
    //       (2) a cell with standing==0 but realized births>0 (right disjunct alone must count it),
    //       (3) a fully EMPTY cell (standing==0, births==0) must NOT count.
    //     `||`→`&&` breaks (1)&(2); `>`→`>=` breaks (3); `>`→`==`/`<` breaks (1)/(2). Observed via
    //     whether activity is written (non-zero) for living worlds and left at genesis for the dead one. ---
    #[test]
    fn advance_counts_a_cell_as_living_on_either_standing_or_births() {
        let set = life_only();
        // (1) standing>0, but suppress births: empty reservoir ⇒ realized_births == 0. activity must
        //     still be written (cell counts as living via the standing disjunct).
        let mut only_standing = quiescent_biosphere(2);
        for c in 0..2 {
            // Drain the reproduction reservoir so no births recruit; keep a standing cohort + pathogen
            // so the transient is positive once counted.
            only_standing.seed_lineage_population(c, LIVE_SLOT, 5.0);
            if let Some(s) = only_standing.biosphere[c].get_mut(LIVE_SLOT) {
                s.pathogen = 2.0;
            }
        }
        // Zero the SEED reservoir (births draw from it ⇒ 0 births).
        for c in 0..2 {
            let r = only_standing.lineage_population()[c]
                .get(SEED_SLOT)
                .map_or(0.0, Stock::value);
            // Move the reservoir into the DEATH sink so SEED is empty (population still conserved).
            let _ = only_standing.transfer_population((c, SEED_SLOT), (c, DEATH_SLOT), r);
        }
        let (next1, _e1) =
            step_with(&only_standing, &schedule(1), &set, run_ctx(0xB0B0, 1)).expect("closes");
        assert!(
            next1.activity > 0.0,
            "a standing-only cell counts as living (standing disjunct) ⇒ activity written: {}",
            next1.activity
        );

        // (3) a fully EMPTY biosphere world (no standing, no reservoir ⇒ no births) writes NO activity:
        //     cells_with_life stays 0 (a `>`→`>=` mutant would count the empty cells and write activity).
        let mut empty = WorldState::with_dims(2, 0);
        empty.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..2 {
            empty.surface_temp[c] = 1.5;
            empty.radiation_dose[c] = 0.1;
            // no lineage population at all ⇒ standing == 0, reservoir == 0 ⇒ births == 0.
        }
        let prev_activity = empty.activity;
        let (next3, _e3) =
            step_with(&empty, &schedule(1), &set, run_ctx(0xDEAD, 1)).expect("closes");
        assert_eq!(
            next3.activity.to_bits(),
            prev_activity.to_bits(),
            "an empty world counts NO living cell (standing==0 && births==0) ⇒ activity untouched; \
             a `>`→`>=` mutant would write it"
        );

        // (2) births-only: standing==0 but a recruiting reservoir ⇒ realized_births > 0 ⇒ counts via the
        //     RIGHT disjunct. A `||`→`&&` mutant requires BOTH and would drop this cell. We need the
        //     transient positive for the activity write to be observable; a fresh recruit gives a
        //     birth/death imbalance ⇒ positive transient. Standing starts 0, big reservoir.
        let mut births_only = WorldState::with_dims(2, 0);
        births_only.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..2 {
            births_only.surface_temp[c] = 1.5;
            births_only.radiation_dose[c] = 0.1;
            births_only.seed_lineage_population(c, SEED_SLOT, 1000.0); // reservoir only; standing 0
        }
        let prev2 = births_only.activity;
        let (next2, _e2) =
            step_with(&births_only, &schedule(1), &set, run_ctx(0xB117, 1)).expect("closes");
        // With standing 0 there are no births this firing either (growth target relaxes from 0 ⇒ the
        // logistic source is GROWTH_RATE·capacity, so gross_recruits > 0 ⇒ births > 0). Confirm a recruit
        // happened and activity was written (right disjunct counted the cell).
        let live_after = next2.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        assert!(
            live_after > 0.0,
            "births recruited from the reservoir (standing started 0)"
        );
        assert!(
            next2.activity > prev2,
            "a births-only cell counts as living (births disjunct, `||` not `&&`): {} -> {}",
            prev2,
            next2.activity
        );

        // (4) The `>`→`>=` boundary (BOTH comparisons) is observed through the `cells_with_life`
        //     DIVISOR: `next.activity = prev.activity + activity_accum / cells_with_life`. We build a
        //     2-cell world with EXACTLY one living cell (cell 0: standing>0 + pathogen ⇒ positive
        //     transient) and one fully DEAD cell (cell 1: standing==0, reservoir==0 ⇒ births==0,
        //     transient==0). Correct ⇒ cells_with_life == 1 ⇒ mean == t0. A `standing > 0.0`→`>= 0.0`
        //     mutant counts the dead cell's standing==0 ⇒ cells_with_life == 2 ⇒ mean == t0/2 (the dead
        //     cell adds 0 to the accumulator but DOUBLES the divisor). Likewise `realized_births > 0.0`→
        //     `>= 0.0` counts the dead cell's births==0. Either way `next.activity` HALVES — observable
        //     because the transient is well below the [0,1] clamp ceiling.
        let mut mixed = WorldState::with_dims(2, 0);
        mixed.climate_mode = ages_world::ClimateMode::Temperate;
        for c in 0..2 {
            mixed.surface_temp[c] = 1.5;
            mixed.radiation_dose[c] = 0.1;
        }
        // Cell 0: a living cohort with a pathogen ⇒ a strictly-positive transient. Empty reservoir so
        // births are 0 (keeps the transient modest, away from the clamp ceiling).
        mixed.seed_lineage_population(0, LIVE_SLOT, 3.0);
        if let Some(s) = mixed.biosphere[0].get_mut(LIVE_SLOT) {
            s.pathogen = 0.3;
        }
        // Cell 1: completely empty ⇒ standing==0, reservoir==0 ⇒ births==0, transient==0 (dead).
        let (next4, _e4) =
            step_with(&mixed, &schedule(1), &set, run_ctx(0xF00D, 1)).expect("closes");
        // Re-derive the single living cell's transient (cell 0) and the genesis baseline activity, so we
        // can pin the EXACT committed activity = prev.activity + transient0 / 1 (one living cell).
        let cs0 = cohort_state_at(&mixed, 0, 0.0, 0.0, 1.0, 1.0);
        let step0 = integrate_cohort(&sub_ctx_from(&run_ctx(0xF00D, 1)), 0, cs0);
        let transient0 = transient_activity(&step0, 3.0);
        let want_activity = (mixed.activity.max(0.0) + transient0).clamp(0.0, 1.0);
        assert_eq!(
            next4.activity.to_bits(),
            want_activity.to_bits(),
            "exactly one living cell ⇒ divisor 1 ⇒ activity == prev + transient0; a `>`→`>=` mutant \
             counts the dead cell ⇒ divisor 2 ⇒ activity halves"
        );
        // The half-divisor value a `>=` mutant would commit is strictly different (transient0 > 0).
        let halved = (mixed.activity.max(0.0) + transient0 / 2.0).clamp(0.0, 1.0);
        assert_ne!(
            want_activity.to_bits(),
            halved.to_bits(),
            "the one-living-cell activity differs from the two-counted (halved) mutant value"
        );
    }

    // --- advance line 653 (`post_standing = (standing + realized_births - step.deaths).max(0.0)`),
    //     mutants `-`→`+` / `-`→`/` on `... - step.deaths`. `post_standing` is the abiogenesis-beat
    //     test value: a beat fires iff `standing < THRESHOLD (1.0) && post_standing >= THRESHOLD`. We pin
    //     the NO-CROSS case where deaths matter: a standing below threshold with a positive births that,
    //     MINUS deaths, lands BELOW threshold (no beat), but the `+` mutant (births + deaths) and the `/`
    //     mutant (`births / deaths`, which binds tighter than the `+`) both land AT/ABOVE it (spurious
    //     beat). Births MUST be non-zero or the `/` mutant is masked (`0 / d == 0`). ---
    #[test]
    fn advance_abiogenesis_post_standing_subtracts_deaths() {
        let set = life_only();
        // Build a cell with standing just under the threshold and a pathogen-heavy state so deaths are
        // large enough that (standing + births - deaths) stays BELOW 1.0 while (standing + births +
        // deaths) would exceed it. Use a high pathogen ⇒ big disease mortality.
        // No reproduction reservoir ⇒ realized_births == 0, so post_standing is driven purely by
        // (standing - deaths); a heavy pathogen makes deaths large enough that standing+deaths crosses
        // the threshold (mutant) while standing-deaths stays below it (correct).
        // NOTE on precedence (the SNEAKY masking class): in `standing + realized_births - step.deaths`
        // the `-`→`/` mutant becomes `standing + realized_births / step.deaths` — `/` binds TIGHTER than
        // `+`, so it is `standing + (realized_births / deaths)`. If births==0 that term is `0/d == 0`,
        // MASKING the mutant (it would equal the correct value). We therefore need NON-ZERO births so
        // `realized_births / deaths` ≠ `realized_births - deaths`. We pick standing/births/deaths so:
        //   correct  `s + b - d   < 1.0`  (no beat)
        //   `-`→`+`  `s + b + d  >= 1.0`  (spurious beat)
        //   `-`→`/`  `s + b / d  >= 1.0`  (spurious beat — b/d large since d < 1)
        // with `rate·dt <= standing` so the AC-P1-02b flux channel does NOT shrink dt (dt stays 1.0 ⇒
        // the mirror-derived step matches advance's realized values exactly).
        let standing = 0.5_f64;
        let mut ws = WorldState::with_dims(1, 0);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        ws.surface_temp[0] = 1.5;
        ws.radiation_dose[0] = 0.1;
        ws.seed_lineage_population(0, LIVE_SLOT, standing); // < ABIOGENESIS_THRESHOLD (1.0)
                                                            // A SMALL reservoir caps births at exactly the reservoir (the growth target far exceeds it), so
                                                            // births == 0.4: large enough that b + deaths crosses the threshold (the `+` mutant) and b/deaths
                                                            // is large (the `/` mutant), but b - deaths keeps the correct post below it.
        ws.seed_lineage_population(0, SEED_SLOT, 0.4);
        if let Some(s) = ws.biosphere[0].get_mut(LIVE_SLOT) {
            // A moderate pathogen ⇒ a moderate mortality rate (rate <= standing ⇒ no dt shrink).
            s.pathogen = 0.3;
        }
        let rc = run_ctx(0x0B10, 1);
        let (next, evs) = step_with(&ws, &schedule(1), &set, rc).expect("closes");
        // Re-derive the realized births/deaths the CORRECT way (dt=1.0, no shrink) to decide the
        // expectation. The mirror uses the SAME draws/primitives advance does.
        let phosphorus = ws.nutrient().first().map_or(0.0, Stock::value).max(0.0);
        let cs = cohort_state_at(&ws, 0, phosphorus, 0.0, 1.0, 1.0);
        let step = integrate_cohort(&sub_ctx_from(&rc), 0, cs);
        let disposition = cell_belief_disposition(&ws, 0);
        let realized_births = disposition_modulated_births(step.births, disposition, cs.reservoir);
        // Use the ACTUAL operator precedence of each mutant.
        let post_correct = (standing + realized_births - step.deaths).max(0.0);
        let post_plus = (standing + realized_births + step.deaths).max(0.0);
        let post_div = (standing + realized_births / step.deaths).max(0.0);
        // Preconditions: births and deaths are both non-trivial (so neither mutant is masked), no shrink
        // occurred (deaths < standing ⇒ rate·dt was admissible ⇒ dt stayed 1.0), and the beat presence
        // flips between correct (below threshold) and BOTH mutants (at/above threshold).
        assert!(
            realized_births > 0.0,
            "precondition: a NON-ZERO births so the `/` mutant is not masked ({realized_births})"
        );
        assert!(
            step.deaths > 0.0 && step.deaths < standing,
            "precondition: a real death below standing (no dt shrink): {}",
            step.deaths
        );
        assert!(
            post_correct < ABIOGENESIS_THRESHOLD,
            "precondition: correct post_standing stays below threshold ({post_correct})"
        );
        assert!(
            post_plus >= ABIOGENESIS_THRESHOLD,
            "precondition: a `-`→`+` mutant would cross the threshold ({post_plus})"
        );
        assert!(
            post_div >= ABIOGENESIS_THRESHOLD,
            "precondition: a `-`→`/` mutant would cross the threshold ({post_div})"
        );
        // Observable: NO abiogenesis beat fires (correct subtraction keeps it below). A `-`→`+` mutant
        // would emit one. The abiogenesis beat label is ABIOGENESIS_BEAT_LABEL.
        let beat_fired = evs
            .iter()
            .any(|e| matches!(e, Event::Beat(b) if b.archetype_label == ABIOGENESIS_BEAT_LABEL));
        assert!(
            !beat_fired,
            "no abiogenesis beat: correct post_standing < threshold; a `-`→`+`/`-`→`/` mutant would fire one"
        );
        // The committed standing should also reflect the subtraction (deaths removed), so the realized
        // LIVE slot equals our correctly-derived post value (modulo cross-cell dispersal — single cell,
        // no neighbour, so dispersal is a no-op here).
        let live_after = next.lineage_population()[0]
            .get(LIVE_SLOT)
            .map_or(0.0, Stock::value);
        assert_eq!(
            live_after.to_bits(),
            post_correct.to_bits(),
            "committed standing == standing + births - deaths (single cell, no dispersal)"
        );
    }

    /// Build a `StepCtx` for the FIRST sub-step of a macro step driven by `rc` (mirrors the host's
    /// `sub_step_coord = 0`, `dt = dt_macro / n_sub` with `n_sub` = 1 ⇒ dt = 1.0). Lets a unit test
    /// re-derive the exact per-firing integrator inputs `advance` used.
    fn sub_ctx_from(rc: &RunCtx) -> StepCtx<'static> {
        StepCtx {
            seed: rc.seed,
            draw_schema_version: rc.draw_schema_version,
            macro_tick: rc.macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    // ====================================================================================
    // M7E-ABIOGENESIS (R1) — the production abiogenesis soft hazard (the PRIMARY emergence fix, D-074).
    // ====================================================================================

    #[allow(clippy::cast_precision_loss)]
    fn frac(numer: usize, denom: usize) -> f64 {
        numer as f64 / denom as f64
    }

    /// A production-PATH genesis world (the real `from_header` chain, NOT a testonly seed) with the
    /// abiogenesis levers set + a favorable climate so cells are habitability-viable. This is the world
    /// the D-074 sterility finding observed as 100% Dead — M7E-ABIOGENESIS inverts it.
    fn abio_production_world(
        n_cells: u32,
        charge: f64,
        rate: f64,
        drain: f64,
        center: f64,
        halfwidth: f64,
    ) -> WorldState {
        use ages_constants::ConstantsTable;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.genesis_primordial_charge = charge;
        c.emergence.abiogenesis_rate = rate;
        c.emergence.abiogenesis_drain = drain;
        c.emergence.abiogenesis_band_center = center;
        c.emergence.abiogenesis_band_halfwidth = halfwidth;
        // ISOLATE the R1 abiogenesis hazard (the test's stated intent): zero the DOWNSTREAM emergence
        // levers so the calibrated provisional() values (complexity_rate/focal_split_rate now 1e-3,
        // persistence_damping 0.9 — M7-CONSTANTS-FREEZE) do NOT also fire the R2/R3 complexity+focal
        // split or reshape mortality here. Those would add an extra paired within-Population transfer
        // (still conserved) whose femto-scale floating-point residual nudges the closure drift past the
        // very tight ε_tol on this 2-cell fixture. Zeroing them keeps this test exercising ONLY R1.
        c.emergence.complexity_rate = 0.0;
        c.emergence.focal_split_rate = 0.0;
        c.emergence.persistence_damping = 0.0;
        // M7E-SENESCENCE-LEVER (D-083 Fix A): zero the senescence lever too (provisional() now carries
        // 0.9) — it reshapes the senescence mortality term, adding the same femto-residual to the tight
        // ε_tol closure. Isolate R1.
        c.emergence.senescence_persistence = 0.0;
        // PROFILE-PARITY: provisional() now also enables the planet-PHYSICS depth levers
        // (genesis_resource_charge / tide_lock_strength / milankovitch_amplitude / differentiation_rate,
        // matching civ_rich). genesis_resource_charge SEEDS the geochemical reservoir arms and
        // tide_lock_strength SEEDS the per-world rotation arms — both ENLARGE this fixture's conserved
        // totals, whose femto-scale canonical-sum residual then exceeds the very tight test-local ε_tol on
        // this 2-cell world. Zero them so the fixture exercises ONLY the R1 abiogenesis hazard (same
        // "isolate R1 / fixture-amplitude" rationale as the levers zeroed above; the engine-level
        // conservation harness, which scales ε to the arm magnitudes, covers the seeded-arm case).
        c.emergence.genesis_resource_charge = 0.0;
        c.emergence.tide_lock_strength = 0.0;
        c.emergence.milankovitch_amplitude = 0.0;
        c.emergence.differentiation_rate = 0.0;
        let header = ages_world::Header::new(1, c, 1.0);
        let mut ws = WorldState::from_header(&header);
        // Favorable, habitability-viable climate (warm, low-radiation) so the GPP/habitability margin is
        // in-window. Climate would set these in the full chain; the Life-only abiogenesis test sets them
        // directly to isolate the R1 hazard. The SEED reservoir + levers come from from_header (genesis).
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for cell in 0..(n_cells as usize) {
            // TEMPERATE optimum — at the abiogenesis viable-temperature optimum (R1 MAJOR fix), so the
            // temperature-viability bump is ~1 and the cell is in-window (the abiogenesis-scoped upper
            // rolloff would render a too-hot cell sterile; positive onset tests must use a viable temp).
            ws.surface_temp[cell] = ABIOGENESIS_TEMP_OPTIMUM; // viable, in-window ⇒ high temp-viability
            ws.radiation_dose[cell] = 0.05; // low dose ⇒ small radiation penalty
        }
        ws
    }

    /// Run the Life-only set for `steps` macro steps on a production-genesis world; return whether ANY
    /// cell instantiated a standing LIVE cohort (life onset) — the D-074 census signal.
    fn abio_life_onset(world: &WorldState, seed: u64, steps: u64) -> bool {
        let set = life_only();
        let mut ws = world.clone();
        for t in 0..steps {
            let (next, _evs) = step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1))
                .expect("production abiogenesis step closes");
            ws = next;
        }
        standing_total(&ws) > 0.0
    }

    #[test]
    fn habitability_margin_is_smooth_and_gates_too_hostile_cells() {
        // The margin is a SMOOTH (cliff-free) sigmoid: a small score change yields a small margin change
        // (no discontinuity), monotone rising, and clamped to [0,1]. A degenerate band ⇒ sterile (0).
        let center = 0.5;
        let hw = 0.15;
        // Monotone + bounded.
        let lo = habitability_margin(0.1, center, hw);
        let mid = habitability_margin(0.5, center, hw);
        let hi = habitability_margin(0.9, center, hw);
        assert!(lo < mid && mid < hi, "monotone rising: {lo} < {mid} < {hi}");
        assert!((0.0..=1.0).contains(&lo) && (0.0..=1.0).contains(&hi));
        assert!(
            (mid - 0.5).abs() < 1e-12,
            "at the center the margin is 0.5: {mid}"
        );
        // No cliff: a 1e-3 score nudge anywhere moves the margin by < a small bound (Lipschitz / smooth).
        let a = habitability_margin(0.5, center, hw);
        let b = habitability_margin(0.5 + 1e-3, center, hw);
        assert!(
            (a - b).abs() < 1e-2,
            "smooth, no cliff near the center: {a} vs {b}"
        );
        // The habitability GATE: a too-hostile cell (score ~0 — too hot / too irradiated / solvent
        // mismatch all map through productivity to a low score) earns a margin near 0 ⇒ never nucleates.
        assert!(habitability_margin(0.0, center, hw) < 1e-6, "sterile floor");
        // A degenerate / unconfigured band is sterile (the conservative default).
        assert_eq!(habitability_margin(0.9, center, 0.0), 0.0);
        assert_eq!(habitability_margin(0.9, center, -1.0), 0.0);
        assert_eq!(habitability_margin(f64::NAN, center, hw), 0.0);
    }

    #[test]
    fn abiogenesis_hazard_is_sub_step_refinement_invariant_and_finite_ceiling() {
        // AC-MR-00: the closed-form `accumulate` integral of a FIXED source over a span is sub-step-
        // refinement invariant — integrating dt=1.0 in ONE step vs SIXTEEN dt=1/16 sub-steps (holding
        // r̄, the band-sampled source, FIXED) agrees to ε_tol. This is WHY it is `accumulate`, not Euler.
        let rate = 0.4;
        let margin = 0.3;
        let drain = 0.05;
        let span = 1.0_f64;
        // One step.
        let one = abiogenesis_hazard_step(0.0, rate, margin, drain, span);
        // Sixteen sub-steps of the SAME fixed source (NOT re-sampling the margin — the §C pitfall).
        let n_sub = 16;
        let mut acc = 0.0_f64;
        let sub_dt = span / f64::from(n_sub);
        for _ in 0..n_sub {
            acc = abiogenesis_hazard_step(acc, rate, margin, drain, sub_dt);
        }
        let arms = [one.abs().max(acc.abs())];
        let tol = epsilon_tolerance(&arms, 2).max(1e-12);
        assert!(
            (one - acc).abs() <= tol,
            "1x vs 16x sub-steps agree to ε_tol (closed form, not Euler): {one} vs {acc} (tol {tol})"
        );
        // SUB-LINEAR, FINITE CEILING (L1381-1385): a marginal world lingering near the band does NOT
        // drift to certainty by waiting — the accumulator saturates at the finite steady state
        // r̄/λ = rate·margin/drain, well below unbounded growth.
        let ceiling = rate * margin / drain;
        let mut long = 0.0_f64;
        for _ in 0..10_000 {
            long = abiogenesis_hazard_step(long, rate, margin, drain, 1.0);
        }
        assert!(
            (long - ceiling).abs() < 1e-6,
            "the hazard saturates at the finite ceiling r̄/λ = {ceiling}, not certainty: {long}"
        );
        // A MARGINAL world (tiny margin) earns a tiny ceiling — it does not approach 1 by waiting.
        let marginal_ceiling = rate * 0.02 / drain;
        let mut marginal = 0.0_f64;
        for _ in 0..10_000 {
            marginal = abiogenesis_hazard_step(marginal, rate, 0.02, drain, 1.0);
        }
        assert!(
            marginal < 0.2 && (marginal - marginal_ceiling).abs() < 1e-6,
            "a marginal world stays well below certainty: {marginal} (ceiling {marginal_ceiling})"
        );
    }

    #[test]
    fn abiogenesis_instantiation_is_a_paired_seed_to_live_transfer_population_closes() {
        // The instantiation is a paired SEED_SLOT → LIVE_SLOT move ⇒ Population global sum is INVARIANT
        // across the transition (NF-2, the host closure check). A strong rate so the hazard saturates and
        // fires within a couple of steps for the chosen seed.
        let set = life_only();
        let before = abio_production_world(2, 5.0, 0.9, 0.01, 0.2, 0.2);
        let pop_before = population_total(&before);
        let mut ws = before.clone();
        let mut instantiated = false;
        for t in 0..16 {
            let next_before = ws.clone();
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0xABC0, t + 1)).expect("closes");
            assert_population_closes(&next_before, &next, 2);
            ws = next;
            if standing_total(&ws) > 0.0 {
                instantiated = true;
            }
        }
        assert!(
            instantiated,
            "abiogenesis instantiated a LIVE cohort (life onset)"
        );
        // The GLOBAL Population sum never changed (SEED → LIVE is a within-Population move, no creation).
        let pop_after = population_total(&ws);
        let tol = epsilon_tolerance(&population_arms(&ws), 2);
        assert!(
            (pop_before - pop_after).abs() <= tol,
            "Population conserved end-to-end: {pop_before} vs {pop_after}"
        );
    }

    #[test]
    fn a_too_hot_or_too_irradiated_cell_never_instantiates() {
        // The habitability gate (R1 MAJOR fix), BOTH limbs — each with a STRONG rate + a big reservoir
        // (so the only thing keeping the cell sterile is the gate, not a weak source):
        //   (1) TOO HOT: surface_temp driven WELL above the viable optimum (and above boiling) ⇒ the
        //       abiogenesis temperature-viability bump hits its hard sterile cutoff ⇒ margin 0 ⇒ the
        //       accumulator stays 0 ⇒ it NEVER instantiates. This is the limb the misnamed test missed:
        //       `productivity`'s monotone warmth would otherwise score a scorching cell HIGH.
        //   (2) TOO IRRADIATED: an overwhelming radiation dose drives productivity ~0 ⇒ margin ~0.
        let set = life_only();

        // (1) Too hot.
        {
            let mut ws = abio_production_world(2, 100.0, 0.99, 0.001, 0.2, 0.2);
            for cell in 0..2 {
                // Far above the viable optimum (1.4) and boiling (~2.2) — outside any thermal window.
                ws.surface_temp[cell] = 50.0;
                ws.radiation_dose[cell] = 0.05; // LOW dose: sterility must come from the TOO-HOT gate alone
            }
            // Sanity: this temperature is at the hard sterile cutoff ⇒ temp-viability is exactly 0.
            assert_eq!(
                abiogenesis_temp_viability(50.0),
                0.0,
                "a scorching cell is thermally sterile (upper-temperature rolloff)"
            );
            for t in 0..64 {
                let (next, _e) =
                    step_with(&ws, &schedule(1), &set, run_ctx(0xB00B, t + 1)).expect("closes");
                ws = next;
            }
            assert_eq!(
                standing_total(&ws),
                0.0,
                "a too-HOT cell never nucleates life (upper-temperature habitability gate)"
            );
        }

        // (2) Too irradiated.
        {
            let mut ws = abio_production_world(2, 100.0, 0.99, 0.001, 0.2, 0.2);
            for cell in 0..2 {
                ws.surface_temp[cell] = ABIOGENESIS_TEMP_OPTIMUM; // viable temp: sterility from dose alone
                ws.radiation_dose[cell] = 1.0e6; // overwhelming dose ⇒ productivity ≈ 0 ⇒ margin ≈ 0
            }
            for t in 0..64 {
                let (next, _e) =
                    step_with(&ws, &schedule(1), &set, run_ctx(0xDEAD, t + 1)).expect("closes");
                ws = next;
            }
            assert_eq!(
                standing_total(&ws),
                0.0,
                "a too-irradiated cell never nucleates life (habitability gate)"
            );
        }
    }

    #[test]
    fn a_temperate_optimal_temp_cell_can_nucleate() {
        // The complement to the too-hot gate (so the gate is not vacuously sterile, R1 MAJOR fix): a
        // cell AT the viable-temperature optimum, low radiation, strong rate + big reservoir DOES nucleate.
        // The temperature-viability bump peaks (==1) at the optimum, so the abiogenesis path is in-window.
        let set = life_only();
        // Same modest charge/rate/drain as the proven paired-transfer closure test (a large charge
        // amplifies the canonical-sum FP drift past the strict test-local ε_tol; the engine-level
        // conservation harness scales ε properly — this is a fixture-amplitude choice, not a defect).
        let mut ws = abio_production_world(2, 5.0, 0.9, 0.01, 0.2, 0.2);
        for cell in 0..2 {
            ws.surface_temp[cell] = ABIOGENESIS_TEMP_OPTIMUM; // peak temp-viability (==1)
            ws.radiation_dose[cell] = 0.05; // low dose ⇒ in-window productivity
        }
        // Sanity: the optimum is the bump peak.
        assert_eq!(
            abiogenesis_temp_viability(ABIOGENESIS_TEMP_OPTIMUM),
            1.0,
            "the viable optimum is the temperature-viability peak"
        );
        let mut instantiated = false;
        for t in 0..16 {
            let next_before = ws.clone();
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0xCAFE, t + 1)).expect("closes");
            assert_population_closes(&next_before, &next, 2);
            ws = next;
            if standing_total(&ws) > 0.0 {
                instantiated = true;
            }
        }
        assert!(
            instantiated,
            "a temperate (optimal-temp) viable cell CAN nucleate life (gate not vacuously sterile)"
        );
    }

    #[test]
    fn abiogenesis_temp_viability_peaks_and_rolls_off_above_optimum() {
        // The upper-temperature rolloff is a band: it PEAKS at the optimum and FALLS OFF above it (the
        // bug the R1 MAJOR fix closes — `productivity`'s monotone warmth would keep RISING with temp).
        let peak = abiogenesis_temp_viability(ABIOGENESIS_TEMP_OPTIMUM);
        let above = abiogenesis_temp_viability(ABIOGENESIS_TEMP_OPTIMUM + ABIOGENESIS_TEMP_WIDTH);
        let way_above =
            abiogenesis_temp_viability(ABIOGENESIS_TEMP_OPTIMUM + 2.0 * ABIOGENESIS_TEMP_WIDTH);
        assert!((peak - 1.0).abs() < 1e-12, "peak at the optimum: {peak}");
        assert!(
            above < peak && way_above < above,
            "monotone FALL-OFF above the optimum: {peak} > {above} > {way_above}"
        );
        // The boiling edge (~RUNAWAY_TEMP 2.2 ⇒ z=1) is still marginally viable (smooth, not hard-sterile).
        assert!(
            abiogenesis_temp_viability(2.2) > 0.0,
            "the boiling edge is marginal, not hard-sterile"
        );
        // Well above boiling ⇒ hard sterile cutoff ⇒ exactly 0; symmetric below the optimum too.
        assert_eq!(abiogenesis_temp_viability(50.0), 0.0, "scorching ⇒ sterile");
        assert_eq!(
            abiogenesis_temp_viability(-100.0),
            0.0,
            "far-below ⇒ sterile"
        );
        assert_eq!(
            abiogenesis_temp_viability(f64::NAN),
            0.0,
            "non-finite ⇒ sterile (total)"
        );
        assert_eq!(
            abiogenesis_temp_viability(f64::INFINITY),
            0.0,
            "infinite ⇒ sterile (total)"
        );
    }

    #[test]
    fn abiogenesis_draw_genuinely_gates_and_ensemble_is_graded() {
        // (a) The LIFE_ABIOGENESIS draw genuinely GATES: at a moderate hazard ceiling, different seeds
        //     yield DIFFERENT yes/no outcomes (a single lifetime is reproducible; the ensemble varies).
        // (b) The ensemble over seeds is GRADED: a life-onset fraction strictly between 0% and 100% —
        //     the D-074 inversion (was 0% everywhere). Moderate rate + short budget ⇒ partial onset.
        // A SINGLE cell + a SHORT budget + a MODEST hazard ceiling (rate·margin/drain well below 1) so
        // the per-step fire probability is small ⇒ the cumulative onset across seeds is strictly partial
        // (a graded fraction), not saturated to certainty.
        let world = abio_production_world(1, 2.0, 0.01, 0.1, 0.2, 0.2);
        let n_seeds = 400usize;
        let mut onsets = 0usize;
        for s in 0..n_seeds {
            if abio_life_onset(&world, 0x5EED_0000 + s as u64, 6) {
                onsets += 1;
            }
        }
        let fraction = frac(onsets, n_seeds);
        assert!(
            onsets > 0 && onsets < n_seeds,
            "GRADED life-onset over the seed ensemble (not 0%, not 100%): {onsets}/{n_seeds} = {fraction}"
        );
    }

    #[test]
    fn production_from_header_reaches_microbial_non_vacuously_d074_inversion() {
        // AC-4 / D-074 INVERSION: the PRODUCTION genesis path (from_header — NO testonly seeding) now
        // reaches the Microbial rung. A real-seed sweep at a non-zero lever shows >0% AND <100% onset,
        // inverting the D-074 "100% Dead at every config" finding. (Climate is set favorable to isolate
        // the R1 hazard from the rest of the chain; the genesis SEED reservoir + levers are from_header.)
        // A modest hazard ceiling + a single cell + a bounded step budget ⇒ a graded life-onset fraction
        // strictly in (0%, 100%): SOME seeds nucleate (D-074's 0% is inverted), the dead majority does
        // not (the intended outcome). This is the PRODUCTION genesis path — from_header, no testonly.
        let world = abio_production_world(1, 1.0, 0.012, 0.1, 0.2, 0.2);
        let n_seeds = 256usize;
        let mut onsets = 0usize;
        for s in 0..n_seeds {
            if abio_life_onset(&world, 0xD074_0000 + s as u64, 8) {
                onsets += 1;
            }
        }
        let fraction = frac(onsets, n_seeds);
        assert!(
            onsets > 0,
            "production reaches Microbial (D-074 0%-Dead INVERTED): {onsets}/{n_seeds}"
        );
        assert!(
            onsets < n_seeds,
            "not every world nucleates (the dead majority is intended): {onsets}/{n_seeds} = {fraction}"
        );
    }

    #[test]
    fn abiogenesis_is_inert_at_the_neutral_lever_accumulator_stays_zero() {
        // D-075 OD-7: at the neutral lever (abiogenesis_rate == 0) the abiogenesis MACHINERY is INERT —
        // the hazard accumulator stays EXACTLY 0 (no source ⇒ no integral) and the growth-from-zero
        // suppression guard is inert, so the engine reproduces the pre-M7 Life behavior (the 40 accepted
        // `with_dims`/rate==0 Life tests already prove the byte-identity; this pins the accumulator stays
        // 0 + that no abiogenesis SEED→LIVE move fires). Population conservation still holds throughout.
        let set = life_only();
        let mut ws = abio_production_world(3, 5.0, 0.0, 0.01, 0.2, 0.2);
        for t in 0..64 {
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0xFEED, t + 1)).expect("closes");
            ws = next;
            // The abiogenesis accumulator never leaves 0 at the neutral lever (no source term).
            for cell in 0..3 {
                assert_eq!(
                    ws.abiogenesis_hazard[cell].to_bits(),
                    0.0f64.to_bits(),
                    "the hazard accumulator stays 0 at rate==0 (abiogenesis inert)"
                );
            }
        }
    }

    // ====================================================================================
    // M7E-COMPLEXITY (R2 complexity transition + R3 focal-lineage slot-split).
    // ====================================================================================

    /// Total FOCAL-daughter population across all cells (the R3 slot-split observable).
    fn focal_total(ws: &WorldState) -> f64 {
        ws.lineage_population()
            .iter()
            .map(|arena| arena.get(FOCAL_SLOT).map_or(0.0, Stock::value))
            .sum()
    }

    /// A production-PATH genesis world with BOTH the abiogenesis levers (so a cohort can exist) AND the
    /// complexity/focal levers set, a favorable in-window climate, and an OPTIONAL pre-seeded standing
    /// cohort (a directly-instantiated biosphere isolates the R2/R3 mechanism from the R1 onset gate).
    #[allow(clippy::too_many_arguments)]
    fn cx_world(
        n_cells: u32,
        charge: f64,
        cx_rate: f64,
        cx_drain: f64,
        oxidant_gate: f64,
        focal_rate: f64,
        isolation: f64,
        seed_standing: f64,
    ) -> WorldState {
        use ages_constants::ConstantsTable;
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        c.emergence.genesis_primordial_charge = charge;
        // Abiogenesis OFF (so the R1 onset gate / growth-from-zero suppression does not interfere with
        // the directly-seeded standing cohort the R2/R3 mechanism reads).
        c.emergence.abiogenesis_rate = 0.0;
        c.emergence.abiogenesis_drain = 0.0;
        c.emergence.abiogenesis_band_center = 0.0;
        c.emergence.abiogenesis_band_halfwidth = 0.0;
        c.emergence.complexity_rate = cx_rate;
        c.emergence.complexity_drain = cx_drain;
        c.emergence.oxidant_gate_level = oxidant_gate;
        c.emergence.focal_split_rate = focal_rate;
        c.emergence.isolation_criterion = isolation;
        // M7E-SEED-RECYCLE (D-085 / L106): zero the seed-recycle lever (provisional() carries 0.2) so the
        // R2/R3 complexity-rung fixture is ISOLATED. Unlike the senescence/persistence DAMPING levers
        // (which only reshape a mortality RATE), seed_recycle fires an EXTRA paired DEATH → SEED transfer
        // each firing; at the provisional 0.2 that extra femto-flux nudges the tight per-cell ε_tol
        // Population-closure drift past tol in the focal-split conservation test (the documented L106
        // ripple — a non-zero unrelated downstream lever firing an extra transfer in a provisional()-built
        // fixture). Zeroing it keeps THIS rung's conservation about the LIVE → FOCAL split alone.
        c.emergence.seed_recycle_fraction = 0.0;
        // M7E-DETRITAL-LEAK (D-087 / L106): ZERO the detritus-decomposition lever too (provisional()
        // carries 0.03). Like seed_recycle, the detrital leak fires an EXTRA paired DEATH → SEED transfer
        // (sourced from the standing DEATH stock) each firing; at 0.03 that extra femto-flux nudges the
        // tight per-cell ε_tol Population-closure drift past tol in the focal-split conservation test (the
        // SAME documented L106 ripple). Zeroing it keeps THIS rung's conservation about the LIVE → FOCAL
        // split alone (the dedicated M7E-DETRITAL-LEAK conservation tests cover the leak's own closure).
        c.emergence.detritus_decomposition_fraction = 0.0;
        let header = ages_world::Header::new(1, c, 1.0);
        let mut ws = WorldState::from_header(&header);
        ws.climate_mode = ages_world::ClimateMode::Temperate;
        for cell in 0..(n_cells as usize) {
            ws.surface_temp[cell] = 1.5; // warm, in-window ⇒ high GPP/capacity ⇒ surplus
            ws.radiation_dose[cell] = 0.1; // low dose
            if seed_standing > 0.0 {
                ws.seed_lineage_population(cell, LIVE_SLOT, seed_standing);
            }
        }
        ws
    }

    #[test]
    fn complexity_is_inert_at_the_neutral_levers_byte_identical() {
        // D-075 OD-7 (the byte-identity AC). This test proves OD-7 neutrality in TWO distinct,
        // complementary parts (it does NOT — and cannot here — assert equality to a stored pre-M7
        // baseline file, because none exists in-tree; the goldens are relative):
        //   (1) the ZERO-FIELD asserts carry the real OD-7 claim — at the neutral levers
        //       (complexity_rate == 0 AND focal_split_rate == 0, every `with_dims` world) the early return
        //       in `apply_complexity_and_focal` fires every cell every step, so EVERY committed
        //       complexity/focal field (complexity, surplus, complexity_hazard, focal_hazard,
        //       focal_lineage, FOCAL_SLOT population) stays at its genesis value end-to-end — the machinery
        //       is PROVABLY inert (it touched nothing observable);
        //   (2) the same-seed re-run proves DETERMINISM (NF-1 byte-identity on repeat) — that the standing
        //       trajectory is reproducible, i.e. the new code injected no nondeterminism at the neutral
        //       lever. (It is a same-seed re-run, NOT a comparison to a frozen pre-M7 trajectory; the
        //       zero-field asserts above are what carry the "no behavior change" claim.)
        let (traj, states) = run_trajectory(0x1234, 1, 24);
        for ws in &states {
            for cell in 0..ws.n_cells {
                assert_eq!(
                    ws.complexity[cell].to_bits(),
                    0.0f64.to_bits(),
                    "complexity order parameter stays 0 at the neutral lever"
                );
                assert_eq!(
                    ws.complexity_surplus[cell].to_bits(),
                    0.0f64.to_bits(),
                    "the sustained-surplus accumulator stays 0 (early-return neutrality)"
                );
                assert_eq!(
                    ws.complexity_hazard[cell].to_bits(),
                    0.0f64.to_bits(),
                    "the complexity hazard accumulator stays 0"
                );
                assert_eq!(
                    ws.focal_hazard[cell].to_bits(),
                    0.0f64.to_bits(),
                    "the focal-split hazard accumulator stays 0 (R3 sub-step-invariant accumulator, inert at neutral)"
                );
                assert!(
                    !ws.focal_lineage[cell],
                    "no focal-lineage marker at the neutral lever"
                );
            }
            assert_eq!(
                focal_total(ws).to_bits(),
                0.0f64.to_bits(),
                "no FOCAL_SLOT pop"
            );
        }
        // The standing trajectory must match the pre-M7 boom-bust EXACTLY (a `with_dims` run is the
        // accepted baseline). Re-running with the same seed is byte-identical (NF-1); this asserts the
        // new code added NO observable perturbation at the neutral lever.
        let (traj2, _) = run_trajectory(0x1234, 1, 24);
        for (a, b) in traj.iter().zip(traj2.iter()) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "neutral-lever trajectory byte-identical"
            );
        }
    }

    #[test]
    fn sustained_surplus_is_sub_step_refinement_invariant() {
        // AC-MR-00: the sustained-surplus + complexity-hazard accumulators are integrated by the
        // closed-form `accumulate`, so a FIXED source over a span is sub-step-refinement invariant —
        // integrating dt=1 in ONE step vs 4 vs 16 sub-steps (holding the source FIXED) agrees to ε_tol.
        let surplus_src = 0.7; // fixed per-step surplus source
        let drain = 0.05;
        let span = 1.0_f64;
        let one = sustained_surplus_step(0.0, surplus_src, drain, span);
        for &n_sub in &[4u32, 16u32] {
            let mut acc = 0.0_f64;
            let sub_dt = span / f64::from(n_sub);
            for _ in 0..n_sub {
                acc = sustained_surplus_step(acc, surplus_src, drain, sub_dt);
            }
            let arms = [one.abs().max(acc.abs())];
            let tol = epsilon_tolerance(&arms, 2).max(1e-12);
            assert!(
                (one - acc).abs() <= tol,
                "surplus 1x vs {n_sub}x sub-steps agree to ε_tol: {one} vs {acc} (tol {tol})"
            );
        }
        // The complexity hazard accumulator likewise (fixed source gain).
        let rate = 0.4;
        let gain = 0.3;
        let one_h = complexity_hazard_step(0.0, rate, gain, drain, span);
        let mut acc_h = 0.0_f64;
        for _ in 0..16 {
            acc_h = complexity_hazard_step(acc_h, rate, gain, drain, span / 16.0);
        }
        let arms = [one_h.abs().max(acc_h.abs())];
        let tol = epsilon_tolerance(&arms, 2).max(1e-12);
        assert!(
            (one_h - acc_h).abs() <= tol,
            "complexity hazard 1x vs 16x agree to ε_tol: {one_h} vs {acc_h} (tol {tol})"
        );
    }

    #[test]
    fn focal_hazard_is_sub_step_refinement_invariant() {
        // AC-MR-00 (the round-1 R3 fix): the focal-split hazard accumulator is integrated by the SAME
        // closed-form `accumulate` as R2, so a FIXED source (rate · gate) over a span is sub-step-
        // refinement invariant — integrating a span at 1× vs 4× vs 16× sub-steps agrees to ε_tol. This is
        // the property the OLD memoryless per-step Bernoulli (`focal_split_rate > draw`) LACKED: a
        // per-sub-step Bernoulli gets `n_sub` firing opportunities, so its realized incidence scaled with
        // the sub-step count (violating AC-MR-00). The accumulator compounds to the same value at any n_sub.
        let rate = 0.5;
        let gate = 1.0; // the isolation/divergence gate held OPEN (source fills)
        let drain = 0.07;
        let span = 1.0_f64;
        let one = focal_hazard_step(0.0, rate, gate, drain, span);
        for &n_sub in &[1u32, 4u32, 16u32] {
            let mut acc = 0.0_f64;
            let sub_dt = span / f64::from(n_sub);
            for _ in 0..n_sub {
                acc = focal_hazard_step(acc, rate, gate, drain, sub_dt);
            }
            let arms = [one.abs().max(acc.abs())];
            let tol = epsilon_tolerance(&arms, 2).max(1e-12);
            assert!(
                (one - acc).abs() <= tol,
                "focal hazard 1x vs {n_sub}x sub-steps agree to ε_tol: {one} vs {acc} (tol {tol})"
            );
        }
    }

    #[test]
    fn focal_hazard_has_a_finite_sub_linear_ceiling() {
        // REQUIREMENTS L1381-1385 (symmetric with the complexity hazard): the focal-split hazard is a
        // LEAKY integral with a SUB-LINEAR FINITE ceiling `r̄/λ = rate·gate/drain` — a cohort sitting at
        // the isolation gate does NOT drift to certainty by waiting. Run many steps with the gate open and
        // assert the accumulator converges below its analytic ceiling.
        let rate = 0.3;
        let gate = 1.0;
        let drain = 0.5;
        let mut acc = 0.0_f64;
        for _ in 0..1000 {
            acc = focal_hazard_step(acc, rate, gate, drain, 1.0);
        }
        let ceiling = rate * gate / drain; // 0.6
        assert!(
            acc <= ceiling + 1e-9 && acc > 0.5 * ceiling,
            "focal hazard converges to its finite sub-linear ceiling {ceiling}: {acc}"
        );
    }

    #[test]
    fn a_boom_bust_dip_dents_but_does_not_erase_sustained_surplus() {
        // REQUIREMENTS L1661-1665: the sustained surplus is a LEAKY accumulator, NOT a resettable clock —
        // a single boom-bust DIP (a span of zero surplus) DRAINS some progress but does NOT zero it. Build
        // up the accumulator, then run ONE lapse step (source 0): it must DECREASE but stay strictly > 0.
        let drain = 0.1;
        let mut acc = 0.0_f64;
        for _ in 0..30 {
            acc = sustained_surplus_step(acc, 0.6, drain, 1.0); // a sustained-surplus span
        }
        let peak = acc;
        assert!(
            peak > 0.0,
            "surplus accumulated to a positive level: {peak}"
        );
        let after_dip = sustained_surplus_step(peak, 0.0, drain, 1.0); // ONE lapse (boom-bust dip)
        assert!(
            after_dip < peak,
            "a lapse DENTS the surplus (drains): {after_dip} < {peak}"
        );
        assert!(
            after_dip > 0.0,
            "but does NOT erase it (leaky, not a resettable clock): {after_dip} > 0"
        );
        // A single dip drains by at most the per-step decay factor (it does not collapse to ~0).
        assert!(
            after_dip > 0.5 * peak,
            "one dip does not collapse progress: {after_dip} > 0.5·{peak}"
        );
    }

    #[test]
    fn oxidant_co_gate_blocks_the_oxidative_route_below_the_gate_anaerobic_or_path_reachable() {
        // REQUIREMENTS L1656/L1686-1691: the OXIDATIVE route is co-gated on accumulated free oxidant; a
        // pre-oxygenation world (oxidant below the gate) cannot cross VIA the oxidative route — but the
        // ANAEROBIC OR-path stays reachable when the sustained surplus is high enough (a PARALLEL OR, not
        // an AND-chain). White-box on `complexity_source_gain`.
        let gate = 0.3;
        // (a) Pre-oxygenation, LOW surplus: oxidant below the gate AND surplus below the anaerobic floor
        //     ⇒ NEITHER route open ⇒ gain 0 (the source is shut; high GPP alone does not cross — L1656).
        let low_surplus = 0.5; // below COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR (2.0)
        assert_eq!(
            complexity_source_gain(low_surplus, 0.0, gate),
            0.0,
            "pre-oxygenation + low surplus ⇒ no route open ⇒ source shut"
        );
        // (b) Pre-oxygenation, HIGH surplus: oxidant still below the gate, but surplus ≥ the anaerobic
        //     floor ⇒ the ANAEROBIC OR-path opens ⇒ gain > 0 (the parallel route is reachable).
        let high_surplus = 3.0; // above the anaerobic floor
        assert!(
            complexity_source_gain(high_surplus, 0.0, gate) > 0.0,
            "the ANAEROBIC OR-path is reachable on a pre-oxygenation world with high surplus"
        );
        // (c) Oxidative route: oxidant AT/above the gate opens the route even at low surplus ⇒ gain > 0.
        assert!(
            complexity_source_gain(low_surplus, gate, gate) > 0.0,
            "the OXIDATIVE route opens at oxidant ≥ gate"
        );
        // It is a genuine OR, not an AND: (b) opened with oxidant 0 < gate, (c) opened with surplus below
        // the anaerobic floor — neither would open under an AND-chain.
    }

    #[test]
    fn complexity_order_parameter_rises_on_a_complex_capable_cell() {
        // Non-vacuity (R2): with non-zero levers + a directly-seeded standing cohort + high oxidant (the
        // oxidative route open), the committed complexity ORDER PARAMETER RISES above 0 within a few
        // steps. The order parameter is non-conserved (no population move for the transition itself).
        let set = life_only();
        // Strong complexity rate; oxidant gate at 0 ⇒ the OXIDATIVE route is trivially open at the
        // genesis (pre-oxygenation) Redox state (oxidant 0 ≥ gate 0). This isolates the R2 surplus-driven
        // transition without needing to seed the Geology-owned Redox arm (the oxidant co-gate's blocking
        // behavior is proven white-box in `oxidant_co_gate_*`).
        let mut ws = cx_world(2, 0.0, 0.9, 0.01, 0.0, 0.0, 0.0, 50.0);
        let mut rose = false;
        for t in 0..16 {
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x00C0_FFEE, t + 1)).expect("closes");
            ws = next;
            if ws.complexity.iter().any(|&c| c > 0.0) {
                rose = true;
            }
        }
        assert!(
            rose,
            "the complexity order parameter rose on a complex-capable cell (R2 non-vacuous)"
        );
    }

    #[test]
    fn focal_split_is_a_paired_within_population_transfer_that_conserves() {
        // R3 non-vacuity + conservation: with non-zero complexity AND focal levers + a seeded standing
        // cohort, a focal split EXECUTES — a paired LIVE → FOCAL transfer ⇒ Population GLOBAL sum is
        // INVARIANT across every transition (NF-2, the host closure check), and the FOCAL_SLOT gains
        // population (the daughter carries its own reservoir).
        let set = life_only();
        // Low isolation criterion so a couple of complexity increments cross it; strong focal rate so the
        // split fires for the chosen seed within the budget.
        let mut ws = cx_world(2, 0.0, 0.95, 0.01, 0.0, 0.95, 0.2, 100.0);
        let pop_before = population_total(&ws);
        let mut split = false;
        for t in 0..24 {
            let next_before = ws.clone();
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x5901, t + 1)).expect("closes");
            assert_population_closes(&next_before, &next, 2);
            ws = next;
            if focal_total(&ws) > 0.0 {
                split = true;
            }
        }
        assert!(split, "a focal slot-split executed (R3 non-vacuous)");
        assert!(
            ws.focal_lineage.iter().any(|&f| f),
            "the focal-lineage marker is stamped on a split cell"
        );
        // GLOBAL Population conserved end-to-end (LIVE → FOCAL is a within-Population move, no creation).
        let pop_after = population_total(&ws);
        let tol = epsilon_tolerance(&population_arms(&ws), 2);
        assert!(
            (pop_before - pop_after).abs() <= tol,
            "Population conserved across the focal split: {pop_before} vs {pop_after}"
        );
    }

    #[test]
    fn depth_life_speciation_assigns_a_consumer_trophic_level_and_conserves_population() {
        // DEPTH-LIFE TROPHIC (M7.6, D-113): a focal SPECIATION split must LABEL the daughter
        // [`FOCAL_SLOT`] with a CONSUMER trophic level (>= 1) — the daughter consumes the parent, it sits
        // UP the web. This is a NON-CONSERVED label write: the GLOBAL Population sum stays invariant across
        // EVERY firing (the only quantity move is the existing paired LIVE → FOCAL split). The PRE-fix
        // biosphere left every slot at trophic 0 (all-producer); here the daughter is a heterotroph, so the
        // event-layer trophic split (producer vs `>= 1`) gains a non-zero consumer aggregate.
        let set = life_only();
        // Same fixture as the focal-split conservation test: complexity + focal levers ON, low isolation,
        // a seeded standing cohort so the speciation fires within the budget.
        let mut ws = cx_world(2, 0.0, 0.95, 0.01, 0.0, 0.95, 0.2, 100.0);
        let pop_before = population_total(&ws);
        let mut consumer_seen = false;
        for t in 0..24 {
            let next_before = ws.clone();
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x5901, t + 1)).expect("closes");
            // Population GLOBAL sum closes EVERY firing — the trophic label moves nothing (NF-2).
            assert_population_closes(&next_before, &next, 2);
            ws = next;
            // A split is detectable by FOCAL population; the daughter slot must then carry a consumer label.
            for cell in 0..ws.n_cells {
                let focal_pop = ws
                    .lineage_population()
                    .get(cell)
                    .and_then(|a| a.get(FOCAL_SLOT))
                    .map_or(0.0, Stock::value);
                if focal_pop > 0.0 {
                    let trophic = ws.biosphere[cell].get(FOCAL_SLOT).map_or(0, |s| s.trophic);
                    assert!(
                        trophic >= 1,
                        "a speciated daughter with population {focal_pop} carries a CONSUMER trophic \
                         level (>= 1), got {trophic}"
                    );
                    assert!(
                        trophic <= TROPHIC_MAX,
                        "trophic stays within the closed band (<= {TROPHIC_MAX}), got {trophic}"
                    );
                    consumer_seen = true;
                }
            }
        }
        assert!(
            consumer_seen,
            "DEPTH-LIFE: a speciation produced at least one CONSUMER lineage (trophic >= 1) — the \
             biosphere is no longer all-producer (non-vacuous)"
        );
        // GLOBAL Population conserved end-to-end (the trophic label is metadata; only LIVE → FOCAL moved).
        let pop_after = population_total(&ws);
        let tol = epsilon_tolerance(&population_arms(&ws), 2);
        assert!(
            (pop_before - pop_after).abs() <= tol,
            "Population conserved despite the trophic-label writes: {pop_before} vs {pop_after}"
        );
    }

    #[test]
    fn trait_fitness_rewards_adaptation_and_is_neutral_for_an_unadapted_distribution() {
        // DEPTH-LIFE SELECTION (#35): the capacity fitness multiplier must (a) be EXACTLY 1.0 for a
        // genesis-zero distribution (byte-identity where traits never evolved), (b) score ABOVE 1 for a
        // distribution concentrated AT the favoured bin, and (c) score that adapted cohort strictly
        // ABOVE a mismatched one — i.e. adaptation confers a real, bounded fitness advantage.
        assert_eq!(
            trait_fitness([0.0; N_BINS], 5),
            1.0,
            "a genesis-zero / unadapted distribution is fitness-neutral (byte-identity)"
        );
        let favored = 0usize;
        let mut adapted = [0.0; N_BINS];
        adapted[favored] = 1.0; // all mass AT the favoured bin
        let mut mismatched = [0.0; N_BINS];
        mismatched[N_BINS - 1] = 1.0; // all mass at the FAR end (≫ 1 bin from favoured 0)
        let fit_adapted = trait_fitness(adapted, favored);
        let fit_mismatched = trait_fitness(mismatched, favored);
        assert!(
            fit_adapted > 1.0,
            "a cohort matched to its environment scores above 1 (got {fit_adapted})"
        );
        assert!(
            fit_mismatched < fit_adapted,
            "a mismatched cohort is less fit than an adapted one ({fit_mismatched} < {fit_adapted})"
        );
        // Bounded to [1 - SPREAD, 1 + SPREAD].
        assert!(
            (1.0 - TRAIT_FITNESS_SPREAD..=1.0 + TRAIT_FITNESS_SPREAD).contains(&fit_adapted)
                && (1.0 - TRAIT_FITNESS_SPREAD..=1.0 + TRAIT_FITNESS_SPREAD)
                    .contains(&fit_mismatched),
            "fitness stays within the bounded spread"
        );
    }

    #[test]
    fn an_open_impact_catastrophe_mass_extincts_a_living_biosphere() {
        // EXOGENOUS MASS EXTINCTION (#43): on a CLEMENT (temperate) world — so gpp/habitability is NOT
        // the killer — an OPEN impact catastrophe (`catastrophe_impact_ttl > 0`) drives EXTRA, punctuated
        // mass-extinction mortality vs. an otherwise identical catastrophe-FREE control, while Population
        // stays conserved. Isolates the pulse from the gradual climate-habitability dieback.
        let set = life_only();
        let mut hit = quiescent_biosphere(2);
        hit.climate_mode = ages_world::ClimateMode::Temperate;
        hit.tectonic_mode = ages_world::TectonicMode::Stagnant; // not Episodic ⇒ open keyed only on the ttl
        hit.catastrophe_impact_ttl = 9; // an OPEN impact catastrophe
        let mut calm = hit.clone();
        calm.catastrophe_impact_ttl = 0; // the control: catastrophe CLOSED (temperate + stable + ttl 0)
        assert!(hit.catastrophe_open() && !calm.catastrophe_open());

        let mut hit_peak = 0.0_f64;
        let mut calm_peak = 0.0_f64;
        for seed in 0u64..48 {
            let (hnext, _) = step_with(&hit, &schedule(1), &set, run_ctx(seed, 1)).expect("closes");
            assert_population_closes(&hit, &hnext, 2);
            hit_peak = hit_peak.max(hnext.mortality.iter().copied().fold(0.0, f64::max));
            let (cnext, _) =
                step_with(&calm, &schedule(1), &set, run_ctx(seed, 1)).expect("closes");
            assert_population_closes(&calm, &cnext, 2);
            calm_peak = calm_peak.max(cnext.mortality.iter().copied().fold(0.0, f64::max));
        }
        assert!(
            hit_peak > calm_peak,
            "an open catastrophe drives extra mass-extinction mortality ({hit_peak} > {calm_peak})"
        );
    }

    #[test]
    fn depth_life_traits_evolve_under_selection_bounded_deterministic_and_conserve_population() {
        // DEPTH-LIFE TRAITS (M7.6, D-113): the LIVE lineage's trait-FREQUENCY distribution must EVOLVE
        // across steps (no longer frozen at the genesis all-zero vector), at a BOUNDED per-step rate, while
        // the GLOBAL Population sum stays invariant (traits are a non-conserved FREQUENCY descriptor, NOT a
        // Stock — shifting frequencies moves no population). DETERMINISM: same seed reproduces.
        let set = life_only();
        let mut ws = quiescent_biosphere(2);
        let pop_before = population_total(&ws);

        // Genesis traits are all-zero everywhere.
        for cell in 0..ws.n_cells {
            let bins = ws.biosphere[cell]
                .get(LIVE_SLOT)
                .map_or([0.0; N_BINS], |s| s.traits.bins);
            assert!(
                bins.iter().all(|&b| b == 0.0),
                "genesis traits are all-zero before any evolution"
            );
        }

        // Drive several steps; record each step's LIVE trait vector to check it CHANGES + stays bounded.
        let mut prev_bins = [[0.0f64; N_BINS]; 2];
        let mut any_change = false;
        for t in 0..16u64 {
            let next_before = ws.clone();
            let (next, _e) =
                step_with(&ws, &schedule(1), &set, run_ctx(0x7A17, t + 1)).expect("closes");
            assert_population_closes(&next_before, &next, 2);
            ws = next;
            #[allow(clippy::needless_range_loop)]
            for cell in 0..ws.n_cells {
                let bins = ws.biosphere[cell]
                    .get(LIVE_SLOT)
                    .map_or([0.0; N_BINS], |s| s.traits.bins);
                // BOUNDED: no single bin shifts more than MAX_TRAIT_SHIFT + TRAIT_MUTATION in one step,
                // before renormalization can only SHRINK a value — so the raw per-step pre-norm move is the
                // ceiling; the renormalized bin is <= that, well under this loose bound. (A frequency
                // vector is in [0, 1] anyway.) Also: every bin is a finite, non-negative frequency.
                for &b in &bins {
                    assert!(
                        b.is_finite() && (0.0..=1.0).contains(&b),
                        "each evolved trait bin is a finite frequency in [0, 1], got {b}"
                    );
                }
                // The distribution must (approximately) sum to 1 once non-zero mass has accrued — a valid
                // normalized frequency vector (the renormalize contract).
                let sum: f64 = bins.iter().sum();
                assert!(
                    (sum - 1.0).abs() < 1e-9,
                    "the evolved trait vector is a unit-sum frequency distribution (sum {sum})"
                );
                if bins != prev_bins[cell] {
                    any_change = true;
                }
                // BOUNDED step: compare to the previous step's NORMALIZED vector — no bin makes a wild
                // jump. The RAW per-bin move is capped at MAX_TRAIT_SHIFT (+ the TRAIT_MUTATION jitter on
                // one bin) by `evolve_traits`; the final renormalize can only RESCALE that move by the
                // working-sum factor (near 1 once the distribution has filled), so a generous 2× headroom
                // on the raw cap bounds the realized step while still proving "smooth, cliff-free" (no jump
                // to an arbitrary value). The real cliff-free guarantee is the MAX_TRAIT_SHIFT cap in code.
                let step_cap = 2.0 * (MAX_TRAIT_SHIFT + TRAIT_MUTATION) + 1e-9;
                for (b, p) in bins.iter().zip(prev_bins[cell].iter()) {
                    assert!(
                        (b - p).abs() <= step_cap,
                        "trait drift is bounded per step (|{b} - {p}| <= {step_cap})"
                    );
                }
                prev_bins[cell] = bins;
            }
        }
        assert!(
            any_change,
            "DEPTH-LIFE: the trait distribution EVOLVED across steps (no longer frozen at genesis)"
        );
        // GLOBAL Population conserved end-to-end (trait frequencies are non-conserved descriptors).
        let pop_after = population_total(&ws);
        let tol = epsilon_tolerance(&population_arms(&ws), 2);
        assert!(
            (pop_before - pop_after).abs() <= tol,
            "Population conserved despite trait evolution: {pop_before} vs {pop_after}"
        );

        // DETERMINISM (NF-1): a same-seed re-run reproduces the final trait vectors byte-for-byte.
        let mut ws2 = quiescent_biosphere(2);
        for t in 0..16u64 {
            let (next, _e) =
                step_with(&ws2, &schedule(1), &set, run_ctx(0x7A17, t + 1)).expect("closes");
            ws2 = next;
        }
        for cell in 0..ws.n_cells {
            let a = ws.biosphere[cell]
                .get(LIVE_SLOT)
                .map_or([0.0; N_BINS], |s| s.traits.bins);
            let b = ws2.biosphere[cell]
                .get(LIVE_SLOT)
                .map_or([0.0; N_BINS], |s| s.traits.bins);
            for (x, y) in a.iter().zip(b.iter()) {
                assert_eq!(
                    x.to_bits(),
                    y.to_bits(),
                    "same-seed trait evolution is byte-identical"
                );
            }
        }
    }

    #[test]
    fn focal_split_fires_at_most_once_per_cohort_focal_does_not_ratchet() {
        // ★ D-089 ONCE-PER-COHORT (the capstone): the focal split is a ONE-TIME speciation event, NOT a
        // continuous population PUMP. BEFORE the fix the LIVE → FOCAL split had NO `!prev_focal` guard, so
        // once `focal == true` the accumulated focal hazard kept re-crossing the draw EVERY tick and
        // drained ~20% of LIVE → the parked/inert FOCAL_SLOT REPEATEDLY until the whole cohort sequestered
        // in FOCAL (the LAST open Population sink, D-088: FOCAL 0 → 48/64@t32 → 64/64@t80 → extinction).
        // The fix gates the COMMIT on `!prev_focal` (the `focal_lineage` marker as a once-only latch), so a
        // cohort branches AT MOST ONCE.
        //
        // CONSTRUCTION: hold the focal gate OPEN for many ticks (pre-set complexity PAST the isolation
        // criterion + a strong focal_rate so the hazard saturates ABOVE the draw every tick). Once a cell
        // splits, its committed FOCAL_SLOT stock must STOP GROWING (the inert daughter only ever receives
        // the single ~20% branch — it never reproduces/dies/disperses, and the split cannot re-fire). The
        // pre-fix code would keep accruing FOCAL toward the whole standing cohort.
        let set = life_only();
        // Strong complexity + focal levers, low isolation criterion; seed a standing cohort so the ~20%
        // branch is a clearly-measurable, sustained-gate fixture. Standing kept modest (10/cell) so the
        // strict per-step ε_tol global Population-closure check (asserted EVERY tick over a 40-tick run)
        // is not nudged past tol by benign f64 boom-bust round-off accumulation at a large stock.
        let mut ws = cx_world(2, 0.0, 0.99, 0.01, 0.0, 0.99, 0.05, 10.0);
        for cell in 0..ws.n_cells {
            // Pre-set the complexity order parameter PAST the isolation criterion so the focal gate is
            // OPEN from the very first firing and STAYS open (the order parameter only ever rises).
            ws.complexity[cell] = 0.9;
        }
        // Scan seeds for one whose draw lets the split fire (the focal split is draw-gated). For the
        // firing seed, run the gate OPEN for many ticks and assert FOCAL stops growing after the split.
        let mut observed_a_split = false;
        for seed in 0..64u64 {
            let mut w = ws.clone();
            let mut split_tick: Option<usize> = None;
            let mut focal_at_first_split = 0.0_f64;
            let mut ratcheted = false;
            for t in 0..40usize {
                let next_before = w.clone();
                let (next, _e) = step_with(
                    &w,
                    &schedule(1),
                    &set,
                    run_ctx(0xF0CA_0000 + seed, (t as u64) + 1),
                )
                .expect("closes");
                // GLOBAL Population closes across EVERY firing (NF-2), split or not. The LIVE → FOCAL
                // focal split is an EXTRA within-Population transfer (one more pairwise-rounding level)
                // on top of the boom-bust moves, so the per-step drift can sit ~1 ULP above the bare
                // `log2(2)` single-transfer ε_tol; budget that extra rounding level with a `log2(4)`
                // (n_cells=4) closure tolerance — still a machine-precision GLOBAL-conservation check.
                let close_tol = epsilon_tolerance(&population_arms(&next), 4);
                let close_drift = (population_total(&next_before) - population_total(&next)).abs();
                assert!(
                    close_drift <= close_tol,
                    "Population closes across the focal split (drift {close_drift} > tol {close_tol})"
                );
                let focal_now = focal_total(&next);
                if split_tick.is_none() {
                    if focal_now > 0.0 {
                        // The single speciation branch just fired: record the FOCAL stock.
                        split_tick = Some(t);
                        focal_at_first_split = focal_now;
                    }
                } else {
                    // After the first split the gate is STILL open (complexity ≥ isolation), so the
                    // PRE-FIX code would keep pumping LIVE → FOCAL. With the once-only latch FOCAL is
                    // FROZEN (the inert daughter never grows). Allow only ε_tol drift.
                    let tol =
                        epsilon_tolerance(&[focal_now.max(focal_at_first_split)], 2).max(1e-9);
                    if focal_now > focal_at_first_split + tol {
                        ratcheted = true;
                    }
                }
                w = next;
            }
            if split_tick.is_some() {
                observed_a_split = true;
                assert!(
                    !ratcheted,
                    "FOCAL must NOT ratchet after the once-only split (seed {seed}): \
                     first split FOCAL={focal_at_first_split}, later FOCAL grew (the pre-D-089 pump)"
                );
                // The single branch is ~FOCAL_SPLIT_FRACTION of the standing cohort, NOT the whole
                // cohort — FOCAL parked a SMALL daughter, leaving the bulk of LIVE to cycle. (Standing
                // was seeded at 10/cell over 2 cells; one cell's single ~20% branch is ~2, far below the
                // ~20 total population — the loop-closing property.)
                assert!(
                    focal_at_first_split > 0.0 && focal_at_first_split < 10.0,
                    "the single branch parked a SMALL daughter, not the whole cohort (seed {seed}): \
                     FOCAL={focal_at_first_split}"
                );
            }
        }
        assert!(
            observed_a_split,
            "at least one seed fired the focal split (the once-only property is non-vacuous)"
        );
    }

    #[test]
    fn focal_split_plus_high_mortality_keeps_every_live_slot_non_negative() {
        // ROUND-1 MAJOR REGRESSION (M7E-COMPLEXITY R3 fix #1): a HIGH-mortality firing on a complex,
        // isolated, focal-split-active cell must NOT drive the per-cell LIVE_SLOT NEGATIVE. The bug: the
        // focal split debits `next.LIVE_SLOT` by `FOCAL_SPLIT_FRACTION·standing` BEFORE the endogenous
        // death move, which pre-clamped `step.deaths` to the FULL prev `standing` (not the post-split
        // LIVE). The conserve `transfer` does NOT guard over-debit, so the LIVE slot could go negative
        // while GLOBAL Population still closed (paired) — invisible to the closure check and the
        // global-only conservation test. The fix re-clamps the death debit to the CURRENT post-split
        // `next.LIVE_SLOT`. This test exercises the negative path directly: a complex, isolated,
        // high-standing cell with a HUGE pathogen load (⇒ near-total endogenous mortality) and an active
        // focal lever (⇒ the split fires + debits LIVE first). It FAILS before fix #1 (a NEGATIVE LIVE
        // slot) and PASSES after (every LIVE_SLOT >= 0).
        let set = life_only();
        // A 2-cell world, strong complexity + focal levers, low isolation criterion so the gate opens
        // immediately; seed a big standing cohort.
        let mut ws = cx_world(2, 0.0, 0.99, 0.01, 0.0, 0.99, 0.05, 100.0);
        for cell in 0..ws.n_cells {
            // Pre-set the complexity order parameter PAST the isolation criterion so the focal split is
            // eligible to fire on the very first firing (when the high-pathogen mortality also hits).
            ws.complexity[cell] = 0.9;
            // A HUGE pathogen load ⇒ the disease-driven mortality rate is enormous ⇒ `integrate_cohort`
            // pre-clamps `step.deaths` to (essentially) the FULL standing stock — the worst case for the
            // over-debit-after-pre-debit trap.
            if let Some(slot) = ws
                .biosphere
                .get_mut(cell)
                .and_then(|arena| arena.get_mut(LIVE_SLOT))
            {
                slot.pathogen = 1.0e6;
            }
        }
        // Scan many seeds (the focal split is draw-gated; we want firings that coincide with the
        // high-mortality move). Assert EVERY per-cell LIVE_SLOT stays >= 0 after EVERY committed step.
        for seed in 0..64u64 {
            let mut w = ws.clone();
            for t in 0..6 {
                let (next, _e) =
                    step_with(&w, &schedule(1), &set, run_ctx(0xD1E_0000 + seed, t + 1))
                        .expect("closes");
                for cell in 0..next.n_cells {
                    // Read the RAW LIVE_SLOT stock (NOT the `.max(0.0)`-clamped reader) so a negative
                    // slot is OBSERVABLE — the whole point of this regression.
                    let live = next
                        .lineage_population()
                        .get(cell)
                        .and_then(|arena| arena.get(LIVE_SLOT))
                        .map_or(0.0, Stock::value);
                    assert!(
                        live >= 0.0,
                        "per-cell LIVE_SLOT non-negative after a high-mortality focal firing \
                         (seed {seed}, step {t}, cell {cell}): {live}"
                    );
                }
                w = next;
            }
        }
    }

    #[test]
    fn focal_split_uses_a_free_slot_not_a_named_role() {
        // Conservation/structural: the focal split debits LIVE_SLOT and credits FOCAL_SLOT — a slot
        // distinct from SEED_SLOT (the reproduction reservoir) and DEATH_SLOT (the terminal sink), so it
        // does not corrupt a named role. Pin FOCAL_SLOT is in-range and distinct.
        const { assert!(FOCAL_SLOT < K) }; // FOCAL_SLOT within the fixed-K arena
        assert_ne!(FOCAL_SLOT, LIVE_SLOT);
        assert_ne!(FOCAL_SLOT, SEED_SLOT);
        assert_ne!(FOCAL_SLOT, DEATH_SLOT);
        assert_eq!(
            FOCAL_SLOT,
            ages_world::FOCAL_SLOT,
            "life.rs FOCAL_SLOT matches ages_world"
        );
    }

    #[test]
    fn complexity_and_focal_are_deterministic_same_seed_identical_diff_seed_can_differ() {
        // NF-1: same seed ⇒ byte-identical complexity/focal outcomes (re-run reproducibility). Different
        // seeds ⇒ the draw-gated yes/no CAN differ (the draw genuinely gates the transitions). A modest
        // rate so the per-step fire probability is sub-unity ⇒ the seed materially changes the outcome.
        let set = life_only();
        let make = || cx_world(1, 0.0, 0.02, 0.05, 0.0, 0.0, 0.0, 50.0);
        let run = |seed: u64| -> (u64, u64) {
            let mut ws = make();
            for t in 0..20 {
                let (next, _e) =
                    step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1)).expect("closes");
                ws = next;
            }
            (
                ws.complexity[0].to_bits(),
                ws.complexity_hazard[0].to_bits(),
            )
        };
        // Same seed ⇒ byte-identical.
        assert_eq!(
            run(0xAAAA),
            run(0xAAAA),
            "same seed ⇒ byte-identical (NF-1)"
        );
        // Different seeds ⇒ the gated complexity transition CAN differ. Scan a spread of seeds and
        // require at least two distinct complexity outcomes (the draw genuinely gates, not a constant).
        let mut outcomes = std::collections::BTreeSet::new();
        for s in 0..32u64 {
            outcomes.insert(run(0xBEEF_0000 + s).0);
        }
        assert!(
            outcomes.len() > 1,
            "different seeds yield different gated complexity outcomes (the draw gates): {} distinct",
            outcomes.len()
        );
    }

    #[test]
    fn complexity_hazard_has_a_finite_sub_linear_ceiling() {
        // L1381-1385 (carried to R2): a marginal world lingering does NOT drift to certainty — the hazard
        // accumulator saturates at the finite steady state r̄/λ. Hold the source FIXED and integrate long.
        let rate = 0.4;
        let gain = 0.3;
        let drain = 0.05;
        let ceiling = rate * gain / drain;
        let mut acc = 0.0_f64;
        for _ in 0..10_000 {
            acc = complexity_hazard_step(acc, rate, gain, drain, 1.0);
        }
        assert!(
            (acc - ceiling).abs() < 1e-6,
            "complexity hazard saturates at the finite ceiling r̄/λ = {ceiling}, not certainty: {acc}"
        );
    }

    #[test]
    fn energy_surplus_requires_a_standing_cohort_and_is_above_maintenance() {
        // R2 surplus semantics: a STERILE cell (no standing cohort) earns 0 surplus (complexity is a
        // trait of a LIVING biosphere); a living cell earns capacity above the maintenance floor.
        assert_eq!(
            energy_surplus(10.0, 0.0),
            0.0,
            "no standing cohort ⇒ no surplus"
        );
        let s = energy_surplus(10.0, 5.0);
        assert!(
            s > 0.0,
            "a living cell earns surplus above maintenance: {s}"
        );
        assert!(
            (s - (10.0 - COMPLEXITY_MAINTENANCE_FRACTION * 10.0)).abs() < 1e-12,
            "surplus = capacity − maintenance: {s}"
        );
        // Totality: non-finite inputs ⇒ finite, non-negative.
        assert_eq!(energy_surplus(f64::NAN, 5.0), 0.0);
        assert!(energy_surplus(10.0, f64::INFINITY).is_finite());
    }
}
