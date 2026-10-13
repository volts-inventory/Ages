//! Engine 4 — the **Geology — surface (Intermediate)** sub-component, BACKLOG `P1-GEOLOGY-SURFACE`,
//! ARCHITECTURE §4.2 / D-018. Engine number 4; the SURFACE (intermediate-tier) half of the dual-tier
//! Geology family (the DEEP slow half is `P1-GEOLOGY-DEEP`, [`crate::GeologyDeepEngine`]). Because the
//! frozen [`Engine`] trait carries ONE `const ID` + `const RATE` and [`EngineSet::register`] rejects
//! duplicate IDs (OQ-P1-B / D-018), the two tiers are TWO distinct `Engine` impls with TWO distinct
//! engine IDs: DEEP took `const ID = 4` (Slow); this SURFACE half uses a DISTINCT unused
//! [`GEOLOGY_SURFACE_ENGINE_ID`] = `5` (Intermediate). The shared logical "Geology = engine 4" is
//! narrative only.
//!
//! It READS the committed [`WorldState::surface_temp`], [`WorldState::climate_mode`], the continental /
//! exposed-silicate area, and the [`Invariant::Phosphorus`] (nutrient) / [`Invariant::Carbon`] /
//! [`Invariant::Redox`] arms (READ-ONLY via `arms`), plus `ctx`. It WRITES its OWNED `SoA` fields
//! ([`WorldState::exposed_silicate_area`] / [`WorldState::continental_area`] / [`WorldState::sediment`] /
//! [`WorldState::mineral_stocks`]). It MOVES conserved quantity via the paired
//! [`Reservoirs::transfer_arm`] — the mass-closed C/N/O2 redox loop — and ACCRUES the cross-tier
//! deep-volatile / Carbon-crust↔mantle deferred amounts the (slow) DEEP sub-component COMMITS at the
//! next macro-start (AC-MR-0d, this REPLACES deep's synthetic test-only accumulator with the REAL
//! surface→deep cross-rate). It EMITS a [`Event::Diagnostic`] on an AC-P1-02c depletion-terminal
//! landing. It NEVER panics — degenerate worlds (0/1 cell, genesis-zero arms) are total no-ops
//! returning `Ok(())` (NF-7).
//!
//! # The mass-closed loop + the SIGNED-Redox sign convention (the central deliverable, AC-P1-01)
//!
//! Every conserved move is a PAIRED [`Reservoirs::transfer_arm`]: one `amount` binding feeds BOTH legs
//! of [`ages_conserve::transfer`], so the moved invariant's sum is conserved BIT-EXACTLY per transition
//! (the host's per-invariant `assert_closure` then PASSES). The mass-closed transitions this wave:
//!
//! - **Weathering** (continental + seafloor): atmospheric CO2 → buried-organic / crustal sequestration,
//!   scaled by exposed-silicate area + temperature (warmer / more-exposed ⇒ faster silicate weathering
//!   drawdown). A paired Carbon move (atm-CO2 → buried-organic).
//! - **The Carbon loop** atm-CO2 ↔ biomass ↔ buried-organic: photosynthetic drawdown (atm-CO2 →
//!   biomass), respiration/return (biomass → atm-CO2), and burial (biomass → buried-organic). Each a
//!   paired Carbon move; deep's `CRUST`/`MANTLE_CARBONATE` cells are NEVER touched here (disjoint
//!   single-writer cell sets — D-018).
//! - **The SIGNED Redox loop.** SIGN CONVENTION (documented, frozen — IDENTICAL to `state.rs`): each
//!   Redox arm contributes to a SIGNED electron-equivalent ledger. atm-O2 is OXIDIZING, oxidized-mineral
//!   is NEUTRAL, and reduced-gas / reduced-crust / buried-organic are REDUCING — held as NON-NEGATIVE
//!   MAGNITUDES of reducing-equivalents (the reducing SIGN is the convention, NOT a negative balance).
//!   In particular **reduced-crust is a non-negative STOCK of reducing crustal material that production
//!   CONSUMES (oxidizes) by DEBITING it toward `0`** — so it DEPLETES (is drawn DOWN toward `0`), and the
//!   "below `ε · R_max`" depletion regime is genuinely REACHABLE by the engine's own production moves.
//!   The invariant the substrate sums is the SIGNED total Σ(arm values). Because EVERY redox transition
//!   is a PAIRED
//!   transfer (debit == credit, one `amount` binding), the SIGNED sum is conserved BIT-EXACTLY by
//!   construction — the pairing IS what preserves the electron balance. A redox transition is encoded as
//!   a single paired `transfer_arm(Redox, src, dst, amount)`: e.g. biogenic O2 production pairs an
//!   atm-O2 credit with a reduced-cell debit (oxidation consumed reducing-equivalents to make O2); the
//!   oxidation of a reduced species pairs an atm-O2 debit with an oxidized-mineral credit. We pick the
//!   `(src, dst)` per transition so the move both (a) conserves the signed sum (automatic — paired) and
//!   (b) is DIRECTIONALLY correct for the electron bookkeeping (documented per move below).
//! - **Phosphorus** available ↔ buried-nutrient: a paired move WITHIN the registered per-cell
//!   [`Invariant::Phosphorus`] (`nutrient`) array between two distinct cells (weathering release /
//!   burial). NEVER terminal (SPEC §3.3 — Phosphorus depletion routes to buried-nutrient, not escape).
//!
//! # The REAL surface→deep cross-rate (AC-MR-0d, replacing the synthetic accumulator)
//!
//! Over its `N_sub` intermediate firings the surface tier [`Reservoirs::accrue_deferred`]s an integrated
//! `f64` for the cross-tier paired moves (deep Carbon crust↔mantle-carbonate + the deep
//! [`DEEP_VOLATILE_INVARIANT`] surface↔mantle exchange). The PERSISTED ledger (D-019) carries that
//! stored `f64` across to the next macro step, where the DEEP slow tier COMMITS it VERBATIM (one binding
//! both legs ⇒ BIT-IDENTICAL, AC-MR-0d). This is the SAME ledger / commit machinery the deep tier was
//! de-risked against with a synthetic accumulator; this engine is the REAL accruer end-to-end.
//!
//! # AC-P1-02c depletion-terminal (reduced-crust → redox-ESCAPE, signed-sum preserved)
//!
//! Production CONSUMES (debits) the non-negative reduced-crust balance toward `0` (oxidation of crustal
//! reducing material — the buried-organic reducing shadow draws from reduced-crust). When that
//! non-negative balance falls to/below `EPSILON_DEPLETION · R_MAX`, the engine retires its WHOLE
//! remaining balance to the TERMINAL [`REDOX_ARM_ESCAPE`] sink (NOT the neutral oxidized-mineral arm) via
//! [`ages_conserve::depletion_plan`] + a paired [`Reservoirs::transfer_arm`] at the step-floor — the
//! reducing-equivalent leaves the system as escape, landing reduced-crust at EXACTLY `0`, PRESERVING the
//! signed sum (paired) AND the correct semantics (a reducing reservoir does not become a neutral mineral;
//! it escapes). A [`Event::Diagnostic`] marks the landing. Because production debits a non-negative
//! balance toward `0`, this regime is REACHABLE by the engine itself (not just by artificial seeding).
//!
//! # Honest scope (D-001): P1 STRUCTURE, not P5 calibration
//!
//! The physics is QUALITATIVE / placeholder-grade, DIRECTIONALLY sensible (warmer + more exposed
//! silicate ⇒ more weathering drawdown of CO2; photosynthesis fixes CO2 into biomass + produces O2;
//! burial sequesters organic carbon + its reducing-equivalent; a snowball/runaway climate suppresses the
//! biological loop) but the numeric constants are PROVISIONAL (D-006) — NOT calibrated. Every map is
//! RATIONAL only (NO `exp`/`ln`/`powf`/`sin`/transcendental, NO `mul_add` / fast-math) for per-build FP
//! determinism (NF-1). The point of this wave is the STRUCTURE: the mass-closed loop, the signed-Redox
//! pairing, the REAL cross-rate accrual, the depletion-terminal routing, time-addressed draws — all
//! bit-deterministic per build.
//!
//! # Single-writer ownership (D-018)
//!
//! The surface sub-component is the SOLE MOVER of the Redox arm, the SURFACE Carbon cells
//! (`ATM_CO2`/`BURIED_ORGANIC`/`BIOMASS`), and the surface Phosphorus moves; it ACCRUES (never commits)
//! the
//! cross-tier Carbon-crust↔mantle + deep-Volatile deferred amounts (the deep tier COMMITS them). It
//! NEVER moves Energy/AngularMomentum (Star/Interior), the Climate Volatile escape arm, Nitrogen's
//! cross-tier arms beyond accrual, or Population (Life). It NEVER touches deep's Carbon CRUST/MANTLE
//! cells directly (only via the deferred accrual the deep tier commits). Its owned `SoA` fields hold NO
//! conserved quantity, so they are freely written.
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT,
//! FROZEN `purpose_tag` per draw purpose. The enum→`u16` mapping is pinned as explicit consts so a
//! reorder can never perturb a draw.

use ages_conserve::depletion_plan;
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    ArmId, BeatKind, ClimateMode, Diagnostic, Event, Invariant, StepError, Stock, TectonicMode,
    WorldState, CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS, CARBON_ARM_BURIED_ORGANIC,
    CARBON_ARM_CRUST, CARBON_ARM_MANTLE_CARBONATE, DEEP_VOLATILE_ARM_MANTLE,
    DEEP_VOLATILE_ARM_SURFACE, DEEP_VOLATILE_INVARIANT, NITROGEN_ARM_CRUST, NITROGEN_ARM_MANTLE,
    REDOX_ARM_ATM_O2, REDOX_ARM_BURIED_ORGANIC, REDOX_ARM_ESCAPE, REDOX_ARM_REDUCED_CRUST,
    REDOX_ARM_REDUCED_GAS, REDOX_INVARIANT, SILICATE_ARM_CONTINENTAL_CRUST,
};

/// The engine number (`1..=12`). The Geology dual-tier family uses TWO distinct IDs (OQ-P1-B / D-018):
/// DEEP = `4` (Slow); this SURFACE intermediate half = `5`. [`EngineSet::register`] enforces ID
/// uniqueness — surface must NOT collide with `4` (deep) or `1/2/3` (Star/Interior/Climate). Life takes
/// its own distinct unused id later (e.g. `6`).
const GEOLOGY_SURFACE_ENGINE_ID: u8 = 5;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the weathering draw (modulates the per-cell silicate-weathering CO2 drawdown rate).
const GEO_WEATHER: u16 = 0;
/// `purpose_tag` for the sediment draw (modulates the per-cell sediment / burial fraction).
const GEO_SEDIMENT: u16 = 1;
/// `purpose_tag` for the delivery draw (modulates the per-firing exogenous volatile delivery / cross-tier
/// subduction accrual share — species-by-species delivery, ARCHITECTURE §4.2).
const GEO_DELIVERY: u16 = 2;
/// `purpose_tag` for the Phosphorus RECYCLE draw (modulates the buried-nutrient → available weathering
/// return). A new INDEPENDENT coordinate-addressed tag, so it perturbs NO existing draw (the RNG is
/// addressed by `(coord, tag)`, not a sequential stream) ⇒ adding it is byte-neutral wherever it no-ops.
const GEO_RECYCLE: u16 = 3;

/// OROGENY constants (#truthful-map). PROVISIONAL, directionally-sensible (D-006), rational-only (NF-1).
/// PRIMORDIAL relief floor: a planet is BORN with mountains (accretionary / early-tectonic crustal-
/// thickness variation), it does NOT start as a flat ball. Per-cell scale of that genesis relief (× the
/// tick-invariant susceptibility × continental crust), so elevation is present from the FIRST firing and
/// a world is never eroded below it (cratons persist; only young orogenic belts above it wear away).
const OROGENY_PRIMORDIAL: f64 = 0.55;
/// Per-firing UPLIFT fraction toward full elevation on a maximally-active orogenic continental cell.
const OROGENY_UPLIFT_RATE: f64 = 0.04;
/// Per-firing EROSION fraction of the standing elevation (scaled by surface wetness — wet worlds wear
/// mountains down faster). Sized below the uplift so ranges can build, then erode once uplift wanes.
const OROGENY_EROSION_RATE: f64 = 0.018;

// --- Provisional qualitative-physics constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated.
//     RATIONAL only (NO transcendental / mul_add — NF-1). ---

