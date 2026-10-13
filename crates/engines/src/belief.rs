//! Engine 8 (conceptual) / REGISTER `const ID = 9` — the **Belief** engine (Fast tier), M5/P3,
//! BACKLOG `P3-BELIEF`, M5-PLAN §2, DECISIONS D-039. It derives the per-(cell, civ) social-layer
//! BELIEF descriptors — the worldview prior + entertainment floor, religion, dogmatism, and cultural
//! distance — and the belief→behavior DISPOSITION, as BOUNDED, DETERMINISTIC, coordinate-addressed
//! functions of the COMMITTED `prev` minds descriptors + the published worldview-relevant
//! `next.knowledge` nodes + the `prev` belief SoA.
//!
//! # REGISTER `const ID = 9`, RATE = Fast
//!
//! Register slots 1..=8 are taken (1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface,
//! 6 Life, 7 Senses/Minds, 8 Science — D-020 / D-033). The CONCEPTUAL P3 engine 8 ("Belief") takes the
//! next unused register slot `9` (the +1 conceptual→register offset the dual-tier Geology introduced,
//! D-033 — every post-Geology engine is offset by one). [`EngineSet::register`] enforces ID uniqueness
//! and the `1..=12` range. Fast tier (per fine sub-step, after the Intermediate engines), reading the
//! current sub-step's committed social/minds state.
//!
//! # Touches NO conserved stock (pure NON-conserved belief SoA writes + a propose-flux DRIVER)
//!
//! Per the FROZEN P3 arm-ownership map (L45, `WorldState` doc / M5-PLAN §2), **Belief moves NO
//! conserved quantity** — it never calls `arms.transfer_*`, so conservation is TRIVIALLY preserved
//! (`conserved_arm_magnitudes()` stays byte-identical). It WRITES ONLY the disjoint NON-conserved
//! per-(cell, civ) belief descriptor SoA ([`WorldState::belief`]): the worldview vector / dogmatism /
//! cultural-distance / religion.
//!
//! # The pronatal / ascetic disposition is a BOUNDED, NON-LAMARCKIAN driver (EX-ANTH standard)
//!
//! The belief→behavior disposition modulates a BIRTH INFLOW within bounds. It is reported as a
//! `propose_fluxes` DECLARATION — a BOUNDED additive birth-inflow rate on the [`Invariant::Population`]
//! live-cohort arm (the same arm + additive flux shape Life's birth recruitment rides). It is
//! **explicitly NOT Lamarckian**: it NEVER writes the heritable trait distribution and NEVER makes an
//! off-book Population write. The disposition only nudges a birth INFLOW within `[−MAX, +MAX]`; it does
//! not alter heritable traits, and the actual conserved move stays Life's (Life owns the Population
//! recruitment). A pronatal (low cultural-distance, high religiosity) civ proposes a small POSITIVE
//! inflow; an ascetic (high cultural-distance / high dogmatism) civ a small NEGATIVE one. Bounded so the
//! scheduler's admissibility (positivity / rΔt) can absorb it like any flux.
//!
//! # Provisional social physics (D-028) + no transcendental (NF-1)
//!
//! Every derivation is a module-scope provisional `const` (D-028) over RATIONAL maps / closed-enum
//! `match`es only (NO `exp`/`ln`/`powf`/`sin`/`mul_add` — determinism). The committed state carries no
//! explicit "religiosity" field, so Belief reads DEFENSIBLE PROXIES from the descriptors that DO exist:
//! the dominant `mind_type` (group cognition style) + the published-knowledge count (a worldview-shaping
//! corpus) + the prev belief descriptor (hysteresis). PROVISIONAL (D-006); the goal is REACHABILITY of
//! the descriptor states + a bounded blend, not a calibrated rate.
//!
//! # Time-addressed draws (D-014, AC-P0-04 / NF-1)
//!
//! The one per-(cell, civ) draw (the worldview / religion emergence hazard) is a pure function of a
//! [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT, FROZEN `purpose_tag`, so adding /
//! removing / reordering it perturbs no other engine's / cell's / civ's draw. The other derivations are
//! PURE THRESHOLD functions of committed state, so they are byte-identical run-to-run.
// domain jargon (SoA, NF-*, AC-*, D-0*, rΔt) reads better unbackticked
#![allow(clippy::doc_markdown)]
// The crate-root `pub use belief::{belief_engine_set, BeliefEngine};` export is added LATER by the
// The crate-root `pub use belief::{belief_engine_set, BeliefEngine};` re-export is now wired in `lib.rs`
// (the deferred orchestrator-serialized step after Wave 2), so the engine API is LIVE — the temporary
// module-scope `#![allow(dead_code)]` export seam has been removed. The reserved FROZEN `purpose_tag`
// consts keep their own per-const `#[allow(dead_code)]` (no draw uses them yet).

use ages_conserve::Flux;
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    ArmId, BeliefDescriptor, BeliefIntensity, ConfirmationState, DriverBand, Event,
    InheritanceDescriptor, Invariant, MindType, MythTag, Node, StepError, WorldState,
    BELIEF_DESCRIPTOR_WIDTH, DOGMATISM_ACCUMULATOR_MAX, NO_CIV_PARENT, STANDING_RELATIONS_NEUTRAL,
};

/// The engine number (`1..=12`). Belief's REGISTER `const ID = 9` (conceptual engine 8 → register 9,
/// the +1 conceptual→register offset, D-033; register slots 1..=8 are Star/Interior/Climate/Geology-
/// deep/Geology-surface/Life/Senses-Minds/Science). [`EngineSet::register`] enforces ID uniqueness.
/// SINGLE SOURCE OF TRUTH: used BOTH as `const ID` AND as the `DrawAddr.engine_id` (a divergence is a
/// determinism footgun — D-033).
const BELIEF_REGISTER_ID: u8 = 9;

/// The Population live-cohort arm slot the disposition birth-inflow flux rides (index 0 — the SAME
/// `LIVE_SLOT` Life recruits SEED → LIVE births into; the disposition only NUDGES this inflow, never
/// moves quantity itself).
const LIVE_SLOT: u32 = 0;

// --- Frozen `purpose_tag` consts (AC-P0-04 / NF-1). Belief owns these; they are non-overlapping WITHIN
//     this engine (each engine addresses by its own `engine_id`, so the tags only need to be distinct
//     within Belief). The enum→u16 mapping is FROZEN: the explicit values are pinned forever (a
//     draw-schema bump, not a silent reorder, is the only way to change them). ---

/// `purpose_tag` for the worldview / religion emergence draw (the per-(cell, civ) seed-addressed
/// coordinate the soft emergence hazard is compared against).
const TAG_WORLDVIEW: u16 = 0;
/// `purpose_tag` for the dogmatism draw (reserved coordinate for the dogmatism hysteresis; kept
/// distinct so a future dogmatism draw perturbs no other tag — currently the dogmatism map is a pure
/// threshold, but the coordinate is FROZEN for forward-compatibility).
#[allow(dead_code)] // reserved FROZEN coordinate (no draw uses it yet); survives lifting the module allow at P3-INTEGRATION
const TAG_DOGMA: u16 = 1;
/// `purpose_tag` for the disposition draw (reserved coordinate; the disposition is a deterministic
/// bounded map today, but the coordinate is FROZEN so a future stochastic disposition stays independent).
#[allow(dead_code)] // reserved FROZEN coordinate (no draw uses it yet); survives lifting the module allow at P3-INTEGRATION
const TAG_DISPOSITION: u16 = 2;

// =====================================================================================================
// Provisional module-scope social-physics consts (D-028). DIRECTIONALLY sensible, NOT P5-calibrated
// (D-006). All maps are RATIONAL / closed-enum (no transcendental); all writes are bounded.
// =====================================================================================================

/// The maximum a single worldview-component LEVEL byte may change per step (the bounded blend cap —
/// the worldview blends toward its target a bounded fraction per step, never jumps). PROVISIONAL.
const MAX_WORLDVIEW_STEP: u8 = 1;
/// The maximum byte LEVEL a worldview component can reach (the basis is coarse qualitative buckets, not
/// a continuous coefficient — anti-omniscience). The level saturates here. PROVISIONAL.
const WORLDVIEW_LEVEL_MAX: u8 = 4;

/// The base worldview floor an INHERITED myth raises component 0 to (the durable myth-raised floor the
/// successor worldview SETTLES at — D-042). A (cell, civ) carrying inherited myth/unease blends TOWARD
/// (and then PERSISTS at) this floor instead of decaying to the plain entertainment floor. A coarse
/// LEVEL bucket (NOT a coefficient — anti-omniscience), bounded by [`WORLDVIEW_LEVEL_MAX`]. The exact
/// floor rises one further notch per myth/unease rank above the first (see [`inherited_myth_floor`]).
/// PROVISIONAL (D-028).
const MYTH_FLOOR_BASE: u8 = 2;

/// Published-knowledge count (confirmed worldview-relevant nodes) above which the civilization sustains
/// a RELIGION (a worldview corpus broad enough to crystallize an organized belief system). PROVISIONAL.
const RELIGION_KNOWLEDGE_THRESHOLD: usize = 2;
/// The provisional religion id a crystallized belief system takes (a content-key-adjacent integer over
/// the versioned religion basis; `0` = secular / none). PROVISIONAL placeholder id.
const RELIGION_ID_ORGANIZED: u16 = 1;

/// The worldview-emergence hazard SCALE (multiplied by a cognition-style factor + a published-knowledge
/// factor, then compared to the draw). A richer worldview corpus + a more abstract cognition style make
/// a distinct worldview MORE LIKELY to emerge. Bounded [0, 1] before the compare. PROVISIONAL.
const WORLDVIEW_HAZARD_SCALE: f64 = 0.5;

// --- Disposition birth-inflow bounds. The disposition is a BOUNDED additive birth-inflow RATE on the
//     Population live arm — a DRIVER (propose_fluxes), NEVER a heritable-trait / off-book write. The
//     bound keeps it absorbable by the scheduler's admissibility (positivity / rΔt). PROVISIONAL. ---
/// The maximum |disposition birth-inflow rate| (per unit time) on the Population live arm. A pronatal
/// civ proposes up to `+DISPOSITION_INFLOW_MAX`; an ascetic civ down to `−DISPOSITION_INFLOW_MAX`.
/// Small + bounded so it nudges, never dominates, the recruitment Life owns. PROVISIONAL.
const DISPOSITION_INFLOW_MAX: f64 = 0.05;

// --- Dynamic dogmatism leaky-accumulator bounds (F-M5-7). The dogmatism ACCUMULATOR (the sibling
//     `dogmatism_accumulator` SoA, 0..=DOGMATISM_ACCUMULATOR_MAX) is a bounded leaky accumulator: it
//     RISES under sustained pressure (prolonged stability / isolation / repeated threat / past-success-
//     SATURATING) and FALLS under discrediting shocks + a BOUNDED complacency relief. Every per-step
//     change is rate-bounded (the `cap_worldview`-style bounded blend discipline) so dogmatism never
//     jumps. The LEVEL byte (`BeliefDescriptor::dogmatism`) is DERIVED from the accumulator. ---

/// The maximum the dogmatism accumulator may change per step (the rate bound — the `cap_worldview`
/// bounded-blend discipline applied to dogmatism: it accumulates over many steps, never jumps).
/// PROVISIONAL (D-028).
const DOGMATISM_STEP_MAX: u8 = 2;

/// The maximum **complacency relief** (the leak that fires when no acute discrediting shock is present)
/// per step. STRICTLY LESS than [`SUSTAINED_RISE_MIN`] so it CANNOT overpower a sustained-threat /
/// past-success rise — this is the NON-ATTRACTOR mechanism: under sustained pressure the net change is
/// `>= (rise - relief) > 0`, so the long-lived stable belief-flexible trajectory is NOT an attractor
/// (dogmatism does not relax back to flexible under sustained pressure). PROVISIONAL (D-028).
const COMPLACENCY_RELIEF_MAX: u8 = 1;

/// The MINIMUM rise a single sustained driver (repeated threat OR past-success) contributes per step.
/// STRICTLY GREATER than [`COMPLACENCY_RELIEF_MAX`] (the non-attractor invariant — asserted in a test).
/// PROVISIONAL (D-028).
const SUSTAINED_RISE_MIN: u8 = 2;

/// The dogmatism drop a **discrediting shock** (a fresh distinct-worldview emergence — the established
/// dogma is openly displaced) inflicts per step. This is a LARGER fall than the bounded complacency
/// relief (a shock CAN reduce dogmatism; mere complacency cannot overpower a sustained rise). Bounded by
/// [`DOGMATISM_STEP_MAX`] when applied. PROVISIONAL (D-028).
const DISCREDIT_SHOCK_DROP: u8 = 2;

/// Engine 8 (conceptual) / register-id 9 — the Belief engine (D-039). ZERO-SIZED: all run coordinates
/// arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`BeliefEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`belief_engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BeliefEngine;

impl BeliefEngine {
    /// Build the Belief engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-(cell, civ) [`DrawAddr`] for purpose `tag` (a distinct coordinate per
    /// (cell, civ, purpose) triple — AC-P0-04). Addressing by `(cell, civ, tag)` makes each draw
    /// independent (changing one's draw perturbs no other).
    fn cell_civ_addr(ctx: &StepCtx, cell: u32, civ: u16, tag: u16) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: cell,
            civ_index: civ,
            purpose_tag: tag,
        }
    }
}

/// D-136 breakaway fill: a child civ whose committed belief column is still unset at `cell` takes its
/// parent's committed descriptor, dogmatism accumulator and disposition there (once — the copy is no
/// longer `EMPTY` next firing). Returns `true` when it copied, so the caller skips its own update.
fn inherit_from_parent(
    prev: &WorldState,
    next: &mut WorldState,
    cell: usize,
    civ: usize,
    n_civ: usize,
    own: &BeliefDescriptor,
) -> bool {
    let Some(parent) = prev
        .civ_parent
        .get(civ)
        .copied()
        .filter(|&p| p != NO_CIV_PARENT)
        .map(usize::from)
        .filter(|&p| p < n_civ && p != civ)
    else {
        return false;
    };
    let (idx, src) = (cell * n_civ + civ, cell * n_civ + parent);
    let Some(desc) = prev.belief.get(src).copied() else {
        return false;
    };
    if *own != BeliefDescriptor::EMPTY || desc == BeliefDescriptor::EMPTY {
        return false;
    }
    let acc = prev.dogmatism_accumulator.get(src).copied().unwrap_or(0);
    let disposition = prev
        .belief_disposition
        .get(src)
        .copied()
        .unwrap_or(DriverBand::None);
    if let Some(slot) = next.belief.get_mut(idx) {
        *slot = desc;
    }
    if let Some(slot) = next.dogmatism_accumulator.get_mut(idx) {
        *slot = acc;
    }
    if let Some(slot) = next.belief_disposition.get_mut(idx) {
        *slot = disposition;
    }
    true
}

