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
//! # Provisional physics (D-028) + rational maps (NF-1)
//!
//! Every derivation is a module-scope provisional `const` (D-028 — engines hardcode their own
//! provisional physics consts; final at P5 calibration) over RATIONAL maps only (NO `exp`/`ln`/`powf`/
//! `sin`/`mul_add` DIRECTLY) — EXCEPT the mind / complexity leaky-accumulator integration, which (like
//! `life.rs`) routes through `ages_numerics::accumulate`, the ONE sanctioned transcendental-equivalent
//! (it calls `exp`/`exp_m1`; see that module's NF-1 note, and the same-build determinism scope it sets). The committed physical state carries no explicit gravity / medium-density /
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
use ages_numerics::{accumulate, draw_unit, DrawAddr};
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

// --- M7/R4 (M7E-MIND): the THREE per-type mind-emergence draw tags. Each emergence ROUTE
//     {Solitary, Hive, Diffuse} gets its OWN coordinate draw so no type is structurally easier — a
//     type's rarity is set by its OWN per-type rate lever × source gain, NOT by sharing a draw stream
//     (L1719-1721). These are the constants doc's reserved "LIFE_MIND_*" draws; the namespace is engine
//     6's because engine 6 OWNS the mind-type writer (and already owns `TAG_MIND_EMERGENCE`). The
//     draw-schema bump that reserved this whole emergence draw set is M7E-SCHEMA's (`draw_schema_version`
//     1→2, constants/src/lib.rs:311-326) — we do NOT bump it here; we only PIN the local tag values
//     (the next free numbers AFTER `TAG_MIND_EMERGENCE = 0`). ---
/// `purpose_tag` for the R4 SOLITARY-mind emergence draw (its own per-cell coordinate, AC-P5-03).
const TAG_MIND_SOLITARY: u16 = 1;
/// `purpose_tag` for the R4 HIVE-mind emergence draw (its own per-cell coordinate, AC-P5-03).
const TAG_MIND_HIVE: u16 = 2;
/// `purpose_tag` for the R4 DIFFUSE-mind emergence draw (its own per-cell coordinate, AC-P5-03).
const TAG_MIND_DIFFUSE: u16 = 3;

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
//     BE REACHABLE, by TWO complementary routes: the INSTANTANEOUS incumbent route (`mind_type` below)
//     classifies Solitary / Hive from the signalling channel; DIFFUSE is reached SOLELY via the R4
//     emergence accumulator (`apply_mind_hazard`, gated by `mind_rate_diffuse`) — never instantaneously,
//     so the diffuse-rate lever genuinely actuates the census (M7E ladder integration). ---
/// Per-unit-time hazard SCALE for a mind emerging at all (multiplied by realized complexity and elapsed
/// alive-time, then compared to the draw). PROVISIONAL.
const MIND_HAZARD_SCALE: f64 = 0.08;
/// Realized-complexity floor below which NO mind emerges (a pre-cognitive / microbial cell stays
/// `MindType::None` regardless of the draw). PROVISIONAL band edge.
const MIND_COMPLEXITY_FLOOR: f64 = 0.2;
/// High-bandwidth SIGNALLING score above which a HIVE (collective, many-bodied) mind emerges (rather
/// than a solitary mind). Reachable via CHEMORECEPTION ALONE, so a dead-dynamo world still reaches it.
/// PROVISIONAL.
const HIVE_SIGNALLING_THRESHOLD: f64 = 0.95;

// =====================================================================================================
// M7/R4 (M7E-MIND) — the per-type mind-emergence SOFT HAZARD source-gain shaping (PROVISIONAL, D-006).
//
// Each of the three minds {Solitary, Hive, Diffuse} has its OWN per-cell leaky-accumulator hazard
// (`mind_hazard_{solitary,hive,diffuse}` on WorldState), fired against its OWN per-cell draw
// (`TAG_MIND_{SOLITARY,HIVE,DIFFUSE}`) — so no type is structurally easier (L1719-1721). The accumulator
// only FILLS on a COMPLEX FOCAL cohort (the gate `complexity[cell] >= isolation_criterion &&
// focal_lineage[cell]`); each type's source GAIN ∈ [0, 1] is then shaped by the GROUP-LEVEL drivers
// REQUIREMENTS demands (L1783-1804) — resource patchiness, communication bandwidth BOUNDED BY THE
// REALIZED SENSE SET, and density — so a sense profile biases WHICH type fills fastest WITHOUT starving
// any (a touch/thermo-only lineage biases Solitary; chemoreception alone carries Hive/Diffuse on a dead
// dynamo, L1792-1794; Diffuse is a parallel OR, L1795-1799). The RATE lever is the binding scarcity —
// the gain only re-weights WHICH type, the rate floor (1e-6) keeps minds the EXCEPTION even with the
// gate at the LOOSE end of its band (L1713/L1722-1726 anti-tautology).
// =====================================================================================================