/// The depletion floor coefficient `ε_depletion` (matches the provisional constants-table value
/// `ConstantsTable::provisional().epsilon_depletion` = `1.0e-9`; engines hold provisional physics consts
/// at module scope, like Climate/Interior — D-006). A reduced-crust magnitude `<= ε_depletion · R_MAX`
/// is retired to the redox-escape terminal sink (AC-P1-02c).
const EPSILON_DEPLETION: f64 = 1.0e-9;
/// The reference maximum reduced-crust magnitude `R_max` for the depletion floor (a PROVISIONAL scale;
/// the floor is `ε_depletion · R_MAX`). PROVISIONAL.
const R_MAX: f64 = 1.0e6;

/// The maximum fraction of atmospheric CO2 drawn down by silicate weathering per firing (continental +
/// seafloor), at full exposed-silicate area + warm temperature. A small bounded paired move. PROVISIONAL.
const WEATHERING_FRACTION_MAX: f64 = 0.02;
/// The maximum fraction of atmospheric CO2 fixed into biomass by photosynthesis per firing (the Carbon
/// drawdown leg of the biological loop). PROVISIONAL.
const PHOTOSYNTHESIS_FRACTION_MAX: f64 = 0.03;
/// Half-saturation of the BIOSPHERE-ACTIVITY scalar that gates the biogenic photosynthesis leg on ACTUAL
/// life (the Life engine's committed total productivity Σ`gpp`). The activity factor is `Σgpp/(Σgpp+k)`,
/// so a LIFELESS world (Σgpp = 0) draws DOWN no CO2 and liberates NO biogenic O2 (factor 0), while a
/// productive biosphere saturates toward the historical full-strength leg. Small (`0.5`) so even a modest
/// realized biosphere reaches most of full strength; this is what makes oxygenation / carbon drawdown a
/// PRODUCT of life rather than of climate mode alone. PROVISIONAL.
const BIOSPHERE_ACTIVITY_HALF: f64 = 0.5;
/// The maximum fraction of atmospheric CO2 precipitated to crustal CARBONATE per firing by the
/// carbonate-silicate thermostat (at full exposed-silicate area + a hot surface). Banked carbon subducts
/// to the DEEP `MANTLE_CARBONATE` reservoir; the leg is TEMPERATURE-DEPENDENT so it stabilizes climate
/// (warm ⇒ more drawdown). PROVISIONAL.
const CARBONATE_PRECIP_FRACTION_MAX: f64 = 0.02;
/// The fraction of standing biomass respired back to atm-CO2 per firing (the return leg). PROVISIONAL.
const RESPIRATION_FRACTION: f64 = 0.4;
/// The fraction of standing biomass buried (biomass → buried-organic) per firing (the sequestration
/// leg — its reducing-equivalent shadows into the Redox buried-organic arm). PROVISIONAL.
const BURIAL_FRACTION: f64 = 0.1;
/// The fraction of available Phosphorus released/buried per firing (the surface nutrient redistribution
/// — available ↔ buried-nutrient, NEVER terminal). PROVISIONAL.
const PHOSPHORUS_FRACTION_MAX: f64 = 0.02;
/// The maximum fraction of AVAILABLE Phosphorus a fully-active biosphere DRAWS DOWN per firing as
/// biological UPTAKE (uptake → death → burial), scaled by the biosphere-activity factor. This is what
/// makes Phosphorus a genuinely LIMITING nutrient: a productive bloom depletes its own available
/// nutrient (available → buried), its productivity (which reads available P) falls, and it self-limits;
/// the weathering RETURN leg (`move_phosphorus`) re-exposes buried P, closing the nutrient cycle THROUGH
/// life. Paired within Phosphorus (NEVER terminal). At Σgpp = 0 (lifeless) the uptake is 0 ⇒ byte-neutral
/// at the dry anchor (OD-7). PROVISIONAL.
const PHOSPHORUS_UPTAKE_FRACTION_MAX: f64 = 0.05;
/// The fraction of BURIED Phosphorus weathered/recycled back to AVAILABLE per firing (the RETURN leg of
/// the nutrient cycle — uplift + weathering of buried sediments re-exposes the limiting nutrient). HALF
/// the burial rate, so the available pool reaches a NON-ZERO steady state (≈ total/3) instead of
/// monotonically depleting to ~0. A paired move WITHIN Phosphorus ⇒ conserving, never terminal. At a
/// genesis-zero buried pool the amount is 0 ⇒ no-op ⇒ byte-neutral at the dry anchor (OD-7). PROVISIONAL.
const PHOSPHORUS_RECYCLE_FRACTION_MAX: f64 = 0.01;
/// The cross-tier subduction accrual fraction: the share of surface-volatile / crustal-carbon the
/// surface tier ACCRUES per firing for the deep tier to COMMIT (AC-MR-0d). A small bounded share.
/// PROVISIONAL.
const SUBDUCTION_FRACTION: f64 = 0.005;
/// The cross-tier OUTGASSING accrual fraction: the share of the MANTLE deep-volatile / mantle-nitrogen
/// arm the surface tier ACCRUES per firing as a mantle→surface (volatile) / mantle→crust (nitrogen)
/// return — the interior DEGASSING that refills the surface water budget and thickens the atmosphere over
/// deep time. LARGER than `SUBDUCTION_FRACTION` so a primordial-charged mantle degasses NET to the
/// surface early (then subduction recycles a slow share back). A genesis-zero mantle ⇒ amount 0 ⇒ no-op
/// ⇒ byte-neutral at the dry anchor (OD-7). PROVISIONAL.
const OUTGASSING_FRACTION: f64 = 0.02;
/// The per-firing share of the deep `MANTLE_CARBONATE` reservoir that VOLCANISM returns to the atmosphere
/// as CO2 (the carbonate-silicate thermostat's RETURN leg). Smaller than the weathering drawdown so deep
/// carbon still NET-accumulates over geologic time, but non-zero so a frozen world (weathering off) slowly
/// rebuilds its greenhouse and can escape a snowball. EXACTLY 0 at a genesis-zero carbonate arm ⇒
/// byte-neutral (OD-7). PROVISIONAL.
const VOLCANIC_CO2_FRACTION: f64 = 0.01;

/// The Redox electron-equivalent yield per unit of biomass carbon fixed: photosynthesis produces O2 in
/// stoichiometric proportion to carbon fixed. A bounded rational coefficient (the paired Redox move's
/// amount scales with the Carbon drawdown). PROVISIONAL.
const O2_PER_CARBON: f64 = 1.0;

/// Diagnostic code emitted on an AC-P1-02c depletion-terminal landing (reduced-crust → redox-escape).
/// PROVISIONAL code (a stable, distinct diagnostic channel).
const DEPLETION_TERMINAL_CODE: u16 = 0x0DEC;

/// The frozen `archetype_label` for the OXYGENATION-transition beat (the Great Oxidation Event): emitted
/// ONCE, the first firing committed atmospheric free-oxygen ([`REDOX_ARM_ATM_O2`]) crosses
/// [`OXYGENATION_THRESHOLD`] from below (anoxic → oxic). A versioned label id in this engine's reserved
/// range (DISTINCT from every other engine's labels). Reuses [`BeatKind`] — NO new event type, NO
/// feed-schema bump (BEATS-EMIT).
const OXYGENATION_BEAT_LABEL: u16 = 0x0D01;

/// The biogenic free-oxygen level (in [`REDOX_ARM_ATM_O2`] magnitude units) that marks the anoxic → oxic
/// transition (the Great Oxidation Event). O2 starts genesis-ZERO (the redox endowment lands in
/// reduced-gas, state.rs) and accumulates only via the biogenic photosynthesis leg, so a small POSITIVE
/// threshold robustly separates a genuinely-oxygenated atmosphere from floating-point noise. PROVISIONAL.
const OXYGENATION_THRESHOLD: f64 = 1.0;

/// Engine 4 (surface tier) — the Geology-surface sub-component (ARCHITECTURE §4.2). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`GeologySurfaceEngine::new`], then register it into a host [`EngineSet`] (directly,
/// or via [`engine_set`] / alongside the full Star+Interior+Climate+GeoDeep set via
/// [`full_geology_surface_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GeologySurfaceEngine;

impl GeologySurfaceEngine {
    /// Build the Geology-surface engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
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
}

impl Engine for GeologySurfaceEngine {
    /// Engine number `5` — the Geology-surface sub-component (ARCHITECTURE §4.2). The dual-tier Geology
    /// family's SURFACE (intermediate) ID (OQ-P1-B / D-018), DISTINCT from deep's `4`.
    const ID: u8 = GEOLOGY_SURFACE_ENGINE_ID;
    /// Intermediate tier: the surface sub-component fires PER fine sub-step (ARCHITECTURE §3.6 / §4.2) —
    /// each redox/Carbon/Phosphorus transition is a closed paired move each sub-step (so those
    /// invariants close regardless of `n_sub`, AC-P1-01), and the cross-tier deferred amount is ACCRUED
    /// over the `N_sub` firings (the deep slow tier COMMITS the integrated sum at the next macro-start,
    /// AC-MR-0d). Climate (also Intermediate, ID 3) fires BEFORE this (canonical ascending-ID order).
    const RATE: RateClass = RateClass::Intermediate;

    /// Advance one intermediate-tier firing (ARCHITECTURE §4.2):
    ///
    /// 1. WRITE the owned per-cell `SoA` fields (`continental_area`, `exposed_silicate_area`,
    ///    `sediment`, `mineral_stocks`) as bounded RATIONAL functions of the committed climate / area +
    ///    draws.
    /// 2. MOVE the mass-closed loop (all paired ⇒ each invariant closes per transition, AC-P1-01):
    ///    weathering (atm-CO2 → buried-organic), the Carbon biological loop (atm-CO2 ↔ biomass ↔
    ///    buried-organic), the SIGNED Redox loop (biogenic O2 + the buried-organic reducing shadow), and
    ///    the surface Phosphorus available ↔ buried move.
    /// 3. ACCRUE the cross-tier deferred amounts (deep Carbon crust↔mantle + deep-Volatile surface↔
    ///    mantle) for the deep slow tier to COMMIT (AC-MR-0d).
    /// 4. AC-P1-02c: if reduced-crust is below the depletion floor, route it to the redox-escape TERMINAL
    ///    sink (paired, signed-sum preserved) at the step-floor and EMIT a [`Event::Diagnostic`].
    ///
    /// # Totality (NF-7)
    ///
    /// A `0`-cell world writes no `SoA` fields but still moves the (global) arms + accrues + may emit the
    /// depletion diagnostic. Any [`ages_world::CellTransferError`] from a transfer is a total no-op for
    /// that flux (NOT a [`StepError`] — "nothing to move" is not a kernel failure). The function NEVER
    /// panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed reservoir state (Carbon / Redox / Phosphorus) is read via `arms.arms(..)` (the detached,
    /// lent handle), NEVER via `next`'s arm arrays (empty inside `with_reservoirs`). The committed
    /// climate / area / temperature are read from `prev`; the owned scalar fields are written into `next`.
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // --- Read the committed surface arm totals (read-old, via `arms` — Mi2). The biological loop is
        //     SUPPRESSED in a snowball/runaway climate (no liquid-water biosphere). ---
        let atm_co2 = arm_value(arms, Invariant::Carbon, CARBON_ARM_ATM_CO2);
        let biomass = arm_value(arms, Invariant::Carbon, CARBON_ARM_BIOMASS);
        // OXYGENATION-transition beat (BEATS-EMIT): the committed free-oxygen level BEFORE this firing's
        // biogenic O2 leg. Compared against the post-move value at the end of `advance` to detect the
        // ANOXIC → OXIC crossing (read-old/compare-new — a deterministic committed transition, NO draw).
        let o2_before = arm_value(arms, REDOX_INVARIANT, REDOX_ARM_ATM_O2);
        let bio_active = matches!(
            prev.climate_mode,
            ClimateMode::Temperate | ClimateMode::TideLocked
        );

        // --- 1. Owned `SoA` writes (per-cell) — bounded RATIONAL diagnostics. Returns a representative
        //     exposed-silicate area (cell 0's) that scales the global weathering drawdown. ---
        let exposed = write_owned_fields(ctx, prev, next);

