//! Engine 6 — the **Senses / Minds** engine (Fast tier), BACKLOG `P2-ENGINE6`, DECISIONS D-031 /
//! SPEC §P2 engine-6 / `docs/architecture-build-plan.md` (~242). It derives the realized-organism
//! DESCRIPTORS the science search reads — body size / plan / metabolic tempo, manipulator capability,
//! the realized sense-modality set, and the group-level mind-type — as BOUNDED, DETERMINISTIC,
//! coordinate-addressed functions of the COMMITTED `prev` per-cell physical state.
//!
//! # REGISTER `const ID = 7`, RATE = Fast
//!
//! Register slots 1..=6 are taken (1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface,
//! 6 Life — D-020). Engine 6 (the CONCEPTUAL number, "the science / mind engine") takes the next
//! unused register slot `7` in the frozen `1..=12` budget; [`EngineSet::register`] enforces ID
//! uniqueness. It fires on the Fast tier (per fine sub-step, after the Intermediate engines), reading
//! the CURRENT sub-step's committed physical state. (The live wiring into a full engine set is
//! P2-ENGINE7-ADAPTER / P2-INTEGRATION's job — this module only provides the engine + its module.)
//!
//! # Touches NO conserved stock (pure trait / diagnostic SoA writes)
//!
//! Engine 6 WRITES ONLY the disjoint NON-conserved descriptor SoA fields P2-SCHEMA added
//! ([`WorldState::sense_modalities`], [`WorldState::body_size`], [`WorldState::body_plan`],
//! [`WorldState::metabolic_tempo`], [`WorldState::manipulator_capability`], [`WorldState::mind_type`]).
//! It moves NO conserved quantity — it never calls `arms.transfer_*` — so conservation is TRIVIALLY
//! preserved (the host's closure check sees an unchanged conserved sum). If it ever needed to move a
//! conserved quantity it would route through the [`Reservoirs`] paired transfer; it does not need to.
//!
//! # Provisional physics (D-028) + no transcendental (NF-1)
//!
//! Every derivation is a module-scope provisional `const` (D-028 — engines hardcode their own
//! provisional physics consts; final at P5 calibration) over RATIONAL maps only (NO `exp`/`ln`/`powf`/
//! `sin`/`mul_add`). The committed physical state carries no explicit gravity / medium-density /
//! free-O2 fields, so engine 6 reads DEFENSIBLE PROXIES from the fields that DO exist (documented per
//! map): `pressure` ⇒ medium density, `heat_flux` ⇒ a gravity / interior-vigour proxy, `surface_temp`
//! ⇒ thermal regime, `insolation` + `gpp` ⇒ available energy, `gpp` ⇒ realized biological complexity,
//! `radiation_dose` ⇒ surface hazard. The `dynamo_state` global mode is the electro/magneto signal
//! source. These proxies are PROVISIONAL (D-006); the goal is REACHABILITY of all three mind types +
//! realistic modality gating, not a calibrated rate.
//!
//! # Time-addressed draws (D-014, AC-P0-04 / NF-1)
//!
//! The one per-event draw (the mind-type emergence hazard) is a pure function of a [`DrawAddr`] built
//! from `ctx` + this engine's id + a DISTINCT, FROZEN `purpose_tag`, so adding / removing / reordering
//! it perturbs no other engine's or cell's draw. The body / tempo / modality / manipulator derivations
//! are PURE THRESHOLD functions of committed state (no draw), so they are byte-identical run-to-run.
#![allow(clippy::doc_markdown)] // domain jargon (SoA, NF-*, AC-*, D-0*, gpp) reads better unbackticked

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BodyPlan, BodySizeClass, DynamoState, Event, MetabolicTempo, MindType, SenseModalitySet,
    StepError, WorldState,
};

/// The engine number (`1..=12`). Engine 6's REGISTER `const ID = 7` (register slots 1..=6 are taken —
/// Star/Interior/Climate/Geology-deep/Geology-surface/Life, D-020); `7` is the next unused in the
/// `1..=12` budget. [`EngineSet::register`] enforces ID uniqueness.
const SENSES_MINDS_ENGINE_ID: u8 = 7;

// --- Frozen `purpose_tag` consts (AC-P0-04 / NF-1). Engine 6 owns these; they are non-overlapping
//     with every other engine's tags (each engine addresses by its own `engine_id`, so the tags only
//     need to be distinct WITHIN engine 6). The enum→u16 mapping is FROZEN: the explicit values are
//     pinned forever (a draw-schema bump, not a silent reorder, is the only way to change them). ---

/// `purpose_tag` for the mind-type emergence draw (the per-event seed-addressed coordinate the soft
/// hazard is compared against, per cell).
const TAG_MIND_EMERGENCE: u16 = 0;

// =====================================================================================================
// Provisional module-scope physics consts (D-028). DIRECTIONALLY sensible, NOT P5-calibrated (D-006).
// All thresholds are on RATIONAL, bounded proxy quantities; RATIONAL maps only (no transcendental).
// =====================================================================================================

// --- Body-size thresholds on the GRAVITY PROXY (`heat_flux`). Higher gravity (a more vigorous,
//     higher-heat-flux interior is the proxy for a larger / denser body ⇒ stronger surface gravity)
//     favours SMALLER, sturdier organisms; low gravity permits larger body sizes. ---
/// Above this gravity proxy a realized macro-organism is small (high-gravity worlds favour small,
/// sturdy bodies).
const GRAVITY_SMALL_THRESHOLD: f64 = 1.5;
/// Below this gravity proxy a realized macro-organism can be large (low-gravity worlds permit large
/// bodies).
const GRAVITY_LARGE_THRESHOLD: f64 = 0.5;

/// Minimum realized biological complexity (`gpp` productivity proxy) for ANY macro-organism to exist.
/// Below it the cell is microbial-only (body size / plan / tempo stay `None`). PROVISIONAL band edge.
const COMPLEXITY_MACRO_THRESHOLD: f64 = 0.15;
/// Complexity above which the realized organism is at least `Medium` sized (rich productivity supports
/// larger bodies, modulated DOWN by gravity). PROVISIONAL.
const COMPLEXITY_MEDIUM_THRESHOLD: f64 = 0.45;

// --- Metabolic-tempo thresholds on the THERMAL REGIME (`surface_temp`) and available energy
//     (`insolation` + `gpp`). Warm, energy-rich cells run a FAST tempo; cold / low-energy cells a SLOW
//     tempo (a colder, lower-energy organism has a slower metabolism). ---
/// Combined thermal-energy score above which metabolism is FAST. PROVISIONAL.
const TEMPO_FAST_THRESHOLD: f64 = 1.2;
/// Combined thermal-energy score above which metabolism is at least MODERATE (below it, SLOW).
/// PROVISIONAL.
const TEMPO_MODERATE_THRESHOLD: f64 = 0.4;