impl Engine for BeliefEngine {
    /// Register-id `9` (D-033): conceptual engine 8 → register slot 9 (register slots 1..=8 are taken).
    /// [`EngineSet::register`] enforces ID uniqueness.
    const ID: u8 = BELIEF_REGISTER_ID;
    /// Fast tier: Belief fires PER fine sub-step, AFTER the Intermediate engines, reading the current
    /// sub-step's committed social/minds state (D-039). It writes only NON-conserved descriptors and
    /// moves no quantity, so it is order-robust regardless of `n_sub`.
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (D-039): for each (cell, civ) in CANONICAL (cell-major, civ-minor)
    /// order, derive the belief descriptors as BOUNDED, DETERMINISTIC functions of committed state and
    /// write them into the disjoint per-(cell, civ) [`WorldState::belief`] SoA.
    ///
    /// 1. **Worldview prior + entertainment floor** — a target worldview vector from the cognition style
    ///    and the published-knowledge corpus, blended from the PREV worldview in CANONICAL cell order,
    ///    bounded to a max of [`MAX_WORLDVIEW_STEP`] per component per step (never a jump). An
    ///    entertainment FLOOR keeps the base worldview level so a cognizing civ never blanks to all-zero.
    /// 2. **Religion** — an organized belief id once the published worldview-relevant corpus is broad
    ///    enough ([`RELIGION_KNOWLEDGE_THRESHOLD`]); else secular (`0`).
    /// 3. **Dogmatism** — a closed [`BeliefIntensity`] band rising with a narrow/insular cognition +
    ///    a crystallized religion (a `match`, never a coefficient).
    /// 4. **Cultural distance** — a closed [`BeliefIntensity`] band: how far this (cell, civ)'s worldview
    ///    sits from the genesis prior (drives the disposition + cultural friction).
    ///
    /// The pronatal/ascetic DISPOSITION is NOT written here — it is a `propose_fluxes` DRIVER (a bounded
    /// birth-inflow rate, NON-Lamarckian — see [`BeliefEngine::propose_fluxes`]).
    ///
    /// # Totality (NF-7)
    ///
    /// A 0-civ (or 0-cell) world has an EMPTY per-(cell, civ) belief SoA, so the loop writes nothing,
    /// moves no quantity, and returns `Ok(())`. Every per-(cell, civ) read is a total `.get(..)`; every
    /// map is rational / closed-enum + bounded (no transcendental, no NaN escape — NF-1 / NF-7).
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        _arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        let n_cells = next.n_cells;
        let n_civ = next.n_civ;
        // A no-civ (or no-cell) world: the per-(cell, civ) belief SoA is EMPTY ⇒ a total no-op (NF-7).
        if n_civ == 0 || n_cells == 0 {
            return Ok(());
        }

        // Canonical (cell-major, civ-minor) order — the SAME `cell * n_civ + civ` keying as `knowledge`
        // (L45). Deterministic, no HashMap iteration (NF-1).
        for cell in 0..n_cells {
            let cell_coord = u32::try_from(cell).unwrap_or(u32::MAX);

            // Per-cell minds descriptors (engine 6 is PER-CELL, not per-(cell, civ)). Total reads.
            let mind = prev.mind_type.get(cell).copied().unwrap_or(MindType::None);

            // The PREV per-capita surplus PROXY for this cell (the self-damping signal for the
            // disposition write — F-M5-1: the disposition self-damps on per-capita surplus, so a
            // well-fed people's pronatal creed nudges births LESS). The cell's carrying-capacity /
            // reproduction source is `prev.gpp[cell]` (the GPP driver — D-020); the standing
            // population is the summed `prev.lineage_population[cell]` slots. A coarse band over
            // their ratio (rational only — NF-1; total — NF-7). Both are committed `prev` reads.
            let surplus = per_capita_surplus_band(prev, cell);

            for civ in 0..n_civ {
                let civ_coord = u16::try_from(civ).unwrap_or(u16::MAX);
                let idx = cell * n_civ + civ;

                // The PREV belief descriptor (hysteresis source for the bounded blend). Total read.
                let prev_desc = prev
                    .belief
                    .get(idx)
                    .copied()
                    .unwrap_or(BeliefDescriptor::EMPTY);

                if inherit_from_parent(prev, next, cell, civ, n_civ, &prev_desc) {
                    continue;
                }

                // The PREV inheritance descriptor (the DURABLE myth/unease carrier Knowledge deposited at
                // the last collapse boundary — D-042). Belief (id 9) fires BEFORE Knowledge (id 12), so
                // it reads `prev.inheritance` (the established deterministic prev-read lag). For a
                // (cell, civ) carrying inherited myth/unease this RAISES the worldview target floor so the
                // successor worldview SETTLES at the myth-raised floor and PERSISTS (instead of eroding
                // back to the plain entertainment floor). An EMPTY inheritance ⇒ the plain floor. Total.
                let inheritance = prev
                    .inheritance
                    .get(idx)
                    .copied()
                    .unwrap_or(InheritanceDescriptor::EMPTY);

                // The published worldview-relevant knowledge corpus: confirmed live nodes in THIS
                // (cell, civ)'s knowledge arena (a worldview-shaping corpus). Total read of `next`'s
                // arena (Science wrote it earlier this sub-step / committed last; either way committed).
                let corpus = confirmed_node_count(next, idx);

                // --- The worldview-emergence hazard vs the per-(cell, civ) seed-addressed draw. ---
                let draw = draw_unit(Self::cell_civ_addr(
                    ctx,
                    cell_coord,
                    civ_coord,
                    TAG_WORLDVIEW,
                ));
                let emerged = worldview_emerged(mind, corpus, draw);

                // --- 1. Worldview prior + entertainment floor (+ the DURABLE inherited-myth floor),
                //        blended in CANONICAL cell order. ---
                let target = worldview_target(mind, corpus, emerged, &inheritance);
                let blended = blend_worldview(&prev_desc.worldview, &target);
                // CULTURAL DIFFUSION (M5-CULTURE): ideas spread between civilizations in contact. A civ's
                // worldview drifts one bounded step toward the worldview of the civ it holds the WARMEST
                // standing relations with (a trading partner / ally) — allied cultures slowly CONVERGE
                // into a bloc over the ages. Gated on a genuinely warm ally (relation above neutral) and a
                // multi-civ world; a 0/1-civ world (and the neutral anchor) diffuses nothing ⇒
                // byte-identical (OD-7). A bounded NON-conserved descriptor blend (touches no arm).
                let worldview = diffuse_culture(blended, prev, cell, civ, n_civ);

                // --- 2. Religion. ---
                let religion = religion_id(corpus, emerged);

                // --- 4. Cultural distance (from the genesis prior). ---
                let cultural_distance = cultural_distance_band(&worldview);

                // --- 3. DYNAMIC dogmatism (F-M5-7): a bounded leaky-accumulator over the sibling
                //        `dogmatism_accumulator` SoA. It RISES under sustained pressure (prolonged
                //        stability / isolation / repeated threat via inherited myth / past-success-
                //        SATURATING via a crystallized religion) and FALLS under discrediting shocks +
                //        a BOUNDED complacency relief that CANNOT overpower a sustained rise. Reads the
                //        PREV accumulator (hysteresis) + committed proxies; rate-bounded per step. The
                //        LEVEL band is DERIVED from the new accumulator. ---
                let prev_acc = prev.dogmatism_accumulator.get(idx).copied().unwrap_or(0);
                // A discrediting shock = a fresh distinct-worldview emergence that DISPLACES the
                // established creed (prev was non-secular / culturally settled, now a NEW worldview
                // crystallizes). Proxy: a worldview emerged THIS step while the PREV (cell, civ) already
                // carried a dogmatism accumulation (an established dogma to discredit).
                let discrediting_shock = emerged && prev_desc.religion == 0 && prev_acc > 0;
                let acc = advance_dogmatism(
                    prev_acc,
                    mind,
                    religion,
                    cultural_distance,
                    corpus,
                    &inheritance,
                    surplus,
                    discrediting_shock,
                );
                let dogmatism = dogmatism_level(acc);

                if let Some(slot) = next.dogmatism_accumulator.get_mut(idx) {
                    *slot = acc;
                }

                if let Some(slot) = next.belief.get_mut(idx) {
                    *slot = BeliefDescriptor {
                        worldview,
                        dogmatism,
                        cultural_distance,
                        religion,
                    };
                }

                // --- F-M5-1 WRITER half: WRITE the bounded NON-Lamarckian birth-inflow DISPOSITION
                //     into the `belief_disposition` DRIVER field (a bounded non-conserved DriverBand
                //     band Life will CONSUME in P3D-LIFE-DEMOGRAPHY-AMEND to modulate births WITHIN the
                //     band — the realized conserved SEED→LIVE birth move stays Life's, single-writer).
                //     This is NOT a heritable-trait write (non-Lamarckian); it self-damps on the PREV
                //     per-capita surplus (a well-fed people pushes births LESS). The existing
                //     `propose_fluxes` admissibility declaration is KEPT (needed for dt-sizing). ---
                if let Some(slot) = next.belief_disposition.get_mut(idx) {
                    *slot = disposition_band(dogmatism, cultural_distance, religion, surplus);
                }

                // A worldview / religion emergence is a `Beat` (M5-PLAN §2; reuse the frozen variant,
                // L45). Emit ONLY on the EMERGENCE transition (prev secular → now a religion) so the
                // beat marks the crossing, not every quiescent step.
                if religion != 0 && prev_desc.religion == 0 {
                    evs.push(Event::Beat(ages_world::BeatKind::at(
                        BELIEF_WORLDVIEW_BEAT_LABEL,
                        ctx.macro_tick,
                    )));
                }
            }
        }

        Ok(())
    }

    /// Declare the belief→behavior DISPOSITION as a BOUNDED, NON-LAMARCKIAN birth-inflow DRIVER (D-021 /
    /// EX-ANTH standard). For each (cell, civ) the disposition is a bounded additive RATE on the
    /// [`Invariant::Population`] live-cohort arm (`LIVE_SLOT`): a pronatal civ (low cultural distance +
    /// a crystallized religion) proposes a small POSITIVE inflow; an ascetic civ (high cultural distance
    /// / high dogmatism) a small NEGATIVE one. Each |rate| ≤ [`DISPOSITION_INFLOW_MAX`].
    ///
    /// **NON-LAMARCKIAN:** this is a `propose_fluxes` DECLARATION the scheduler reads to size `dt` for
    /// admissibility — it mutates NOTHING, moves no quantity, writes NO heritable trait, and makes NO
    /// off-book Population write. The disposition only modulates a birth INFLOW within bounds; the actual
    /// conserved recruitment stays Life's (single-writer, L45). It is a pure function of committed
    /// `prev` and `ctx` (deterministic — AC-P1-05): the `prev` belief descriptors are committed, and the
    /// per-(cell, civ) iteration is canonical.
    ///
    /// On a no-civ world (`n_civ == 0`) the belief SoA is empty ⇒ an EMPTY flux set (no disposition).
    fn propose_fluxes(&self, prev: &WorldState, _ctx: &StepCtx) -> Vec<Flux> {
        let n_cells = prev.n_cells;
        let n_civ = prev.n_civ;
        if n_civ == 0 || n_cells == 0 {
            return Vec::new();
        }
        let mut fluxes = Vec::new();
        // Canonical (cell-major, civ-minor) order — deterministic (NF-1). The Population live arm is
        // GLOBAL (index 0); each (cell, civ)'s disposition contributes an additive nudge to it, so the
        // scheduler sees the summed bounded inflow. Each leg stays within ±DISPOSITION_INFLOW_MAX.
        for cell in 0..n_cells {
            for civ in 0..n_civ {
                let idx = cell * n_civ + civ;
                let Some(desc) = prev.belief.get(idx) else {
                    continue;
                };
                let rate = disposition_rate(desc);
                // Skip a zero nudge (a secular, culturally-central civ has no disposition) — keeps the
                // flux set minimal + the no-disposition world byte-identical to an empty set.
                if rate.to_bits() & !(1u64 << 63) == 0 {
                    continue;
                }
                fluxes.push(Flux::additive(
                    ArmId::reservoir(Invariant::Population, LIVE_SLOT),
                    rate,
                ));
            }
        }
        fluxes
    }
}

/// The frozen `archetype_label` for a Belief worldview / religion-emergence beat (a versioned label id;
/// the label table is frozen at P4 — M5-PLAN §2 / L45 reuse of the `Beat` variant). PROVISIONAL id.
const BELIEF_WORLDVIEW_BEAT_LABEL: u16 = 0x0B01;

/// Count the CONFIRMED live hypothesis nodes in `next`'s knowledge arena at index `idx` (the published
/// worldview-relevant corpus a civilization's belief system draws on). A confirmed node is a published,
/// gate-corroborated relation (L113 / D-035 — scanning the public `nodes` slots directly is a
/// deterministic graph query, NF-1). Total (NF-7): out-of-range `idx` ⇒ `0`.
fn confirmed_node_count(next: &WorldState, idx: usize) -> usize {
    let Some(arena) = next.knowledge.get(idx) else {
        return 0;
    };
    arena
        .nodes
        .iter()
        .filter(|n| {
            matches!(
                n,
                Node::Live {
                    confirmation: ConfirmationState::Confirmed,
                    ..
                }
            )
        })
        .count()
}

/// **Worldview emergence** — a soft hazard vs the per-(cell, civ) seed-addressed `draw` ∈ [0, 1). A more
/// abstract cognition style (a Diffuse / Hive collective mind shapes a richer shared worldview) and a
/// broader published corpus make a distinct worldview MORE LIKELY. RATIONAL only; total (NF-7).
fn worldview_emerged(mind: MindType, corpus: usize, draw: f64) -> bool {
    // Cognition-style factor: a collective / distributed mind shapes a richer shared worldview than a
    // solitary or pre-cognitive one. Closed-enum match (no coefficient — anti-omniscience).
    let cognition: f64 = match mind {
        MindType::None => 0.0,
        MindType::Solitary => 0.5,
        MindType::Hive => 0.9,
        MindType::Diffuse => 1.0,
    };
    // Corpus factor: saturates so an arbitrarily large corpus cannot overflow the bounded hazard. The
    // capped count is `<= 4`, so the `u32 -> f64` conversion is exactly representable (lossless).
    let corpus_factor = f64::from(u32::try_from(corpus.min(4)).unwrap_or(4)) / 4.0;
    let hazard = (WORLDVIEW_HAZARD_SCALE * cognition * (0.5 + 0.5 * corpus_factor)).clamp(0.0, 1.0);
    draw < hazard
}