        // --- 2. The mass-closed loop (all paired ⇒ closure by construction, AC-P1-01). ---
        // 2a. Weathering: atm-CO2 → buried-organic (silicate-weathering sequestration), scaled by the
        //     exposed-silicate area + a per-firing draw. A paired Carbon move.
        let weather_draw = draw_unit(Self::cell_addr(ctx, 0, GEO_WEATHER));
        let weathering = weathering_amount(atm_co2, exposed, weather_draw);
        move_carbon(
            arms,
            CARBON_ARM_ATM_CO2,
            CARBON_ARM_BURIED_ORGANIC,
            weathering,
        );

        // 2a'. CARBONATE-SILICATE thermostat (deep-carbon coupling): a TEMPERATURE-DEPENDENT carbonate-
        //      precipitation leg moves atmospheric CO2 → crustal carbonate (`CARBON_ARM_CRUST`), which the
        //      cross-tier subduction below carries on to `MANTLE_CARBONATE` (the DEEP carbon reservoir). A
        //      WARMER surface weathers silicate FASTER (the stabilizing negative feedback: heat ⇒ more
        //      drawdown ⇒ less greenhouse CO2 ⇒ cooling — Climate reads the atmospheric-CO2 arm). A paired
        //      Carbon move (sum-neutral); at genesis-zero `atm_co2` the amount is 0 ⇒ no-op ⇒ byte-neutral
        //      at the dry anchor (OD-7). Read the representative warmth read-old from `prev`.
        let mut temp_sum = 0.0;
        for c in 0..prev.n_cells {
            temp_sum += prev.surface_temp.get(c).copied().unwrap_or(0.0);
        }
        #[allow(clippy::cast_precision_loss)]
        let mean_temp = if prev.n_cells > 0 {
            temp_sum / prev.n_cells as f64
        } else {
            0.0
        };
        let carbonate = carbonate_precip_amount(atm_co2, exposed, mean_temp);
        move_carbon(arms, CARBON_ARM_ATM_CO2, CARBON_ARM_CRUST, carbonate);

        // 2b. The Carbon biological loop (suppressed unless the climate is clement). Photosynthesis fixes
        //     atm-CO2 → biomass AND produces biogenic O2 (the paired Redox leg); respiration returns
        //     biomass → atm-CO2; burial moves biomass → buried-organic AND shadows the reducing-
        //     equivalent into the Redox buried-organic arm.
        if bio_active {
            // BIOGENIC leg GATED ON ACTUAL LIFE (the decoupled-biosignature fix): the photosynthetic CO2
            // drawdown — and hence the biogenic O2 it liberates, the biomass it builds, and everything the
            // respiration/burial legs recycle from that biomass — scale by the realized biosphere's total
            // productivity. A climate clement but LIFELESS world (Σgpp = 0 ⇒ `bio` = 0) fixes no carbon and
            // makes no oxygen; oxygenation/sequestration are now a product of life, not of `climate_mode`.
            let bio = biosphere_activity(prev);
            let photo = photosynthesis_amount(atm_co2, ctx) * bio;
            move_carbon(arms, CARBON_ARM_ATM_CO2, CARBON_ARM_BIOMASS, photo);
            // Biogenic O2: produce atm-O2 by debiting reduced-gas (the reducing-equivalent consumed to
            // liberate O2). Paired ⇒ the SIGNED Redox sum is conserved. The amount scales with carbon
            // fixed (O2_PER_CARBON). DIRECTION: reduced-gas (−, reducing) → atm-O2 (+, oxidizing).
            let o2 = (photo * O2_PER_CARBON).max(0.0);
            move_redox(arms, REDOX_ARM_REDUCED_GAS, REDOX_ARM_ATM_O2, o2);

            let respired = (biomass * RESPIRATION_FRACTION).max(0.0);
            move_carbon(arms, CARBON_ARM_BIOMASS, CARBON_ARM_ATM_CO2, respired);

            let buried = (biomass * BURIAL_FRACTION).max(0.0);
            move_carbon(arms, CARBON_ARM_BIOMASS, CARBON_ARM_BURIED_ORGANIC, buried);
            // The buried organic carbon's reducing-equivalent shadows into the Redox buried-organic arm,
            // pulled from reduced-crust (the reducing-equivalent originates in the crust). Paired ⇒
            // signed sum conserved. DIRECTION: reduced-crust → buried-organic, a DEBIT of reduced-crust:
            // production CONSUMES (draws DOWN) the non-negative reduced-crust STOCK toward 0, which is
            // EXACTLY what makes the AC-P1-02c depletion regime reachable. The debit is CLAMPED to the
            // available non-negative reduced-crust balance so production depletes it toward EXACTLY 0 (the
            // floor) and NEVER overshoots negative — keeping the stored balance `>= 0` per the frozen
            // convention, so the depletion-terminal sees a genuinely-near-empty non-negative balance.
            let reduced_crust = arm_value(arms, REDOX_INVARIANT, REDOX_ARM_REDUCED_CRUST).max(0.0);
            let redox_buried = buried.min(reduced_crust);
            move_redox(
                arms,
                REDOX_ARM_REDUCED_CRUST,
                REDOX_ARM_BURIED_ORGANIC,
                redox_buried,
            );

            // BIOLOGICAL PHOSPHORUS UPTAKE (the limiting-nutrient fix): the active biosphere draws the
            // AVAILABLE limiting nutrient down (available cell 0 → buried cell 1), scaled by the SAME
            // biosphere-activity factor — so a productive bloom depletes its own phosphorus and its
            // productivity (which reads available P) self-limits. Paired within Phosphorus (NEVER
            // terminal); the weathering return leg in `move_phosphorus` re-exposes buried P, closing the
            // nutrient cycle THROUGH life. Phosphorus stays geology-owned (single-writer), so Life still
            // moves no conserved arm. A `>= 2`-cell Phosphorus array is required (available + buried).
            let nutrient = arms.arms(Invariant::Phosphorus);
            if nutrient.len() >= 2 {
                let available = nutrient.first().map_or(0.0, Stock::value).max(0.0);
                let uptake = (available * PHOSPHORUS_UPTAKE_FRACTION_MAX * bio).max(0.0);
                if is_movable(uptake) {
                    let _ = arms.transfer_arm(Invariant::Phosphorus, 0, 1, uptake);
                }
            }
        }

        // 2c. Surface Phosphorus: available ↔ buried-nutrient (NEVER terminal — SPEC §3.3). A paired
        //     move WITHIN the registered per-cell Phosphorus (`nutrient`) array between two distinct
        //     cells (weathering release vs burial). Only on a >= 2-cell world (needs two distinct cells).
        move_phosphorus(ctx, arms);

        // --- 3. ACCRUE the cross-tier deferred amounts for the DEEP slow tier to COMMIT (AC-MR-0d). The
        //     stored f64 persists (D-019) and is committed VERBATIM at the next macro-start. The surface
        //     subducts a small share of crustal carbon (crust → mantle-carbonate) and surface volatile
        //     (surface → mantle), modulated by a per-firing delivery draw. ---
        accrue_cross_tier(ctx, arms);

        // --- 4. AC-P1-02c depletion-terminal: a reduced-crust below the floor routes to the redox-ESCAPE
        //     TERMINAL sink (NOT oxidized-mineral), preserving the signed sum, at the step-floor. EMIT a
        //     Diagnostic on the landing. ---
        if route_depleted_reduced_crust(arms) {
            evs.push(Event::Diagnostic(Diagnostic {
                code: DEPLETION_TERMINAL_CODE,
            }));
        }

        // --- 5. OXYGENATION-transition beat (the Great Oxidation Event, BEATS-EMIT). The biogenic O2 leg
        //     (2b) just moved reduced-gas → atm-O2; read the committed POST-move free-oxygen and emit a
        //     beat ONCE, the firing it FIRST crosses `OXYGENATION_THRESHOLD` from below (anoxic → oxic).
        //     Gated on `before < threshold <= after` (the crossing edge), so a sustained-oxic atmosphere
        //     fires NO further beats. A deterministic committed transition (prev-vs-next O2 in canonical
        //     order — NO new draw); reuses `BeatKind` (no feed-schema bump, NF-6); NO reservoir move. ---
        let o2_after = arm_value(arms, REDOX_INVARIANT, REDOX_ARM_ATM_O2);
        if o2_before < OXYGENATION_THRESHOLD && o2_after >= OXYGENATION_THRESHOLD {
            evs.push(Event::Beat(BeatKind::at(
                OXYGENATION_BEAT_LABEL,
                ctx.macro_tick,
            )));
        }

        Ok(())
    }
}

/// Write the surface sub-component's owned per-cell `SoA` fields and return a REPRESENTATIVE exposed-
/// silicate area (cell 0's, or `0.0` on a `0`-cell world) that scales the global weathering drawdown.
///
/// `continental_area` rises with sea level falling (emergent land) — a bounded rational map of the
/// committed `sea_level` (more sea ⇒ less exposed continent); `exposed_silicate_area` is the continental
/// fraction with fresh silicate (continental area · a weathering draw); `sediment` accumulates with a
/// per-cell sediment draw + temperature; `mineral_stocks` projects the committed oxidized-mineral arm +
/// sediment. All maps are RATIONAL (NO transcendental — NF-1) and clamped to `[0, 1]`.
fn write_owned_fields(ctx: &StepCtx, prev: &WorldState, next: &mut WorldState) -> f64 {
    let n = next.n_cells;
    let mut representative = 0.0;
    // M7.6 (DEPTH-INTERIOR — felsic differentiation read-through): the committed continental-crust
    // silicate stock (Interior grows it mantle→crust over deep time). Continental area rises with this
    // stock so the continents GROW as differentiation proceeds — instead of being a bare `1 - sea_level`
    // diagnostic. The stock is a bounded `[0, 1]` ADDITIVE contribution (a saturating map of the crust
    // arm). At the genesis crust value (0 — differentiation_rate neutral 0.0 ⇒ no felsic flux) this
    // contribution is EXACTLY 0, so `continental_area == (1 - sea_level)` BYTE-IDENTICAL to pre-M7.6
    // (OD-7). A pure rational fn of committed state (NO transcendental, NO draw — NF-1).
    let crust_area = continental_crust_area(prev);
    for cell in 0..n {
        let coord = u32::try_from(cell).unwrap_or(u32::MAX);

        // Continental area: emergent land rises as sea level falls (1 - sea_level), GROWN by the
        // committed continental-crust silicate stock (felsic differentiation), bounded.
        let sea = prev
            .sea_level
            .get(cell)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let continental = ((1.0 - sea) + crust_area).clamp(0.0, 1.0);
        next.continental_area[cell] = continental;

        // OROGRAPHY (truthful mountains): a leaky integrator over deep time. Tectonic UPLIFT raises
        // elevation on continental crust at ACTIVE (mobile/episodic) margins — weighted by a TICK-INVARIANT
        // per-cell susceptibility so mountain belts rise in STABLE places (not wandering noise) — and water
        // EROSION wears it back down (faster on wet, high-sea-level cells). Genesis-zero (the committed
        // `activity` is 0 at genesis ⇒ NO uplift ⇒ a young world is FLAT; ranges build as the world becomes
        // dynamically active). Pure rational fn of committed state + a reserved draw (NF-1); NON-conserved
        // diagnostic (touches no reservoir arm — NF-2).
        let prev_oro = prev
            .orography
            .get(cell)
            .copied()
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        // SPATIALLY-COHERENT orogenic susceptibility: a deterministic fractal of the cell's real (lat, lon)
        // centroid, so neighbouring cells share continent-scale structure (mountain BELTS + coherent
        // highlands), NOT independent per-cell noise. Rational only (hash + cubic smoothstep + lerp — NO
        // transcendental, NF-1), seed-addressed (a different world ⇒ different continents).
        let (lat, lon) = ctx.grid.centroid(coord);
        let susc = orogenic_fbm(lat, lon, ctx.seed);
        // PRIMORDIAL relief: present from genesis (a born-with-mountains world), per-cell, on continental
        // crust. Elevation is never below this floor — so a "mature" world already has its ranges, and
        // erosion only wears away the YOUNG tectonic uplift that has risen above the primordial baseline.
        let primordial = (OROGENY_PRIMORDIAL * susc * continental).clamp(0.0, 1.0);
        let tect = tectonic_activity(prev.tectonic_mode, prev.activity);
        let uplift = OROGENY_UPLIFT_RATE * continental * tect * susc * (1.0 - prev_oro);
        let erosion = OROGENY_EROSION_RATE * prev_oro * (0.35 + sea);
        let evolved = (prev_oro + uplift - erosion).clamp(0.0, 1.0);
        next.orography[cell] = evolved.max(primordial);

        // Exposed-silicate area: a draw-modulated fraction of the continental area (tectonic uplift /
        // fresh exposure). Bounded rational.
        let weather_draw = draw_unit(GeologySurfaceEngine::cell_addr(ctx, coord, GEO_WEATHER));
        let exposed = exposed_silicate(continental, weather_draw);
        next.exposed_silicate_area[cell] = exposed;

        // Sediment: accumulates with weathering/erosion (a per-cell sediment draw) scaled by warmth
        // (more weathering when warmer). Bounded rational.
        let temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0).max(0.0);
        let sed_draw = draw_unit(GeologySurfaceEngine::cell_addr(ctx, coord, GEO_SEDIMENT));
        next.sediment[cell] = sediment_of(exposed, temp, sed_draw);

        // Mineral stocks: a projection of the committed surface oxidized-mineral content + sediment.
        // NON-conserved diagnostic (the conserved oxidized-mineral lives in the Redox arm).
        next.mineral_stocks[cell] = mineral_stocks_of(next.sediment[cell], exposed);

        if cell == 0 {
            representative = exposed;
        }
    }
    representative
}