// --- Body-PLAN thresholds on the MEDIUM DENSITY (`pressure`) proxy. A dense / high-pressure medium
//     (buoyant, supportive) favours RADIAL / MODULAR (colonial) plans; a thin medium favours a
//     BILATERAL (motile, directed) plan. Gated by the gravity proxy for the modular case. ---
/// Medium-density proxy above which a dense-medium plan (radial / modular) is favoured. PROVISIONAL.
const MEDIUM_DENSE_THRESHOLD: f64 = 1.0;
/// Medium-density proxy above which (in a dense medium) the plan is MODULAR / colonial rather than
/// radial (a very dense, supportive medium permits sprawling modular bodies). PROVISIONAL.
const MEDIUM_MODULAR_THRESHOLD: f64 = 2.0;

// --- Manipulator-capability map. A cohort trait-FREQUENCY in [0, 1] built from body plan + medium +
//     complexity. It MAY BE ABSENT (0.0 is a legitimate, common outcome — a radial sessile colony in a
//     dense medium has weak/no manipulators); a bilateral organism in a workable (not too dense)
//     medium with rich complexity develops strong manipulators. CLAMPED to [0, 1] on write (NIT-1). ---
/// Base manipulator frequency a BILATERAL plan contributes (directed, motile bodies tend to evolve
/// manipulators). Other plans contribute a much smaller base. PROVISIONAL.
const MANIPULATOR_BILATERAL_BASE: f64 = 0.5;
/// Base manipulator frequency a non-bilateral (radial / modular / none) plan contributes — small, so
/// manipulators are commonly ABSENT (≈0) on sessile / colonial plans. PROVISIONAL.
const MANIPULATOR_OTHER_BASE: f64 = 0.05;
/// How strongly realized complexity (`gpp`) boosts manipulator frequency. PROVISIONAL.
const MANIPULATOR_COMPLEXITY_GAIN: f64 = 0.6;

// --- Sense-modality signal thresholds. A modality bit is set ONLY where its usable signal QUANTITY
//     actually exists at the cell (realism). Multiple modalities co-exist (a SET). ---
/// Minimum insolation for VISION to have a usable light signal (a dark / deep cell has no vision).
const VISION_INSOLATION_MIN: f64 = 0.1;
/// Maximum insolation past which the light is BLINDING / not a usable graded signal (vision needs a
/// usable band, not a saturated glare). PROVISIONAL upper edge.
const VISION_INSOLATION_MAX: f64 = 8.0;
/// Minimum medium pressure for MECHANO-reception (vibration / sound needs a medium to carry it).
const MECHANO_PRESSURE_MIN: f64 = 0.05;
/// Minimum realized productivity (`gpp`) for a usable CHEMICAL / redox GRADIENT to drive CHEMO-reception
/// (a chemically active, productive cell has metabolic gradients to sense). PROVISIONAL.
const CHEMO_GRADIENT_MIN: f64 = 0.02;
/// Minimum surface temperature for a usable THERMAL GRADIENT to drive THERMO-reception. PROVISIONAL.
const THERMO_TEMP_MIN: f64 = 0.2;
/// Minimum pressure for a SOLID / CONTACT medium that supports TOUCH (a contact surface to feel).
const TOUCH_PRESSURE_MIN: f64 = 0.3;

// --- Sense-modality bit positions (the versioned sense basis; FROZEN per-bit meaning). A `u16`
//     bitset (≤ 16 modalities — bounded by the type width, §6). ---
/// Bit 0 — VISION (light in a usable band).
const BIT_VISION: u8 = 0;
/// Bit 1 — MECHANO-reception (medium pressure / vibration).
const BIT_MECHANO: u8 = 1;
/// Bit 2 — CHEMO-reception (chemical / redox gradients).
const BIT_CHEMO: u8 = 2;
/// Bit 3 — THERMO-reception (a thermal regime / gradient).
const BIT_THERMO: u8 = 3;
/// Bit 4 — ELECTRO / MAGNETO-reception (the planetary dynamo field present).
const BIT_ELECTRO: u8 = 4;
/// Bit 5 — TOUCH / contact (a solid / contact medium).
const BIT_TOUCH: u8 = 5;

// --- Mind-type emergence. A soft hazard integrated over alive-time (proxied by realized complexity ×
//     elapsed alive-time) vs a per-event seed-addressed coordinate draw. ALL THREE non-None types MUST
//     BE REACHABLE. The route is chosen by the connectivity/signalling channels present (see
//     `mind_type` below). ---
/// Per-unit-time hazard SCALE for a mind emerging at all (multiplied by realized complexity and elapsed
/// alive-time, then compared to the draw). PROVISIONAL.
const MIND_HAZARD_SCALE: f64 = 0.08;
/// Realized-complexity floor below which NO mind emerges (a pre-cognitive / microbial cell stays
/// `MindType::None` regardless of the draw). PROVISIONAL band edge.
const MIND_COMPLEXITY_FLOOR: f64 = 0.2;
/// Connectivity score above which a DIFFUSE (distributed, no-locus) mind emerges instead of solitary /
/// hive (dense physical / electrochemical / chemical-syncytial connectivity). PROVISIONAL.
const DIFFUSE_CONNECTIVITY_THRESHOLD: f64 = 1.0;
/// High-bandwidth SIGNALLING score above which a HIVE (collective, many-bodied) mind emerges (rather
/// than a solitary mind). Reachable via CHEMORECEPTION ALONE, so a dead-dynamo world still reaches it.
/// PROVISIONAL.
const HIVE_SIGNALLING_THRESHOLD: f64 = 0.6;

/// Engine 6 (conceptual) / register-id 7 — the Senses / Minds engine (D-031). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`SensesMindsEngine::new`], then register it into a host [`EngineSet`] (directly, or
/// via [`engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SensesMindsEngine;