/// The TARGET worldview vector (the prior the blend moves toward) for a (cell, civ). A coarse
/// qualitative LEVEL per component (NOT a coefficient — anti-omniscience). Component 0 is the
/// ENTERTAINMENT FLOOR (always at least level 1 once any cognition is present — a civ always entertains
/// SOME worldview); the remaining components rise with the published corpus + an emerged distinct
/// worldview.
///
/// # The DURABLE inherited-myth floor (D-042)
///
/// A (cell, civ) carrying inherited myth/unease (a non-empty [`InheritanceDescriptor`] with a
/// `mythologize`/`unease` band) RAISES component 0 to the [`inherited_myth_floor`] — the durable floor
/// the successor worldview SETTLES at. Because this raised value is the TARGET Belief blends TOWARD (not
/// a poke of the current value Belief then erodes), the inherited myth PERSISTS across successive Belief
/// firings instead of decaying back to the plain entertainment floor (the L55 transient trap cured). An
/// EMPTY inheritance keeps the plain entertainment floor (the no-collapse control is unchanged).
///
/// Bounded by [`WORLDVIEW_LEVEL_MAX`]. RATIONAL / closed-enum only; total (NF-7).
fn worldview_target(
    mind: MindType,
    corpus: usize,
    emerged: bool,
    inheritance: &InheritanceDescriptor,
) -> [u8; BELIEF_DESCRIPTOR_WIDTH] {
    let mut target = [0u8; BELIEF_DESCRIPTOR_WIDTH];

    // The DURABLE inherited-myth floor (D-042): a (cell, civ) carrying inherited myth/unease (a non-empty
    // [`InheritanceDescriptor`] Knowledge deposited at the last collapse boundary) RAISES component 0 to
    // the durable [`inherited_myth_floor`]. This floor is computed FIRST and is INDEPENDENT of the cell's
    // CURRENT transient mind state: an inherited cultural myth is the SUCCESSOR's durable memory (the
    // "dread the successor inherits", L50) carried by the inheritance SoA, NOT contingent on the cell's
    // per-tick cognition. Gating it behind `has_mind` (as the entertainment floor is) would let the myth
    // ERODE whenever Senses/Minds blanks the cell's `mind_type` to `None` for a tick — the L55 transient
    // trap. So the myth floor survives a pre-cognitive tick; an EMPTY inheritance contributes a 0 floor.
    let myth_floor = inherited_myth_floor(inheritance);

    // The ENTERTAINMENT FLOOR: any cell with a cognizing mind entertains at least the base worldview
    // level (a civ never sits at all-zero worldview once it can think). A pre-cognitive cell stays 0 —
    // UNLESS it carries an inherited myth, whose durable floor stands regardless of the current mind.
    let has_mind = !matches!(mind, MindType::None);
    if !has_mind {
        // A pre-cognitive cell entertains no fresh worldview, but a (cell, civ) that INHERITED a myth
        // keeps that myth's durable floor (the successor's inherited memory persists through a tick with
        // no live mind). An empty inheritance ⇒ all-zero (the no-collapse pre-cognitive control).
        target[0] = myth_floor.min(WORLDVIEW_LEVEL_MAX);
        return target;
    }
    // Component 0 — the entertainment floor (always ≥ 1 with a mind present).
    target[0] = 1;
    // Corpus-shaped components: each published worldview node raises the next component's level, up to
    // the level cap. A broad corpus fills more components to higher levels (a richer worldview).
    let filled = corpus.min(BELIEF_DESCRIPTOR_WIDTH.saturating_sub(1));
    for (i, slot) in target.iter_mut().enumerate().skip(1).take(filled) {
        // Deeper corpus components carry slightly lower levels (a long tail), bounded by the cap.
        let level = 2u8.saturating_sub(u8::try_from(i / 4).unwrap_or(0));
        *slot = level.min(WORLDVIEW_LEVEL_MAX);
    }
    // An emerged distinct worldview lifts the floor component one level (a crystallized identity).
    if emerged {
        target[0] = (target[0] + 1).min(WORLDVIEW_LEVEL_MAX);
    }
    // RAISE component 0 to the durable inherited-myth floor (max, never lower) so the successor worldview
    // settles at — and PERSISTS at — the myth-raised floor instead of decaying to the entertainment floor.
    target[0] = target[0].max(myth_floor).min(WORLDVIEW_LEVEL_MAX);
    target
}

/// The DURABLE worldview FLOOR an inherited myth/unease descriptor raises component 0 to (D-042). A
/// deterministic closed-enum map: the floor is [`MYTH_FLOOR_BASE`] for a myth/unease present at all,
/// raised one further notch per rank above the first, saturating at [`WORLDVIEW_LEVEL_MAX`]. An EMPTY
/// inheritance (no `mythologize`/`unease` — both `MythTag::None`) contributes a `0` floor (the plain
/// entertainment floor is then unchanged — the no-collapse control). The floor is derived from the
/// STRONGER of the `mythologize` and `unease` bands (a strongly-mythologized, high-unease collapse leaves
/// a higher durable floor). RATIONAL / closed-enum only (NF-1); bounded in `0..=WORLDVIEW_LEVEL_MAX`
/// (NF-3); total (NF-7).
fn inherited_myth_floor(inheritance: &InheritanceDescriptor) -> u8 {
    // The carried myth strength = the stronger of the mythologize and unease ranks (0..=3). An EMPTY
    // inheritance has both None ⇒ rank 0 ⇒ floor 0 (no raise).
    let rank = myth_tag_rank(inheritance.mythologize).max(myth_tag_rank(inheritance.unease));
    if rank == 0 {
        return 0;
    }
    // A myth present at all settles at the base floor; each rank above the first lifts it one notch.
    MYTH_FLOOR_BASE
        .saturating_add(rank.saturating_sub(1))
        .min(WORLDVIEW_LEVEL_MAX)
}

/// A coarse INTEGER rank for a [`MythTag`] (closed-enum → bounded rank; NF-1 — no float order). Total.
/// (Mirrors Knowledge's `myth_tag_rank`; the durable-floor map reads the inherited band's rank.)
fn myth_tag_rank(t: MythTag) -> u8 {
    match t {
        MythTag::None => 0,
        MythTag::Low => 1,
        MythTag::Medium => 2,
        MythTag::High => 3,
    }
}

/// **Blend the worldview** from `prev` toward `target`, component-by-component in CANONICAL component
/// (cell-basis) order, bounded to ≤ [`MAX_WORLDVIEW_STEP`] per component per step (never a jump) and
/// saturated at [`WORLDVIEW_LEVEL_MAX`]. Deterministic, total (NF-7): a pure saturating step per byte.
/// CULTURAL DIFFUSION between civilizations (M5-CULTURE): nudge `worldview` one bounded step toward the
/// worldview of the civ `civ` holds its WARMEST standing relation with (its closest ally / trading
/// partner) — so allied cultures slowly CONVERGE over the ages while isolated / hostile civs keep their
/// own creed. Reads the ally's worldview at the SAME cell (cultural contact is local) from `prev` (the
/// read-old lag). A `< 2`-civ world, or a civ with no ally warmer than [`STANDING_RELATIONS_NEUTRAL`],
/// is returned UNCHANGED ⇒ byte-identical at the neutral anchor (OD-7). Pure / total (NF-1, NF-7).
fn diffuse_culture(
    worldview: [u8; BELIEF_DESCRIPTOR_WIDTH],
    prev: &WorldState,
    cell: usize,
    civ: usize,
    n_civ: usize,
) -> [u8; BELIEF_DESCRIPTOR_WIDTH] {
    if n_civ < 2 {
        return worldview;
    }
    // The warmest OUTBOUND ally (max directed standing relation above neutral). None ⇒ no contact bloc.
    let mut best = None;
    let mut best_warmth = STANDING_RELATIONS_NEUTRAL;
    for b in 0..n_civ {
        if b == civ {
            continue;
        }
        let w = prev
            .standing_relations
            .get(civ * n_civ + b)
            .copied()
            .unwrap_or(STANDING_RELATIONS_NEUTRAL);
        if w > best_warmth {
            best_warmth = w;
            best = Some(b);
        }
    }
    let Some(b) = best else {
        return worldview;
    };
    let ally = prev
        .belief
        .get(cell * n_civ + b)
        .copied()
        .unwrap_or(BeliefDescriptor::EMPTY)
        .worldview;
    // Move each component at most one step toward the ally's (a slow, bounded convergence).
    let mut out = worldview;
    for (o, &a) in out.iter_mut().zip(ally.iter()) {
        let a = a.min(WORLDVIEW_LEVEL_MAX);
        if a > *o {
            *o = (*o + MAX_WORLDVIEW_STEP).min(WORLDVIEW_LEVEL_MAX);
        } else if a < *o {
            *o -= MAX_WORLDVIEW_STEP.min(*o - a);
        }
    }
    out
}

fn blend_worldview(
    prev: &[u8; BELIEF_DESCRIPTOR_WIDTH],
    target: &[u8; BELIEF_DESCRIPTOR_WIDTH],
) -> [u8; BELIEF_DESCRIPTOR_WIDTH] {
    let mut out = *prev;
    for (o, &t) in out.iter_mut().zip(target.iter()) {
        let cur = *o;
        let t = t.min(WORLDVIEW_LEVEL_MAX);
        // Move at most MAX_WORLDVIEW_STEP toward the target (a bounded blend, ≤ max-fraction/step).
        if t > cur {
            *o = (cur + MAX_WORLDVIEW_STEP.min(t - cur)).min(WORLDVIEW_LEVEL_MAX);
        } else if t < cur {
            *o = cur - MAX_WORLDVIEW_STEP.min(cur - t);
        }
    }
    out
}

/// **Religion** — an organized belief id once the published worldview-relevant corpus is broad enough
/// ([`RELIGION_KNOWLEDGE_THRESHOLD`]) AND a distinct worldview has emerged; else secular (`0`). A
/// content-key-adjacent integer id, NEVER a measured value. RATIONAL threshold; total (NF-7).
fn religion_id(corpus: usize, emerged: bool) -> u16 {
    if emerged && corpus >= RELIGION_KNOWLEDGE_THRESHOLD {
        RELIGION_ID_ORGANIZED
    } else {
        0
    }
}

// =====================================================================================================
// DYNAMIC dogmatism (F-M5-7): the leaky accumulator + its derived level + the self-damping per-capita
// surplus band. The ACCUMULATOR is the sibling `dogmatism_accumulator` SoA (0..=DOGMATISM_ACCUMULATOR_MAX
// — L57); the LEVEL byte (`BeliefDescriptor::dogmatism: BeliefIntensity`) is DERIVED from it.
// =====================================================================================================

/// The PER-CAPITA SURPLUS band for cell `cell` — the self-damping signal F-M5-1 needs (a well-fed people
/// pushes births LESS, and a saturated, well-provisioned civ relaxes its dogmatic grip a little). It is a
/// COARSE qualitative band (NOT a coefficient — anti-omniscience) over the ratio of the cell's
/// carrying-capacity / reproduction source (the GPP driver `prev.gpp[cell]` — D-020) to its standing
/// population (the summed live `prev.lineage_population()[cell]` slots). RATIONAL only (no division by a
/// possibly-zero population — a cross-multiplied band-edge compare; NF-1); total (NF-7): an out-of-range
/// cell or a zero population ⇒ [`DriverBand::None`] (no surplus signal, the neutral default).
fn per_capita_surplus_band(prev: &WorldState, cell: usize) -> DriverBand {
    // The cell's reproduction source (GPP driver). A non-finite / negative GPP ⇒ no surplus (NF-1 guard:
    // `NaN`/∞ fail the finite check below, never reaching a band).
    let gpp = prev.gpp.get(cell).copied().unwrap_or(0.0);
    if !gpp.is_finite() || gpp <= 0.0 {
        return DriverBand::None;
    }
    // The standing population = the summed live lineage slots for this cell (a total read; each slot is a
    // committed `prev` balance read via the public `lineage_population()` route — no off-book access).
    let pop: f64 = prev.lineage_population().get(cell).map_or(0.0, |arena| {
        arena.iter().map(ages_world::Stock::value).sum()
    });
    if !pop.is_finite() || pop <= 0.0 {
        // No standing population ⇒ no per-capita surplus signal (a fresh / empty cell). Neutral.
        return DriverBand::None;
    }
    // The per-capita surplus = gpp / pop, bucketed into the closed band via a CROSS-MULTIPLIED compare
    // (no division — NF-1; `pop > 0` so the inequalities are sign-stable). Each edge is a provisional
    // qualitative threshold (D-028): surplus ratio > 4 ⇒ High, > 2 ⇒ Moderate, > 1 ⇒ Low, else None.
    if gpp > 4.0 * pop {
        DriverBand::High
    } else if gpp > 2.0 * pop {
        DriverBand::Moderate
    } else if gpp > pop {
        DriverBand::Low
    } else {
        DriverBand::None
    }
}

/// **Advance the dogmatism accumulator** one step (F-M5-7): a bounded, deterministic LEAKY ACCUMULATOR
/// over `0..=DOGMATISM_ACCUMULATOR_MAX`. The net per-step change is `rise - fall`, RATE-BOUNDED to at most
/// [`DOGMATISM_STEP_MAX`] in either direction (the `cap_worldview` bounded-blend discipline — dogmatism
/// accumulates over many steps, never jumps), then saturated into the accumulator range.
///
/// # Rise drivers (sustained pressure)
///
/// - **Prolonged stability / isolation** — an insular cognition style (a Hive's enforced shared
///   worldview) sustains a small dogmatic rise.
/// - **Repeated threat** — an inherited myth/unease (the durable [`InheritanceDescriptor`] dread the
///   successor carries) is a repeated existential threat that hardens dogma; it contributes the
///   [`SUSTAINED_RISE_MIN`] sustained rise.
/// - **Past success (SATURATING)** — a crystallized religion + a broad corpus is a past-success signal
///   that hardens dogma; it contributes the [`SUSTAINED_RISE_MIN`] sustained rise. SATURATING: once the
///   accumulator is already at the ceiling the rise is absorbed by the saturation (no unbounded growth).
///
/// # Fall drivers
///
/// - **Discrediting shock** — a fresh distinct-worldview emergence openly displaces the established
///   dogma: a LARGER [`DISCREDIT_SHOCK_DROP`] fall (a shock CAN reduce dogmatism).
/// - **Bounded complacency relief** — absent an acute shock, a SATURATED + well-provisioned civ (a high
///   per-capita `surplus` with no live sustained pressure) relaxes its grip by at most
///   [`COMPLACENCY_RELIEF_MAX`]. THE NON-ATTRACTOR INVARIANT: `COMPLACENCY_RELIEF_MAX < SUSTAINED_RISE_MIN`
///   (asserted in a test), so under ANY sustained driver the net change is `>= rise - relief > 0` — the
///   complacency relief CANNOT overpower a sustained rise, so the long-lived stable belief-flexible
///   trajectory is NOT an attractor (dogmatism does not relax back to flexible under sustained pressure).
///
/// RATIONAL / closed-enum only (no transcendental — NF-1); bounded ≤ caps (NF-3); deterministic (a pure
/// function of committed `prev`-derived inputs); total (NF-7).
#[allow(clippy::too_many_arguments)] // each arg is a distinct committed driver proxy — bundling them into
                                     // a struct would only obscure the closed-form rule.