/// The orogenic tectonic-activity factor `[0, 1]` driving mountain UPLIFT: the committed dynamical
/// `activity` scalar (D-016) GATED by the tectonic regime (mobile margins build mountains fastest,
/// episodic less, a stagnant lid barely at all). EXACTLY `0` at genesis (`activity == 0`) ⇒ no uplift ⇒
/// orography stays genesis-zero (a young world is flat — the OD-7 anchor). Rational / total (NF-1/NF-7).
fn tectonic_activity(mode: TectonicMode, activity: f64) -> f64 {
    let base = match mode {
        TectonicMode::Mobile => 1.0,
        TectonicMode::Episodic => 0.6,
        TectonicMode::Stagnant => 0.2,
    };
    let a = if activity.is_finite() {
        activity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (base * a).clamp(0.0, 1.0)
}

/// A coherent fractal value-noise (4 octaves) of a cell's `(lat, lon)` in `[0, 1]` — the spatially
/// correlated orogenic-susceptibility / primordial-relief field. RATIONAL only: integer hashing + a
/// cubic smoothstep + linear interpolation, NO transcendental (NF-1), deterministic per build. Continent
/// scale (~10 lattice cells around the equator) so it forms belts, not per-cell speckle.
fn orogenic_fbm(lat: f64, lon: f64, seed: u64) -> f64 {
    let x = (lon + 180.0) / 36.0;
    let y = (90.0 - lat) / 36.0;
    let mut e = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut o = 0u64;
    while o < 4 {
        e += amp * orogenic_vnoise(x * freq, y * freq, seed.wrapping_add(o.wrapping_mul(1013)));
        amp *= 0.5;
        freq *= 2.1;
        o += 1;
    }
    e.clamp(0.0, 1.0)
}

/// Bilinear value-noise at `(x, y)` with a cubic-smoothed interpolant (rational; NF-1).
#[allow(clippy::many_single_char_names, clippy::cast_possible_truncation)]
fn orogenic_vnoise(x: f64, y: f64, seed: u64) -> f64 {
    let ix = x.floor();
    let iy = y.floor();
    let fx = orogenic_smooth(x - ix);
    let fy = orogenic_smooth(y - iy);
    let (ix, iy) = (ix as i64, iy as i64);
    let a = orogenic_hash(ix, iy, seed);
    let b = orogenic_hash(ix + 1, iy, seed);
    let c = orogenic_hash(ix, iy + 1, seed);
    let d = orogenic_hash(ix + 1, iy + 1, seed);
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy
}

/// Cubic smoothstep `3t² − 2t³` (rational).
fn orogenic_smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// A deterministic integer hash of a lattice point → `[0, 1)` (rational; wrapping integer ops).
#[allow(clippy::cast_sign_loss, clippy::cast_precision_loss)]
fn orogenic_hash(ix: i64, iy: i64, seed: u64) -> f64 {
    let mut h = (ix as u64).wrapping_mul(0x1657_4c1d)
        ^ (iy as u64).wrapping_mul(0x2779_8a8f)
        ^ seed.wrapping_mul(0x0589_7635);
    h = (h ^ (h >> 13)).wrapping_mul(0x4bf5_1a3b);
    h ^= h >> 17;
    ((h & 0xffff) as f64) / 65535.0
}

/// The continental-area contribution of the committed continental-crust silicate stock (M7.6
/// DEPTH-INTERIOR — felsic differentiation read-through). The Interior engine grows the
/// [`SILICATE_ARM_CONTINENTAL_CRUST`] stock mantle→crust over deep time; this maps that conserved
/// stock to a bounded `[0, 1)` ADDITIVE continental-area contribution via the monotone saturating
/// map `x/(1+x)` (finite, rational — NO transcendental, NF-1). A genesis-zero crust (the
/// `differentiation_rate`-neutral 0.0 ⇒ no felsic flux) yields EXACTLY `0.0`, so adding it leaves
/// `continental_area` BIT-IDENTICAL to the bare `1 - sea_level` diagnostic (OD-7). A non-finite /
/// negative stock is treated as `0` (totality, NF-7).
fn continental_crust_area(prev: &WorldState) -> f64 {
    let crust = prev
        .silicate_arms()
        .get(SILICATE_ARM_CONTINENTAL_CRUST)
        .map_or(0.0, Stock::value);
    if !crust.is_finite() || crust <= 0.0 {
        // Genesis-zero (or degenerate) crust ⇒ EXACTLY 0.0 ⇒ continental_area is byte-identical to the
        // bare `1 - sea_level` diagnostic (the OD-7 neutral anchor).
        return 0.0;
    }
    // Saturating monotone map x/(1+x): finite, in [0, 1), bit-stable, RATIONAL only.
    crust / (1.0 + crust)
}

/// MOVE a paired Carbon flux `from → to` via [`Reservoirs::transfer_arm`] — the SOLE mover of the
/// SURFACE Carbon cells (D-018; deep's CRUST/MANTLE cells are NEVER passed here). Every transfer is a
/// CLOSED paired flux (debit == credit), so Carbon closes by construction (the engine runs no closure
/// check — the host does). A zero / non-positive amount is a no-op; any
/// [`ages_world::CellTransferError`] is a TOTAL no-op for that flux (NF-7).
fn move_carbon(arms: &mut Reservoirs, from: usize, to: usize, amount: f64) {
    if !is_movable(amount) {
        return;
    }
    let _ = arms.transfer_arm(Invariant::Carbon, from, to, amount);
}

/// MOVE a paired SIGNED-Redox flux `from → to` via [`Reservoirs::transfer_arm`] — the SOLE mover of the
/// Redox arm (D-018). The pairing (one `amount` binding both legs) is EXACTLY what preserves the SIGNED
/// electron-equivalent sum (the substrate sums signed arm values; a paired move leaves the sum
/// bit-unchanged). A zero / non-positive amount is a no-op; any [`ages_world::CellTransferError`] is a
/// TOTAL no-op for that flux (NF-7).
fn move_redox(arms: &mut Reservoirs, from: usize, to: usize, amount: f64) {
    if !is_movable(amount) {
        return;
    }
    let _ = arms.transfer_arm(REDOX_INVARIANT, from, to, amount);
}

/// MOVE the surface Phosphorus available ↔ buried-nutrient flux WITHIN the registered per-cell
/// [`Invariant::Phosphorus`] (`nutrient`) array, between cell 0 (available) and cell 1 (buried) — NEVER
/// terminal (SPEC §3.3). A paired move ⇒ Phosphorus closes per transition (AC-P1-01). Requires a
/// `>= 2`-cell world (two distinct cells); a 0/1-cell world is a no-op. The amount is a draw-modulated
/// fraction of cell 0's available stock. Any [`ages_world::CellTransferError`] is a TOTAL no-op (NF-7).
///
/// P1-STRUCTURE NOTE (honest scope, D-001): available/buried are modelled here as the two SPATIAL cells
/// 0/1 of the single registered Phosphorus array — a deterministic, conserving, never-terminal PLACEHOLDER
/// proxy, not yet distinct reservoir-species cells. Distinct `available`/`buried` arm cells (like Carbon's
/// cell split) are a future refinement; the conservation + single-writer + never-terminal contract holds
/// for the proxy as-is.
fn move_phosphorus(ctx: &StepCtx, arms: &mut Reservoirs) {
    let nutrient = arms.arms(Invariant::Phosphorus);
    if nutrient.len() < 2 {
        return;
    }
    let available = nutrient.first().map_or(0.0, Stock::value).max(0.0);
    let draw = draw_unit(GeologySurfaceEngine::cell_addr(ctx, 0, GEO_SEDIMENT));
    let frac = (PHOSPHORUS_FRACTION_MAX * clamp_unit(draw)).clamp(0.0, PHOSPHORUS_FRACTION_MAX);
    let amount = (available * frac).max(0.0);
    if !is_movable(amount) {
        return;
    }
    // available (cell 0) → buried-nutrient (cell 1). Paired, within Phosphorus, NEVER terminal.
    let _ = arms.transfer_arm(Invariant::Phosphorus, 0, 1, amount);

    // RETURN leg (nutrient cycle): a smaller share of the BURIED pool weathers back to AVAILABLE, so the
    // limiting nutrient is REPLENISHED (uplift + weathering re-exposing buried sediment) instead of the
    // available stock draining one-way to ~0. Read the buried stock FRESH (after the burial above) so the
    // recycle acts on the current buried pool. Paired, within Phosphorus, never terminal. A genesis-zero
    // buried pool ⇒ amount 0 ⇒ no-op ⇒ byte-neutral at the dry anchor (OD-7).
    let buried = arms
        .arms(Invariant::Phosphorus)
        .get(1)
        .map_or(0.0, Stock::value)
        .max(0.0);
    let recycle_draw = draw_unit(GeologySurfaceEngine::cell_addr(ctx, 0, GEO_RECYCLE));
    let recycle_frac = (PHOSPHORUS_RECYCLE_FRACTION_MAX * clamp_unit(recycle_draw))
        .clamp(0.0, PHOSPHORUS_RECYCLE_FRACTION_MAX);
    let recycled = (buried * recycle_frac).max(0.0);
    if is_movable(recycled) {
        // buried-nutrient (cell 1) → available (cell 0). Paired, within Phosphorus, NEVER terminal.
        let _ = arms.transfer_arm(Invariant::Phosphorus, 1, 0, recycled);
    }
}

/// ACCRUE the cross-tier deferred amounts the DEEP slow tier COMMITS at the next macro-start (AC-MR-0d).
/// The surface tier subducts a small share of crustal carbon (Carbon `CRUST → MANTLE_CARBONATE`) and
/// surface volatile ([`DEEP_VOLATILE_INVARIANT`] `SURFACE → MANTLE`), modulated by a per-firing delivery
/// draw. Each [`Reservoirs::accrue_deferred`] adds to ONE persisted stored `f64` per `(inv, from, to)`
/// triple (D-019); the deep tier transfers that EXACT stored `f64` VERBATIM (bit-identical, AC-MR-0d) —
/// it is NEVER re-derived. `accrue_deferred` moves NO quantity itself (it only records the amount).
///
/// The accrued amount is a fixed per-firing share (`SUBDUCTION_FRACTION` modulated by the delivery
/// draw) of a reference scale, so it is positive + finite + bounded. The surface arms it conceptually
/// debits (crust / surface-volatile) are deep-owned for the COMMIT, so the surface only RECORDS the
/// integrated amount; the deep tier applies the paired transfer.
fn accrue_cross_tier(ctx: &StepCtx, arms: &mut Reservoirs) {
    let delivery = draw_unit(GeologySurfaceEngine::cell_addr(ctx, 0, GEO_DELIVERY));
    let frac = clamp_unit(delivery);

    // OUTGASSING (mantle → surface): the interior DEGASSES a share of its MANTLE deep-volatile and
    // mantle-nitrogen budgets to the SURFACE / CRUST each firing — refilling surface water and thickening
    // the atmosphere over deep time. The accrued amount is a bounded share of the committed mantle arm
    // (read DEFENSIVELY), so a genesis-zero mantle accrues 0 ⇒ no-op ⇒ byte-neutral at the dry anchor
    // (OD-7). Accrued into the PERSISTED ledger for the deep tier's bit-identical commit (it never moves
    // quantity here). A DISTINCT `(inv, from, to)` triple from the subduction below ⇒ a separate ledger
    // entry (the two directions net at commit; the invariant total is preserved either way).
    let mantle_volatile = arms
        .arms(DEEP_VOLATILE_INVARIANT)
        .get(DEEP_VOLATILE_ARM_MANTLE)
        .map_or(0.0, Stock::value)
        .max(0.0);
    let outgas_volatile = (OUTGASSING_FRACTION * frac * mantle_volatile).max(0.0);
    if is_movable(outgas_volatile) {
        arms.accrue_deferred(
            DEEP_VOLATILE_INVARIANT,
            DEEP_VOLATILE_ARM_MANTLE,
            DEEP_VOLATILE_ARM_SURFACE,
            outgas_volatile,
        );
    }
    let mantle_nitrogen = arms
        .arms(Invariant::Nitrogen)
        .get(NITROGEN_ARM_MANTLE)
        .map_or(0.0, Stock::value)
        .max(0.0);
    let outgas_nitrogen = (OUTGASSING_FRACTION * frac * mantle_nitrogen).max(0.0);
    if is_movable(outgas_nitrogen) {
        arms.accrue_deferred(
            Invariant::Nitrogen,
            NITROGEN_ARM_MANTLE,
            NITROGEN_ARM_CRUST,
            outgas_nitrogen,
        );
    }

    // VOLCANIC CO2 OUTGASSING (mantle carbonate → atmosphere) — the RETURN leg of the carbonate-silicate
    // thermostat. Temperature-driven weathering banks atmospheric CO2 into the deep `MANTLE_CARBONATE`
    // reservoir (the drawdown/cooling leg); volcanism returns a share of that banked carbon to the air,
    // INDEPENDENT of surface temperature — so it KEEPS DEGASSING even on a frozen world where weathering
    // (the sink) has shut off. That asymmetry is the real Snowball-escape mechanism: CO2 accumulates →
    // greenhouse warms → the ice melts. Closes the deep-carbon ↔ climate loop (without it, weathering
    // would bank carbon one-way and a cold world could never recover its CO2). A genesis-zero carbonate
    // arm accrues 0 ⇒ byte-neutral at the anchor (OD-7); paired at commit ⇒ Carbon conserved.
    let mantle_carbonate = arms
        .arms(Invariant::Carbon)
        .get(CARBON_ARM_MANTLE_CARBONATE)
        .map_or(0.0, Stock::value)
        .max(0.0);
    let volcanic_co2 = (VOLCANIC_CO2_FRACTION * frac * mantle_carbonate).max(0.0);
    if is_movable(volcanic_co2) {
        arms.accrue_deferred(
            Invariant::Carbon,
            CARBON_ARM_MANTLE_CARBONATE,
            CARBON_ARM_ATM_CO2,
            volcanic_co2,
        );
    }

    // SUBDUCTION (surface → mantle): the surface tier subducts a small FIXED share of crustal carbon
    // (Carbon `CRUST → MANTLE_CARBONATE`) and surface volatile (`SURFACE → MANTLE`) — the recycling leg.
    let share = (SUBDUCTION_FRACTION * frac).clamp(0.0, SUBDUCTION_FRACTION);
    if !is_movable(share) {
        return;
    }
    // The integrated cross-tier amount this firing (a bounded, finite, positive share). Accrued into the
    // PERSISTED ledger (D-019) for the deep tier's bit-identical commit.
    arms.accrue_deferred(
        Invariant::Carbon,
        CARBON_ARM_CRUST,
        CARBON_ARM_MANTLE_CARBONATE,
        share,
    );
    arms.accrue_deferred(
        DEEP_VOLATILE_INVARIANT,
        DEEP_VOLATILE_ARM_SURFACE,
        DEEP_VOLATILE_ARM_MANTLE,
        share,
    );
}

/// AC-P1-02c: route a depleted reduced-crust to the redox-ESCAPE TERMINAL sink (NOT oxidized-mineral) at
/// the step-floor, via [`ages_conserve::depletion_plan`] + a paired [`Reservoirs::transfer_arm`],
/// preserving the SIGNED sum. Returns `true` iff a depletion-terminal landing occurred (so the caller
/// emits a Diagnostic).
///
/// Per the FROZEN sign convention (identical in `state.rs`), reduced-crust is a NON-NEGATIVE STOCK of
/// reducing-equivalents that production DEBITS toward `0` (it DEPLETES). The depletion plan is evaluated
/// on its RAW (non-negative) balance — `depletion_plan` itself only fires for `0 <= balance <= floor`
/// (a NEGATIVE balance returns `None`, never retired). The plan moves the WHOLE remaining balance to
/// escape, so reduced-crust lands at EXACTLY `0` (drawn DOWN to its floor, in the SAME direction
/// production drives it) and the reducing-equivalent leaves the system via escape (signed-sum preserved
/// by the pairing AND the routing — escape participates in the sum; oxidized-mineral would too but is the
/// WRONG semantic destination per AC-P1-02c, and is left UNTOUCHED). Total / no-panic: a non-depleted
/// (above-floor or negative) or out-of-range arm is a no-op returning `false`.
fn route_depleted_reduced_crust(arms: &mut Reservoirs) -> bool {
    // The RAW (non-negative) balance — NOT its magnitude. Using `abs()` would (a) defeat the
    // `balance >= 0` guard and (b) for a negative balance transfer reduced-crust FURTHER from 0 (the
    // wrong direction). The convention guarantees production only ever DEBITS a non-negative stock toward
    // 0, so the genuinely-reachable depleting regime is `0 <= balance <= floor`, exactly what fires here.
    let balance = arm_value(arms, REDOX_INVARIANT, REDOX_ARM_REDUCED_CRUST);
    let from = ArmId::reservoir(REDOX_INVARIANT, redox_arm_u32(REDOX_ARM_REDUCED_CRUST));
    let sink = ArmId::terminal(REDOX_INVARIANT, redox_arm_u32(REDOX_ARM_ESCAPE));
    let Some(plan) = depletion_plan(from, sink, balance, R_MAX, EPSILON_DEPLETION) else {
        return false;
    };
    if !is_movable(plan.amount) {
        // At exactly zero magnitude the plan amount is 0 — nothing to move; not a landing.
        return false;
    }
    // Execute the plan as the paired transfer at the step-floor: reduced-crust → redox-escape (TERMINAL).
    // Paired ⇒ the SIGNED Redox sum is preserved bit-exactly. NOT oxidized-mineral (AC-P1-02c).
    let moved = arms.transfer_arm(
        REDOX_INVARIANT,
        REDOX_ARM_REDUCED_CRUST,
        REDOX_ARM_ESCAPE,
        plan.amount,
    );
    moved.is_ok()
}

/// The silicate-weathering CO2 drawdown amount: a bounded fraction of atmospheric CO2 scaled by the
/// exposed-silicate area + a per-firing draw (warmer / more-exposed ⇒ faster weathering). Always finite,
/// non-negative, bounded by `atm_co2 · WEATHERING_FRACTION_MAX`. RATIONAL only.
fn weathering_amount(atm_co2: f64, exposed: f64, draw: f64) -> f64 {
    let co2 = finite_nonneg(atm_co2);
    let e = clamp_unit(exposed);
    let d = clamp_unit(draw);
    let fraction = (WEATHERING_FRACTION_MAX * e * d).clamp(0.0, WEATHERING_FRACTION_MAX);
    (co2 * fraction).max(0.0)
}

/// The carbonate-silicate CO2 drawdown amount (the THERMOSTAT leg): a bounded fraction of atmospheric CO2
/// scaled by the exposed-silicate area AND a TEMPERATURE factor (warmer ⇒ faster silicate weathering — the
/// stabilizing negative feedback). The warmth factor is a bounded rational saturation `t/(t+1)` of the
/// representative mean temperature, so a cold world precipitates little and a hot world draws CO2 down hard.
/// Always finite, non-negative, bounded by `atm_co2 · CARBONATE_PRECIP_FRACTION_MAX`. RATIONAL only (NF-1).
fn carbonate_precip_amount(atm_co2: f64, exposed: f64, mean_temp: f64) -> f64 {
    let co2 = finite_nonneg(atm_co2);
    let e = clamp_unit(exposed);
    let t = finite_nonneg(mean_temp);
    let warmth = t / (t + 1.0); // [0, 1): warmer ⇒ faster weathering
    let fraction =
        (CARBONATE_PRECIP_FRACTION_MAX * e * warmth).clamp(0.0, CARBONATE_PRECIP_FRACTION_MAX);
    (co2 * fraction).max(0.0)
}

/// The photosynthetic CO2 → biomass drawdown amount: a bounded, draw-modulated fraction of atmospheric
/// CO2. Always finite, non-negative, bounded by `atm_co2 · PHOTOSYNTHESIS_FRACTION_MAX`. RATIONAL only.
fn photosynthesis_amount(atm_co2: f64, ctx: &StepCtx) -> f64 {
    let co2 = finite_nonneg(atm_co2);
    let draw = draw_unit(GeologySurfaceEngine::cell_addr(ctx, 0, GEO_DELIVERY));
    let fraction =
        (PHOTOSYNTHESIS_FRACTION_MAX * clamp_unit(draw)).clamp(0.0, PHOTOSYNTHESIS_FRACTION_MAX);
    (co2 * fraction).max(0.0)
}

/// The BIOSPHERE-ACTIVITY scalar ∈ [0, 1) gating the biogenic photosynthesis leg on ACTUAL life — the
/// committed total gross primary productivity Σ`prev.gpp` mapped through the saturating
/// `s/(s+`[`BIOSPHERE_ACTIVITY_HALF`]`)`. This is the fix for the decoupled-biosignature defect: a
/// climate-temperate but LIFELESS world has Σgpp = 0 ⇒ factor 0 ⇒ NO biogenic CO2 drawdown and NO
/// biogenic O2, so oxygenation and carbon sequestration become a PRODUCT of the realized biosphere
/// rather than of `climate_mode` alone. A productive biosphere saturates toward 1 (≈ the historical
/// full-strength leg). Reads the committed `prev` (Life id 6 fires before Geology-surface id 5? — NO:
/// the read is one-MACRO-step lagged via `prev` exactly like Civilizations reads `prev.gpp`, so it is a
/// committed, deterministic, read-old value). Total / no-panic: every read is `.get`-free iteration over
/// the owned `Vec`, each value sanitized by `finite_nonneg`.
fn biosphere_activity(prev: &WorldState) -> f64 {
    let mut total = 0.0;
    for &g in &prev.gpp {
        total += finite_nonneg(g);
    }
    // Saturating, bounded [0, 1): lifeless (total 0) → 0; productive → toward 1. Denominator is `total +
    // k` with k > 0 so it is always finite and never divides by zero.
    total / (total + BIOSPHERE_ACTIVITY_HALF)
}

/// The exposed-silicate area: a draw-modulated fraction of the continental area (tectonic uplift / fresh
/// exposure). Bounded `[0, 1]`, RATIONAL.
fn exposed_silicate(continental: f64, draw: f64) -> f64 {
    let c = clamp_unit(continental);
    let d = clamp_unit(draw);
    (c * (0.5 + 0.5 * d)).clamp(0.0, 1.0)
}

/// The per-cell sediment load: rises with exposed silicate + warmth + a per-cell draw (weathering/erosion
/// product). A bounded rational saturation in `[0, 1]`. RATIONAL only.
fn sediment_of(exposed: f64, temp: f64, draw: f64) -> f64 {
    let e = clamp_unit(exposed);
    let t = finite_nonneg(temp);
    let d = clamp_unit(draw);
    // A bounded combination; saturate via x/(1+x) so it stays in [0, 1).
    let x = e * (1.0 + t) * d;
    clamp_unit(x / (1.0 + x))
}

/// The per-cell surface mineral stocks: a projection of the sediment load + exposed-silicate (oxidized /
/// precipitated mineral). Bounded `[0, 1]`, RATIONAL. NON-conserved diagnostic.
fn mineral_stocks_of(sediment: f64, exposed: f64) -> f64 {
    let s = clamp_unit(sediment);
    let e = clamp_unit(exposed);
    clamp_unit(0.5 * s + 0.5 * e * s)
}

/// Read the committed value of one arm of `inv` from the lent [`Reservoirs`] handle (Mi2-correct: reads
/// `arms`, never `next`). Returns `0.0` for an unregistered invariant / out-of-range arm (total, no panic).
fn arm_value(arms: &Reservoirs, inv: Invariant, arm: usize) -> f64 {
    arms.arms(inv).get(arm).map_or(0.0, Stock::value)
}

/// Convert a Redox arm index `usize` to the `u32` an [`ArmId`] carries (the arm indices are small fixed
/// constants well within `u32`; a defensive saturating cast keeps the map total, never a panic).
fn redox_arm_u32(arm: usize) -> u32 {
    u32::try_from(arm).unwrap_or(u32::MAX)
}

/// Whether `x` is a strictly-positive finite amount worth moving (a clean guard that avoids a negated
/// partial-order comparison — `NaN` and non-positive values are NOT movable).
fn is_movable(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

/// Map any input to a finite, non-negative value (`NaN`/`∞` → `0.0`). Keeps the qualitative rational
/// maps TOTAL (NF-7) — an infinite input must not produce a `NaN` ratio.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Clamp a value into the finite band `[0, 1]` (the owned diagnostic fields are always bounded/finite).
/// A non-finite input maps to `0.0` (defensive — the maps already bound it).
fn clamp_unit(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Geology-surface engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `5` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(GeologySurfaceEngine::new())
}

/// Build a host [`EngineSet`] with the full Wave-2 set: Star (1), Interior (2), Climate (3),
/// Geology-deep (4), Geology-surface (5). Star/Interior drive Energy; Climate drives the surface balance
/// and Volatile escape; Geology-surface moves the mass-closed C/N/O2 redox loop plus Phosphorus and
/// ACCRUES the cross-tier deferred; Geology-deep COMMITS that deferred at the next macro-start (so the
/// Carbon, Nitrogen, Redox, Phosphorus, and deep-Volatile cross-rate all close end-to-end — AC-P1-01
/// and AC-MR-0d).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1/2/3/4/5 are
/// in-range and distinct — surfaced honestly, NF-7).
pub fn full_geology_surface_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(crate::StarEngine::new())?
        .register(crate::InteriorEngine::new())?
        .register(crate::ClimateEngine::new())?
        .register(crate::GeologyDeepEngine::new())?
        .register(GeologySurfaceEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_numerics::SLOW_TIER_SENTINEL;
    use ages_schedule::EpochClass;
    use ages_world::{
        CARBON_ARM_COUNT, REDOX_ARM_COUNT, REDOX_ARM_OXIDIZED_MINERAL, SILICATE_ARM_MANTLE_BUDGET,
        SILICATE_INVARIANT,
    };

    const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
    const TEST_DSV: u16 = 1;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::SterileQuiescent,
        }
    }

    fn world(n_cells: usize) -> WorldState {
        WorldState::with_dims(n_cells, 0)
    }

    fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
        }
    }

    fn surface_only() -> EngineSet {
        engine_set().expect("geology-surface id 5 registers")
    }

    fn full_set() -> EngineSet {
        full_geology_surface_set().expect("star+interior+climate+geo-deep+geo-surface register")
    }

    /// A leaked default fixture grid for this engine's ctx-builder — `GeologySurface` does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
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

    /// Sum of an invariant's arm array (the host's closure basis), read from committed `WorldState`.
    fn carbon_sum(ws: &WorldState) -> f64 {
        ws.carbon_arms().iter().map(Stock::value).sum()
    }
    fn redox_sum(ws: &WorldState) -> f64 {
        ws.redox_arms().iter().map(Stock::value).sum()
    }
    fn phosphorus_sum(ws: &WorldState) -> f64 {
        ws.nutrient().iter().map(Stock::value).sum()
    }
    fn energy_sum(ws: &WorldState) -> f64 {
        ws.energy_arms().iter().map(Stock::value).sum()
    }
    fn nitrogen_sum(ws: &WorldState) -> f64 {
        ws.nitrogen_arms().iter().map(Stock::value).sum()
    }
    fn deep_volatile_sum(ws: &WorldState) -> f64 {
        ws.deep_volatile_arms().iter().map(Stock::value).sum()
    }
    fn volatile_sum(ws: &WorldState) -> f64 {
        ws.volatile_arms().iter().map(Stock::value).sum()
    }

    /// Seed an arm of an invariant by debiting another arm (positivity is upstream; a paired seed keeps
    /// the invariant's sum at its genesis value — here we deliberately offset two arms so a source is
    /// positive and the sink negative, which is FINE: closure checks the SUM, not per-arm sign).
    fn seed_arm(ws: &mut WorldState, inv: Invariant, from: usize, to: usize, amount: f64) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(inv, from, to, amount).expect("seed arm");
        });
    }

    #[test]
    fn surface_registers_with_id_five_intermediate() {
        assert_eq!(GeologySurfaceEngine::ID, 5);
        assert_eq!(GeologySurfaceEngine::RATE, RateClass::Intermediate);
        assert!(engine_set().is_ok());
        assert!(full_geology_surface_set().is_ok());
        // The Carbon arm grew to 5 (deep's 2 + the 3 surface cells); Redox is the 6-arm signed ledger.
        assert_eq!(CARBON_ARM_COUNT, 5);
        assert_eq!(REDOX_ARM_COUNT, 6);
        // The surface Carbon cells are disjoint from deep's CRUST/MANTLE cells (indices 0/1). Pinned by
        // value (a const `>` assertion is a compile-time-constant lint).
        assert_eq!(CARBON_ARM_CRUST, 0);
        assert_eq!(CARBON_ARM_MANTLE_CARBONATE, 1);
        assert_eq!(CARBON_ARM_ATM_CO2, 2);
        assert_eq!(CARBON_ARM_BURIED_ORGANIC, 3);
        assert_eq!(CARBON_ARM_BIOMASS, 4);
    }

    #[test]
    fn distinct_id_from_deep_no_collision() {
        // OQ-P1-B / D-018: surface (5) and deep (4) are distinct Engine IDs; both register together.
        assert_ne!(GeologySurfaceEngine::ID, crate::GeologyDeepEngine::ID);
        assert!(full_geology_surface_set().is_ok());
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the purpose tags are pinned and reach distinct coordinates.
        assert_eq!(GEO_WEATHER, 0);
        assert_eq!(GEO_SEDIMENT, 1);
        assert_eq!(GEO_DELIVERY, 2);
        assert_eq!(GEO_RECYCLE, 3);
        let ctx = sub_ctx(TEST_SEED, 1);
        let w = GeologySurfaceEngine::cell_addr(&ctx, 0, GEO_WEATHER);
        let s = GeologySurfaceEngine::cell_addr(&ctx, 0, GEO_SEDIMENT);
        let d = GeologySurfaceEngine::cell_addr(&ctx, 0, GEO_DELIVERY);
        let r = GeologySurfaceEngine::cell_addr(&ctx, 0, GEO_RECYCLE);
        let all = [w, s, d, r];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose coordinates must be distinct");
            }
        }
        // The slow-tier sentinel is NOT used here (intermediate tier fires per sub-step).
        assert_ne!(ctx.sub_step_coord, SLOW_TIER_SENTINEL);
    }

    #[test]
    fn ac_p1_01_carbon_redox_phosphorus_close_per_transition() {
        // AC-P1-01: with the full set + seeded surface arms, step_with returns Ok (the host's
        // per-invariant closure check PASSED for Carbon/Nitrogen/Redox/Phosphorus) and each per-reservoir
        // sum (incl. the SIGNED Redox sum) is conserved bit-exactly across the transition.
        let mut prev = world(8);
        // Seed a warm, clement world so the biological loop is active and the moves are non-trivial.
        prev.climate_mode = ClimateMode::Temperate;
        for v in &mut prev.insolation {
            *v = 1.5;
        }
        for v in &mut prev.sea_level {
            *v = 0.3;
        }
        // Seed the surface Carbon cells (atm-CO2, biomass) + a signed Redox ledger.
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1000.0,
        );
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_BIOMASS,
            200.0,
        );
        // Redox: make atm-O2 positive (oxidizing) and reduced-gas/reduced-crust negative (reducing) — a
        // signed ledger whose SUM is what closes.
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_REDUCED_GAS,
            REDOX_ARM_ATM_O2,
            500.0,
        );
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_ATM_O2,
            REDOX_ARM_REDUCED_CRUST,
            800.0,
        );
        // Phosphorus: seed cell 0 (available) positive.
        seed_arm(&mut prev, Invariant::Phosphorus, 1, 0, 100.0);

        let c_before = carbon_sum(&prev);
        let r_before = redox_sum(&prev);
        let p_before = phosphorus_sum(&prev);

        let (next, _evs) =
            step_with(&prev, &schedule(4), &full_set(), run_ctx(TEST_SEED, 3)).expect("closes");

        // step_with returning Ok IS the AC-P1-01 proof (the host ran `assert_closure` per invariant,
        // incl. the SIGNED Redox Σ|arms| tolerance — L15 — and it PASSED, else step_with would Err). Here
        // we additionally confirm each invariant's re-summed total agrees within the same FP tolerance.
        // (A naive left-fold re-sum is NOT bit-stable when arm magnitudes differ, even though each paired
        // `transfer` conserves the TRUE sum bit-exactly — so we compare within ε_tol, as the host does.)
        let r_mag: f64 = next.redox_arms().iter().map(|s| s.value().abs()).sum();
        let c_mag: f64 = next.carbon_arms().iter().map(|s| s.value().abs()).sum();
        let p_mag: f64 = next.nutrient().iter().map(|s| s.value().abs()).sum();
        let tol = |mag: f64| f64::EPSILON * mag.max(1.0) * 64.0;
        assert!(
            (c_before - carbon_sum(&next)).abs() <= tol(c_mag),
            "Carbon conserved"
        );
        assert!(
            (r_before - redox_sum(&next)).abs() <= tol(r_mag),
            "SIGNED Redox sum conserved within ε_tol (every move paired)"
        );
        assert!(
            (p_before - phosphorus_sum(&next)).abs() <= tol(p_mag),
            "Phosphorus conserved"
        );
    }

    #[test]
    fn carbon_loop_actually_moves_quantity() {
        // The mass-closed Carbon loop is OBSERVABLE: on a warm clement world the atm-CO2 cell loses
        // quantity (weathering + photosynthesis) while biomass/buried-organic gain, and the Carbon sum is
        // conserved. Sweep seeds to find a non-trivial firing.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Temperate;
        // A LIVING biosphere (committed gpp > 0) is now required for the biogenic photosynthesis leg to
        // draw CO2 down (the decoupled-biosignature fix). Seed productivity so the loop fires.
        for c in 0..prev.n_cells {
            prev.gpp[c] = 0.5;
        }
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1000.0,
        );
        let atm_before = prev.carbon_arms()[CARBON_ARM_ATM_CO2].value();
        let c_before = carbon_sum(&prev);
        let hit = (0u64..64).find_map(|seed| {
            let (next, _e) =
                step_with(&prev, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            (next.carbon_arms()[CARBON_ARM_ATM_CO2].value() < atm_before).then_some(next)
        });
        let next = hit.expect("a seed draws down atm-CO2");
        assert!(next.carbon_arms()[CARBON_ARM_ATM_CO2].value() < atm_before);
        let c_mag: f64 = next.carbon_arms().iter().map(|s| s.value().abs()).sum();
        let tol = f64::EPSILON * c_mag.max(1.0) * 64.0;
        assert!(
            (c_before - carbon_sum(&next)).abs() <= tol,
            "Carbon conserved"
        );
    }

    #[test]
    fn biological_loop_suppressed_in_snowball() {
        // A snowball climate suppresses the biological loop (no photosynthesis O2). With ONLY a redox
        // ledger seeded and no weathering CO2, a snowball firing leaves atm-O2 unchanged (no biogenic
        // O2), whereas a temperate firing produces O2. Directional, calibration-free.
        let mut warm = world(4);
        warm.climate_mode = ClimateMode::Temperate;
        // A LIVING biosphere is required for the biogenic O2 leg (the decoupled-biosignature fix).
        for c in 0..warm.n_cells {
            warm.gpp[c] = 0.5;
        }
        seed_arm(
            &mut warm,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1000.0,
        );
        seed_arm(
            &mut warm,
            REDOX_INVARIANT,
            REDOX_ARM_ATM_O2,
            REDOX_ARM_REDUCED_GAS,
            1000.0,
        );
        let mut cold = warm.clone();
        cold.climate_mode = ClimateMode::Snowball;

        let o2_warm_before = warm.redox_arms()[REDOX_ARM_ATM_O2].value();
        let o2_cold_before = cold.redox_arms()[REDOX_ARM_ATM_O2].value();
        // A temperate world produces O2 on at least one seed; a snowball never does.
        let warm_produces = (0u64..64).any(|seed| {
            let (next, _e) =
                step_with(&warm, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            next.redox_arms()[REDOX_ARM_ATM_O2].value() > o2_warm_before
        });
        let cold_never_produces = (0u64..64).all(|seed| {
            let (next, _e) =
                step_with(&cold, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            next.redox_arms()[REDOX_ARM_ATM_O2].value() == o2_cold_before
        });
        assert!(warm_produces, "temperate climate produces biogenic O2");
        assert!(
            cold_never_produces,
            "snowball suppresses the biological O2 loop"
        );
    }

    #[test]
    fn lifeless_temperate_world_produces_no_biogenic_o2_or_carbon_drawdown() {
        // THE decoupled-biosignature fix (Tier-1 audit): biogenic O2 + CO2 drawdown are a product of
        // LIFE, not of `climate_mode`. A clement, CO2-rich, redox-loaded TEMPERATE world with NO biosphere
        // (Σgpp == 0) must oxygenate / sequester NOTHING — across every seed — whereas the identical world
        // WITH life does. This is the assertion that proves the two biospheres are now coupled.
        let mut lifeless = world(4);
        lifeless.climate_mode = ClimateMode::Temperate; // clement — the OLD gate would fire the loop
        for c in 0..lifeless.n_cells {
            lifeless.gpp[c] = 0.0; // but NO life ⇒ no biogenic activity
        }
        seed_arm(
            &mut lifeless,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1000.0,
        );
        seed_arm(
            &mut lifeless,
            REDOX_INVARIANT,
            REDOX_ARM_ATM_O2,
            REDOX_ARM_REDUCED_GAS,
            1000.0,
        );
        // A LIVING twin (same world, productivity seeded) — the positive control.
        let mut living = lifeless.clone();
        for c in 0..living.n_cells {
            living.gpp[c] = 0.5;
        }

        let o2_before = lifeless.redox_arms()[REDOX_ARM_ATM_O2].value();
        let biomass_before = lifeless.carbon_arms()[CARBON_ARM_BIOMASS].value();
        let lifeless_inert = (0u64..64).all(|seed| {
            let (next, _e) =
                step_with(&lifeless, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            next.redox_arms()[REDOX_ARM_ATM_O2].value() == o2_before
                && next.carbon_arms()[CARBON_ARM_BIOMASS].value() == biomass_before
        });
        let living_acts = (0u64..64).any(|seed| {
            let (next, _e) =
                step_with(&living, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            next.redox_arms()[REDOX_ARM_ATM_O2].value() > o2_before
        });
        assert!(
            lifeless_inert,
            "a LIFELESS temperate world fixes no carbon and liberates no biogenic O2 (biosignatures \
             are a product of life, not climate)"
        );
        assert!(
            living_acts,
            "the identical world WITH a biosphere DOES oxygenate (positive control)"
        );
    }

    #[test]
    fn oxygenation_beat_fires_once_on_the_anoxic_to_oxic_crossing() {
        // BEATS-EMIT: the OXYGENATION beat (0x0D01) fires the firing committed atm-O2 FIRST crosses
        // OXYGENATION_THRESHOLD from below, and NOT again once the atmosphere is sustainedly oxic.
        // A temperate world with atm-CO2 + reduced-gas produces biogenic O2 each firing.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Temperate;
        // A LIVING biosphere drives the biogenic O2 leg (the decoupled-biosignature fix).
        for c in 0..prev.n_cells {
            prev.gpp[c] = 0.5;
        }
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1_000_000.0,
        );
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_REDUCED_CRUST,
            REDOX_ARM_REDUCED_GAS,
            1_000_000.0,
        );
        // Genesis O2 is zero (< threshold) — find a seed whose firing crosses the threshold and emits.
        let crossing = (0u64..64).find_map(|seed| {
            let (next, evs) =
                step_with(&prev, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            let crossed = next.redox_arms()[REDOX_ARM_ATM_O2].value() >= OXYGENATION_THRESHOLD;
            let emitted = evs.iter().any(|e| {
                matches!(e, Event::Beat(BeatKind { archetype_label, .. }) if *archetype_label == OXYGENATION_BEAT_LABEL)
            });
            (crossed && emitted).then_some((next, seed))
        });
        let (oxic, seed) =
            crossing.expect("a temperate firing crosses the oxygenation threshold + emits");
        assert!(oxic.redox_arms()[REDOX_ARM_ATM_O2].value() >= OXYGENATION_THRESHOLD);

        // From the now-oxic world, a FURTHER firing does NOT re-emit (the crossing is once-only).
        let (again, evs2) =
            step_with(&oxic, &schedule(1), &surface_only(), run_ctx(seed, 2)).expect("ok");
        assert!(
            again.redox_arms()[REDOX_ARM_ATM_O2].value() >= OXYGENATION_THRESHOLD,
            "still oxic"
        );
        assert!(
            !evs2.iter().any(|e| matches!(
                e,
                Event::Beat(BeatKind { archetype_label, .. }) if *archetype_label == OXYGENATION_BEAT_LABEL
            )),
            "the oxygenation beat fires ONCE on the crossing, not while sustainedly oxic"
        );
    }

    #[test]
    fn no_oxygenation_beat_in_a_snowball_world() {
        // An anoxic snowball world suppresses the biogenic O2 loop ⇒ O2 stays below threshold ⇒ no beat.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Snowball;
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            1_000_000.0,
        );
        for seed in 0u64..16 {
            let (_n, evs) =
                step_with(&prev, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            assert!(
                !evs.iter().any(|e| matches!(
                    e,
                    Event::Beat(BeatKind { archetype_label, .. }) if *archetype_label == OXYGENATION_BEAT_LABEL
                )),
                "no oxygenation beat in an anoxic snowball world"
            );
        }
    }

    #[test]
    fn ac_mr_0d_real_surface_accrue_then_deep_commit_bit_identical() {
        // AC-MR-0d END-TO-END (the REAL cross-rate, replacing the synthetic accumulator): over a macro
        // step the SURFACE tier (intermediate, N_sub firings) ACCRUES the cross-tier deferred Carbon
        // crust↔mantle + deep-Volatile surface↔mantle amounts; at the NEXT macro-start the DEEP tier
        // COMMITS them VERBATIM. We run macro tick T (surface accrues, leaving the ledger persisted on the
        // committed world), then macro tick T+1 with the FULL set (deep commits at the slow-tier firing).
        // We assert the committed deep debit equals the surface's stored accumulator BIT-IDENTICALLY and
        // the per-reservoir sum closes.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Temperate;
        // GENESIS-ZERO deep crust / surface-volatile: the verbatim commit drives the source to exactly
        // `-stored`, so the reconstructed `before - after` is the stored amount EXACTLY (no catastrophic
        // cancellation a large pre-seeded balance would introduce — positivity is upstream, NF; the
        // bit-identity here is the AC-MR-0d property under test, mirroring the deep tier's own test).

        // Macro tick T: run the FULL set with N_sub firings. Surface accrues over the N_sub intermediate
        // firings; deep's slow-tier firing at THIS macro-start commits nothing yet (empty ledger at
        // entry). After this step, the committed world carries the persisted accrual.
        let n_sub = 4;
        let (after_t, _e1) =
            step_with(&prev, &schedule(n_sub), &full_set(), run_ctx(TEST_SEED, 1)).expect("ok");

        // Read the persisted stored accumulators (the EXACT f64 the deep tier will commit at T+1).
        let mut stored_carbon = None;
        let mut stored_vol = None;
        let mut probe = after_t.clone();
        probe.with_reservoirs(|_n, arms| {
            stored_carbon = arms.deferred_amount(
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_MANTLE_CARBONATE,
            );
            stored_vol = arms.deferred_amount(
                DEEP_VOLATILE_INVARIANT,
                DEEP_VOLATILE_ARM_SURFACE,
                DEEP_VOLATILE_ARM_MANTLE,
            );
        });
        let stored_carbon = stored_carbon.expect("surface accrued a Carbon cross-rate over N_sub");
        let stored_vol = stored_vol.expect("surface accrued a deep-Volatile cross-rate over N_sub");
        assert!(stored_carbon > 0.0 && stored_vol > 0.0);

        let crust_before = after_t.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST);
        let vol_surface_before =
            after_t.conserved_arm_value(DEEP_VOLATILE_INVARIANT, DEEP_VOLATILE_ARM_SURFACE);
        let c_before = carbon_sum(&after_t);
        let dv_before = deep_volatile_sum(&after_t);

        // Macro tick T+1: deep's slow-tier firing COMMITS the persisted accrual VERBATIM. (The surface
        // will accrue AGAIN this step, but that is a NEW ledger entry committed at T+2; the deep commit
        // at T+1 drains the T-accrued amount FIRST — commit runs at macro-START before the surface fires.)
        let (after_t1, _e2) = step_with(
            &after_t,
            &schedule(n_sub),
            &full_set(),
            run_ctx(TEST_SEED, 2),
        )
        .expect("ok");

        // The committed debit on the deep crust cell equals the STORED accumulator bit-for-bit.
        let crust_debit =
            crust_before - after_t1.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST);
        assert_eq!(
            crust_debit.to_bits(),
            stored_carbon.to_bits(),
            "deep Carbon commit == surface's stored accumulator BIT-IDENTICALLY (AC-MR-0d)"
        );
        let vol_debit = vol_surface_before
            - after_t1.conserved_arm_value(DEEP_VOLATILE_INVARIANT, DEEP_VOLATILE_ARM_SURFACE);
        assert_eq!(
            vol_debit.to_bits(),
            stored_vol.to_bits(),
            "deep Volatile commit == surface's stored accumulator BIT-IDENTICALLY (AC-MR-0d)"
        );
        // Per-reservoir sums still close across the boundary (the deep commit + surface moves are all
        // paired). step_with returning Ok proved the host's per-invariant closure; we confirm within
        // ε_tol (a naive re-sum over large + small magnitudes is not bit-stable, but the paired moves
        // conserve the TRUE sum the host checks).
        let c_mag: f64 = after_t1.carbon_arms().iter().map(|s| s.value().abs()).sum();
        let dv_mag: f64 = after_t1
            .deep_volatile_arms()
            .iter()
            .map(|s| s.value().abs())
            .sum();
        assert!(
            (c_before - carbon_sum(&after_t1)).abs() <= f64::EPSILON * c_mag.max(1.0) * 64.0,
            "Carbon closes"
        );
        assert!(
            (dv_before - deep_volatile_sum(&after_t1)).abs()
                <= f64::EPSILON * dv_mag.max(1.0) * 64.0,
            "deep Volatile closes"
        );
    }

    #[test]
    fn ac_p1_02c_depleted_reduced_crust_routes_to_escape_signed_sum_preserved() {
        // AC-P1-02c: a reduced-crust below the depletion floor routes to the redox-ESCAPE TERMINAL sink
        // (NOT oxidized-mineral), at the step-floor, via depletion_plan + a paired transfer, preserving
        // the SIGNED sum, with a Diagnostic. We seed reduced-crust to a tiny positive magnitude below the
        // floor (floor = ε_depletion · R_MAX = 1e-9 · 1e6 = 1e-3) and a non-trivial signed ledger
        // elsewhere, then assert: reduced-crust lands at 0, escape gained the magnitude, oxidized-mineral
        // is UNCHANGED, the signed sum is conserved, and the Diagnostic fired.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Snowball; // suppress the bio loop so it does not perturb reduced-crust
                                                   // Seed reduced-crust to 5e-4 (below the 1e-3 floor) by debiting escape (which goes negative —
                                                   // fine, the signed sum is what closes). Seed atm-O2 + oxidized-mineral to a non-trivial ledger.
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_ESCAPE,
            REDOX_ARM_REDUCED_CRUST,
            5.0e-4,
        );
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_REDUCED_GAS,
            REDOX_ARM_ATM_O2,
            100.0,
        );
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_REDUCED_GAS,
            REDOX_ARM_OXIDIZED_MINERAL,
            50.0,
        );

        let r_before = redox_sum(&prev);
        let oxidized_before = prev.redox_arms()[REDOX_ARM_OXIDIZED_MINERAL].value();
        let escape_before = prev.redox_arms()[REDOX_ARM_ESCAPE].value();

        let (next, evs) =
            step_with(&prev, &schedule(1), &surface_only(), run_ctx(TEST_SEED, 1)).expect("closes");

        // Reduced-crust landed at exactly 0 (the whole magnitude retired).
        assert_eq!(
            next.redox_arms()[REDOX_ARM_REDUCED_CRUST].value(),
            0.0,
            "reduced-crust retired to exactly 0 at the step-floor (not clamped)"
        );
        // Escape (TERMINAL) gained the retired magnitude; oxidized-mineral is UNCHANGED (AC-P1-02c routes
        // to escape, NOT oxidized-mineral).
        assert!(
            next.redox_arms()[REDOX_ARM_ESCAPE].value() > escape_before,
            "redox-escape terminal sink gained the retired reducing-equivalent"
        );
        assert_eq!(
            next.redox_arms()[REDOX_ARM_OXIDIZED_MINERAL]
                .value()
                .to_bits(),
            oxidized_before.to_bits(),
            "oxidized-mineral UNCHANGED (routing is to escape, not oxidized-mineral)"
        );
        // The SIGNED sum is preserved across the landing (the depletion move is paired). step_with
        // returning Ok already proved the host's Σ|arms| closure PASSED; we confirm within ε_tol (a naive
        // re-sum is not bit-stable when arm magnitudes differ — but each paired transfer conserves the
        // TRUE sum, which is what the host checks).
        let r_mag: f64 = next.redox_arms().iter().map(|s| s.value().abs()).sum();
        let tol = f64::EPSILON * r_mag.max(1.0) * 64.0;
        assert!(
            (r_before - redox_sum(&next)).abs() <= tol,
            "SIGNED Redox sum preserved across the depletion-terminal landing"
        );
        // The Diagnostic fired.
        assert!(
            evs.contains(&Event::Diagnostic(Diagnostic {
                code: DEPLETION_TERMINAL_CODE
            })),
            "a depletion-terminal landing emits the Diagnostic"
        );
    }

    #[test]
    fn no_depletion_when_reduced_crust_above_floor() {
        // The depletion-terminal does NOT fire when reduced-crust is comfortably above the floor: no
        // Diagnostic, and the reduced-crust is not retired to escape.
        let mut prev = world(4);
        prev.climate_mode = ClimateMode::Snowball;
        // reduced-crust magnitude 100 >> floor (1e-3).
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_ESCAPE,
            REDOX_ARM_REDUCED_CRUST,
            100.0,
        );
        let (next, evs) =
            step_with(&prev, &schedule(1), &surface_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert!(
            !evs.contains(&Event::Diagnostic(Diagnostic {
                code: DEPLETION_TERMINAL_CODE
            })),
            "no depletion-terminal above the floor"
        );
        assert_eq!(
            next.redox_arms()[REDOX_ARM_REDUCED_CRUST].value(),
            100.0,
            "reduced-crust untouched above the floor"
        );
    }

    #[test]
    fn energy_angmom_volatile_still_close_no_regression() {
        // No regression: with the full set, Energy/AngularMomentum/Volatile still close (Geology-surface
        // moves NONE of them — single-writer, D-018).
        let mut prev = world(8);
        prev.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Energy,
                ages_world::ENERGY_ARM_SPIN,
                ages_world::ENERGY_ARM_ORBITAL,
                100.0,
            )
            .expect("seed orbital");
            arms.transfer_arm(
                ages_world::CLIMATE_VOLATILE_INVARIANT,
                ages_world::VOLATILE_ARM_ESCAPE,
                ages_world::VOLATILE_ARM_ATMOSPHERE,
                100.0,
            )
            .expect("seed atmosphere");
        });
        let e_before = energy_sum(&prev);
        let v_before = volatile_sum(&prev);
        let n_before = nitrogen_sum(&prev);
        let (next, _evs) =
            step_with(&prev, &schedule(2), &full_set(), run_ctx(TEST_SEED, 3)).expect("closes");
        let tol = f64::EPSILON * e_before.abs().max(1.0) * 64.0;
        assert!(
            (e_before - energy_sum(&next)).abs() <= tol,
            "Energy conserved"
        );
        assert_eq!(
            v_before.to_bits(),
            volatile_sum(&next).to_bits(),
            "Volatile conserved"
        );
        assert_eq!(
            n_before.to_bits(),
            nitrogen_sum(&next).to_bits(),
            "Nitrogen conserved"
        );
    }

    #[test]
    fn ac_p1_05_step_with_byte_identical_on_repeat() {
        // AC-P1-05 / determinism: step_with twice on the same prev+ctx+schedule yields byte-identical
        // (WorldState, Vec<Event>), incl. to_bits() on the committed arms + the written SoA fields.
        let mut prev = world(6);
        prev.climate_mode = ClimateMode::Temperate;
        for v in &mut prev.insolation {
            *v = 1.5;
        }
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_ATM_CO2,
            500.0,
        );
        seed_arm(
            &mut prev,
            REDOX_INVARIANT,
            REDOX_ARM_REDUCED_GAS,
            REDOX_ARM_ATM_O2,
            300.0,
        );
        let a = step_with(&prev, &schedule(3), &full_set(), run_ctx(TEST_SEED, 5)).expect("a");
        let b = step_with(&prev, &schedule(3), &full_set(), run_ctx(TEST_SEED, 5)).expect("b");
        assert_eq!(a.0, b.0, "world states structurally equal");
        assert_eq!(a.1, b.1, "event vectors structurally equal");
        for (x, y) in a.0.redox_arms().iter().zip(b.0.redox_arms()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "redox bit-identical"
            );
        }
        for (x, y) in
            a.0.exposed_silicate_area
                .iter()
                .zip(&b.0.exposed_silicate_area)
        {
            assert_eq!(
                x.to_bits(),
                y.to_bits(),
                "exposed_silicate_area bit-identical"
            );
        }
        for (x, y) in a.0.sediment.iter().zip(&b.0.sediment) {
            assert_eq!(x.to_bits(), y.to_bits(), "sediment bit-identical");
        }
    }

    #[test]
    fn owned_fields_written_bounded_and_in_band() {
        // The owned diagnostic SoA fields are written, finite, in [0, 1].
        let mut prev = world(5);
        for v in &mut prev.sea_level {
            *v = 0.2;
        }
        for v in &mut prev.surface_temp {
            *v = 2.0;
        }
        let (next, _evs) =
            step_with(&prev, &schedule(1), &surface_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        for field in [
            &next.exposed_silicate_area,
            &next.continental_area,
            &next.sediment,
            &next.mineral_stocks,
        ] {
            for &v in field {
                assert!(
                    v.is_finite() && (0.0..=1.0).contains(&v),
                    "owned field band: {v}"
                );
            }
        }
        // Continental area is 1 - sea_level = 0.8 for every cell (genesis-zero crust ⇒ NO read-through
        // contribution ⇒ byte-identical to the bare `1 - sea_level` diagnostic, OD-7).
        assert!((next.continental_area[0] - 0.8).abs() < 1e-12);
    }

    #[test]
    fn continental_area_grows_with_the_differentiation_crust_stock() {
        // M7.6 DEPTH-INTERIOR read-through: a NON-zero continental-crust silicate stock GROWS the
        // continental area above the bare `1 - sea_level` diagnostic (felsic differentiation makes the
        // continents expand over deep time). At genesis-zero crust the area is exactly `1 - sea_level`;
        // with a positive crust stock it is strictly larger (until it clamps at 1.0).
        let mut prev = world(4);
        for v in &mut prev.sea_level {
            *v = 0.2; // 1 - sea = 0.8 baseline
        }
        // Seed the continental-crust silicate stock via the only mutation route (paired transfer:
        // credit the crust by debiting the mantle budget — the genesis budget would be endowed in
        // production; here we move it directly to make the read-through observable).
        prev.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                SILICATE_INVARIANT,
                SILICATE_ARM_MANTLE_BUDGET,
                SILICATE_ARM_CONTINENTAL_CRUST,
                0.5,
            )
            .expect("seed crust");
        });
        let (next, _evs) =
            step_with(&prev, &schedule(1), &surface_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        // crust=0.5 ⇒ crust_area = 0.5/1.5 ≈ 0.333 ⇒ continental ≈ min(0.8 + 0.333, 1.0) = 1.0 (clamped),
        // strictly greater than the bare 0.8 baseline.
        assert!(
            next.continental_area[0] > 0.8,
            "continental area grew above the bare 1 - sea_level with a crust stock: {}",
            next.continental_area[0]
        );
        assert!(next.continental_area[0] <= 1.0);
    }

    #[test]
    fn totality_zero_cell_world_is_ok() {
        // Degenerate: a 0-cell world writes no SoA fields, still moves the (genesis-zero) global arms,
        // returns Ok. No panic.
        let prev = world(0);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &full_set(), run_ctx(TEST_SEED, 1)).expect("0-cell Ok");
        assert!(next.exposed_silicate_area.is_empty());
        assert_eq!(
            carbon_sum(&next),
            0.0,
            "genesis-zero arms stay conserved at zero"
        );
        assert_eq!(redox_sum(&next), 0.0);
    }

    #[test]
    fn genesis_zero_world_conserves() {
        // An UN-seeded (genesis-zero) world: every move is a zero paired flux, the run conserves
        // trivially, closure passes (a defensive baseline for AC-P1-01).
        let prev = world(8);
        let (next, _evs) =
            step_with(&prev, &schedule(2), &surface_only(), run_ctx(TEST_SEED, 2)).expect("closes");
        assert_eq!(carbon_sum(&next), 0.0);
        assert_eq!(redox_sum(&next), 0.0);
        assert_eq!(phosphorus_sum(&next), 0.0);
    }

    #[test]
    fn map_helpers_are_total_and_bounded() {
        // The owned-field + amount maps are total, finite, in band for edge inputs (incl. non-finite).
        for v in [-5.0, 0.0, 0.5, 1e9, f64::NAN, f64::INFINITY] {
            assert!((0.0..=1.0).contains(&exposed_silicate(v, 0.5)));
            assert!((0.0..=1.0).contains(&sediment_of(0.5, v, 0.5)));
            assert!((0.0..=1.0).contains(&mineral_stocks_of(v, 0.5)));
            for d in [-1.0, 0.0, 0.5, 1.0, f64::NAN] {
                let w = weathering_amount(v, 0.5, d);
                assert!(w.is_finite() && w >= 0.0, "weathering({v},{d})={w}");
            }
        }
        // clamp_unit / finite_nonneg edge cases.
        assert_eq!(clamp_unit(f64::NAN), 0.0);
        assert_eq!(clamp_unit(2.0), 1.0);
        assert_eq!(finite_nonneg(f64::INFINITY), 0.0);
        assert_eq!(finite_nonneg(-3.0), 0.0);
        assert_eq!(redox_arm_u32(REDOX_ARM_ESCAPE), 5);
    }

    #[test]
    fn phosphorus_move_is_within_array_never_terminal() {
        // SPEC §3.3: Phosphorus available ↔ buried-nutrient is a paired move WITHIN the nutrient array,
        // NEVER terminal. Seed cell 0 (available) positive; after a firing the sum is conserved and some
        // quantity moved to cell 1 (buried) on at least one seed.
        let mut prev = world(4);
        seed_arm(&mut prev, Invariant::Phosphorus, 1, 0, 1000.0);
        let p_before = phosphorus_sum(&prev);
        let buried_before = prev.nutrient()[1].value();
        let available_before = prev.nutrient()[0].value();
        let hit = (0u64..64).find_map(|seed| {
            let (next, _e) =
                step_with(&prev, &schedule(1), &surface_only(), run_ctx(seed, 1)).expect("ok");
            (next.nutrient()[1].value() > buried_before).then_some(next)
        });
        let next = hit.expect("a seed moves Phosphorus available → buried");
        assert!(
            next.nutrient()[1].value() > buried_before,
            "buried-nutrient gained (available → buried, NEVER terminal)"
        );
        assert!(
            next.nutrient()[0].value() < available_before,
            "available lost the moved quantity"
        );
        let p_mag: f64 = next.nutrient().iter().map(|s| s.value().abs()).sum();
        let tol = f64::EPSILON * p_mag.max(1.0) * 64.0;
        assert!(
            (p_before - phosphorus_sum(&next)).abs() <= tol,
            "Phosphorus conserved"
        );
    }
}