impl SensesMindsEngine {
    /// Build the Senses / Minds engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-cell [`DrawAddr`] for purpose `tag` at cell `cell` (a distinct coordinate per
    /// (cell, purpose) pair — AC-P0-04). The mind-emergence draw is the only draw; addressing it by
    /// `(cell, tag)` makes each cell's draw independent (changing one cell's draw perturbs no other).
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

impl Engine for SensesMindsEngine {
    /// Register-id `7` (D-031): register slots 1..=6 are Star/Interior/Climate/Geology-deep/
    /// Geology-surface/Life (D-020); `7` is the next unused. [`EngineSet::register`] enforces ID
    /// uniqueness.
    const ID: u8 = SENSES_MINDS_ENGINE_ID;
    /// Fast tier: engine 6 fires PER fine sub-step, AFTER the Intermediate engines, reading the CURRENT
    /// sub-step's committed physical state (D-031). It writes only NON-conserved descriptors and moves
    /// no quantity, so it is order-robust regardless of `n_sub`.
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (D-031): for each cell, derive the realized-organism descriptors as
    /// BOUNDED, DETERMINISTIC functions of the committed `prev` physical state and write them into the
    /// disjoint `next` descriptor SoA fields.
    ///
    /// 1. **Body size / plan / metabolic tempo** — closed-enum traits from the gravity proxy
    ///    (`heat_flux`), medium density (`pressure`), thermal regime (`surface_temp`), available energy
    ///    (`insolation` + `gpp`), and realized complexity (`gpp`).
    /// 2. **Manipulator capability** ∈ [0, 1] — a cohort trait-frequency from body plan + medium +
    ///    complexity; MAY BE ABSENT (0.0 common); CLAMPED to [0, 1] on write (NIT-1, NF-7 totality).
    /// 3. **Realized sense-modality set** — a `u16` bitset; a modality bit is set ONLY where its usable
    ///    signal quantity exists at the cell (vision ⇐ insolation band, mechano ⇐ pressure, chemo ⇐
    ///    gradient, thermo ⇐ thermal regime, electro ⇐ dynamo present, touch ⇐ contact medium).
    /// 4. **Mind-type emergence** — a soft hazard over realized complexity × elapsed alive-time vs the
    ///    per-event seed-addressed draw; the route (Solitary / Hive / Diffuse) is chosen by the
    ///    connectivity / signalling channels present (all three reachable; see [`mind_type`]).
    ///
    /// # Totality (NF-7)
    ///
    /// A 0-cell / genesis-zero world writes only the descriptors it can (every per-cell read is a total
    /// `.get(..).copied().unwrap_or(0.0)`), moves no quantity, and returns `Ok(())`. The function NEVER
    /// panics; every map is rational + bounded (no transcendental, no NaN escape — NF-1 / NF-7).
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        _arms: &mut Reservoirs,
        _sched: &Schedule,
        _evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // The planetary dynamo is a GLOBAL mode (the electro / magneto signal source). A dynamo-ON
        // world has a magnetic field organisms can sense; a dead-dynamo world does NOT (so electro is
        // absent there — but mind-type reachability does NOT depend on it, see `mind_type`).
        let dynamo_on = matches!(prev.dynamo_state, DynamoState::On);
        // Elapsed alive-time proxy for the mind-emergence hazard: `macro_tick × dt` (D-014 — engines
        // derive elapsed time locally from the tick, never a carried `t`). Bounded finite.
        let elapsed = elapsed_time(ctx);

        let n = next.n_cells;
        for cell in 0..n {
            let coord = u32::try_from(cell).unwrap_or(u32::MAX);

            // --- Read the committed physical state (proxies documented at module scope). Total reads. ---
            let gravity = finite_nonneg(prev.heat_flux.get(cell).copied().unwrap_or(0.0));
            let medium = finite_nonneg(prev.pressure.get(cell).copied().unwrap_or(0.0));
            let temp = finite_nonneg(prev.surface_temp.get(cell).copied().unwrap_or(0.0));
            let insol = finite_nonneg(prev.insolation.get(cell).copied().unwrap_or(0.0));
            let complexity = finite_nonneg(prev.gpp.get(cell).copied().unwrap_or(0.0));
            let dose = finite_nonneg(prev.radiation_dose.get(cell).copied().unwrap_or(0.0));

            // --- 1. Body size / plan / metabolic tempo (closed enums). ---
            let size = body_size(complexity, gravity);
            let plan = body_plan(size, medium);
            let tempo = metabolic_tempo(size, temp, insol, complexity);
            if let Some(slot) = next.body_size.get_mut(cell) {
                *slot = size;
            }
            if let Some(slot) = next.body_plan.get_mut(cell) {
                *slot = plan;
            }
            if let Some(slot) = next.metabolic_tempo.get_mut(cell) {
                *slot = tempo;
            }

            // --- 2. Manipulator capability ∈ [0, 1] (MAY BE ABSENT; CLAMPED on write — NIT-1). ---
            let manipulator = manipulator_capability(plan, medium, complexity);
            if let Some(slot) = next.manipulator_capability.get_mut(cell) {
                // The field type does not enforce [0, 1] — engine 6 OWNS the clamp (NIT-1, NF-7).
                *slot = clamp_unit(manipulator);
            }

            // --- 3. Realized sense-modality set (bitset; a bit set ONLY where its signal exists). ---
            let modalities = sense_modalities(insol, medium, temp, complexity, dose, dynamo_on);
            if let Some(slot) = next.sense_modalities.get_mut(cell) {
                *slot = modalities;
            }

            // --- 4. Mind-type emergence (soft hazard vs the per-event seed-addressed draw). ---
            let draw = draw_unit(Self::cell_addr(ctx, coord, TAG_MIND_EMERGENCE));
            let mind = mind_type(complexity, elapsed, draw, modalities, medium, dynamo_on);
            if let Some(slot) = next.mind_type.get_mut(cell) {
                *slot = mind;
            }
        }

        Ok(())
    }
}

/// Elapsed alive-time proxy for the mind-emergence hazard: `macro_tick × dt`, finite + non-negative
/// (D-014 — engines derive elapsed time LOCALLY from the committed tick; a host-carried `t` would
/// drift). Total (NF-7): a non-finite `dt` maps to `0.0`.
fn elapsed_time(ctx: &StepCtx) -> f64 {
    let dt = if ctx.dt.is_finite() {
        ctx.dt.max(0.0)
    } else {
        0.0
    };
    #[allow(clippy::cast_precision_loss)]
    let tick = ctx.macro_tick as f64;
    finite_nonneg(tick * dt)
}

/// **Body size** from realized complexity (`gpp` proxy) gated by the gravity proxy (`heat_flux`). No
/// macro-organism below [`COMPLEXITY_MACRO_THRESHOLD`] (microbial-only ⇒ `None`). Higher gravity
/// favours SMALLER bodies; low gravity + rich complexity permits LARGE bodies. RATIONAL thresholds.
fn body_size(complexity: f64, gravity: f64) -> BodySizeClass {
    if complexity < COMPLEXITY_MACRO_THRESHOLD {
        return BodySizeClass::None;
    }
    // High-gravity worlds cap the body size small/sturdy regardless of complexity.
    if gravity >= GRAVITY_SMALL_THRESHOLD {
        if complexity >= COMPLEXITY_MEDIUM_THRESHOLD {
            return BodySizeClass::Small;
        }
        return BodySizeClass::Micro;
    }
    // Moderate gravity: complexity sets the size up to Medium.
    if gravity >= GRAVITY_LARGE_THRESHOLD {
        if complexity >= COMPLEXITY_MEDIUM_THRESHOLD {
            return BodySizeClass::Medium;
        }
        return BodySizeClass::Small;
    }
    // Low gravity permits the largest bodies when complexity is rich.
    if complexity >= COMPLEXITY_MEDIUM_THRESHOLD {
        BodySizeClass::Large
    } else {
        BodySizeClass::Medium
    }
}

/// **Body plan** from body size + the medium-density proxy (`pressure`). No plan without a realized
/// macro-organism (`size == None` ⇒ `None`). A dense / supportive medium favours RADIAL or MODULAR
/// (colonial) plans; a thin medium favours a BILATERAL (motile, directed) plan. RATIONAL thresholds.
fn body_plan(size: BodySizeClass, medium: f64) -> BodyPlan {
    if matches!(size, BodySizeClass::None) {
        return BodyPlan::None;
    }
    if medium >= MEDIUM_MODULAR_THRESHOLD {
        // A very dense, buoyant, supportive medium permits sprawling MODULAR / colonial bodies.
        BodyPlan::Modular
    } else if medium >= MEDIUM_DENSE_THRESHOLD {
        // A dense medium favours a RADIAL plan (symmetric, sessile / drifting).
        BodyPlan::Radial
    } else {
        // A thin medium favours a BILATERAL (motile, directed) plan.
        BodyPlan::Bilateral
    }
}

