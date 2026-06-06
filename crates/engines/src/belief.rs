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
    ArmId, BeliefDescriptor, BeliefIntensity, ConfirmationState, Event, InheritanceDescriptor,
    Invariant, MindType, MythTag, Node, StepError, WorldState, BELIEF_DESCRIPTOR_WIDTH,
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

            for civ in 0..n_civ {
                let civ_coord = u16::try_from(civ).unwrap_or(u16::MAX);
                let idx = cell * n_civ + civ;

                // The PREV belief descriptor (hysteresis source for the bounded blend). Total read.
                let prev_desc = prev
                    .belief
                    .get(idx)
                    .copied()
                    .unwrap_or(BeliefDescriptor::EMPTY);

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
                let worldview = blend_worldview(&prev_desc.worldview, &target);

                // --- 2. Religion. ---
                let religion = religion_id(corpus, emerged);

                // --- 3. Dogmatism. ---
                let dogmatism = dogmatism_band(mind, religion);

                // --- 4. Cultural distance (from the genesis prior). ---
                let cultural_distance = cultural_distance_band(&worldview);

                if let Some(slot) = next.belief.get_mut(idx) {
                    *slot = BeliefDescriptor {
                        worldview,
                        dogmatism,
                        cultural_distance,
                        religion,
                    };
                }

                // A worldview / religion emergence is a `Beat` (M5-PLAN §2; reuse the frozen variant,
                // L45). Emit ONLY on the EMERGENCE transition (prev secular → now a religion) so the
                // beat marks the crossing, not every quiescent step.
                if religion != 0 && prev_desc.religion == 0 {
                    evs.push(Event::Beat(ages_world::BeatKind {
                        archetype_label: BELIEF_WORLDVIEW_BEAT_LABEL,
                    }));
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

/// **Dogmatism** — a closed [`BeliefIntensity`] band rising with an insular cognition style + a
/// crystallized religion. A `match`, NEVER a coefficient (anti-omniscience qualitative band). Total.
fn dogmatism_band(mind: MindType, religion: u16) -> BeliefIntensity {
    // A hive / collective mind is the most dogmatic (a shared, enforced worldview); a solitary mind is
    // the least; a crystallized religion raises the band one notch.
    let base = match mind {
        MindType::Hive => BeliefIntensity::Moderate,
        // A diffuse / solitary mind is less dogmatic than a hive's enforced shared worldview.
        MindType::Diffuse | MindType::Solitary => BeliefIntensity::Low,
        MindType::None => BeliefIntensity::None,
    };
    if religion != 0 {
        raise_intensity(base)
    } else {
        base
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

/// Raise a [`BeliefIntensity`] band one notch, saturating at `High`. Closed-enum, total.
fn raise_intensity(b: BeliefIntensity) -> BeliefIntensity {
    match b {
        BeliefIntensity::None => BeliefIntensity::Low,
        BeliefIntensity::Low => BeliefIntensity::Moderate,
        BeliefIntensity::Moderate | BeliefIntensity::High => BeliefIntensity::High,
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

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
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
            if let Some(arena) = ws.knowledge.get_mut(idx) {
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
            if let Some(arena) = ws.knowledge.get_mut(0) {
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

    #[test]
    fn register_gives_engine_id_nine() {
        assert_eq!(BeliefEngine::ID, 9);
        assert!(belief_engine_set().is_ok());
    }
}