/// Base source gain a route carries once the complex-focal gate is open and the route's channel is
/// present (so even a sparse sense set keeps SOME drive — no type is starved to a flat zero). PROVISIONAL.
const MIND_SOURCE_BASE: f64 = 0.2;
/// How strongly the realized COMMUNICATION-BANDWIDTH channel (chemo-backed signalling, electro additive)
/// boosts the HIVE source gain (high-bandwidth collective signalling favours a hive). PROVISIONAL.
const MIND_BANDWIDTH_GAIN: f64 = 0.8;
/// How strongly the physical/chemical CONNECTIVITY (dense medium, chemo syncytium, electrochemical
/// overlap) boosts the DIFFUSE source gain (a distributed no-locus mind). PROVISIONAL.
const MIND_CONNECTIVITY_GAIN: f64 = 0.6;
/// The electro-signalling ADDEND a present dynamo contributes to the Hive/Diffuse bandwidth/connectivity
/// — an ADDITIVE bonus only, NEVER a gate: a dead dynamo merely drops this addend, it does not zero the
/// chemo-backed channel (L1792-1794 — Hive/Diffuse must not be starved by a dead dynamo). PROVISIONAL.
const MIND_ELECTRO_ADDEND: f64 = 0.4;
/// The SOLITARY bias a LOW-bandwidth lineage carries: a sense set with NO chemo-backed signalling channel
/// (touch/thermo-only, dead dynamo) cannot coordinate a collective, so individual cognition dominates —
/// this addend lifts the solitary source gain when the bandwidth channel is absent. PROVISIONAL.
const MIND_SOLITARY_BIAS: f64 = 0.6;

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
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // MIND-AWAKENING beat (BEATS-EMIT): the firing a world gains its FIRST mind is a narrative
        // landmark in the "ages" arc (the planet awakens to cognition). Read the committed `prev` minds
        // BEFORE the per-cell loop writes `next`; emit ONE beat per world-first emergence, labelled by the
        // emerging mind TYPE (Solitary / Hive / Diffuse), so the event is sparse (not per-cell spam) and
        // the type is observable. A world that already had a mind emits nothing further.
        let prev_had_mind = prev
            .mind_type
            .iter()
            .any(|m| !matches!(m, MindType::None));
        let mut first_emerged: Option<MindType> = None;
        // The planetary dynamo is a GLOBAL mode (the electro / magneto signal source). A dynamo-ON
        // world has a magnetic field organisms can sense; a dead-dynamo world does NOT (so electro is
        // absent there — but mind-type reachability does NOT depend on it, see `mind_type`).
        let dynamo_on = matches!(prev.dynamo_state, DynamoState::On);
        // Elapsed alive-time proxy for the mind-emergence hazard: `macro_tick × dt` (D-014 — engines
        // derive elapsed time locally from the tick, never a carried `t`). Bounded finite.
        let elapsed = elapsed_time(ctx);
        // The per-firing span the R4 leaky-accumulator hazard integrates over (the closed-form
        // `accumulate` is the EXACT `dA/dt = r̄ − λA` solution, so a span integrated at 1×/4×/16×
        // sub-steps agrees to ε_tol — sub-step invariant, AC-MR-00). Non-finite ⇒ 0.0 (NF-7).
        let dt = if ctx.dt.is_finite() {
            ctx.dt.max(0.0)
        } else {
            0.0
        };

        let n = next.n_cells;
        for cell in 0..n {
            let coord = u32::try_from(cell).unwrap_or(u32::MAX);

            // --- Read the committed physical state (proxies documented at module scope). Total reads. ---
            let gravity = finite_nonneg(prev.heat_flux.get(cell).copied().unwrap_or(0.0));
            let medium = finite_nonneg(prev.pressure.get(cell).copied().unwrap_or(0.0));
            let temp = finite_nonneg(prev.surface_temp.get(cell).copied().unwrap_or(0.0));
            let insol = finite_nonneg(prev.insolation.get(cell).copied().unwrap_or(0.0));
            // The `gpp` PROXY for realized biological complexity — the gain / shaping input to the body /
            // tempo / modality / mind-route maps. DISTINCT from the R2 gate field `prev.complexity` (the
            // committed R2 order parameter `apply_mind_hazard` reads at the complex-focal GATE): this is
            // the productivity proxy, that is the emergence order parameter — do NOT conflate them.
            let gpp_complexity = finite_nonneg(prev.gpp.get(cell).copied().unwrap_or(0.0));
            let dose = finite_nonneg(prev.radiation_dose.get(cell).copied().unwrap_or(0.0));

            // --- 1. Body size / plan / metabolic tempo (closed enums). ---
            let size = body_size(gpp_complexity, gravity);
            let plan = body_plan(size, medium);
            let tempo = metabolic_tempo(size, temp, insol, gpp_complexity);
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
            let manipulator = manipulator_capability(plan, medium, gpp_complexity);
            if let Some(slot) = next.manipulator_capability.get_mut(cell) {
                // The field type does not enforce [0, 1] — engine 6 OWNS the clamp (NIT-1, NF-7).
                *slot = clamp_unit(manipulator);
            }

            // --- 3. Realized sense-modality set (bitset; a bit set ONLY where its signal exists). ---
            let modalities = sense_modalities(insol, medium, temp, gpp_complexity, dose, dynamo_on);
            if let Some(slot) = next.sense_modalities.get_mut(cell) {
                *slot = modalities;
            }

            // --- 4. Mind-type emergence (soft hazard vs the per-event seed-addressed draw). The
            //     pre-existing INSTANTANEOUS route (`mind_type`) is UNCHANGED — its draw stays on
            //     `TAG_MIND_EMERGENCE`, so the R4 overlay below never perturbs its addressing (OD-7). ---
            let draw = draw_unit(Self::cell_addr(ctx, coord, TAG_MIND_EMERGENCE));
            let mind = mind_type(gpp_complexity, elapsed, draw, modalities, medium, dynamo_on);

            // --- 4b. M7/R4 (M7E-MIND): the per-type leaky-accumulator SOFT HAZARD overlay. ADDITIVE
            //     behind the three rate levers (D-075 OD-7): at the neutral operating point
            //     (`mind_rate_* == 0` — every `with_dims` test world) `apply_mind_hazard` early-returns,
            //     touching NO accumulator and returning the pre-existing `mind` unchanged ⇒ byte-identical
            //     to pre-M7E-MIND. When active it advances the three accumulators (closed-form `accumulate`
            //     — sub-step invariant, AC-MR-00) and FILLS only the `None` the incumbent `mind_type` route
            //     left this tick (D-078 fill-only precedence): R4 NEVER overrides a SAME-TICK incumbent
            //     classification — if `mind` is already non-`None` it is returned unchanged; only on a
            //     COMPLEX FOCAL cohort that is STILL mind-`None` does it fire None->{Solitary,Hive,Diffuse}
            //     via each type's OWN per-cell draw. ---
            let mind = apply_mind_hazard(
                ctx,
                prev,
                next,
                cell,
                coord,
                gpp_complexity,
                medium,
                modalities,
                dynamo_on,
                mind,
                dt,
            );
            if let Some(slot) = next.mind_type.get_mut(cell) {
                *slot = mind;
            }
            // Record the world's FIRST mind emergence (a cell crossing None → a mind) for the awakening
            // beat, only on a world that had no mind before this firing.
            if !prev_had_mind && first_emerged.is_none() && !matches!(mind, MindType::None) {
                first_emerged = Some(mind);
            }
        }

        // Emit the world-first MIND-AWAKENING beat once, labelled by the emerging type.
        if !prev_had_mind {
            if let Some(kind) = first_emerged {
                evs.push(Event::Beat(ages_world::BeatKind::at(
                    MIND_AWAKENING_BEAT_BASE + mind_type_discriminant(kind),
                    ctx.macro_tick,
                )));
            }
        }

        Ok(())
    }
}

/// `archetype_label` base for the world-first MIND-AWAKENING beat; the emerging mind TYPE is added as a
/// small offset (Solitary 0 / Hive 1 / Diffuse 2) so the renderer can name which cognition awoke.
const MIND_AWAKENING_BEAT_BASE: u16 = 0x6000;