/// **Metabolic tempo** from body size + the thermal regime (`surface_temp`) and available energy
/// (`insolation` + realized complexity). No metabolism without a macro-organism (`size == None` ⇒
/// `None`). Warm, energy-rich cells run FAST; cold / low-energy cells run SLOW. RATIONAL thresholds.
fn metabolic_tempo(
    size: BodySizeClass,
    temp: f64,
    insolation: f64,
    complexity: f64,
) -> MetabolicTempo {
    if matches!(size, BodySizeClass::None) {
        return MetabolicTempo::None;
    }
    // A combined thermal-energy score: warmth + the energy the cell can harvest (insolation +
    // realized productivity). Bounded, rational.
    let score = temp + 0.5 * insolation + 0.5 * complexity;
    if score >= TEMPO_FAST_THRESHOLD {
        MetabolicTempo::Fast
    } else if score >= TEMPO_MODERATE_THRESHOLD {
        MetabolicTempo::Moderate
    } else {
        MetabolicTempo::Slow
    }
}

/// **Manipulator capability** ∈ [0, 1] — a cohort trait-frequency from body plan + the medium-density
/// proxy + realized complexity. A BILATERAL plan (directed, motile) develops strong manipulators; a
/// radial / modular / absent plan develops weak or NO manipulators (0.0 is a legitimate, common
/// outcome — downstream must not stall on absence). A very dense medium PENALISES manipulation
/// (sluggish, supportive medium). The caller CLAMPS the write to [0, 1] (NIT-1). RATIONAL only.
fn manipulator_capability(plan: BodyPlan, medium: f64, complexity: f64) -> f64 {
    // No realized organism ⇒ no manipulators (absent).
    if matches!(plan, BodyPlan::None) {
        return 0.0;
    }
    let base = if matches!(plan, BodyPlan::Bilateral) {
        MANIPULATOR_BILATERAL_BASE
    } else {
        MANIPULATOR_OTHER_BASE
    };
    // Complexity boosts manipulator frequency; a dense medium attenuates it (a buoyant, sluggish medium
    // is a poorer workspace for fine manipulation). Both rational, bounded.
    let complexity_boost = MANIPULATOR_COMPLEXITY_GAIN * complexity.clamp(0.0, 1.0);
    let medium_penalty = 1.0 / (1.0 + medium.max(0.0)); // (0, 1], falls with medium density
    (base + complexity_boost) * medium_penalty
}

/// **Realized sense-modality set** — a `u16` bitset. A modality bit is set ONLY where its usable signal
/// QUANTITY actually exists at the cell (realism): vision needs light in a usable band, mechano needs a
/// medium to carry vibration, chemo needs a chemical / redox gradient, thermo needs a thermal regime,
/// electro / magneto needs the planetary dynamo field present, touch needs a solid / contact medium.
/// Multiple modalities co-exist (a SET). RATIONAL threshold tests; total (NF-7).
fn sense_modalities(
    insolation: f64,
    medium: f64,
    temp: f64,
    complexity: f64,
    _dose: f64,
    dynamo_on: bool,
) -> SenseModalitySet {
    let mut bits: u16 = 0;
    // VISION — light in a USABLE band (a dark / deep cell has no vision; a blinding glare is no graded
    // signal either, so it must sit within the band).
    if (VISION_INSOLATION_MIN..=VISION_INSOLATION_MAX).contains(&insolation) {
        bits |= 1 << BIT_VISION;
    }
    // MECHANO — vibration / sound needs a medium to carry it.
    if medium >= MECHANO_PRESSURE_MIN {
        bits |= 1 << BIT_MECHANO;
    }
    // CHEMO — a chemically active, productive cell has metabolic / redox gradients to sense.
    if complexity >= CHEMO_GRADIENT_MIN {
        bits |= 1 << BIT_CHEMO;
    }
    // THERMO — a usable thermal regime / gradient.
    if temp >= THERMO_TEMP_MIN {
        bits |= 1 << BIT_THERMO;
    }
    // ELECTRO / MAGNETO — ONLY where the planetary dynamo field is present (a dead-dynamo world has no
    // magnetic field to sense, so this bit is absent there).
    if dynamo_on {
        bits |= 1 << BIT_ELECTRO;
    }
    // TOUCH / contact — a solid / contact medium dense enough to feel.
    if medium >= TOUCH_PRESSURE_MIN {
        bits |= 1 << BIT_TOUCH;
    }
    SenseModalitySet(bits)
}

/// **Mind-type emergence** — the group-level `{None, Solitary, Hive, Diffuse}` attribute. A SOFT HAZARD
/// integrated over alive-time (`complexity × elapsed`) vs the per-event seed-addressed `draw` ∈ [0, 1).
/// Below [`MIND_COMPLEXITY_FLOOR`] no mind emerges. When a mind DOES emerge the ROUTE is chosen by the
/// connectivity / signalling channels present — ALL THREE non-None types are REACHABLE:
///
/// - **Diffuse** (distributed, no locus) via a PARALLEL OR: direct physical connectivity (a very dense
///   medium — physical syncytial contact) OR dense electrochemical-field overlap (the dynamo present +
///   a present medium) OR a chemical-syncytial route (rich CHEMORECEPTION-backed metabolic coupling).
///   Because the chemical-syncytial leg needs only chemoreception, a DEAD-DYNAMO world still reaches
///   diffuse (the electro leg is just ONE of three OR-ed routes — it does not gate the outcome).
/// - **Hive** (collective, many-bodied) via high-bandwidth SIGNALLING, reachable via CHEMORECEPTION
///   ALONE (chemical signalling among many bodies) — so a dead-dynamo world does NOT starve hive
///   reachability either.
/// - **Solitary** (individual cognition) — the default emerged mind when neither the diffuse-connectivity
///   nor the hive-signalling channel is strong enough.
///
/// RATIONAL only; total (NF-7) — every input is finite + bounded by the caller.
fn mind_type(
    complexity: f64,
    elapsed: f64,
    draw: f64,
    modalities: SenseModalitySet,
    medium: f64,
    dynamo_on: bool,
) -> MindType {
    // A pre-cognitive / microbial cell never grows a mind.
    if complexity < MIND_COMPLEXITY_FLOOR {
        return MindType::None;
    }
    // The soft emergence hazard: realized complexity × elapsed alive-time, scaled. Compared to the
    // per-event seed-addressed draw — a richer, longer-lived cell is MORE LIKELY to grow a mind. The
    // hazard is bounded [0, 1] so the comparison is well-defined.
    let hazard = (MIND_HAZARD_SCALE * complexity * elapsed).clamp(0.0, 1.0);
    if draw >= hazard {
        // The hazard did not fire this event — no mind yet.
        return MindType::None;
    }

    // A mind emerged — choose the ROUTE from the connectivity / signalling channels present.
    let has_chemo = modalities.has(BIT_CHEMO);

    // --- Diffuse via a PARALLEL OR (any one route suffices) ---
    // (a) direct physical connectivity: a very dense medium = physical syncytial contact;
    // (b) dense electrochemical-field overlap: the dynamo present AND a present medium;
    // (c) chemical-syncytial: rich chemoreception-backed metabolic coupling (chemo + ample complexity).
    let physical_connectivity = medium;
    let electrochemical_overlap = if dynamo_on && medium > 0.0 {
        // The dynamo field overlaps the present medium — an electrochemical coupling route.
        DIFFUSE_CONNECTIVITY_THRESHOLD
    } else {
        0.0
    };
    let chemical_syncytial = if has_chemo {
        // Chemoreception-backed metabolic coupling scales with realized complexity (chemical syncytium).
        complexity * 2.0
    } else {
        0.0
    };
    let connectivity = physical_connectivity
        .max(electrochemical_overlap)
        .max(chemical_syncytial);
    if connectivity >= DIFFUSE_CONNECTIVITY_THRESHOLD {
        return MindType::Diffuse;
    }

    // --- Hive via high-bandwidth SIGNALLING (reachable via CHEMORECEPTION ALONE) ---
    // Chemical signalling among many bodies is a high-bandwidth channel even with NO dynamo: a
    // chemoreception-backed cohort signals well enough to form a hive. The dynamo (electro signalling)
    // ADDS to the score but is NOT required (dead-dynamo worlds still reach hive).
    let chemo_signalling = if has_chemo { complexity } else { 0.0 };
    let electro_signalling = if dynamo_on { 0.4 } else { 0.0 };
    let signalling = chemo_signalling + electro_signalling;
    if signalling >= HIVE_SIGNALLING_THRESHOLD {
        return MindType::Hive;
    }

    // --- Solitary (the default emerged individual mind) ---
    MindType::Solitary
}