fn advance_dogmatism(
    prev_acc: u8,
    mind: MindType,
    religion: u16,
    cultural_distance: BeliefIntensity,
    corpus: usize,
    inheritance: &InheritanceDescriptor,
    surplus: DriverBand,
    discrediting_shock: bool,
) -> u8 {
    // --- RISE drivers (each a small bounded integer contribution; summed then rate-bounded). ---
    // Prolonged stability / isolation: an insular collective cognition style sustains a small rise.
    let stability_rise: u8 = match mind {
        // A Hive enforces a shared worldview (the most insular) — a low sustained rise.
        MindType::Hive => 1,
        // A diffuse / solitary mind drifts less dogmatically; a pre-cognitive cell hardens nothing.
        MindType::Diffuse | MindType::Solitary | MindType::None => 0,
    };
    // Repeated threat: an inherited myth/unease (the durable existential dread) is a SUSTAINED driver.
    let threat_present =
        myth_tag_rank(inheritance.mythologize).max(myth_tag_rank(inheritance.unease)) > 0;
    let threat_rise: u8 = if threat_present {
        SUSTAINED_RISE_MIN
    } else {
        0
    };
    // Past success (SATURATING): a crystallized religion + a broad corpus is a SUSTAINED driver. The
    // saturation is structural — the final accumulator is clamped to DOGMATISM_ACCUMULATOR_MAX, so a
    // past-success rise never pushes past the ceiling no matter how many steps it fires.
    let past_success = religion != 0 && corpus >= RELIGION_KNOWLEDGE_THRESHOLD;
    let success_rise: u8 = if past_success { SUSTAINED_RISE_MIN } else { 0 };
    let rise = stability_rise
        .saturating_add(threat_rise)
        .saturating_add(success_rise);

    // A sustained driver is present whenever a threat or past-success rise fires (the drivers
    // COMPLACENCY_RELIEF_MAX must not overpower — used to gate the relief below).
    let sustained_pressure = threat_present || past_success;

    // --- FALL drivers. ---
    let fall: u8 = if discrediting_shock {
        // A discrediting shock is an ACUTE fall (larger than the complacency relief).
        DISCREDIT_SHOCK_DROP
    } else if !sustained_pressure
        && matches!(
            cultural_distance,
            BeliefIntensity::None | BeliefIntensity::Low
        )
        && matches!(surplus, DriverBand::Moderate | DriverBand::High)
    {
        // BOUNDED complacency relief: absent an acute shock AND absent any sustained driver, a
        // well-provisioned (high per-capita surplus), culturally-central civ relaxes its grip by at most
        // COMPLACENCY_RELIEF_MAX. The `!sustained_pressure` gate makes the non-attractor invariant
        // explicit at the call site (relief only fires when nothing sustains a rise); the strict
        // `COMPLACENCY_RELIEF_MAX < SUSTAINED_RISE_MIN` ordering is the deeper structural guarantee.
        COMPLACENCY_RELIEF_MAX
    } else {
        0
    };

    // --- Net change, RATE-BOUNDED to ±DOGMATISM_STEP_MAX (never a jump), then saturated into range. ---
    if rise >= fall {
        let step = (rise - fall).min(DOGMATISM_STEP_MAX);
        prev_acc.saturating_add(step).min(DOGMATISM_ACCUMULATOR_MAX)
    } else {
        let step = (fall - rise).min(DOGMATISM_STEP_MAX);
        prev_acc.saturating_sub(step)
    }
}

/// Derive the dogmatism LEVEL band (`BeliefDescriptor::dogmatism`) from the accumulator. A coarse closed
/// [`BeliefIntensity`] bucket over `0..=DOGMATISM_ACCUMULATOR_MAX` (NOT a coefficient — anti-omniscience).
/// The thresholds quarter the accumulator range. Total (NF-7); monotone non-decreasing in the accumulator.
fn dogmatism_level(acc: u8) -> BeliefIntensity {
    // Quarter the bounded accumulator range into the four closed bands. Integer arithmetic only (NF-1).
    let q = DOGMATISM_ACCUMULATOR_MAX / 4;
    if acc == 0 {
        BeliefIntensity::None
    } else if acc <= q {
        BeliefIntensity::Low
    } else if acc <= 2 * q {
        BeliefIntensity::Moderate
    } else {
        BeliefIntensity::High
    }
}

/// The bounded NON-LAMARCKIAN birth-inflow DISPOSITION band (F-M5-1) written into the
/// [`WorldState::belief_disposition`] DRIVER SoA. A coarse [`DriverBand`] (NOT a coefficient) within the
/// stated band: a PRONATAL civ (a crystallized religion + LOW cultural distance — culturally central,
/// reproduction-affirming) tends toward a higher driver; an ASCETIC civ (HIGH cultural distance / HIGH
/// dogmatism — withdrawn) toward [`DriverBand::None`]. SELF-DAMPING on the per-capita `surplus`: a
/// well-fed people's pronatal creed nudges births LESS, so a high surplus damps the disposition one band
/// (F-M5-1). This is a DRIVER write Life CONSUMES within the band — NEVER a heritable-trait write, NEVER a
/// conserved move (the realized SEED→LIVE birth stays Life's, single-writer — L45/L57). RATIONAL /
/// closed-enum only (NF-1); bounded (NF-3); total (NF-7). Genesis-neutral: a secular, culturally-central,
/// non-dogmatic civ ⇒ [`DriverBand::None`] (byte-identical to the genesis default).
fn disposition_band(
    dogmatism: BeliefIntensity,
    cultural_distance: BeliefIntensity,
    religion: u16,
    surplus: DriverBand,
) -> DriverBand {
    // An ASCETIC pull (HIGH cultural distance OR HIGH dogmatism — withdrawal from worldly reproduction)
    // suppresses the disposition to the neutral floor: an ascetic creed proposes no pronatal inflow.
    let ascetic = matches!(cultural_distance, BeliefIntensity::High)
        || matches!(dogmatism, BeliefIntensity::High);
    if ascetic {
        return DriverBand::None;
    }
    // A PRONATAL base: a crystallized religion + a culturally-central (None/Low cultural-distance)
    // worldview affirms reproduction. The base band rises with how central / crystallized the creed is.
    let base = if religion != 0 {
        match cultural_distance {
            // A crystallized, culturally-central creed is the most pronatal.
            BeliefIntensity::None => DriverBand::Moderate,
            BeliefIntensity::Low => DriverBand::Low,
            // Moderate cultural distance with a religion is only weakly pronatal; High was caught above.
            BeliefIntensity::Moderate | BeliefIntensity::High => DriverBand::None,
        }
    } else {
        // A secular civ proposes no positive disposition (a neutral driver).
        DriverBand::None
    };
    // SELF-DAMPING (F-M5-1): a well-provisioned people (a high per-capita surplus) pushes births LESS, so
    // a Moderate/High surplus damps the pronatal band one notch toward neutral. A low / no surplus leaves
    // the base band intact (the creed's full nudge).
    if matches!(surplus, DriverBand::Moderate | DriverBand::High) {
        lower_driver_band(base)
    } else {
        base
    }
}

/// Lower a [`DriverBand`] one notch, saturating at `None` (the self-damping step). Closed-enum, total.
fn lower_driver_band(b: DriverBand) -> DriverBand {
    match b {
        DriverBand::High => DriverBand::Moderate,
        DriverBand::Moderate => DriverBand::Low,
        DriverBand::Low | DriverBand::None => DriverBand::None,
    }
}

/// **Cultural distance** — a closed [`BeliefIntensity`] band measuring how far the worldview sits from
/// the genesis (all-zero) prior. The farther / higher the worldview levels, the greater the cultural
/// distance (and the stronger the disposition). A coarse band from the summed worldview level. Total.
fn cultural_distance_band(worldview: &[u8; BELIEF_DESCRIPTOR_WIDTH]) -> BeliefIntensity {
    // Sum the worldview levels (a bounded small integer: width × level-cap). A larger sum = a worldview
    // farther from the genesis prior. Bucketed into the closed band (no coefficient stored).
    let total: u32 = worldview.iter().map(|&b| u32::from(b)).sum();
    if total == 0 {
        BeliefIntensity::None
    } else if total <= 2 {
        BeliefIntensity::Low
    } else if total <= 6 {
        BeliefIntensity::Moderate
    } else {
        BeliefIntensity::High
    }
}

/// The belief→behavior DISPOSITION birth-inflow RATE for a belief descriptor (the NON-Lamarckian
/// driver). A pronatal civ (a crystallized religion + LOW cultural distance — culturally central,
/// reproduction-affirming) proposes a small POSITIVE inflow; an ascetic civ (HIGH cultural distance OR
/// HIGH dogmatism — withdrawn, world-renouncing) a small NEGATIVE one. Bounded to
/// `[−DISPOSITION_INFLOW_MAX, +DISPOSITION_INFLOW_MAX]`. RATIONAL / closed-enum only; total (NF-7).
///
/// This is a RATE the engine PROPOSES (a flux DECLARATION), never a heritable trait or a stock write —
/// the EX-ANTH non-Lamarckian discipline (the disposition modulates a birth INFLOW within bounds, it
/// does NOT alter the trait distribution).
fn disposition_rate(desc: &BeliefDescriptor) -> f64 {
    // Ascetic pull rises with cultural distance + dogmatism (withdrawal from worldly reproduction).
    let ascetic = intensity_weight(desc.cultural_distance).max(intensity_weight(desc.dogmatism));
    // Pronatal pull from a crystallized, culturally-central religion (an affirming worldview).
    let pronatal = if desc.religion != 0 && matches!(desc.cultural_distance, BeliefIntensity::Low) {
        1.0
    } else {
        0.0
    };
    // Net disposition in [-1, 1], scaled to the bounded inflow rate. A central secular civ ⇒ 0.0.
    let net = (pronatal - ascetic).clamp(-1.0, 1.0);
    (net * DISPOSITION_INFLOW_MAX).clamp(-DISPOSITION_INFLOW_MAX, DISPOSITION_INFLOW_MAX)
}

/// A rational weight in `[0, 1]` for a [`BeliefIntensity`] band (closed-enum → bounded weight; used
/// ONLY to size the bounded disposition rate — never stored). Total.
fn intensity_weight(b: BeliefIntensity) -> f64 {
    match b {
        BeliefIntensity::None => 0.0,
        BeliefIntensity::Low => 0.25,
        BeliefIntensity::Moderate => 0.6,
        BeliefIntensity::High => 1.0,
    }
}