/// The 0/1/2 label offset for a mind type (Solitary / Hive / Diffuse) — a closed, frozen mapping (the
/// beat label is printed verbatim, so the offsets are pinned).
fn mind_type_discriminant(kind: MindType) -> u16 {
    match kind {
        MindType::Solitary => 0,
        MindType::Hive => 1,
        MindType::Diffuse => 2,
        MindType::None => 3,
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

/// **Instantaneous mind-type emergence** — the incumbent route's group-level attribute. A SOFT HAZARD
/// integrated over alive-time (`complexity × elapsed`) vs the per-event seed-addressed `draw` ∈ [0, 1).
/// Below [`MIND_COMPLEXITY_FLOOR`] no mind emerges. When a mind DOES emerge this route yields one of
/// `{Solitary, Hive}` — it does NOT mint **Diffuse**:
///
/// - **Hive** (collective, many-bodied) via high-bandwidth SIGNALLING, reachable via CHEMORECEPTION
///   ALONE (chemical signalling among many bodies) — a dead-dynamo world still reaches it; a present
///   dynamo adds an electro signalling BONUS, never a gate.
/// - **Solitary** (individual cognition) — the default emerged mind when the hive-signalling channel is
///   not strong enough.
/// - **Diffuse** (distributed, no locus) is DELIBERATELY ABSENT here: a distributed syncytial mind is an
///   inherently emergent, accumulated collective property and is the EXCLUSIVE product of the R4
///   emergence pathway ([`apply_mind_hazard`], gated by `mind_rate_diffuse`). Keeping Diffuse out of the
///   instantaneous route is load-bearing for the M7E ladder-integration lever proofs (zeroing the diffuse
///   rate must collapse diffuse PRESENCE to 0 — impossible if a dense medium could mint Diffuse here).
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

    // A mind emerged — choose the ROUTE from the two COLLECTIVE channels, picking whichever is stronger
    // (each must clear its own threshold; if neither does, the mind is an individual — Solitary). The two
    // channels are physically DISTINCT and must not be fed by the same signal, or one structurally
    // dominates the other (the pre-fix bug: chemoreception fed the diffuse "syncytium" at 2× AND was
    // checked first, so every chemo-bearing cohort became Diffuse and Hive was unreachable):
    //
    //  • HIVE = high-bandwidth SIGNALLING among many SEPARATE bodies — long-range communication:
    //    CHEMICAL signalling (chemoreception, scaled by realized complexity) PLUS ELECTRICAL signalling
    //    when a planetary dynamo provides a magnetic/electro channel. Reachable via chemoreception alone
    //    (a dead-dynamo chemo cohort still signals); the dynamo is a BONUS, never a gate.
    //
    // DIFFUSE is DELIBERATELY NOT classified here. A distributed syncytial mind is an inherently
    // EMERGENT, accumulated collective property — it is the R4 emergence pathway's exclusive product
    // (`apply_mind_hazard`, gated by the `mind_rate_diffuse` lever), NEVER an instantaneous incumbent
    // classification. Keeping it out of this route is load-bearing: the M7E ladder-integration lever
    // proofs key on diffuse PRESENCE collapsing to 0 when `mind_rate_diffuse` is zeroed — which only
    // holds if the incumbent route cannot mint Diffuse from raw environmental medium (the regression
    // this guards against: a dense-medium cohort instantly read as Diffuse, masking the lever). The
    // incumbent route therefore yields only Hive (signalling) or the Solitary default; the medium
    // feeds Diffuse SOLELY through the R4 accumulator.
    let has_chemo = modalities.has(BIT_CHEMO);
    let chemo_signalling = if has_chemo { complexity } else { 0.0 };
    let electro_signalling = if dynamo_on { MIND_ELECTRO_ADDEND } else { 0.0 };
    let signalling = chemo_signalling + electro_signalling;

    if signalling >= HIVE_SIGNALLING_THRESHOLD {
        return MindType::Hive;
    }

    // --- Solitary (the default emerged individual mind; Diffuse is the R4 pathway's job, not this one) ---
    let _ = medium; // the medium drives Diffuse via R4 (`mind_source_gains`), not the incumbent route.
    MindType::Solitary
}

/// The per-type R4 mind-emergence SOURCE GAINS `[solitary, hive, diffuse]` ∈ [0, 1], shaped by the
/// GROUP-LEVEL drivers REQUIREMENTS demands (L1783-1804) bounded by the REALIZED sense set:
///
/// - **communication bandwidth** = a chemo-backed signalling channel (chemoreception present ⇒ the
///   collective can chemically signal, scaled by realized complexity) PLUS an ADDITIVE electro addend
///   when the dynamo is present. The electro addend is a BONUS, never a gate — a DEAD-DYNAMO chemo
///   lineage keeps the chemo channel, so Hive/Diffuse are NOT starved by a dead dynamo (L1792-1794).
/// - **connectivity** (density) = a dense / present medium (physical syncytial contact) OR an
///   electrochemical overlap (dynamo + medium) OR the chemo syncytium — a PARALLEL OR (L1795-1799).
/// - **Solitary** is biased UP when the bandwidth channel is ABSENT (a touch/thermo-only, dead-dynamo
///   lineage cannot coordinate a collective ⇒ individual cognition dominates) — so a touch/thermo-only
///   profile biases Solitary while a chemo profile biases Hive/Diffuse.
///
/// Every gain is `MIND_SOURCE_BASE + <driver>` CLAMPED to [0, 1] (a non-zero base so NO type is starved
/// to a flat zero — each stays REACHABLE, AC-P5-03; the per-type RATE lever is the binding scarcity, not
/// the gain — L1722-1726). RATIONAL only (no transcendental, NF-1); total (NF-7).
fn mind_source_gains(
    complexity: f64,
    medium: f64,
    modalities: SenseModalitySet,
    dynamo_on: bool,
) -> [f64; 3] {
    let has_chemo = modalities.has(BIT_CHEMO);
    let electro_addend = if dynamo_on { MIND_ELECTRO_ADDEND } else { 0.0 };

    // Communication BANDWIDTH (bounded by the realized sense set): chemo-backed signalling (chemical
    // signalling among many bodies, scaled by realized complexity) + the additive electro bonus. A
    // dead-dynamo chemo lineage retains the chemo leg (the electro addend is just 0 there).
    let chemo_signalling = if has_chemo { complexity } else { 0.0 };
    let bandwidth = chemo_signalling + electro_addend;

    // CONNECTIVITY (density): the parallel-OR of physical (dense medium), electrochemical (dynamo +
    // medium), and chemo-syncytial (chemo-backed metabolic coupling) routes — the strongest leg.
    let physical = medium;
    let electrochemical = if dynamo_on && medium > 0.0 {
        MIND_ELECTRO_ADDEND
    } else {
        0.0
    };
    // The chemo-syncytial (Diffuse connectivity) term is DELIBERATELY the same `complexity` expression as
    // the chemo-signalling (Hive bandwidth) term above — NOT a copy-paste slip. They are equal so a
    // chemo-only, thin-medium, dead-dynamo lineage carries EQUAL chemo drive into both, and the
    // additive electro addend on `bandwidth` (vs the max-of-legs `connectivity`) then biases Hive over
    // Diffuse there — INTENTIONAL: such a lineage is a signalling cohort, not a distributed syncytium.
    let chemo_syncytial = if has_chemo { complexity } else { 0.0 };
    let connectivity = physical.max(electrochemical).max(chemo_syncytial);

    // SOLITARY bias: high when the bandwidth channel is ABSENT (no chemo signalling AND no electro) — a
    // low-bandwidth lineage falls back on individual cognition.
    let low_bandwidth = if bandwidth <= 0.0 {
        MIND_SOLITARY_BIAS
    } else {
        0.0
    };

    let solitary = clamp_unit(MIND_SOURCE_BASE + low_bandwidth);
    let hive = clamp_unit(MIND_SOURCE_BASE + MIND_BANDWIDTH_GAIN * bandwidth);
    let diffuse = clamp_unit(MIND_SOURCE_BASE + MIND_CONNECTIVITY_GAIN * connectivity);
    [solitary, hive, diffuse]
}

/// One leaky-accumulator step of a per-type R4 mind hazard (M7E-MIND): integrate the committed
/// `prev_hazard` by the CLOSED-FORM [`accumulate`] (NOT Euler — AC-MR-00) with SOURCE `r̄ = rate · gain`
/// (the per-type rate lever × the [`mind_source_gains`] shaping) GATED to `0.0` off a complex focal
/// cohort, and DRAIN `λ = drain` (the shared `complexity_drain` mirror — there is NO distinct
/// `mind_drain` lever, that axis is M7E-SCHEMA's). SYMMETRIC with the R2/R3 hazards: because it is
/// `accumulate`'s exact `dA/dt = r̄ − λA` solution, a fixed-source span integrated at 1×/4×/16× sub-steps
/// agrees to ε_tol — a per-sub-step MEMORYLESS Bernoulli (`rate > draw`) would instead get `n_sub`
/// firing opportunities and its realized incidence would SCALE with the sub-step count (AC-MR-00). The
/// steady-state ceiling is the SUB-LINEAR, FINITE `r̄/λ` (a marginal world does NOT drift to certainty by
/// waiting). Finite + non-negative (NF-7). At the neutral lever (`rate == 0`) the source is 0 ⇒ the
/// accumulator stays 0 (D-075 OD-7).
fn mind_hazard_step(prev_hazard: f64, rate: f64, gain: f64, gate: f64, drain: f64, dt: f64) -> f64 {
    let a0 = finite_nonneg(prev_hazard);
    let r_bar = finite_nonneg(rate) * clamp_unit(gain) * clamp_unit(gate);
    let lambda = finite_nonneg(drain);
    accumulate(a0, lambda, r_bar, dt).max(0.0)
}

/// M7/R4 (M7E-MIND): the per-type mind-emergence SOFT HAZARD overlay. Advance the three per-cell
/// accumulators (`mind_hazard_{solitary,hive,diffuse}`) by the closed-form [`mind_hazard_step`] and, on a
/// COMPLEX FOCAL cohort that is still mind-`None`, fire `None -> {Solitary, Hive, Diffuse}` via each
/// type's OWN per-cell draw (`TAG_MIND_{SOLITARY,HIVE,DIFFUSE}`) — so no type is structurally easier
/// (L1719-1721) and all three are reachable (AC-P5-03). Returns the committed mind for the cell.
///
/// **The complex-focal GATE** (the orchestrator-pinned R4 condition): the accumulator only FILLS while
/// `complexity[cell] >= isolation_criterion && focal_lineage[cell]` — a complex, isolated (focal) cohort.
/// Off the gate the source is 0 (the hazard only drains). The rate lever is the BINDING scarcity, NOT the
/// gate: even with the gate at the LOOSE end of its band, the per-type rate (≈1e-6) keeps a mind the
/// EXCEPTION on a THIN fraction of worlds (L1713/L1722-1726 anti-tautology).
///
/// **Fill-only precedence (D-078):** R4 only ever FILLS the `None` the incumbent instantaneous route left
/// this tick — it NEVER overrides a SAME-TICK classification. The incoming `prior` is the POST-incumbent
/// value for THIS tick; if it is already non-`None` (the incumbent fired a type X this tick) R4 returns
/// `prior` UNCHANGED, so the incumbent route is authoritative for any cell it classifies and R4 cannot
/// swap X for a different R4 type Y. R4 fires a type ONLY when, after the incumbent route ran, the cell is
/// STILL `None`.
///
/// **Persistence (no regression, AC #1):** a cell whose PREV mind is already non-`None` KEEPS its mind —
/// the R4 route only ever lifts `None -> X`, never overwrites/regresses an emerged mind (this also
/// defends against the L55 transient-`None` the instantaneous route can blank to for a tick: when the
/// incumbent blanks `prior` to `None`, the carried prev-tick mind is restored). When PREV is `None` and no
/// R4 type fires, the pre-existing instantaneous `prior` value is returned UNCHANGED.
///
/// **OD-7 neutrality (D-075):** at the neutral levers (`mind_rate_* == 0` — every `with_dims` world) the
/// function EARLY-RETURNS `prior` before touching ANY accumulator slot, so a `with_dims` world is
/// byte-identical to pre-M7E-MIND (no draw consumed on the new tags, no accumulator written, no
/// transition). Total (NF-7): a missing slot is a no-op; every map is rational + bounded; never panics.
#[allow(clippy::too_many_arguments)]
fn apply_mind_hazard(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    cell: usize,
    coord: u32,
    complexity: f64,
    medium: f64,
    modalities: SenseModalitySet,
    dynamo_on: bool,
    prior: MindType,
    dt: f64,
) -> MindType {
    // ADDITIVE-BEHIND-THE-LEVER (D-075 OD-7): at the neutral operating point (all three per-type rates
    // zero — every `with_dims` world) do NOTHING — leave every R4 accumulator at its genesis value and
    // return the pre-existing `prior` mind so the engine output is byte-identical to pre-M7E-MIND. The
    // mechanism is "off" when ALL three mind rates are zero (no per-type hazard can fire). This early
    // return is the structural neutrality guarantee (L95 pattern). No draw is consumed on the new tags.
    if !(prev.mind_rate_solitary > 0.0 || prev.mind_rate_hive > 0.0 || prev.mind_rate_diffuse > 0.0)
    {
        return prior;
    }

    // The COMPLEX-FOCAL gate (the R4 firing precondition): a complex, isolated (focal) cohort. The
    // accumulators fill ONLY while it holds (else the source is 0 — the hazard only drains). Reads the
    // committed R2/R3 order parameters from `prev` (Life id 6 committed them earlier this sub-step).
    let prev_complexity = clamp_unit(prev.complexity.get(cell).copied().unwrap_or(0.0));
    let focal = prev.focal_lineage.get(cell).copied().unwrap_or(false);
    let gate =
        if focal && prev.isolation_criterion > 0.0 && prev_complexity >= prev.isolation_criterion {
            1.0
        } else {
            0.0
        };

    // The per-type source GAINS (group-level drivers bounded by the realized sense set). Computed even
    // off the gate so the accumulators DRAIN consistently — the gate (not the gain) shuts the source.
    //
    // The collective-mind bandwidth/connectivity reads the DURABLE complexity — the committed R2 order
    // parameter (`prev_complexity`), NOT just this tick's volatile productivity proxy (`complexity` =
    // gpp). A complex lineage RETAINS its chemical-signalling / syncytial capability even when this tick's
    // gpp dips; keying the chemo channels to the instantaneous proxy starved HIVE (chemo-signalling ∝ gpp
    // went weak at the firing cells, while DIFFUSE still drew on the substantial atmospheric medium) so
    // hive could never out-compete diffuse. Using the durable complexity lets the two collective routes
    // compete fairly — thin-medium / dynamo-rich worlds → Hive (signalling), thick-medium → Diffuse
    // (connectivity) — while SOLITARY is preserved wherever chemoreception is genuinely absent (the
    // `has_chemo` modality gate still reads the instantaneous sense set, so a productivity-collapsed cell
    // carries no bandwidth and falls back to individual cognition). `apply_mind_hazard` early-returns at
    // the neutral lever, so this never perturbs OD-7.
    let collective_complexity = complexity.max(prev_complexity);
    let gains = mind_source_gains(collective_complexity, medium, modalities, dynamo_on);

    // Advance the three per-type accumulators by the closed-form `accumulate` (sub-step invariant). Each
    // has its OWN rate lever × its OWN gain, gated by the shared complex-focal gate, draining at the
    // shared `complexity_drain` (no distinct `mind_drain` lever — that axis is M7E-SCHEMA's).
    let prev_sol = prev.mind_hazard_solitary.get(cell).copied().unwrap_or(0.0);
    let prev_hiv = prev.mind_hazard_hive.get(cell).copied().unwrap_or(0.0);
    let prev_dif = prev.mind_hazard_diffuse.get(cell).copied().unwrap_or(0.0);
    let haz_sol = mind_hazard_step(
        prev_sol,
        prev.mind_rate_solitary,
        gains[0],
        gate,
        prev.complexity_drain,
        dt,
    );
    let haz_hiv = mind_hazard_step(
        prev_hiv,
        prev.mind_rate_hive,
        gains[1],
        gate,
        prev.complexity_drain,
        dt,
    );
    let haz_dif = mind_hazard_step(
        prev_dif,
        prev.mind_rate_diffuse,
        gains[2],
        gate,
        prev.complexity_drain,
        dt,
    );
    if let Some(slot) = next.mind_hazard_solitary.get_mut(cell) {
        *slot = haz_sol;
    }
    if let Some(slot) = next.mind_hazard_hive.get_mut(cell) {
        *slot = haz_hiv;
    }
    if let Some(slot) = next.mind_hazard_diffuse.get_mut(cell) {
        *slot = haz_dif;
    }

    // FILL-ONLY PRECEDENCE (D-078): R4 only fills the `None` the incumbent left this tick — it NEVER
    // overrides a SAME-TICK classification. The incoming `prior` is the POST-incumbent value for THIS
    // tick; if it is already non-`None` (the incumbent instantaneous route FIRED a type X this tick), R4
    // returns `prior` UNCHANGED rather than replacing X with a different R4 type Y. This makes the
    // incumbent route authoritative for any cell it classifies; R4 is strictly a None-filler.
    if !matches!(prior, MindType::None) {
        return prior;
    }

    // PERSISTENCE (no regression, AC #1): an already-emerged mind on `prev` KEEPS its type even when the
    // incumbent route transiently blanked to `None` this tick (the L55 transient-`None`). `prior` is
    // `None` here (the early return above), so this restores the carried prev-tick mind — R4 only ever
    // lifts `None -> X`, never regresses an emerged mind.
    let prev_mind = prev.mind_type.get(cell).copied().unwrap_or(MindType::None);
    if !matches!(prev_mind, MindType::None) {
        return prev_mind;
    }

    // FIRE `None -> {Solitary, Hive, Diffuse}`: each type vs its OWN per-cell draw (so no type is
    // structurally easier — L1719-1721). The draws genuinely GATE (a different seed ⇒ a different yes/no
    // at the same accumulated hazard; the ensemble over seeds is a graded onset fraction — NF-1). The
    // type whose accumulator has crossed its OWN draw by the WIDEST margin wins a same-tick tie (a
    // deterministic, draw-seeded resolution — no allocation/iteration order, NF-1).
    let draw_sol = draw_unit(SensesMindsEngine::cell_addr(ctx, coord, TAG_MIND_SOLITARY));
    let draw_hiv = draw_unit(SensesMindsEngine::cell_addr(ctx, coord, TAG_MIND_HIVE));
    let draw_dif = draw_unit(SensesMindsEngine::cell_addr(ctx, coord, TAG_MIND_DIFFUSE));
    let margin_sol = haz_sol - clamp_unit(draw_sol);
    let margin_hiv = haz_hiv - clamp_unit(draw_hiv);
    let margin_dif = haz_dif - clamp_unit(draw_dif);

    // Choose the type whose accumulator crossed its OWN draw by the WIDEST margin (a type fires only if
    // its margin is strictly positive). The selection rides ordered `>` compares against a running best —
    // NO float-equality (clippy::float_cmp) — with a FIXED precedence on a tie (Solitary > Hive >
    // Diffuse): a later type must STRICTLY EXCEED the incumbent to displace it, so an exact tie keeps the
    // earlier-precedence type (a deterministic, draw-seeded resolution — no allocation/iteration order,
    // NF-1). All-non-positive ⇒ no R4 fire (the pre-existing `prior` stands).
    let mut chosen = MindType::None;
    let mut best = 0.0_f64;
    if margin_sol > best {
        best = margin_sol;
        chosen = MindType::Solitary;
    }
    if margin_hiv > best {
        best = margin_hiv;
        chosen = MindType::Hive;
    }
    if margin_dif > best {
        chosen = MindType::Diffuse;
    }
    if matches!(chosen, MindType::None) {
        return prior;
    }
    chosen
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
        // HIVE via CHEMORECEPTION ALONE on a DEAD-DYNAMO world: chemical SIGNALLING (= complexity) reaches
        // the hive bar with NO electro contribution, on a thin medium so the diffuse (physical) route is
        // below its threshold. A high-complexity chemo cohort can thus form a hive without a dynamo.
        let mind = mind_type(
            0.98, // chemo-signalling 0.98 >= 0.95 (HIVE_SIGNALLING_THRESHOLD) on chemo ALONE
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.1,   // thin medium ⇒ diffuse connectivity below threshold
            false, // DEAD dynamo (no electro) — hive reached via chemoreception alone
        );
        assert_eq!(
            mind,
            MindType::Hive,
            "a dead-dynamo chemo world reaches Hive via chemoreception alone, got {mind:?}"
        );
    }

    #[test]
    fn mind_hive_strict_via_electro_plus_chemo_signalling() {
        // A STRICT Hive outcome: a dynamo-on cell whose ELECTRO signalling (0.4) PLUS chemo-signalling
        // crosses the hive bar, while a thin medium keeps the diffuse (physical-connectivity) route off:
        //   complexity 0.6 ⇒ chemo-signalling 0.6 + electro 0.4 = 1.0 >= 0.95 (HIVE_SIGNALLING_THRESHOLD),
        //   medium 0.0 < 0.78 (DIFFUSE_CONNECTIVITY_THRESHOLD) ⇒ no diffuse ⇒ Hive.
        let mind = mind_type(
            0.6,
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.0,  // medium 0 ⇒ diffuse physical route off
            true, // dynamo ⇒ electro signalling 0.4
        );
        assert_eq!(
            mind,
            MindType::Hive,
            "signalling crosses hive with no diffuse route ⇒ Hive"
        );
    }

    #[test]
    fn incumbent_route_does_not_mint_diffuse_from_a_dense_medium_alone() {
        // INVARIANT (the M7E ladder-integration lever proof depends on it): the instantaneous incumbent
        // route NEVER classifies Diffuse — a distributed syncytial mind is the R4 EMERGENCE pathway's
        // exclusive product (gated by `mind_rate_diffuse`). So a dense medium with NO signalling
        // (no chemo, dead dynamo) yields the Solitary DEFAULT here, NOT Diffuse; the medium feeds Diffuse
        // only through R4 (`mind_source_gains` → `apply_mind_hazard`).
        let mind = mind_type(
            0.5,
            100.0,
            0.0,
            SenseModalitySet(0), // no chemo
            5.0,                 // a dense medium — but the incumbent route ignores it for Diffuse
            false,               // DEAD dynamo ⇒ no signalling
        );
        assert_eq!(
            mind,
            MindType::Solitary,
            "a dense medium alone yields the Solitary default — the incumbent route never mints Diffuse"
        );
    }

    #[test]
    fn incumbent_route_yields_solitary_for_weak_chemo_on_a_dense_medium() {
        // Sub-hive chemo signalling (0.6 < 0.95) on a dense medium: the incumbent route does NOT read the
        // medium for Diffuse (R4 owns Diffuse), so it falls to the Solitary default — NOT Diffuse.
        let mind = mind_type(
            0.6, // chemo-signalling 0.6 < 0.95 (no hive)
            100.0,
            0.0,
            SenseModalitySet(1 << BIT_CHEMO),
            0.85,  // a dense medium — irrelevant to the incumbent route
            false, // DEAD dynamo
        );
        assert_eq!(
            mind,
            MindType::Solitary,
            "weak signalling on any medium yields Solitary — the incumbent route never mints Diffuse"
        );
    }

    #[test]
    fn incumbent_route_yields_solitary_for_subhive_electro_on_a_dense_medium() {
        // Electro-only signalling (0.4 < 0.95) on a dense medium with a dynamo: still below the hive bar,
        // and the incumbent route does not read the medium for Diffuse ⇒ Solitary (Diffuse is R4-only).
        let mind = mind_type(
            0.5,
            100.0,
            0.0,
            SenseModalitySet(0), // no chemo ⇒ signalling = electro only (0.4 < 0.95)
            0.8,                 // a dense medium — irrelevant to the incumbent route
            true,                // dynamo ON
        );
        assert_eq!(
            mind,
            MindType::Solitary,
            "sub-hive signalling yields Solitary — the incumbent route never mints Diffuse"
        );
    }

    #[test]
    fn incumbent_route_reaches_none_solitary_and_hive_end_to_end() {
        // The instantaneous incumbent route's repertoire is {None, Solitary, Hive} — it NEVER mints
        // Diffuse (a distributed syncytial mind is the R4 EMERGENCE pathway's exclusive product, gated by
        // `mind_rate_diffuse`; its reachability is proven by the M7E ladder-integration lever tests, which
        // drive R4 with a raised rate). Here we drive engine 6 through the host on hand-picked physical
        // worlds so each of None / Solitary / Hive appears, and confirm a dense medium ALONE does NOT mint
        // Diffuse through this route (the invariant the lever proof depends on).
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
        // moderate-complexity, thin-medium, dead-dynamo world whose signalling route stays below the bar
        // once a mind emerges).

        // (NOT Diffuse) a dense-medium world: with mind rates at the neutral 0 (R4 off) and no signalling,
        // the dense medium does NOT mint Diffuse through the incumbent route — the world reaches the
        // Solitary default. (Diffuse requires the R4 pathway with `mind_rate_diffuse > 0`.)
        let mut dense = WorldState::with_dims(1, 0);
        dense.gpp[0] = 0.6;
        dense.pressure[0] = 5.0; // a dense medium — but the incumbent route ignores it for Diffuse
        dense.dynamo_state = DynamoState::Off; // no electro signalling
        let dense_next = run_many(&dense, seed, 60);
        assert!(
            !dense_next.mind_type.contains(&MindType::Diffuse),
            "a dense medium alone does NOT mint Diffuse via the incumbent route (R4 owns Diffuse), \
             got {:?}",
            dense_next.mind_type
        );

        // (Hive) a dynamo-on, chemo world: chemical + electrical SIGNALLING cross the hive bar.
        let mut hive = WorldState::with_dims(1, 0);
        hive.gpp[0] = 0.6; // chemo on; chemo-signalling 0.6 + electro 0.4 = 1.0 >= 0.95 (HIVE)
        hive.pressure[0] = 0.0; // thin medium (irrelevant — the incumbent route ignores the medium)
        hive.dynamo_state = DynamoState::On; // electro signalling adds 0.4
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

    // =================================================================================================
    // M7/R4 (M7E-MIND) — the per-type mind-emergence SOFT HAZARD overlay (the new route, behind the
    // `mind_rate_*` levers + the complex-focal gate). Mirrors the M7E-COMPLEXITY discipline.
    // =================================================================================================

    use ages_numerics::epsilon_tolerance;

    /// Build a COMPLEX-FOCAL world that OPENS the R4 gate (`complexity >= isolation_criterion &&
    /// focal_lineage`) on every cell, with the three mind-rate levers set LIVE. `gpp` puts every cell
    /// above the mind floor; the caller tunes the sense profile (chemo via gpp, dynamo, medium).
    fn gated_world(n_cells: usize, rate: f64) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, 0);
        for c in 0..n_cells {
            ws.gpp[c] = 0.5; // realized complexity above the mind floor; chemo present (>=0.02)
            ws.complexity[c] = 1.0; // R2 order parameter at the top
            ws.focal_lineage[c] = true; // R3 focal daughter present
        }
        ws.isolation_criterion = 0.6; // complexity (1.0) >= criterion ⇒ the gate is OPEN
        ws.complexity_drain = 1.0e-2; // the shared drain λ (the provisional() value)
        ws.mind_rate_solitary = rate;
        ws.mind_rate_hive = rate;
        ws.mind_rate_diffuse = rate;
        ws
    }

    #[test]
    fn r4_all_three_mind_types_reachable_via_their_own_route() {
        // AC-P5-03 per-path parity: each of Solitary, Hive, Diffuse is reachable END-TO-END via the R4
        // route on a complex-focal cohort, biased by the GROUP-LEVEL drivers bounded by the sense set.
        //
        // To ISOLATE the R4 route from the pre-existing INSTANTANEOUS route we hold `gpp` BELOW the
        // instantaneous `MIND_COMPLEXITY_FLOOR` (0.2) so the instantaneous route always returns None —
        // any committed non-None mind here is therefore the R4 overlay's doing. The R4 GATE rides the R2
        // `complexity` ORDER PARAMETER (1.0, set in `gated_world`), which is DISTINCT from the gpp
        // complexity proxy the instantaneous route reads — so the gate stays wide open even at low gpp.
        // A generous rate so the thin per-type floor crosses within the horizon (the rarity floor itself
        // is asserted by the anti-tautology test below).
        let rate = 0.5;

        // (Solitary) NO bandwidth channel: gpp below the CHEMO_GRADIENT_MIN (0.02) ⇒ chemo OFF, dead
        // dynamo ⇒ no electro ⇒ bandwidth 0 ⇒ the solitary low-bandwidth bias dominates.
        let mut sol = gated_world(1, rate);
        sol.gpp[0] = 0.01; // below the chemo gate ⇒ no bandwidth; below the instantaneous mind floor
        sol.pressure[0] = 0.0; // thin medium ⇒ no connectivity
        sol.dynamo_state = DynamoState::Off; // dead dynamo ⇒ no electro addend
        let sol_next = run_many(&sol, 0x5011_7A47, 80);
        assert!(
            sol_next.mind_type.contains(&MindType::Solitary),
            "a low-bandwidth dead-dynamo lineage reaches Solitary via R4 (got {:?})",
            sol_next.mind_type
        );
        // EXCLUSIVITY: on this Solitary-biased 1-cell world the margin-select picked SOLITARY, not Hive
        // or Diffuse — proving the per-type widest-margin compare resolves to the intended route, not
        // merely that Solitary is reachable.
        assert!(
            !sol_next.mind_type.contains(&MindType::Hive)
                && !sol_next.mind_type.contains(&MindType::Diffuse),
            "the Solitary-biased cell committed ONLY Solitary (got {:?})",
            sol_next.mind_type
        );

        // (Hive) a chemo lineage with a present dynamo ⇒ high communication bandwidth ⇒ the hive source
        // gain dominates. Thin medium so the diffuse connectivity stays low relative to hive bandwidth.
        let mut hive = gated_world(1, rate);
        hive.gpp[0] = 0.15; // chemo present (>=0.02) ⇒ bandwidth; below the instantaneous mind floor
        hive.pressure[0] = 0.0; // thin medium ⇒ weak connectivity
        hive.dynamo_state = DynamoState::On; // electro addend boosts bandwidth above connectivity
        let hive_next = run_many(&hive, 0x4111_9E37, 80);
        assert!(
            hive_next.mind_type.contains(&MindType::Hive),
            "a high-bandwidth chemo+dynamo lineage reaches Hive via R4 (got {:?})",
            hive_next.mind_type
        );
        // EXCLUSIVITY: the Hive-biased cell committed ONLY Hive — the margin-select picked the
        // bandwidth-favoured route over Solitary / Diffuse.
        assert!(
            !hive_next.mind_type.contains(&MindType::Solitary)
                && !hive_next.mind_type.contains(&MindType::Diffuse),
            "the Hive-biased cell committed ONLY Hive (got {:?})",
            hive_next.mind_type
        );

        // (Diffuse) a DENSE-MEDIUM lineage ⇒ strong physical connectivity ⇒ the diffuse source gain
        // dominates (the parallel-OR connectivity route, L1795-1799). Dead dynamo proves diffuse is not
        // dynamo-gated (L1792-1794).
        let mut diff = gated_world(1, rate);
        diff.gpp[0] = 0.15; // below the instantaneous mind floor
        diff.pressure[0] = 5.0; // dense medium ⇒ strong connectivity ⇒ diffuse bias
        diff.dynamo_state = DynamoState::Off; // dead dynamo (diffuse reachable without it)
        let diff_next = run_many(&diff, 0xD1FF_0011, 80);
        assert!(
            diff_next.mind_type.contains(&MindType::Diffuse),
            "a dense-medium lineage reaches Diffuse via R4 (got {:?})",
            diff_next.mind_type
        );
        // EXCLUSIVITY: the Diffuse-biased cell committed ONLY Diffuse — the margin-select picked the
        // connectivity-favoured route over Solitary / Hive.
        assert!(
            !diff_next.mind_type.contains(&MindType::Solitary)
                && !diff_next.mind_type.contains(&MindType::Hive),
            "the Diffuse-biased cell committed ONLY Diffuse (got {:?})",
            diff_next.mind_type
        );
    }

    #[test]
    fn r4_neutral_lever_is_byte_identical_no_new_route_fires() {
        // OD-7 (D-075): at the neutral levers (`mind_rate_* == 0` — every `with_dims` world) the R4
        // overlay early-returns: the three accumulators stay 0 AND the committed mind is EXACTLY the
        // pre-existing instantaneous route's value (byte-identical to pre-M7E-MIND). We build a world
        // that WOULD open the R4 gate (complex focal cohort) but leave the rate levers at the neutral 0,
        // and assert (a) no accumulator moved off 0, and (b) the committed mind matches the engine run
        // with the R4 overlay logically absent (the instantaneous `mind_type` alone).
        let mut ws = gated_world(3, 0.0); // rate 0 ⇒ neutral
        ws.gpp[0] = 0.5;
        ws.pressure[1] = 5.0;
        ws.dynamo_state = DynamoState::On;
        let next = run_many(&ws, 0x0D70_BABE, 40);
        // (a) the new accumulators never left genesis-zero (no source at the neutral lever).
        for c in 0..3 {
            assert_eq!(
                next.mind_hazard_solitary[c].to_bits(),
                0.0f64.to_bits(),
                "solitary accumulator stays 0 at the neutral lever (cell {c})"
            );
            assert_eq!(next.mind_hazard_hive[c].to_bits(), 0.0f64.to_bits());
            assert_eq!(next.mind_hazard_diffuse[c].to_bits(), 0.0f64.to_bits());
        }
        // (b) the committed mind equals the pre-existing instantaneous route alone (the R4 overlay is a
        // no-op at rate 0). We recompute the instantaneous route per cell and compare.
        let elapsed = 40.0; // macro_tick 40 × dt 1.0 at the last firing
        for c in 0..3 {
            let complexity = next.gpp[c];
            let modalities = next.sense_modalities[c];
            let draw = draw_unit(SensesMindsEngine::cell_addr(
                &sub_ctx(0x0D70_BABE, 40, 1.0),
                c as u32,
                TAG_MIND_EMERGENCE,
            ));
            let instant = mind_type(
                complexity,
                elapsed,
                draw,
                modalities,
                next.pressure[c],
                true,
            );
            assert_eq!(
                next.mind_type[c], instant,
                "neutral-lever mind equals the instantaneous route alone (cell {c})"
            );
        }

        // (c) LOAD-BEARING witness: the early-return is only meaningful if the SAME gated cohort, with the
        // rate lever LIVE, would actually fire an R4 mind the instantaneous route alone leaves None. We
        // hold gpp BELOW the instantaneous floor (instantaneous ⇒ None) on an open R4 gate and assert that
        // a rate-LIVE run DOES commit a non-None mind — so the neutral run's all-None / accumulators-at-0
        // result above is the early-return SUPPRESSING an otherwise-firing route, not a vacuous no-op. If
        // the neutral early-return were deleted, the accumulators below would fill at the LIVE rate; this
        // witness pins that the route is live and the neutral guard is what makes rate 0 inert.
        let mut live = gated_world(1, 0.5); // rate LIVE, gate open
        live.gpp[0] = 0.15; // < the instantaneous mind floor ⇒ instantaneous route returns None
        live.pressure[0] = 5.0; // dense medium ⇒ R4 diffuse connectivity drives a fire
        live.dynamo_state = DynamoState::On;
        let live_next = run_many(&live, 0x0D70_BABE, 40);
        assert!(
            live_next.mind_type[0] != MindType::None
                && live_next.mind_hazard_diffuse[0] > 0.0,
            "with the rate lever LIVE the R4 route DOES fire (mind {:?}, diffuse accum {}) — so the \
             rate-0 inertness above is the early-return at work, not a vacuous test",
            live_next.mind_type[0],
            live_next.mind_hazard_diffuse[0]
        );
    }

    #[test]
    fn r4_mind_hazard_is_sub_step_refinement_invariant() {
        // AC-MR-00: the per-type mind hazard is integrated by the SAME closed-form `accumulate`, so a
        // FIXED source (rate · gain · gate) over a span is sub-step-refinement invariant — integrating a
        // span at 1× vs 4× vs 16× sub-steps agrees to ε_tol. This is the property a memoryless per-step
        // Bernoulli (`rate > draw`) LACKS (n_sub firing chances ⇒ incidence scales with n_sub).
        let rate = 0.5;
        let gain = 0.7;
        let gate = 1.0;
        let drain = 0.07;
        let span = 1.0_f64;
        let one = mind_hazard_step(0.0, rate, gain, gate, drain, span);
        for &n_sub in &[1u32, 4u32, 16u32] {
            let mut acc = 0.0_f64;
            let sub_dt = span / f64::from(n_sub);
            for _ in 0..n_sub {
                acc = mind_hazard_step(acc, rate, gain, gate, drain, sub_dt);
            }
            let arms = [one.abs().max(acc.abs())];
            let tol = epsilon_tolerance(&arms, 2).max(1e-12);
            assert!(
                (one - acc).abs() <= tol,
                "mind hazard 1x vs {n_sub}x sub-steps agree to ε_tol: {one} vs {acc} (tol {tol})"
            );
        }
    }

    #[test]
    fn r4_mind_hazard_has_a_finite_sub_linear_ceiling() {
        // REQUIREMENTS L1381-1385 (symmetric with the complexity/focal hazards): the mind hazard is a
        // LEAKY integral with a SUB-LINEAR FINITE ceiling `r̄/λ = rate·gain·gate/drain` — a complex-focal
        // cohort sitting at the gate does NOT drift to certainty by waiting.
        let rate = 0.3;
        let gain = 1.0;
        let gate = 1.0;
        let drain = 0.5;
        let mut acc = 0.0_f64;
        for _ in 0..1000 {
            acc = mind_hazard_step(acc, rate, gain, gate, drain, 1.0);
        }
        let ceiling = rate * gain * gate / drain; // 0.6
        assert!(
            acc <= ceiling + 1e-9 && acc > 0.5 * ceiling,
            "mind hazard converges to its finite sub-linear ceiling {ceiling}: {acc}"
        );
    }

    #[test]
    fn r4_off_the_complex_focal_gate_the_hazard_only_drains() {
        // The gate is the firing precondition: off a complex-focal cohort (no focal lineage, or
        // complexity below the isolation criterion) the source is 0 ⇒ the accumulator only drains ⇒ no
        // R4 transition. A NON-focal world with rich complexity + the levers LIVE stays mind-`None` via
        // the new route (the instantaneous route is separately tunable; here gpp 0.5 + dead dynamo +
        // thin medium keeps even the instantaneous route from a guaranteed fire, but the ASSERTION is on
        // the new accumulators staying 0).
        let mut ws = gated_world(2, 0.5);
        for c in 0..2 {
            ws.focal_lineage[c] = false; // NOT a focal cohort ⇒ the R4 gate is SHUT
        }
        let next = run_many(&ws, 0x6A7E_5407, 60);
        for c in 0..2 {
            assert_eq!(
                next.mind_hazard_solitary[c].to_bits(),
                0.0f64.to_bits(),
                "off the gate the solitary accumulator never fills (cell {c})"
            );
            assert_eq!(next.mind_hazard_hive[c].to_bits(), 0.0f64.to_bits());
            assert_eq!(next.mind_hazard_diffuse[c].to_bits(), 0.0f64.to_bits());
        }
    }

    #[test]
    fn r4_rarity_floor_holds_at_the_loose_gate_end_anti_tautology() {
        // L1722-1726 ANTI-TAUTOLOGY: the per-type RATE is the binding scarcity, NOT the gate being easy.
        // With the gate at its LOOSE end (every cell a complex focal cohort — the gate is maximally OPEN)
        // but the rate at the PRODUCTION floor (1e-6), only a THIN fraction of cells cross within a long
        // run — a mind is the EXCEPTION (L1713). We sweep many cells/seeds and assert the crossed
        // fraction is small (well below half) even though the gate is wide open everywhere.
        let production_rate = 1.0e-6;
        let n_cells = 64usize;
        let mut crossed = 0usize;
        let mut total = 0usize;
        for seed in 0..16u64 {
            let mut ws = gated_world(n_cells, production_rate);
            // ISOLATE the R4 route: hold gpp BELOW the instantaneous `MIND_COMPLEXITY_FLOOR` so the
            // pre-existing instantaneous route returns None — any crossing here is the R4 overlay. The R4
            // gate still rides the R2 `complexity` order parameter (1.0), so it stays maximally OPEN.
            for c in 0..n_cells {
                ws.gpp[c] = 0.15; // < the instantaneous mind floor; chemo on (>=0.02) ⇒ bandwidth present
                ws.pressure[c] = (c % 8) as f64; // a spread of densities (all three routes represented)
                ws.dynamo_state = DynamoState::On;
            }
            let next = run_many(&ws, 0xA571_0000 ^ seed, 200);
            for c in 0..n_cells {
                total += 1;
                if next.mind_type[c] != MindType::None {
                    crossed += 1;
                }
            }
        }
        let fraction = crossed as f64 / total as f64;
        assert!(
            fraction < 0.25,
            "at the production rate floor a mind stays the EXCEPTION even with the gate wide open \
             (crossed {crossed}/{total} = {fraction})"
        );
    }

    #[test]
    fn r4_sense_set_bias_solitary_vs_collective_dead_dynamo_not_starved() {
        // L1783-1804 / L1792-1794: the sense set biases WHICH type fills fastest WITHOUT starving any.
        // (a) A touch/thermo-only, dead-dynamo, NO-bandwidth profile biases SOLITARY (the low-bandwidth
        //     addend lifts the solitary gain ABOVE hive/diffuse).
        let sparse = mind_source_gains(
            0.3,
            0.0,
            SenseModalitySet(1 << BIT_TOUCH | 1 << BIT_THERMO),
            false,
        );
        assert!(
            sparse[0] > sparse[1] && sparse[0] > sparse[2],
            "a touch/thermo-only dead-dynamo profile biases Solitary (gains {sparse:?})"
        );
        // (b) CHEMORECEPTION alone on a DEAD dynamo still carries Hive/Diffuse — the chemo channel is NOT
        //     starved by the absent dynamo (the electro addend is a bonus, never a gate, L1792-1794).
        let chemo_dead = mind_source_gains(0.6, 0.0, SenseModalitySet(1 << BIT_CHEMO), false);
        assert!(
            chemo_dead[1] > MIND_SOURCE_BASE,
            "chemo alone (dead dynamo) carries a non-floor HIVE bandwidth (gains {chemo_dead:?})"
        );
        assert!(
            chemo_dead[2] > MIND_SOURCE_BASE,
            "chemo alone (dead dynamo) carries a non-floor DIFFUSE connectivity (gains {chemo_dead:?})"
        );
        // And the chemo collective gains EXCEED the solitary gain (bandwidth present ⇒ no solitary bias).
        assert!(
            chemo_dead[1] > chemo_dead[0] || chemo_dead[2] > chemo_dead[0],
            "chemo present ⇒ a collective gain exceeds solitary (gains {chemo_dead:?})"
        );
        // (c) The ELECTROCHEMICAL leg of the Diffuse parallel-OR ON ITS OWN: NO chemo (so the
        //     chemo-syncytial leg is 0), dynamo ON + a PRESENT but THIN medium (so the physical leg is
        //     below the electrochemical addend) ⇒ the electrochemical leg (dynamo + medium) is the
        //     strongest connectivity route and lifts Diffuse strictly above the floor on its own
        //     (L1795-1799, the third OR leg — distinct from the physical + chemo-syncytial legs the other
        //     tests exercise). The medium 0.1 < MIND_ELECTRO_ADDEND (0.4) ⇒ electrochemical, not physical.
        let electro_only = mind_source_gains(0.3, 0.1, SenseModalitySet(0), true);
        assert!(
            electro_only[2] > MIND_SOURCE_BASE,
            "the electrochemical leg (dynamo + medium, no chemo) lifts DIFFUSE on its own \
             (gains {electro_only:?})"
        );
    }

    #[test]
    fn r4_determinism_same_seed_identical_mind_vector() {
        // NF-1: same world + seed ⇒ byte-identical committed mind_type vector AND the three R4
        // accumulators, across the whole R4 route (the per-type draws are seed-addressed by ctx +
        // engine_id + per-cell coordinate + the per-type purpose tag).
        let mut ws = gated_world(6, 0.3);
        for c in 0..6 {
            ws.pressure[c] = (c as f64) * 0.8;
            ws.dynamo_state = DynamoState::On;
        }
        let a = run_many(&ws, 0xDE7E_4311, 50);
        let b = run_many(&ws, 0xDE7E_4311, 50);
        assert_eq!(
            a.mind_type, b.mind_type,
            "mind_type vector is deterministic"
        );
        for c in 0..6 {
            assert_eq!(
                a.mind_hazard_solitary[c].to_bits(),
                b.mind_hazard_solitary[c].to_bits()
            );
            assert_eq!(
                a.mind_hazard_hive[c].to_bits(),
                b.mind_hazard_hive[c].to_bits()
            );
            assert_eq!(
                a.mind_hazard_diffuse[c].to_bits(),
                b.mind_hazard_diffuse[c].to_bits()
            );
        }
    }

    #[test]
    fn r4_persistence_an_emerged_mind_does_not_regress() {
        // AC #1: a cell whose PREV mind is already non-None KEEPS its mind under the R4 route (no
        // overwrite/regression) — this also defends against the L55 transient-None the instantaneous
        // route can blank to for a tick. Seed a Hive mind on prev, then advance one R4-active step with a
        // sense profile that the instantaneous route alone would NOT classify Hive: the committed mind
        // stays Hive (carried by R4 persistence), not blanked/regressed.
        let mut ws = gated_world(1, 0.5);
        ws.gpp[0] = 0.05; // BELOW the mind floor ⇒ the instantaneous route returns None this tick
        ws.mind_type[0] = MindType::Hive; // an already-emerged mind on prev
        let next = advance_once(&ws, 0x9EE9_9EE9);
        assert_eq!(
            next.mind_type[0],
            MindType::Hive,
            "an emerged mind persists under R4 (does not regress to None)"
        );
    }

    #[test]
    fn r4_does_not_override_same_tick_instantaneous_classification() {
        // D-078 FILL-ONLY PRECEDENCE: R4 only fills the `None` the incumbent left this tick — it NEVER
        // overrides a SAME-TICK classification. We unit-test `apply_mind_hazard` directly: with the R4
        // gate WIDE OPEN (complex focal cohort) and the rate levers LIVE and a sense profile whose R4
        // source gains would otherwise drive a DIFFERENT type, force the incoming `prior` to a fixed
        // incumbent type and assert the output equals `prior` UNCHANGED for every prior — proving R4
        // cannot swap the incumbent's X for an R4 type Y.
        let ctx = sub_ctx(0x0DD0_0DD0, 7, 1.0);
        // A complex-focal, dense-medium, dynamo-on, chemo profile: every R4 driver (bandwidth +
        // connectivity) is strong, so absent the precedence guard R4 WOULD fire Hive/Diffuse on a None
        // prior. We assert that even so it never displaces a non-None incumbent.
        for incumbent in [MindType::Solitary, MindType::Hive, MindType::Diffuse] {
            let prev = gated_world(1, 0.9); // gate open (complexity 1.0 >= criterion), rates live
            let mut next = prev.clone();
            let modalities = SenseModalitySet(1 << BIT_CHEMO);
            let out = apply_mind_hazard(
                &ctx, &prev, &mut next, 0, 0,          // cell, coord
                0.6,        // complexity (chemo-backed, rich)
                5.0,        // dense medium ⇒ strong diffuse connectivity
                modalities, // chemo present ⇒ strong hive bandwidth
                true,       // dynamo on ⇒ electro addend
                incumbent,  // the incumbent's SAME-TICK classification
                1.0,        // dt
            );
            assert_eq!(
                out, incumbent,
                "R4 returns the incumbent's same-tick type unchanged (never overrides {incumbent:?})"
            );
        }
    }
}