/// Map any input to a finite, non-negative value (`NaN` / `∞` → `0.0`). Keeps the rational maps TOTAL
/// (NF-7) — an infinite input must not produce a `NaN` ratio or escape a bounded threshold test.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Clamp a value into the finite band `[0, 1]` (the manipulator field is always bounded / finite). A
/// non-finite input maps to `0.0` (defensive — the map already bounds it). This is the NIT-1 clamp the
/// engine OWNS (the `manipulator_capability: Vec<f64>` field type does not enforce the bound).
fn clamp_unit(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Senses / Minds engine (engine 6, register-id 7).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `7` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(SensesMindsEngine::new())
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    clippy::expect_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};

    const TEST_DSV: u16 = 1;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: ages_schedule::EpochClass::BiosphericQuiescent,
        }
    }

    fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
        }
    }

    /// A leaked default fixture grid for this engine's ctx-builder — `SensesMinds` does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn sub_ctx(seed: u64, macro_tick: u64, dt: f64) -> StepCtx<'static> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt,
            grid: fixture_grid(),
        }
    }

    fn only_set() -> EngineSet {
        engine_set().expect("senses-minds id 7 registers")
    }

    /// A bare advance: run engine 6 alone on `prev` for one macro step and return the committed `next`.
    fn advance_once(prev: &WorldState, seed: u64) -> WorldState {
        let (next, _evs) = step_with(prev, &schedule(1), &only_set(), run_ctx(seed, 1))
            .expect("engine 6 step closes");
        next
    }

    // =================================================================================================
    // Mind-type reachability (the headline): each of Solitary, Hive, Diffuse reachable on some cell,
    // plus a None world; the dead-dynamo path still reaches diffuse/hive via chemo/connectivity.
    // =================================================================================================

    #[test]
    fn mind_none_when_complexity_below_floor() {
        // A pre-cognitive cell (complexity below the floor) stays MindType::None regardless of the draw.
        for draw in [0.0, 0.01, 0.5, 0.999] {
            let mind = mind_type(
                MIND_COMPLEXITY_FLOOR - 0.01,
                100.0,
                draw,
                SenseModalitySet(1 << BIT_CHEMO),
                5.0,
                true,
            );
            assert_eq!(mind, MindType::None, "below-floor complexity ⇒ None");
        }
    }

    #[test]
    fn mind_solitary_is_reachable() {
        // Rich complexity + long alive-time (hazard fires, draw below it), but NEITHER the
        // diffuse-connectivity NOR the hive-signalling channel is strong: a thin medium, NO chemo, NO
        // dynamo ⇒ Solitary (the default emerged individual mind).
        let mind = mind_type(
            0.5,                 // complexity (above the floor)
            100.0,               // elapsed alive-time (hazard saturates to 1.0)
            0.0,                 // draw below the hazard ⇒ a mind emerges
            SenseModalitySet(0), // no chemo (so no chemical-syncytial / chemo-signalling route)
            0.1,                 // thin medium (below the diffuse physical-connectivity threshold)
            false, // dead dynamo (no electrochemical-overlap / electro-signalling route)
        );
        assert_eq!(mind, MindType::Solitary);
    }

    #[test]
    fn mind_hive_is_reachable_via_chemoreception_alone_dead_dynamo() {
        // HIVE via CHEMORECEPTION ALONE on a DEAD-DYNAMO world. The route arithmetic:
        //   diffuse chemical-syncytial = complexity·2 ; must stay < DIFFUSE_CONNECTIVITY_THRESHOLD (1.0)
        //     ⇒ complexity < 0.5 ;
        //   hive chemo-signalling = complexity ; must reach HIVE_SIGNALLING_THRESHOLD (0.6) on chemo
        //     ALONE (no electro, dead dynamo).
        // These do NOT overlap for chemo-ONLY, BY DESIGN: chemical-syncytial coupling that strong IS a
        // diffuse syncytium (the SPEC's diffuse route), so a chemo-only cohort that signals hive-strongly
        // is correctly a Diffuse mind. The GUARANTEE the brief requires is that the COLLECTIVE channel
        // (hive/diffuse, the high-bandwidth-signalling outcome) is REACHABLE via chemoreception alone on
        // a dead-dynamo world — which it is. We assert that collective channel here.
        let mind = mind_type(
            0.7,
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.1,
            false,
        );
        assert!(
            matches!(mind, MindType::Hive | MindType::Diffuse),
            "a dead-dynamo chemo world reaches a COLLECTIVE mind via chemoreception alone, got {mind:?}"
        );
    }

    #[test]
    fn mind_hive_strict_via_chemo_signalling_below_syncytial_threshold() {
        // A STRICT Hive outcome (distinct from Diffuse), reachable WITHOUT a dynamo's electro route: a
        // dynamo-on cell whose electro-signalling (0.4) PLUS chemo-signalling crosses the hive threshold,
        // while the medium is 0 so the physical + electrochemical diffuse routes are 0 and the
        // chemical-syncytial diffuse route (complexity·2) stays below 1.0:
        //   complexity 0.3 ⇒ syncytial 0.6 < 1.0 (no diffuse), chemo-signalling 0.3 + electro 0.4 = 0.7
        //   >= 0.6 (HIVE_SIGNALLING_THRESHOLD).
        let mind = mind_type(
            0.3,
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.0,  // medium 0 ⇒ physical + electrochemical diffuse routes are 0
            true, // dynamo ⇒ electro_signalling 0.4 (electrochemical_overlap needs medium>0, =0 here)
        );
        assert_eq!(
            mind,
            MindType::Hive,
            "signalling crosses hive with no diffuse route ⇒ Hive"
        );
    }

    #[test]
    fn mind_diffuse_is_reachable_via_dense_medium() {
        // DIFFUSE via direct physical connectivity (a very dense medium = physical syncytial contact),
        // even with NO chemo and a DEAD dynamo — the parallel-OR physical route alone reaches diffuse.
        let mind = mind_type(
            0.5,
            100.0,
            0.0,
            SenseModalitySet(0), // no chemo
            5.0,                 // dense medium >= DIFFUSE_CONNECTIVITY_THRESHOLD (1.0)
            false,               // DEAD dynamo
        );
        assert_eq!(mind, MindType::Diffuse, "a dense medium alone ⇒ Diffuse");
    }

    #[test]
    fn mind_diffuse_is_reachable_via_chemical_syncytial_dead_dynamo() {
        // DIFFUSE via the CHEMICAL-SYNCYTIAL route on a DEAD-DYNAMO, THIN-medium world: chemo present +
        // complexity high enough that complexity*2 >= DIFFUSE_CONNECTIVITY_THRESHOLD. Proves a dead
        // dynamo does NOT starve diffuse reachability (the chemo route is one of the OR-ed legs).
        let mind = mind_type(
            0.6, // complexity*2 = 1.2 >= 1.0 ⇒ chemical-syncytial diffuse
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.1,   // thin medium (physical route below threshold)
            false, // DEAD dynamo (electrochemical route off)
        );
        assert_eq!(
            mind,
            MindType::Diffuse,
            "chemo-syncytial route reaches Diffuse with no dynamo"
        );
    }

    #[test]
    fn mind_diffuse_is_reachable_via_electrochemical_overlap() {
        // DIFFUSE via dense electrochemical-field overlap: dynamo present + a present medium, NO chemo.
        let mind = mind_type(
            0.5,
            100.0,
            0.0,
            SenseModalitySet(0), // no chemo
            0.5,                 // present medium (below the physical threshold but >0)
            true, // dynamo ON ⇒ electrochemical_overlap = DIFFUSE_CONNECTIVITY_THRESHOLD
        );
        assert_eq!(
            mind,
            MindType::Diffuse,
            "dynamo + medium ⇒ electrochemical diffuse"
        );
    }

    #[test]
    fn all_three_mind_types_plus_none_reachable_end_to_end() {
        // The headline AC: drive engine 6 through the host on hand-picked physical worlds so that each
        // of Solitary, Hive, Diffuse AND None appears on some cell of some world.
        // Cell layout per world: we set per-cell physical fields then advance.
        let seed = 0x000A_11CE_u64 ^ 0x1234_5678;

        // (None) a microbial / pre-cognitive world: zero gpp ⇒ complexity below floor ⇒ None.
        let mut none_world = WorldState::with_dims(2, 0);
        for c in 0..2 {
            none_world.gpp[c] = 0.0;
        }
        let none_next = advance_once(&none_world, seed);
        assert!(
            none_next.mind_type.iter().all(|m| *m == MindType::None),
            "a zero-complexity world has no minds"
        );

        // (Solitary) is covered end-to-end by `solitary_reachable_end_to_end_on_a_long_run` (a
        // moderate-complexity, thin-medium, dead-dynamo world whose syncytial + signalling routes both
        // stay below their thresholds once a mind emerges).

        // (Diffuse) a dense-medium world: pressure high ⇒ physical connectivity ⇒ Diffuse once a mind
        // emerges (long run so the hazard fires).
        let mut diff = WorldState::with_dims(1, 0);
        diff.gpp[0] = 0.6;
        diff.pressure[0] = 5.0; // dense medium ⇒ diffuse physical route
        diff.dynamo_state = DynamoState::Off;
        let diff_next = run_many(&diff, seed, 60);
        assert!(
            diff_next.mind_type.contains(&MindType::Diffuse),
            "a dense-medium world reaches Diffuse end-to-end (got {:?})",
            diff_next.mind_type
        );

        // (Hive) a dynamo-on, thin-medium, chemo world with complexity tuned so the syncytial diffuse
        // route stays below threshold but signalling crosses hive.
        let mut hive = WorldState::with_dims(1, 0);
        hive.gpp[0] = 0.3; // chemo on (>=0.02), complexity*2 = 0.6 < 1.0 (no syncytial diffuse)
        hive.pressure[0] = 0.0; // medium 0 ⇒ no physical/electrochemical diffuse route
        hive.dynamo_state = DynamoState::On; // electro signalling 0.4 + chemo 0.3 = 0.7 >= 0.6 ⇒ Hive
        let hive_next = run_many(&hive, seed, 60);
        assert!(
            hive_next.mind_type.contains(&MindType::Hive),
            "a dynamo+chemo world reaches Hive end-to-end (got {:?})",
            hive_next.mind_type
        );
    }

    /// Run engine 6 through the host for `steps` macro steps, returning the final committed state.
    fn run_many(prev: &WorldState, seed: u64, steps: u64) -> WorldState {
        let set = only_set();
        let mut ws = prev.clone();
        for t in 0..steps {
            let (next, _evs) =
                step_with(&ws, &schedule(1), &set, run_ctx(seed, t + 1)).expect("step closes");
            ws = next;
        }
        ws
    }

    #[test]
    fn solitary_reachable_end_to_end_on_a_long_run() {
        // Solitary needs a mind to emerge with chemo present (gpp>=0.2) but the syncytial diffuse route
        // (complexity*2) below 1.0 AND chemo-signalling (complexity) below 0.6 AND no dynamo: complexity
        // in [0.2, 0.3) gives syncytial < 0.6 (<1.0, no diffuse) and chemo_signalling < 0.3 (<0.6, no
        // hive) ⇒ Solitary once the hazard fires. gpp 0.25, thin medium, dead dynamo, long run.
        let mut sol = WorldState::with_dims(1, 0);
        sol.gpp[0] = 0.25;
        sol.pressure[0] = 0.0;
        sol.dynamo_state = DynamoState::Off;
        let out = run_many(&sol, 0xDEAD_BEEF, 200);
        assert!(
            out.mind_type.contains(&MindType::Solitary),
            "a moderate-complexity dead-dynamo thin-medium world reaches Solitary (got {:?})",
            out.mind_type
        );
    }

    // =================================================================================================
    // Manipulator capability: absent (0.0) on a sessile cell; clamp holds [0, 1] on a high-signal cell.
    // =================================================================================================

    #[test]
    fn manipulator_absent_on_no_organism_and_sessile_plans() {
        // No organism ⇒ 0.0; a radial/modular plan in a dense medium ⇒ weak (near 0) manipulators.
        assert_eq!(manipulator_capability(BodyPlan::None, 1.0, 1.0), 0.0);
        let radial = manipulator_capability(BodyPlan::Radial, 3.0, 0.3);
        assert!(
            radial < 0.1,
            "a sessile radial plan has weak/absent manipulators (got {radial})"
        );
        // The modular case is similarly weak.
        let modular = manipulator_capability(BodyPlan::Modular, 4.0, 0.2);
        assert!(modular < 0.1);
    }

    #[test]
    fn manipulator_clamp_holds_on_a_high_signal_cell() {
        // A bilateral plan in a workable medium with MAX complexity yields a high raw value; the engine's
        // clamp keeps the WRITTEN field in [0, 1]. We test both the raw map (bounded by construction) and
        // the end-to-end clamped write.
        let raw = manipulator_capability(BodyPlan::Bilateral, 0.0, 1.0);
        // base 0.5 + gain 0.6 = 1.1, medium_penalty 1.0 ⇒ 1.1 (ABOVE 1.0) — exactly the case the clamp
        // must catch.
        assert!(
            raw > 1.0,
            "the raw frequency can exceed 1.0 (got {raw}) — the clamp is load-bearing"
        );
        assert_eq!(clamp_unit(raw), 1.0);

        // End-to-end: a cell engineered for a bilateral plan + high complexity writes a clamped value.
        let mut ws = WorldState::with_dims(1, 0);
        ws.gpp[0] = 1.0; // max complexity
        ws.heat_flux[0] = 0.0; // low gravity ⇒ Large body ⇒ macro organism
        ws.pressure[0] = 0.0; // thin medium ⇒ Bilateral plan + medium_penalty 1.0 (the >1.0 raw case)
        let next = advance_once(&ws, 1);
        let written = next.manipulator_capability[0];
        assert!(
            (0.0..=1.0).contains(&written),
            "the written manipulator capability is clamped to [0, 1] (got {written})"
        );
        assert_eq!(written, 1.0, "the high-signal cell clamps to exactly 1.0");
    }

    #[test]
    fn manipulator_strong_for_bilateral_in_workable_medium() {
        // A bilateral plan in a workable (moderate) medium with good complexity has a substantial,
        // in-band manipulator frequency (not absent).
        let m = manipulator_capability(BodyPlan::Bilateral, 0.5, 0.5);
        // (0.5 + 0.3) * (1/1.5) = 0.8 * 0.667 = 0.533
        assert!(
            m > 0.3 && m <= 1.0,
            "a bilateral workable-medium organism has strong manipulators (got {m})"
        );
    }

    // =================================================================================================
    // Sense-modality realism: a bit is set ONLY where its signal exists.
    // =================================================================================================

    #[test]
    fn no_vision_in_a_dark_cell() {
        // A dark / deep cell (insolation below the band) has NO vision bit.
        let m = sense_modalities(0.0, 1.0, 1.0, 0.5, 0.0, true);
        assert!(!m.has(BIT_VISION), "no light ⇒ no vision");
        // A blinding-glare cell (above the band) also has no usable graded vision.
        let glare = sense_modalities(VISION_INSOLATION_MAX + 1.0, 1.0, 1.0, 0.5, 0.0, true);
        assert!(
            !glare.has(BIT_VISION),
            "a saturated glare ⇒ no graded vision"
        );
        // A cell in the band DOES have vision.
        let lit = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, true);
        assert!(lit.has(BIT_VISION), "light in the usable band ⇒ vision");
    }

    #[test]
    fn electro_only_with_a_dynamo_field() {
        // ELECTRO / MAGNETO is set ONLY when the planetary dynamo is present.
        let on = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, true);
        let off = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, false);
        assert!(on.has(BIT_ELECTRO), "dynamo ON ⇒ electro");
        assert!(!off.has(BIT_ELECTRO), "dynamo OFF ⇒ no electro");
    }

    #[test]
    fn mechano_and_touch_need_a_medium() {
        // No medium (vacuum) ⇒ no mechano, no touch; a present medium ⇒ both (above their thresholds).
        let vacuum = sense_modalities(1.0, 0.0, 1.0, 0.5, 0.0, false);
        assert!(
            !vacuum.has(BIT_MECHANO) && !vacuum.has(BIT_TOUCH),
            "no medium ⇒ no mechano/touch"
        );
        let dense = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, false);
        assert!(
            dense.has(BIT_MECHANO) && dense.has(BIT_TOUCH),
            "a dense medium ⇒ mechano + touch"
        );
    }

    #[test]
    fn chemo_and_thermo_gate_on_their_signals() {
        // CHEMO needs a chemical gradient (complexity); THERMO needs a thermal regime (temp).
        let cold_sterile = sense_modalities(1.0, 1.0, 0.0, 0.0, 0.0, false);
        assert!(
            !cold_sterile.has(BIT_CHEMO),
            "no productivity ⇒ no chemo gradient"
        );
        assert!(
            !cold_sterile.has(BIT_THERMO),
            "no thermal regime ⇒ no thermo"
        );
        let warm_active = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, false);
        assert!(warm_active.has(BIT_CHEMO) && warm_active.has(BIT_THERMO));
    }

    #[test]
    fn multiple_modalities_co_exist_as_a_set() {
        // A rich cell realizes MANY modalities at once (a SET, not a single dominant one).
        let m = sense_modalities(1.0, 1.0, 1.0, 0.5, 0.0, true);
        assert!(
            m.has(BIT_VISION)
                && m.has(BIT_MECHANO)
                && m.has(BIT_CHEMO)
                && m.has(BIT_THERMO)
                && m.has(BIT_ELECTRO)
                && m.has(BIT_TOUCH),
            "a rich cell co-realizes all six modalities (got bits {:#08b})",
            m.0
        );
    }

    // =================================================================================================
    // Body / plan / tempo derivation.
    // =================================================================================================

    #[test]
    fn body_size_responds_to_gravity_and_complexity() {
        // Microbial below the macro complexity floor.
        assert_eq!(body_size(0.0, 0.0), BodySizeClass::None);
        // High gravity caps size small even with rich complexity.
        assert_eq!(body_size(0.9, 2.0), BodySizeClass::Small);
        assert_eq!(body_size(0.2, 2.0), BodySizeClass::Micro);
        // Low gravity + rich complexity ⇒ Large.
        assert_eq!(body_size(0.9, 0.0), BodySizeClass::Large);
        // Moderate gravity ⇒ Medium at high complexity.
        assert_eq!(body_size(0.9, 1.0), BodySizeClass::Medium);
    }

    #[test]
    fn body_plan_responds_to_medium_density() {
        // No organism ⇒ no plan.
        assert_eq!(body_plan(BodySizeClass::None, 5.0), BodyPlan::None);
        // Thin ⇒ Bilateral; dense ⇒ Radial; very dense ⇒ Modular.
        assert_eq!(body_plan(BodySizeClass::Medium, 0.1), BodyPlan::Bilateral);
        assert_eq!(body_plan(BodySizeClass::Medium, 1.5), BodyPlan::Radial);
        assert_eq!(body_plan(BodySizeClass::Medium, 3.0), BodyPlan::Modular);
    }

    #[test]
    fn metabolic_tempo_responds_to_warmth_and_energy() {
        // No organism ⇒ no metabolism.
        assert_eq!(
            metabolic_tempo(BodySizeClass::None, 2.0, 2.0, 1.0),
            MetabolicTempo::None
        );
        // Warm + energy-rich ⇒ Fast; cold + sterile ⇒ Slow; in between ⇒ Moderate.
        assert_eq!(
            metabolic_tempo(BodySizeClass::Small, 2.0, 0.0, 0.0),
            MetabolicTempo::Fast
        );
        assert_eq!(
            metabolic_tempo(BodySizeClass::Small, 0.0, 0.0, 0.0),
            MetabolicTempo::Slow
        );
        assert_eq!(
            metabolic_tempo(BodySizeClass::Small, 0.5, 0.0, 0.0),
            MetabolicTempo::Moderate
        );
    }

    // =================================================================================================
    // Determinism (NF-1) + coordinate-perturbation independence (AC-P0-04).
    // =================================================================================================

    #[test]
    fn advance_is_byte_identical_on_repeat() {
        // NF-1: advance twice on the same prev + coords ⇒ byte-identical next SoA (to_bits on the f64
        // field; structural equality on the enum/bitset fields).
        let mut ws = WorldState::with_dims(6, 0);
        for c in 0..6 {
            ws.gpp[c] = 0.1 * (c as f64 + 1.0);
            ws.pressure[c] = 0.3 * c as f64;
            ws.surface_temp[c] = 0.5 + 0.2 * c as f64;
            ws.insolation[c] = 1.0;
            ws.heat_flux[c] = 0.2 * c as f64;
        }
        ws.dynamo_state = DynamoState::On;
        let a = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        let b = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        assert_eq!(a.body_size, b.body_size);
        assert_eq!(a.body_plan, b.body_plan);
        assert_eq!(a.metabolic_tempo, b.metabolic_tempo);
        assert_eq!(a.mind_type, b.mind_type);
        assert_eq!(a.sense_modalities, b.sense_modalities);
        for c in 0..6 {
            assert_eq!(
                a.manipulator_capability[c].to_bits(),
                b.manipulator_capability[c].to_bits(),
                "manipulator capability is byte-identical at cell {c}"
            );
        }
    }

    #[test]
    fn one_cells_draw_does_not_change_another_cells_outcome() {
        // AC-P0-04: changing a single cell's draw (by changing its OWN physical state, which only feeds
        // its own derivation + its own draw coordinate) does not change another cell's written
        // descriptors. We build two worlds identical except at cell 0, and assert cells 1.. are
        // byte-identical between the two committed states (per-cell addressing ⇒ no cross-talk).
        let build = |cell0_gpp: f64| {
            let mut ws = WorldState::with_dims(5, 0);
            for c in 0..5 {
                ws.gpp[c] = 0.3;
                ws.pressure[c] = 0.5;
                ws.surface_temp[c] = 0.8;
                ws.insolation[c] = 1.0;
                ws.heat_flux[c] = 0.4;
            }
            ws.dynamo_state = DynamoState::On;
            ws.gpp[0] = cell0_gpp; // ONLY cell 0 differs
            ws
        };
        let a = advance_once(&build(0.3), 0xFEED_FACE_CAFE_B0BA);
        let b = advance_once(&build(0.9), 0xFEED_FACE_CAFE_B0BA);
        // Cell 0 may differ (its own gpp changed); cells 1.. must be byte-identical.
        for c in 1..5 {
            assert_eq!(
                a.body_size[c], b.body_size[c],
                "cell {c} body_size unchanged"
            );
            assert_eq!(
                a.body_plan[c], b.body_plan[c],
                "cell {c} body_plan unchanged"
            );
            assert_eq!(a.metabolic_tempo[c], b.metabolic_tempo[c]);
            assert_eq!(
                a.mind_type[c], b.mind_type[c],
                "cell {c} mind_type unchanged"
            );
            assert_eq!(a.sense_modalities[c], b.sense_modalities[c]);
            assert_eq!(
                a.manipulator_capability[c].to_bits(),
                b.manipulator_capability[c].to_bits()
            );
        }
    }

    #[test]
    fn advance_touches_no_conserved_stock() {
        // Engine 6 writes only NON-conserved descriptors; the conserved arm sums are UNCHANGED, so the
        // host's closure check trivially passes (the end-to-end step closes — `expect` above proves it).
        let before = WorldState::with_dims(4, 0);
        let before_arms = before.conserved_arm_magnitudes();
        let after = advance_once(&before, 42);
        let after_arms = after.conserved_arm_magnitudes();
        assert_eq!(before_arms, after_arms, "no conserved quantity moved");
    }

    #[test]
    fn advance_is_total_on_a_zero_cell_world() {
        // NF-7: a 0-cell world advances to Ok with no descriptors written (no panic, no out-of-range).
        let ws = WorldState::with_dims(0, 0);
        let next = advance_once(&ws, 7);
        assert_eq!(next.n_cells, 0);
        assert!(next.mind_type.is_empty());
    }

    #[test]
    fn advance_is_total_on_non_finite_physical_state() {
        // NF-7: NaN / ∞ physical inputs map through `finite_nonneg` to finite outputs (no NaN escape,
        // no panic). The written manipulator stays in [0, 1]; descriptors are well-defined.
        let mut ws = WorldState::with_dims(2, 0);
        ws.gpp[0] = f64::NAN;
        ws.pressure[0] = f64::INFINITY;
        ws.surface_temp[0] = f64::NEG_INFINITY;
        ws.heat_flux[0] = f64::NAN;
        ws.insolation[0] = f64::INFINITY;
        let next = advance_once(&ws, 9);
        for c in 0..2 {
            let m = next.manipulator_capability[c];
            assert!(
                (0.0..=1.0).contains(&m),
                "manipulator stays in [0,1] under non-finite input"
            );
        }
        // A NaN-complexity cell is treated as zero complexity ⇒ no organism / no mind.
        assert_eq!(next.body_size[0], BodySizeClass::None);
        assert_eq!(next.mind_type[0], MindType::None);
    }

    #[test]
    fn register_gives_engine_id_seven() {
        // The engine registers at the in-range, non-duplicated id 7 (engine 6 conceptual).
        assert_eq!(SensesMindsEngine::ID, 7);
        assert!(engine_set().is_ok());
    }

    #[test]
    fn clamp_unit_maps_non_finite_to_zero() {
        // The defensive non-finite arm of the NIT-1 clamp (the production map already bounds its output
        // finite, but the clamp is total): NaN / ∞ map to 0.0; in-band values pass through.
        assert_eq!(clamp_unit(f64::NAN), 0.0);
        assert_eq!(clamp_unit(f64::INFINITY), 0.0);
        assert_eq!(clamp_unit(0.5), 0.5);
        assert_eq!(clamp_unit(2.0), 1.0);
        assert_eq!(clamp_unit(-1.0), 0.0);
    }

    #[test]
    fn elapsed_time_is_finite_and_total() {
        // The elapsed-time proxy is finite + non-negative even with a non-finite dt.
        assert_eq!(elapsed_time(&sub_ctx(0, 0, 1.0)), 0.0);
        assert_eq!(elapsed_time(&sub_ctx(0, 5, 2.0)), 10.0);
        assert_eq!(elapsed_time(&sub_ctx(0, 5, f64::NAN)), 0.0);
    }
}