/// Build a host [`EngineSet`] containing ONLY the Belief engine (engine 8, register-id 9).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `9` — but the result is surfaced honestly, NF-7).
pub fn belief_engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(BeliefEngine::new())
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
    use ages_world::{
        ContentKey, MindType, Node, PhenomenonId, QualBand, QualSign, RelationType, SenseId,
    };

    const TEST_DSV: u16 = 1;

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // The per-engine purpose_tag coordinates feed every Belief draw address; a silent reorder
        // would shift every worldview/religion draw coordinate undetected (NF-1/AC-P0-04 footgun).
        // Pin the FROZEN values AND distinctness (also keeps the reserved tags reachable in the
        // test compile). A change here is a deliberate draw-schema bump, never a silent edit.
        assert_eq!(TAG_WORLDVIEW, 0);
        assert_eq!(TAG_DOGMA, 1);
        assert_eq!(TAG_DISPOSITION, 2);
        let tags = [TAG_WORLDVIEW, TAG_DOGMA, TAG_DISPOSITION];
        for i in 0..tags.len() {
            for j in (i + 1)..tags.len() {
                assert_ne!(tags[i], tags[j], "purpose tags must be pairwise distinct");
            }
        }
    }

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

    /// A leaked default fixture grid for this engine's ctx-builder — Belief does NOT read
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

    fn only_set() -> EngineSet {
        belief_engine_set().expect("belief id 9 registers")
    }

    /// A bare advance: run Belief alone on `prev` for one macro step and return the committed `next`.
    fn advance_once(prev: &WorldState, seed: u64, tick: u64) -> WorldState {
        let (next, _evs) = step_with(prev, &schedule(1), &only_set(), run_ctx(seed, tick))
            .expect("belief step closes");
        next
    }

    /// A confirmed live worldview node (a published worldview-relevant corpus member).
    fn confirmed_node(phenomenon: u16) -> Node {
        Node::Live {
            content_key: ContentKey {
                sense: SenseId(0),
                phenomenon: PhenomenonId(phenomenon),
                relation: RelationType::MonotoneIncreasing,
            },
            band: QualBand::Strong,
            sign: QualSign::Positive,
            confirmation: ConfirmationState::Confirmed,
            institutional_breadth: ages_world::CollapseTag::Medium,
            infrastructure_dependence: ages_world::CollapseTag::Low,
        }
    }

    /// Seed a multi-civ world: `n_cells` cells × `n_civ` civs, every cell with a `mind`, and `corpus`
    /// confirmed worldview nodes per (cell, civ) knowledge arena.
    fn seed_world(n_cells: usize, n_civ: usize, mind: MindType, corpus: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            ws.mind_type[c] = mind;
        }
        for idx in 0..n_cells * n_civ {
            if let Some(arena) = ws.knowledge.get_mut(idx).map(std::sync::Arc::make_mut) {
                for k in 0..corpus {
                    let _ = arena.nodes.set(k, confirmed_node(k as u16 + 1));
                }
            }
        }
        ws
    }

    /// Write a non-empty inheritance descriptor (the DURABLE myth/unease carrier Knowledge deposits at a
    /// collapse boundary) into every (cell, civ) slot of `ws`, with the given `mythologize` / `unease`
    /// bands. Belief reads `prev.inheritance[idx]` to raise the worldview target floor (D-042).
    fn seed_inheritance(ws: &mut WorldState, mythologize: MythTag, unease: MythTag) {
        let desc = InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize,
            corrupt: MythTag::None,
            unease,
        };
        for slot in &mut ws.inheritance {
            *slot = desc;
        }
    }

    // =================================================================================================
    // Belief descriptors are written, change deterministically from prev, and are bounded.
    // =================================================================================================

    #[test]
    fn belief_descriptors_are_written_and_change_from_prev() {
        // A rich multi-civ world: the belief SoA starts all-EMPTY (genesis) and Belief writes non-EMPTY
        // descriptors (worldview floor / religion / dogmatism / cultural distance change from prev).
        let ws = seed_world(3, 2, MindType::Hive, 3);
        assert!(
            ws.belief.iter().all(|&b| b == BeliefDescriptor::EMPTY),
            "genesis belief SoA is all-EMPTY"
        );
        let next = advance_once(&ws, 0xBEEF_0009, 1);
        assert!(
            next.belief.iter().any(|&b| b != BeliefDescriptor::EMPTY),
            "Belief writes non-EMPTY descriptors"
        );
        // Every written worldview component respects the level cap and the per-step blend bound (prev
        // was all-zero ⇒ no component can exceed MAX_WORLDVIEW_STEP after one step).
        for desc in &next.belief {
            for &level in &desc.worldview {
                assert!(level <= WORLDVIEW_LEVEL_MAX, "worldview level within cap");
                assert!(
                    level <= MAX_WORLDVIEW_STEP,
                    "one step from all-zero stays within the blend bound"
                );
            }
        }
    }

    #[test]
    fn worldview_blend_is_bounded_per_step() {
        // Drive the world many steps; assert NO worldview component ever jumps more than
        // MAX_WORLDVIEW_STEP between consecutive committed states (the bounded blend invariant).
        let mut ws = seed_world(2, 2, MindType::Diffuse, 5);
        let seed = 0xB1E_F00D;
        for t in 0..40u64 {
            let next = advance_once(&ws, seed, t + 1);
            for (a, b) in ws.belief.iter().zip(next.belief.iter()) {
                for (x, y) in a.worldview.iter().zip(b.worldview.iter()) {
                    let delta = x.abs_diff(*y);
                    assert!(
                        delta <= MAX_WORLDVIEW_STEP,
                        "worldview component moved {delta} > {MAX_WORLDVIEW_STEP} in one step"
                    );
                    assert!(*y <= WORLDVIEW_LEVEL_MAX, "level within cap");
                }
            }
            ws = next;
        }
    }

    // =================================================================================================
    // The DURABLE inherited-myth floor (D-042): the worldview target reads `prev.inheritance` and a
    // (cell, civ) carrying inherited myth/unease blends TOWARD (and PERSISTS at) a raised floor.
    // =================================================================================================

    #[test]
    fn worldview_target_floor_rises_with_inherited_myth_and_is_plain_without() {
        // EMPTY inheritance ⇒ the plain entertainment floor (the no-collapse control is unchanged): a
        // cognizing mind with no corpus + no emergence sits at the level-1 entertainment floor.
        let plain = worldview_target(MindType::Solitary, 0, false, &InheritanceDescriptor::EMPTY);
        assert_eq!(
            plain[0], 1,
            "empty inheritance keeps the plain entertainment floor"
        );

        // A (cell, civ) carrying inherited myth/unease RAISES the target floor to the myth floor (the
        // durable floor the successor settles at), strictly ABOVE the plain entertainment floor.
        let mythed_low = InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize: MythTag::Low,
            corrupt: MythTag::None,
            unease: MythTag::Low,
        };
        let raised = worldview_target(MindType::Solitary, 0, false, &mythed_low);
        assert_eq!(
            raised[0], MYTH_FLOOR_BASE,
            "a myth present at all raises the floor to the base myth floor"
        );
        assert!(
            raised[0] > plain[0],
            "the inherited-myth floor is strictly above the plain entertainment floor"
        );

        // A stronger collapse (higher mythologize/unease rank) raises the floor one further notch, still
        // bounded by the level cap.
        let mythed_high = InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize: MythTag::High,
            corrupt: MythTag::None,
            unease: MythTag::High,
        };
        let raised_high = worldview_target(MindType::Solitary, 0, false, &mythed_high);
        assert!(
            raised_high[0] > raised[0],
            "a stronger inherited myth raises the durable floor further"
        );
        assert!(
            raised_high[0] <= WORLDVIEW_LEVEL_MAX,
            "the raised floor stays bounded by the level cap (NF-3)"
        );

        // A pre-cognitive cell (no mind) carrying an inherited myth KEEPS the durable myth floor on
        // component 0 (the successor's inherited memory persists through a tick with no live mind — the
        // L55 transient trap cure); only the inherited-myth component is set (no fresh entertainment /
        // corpus worldview without a mind). An EMPTY inheritance pre-cognitive cell stays all-zero.
        let no_mind = worldview_target(MindType::None, 0, false, &mythed_high);
        assert_eq!(
            no_mind[0],
            inherited_myth_floor(&mythed_high),
            "a pre-cognitive cell keeps the durable inherited-myth floor on component 0"
        );
        for &c in &no_mind[1..] {
            assert_eq!(c, 0, "no fresh worldview components without a live mind");
        }
        let no_mind_empty =
            worldview_target(MindType::None, 0, false, &InheritanceDescriptor::EMPTY);
        assert_eq!(
            no_mind_empty, [0; BELIEF_DESCRIPTOR_WIDTH],
            "a pre-cognitive cell with no inherited myth stays all-zero (control)"
        );
    }

    #[test]
    fn inherited_myth_floor_is_bounded_and_zero_when_empty() {
        // EMPTY inheritance (both tags None) ⇒ a 0 floor (no raise — the control is unchanged).
        assert_eq!(
            inherited_myth_floor(&InheritanceDescriptor::EMPTY),
            0,
            "empty inheritance contributes no floor"
        );
        // Any present myth/unease ⇒ a floor in [MYTH_FLOOR_BASE, WORLDVIEW_LEVEL_MAX], rising with rank.
        let mut last = 0u8;
        for &tag in &[MythTag::Low, MythTag::Medium, MythTag::High] {
            let d = InheritanceDescriptor {
                partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
                mythologize: tag,
                corrupt: MythTag::None,
                unease: MythTag::None,
            };
            let floor = inherited_myth_floor(&d);
            assert!(
                floor >= MYTH_FLOOR_BASE,
                "a present myth settles at >= the base floor"
            );
            assert!(
                floor <= WORLDVIEW_LEVEL_MAX,
                "the floor stays within the cap (NF-3)"
            );
            assert!(
                floor >= last,
                "the floor is monotone non-decreasing in the myth rank"
            );
            last = floor;
        }
        // The floor reads the STRONGER of mythologize / unease (a high-unease collapse leaves a high floor
        // even if mythologize is lower).
        let unease_driven = InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize: MythTag::Low,
            corrupt: MythTag::None,
            unease: MythTag::High,
        };
        assert!(
            inherited_myth_floor(&unease_driven) > MYTH_FLOOR_BASE,
            "the stronger of mythologize/unease drives the floor"
        );
    }

    #[test]
    fn inherited_myth_persists_at_the_raised_floor_across_many_firings() {
        // THE DURABLE-PERSISTENCE INVARIANT (D-042, the L55 transient trap cured): a (cell, civ) carrying
        // inherited myth/unease SETTLES at the myth-raised floor and STAYS there — it does NOT decay below
        // it across many successive Belief firings (the myth durably re-entered the successor worldview).
        // Belief reads `prev.inheritance[idx]` each firing, so the raised TARGET persists firing-to-firing.
        let mut ws = seed_world(2, 2, MindType::Solitary, 0); // no corpus ⇒ plain floor would be 1
        seed_inheritance(&mut ws, MythTag::High, MythTag::High); // a strong inherited collapse

        // The expected durable floor (the value the target raises to for this inheritance).
        let expected_floor = inherited_myth_floor(&ws.inheritance[0]).min(WORLDVIEW_LEVEL_MAX);
        assert!(
            expected_floor > 1,
            "the inherited-myth floor must be strictly above the plain entertainment floor for teeth"
        );

        let seed = 0xD0_FA_CE;
        // Drive MANY macro steps. After the blend climbs to the floor it must PERSIST (never decay below).
        let mut settled = false;
        for t in 0..40u64 {
            // The inheritance descriptor is carried forward by `step_with` (Belief writes no inheritance),
            // so re-seed nothing — it persists in `ws` across the loop.
            let next = advance_once(&ws, seed, t + 1);
            for desc in &next.belief {
                if settled {
                    assert!(
                        desc.worldview[0] >= expected_floor,
                        "once settled at the myth floor {expected_floor}, the worldview must PERSIST there \
                         (not decay) — got {} at step {t}",
                        desc.worldview[0]
                    );
                }
            }
            // Consider it settled once the FIRST (cell, civ) reaches the floor (the blend is bounded by
            // MAX_WORLDVIEW_STEP/firing, so it climbs over a few steps, then holds).
            if next.belief.iter().all(|d| d.worldview[0] >= expected_floor) {
                settled = true;
            }
            ws = next;
        }
        assert!(
            settled,
            "the worldview blends UP to the inherited-myth floor within 40 firings"
        );
        // Final state: every (cell, civ) sits at-or-above the durable myth floor (PERSISTENCE proven).
        for desc in &ws.belief {
            assert!(
                desc.worldview[0] >= expected_floor,
                "the inherited myth durably persists at the raised floor (got {} >= {expected_floor})",
                desc.worldview[0]
            );
        }
    }

    #[test]
    fn empty_inheritance_stays_below_the_myth_floor() {
        // The CONTROL companion to the persistence test: with EMPTY inheritance (no collapse), the same
        // no-corpus world's worldview floor stays BELOW the myth floor a strong inherited collapse would
        // raise it to — proving the elevated myth floor is CAUSED by the inheritance, not a Belief
        // baseline artefact. (The plain floor is the entertainment floor level 1, possibly lifted one
        // notch by an emergence hazard, but NEVER the myth-raised floor.)
        let mut ws = seed_world(2, 2, MindType::Solitary, 0); // no corpus, no inheritance
        assert!(
            ws.inheritance
                .iter()
                .all(|d| *d == InheritanceDescriptor::EMPTY),
            "the control world carries no inherited myth"
        );
        // The floor a strong (High/High) inherited collapse WOULD raise the target to.
        let myth_floor = inherited_myth_floor(&InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize: MythTag::High,
            corrupt: MythTag::None,
            unease: MythTag::High,
        });
        let seed = 0xC0_17_01;
        for t in 0..40u64 {
            ws = advance_once(&ws, seed, t + 1);
            for desc in &ws.belief {
                assert!(
                    desc.worldview[0] < myth_floor,
                    "an empty-inheritance world stays below the myth floor {myth_floor} (got {})",
                    desc.worldview[0]
                );
            }
        }
    }

    #[test]
    fn descriptors_are_in_valid_ranges() {
        // Religion ids stay in the small provisional set; intensity bands are valid closed-enum values
        // (trivially true by type, but assert the religion id range + that a rich world reaches a
        // crystallized religion).
        let ws = seed_world(2, 2, MindType::Hive, 4);
        // Run long enough for the emergence hazard to fire on some (cell, civ).
        let mut cur = ws;
        let mut saw_religion = false;
        for t in 0..50u64 {
            cur = advance_once(&cur, 0x5EED_0009, t + 1);
            if cur
                .belief
                .iter()
                .any(|b| b.religion == RELIGION_ID_ORGANIZED)
            {
                saw_religion = true;
            }
            for desc in &cur.belief {
                assert!(
                    desc.religion == 0 || desc.religion == RELIGION_ID_ORGANIZED,
                    "religion id in the provisional set"
                );
            }
        }
        assert!(
            saw_religion,
            "a rich-corpus collective-mind world crystallizes a religion within 50 steps"
        );
    }

    // =================================================================================================
    // The disposition driver is BOUNDED and NON-LAMARCKIAN.
    // =================================================================================================

    #[test]
    fn disposition_rate_is_bounded() {
        // Across every band combination the disposition rate stays within ±DISPOSITION_INFLOW_MAX.
        for &cd in &[
            BeliefIntensity::None,
            BeliefIntensity::Low,
            BeliefIntensity::Moderate,
            BeliefIntensity::High,
        ] {
            for &dg in &[
                BeliefIntensity::None,
                BeliefIntensity::Low,
                BeliefIntensity::Moderate,
                BeliefIntensity::High,
            ] {
                for &rel in &[0u16, RELIGION_ID_ORGANIZED] {
                    let desc = BeliefDescriptor {
                        worldview: [0; BELIEF_DESCRIPTOR_WIDTH],
                        dogmatism: dg,
                        cultural_distance: cd,
                        religion: rel,
                    };
                    let r = disposition_rate(&desc);
                    assert!(
                        (-DISPOSITION_INFLOW_MAX..=DISPOSITION_INFLOW_MAX).contains(&r),
                        "disposition rate {r} out of bounds"
                    );
                }
            }
        }
    }

    #[test]
    fn pronatal_and_ascetic_dispositions_have_opposite_signs() {
        // A pronatal civ (religion + LOW cultural distance) proposes a POSITIVE inflow; an ascetic civ
        // (HIGH cultural distance) a NEGATIVE one.
        let pronatal = BeliefDescriptor {
            worldview: [0; BELIEF_DESCRIPTOR_WIDTH],
            dogmatism: BeliefIntensity::Low,
            cultural_distance: BeliefIntensity::Low,
            religion: RELIGION_ID_ORGANIZED,
        };
        let ascetic = BeliefDescriptor {
            worldview: [0; BELIEF_DESCRIPTOR_WIDTH],
            dogmatism: BeliefIntensity::High,
            cultural_distance: BeliefIntensity::High,
            religion: 0,
        };
        assert!(
            disposition_rate(&pronatal) > 0.0,
            "pronatal ⇒ positive inflow"
        );
        assert!(
            disposition_rate(&ascetic) < 0.0,
            "ascetic ⇒ negative inflow"
        );
    }

    #[test]
    fn propose_fluxes_is_bounded_and_on_the_population_live_arm() {
        // Every proposed disposition flux is on the Population live arm and within bounds. Build a world
        // whose committed belief descriptors carry dispositions (run one step first to populate them).
        let ws = seed_world(3, 2, MindType::Hive, 4);
        let stepped = advance_once(&ws, 0xD15D_0009, 1);
        let fluxes = BeliefEngine::new().propose_fluxes(&stepped, &sub_ctx(0xD15D_0009, 2));
        for f in &fluxes {
            assert_eq!(
                f.arm,
                ArmId::reservoir(Invariant::Population, LIVE_SLOT),
                "disposition flux on the Population live arm"
            );
            assert_eq!(
                f.relative_rate, 0.0,
                "an additive inflow, no rΔt growth term"
            );
            assert!(
                (-DISPOSITION_INFLOW_MAX..=DISPOSITION_INFLOW_MAX).contains(&f.rate),
                "disposition flux rate within bounds"
            );
        }
    }

    #[test]
    fn disposition_never_writes_the_heritable_trait_arena_non_lamarckian() {
        // NON-LAMARCKIAN: Belief NEVER writes the heritable trait distribution. The lineage trait arena
        // (engine-6/Life territory) is byte-UNCHANGED by a Belief step — the disposition is a driver,
        // not a trait write. We compare the WHOLE lineage population arena before/after.
        let ws = seed_world(3, 2, MindType::Hive, 4);
        let before = ws.clone();
        let after = advance_once(&ws, 0x1AA1_0009, 1);
        // The lineage population (the conserved Population arena + its slots) is untouched by Belief.
        assert_eq!(
            before.conserved_arm_magnitudes(),
            after.conserved_arm_magnitudes(),
            "Belief writes no Population / heritable-stock arena (non-Lamarckian + conservation-inert)"
        );
        // The per-cell minds descriptors (the realized-organism traits) are ALSO untouched by Belief.
        assert_eq!(
            before.mind_type, after.mind_type,
            "Belief does not write mind_type (engine-6 territory)"
        );
        assert_eq!(
            before.manipulator_capability, after.manipulator_capability,
            "Belief does not write the manipulator trait"
        );
    }

    // =================================================================================================
    // Conservation: Belief moves NO conserved quantity (conserved_arm_magnitudes byte-identical).
    // =================================================================================================

    #[test]
    fn advance_touches_no_conserved_stock() {
        // Belief writes only NON-conserved belief descriptors; the conserved arm sums are byte-identical
        // before/after the step (Belief moves no quantity — the FROZEN arm-ownership map, L45).
        let before = seed_world(4, 2, MindType::Diffuse, 3);
        let before_arms = before.conserved_arm_magnitudes();
        let after = advance_once(&before, 0xC0_0009, 1);
        let after_arms = after.conserved_arm_magnitudes();
        assert_eq!(before_arms, after_arms, "no conserved quantity moved");
    }

    // =================================================================================================
    // Determinism (NF-1): same seed ⇒ byte-identical belief SoA on repeat.
    // =================================================================================================

    #[test]
    fn advance_is_byte_identical_on_repeat() {
        let ws = seed_world(5, 3, MindType::Hive, 4);
        let a = advance_once(&ws, 0x1234_5678_9ABC_DEF0, 7);
        let b = advance_once(&ws, 0x1234_5678_9ABC_DEF0, 7);
        assert_eq!(a.belief, b.belief, "belief SoA is byte-identical on repeat");
    }

    #[test]
    fn one_cell_civ_draw_does_not_change_another() {
        // AC-P0-04: changing one (cell, civ)'s own corpus (which only feeds its own derivation + its own
        // draw coordinate) does not change another (cell, civ)'s written belief descriptor.
        let build = |cell0_corpus: usize| {
            let mut ws = seed_world(4, 2, MindType::Hive, 3);
            // Rewrite cell 0, civ 0's corpus only.
            if let Some(arena) = ws.knowledge.get_mut(0).map(std::sync::Arc::make_mut) {
                *arena = ages_world::KnowledgeArena::empty();
                for k in 0..cell0_corpus {
                    let _ = arena.nodes.set(k, confirmed_node(k as u16 + 1));
                }
            }
            ws
        };
        let a = advance_once(&build(1), 0xFEED_0009, 3);
        let b = advance_once(&build(4), 0xFEED_0009, 3);
        // index 0 (cell 0, civ 0) may differ; every OTHER (cell, civ) must be byte-identical.
        for idx in 1..a.belief.len() {
            assert_eq!(
                a.belief[idx], b.belief[idx],
                "(cell, civ) index {idx} unchanged by another's corpus"
            );
        }
    }

    // =================================================================================================
    // Totality (NF-7) on degenerate worlds.
    // =================================================================================================

    #[test]
    fn advance_is_total_on_a_no_civ_world() {
        // n_civ == 0 ⇒ the per-(cell, civ) belief SoA is EMPTY ⇒ a total no-op (no panic, no write).
        let ws = WorldState::with_dims(4, 0);
        let next = advance_once(&ws, 7, 1);
        assert!(
            next.belief.is_empty(),
            "no-civ world has an empty belief SoA"
        );
        // And no disposition flux is proposed.
        let fluxes = BeliefEngine::new().propose_fluxes(&ws, &sub_ctx(7, 1));
        assert!(
            fluxes.is_empty(),
            "no-civ world proposes no disposition flux"
        );
    }

    #[test]
    fn advance_is_total_on_a_zero_cell_world() {
        let ws = WorldState::with_dims(0, 2);
        let next = advance_once(&ws, 9, 1);
        assert!(
            next.belief.is_empty(),
            "zero-cell world has an empty belief SoA"
        );
    }

    #[test]
    fn advance_is_total_on_empty_knowledge() {
        // A multi-civ world with EMPTY knowledge arenas (no published corpus): Belief still writes the
        // entertainment floor (a cognizing mind entertains a base worldview), no panic, no religion.
        let ws = seed_world(2, 2, MindType::Solitary, 0);
        let next = advance_once(&ws, 11, 1);
        for desc in &next.belief {
            assert_eq!(desc.religion, 0, "no corpus ⇒ no religion");
            assert_eq!(
                desc.worldview[0], 1,
                "the entertainment floor is written even with no corpus"
            );
        }
    }

    #[test]
    fn pre_cognitive_world_writes_no_worldview() {
        // A world with NO minds (MindType::None everywhere): the entertainment floor is absent (a
        // pre-cognitive cell entertains no worldview) ⇒ all-zero worldview, no religion.
        let ws = seed_world(2, 2, MindType::None, 3);
        let next = advance_once(&ws, 13, 1);
        for desc in &next.belief {
            assert_eq!(
                desc.worldview, [0; BELIEF_DESCRIPTOR_WIDTH],
                "a pre-cognitive cell entertains no worldview"
            );
            assert_eq!(desc.religion, 0);
        }
    }

    // =================================================================================================
    // DYNAMIC dogmatism (F-M5-7): the leaky accumulator + its derived level + the NON-ATTRACTOR property.
    // =================================================================================================

    /// A strong inherited-myth descriptor (the durable existential-threat carrier — a SUSTAINED rise
    /// driver for the dogmatism accumulator).
    fn threat_inheritance() -> InheritanceDescriptor {
        InheritanceDescriptor {
            partition: [0; ages_world::MYTH_INHERITANCE_WIDTH],
            mythologize: MythTag::High,
            corrupt: MythTag::None,
            unease: MythTag::High,
        }
    }

    #[test]
    fn dogmatism_non_attractor_invariant_holds() {
        // THE NON-ATTRACTOR INVARIANT (F-M5-7): the bounded complacency relief is STRICTLY LESS than the
        // minimum sustained rise, so it can never overpower a sustained-threat / past-success rise. This
        // is the structural guarantee that the long-lived stable belief-flexible trajectory is NOT an
        // attractor. A regression that weakened the invariant (relief >= rise) would silently let
        // dogmatism relax back to flexible under sustained pressure — this pins it.
        const {
            assert!(
                COMPLACENCY_RELIEF_MAX < SUSTAINED_RISE_MIN,
                "complacency relief must be < the sustained rise minimum — the non-attractor invariant"
            );
        }
    }

    #[test]
    fn sustained_threat_is_not_overpowered_by_complacency_relief() {
        // The CHECKABLE non-attractor PROPERTY: under a SUSTAINED driver (a repeated inherited threat),
        // the accumulator rises monotonically toward the ceiling even when EVERY complacency-relief
        // pre-condition (culturally central + a high per-capita surplus) is simultaneously present — the
        // bounded relief cannot pull it back. Dogmatism does NOT relax to flexible under sustained
        // pressure. We drive the accumulator from genesis (0) and assert each step is non-decreasing and
        // eventually saturates at the ceiling.
        let inheritance = threat_inheritance(); // a sustained repeated-threat rise driver
        let mut acc = 0u8;
        let mut climbed = false;
        for _ in 0..(DOGMATISM_ACCUMULATOR_MAX as usize + 4) {
            let next = advance_dogmatism(
                acc,
                MindType::Solitary, // no extra stability rise — isolate the threat driver
                0,                  // secular: no past-success rise either, ONLY the threat
                BeliefIntensity::None, // culturally central — a relief pre-condition...
                0,                  // no corpus
                &inheritance,
                DriverBand::High, // ...and a high per-capita surplus — the OTHER relief pre-condition
                false,            // no discrediting shock
            );
            // Non-attractor: with a sustained driver present, the accumulator NEVER falls (relief is
            // gated off by `sustained_pressure`, and even if it fired it could not overpower the rise).
            assert!(
                next >= acc,
                "a sustained threat must not let the accumulator fall (got {next} < {acc})"
            );
            if next > acc {
                climbed = true;
            }
            acc = next;
        }
        assert!(
            climbed,
            "the sustained threat must drive the accumulator UP from genesis"
        );
        assert_eq!(
            acc, DOGMATISM_ACCUMULATOR_MAX,
            "under sustained pressure the accumulator saturates at the ceiling (a stable flexible \
             trajectory is NOT an attractor)"
        );
        // The DERIVED level at the ceiling is the most dogmatic band (it did not relax to flexible).
        assert_eq!(
            dogmatism_level(acc),
            BeliefIntensity::High,
            "a saturated accumulator derives the High dogmatism band"
        );
    }

    #[test]
    fn discrediting_shock_can_reduce_dogmatism_but_complacency_alone_is_bounded() {
        // A discrediting shock (an ACUTE fall) CAN reduce dogmatism (it is what relaxes a hardened creed).
        let high = DOGMATISM_ACCUMULATOR_MAX;
        let after_shock = advance_dogmatism(
            high,
            MindType::Solitary,
            0,
            BeliefIntensity::Moderate,
            0,
            &InheritanceDescriptor::EMPTY, // no sustained driver
            DriverBand::None,
            true, // a discrediting shock
        );
        assert!(
            after_shock < high,
            "a discrediting shock reduces dogmatism (got {after_shock} !< {high})"
        );
        // Absent any sustained driver, a well-provisioned culturally-central civ relaxes by the BOUNDED
        // complacency relief — at most COMPLACENCY_RELIEF_MAX per step (a small, slow leak).
        let after_relief = advance_dogmatism(
            high,
            MindType::Solitary,
            0,
            BeliefIntensity::None,
            0,
            &InheritanceDescriptor::EMPTY,
            DriverBand::High, // well-provisioned + culturally central ⇒ complacency relief fires
            false,
        );
        assert_eq!(
            high - after_relief,
            COMPLACENCY_RELIEF_MAX,
            "complacency relief falls by exactly the bounded amount"
        );
    }

    #[test]
    fn advance_dogmatism_is_rate_bounded_and_in_range() {
        // Every per-step change is rate-bounded to ±DOGMATISM_STEP_MAX and the result stays in range
        // [0, DOGMATISM_ACCUMULATOR_MAX] (NF-3) for every accumulator value × every driver combination.
        for prev in 0..=DOGMATISM_ACCUMULATOR_MAX {
            for &mind in &[
                MindType::None,
                MindType::Solitary,
                MindType::Hive,
                MindType::Diffuse,
            ] {
                for &rel in &[0u16, RELIGION_ID_ORGANIZED] {
                    for &shock in &[false, true] {
                        for &inh in &[InheritanceDescriptor::EMPTY, threat_inheritance()] {
                            let next = advance_dogmatism(
                                prev,
                                mind,
                                rel,
                                BeliefIntensity::Low,
                                4,
                                &inh,
                                DriverBand::High,
                                shock,
                            );
                            assert!(
                                next <= DOGMATISM_ACCUMULATOR_MAX,
                                "accumulator within the cap (NF-3)"
                            );
                            assert!(
                                prev.abs_diff(next) <= DOGMATISM_STEP_MAX,
                                "per-step change {} > rate bound {DOGMATISM_STEP_MAX}",
                                prev.abs_diff(next)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn advance_dogmatism_is_deterministic() {
        // Determinism (NF-1): identical inputs ⇒ an identical accumulator (a pure function of committed
        // proxies — no hidden state, no draw).
        let inh = threat_inheritance();
        let a = advance_dogmatism(
            3,
            MindType::Hive,
            RELIGION_ID_ORGANIZED,
            BeliefIntensity::Moderate,
            2,
            &inh,
            DriverBand::Low,
            false,
        );
        let b = advance_dogmatism(
            3,
            MindType::Hive,
            RELIGION_ID_ORGANIZED,
            BeliefIntensity::Moderate,
            2,
            &inh,
            DriverBand::Low,
            false,
        );
        assert_eq!(a, b, "advance_dogmatism is a pure deterministic function");
    }

    #[test]
    fn dogmatism_level_is_monotone_and_genesis_neutral() {
        // The derived LEVEL is monotone non-decreasing in the accumulator, and a genesis (0) accumulator
        // derives the neutral None band (genesis-neutral).
        assert_eq!(
            dogmatism_level(0),
            BeliefIntensity::None,
            "a genesis (0) accumulator is neutral"
        );
        let mut last = dogmatism_level(0);
        for acc in 0..=DOGMATISM_ACCUMULATOR_MAX {
            let lvl = dogmatism_level(acc);
            assert!(
                intensity_weight(lvl) >= intensity_weight(last),
                "dogmatism level is monotone non-decreasing in the accumulator"
            );
            last = lvl;
        }
    }

    // =================================================================================================
    // The disposition-driver WRITE (F-M5-1): bounded within the band, NON-Lamarckian, self-damping on
    // per-capita surplus, genesis-neutral — written into the `belief_disposition` DRIVER SoA.
    // =================================================================================================

    #[test]
    fn disposition_band_is_genesis_neutral_for_a_secular_central_civ() {
        // A secular, culturally-central, non-dogmatic civ writes the neutral DriverBand::None — byte-
        // identical to the genesis default (genesis-neutral: no disposition with no creed).
        let band = disposition_band(
            BeliefIntensity::None, // dogmatism
            BeliefIntensity::None, // cultural distance
            0,                     // secular
            DriverBand::None,      // no surplus signal
        );
        assert_eq!(
            band,
            DriverBand::None,
            "a secular, central, non-dogmatic civ has the genesis-neutral disposition"
        );
    }

    #[test]
    fn disposition_band_self_damps_on_per_capita_surplus() {
        // SELF-DAMPING (F-M5-1): a well-provisioned people (a high per-capita surplus) pushes births
        // LESS, so a Moderate/High surplus damps the pronatal band one notch toward neutral relative to
        // the same creed under a low / no surplus. (A pronatal civ = a crystallized religion + a
        // culturally-central worldview.)
        let low_surplus = disposition_band(
            BeliefIntensity::Low,
            BeliefIntensity::None,
            RELIGION_ID_ORGANIZED,
            DriverBand::Low, // a low surplus leaves the base band intact
        );
        let high_surplus = disposition_band(
            BeliefIntensity::Low,
            BeliefIntensity::None,
            RELIGION_ID_ORGANIZED,
            DriverBand::High, // a high surplus damps one notch
        );
        assert_eq!(
            low_surplus,
            DriverBand::Moderate,
            "an undamped pronatal creed proposes the Moderate band"
        );
        assert_eq!(
            high_surplus,
            DriverBand::Low,
            "a high per-capita surplus self-damps the pronatal band one notch"
        );
    }

    #[test]
    fn disposition_band_ascetic_creed_is_neutral() {
        // An ASCETIC pull (HIGH cultural distance OR HIGH dogmatism — withdrawal from worldly
        // reproduction) suppresses the disposition to the neutral floor, even with a religion present.
        let ascetic_cd = disposition_band(
            BeliefIntensity::Low,
            BeliefIntensity::High, // high cultural distance ⇒ ascetic
            RELIGION_ID_ORGANIZED,
            DriverBand::None,
        );
        let ascetic_dg = disposition_band(
            BeliefIntensity::High, // high dogmatism ⇒ ascetic
            BeliefIntensity::Low,
            RELIGION_ID_ORGANIZED,
            DriverBand::None,
        );
        assert_eq!(
            ascetic_cd,
            DriverBand::None,
            "high cultural distance ⇒ no pronatal nudge"
        );
        assert_eq!(
            ascetic_dg,
            DriverBand::None,
            "high dogmatism ⇒ no pronatal nudge"
        );
    }

    #[test]
    fn advance_writes_the_disposition_driver_genesis_neutral_and_bounded() {
        // The WRITE half: a Belief step writes the per-(cell, civ) `belief_disposition` DRIVER SoA. The
        // genesis SoA is all-None; after a step every written band is a valid (bounded) DriverBand, and a
        // secular pre-cognitive control world stays genesis-neutral (all None).
        let ws = seed_world(3, 2, MindType::Hive, 4);
        assert!(
            ws.belief_disposition.iter().all(|&b| b == DriverBand::None),
            "genesis belief_disposition SoA is all-None"
        );
        assert!(
            ws.dogmatism_accumulator.iter().all(|&a| a == 0),
            "genesis dogmatism_accumulator SoA is all-zero"
        );
        let next = advance_once(&ws, 0xD15B_0009, 1);
        // The disposition SoA is written and every band is a valid bounded DriverBand (closed enum).
        assert_eq!(
            next.belief_disposition.len(),
            ws.belief_disposition.len(),
            "the disposition SoA keeps its per-(cell, civ) length"
        );
        for &b in &next.belief_disposition {
            assert!(
                matches!(
                    b,
                    DriverBand::None | DriverBand::Low | DriverBand::Moderate | DriverBand::High
                ),
                "every disposition band is a valid bounded DriverBand"
            );
        }
        // The accumulator stays within range (NF-3) after a real step.
        for &a in &next.dogmatism_accumulator {
            assert!(
                a <= DOGMATISM_ACCUMULATOR_MAX,
                "accumulator within cap after a step"
            );
        }

        // A secular, pre-cognitive world (no mind, no corpus) writes NO disposition (genesis-neutral).
        let secular = seed_world(2, 2, MindType::None, 0);
        let stepped = advance_once(&secular, 0xD15B_000A, 1);
        assert!(
            stepped
                .belief_disposition
                .iter()
                .all(|&b| b == DriverBand::None),
            "a secular pre-cognitive world stays at the genesis-neutral disposition"
        );
    }

    #[test]
    fn dogmatism_accumulator_is_byte_identical_on_repeat() {
        // Determinism over the full advance: same seed ⇒ a byte-identical dogmatism accumulator SoA.
        let mut ws = seed_world(3, 2, MindType::Hive, 4);
        seed_inheritance(&mut ws, MythTag::High, MythTag::High);
        // Drive several steps so the accumulator climbs off genesis (gives the test teeth).
        let mut a = ws.clone();
        let mut b = ws.clone();
        for t in 0..8u64 {
            a = advance_once(&a, 0xACC0_0009, t + 1);
            b = advance_once(&b, 0xACC0_0009, t + 1);
        }
        assert_eq!(
            a.dogmatism_accumulator, b.dogmatism_accumulator,
            "the dogmatism accumulator SoA is byte-identical on repeat (determinism, NF-1)"
        );
        assert!(
            a.dogmatism_accumulator.iter().any(|&x| x > 0),
            "the sustained inherited threat drove the accumulator off genesis"
        );
    }

    #[test]
    fn per_capita_surplus_band_is_total_and_neutral_on_degenerate_cells() {
        // Totality (NF-7): an out-of-range cell, a zero-GPP cell, and a zero-population cell all return
        // the neutral DriverBand::None (no surplus signal) — never a panic, never a divide-by-zero.
        let ws = seed_world(2, 2, MindType::Hive, 1); // genesis gpp / population are 0
        assert_eq!(
            per_capita_surplus_band(&ws, 999),
            DriverBand::None,
            "an out-of-range cell yields the neutral band"
        );
        assert_eq!(
            per_capita_surplus_band(&ws, 0),
            DriverBand::None,
            "a zero-gpp / zero-population cell yields the neutral band"
        );
    }

    // =================================================================================================
    // M5-DEEPEN mutation HARDENING (belief.rs delta-mutants). BOUNDARY + EXACT-VALUE edge-sweeps that
    // pin every band classifier at its verbatim expected band so an operator / boundary swap flips the
    // result. The deepened logic is ARITHMETIC feeding COARSE enum BANDS — properties asserted away from
    // boundaries survive the swaps; these tests sit ON the boundaries (and just-inside / just-outside).
    // =================================================================================================

    /// Build a 1×1 world with a `Diffuse` mind and `corpus` confirmed worldview nodes, then seed the
    /// PREV dogmatism accumulator + PREV belief religion (the two `prev`-read drivers the line-326
    /// `discrediting_shock` predicate combines). gpp stays genesis-0 (surplus None — no relief / damp
    /// interference). Returns the world to feed `advance_once`.
    fn shock_prev_world(corpus: usize, prev_acc: u8, prev_religion: u16) -> WorldState {
        let mut ws = seed_world(1, 1, MindType::Diffuse, corpus);
        ws.dogmatism_accumulator[0] = prev_acc;
        ws.belief[0] = BeliefDescriptor {
            worldview: [0; BELIEF_DESCRIPTOR_WIDTH],
            dogmatism: BeliefIntensity::None,
            cultural_distance: BeliefIntensity::None,
            religion: prev_religion,
        };
        ws
    }

    // -- `advance` line 326: `discrediting_shock = emerged && prev_desc.religion == 0 && prev_acc > 0` --
    // Seeds: at 1×1 Diffuse corpus=1 (hazard 0.3125), draw seed 0 ⇒ emerged=true (0.196 < 0.3125),
    // draw seed 1 ⇒ emerged=false (0.976). corpus<2 keeps the NEW religion 0 (no past-success rise), so
    // the ONLY accumulator driver is the shock fall (DISCREDIT_SHOCK_DROP = 2). The committed
    // `dogmatism_accumulator[0]` is the observable: shock fires ⇒ prev_acc − 2; no shock ⇒ prev_acc.

    #[test]
    fn advance_shock_predicate_first_conjunction_binds_on_emerged() {
        // col 50/72/77: `emerged && religion==0 && prev_acc>0`. With emerged=FALSE but the rest TRUE,
        // the REAL predicate is false (no shock) ⇒ the accumulator HOLDS at 8. A `&& → ||` swap (either
        // conjunction) would let the (true) rest fire the shock ⇒ 6; a `religion == 0 → != 0` swap is
        // covered by the emerged-true companion below. Pin the verbatim no-shock outcome.
        let prev = shock_prev_world(1, 8, 0); // emerged=false via seed 1, secular prev, prev_acc>0
        let next = advance_once(&prev, 1, 1);
        assert_eq!(
            next.dogmatism_accumulator[0], 8,
            "emerged=false ⇒ no discrediting shock ⇒ accumulator unchanged (kills `&&→||` on line 326)"
        );
    }

    #[test]
    fn advance_shock_predicate_fires_when_all_terms_hold() {
        // The shock FIRES: emerged=true (seed 0), prev secular (religion==0), prev_acc=8 > 0 ⇒ a
        // DISCREDIT_SHOCK_DROP fall ⇒ 8 − 2 = 6. This is the positive control AND the killer for the
        // `prev_desc.religion == 0 → != 0` swap (col 72): under `!= 0`, a secular prev fails the term,
        // the shock would NOT fire, and the accumulator would HOLD at 8.
        let prev = shock_prev_world(1, 8, 0); // emerged=true via seed 0
        let next = advance_once(&prev, 0, 1);
        assert_eq!(
            next.dogmatism_accumulator[0], 6,
            "all shock terms hold ⇒ accumulator drops by DISCREDIT_SHOCK_DROP (kills `==→!=` on line 326)"
        );
    }

    #[test]
    fn advance_shock_predicate_binds_on_prev_acc_strictly_positive() {
        // col 89: `prev_acc > 0`. With prev_acc = 2 (> 0 TRUE, == 0 FALSE), emerged=true + secular prev,
        // the REAL shock fires ⇒ 2 − 2 = 0. A `> → ==` swap makes `2 == 0` FALSE ⇒ no shock ⇒ the
        // accumulator would HOLD at 2. Pin the verbatim shock-fired 0.
        let prev = shock_prev_world(1, 2, 0); // emerged=true via seed 0
        let next = advance_once(&prev, 0, 1);
        assert_eq!(
            next.dogmatism_accumulator[0], 0,
            "prev_acc>0 ⇒ shock fires and drops the small accumulator to 0 (kills `>→==` on line 326)"
        );
    }

    // -- `dogmatism_level` (DOGMATISM_ACCUMULATOR_MAX = 16 ⇒ q = 16/4 = 4): exact band edges. --
    // Bands: acc==0 ⇒ None, 1..=q ⇒ Low, q+1..=2q ⇒ Moderate, else High.

    #[test]
    fn dogmatism_level_band_edges_are_exact() {
        // Pin the quartered accumulator range AT every band edge AND just-inside/outside so the band
        // math operator swaps flip a result. With q = 4: Low spans 1..=4, Moderate 5..=8, High 9..=16.
        // q = DOGMATISM_ACCUMULATOR_MAX / 4 = 16 / 4 = 4. A `/ → %` swap (line 747) gives 16 % 4 = 0,
        // collapsing every nonzero acc to High — `dogmatism_level(4) == Low` and `(8) == Moderate` kill it.
        assert_eq!(
            dogmatism_level(0),
            BeliefIntensity::None,
            "acc 0 ⇒ None (genesis-neutral)"
        );
        assert_eq!(
            dogmatism_level(1),
            BeliefIntensity::Low,
            "acc 1 ⇒ Low (just inside Low)"
        );
        // acc == q (4): the inclusive top of Low. `acc <= q` true ⇒ Low. (A `/ → %` swap ⇒ q = 0 ⇒ High.)
        assert_eq!(
            dogmatism_level(4),
            BeliefIntensity::Low,
            "acc == q ⇒ Low (top of Low band)"
        );
        // acc == q+1 (5): the bottom of Moderate. `acc <= q` false, `acc <= 2q` true ⇒ Moderate.
        assert_eq!(
            dogmatism_level(5),
            BeliefIntensity::Moderate,
            "acc q+1 ⇒ Moderate (bottom of band)"
        );
        // acc == 2q (8): the inclusive top of Moderate. A `2 * q → 2 + q` swap (line 752) ⇒ 2+4 = 6, so
        // acc 7,8 would fall to High; a `2 * q → 2 / q` swap ⇒ 2/4 = 0, so acc 6 would fall to High.
        assert_eq!(
            dogmatism_level(6),
            BeliefIntensity::Moderate,
            "acc 6 ⇒ Moderate (kills `2*q→2/q`)"
        );
        assert_eq!(
            dogmatism_level(7),
            BeliefIntensity::Moderate,
            "acc 7 ⇒ Moderate (kills `2*q→2+q`)"
        );
        assert_eq!(
            dogmatism_level(8),
            BeliefIntensity::Moderate,
            "acc == 2q ⇒ Moderate (top of band)"
        );
        // acc == 2q+1 (9): the bottom of High.
        assert_eq!(
            dogmatism_level(9),
            BeliefIntensity::High,
            "acc 2q+1 ⇒ High (bottom of High band)"
        );
        assert_eq!(
            dogmatism_level(DOGMATISM_ACCUMULATOR_MAX),
            BeliefIntensity::High,
            "acc max ⇒ High"
        );
    }

    // -- `advance_dogmatism` boolean / step-arithmetic mutants. --

    #[test]
    fn advance_dogmatism_past_success_requires_religion_and_broad_corpus() {
        // line 701: `past_success = religion != 0 && corpus >= RELIGION_KNOWLEDGE_THRESHOLD`.
        // past_success ⇒ a SUSTAINED_RISE_MIN (2) rise. Construct cases where each term is the BINDING
        // one so `&&→||`, `!=→==`, `>=→<` each flip the outcome. Inputs use a Solitary mind (no stability
        // rise), no inheritance (no threat rise), surplus None (no relief / damp) ⇒ the ONLY rise is the
        // past-success term, so the accumulator delta is exactly 0 (no rise) or +SUSTAINED_RISE_MIN.
        let none = InheritanceDescriptor::EMPTY;
        let ad = |religion: u16, corpus: usize| {
            advance_dogmatism(
                4,
                MindType::Solitary,
                religion,
                BeliefIntensity::None,
                corpus,
                &none,
                DriverBand::None,
                false,
            )
        };
        // Both terms hold ⇒ past_success ⇒ rise SUSTAINED_RISE_MIN ⇒ 4 + 2 = 6.
        assert_eq!(
            ad(RELIGION_ID_ORGANIZED, 2),
            4 + SUSTAINED_RISE_MIN,
            "religion + broad corpus ⇒ rise"
        );
        // religion == 0 ⇒ past_success false ⇒ NO rise ⇒ stays 4. A `!=→==` swap (col 33) would read
        // `0 == 0` true and (with corpus≥2) fire the rise ⇒ 6; a `&&→||` swap (col 38) would fire on the
        // corpus term alone ⇒ 6. Pinning 4 here kills BOTH.
        assert_eq!(
            ad(0, 2),
            4,
            "secular ⇒ no past-success rise (kills `!=→==` and `&&→||` on line 701)"
        );
        // corpus 1 < RELIGION_KNOWLEDGE_THRESHOLD (2) ⇒ past_success false ⇒ stays 4. A `>=→<` swap
        // (col 48) would read `1 < 2` true and fire the rise ⇒ 6; a `&&→||` swap fires on religion alone.
        assert_eq!(
            ad(RELIGION_ID_ORGANIZED, 1),
            4,
            "narrow corpus ⇒ no rise (kills `>=→<` and `&&→||`)"
        );
        // The `>=` boundary: corpus exactly at the threshold fires; one below does not (already pinned).
        assert_eq!(
            ad(RELIGION_ID_ORGANIZED, RELIGION_KNOWLEDGE_THRESHOLD),
            6,
            "corpus == threshold fires"
        );
    }

    #[test]
    fn advance_dogmatism_complacency_relief_gate_binds_on_each_term() {
        // lines 715/716/720: the relief fires ONLY when `!sustained_pressure && cultural∈{None,Low}
        // && surplus∈{Moderate,High}`. Each term is made the BINDING one so a `&&→||` swap (lines 716,
        // 720) flips the result. Relief = COMPLACENCY_RELIEF_MAX (1); no other driver is active, so the
        // accumulator either holds (no relief) or drops by exactly 1.
        let none = InheritanceDescriptor::EMPTY;
        let ad = |cd: BeliefIntensity, surplus: DriverBand| {
            advance_dogmatism(8, MindType::Solitary, 0, cd, 0, &none, surplus, false)
        };
        // All relief pre-conditions hold ⇒ relief fires ⇒ 8 − COMPLACENCY_RELIEF_MAX = 7.
        assert_eq!(
            ad(BeliefIntensity::Low, DriverBand::Moderate),
            8 - COMPLACENCY_RELIEF_MAX,
            "relief fires"
        );
        // surplus None: the surplus term is FALSE ⇒ no relief ⇒ holds at 8. A `&&→||` swap on line 720
        // would fire the relief on the (true) cultural term alone ⇒ 7. Pinning 8 kills it.
        assert_eq!(
            ad(BeliefIntensity::Low, DriverBand::None),
            8,
            "no surplus ⇒ no relief (kills `&&→||` 720)"
        );
        // cultural High: the cultural term is FALSE ⇒ no relief ⇒ holds at 8. A `&&→||` swap on line 716
        // would fire the relief on the (true) surplus term alone ⇒ 7. Pinning 8 kills it.
        assert_eq!(
            ad(BeliefIntensity::High, DriverBand::High),
            8,
            "high cultural ⇒ no relief (kills `&&→||` 716)"
        );
        // line 709: `sustained_pressure = threat_present || past_success`. A `||→&&` swap requires BOTH
        // for the gate; with a sustained THREAT (rise 2) present but no past-success, the REAL relief is
        // gated OFF (sustained_pressure true) and the threat rise wins ⇒ 8 + 2 saturates near ceiling.
        // Under `||→&&`, sustained_pressure would be FALSE (only one driver), un-gating the relief — but
        // the rise still dominates; covered structurally below via the rise-driven outcome.
    }

    #[test]
    fn advance_dogmatism_sustained_pressure_disjunction_gates_relief() {
        // line 709 `threat_present || past_success`: with a sustained THREAT present and EVERY relief
        // pre-condition simultaneously satisfied, the REAL net change is the threat rise (relief gated
        // OFF) ⇒ +SUSTAINED_RISE_MIN. Pin the exact post-step accumulator: 4 + 2 = 6 (well below the
        // ceiling so the rise is observable, not masked by saturation). A `||→&&` swap would set
        // sustained_pressure FALSE (only the threat driver fires, not past-success), UN-gating the
        // complacency relief; but the relief (1) cannot overpower the threat rise (2), so the net would
        // be 4 + (2 − 1) ... no — relief and rise both feed the net `rise - fall`: real rise=2 fall=0 ⇒ 6;
        // mutant rise=2 fall=1 ⇒ 4 + 1 = 5. The exact value 6 distinguishes them.
        let threat = threat_inheritance();
        let real = advance_dogmatism(
            4,
            MindType::Solitary,
            0,
            BeliefIntensity::None,
            0,
            &threat,
            DriverBand::High,
            false,
        );
        assert_eq!(
            real, 4 + SUSTAINED_RISE_MIN,
            "a sustained threat gates the relief OFF ⇒ net = +rise only (kills `||→&&` on line 709)"
        );
    }

    #[test]
    fn advance_dogmatism_step_arithmetic_is_subtraction_not_addition() {
        // lines 734 / 737: the rate-bounded step is `(rise - fall)` / `(fall - rise)`. A `- → +` swap
        // would compute `rise + fall`, inflating the step. Construct cases where rise and fall are both
        // nonzero so the sign of the swap is observable in the EXACT post-step accumulator.
        let threat = threat_inheritance(); // threat rise = SUSTAINED_RISE_MIN (2)
                                           // line 734 (rise >= fall branch): a Hive stability rise (1) + threat rise (2) = rise 3, with a
                                           // discrediting-shock fall (2). rise(3) >= fall(2) ⇒ step = min(3 − 2, DOGMATISM_STEP_MAX) =
                                           // min(1, 2) = 1 ⇒ 4 + 1 = 5. A `- → +` swap ⇒ min(3 + 2, 2) = 2 ⇒ 4 + 2 = 6. Pin 5.
        let rise_branch = advance_dogmatism(
            4,
            MindType::Hive,
            0,
            BeliefIntensity::None,
            0,
            &threat,
            DriverBand::None,
            true,
        );
        assert_eq!(
            rise_branch, 5,
            "rise>=fall branch: step = (rise − fall) clamped (kills `- → +` on line 734)"
        );
        // line 737 (fall > rise branch): no rise (Solitary, secular, no inheritance) but a discrediting
        // shock fall (2). rise(0) < fall(2) ⇒ step = min(2 − 0, 2) = 2 ⇒ 8 − 2 = 6. A `- → +` swap ⇒
        // min(2 + 0, 2) = 2 here (masked at these values) — so drive rise to 1 (Hive) to separate them:
        // with a Hive (rise 1) + shock fall (2): rise(1) < fall(2) ⇒ step = min(2 − 1, 2) = 1 ⇒ 8 − 1 = 7.
        // A `- → +` swap ⇒ min(2 + 1, 2) = 2 ⇒ 8 − 2 = 6. Pin 7.
        let none = InheritanceDescriptor::EMPTY;
        let fall_branch = advance_dogmatism(
            8,
            MindType::Hive,
            0,
            BeliefIntensity::None,
            0,
            &none,
            DriverBand::None,
            true,
        );
        assert_eq!(
            fall_branch, 7,
            "fall>rise branch: step = (fall − rise) clamped (kills `- → +` on line 737)"
        );
    }

    // -- `per_capita_surplus_band` cross-multiplied band edges + finite/positive guards. --
    // Use pop = 10.0 so the edges land at gpp = 40 (High), 20 (Moderate), 10 (Low). Set gpp via the
    // pub `gpp` Vec and the standing population via `seed_lineage_population` (dev-only test ctor).

    /// A 1-cell world with the given `gpp` and a single standing-population slot of `pop` (the two reads
    /// `per_capita_surplus_band` cross-multiplies). Other cells/slots stay genesis-zero.
    fn surplus_world(gpp: f64, pop: f64) -> WorldState {
        let mut ws = WorldState::with_dims(1, 1);
        ws.gpp[0] = gpp;
        assert!(
            ws.seed_lineage_population(0, 0, pop),
            "seed population slot"
        );
        ws
    }

    #[test]
    fn per_capita_surplus_band_edges_are_exact() {
        // pop = 10 ⇒ edges at gpp = 40 / 20 / 10. Pin each band AT its edge AND just-above so a
        // `> → ==` / `> → <` / `> → >=` swap (lines 630/632/634) and a `* → +` / `* → /` swap
        // (the cross-multiplied RHS) flips the result.

        // -- High edge (line 630: `gpp > 4.0 * pop` ⇒ 40). --
        // gpp == 40 (== edge): `40 > 40` FALSE ⇒ falls to Moderate. A `> → >=` swap ⇒ `40 >= 40` TRUE ⇒
        // High; a `> → ==` swap ⇒ `40 == 40` TRUE ⇒ High. Pinning Moderate kills both.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(40.0, 10.0), 0),
            DriverBand::Moderate,
            "gpp == 4·pop ⇒ Moderate (strict `>`, kills `>→>=` and `>→==` on line 630)"
        );
        // gpp just above 40 ⇒ High. A `> → <` swap ⇒ `50 < 40` FALSE ⇒ Moderate. A `* → +` swap ⇒
        // `4 + 10 = 14`, so a mid-band gpp would read High; covered by the 30.0 case below.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(50.0, 10.0), 0),
            DriverBand::High,
            "gpp > 4·pop ⇒ High (kills `>→<` on line 630)"
        );
        // gpp = 30 (Moderate band): real `30 > 40` FALSE ⇒ Moderate. A `* → +` swap ⇒ `4 + 10 = 14`,
        // `30 > 14` TRUE ⇒ High; a `* → /` swap ⇒ `4 / 10 = 0.4`, `30 > 0.4` TRUE ⇒ High. Pin Moderate.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(30.0, 10.0), 0),
            DriverBand::Moderate,
            "gpp 30, pop 10 ⇒ Moderate (kills `*→+` and `*→/` on line 630)"
        );

        // -- Moderate edge (line 632: `gpp > 2.0 * pop` ⇒ 20). --
        // gpp == 20 (== edge): `20 > 20` FALSE ⇒ Low. `> → >=`/`> → ==` ⇒ Moderate. Pin Low.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(20.0, 10.0), 0),
            DriverBand::Low,
            "gpp == 2·pop ⇒ Low (strict `>`, kills `>→>=` and `>→==` on line 632)"
        );
        // gpp = 15 (Low band): real `15 > 20` FALSE ⇒ Low. A `> → <` swap ⇒ `15 < 20` TRUE ⇒ Moderate;
        // a `* → +` swap ⇒ `2 + 10 = 12`, `15 > 12` TRUE ⇒ Moderate; a `* → /` swap ⇒ `2 / 10 = 0.2`,
        // `15 > 0.2` TRUE ⇒ Moderate. Pin Low — kills all three.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(15.0, 10.0), 0),
            DriverBand::Low,
            "gpp 15, pop 10 ⇒ Low (kills `>→<`, `*→+`, `*→/` on line 632)"
        );
        // gpp just above 20 ⇒ Moderate (positive control for the strict edge).
        assert_eq!(
            per_capita_surplus_band(&surplus_world(25.0, 10.0), 0),
            DriverBand::Moderate,
            "gpp > 2·pop ⇒ Moderate"
        );

        // -- Low edge (line 634: `gpp > pop` ⇒ 10). --
        // gpp == 10 (== edge): `10 > 10` FALSE ⇒ None. `> → >=`/`> → ==` ⇒ Low. Pin None.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(10.0, 10.0), 0),
            DriverBand::None,
            "gpp == pop ⇒ None (strict `>`, kills `>→>=` and `>→==` on line 634)"
        );
        // gpp = 5 (below pop): real `5 > 10` FALSE ⇒ None. A `> → <` swap ⇒ `5 < 10` TRUE ⇒ Low. Pin None.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(5.0, 10.0), 0),
            DriverBand::None,
            "gpp < pop ⇒ None (kills `>→<` on line 634)"
        );
        // gpp just above pop ⇒ Low (positive control).
        assert_eq!(
            per_capita_surplus_band(&surplus_world(11.0, 10.0), 0),
            DriverBand::Low,
            "gpp > pop ⇒ Low"
        );
    }

    #[test]
    fn per_capita_surplus_band_finite_and_positive_guards() {
        // line 615: `!gpp.is_finite() || gpp <= 0.0` ⇒ None. line 623: `!pop.is_finite() || pop <= 0.0`
        // ⇒ None. Construct inputs where each guard term is the BINDING one.

        // A valid positive (gpp, pop) reaches a real band — the control the `delete !` / `<= → >` swaps
        // would corrupt: a `delete !` on line 615 ⇒ `gpp.is_finite()` TRUE ⇒ returns None; a `<= → >`
        // swap ⇒ `gpp > 0.0` TRUE ⇒ returns None. Pinning a NON-None band (Moderate) kills both.
        assert_eq!(per_capita_surplus_band(&surplus_world(30.0, 10.0), 0), DriverBand::Moderate,
            "a finite positive gpp/pop reaches a band (kills `delete !` and `<=→>` on lines 615/623)");

        // line 615 `|| → &&`: `!gpp.is_finite() && gpp <= 0.0`. An INFINITE gpp: real `!finite` TRUE ⇒
        // None. Under `&&`: `!finite(T) && (inf <= 0 = F)` = FALSE ⇒ proceeds, and `inf > 4·pop` is TRUE
        // ⇒ High. So a +∞ gpp distinguishes them: real None, mutant High. Pin None.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(f64::INFINITY, 10.0), 0),
            DriverBand::None,
            "non-finite gpp ⇒ None (kills `||→&&` on line 615 — masking-aware via +∞)"
        );

        // line 623 `|| → &&`: `!pop.is_finite() && pop <= 0.0`. A POSITIVE gpp with ZERO pop: real
        // `pop <= 0.0` TRUE ⇒ None. Under `&&`: `!finite(F) && ...` = FALSE ⇒ proceeds, and with pop = 0
        // every `gpp > k·0` reduces to `gpp > 0` ⇒ TRUE ⇒ High. So gpp 30 / pop 0 distinguishes them:
        // real None, mutant High. Pin None.
        assert_eq!(
            per_capita_surplus_band(&surplus_world(30.0, 0.0), 0),
            DriverBand::None,
            "zero population ⇒ None (kills `||→&&` on line 623 — masking-aware via pop = 0)"
        );
    }

    #[test]
    fn register_gives_engine_id_nine() {
        assert_eq!(BeliefEngine::ID, 9);
        assert!(belief_engine_set().is_ok());
    }

    #[test]
    fn a_breakaway_child_inherits_its_parents_belief_once() {
        let mut prev = seed_world(2, 2, MindType::Hive, 4);
        prev.civ_parent[1] = 0;
        let creed = BeliefDescriptor {
            worldview: [3; BELIEF_DESCRIPTOR_WIDTH],
            dogmatism: BeliefIntensity::High,
            cultural_distance: BeliefIntensity::Low,
            religion: 7,
        };
        for cell in 0..2 {
            prev.belief[cell * 2] = creed;
            prev.dogmatism_accumulator[cell * 2] = 9;
            prev.belief_disposition[cell * 2] = DriverBand::High;
        }
        // At cell 1 the child already holds a creed of its own.
        prev.belief[3] = BeliefDescriptor {
            worldview: [1; BELIEF_DESCRIPTOR_WIDTH],
            religion: 2,
            ..creed
        };
        let orphan = |ws: &WorldState| {
            let mut o = ws.clone();
            o.civ_parent[1] = NO_CIV_PARENT;
            o
        };

        let next = advance_once(&prev, 1, 1);
        assert_eq!(next.belief[1], creed);
        assert_eq!(next.dogmatism_accumulator[1], 9);
        assert_eq!(next.belief_disposition[1], DriverBand::High);
        let own = advance_once(&orphan(&prev), 1, 1);
        assert_eq!(
            next.belief[3], own.belief[3],
            "an own creed is never overwritten"
        );
        assert_eq!(next.dogmatism_accumulator[3], own.dogmatism_accumulator[3]);

        let again = advance_once(&next, 1, 2);
        let free = advance_once(&orphan(&next), 1, 2);
        assert_eq!(again.belief, free.belief, "the copy happens once");
        assert_eq!(again.dogmatism_accumulator, free.dogmatism_accumulator);
    }
}
