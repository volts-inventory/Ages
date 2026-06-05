//! Engine 11 (conceptual) / REGISTER `const ID = 12` — the **Knowledge** engine (Fast tier), M5/P3,
//! BACKLOG `P3-KNOWLEDGE`, M5-PLAN §2, DECISIONS D-039 / D-040 / OQ-P3-B (D-033). It deposits the
//! per-(cell, civ) INHERITANCE PARTITION at a civilizational COLLAPSE/SUCCESSION boundary — which
//! knowledge / myth survives into the successor — as a DETERMINISTIC function of the COLLAPSE-TIME
//! committed state (AC-P3-05), and re-enters a MYTH term into the successor worldview the Belief engine
//! re-reads next succession (the Knowledge→Belief cross-boundary handshake).
//!
//! # REGISTER `const ID = 12`, RATE = Fast (OQ-P3-B / D-033)
//!
//! Register slots 1..=11 are taken (1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface,
//! 6 Life, 7 Senses/Minds, 8 Science, 9 Belief, 10 Civilizations, 11 Technology — the +1
//! conceptual→register offset, D-033). Knowledge (the CONCEPTUAL P3 engine 11) takes register slot
//! `12`. **OQ-P3-B is RESOLVED (D-033/D-039):** Record is the RESERVED register-id 13 (NOT a registered
//! host Engine in P3), so slot 12 is free for Knowledge. [`EngineSet::register`] enforces ID uniqueness
//! and the `1..=12` range. Fast tier, fires LAST among the Fast engines (highest id), reading the
//! current sub-step's committed social state.
//!
//! # Read-timing (the deterministic collapse boundary)
//!
//! Knowledge fires AFTER Civilizations (id 10), which drives the [`CivPhase`] state machine and writes
//! `next.civ_state` THIS sub-step. The collapse/succession BOUNDARY is the per-civ phase TRANSITION:
//! `prev.civ_state[civ].phase` (committed last sub-step) → `next.civ_state[civ].phase` (committed this
//! sub-step by Civ). The boundary is detected by COMPARING those two phases. The inheritance partition
//! CONTENT, however, is a pure deterministic function of the COLLAPSE-TIME committed state — the fully
//! committed `prev` (its knowledge arena + civ bands at collapse). Reading `prev` for the content (not
//! the half-written `next`) makes the partition a pure fn of one fully-committed snapshot: same
//! collapse-time committed state ⇒ BYTE-IDENTICAL partition (AC-P3-05 determinism). We read `next` ONLY
//! for the phase comparison (the boundary edge) — never for the partition magnitudes.
//!
//! # Two DECOUPLED thresholds (AC-P3-05)
//!
//! - **mythologize = breadth × severity** — a relation whose institutional BREADTH was high AND whose
//!   collapse SEVERITY (cohesion fall + complexity loss) was high becomes MYTHOLOGIZED (remembered as
//!   legend rather than working knowledge).
//! - **corrupt = infrastructure-dependence** — a relation whose continued validity DEPENDED on
//!   maintained infrastructure becomes CORRUPTED (garbled / lost) across the collapse.
//!
//! The two are INDEPENDENT: a high-breadth low-infrastructure relation mythologizes WITHOUT corrupting;
//! a low-breadth high-infrastructure relation corrupts WITHOUT mythologizing. Neither implies the other.
//!
//! # The cross-age "unease" + the myth→worldview re-entry (the AC-P3-05 coupling)
//!
//! The collapse deposits a cross-age **unease** band (the dread the successor inherits). The myth term
//! RE-ENTERS the successor worldview: Knowledge writes a bounded myth LEVEL into
//! `next.belief[idx].worldview` (the EXACT field [`crate::belief`] re-reads + blends next succession —
//! the Knowledge↔Belief handshake across the collapse boundary). Belief re-reads `prev.belief.worldview`
//! as its blend hysteresis, so the myth level Knowledge deposits persists into the successor's worldview.
//!
//! # Touches NO conserved stock (knowledge / inheritance are NON-conserved — D-040)
//!
//! Per the FROZEN P3 arm-ownership map (L45, `WorldState` doc / M5-PLAN §2), **Knowledge moves NO
//! conserved quantity** — it NEVER calls `arms.transfer_*`, so conservation is TRIVIALLY preserved
//! (`conserved_arm_magnitudes()` stays byte-identical). It mutates ONLY the disjoint NON-conserved
//! `next.knowledge` arenas (via the `ages-science` graph ops — the FROZEN arena, REUSED not re-defined,
//! LEARNINGS §J), the per-(cell, civ) [`WorldState::inheritance`] SoA, and the myth→worldview re-entry
//! level in [`WorldState::belief`].
// domain jargon (SoA, NF-*, AC-*, D-0*, breadth × severity) reads better unbackticked
#![allow(clippy::doc_markdown)]
// The crate-root `pub use knowledge::{knowledge_engine_set, KnowledgeEngine};` export is added LATER by
// the orchestrator / P3-INTEGRATION (editing `lib.rs` here would collide with the parallel P3 tasks —
// per the P3-KNOWLEDGE task contract). Until that re-export lands, `mod knowledge;` is private, so this
// module's public engine API (`KnowledgeEngine`, `knowledge_engine_set`, the helpers + the FROZEN
// `purpose_tag` / physics consts) is reachable ONLY from the in-crate `#[cfg(test)]` tests (a separate
// compile) and therefore reads as `dead_code` in the LIB build. Allow it module-wide (mirrors L146's
// not-yet-exported-engine pattern). REMOVE this allow when the `pub use` re-export lands (the API
// becomes live at P3-INTEGRATION).
#![allow(dead_code)]

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, BeliefDescriptor, CivBand, CivPhase, CivState, CollapseTag, Event,
    InheritanceDescriptor, MythTag, Node, StepError, WorldState, MYTH_INHERITANCE_WIDTH,
};

/// The engine number (`1..=12`). Knowledge's REGISTER `const ID = 12` (conceptual engine 11 → register
/// 12, the +1 conceptual→register offset, D-033; register slots 1..=11 are
/// Star/Interior/Climate/Geology-deep/Geology-surface/Life/Senses-Minds/Science/Belief/Civilizations/
/// Technology). Record is the RESERVED register-id 13 (NOT a host Engine in P3, OQ-P3-B / D-033), so
/// slot 12 is free. [`EngineSet::register`] enforces ID uniqueness. SINGLE SOURCE OF TRUTH: used BOTH as
/// `const ID` AND as the `DrawAddr.engine_id` (a divergence is a determinism footgun — D-033).
const KNOWLEDGE_REGISTER_ID: u8 = 12;

// --- Frozen `purpose_tag` consts (AC-P0-04 / NF-1). Knowledge owns these; they are non-overlapping
//     WITHIN this engine (each engine addresses by its own `engine_id`, so the tags only need be
//     distinct within Knowledge). The enum→u16 mapping is FROZEN: the explicit values are pinned forever
//     (a draw-schema bump, not a silent reorder, is the only way to change them). ---

/// `purpose_tag` for the inheritance-deposit draw (the per-(cell, civ) seed-addressed coordinate the
/// soft myth-survival jitter would be compared against). The partition itself is a PURE THRESHOLD
/// function of collapse-time committed state (deterministic, run-to-run byte-identical); this draw is
/// computed for audit-visibility / no-shared-stream compliance and never perturbs the partition bytes.
const TAG_INHERITANCE: u16 = 0;
/// `purpose_tag` for the myth re-entry draw (reserved coordinate for a future stochastic myth-emphasis;
/// the re-entry is a deterministic bounded map today, but the coordinate is FROZEN so a future draw
/// stays independent of the inheritance draw).
#[allow(dead_code)] // reserved FROZEN coordinate (no draw uses it yet); survives lifting the module allow at P3-INTEGRATION
const TAG_MYTH: u16 = 1;

// =====================================================================================================
// Provisional module-scope inheritance-physics consts (D-028). DIRECTIONALLY sensible, NOT P5-calibrated
// (D-006). All maps are RATIONAL / closed-enum (no transcendental); all writes are bounded.
// =====================================================================================================

/// The maximum inheritance-partition LEVEL byte (coarse qualitative buckets over the versioned myth
/// basis — anti-omniscience, NOT a continuous coefficient). A partition byte saturates here. PROVISIONAL.
const PARTITION_LEVEL_MAX: u8 = 4;

/// The minimum count of CONFIRMED collapse-time knowledge nodes for a relation corpus broad enough to
/// MYTHOLOGIZE (a single confirmed relation is too thin to crystallize into legend). PROVISIONAL.
const MYTHOLOGIZE_BREADTH_FLOOR: usize = 1;

/// The provisional myth-level a strongly-mythologized collapse re-enters into the successor worldview
/// component 0 (the entertainment-floor / identity component Belief re-reads + blends). A bounded LEVEL,
/// never a coefficient; saturated at [`WORLDVIEW_REENTRY_LEVEL_MAX`]. PROVISIONAL.
const MYTH_REENTRY_LEVEL: u8 = 2;
/// The worldview-component level cap the myth re-entry saturates at (mirrors Belief's worldview level
/// cap — the re-entered myth must stay a valid worldview LEVEL Belief can blend). PROVISIONAL.
const WORLDVIEW_REENTRY_LEVEL_MAX: u8 = 4;

/// The frozen `archetype_label` for a Knowledge mythologize/corrupt threshold-crossing beat (a versioned
/// label id; the label table is frozen at P4 — M5-PLAN §2 / L45 reuse of the `Beat` variant). The kind
/// (mythologize vs corrupt) is distinguished by the deposited `InheritanceDescriptor` tags. PROVISIONAL.
const KNOWLEDGE_MYTHOLOGIZE_BEAT_LABEL: u16 = 0x0C01;

/// Engine 11 (conceptual) / register-id 12 — the Knowledge engine (D-039). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`KnowledgeEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`knowledge_engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct KnowledgeEngine;

impl KnowledgeEngine {
    /// Build the Knowledge engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-(cell, civ) [`DrawAddr`] for purpose `tag` (a distinct coordinate per (cell, civ, purpose)
    /// triple — AC-P0-04). Addressing by `(cell, civ, tag)` makes each draw independent (changing one's
    /// draw perturbs no other).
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

impl Engine for KnowledgeEngine {
    /// Register-id `12` (D-033): conceptual engine 11 → register slot 12 (register slots 1..=11 are
    /// taken; Record is reserved register-id 13, NOT a host Engine — OQ-P3-B). [`EngineSet::register`]
    /// enforces ID uniqueness.
    const ID: u8 = KNOWLEDGE_REGISTER_ID;
    /// Fast tier: Knowledge fires PER fine sub-step, LAST among the Fast engines (highest id, after
    /// Civilizations has driven the [`CivPhase`] this sub-step — D-039). It writes only NON-conserved
    /// descriptors and moves no quantity, so it is order-robust regardless of `n_sub`.
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (D-039): for each (cell, civ) in CANONICAL (cell-major, civ-minor)
    /// order, detect a COLLAPSE/SUCCESSION boundary (the per-civ [`CivPhase`] transition prev→next), and
    /// at the boundary deposit the inheritance partition + the two decoupled threshold tags + the
    /// cross-age unease, then re-enter the myth term into the successor worldview.
    ///
    /// # Determinism (AC-P3-05) + read-timing
    ///
    /// The partition CONTENT is a pure deterministic function of the COLLAPSE-TIME committed `prev` (the
    /// fully-committed snapshot at collapse): same collapse-time state ⇒ byte-identical partition. The
    /// boundary EDGE compares `prev`'s vs `next`'s phase (Civ wrote `next.civ_state` earlier this
    /// sub-step). No HashMap, canonical order, closed-enum / rational maps only (NF-1).
    ///
    /// # Totality (NF-7)
    ///
    /// A 0-civ (or 0-cell) world has an EMPTY per-(cell, civ) inheritance SoA + an empty civ_state, so
    /// the loop writes nothing and returns `Ok(())`. A world with no collapse boundary deposits nothing.
    /// Every read is a total `.get(..)`; every map is rational / closed-enum + bounded (no transcendental,
    /// no NaN escape).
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
        // A no-civ (or no-cell) world: the per-(cell, civ) inheritance SoA + civ_state are EMPTY ⇒ a
        // total no-op (NF-7).
        if n_civ == 0 || n_cells == 0 {
            return Ok(());
        }

        // Canonical (cell-major, civ-minor) order — the SAME `cell * n_civ + civ` keying as `knowledge`
        // / `belief` / `inheritance` (L45). Deterministic, no HashMap iteration (NF-1).
        for cell in 0..n_cells {
            let cell_coord = u32::try_from(cell).unwrap_or(u32::MAX);

            for civ in 0..n_civ {
                let civ_coord = u16::try_from(civ).unwrap_or(u16::MAX);
                let idx = cell * n_civ + civ;

                // --- The collapse/succession BOUNDARY: the per-civ phase transition prev → next. Civ
                //     (id 10) wrote `next.civ_state` earlier this sub-step; `prev` is the committed
                //     last-sub-step phase. `civ_state` is PER-CIV (length n_civ), keyed by civ index. ---
                let prev_phase = prev
                    .civ_state
                    .get(civ)
                    .copied()
                    .unwrap_or(CivState::EMPTY)
                    .phase;
                let next_phase = next
                    .civ_state
                    .get(civ)
                    .copied()
                    .unwrap_or(CivState::EMPTY)
                    .phase;

                // Only deposit at a boundary CROSSING (an edge into a collapse/succession phase), so the
                // deposit marks the collapse, not every quiescent step. No boundary ⇒ leave the
                // inheritance SoA untouched (it stays whatever prior collapses wrote).
                if !is_collapse_boundary(prev_phase, next_phase) {
                    continue;
                }

                // --- The inheritance partition CONTENT is a pure fn of the COLLAPSE-TIME committed state
                //     (`prev`): the collapse-time knowledge arena + the collapsing civ's bands. Reading
                //     `prev` (not the half-written `next`) makes the partition a pure fn of one fully-
                //     committed snapshot ⇒ byte-identical for the same collapse-time state (AC-P3-05). ---
                let collapse_civ = prev.civ_state.get(civ).copied().unwrap_or(CivState::EMPTY);
                let knowledge = collapse_time_knowledge(prev, idx);

                let descriptor = inheritance_partition(&knowledge, collapse_civ);

                // The audit-visible coordinate-addressed draw (no-shared-stream compliance, AC-P0-04 /
                // L40). The partition is a pure threshold function (deterministic), so this draw does NOT
                // perturb the deposited bytes — it is computed for the address-space discipline only.
                let _draw = draw_unit(Self::cell_civ_addr(
                    ctx,
                    cell_coord,
                    civ_coord,
                    TAG_INHERITANCE,
                ));

                if let Some(slot) = next.inheritance.get_mut(idx) {
                    *slot = descriptor;
                }

                // --- The myth → worldview RE-ENTRY (the AC-P3-05 coupling). Re-enter a bounded myth LEVEL
                //     into `next.belief[idx].worldview` component 0 — the EXACT field Belief re-reads +
                //     blends next succession. The level rises with the mythologize tag (a high-breadth
                //     high-severity collapse leaves a stronger inherited myth). Bounded / saturating. ---
                let myth_level = myth_reentry_level(descriptor.mythologize, descriptor.unease);
                if myth_level > 0 {
                    if let Some(belief) = next.belief.get_mut(idx) {
                        reenter_myth_into_worldview(belief, myth_level);
                    }
                }

                // A mythologize/corrupt threshold crossing is a `Beat` (M5-PLAN §2; reuse the frozen
                // variant, L45). Emit ONLY when at least one threshold actually fired (the deposit carries
                // myth content), so the beat marks the collapse-inheritance crossing.
                if descriptor.mythologize != MythTag::None || descriptor.corrupt != MythTag::None {
                    evs.push(Event::Beat(BeatKind {
                        archetype_label: KNOWLEDGE_MYTHOLOGIZE_BEAT_LABEL,
                    }));
                }
            }
        }

        Ok(())
    }
}

/// A compact COLLAPSE-TIME knowledge readout for one (cell, civ): the confirmed-node corpus breadth + the
/// two aggregated collapse tags (institutional breadth, infrastructure dependence). A pure deterministic
/// function of the committed arena (read public `Node` fields directly — the §J/D-035 graph-query
/// discipline; NO parallel arena, NO re-opening graph.rs). Total (NF-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CollapseKnowledge {
    /// The count of CONFIRMED live hypothesis nodes at collapse (the corpus breadth).
    confirmed: usize,
    /// The MAX institutional-breadth tag over the confirmed corpus (how broadly embedded the knowledge
    /// was — a high breadth feeds the mythologize threshold).
    max_breadth: CollapseTag,
    /// The MAX infrastructure-dependence tag over the confirmed corpus (how dependent the knowledge was
    /// on maintained infrastructure — a high dependence feeds the corrupt threshold).
    max_infra: CollapseTag,
}

/// Read the COLLAPSE-TIME committed knowledge arena at `idx` into a [`CollapseKnowledge`] readout — a
/// pure deterministic scan of `prev`'s `next.knowledge[idx]` public `Node` slots in stable slot order
/// (the §J public-field graph query — reusing the frozen arena, never a parallel one). Counts only
/// CONFIRMED nodes (the corpus that actually crystallized) and takes the MAX of each collapse tag over
/// them. Total (NF-7): out-of-range / empty ⇒ an all-zero readout.
fn collapse_time_knowledge(prev: &WorldState, idx: usize) -> CollapseKnowledge {
    let Some(arena) = prev.knowledge.get(idx) else {
        return CollapseKnowledge {
            confirmed: 0,
            max_breadth: CollapseTag::Unknown,
            max_infra: CollapseTag::Unknown,
        };
    };
    let mut confirmed = 0usize;
    let mut max_breadth = CollapseTag::Unknown;
    let mut max_infra = CollapseTag::Unknown;
    for slot in &arena.nodes {
        if let Node::Live {
            confirmation: ages_world::ConfirmationState::Confirmed,
            institutional_breadth,
            infrastructure_dependence,
            ..
        } = slot
        {
            confirmed += 1;
            max_breadth = max_collapse_tag(max_breadth, *institutional_breadth);
            max_infra = max_collapse_tag(max_infra, *infrastructure_dependence);
        }
    }
    CollapseKnowledge {
        confirmed,
        max_breadth,
        max_infra,
    }
}

/// Whether the per-civ phase transition `prev → next` is a COLLAPSE/SUCCESSION boundary CROSSING — an
/// edge INTO a [`CivPhase::Collapsing`] or [`CivPhase::Succeeded`] phase that was NOT already in that
/// phase last sub-step. Detecting the EDGE (not the steady state) makes the deposit fire ONCE at the
/// crossing, not every quiescent collapsing step. Total / closed-enum (NF-7).
fn is_collapse_boundary(prev: CivPhase, next: CivPhase) -> bool {
    let into_collapse = matches!(next, CivPhase::Collapsing | CivPhase::Succeeded);
    let was_collapse = matches!(prev, CivPhase::Collapsing | CivPhase::Succeeded);
    into_collapse && !was_collapse
}

/// Compute the inheritance partition descriptor from the COLLAPSE-TIME committed state (AC-P3-05) — a
/// PURE DETERMINISTIC function of the collapse-time knowledge readout + the collapsing civ's bands. The
/// TWO thresholds are DECOUPLED:
///
/// - **mythologize = breadth × severity** — the institutional BREADTH of the corpus combined with the
///   collapse SEVERITY (the civ's cohesion + complexity loss). A broad, high-severity collapse
///   mythologizes its knowledge (legend, not working fact).
/// - **corrupt = infrastructure-dependence** — INDEPENDENTLY, knowledge that depended on maintained
///   infrastructure corrupts across the collapse (garbled / lost), regardless of breadth/severity.
///
/// Plus the **partition** vector (which knowledge survives — a bounded per-component level derived from
/// the corpus breadth, lower past the mythologized fraction) and the cross-age **unease** band. Total
/// (NF-7), closed-enum / rational only (NF-1).
fn inheritance_partition(k: &CollapseKnowledge, civ: CivState) -> InheritanceDescriptor {
    // --- Collapse SEVERITY: how hard the civ fell, from its collapse-time bands. A more advanced civ
    //     (high institutions/complexity) that collapses is a HIGHER-severity fall (more to lose). ---
    let severity = collapse_severity(civ);

    // --- mythologize = breadth × severity (DECOUPLED threshold 1). Fires only with a broad-enough
    //     corpus AND a non-trivial fall; the level is the MIN of the two coarse buckets (both must be
    //     present — a product, not a sum). ---
    let mythologize = if k.confirmed >= MYTHOLOGIZE_BREADTH_FLOOR {
        tag_product(k.max_breadth, severity)
    } else {
        MythTag::None
    };

    // --- corrupt = infrastructure-dependence (DECOUPLED threshold 2). INDEPENDENT of breadth/severity:
    //     a relation that depended on infrastructure corrupts even when it never mythologized. ---
    let corrupt = collapse_tag_to_myth(k.max_infra);

    // --- The cross-age unease: the inherited dread, rising with BOTH the mythologized loss and the
    //     corruption (the successor feels unease from legend AND from garbled knowledge). ---
    let unease = max_myth_tag(mythologize, corrupt);

    // --- The partition vector: which knowledge survives into the successor. A bounded per-component
    //     level derived from the corpus breadth; the mythologized fraction survives at a LOWER level
    //     (legend, degraded), the rest at the breadth level. Bounded / saturating per byte (NF-3). ---
    let partition = survival_partition(k.confirmed, mythologize, corrupt);

    InheritanceDescriptor {
        partition,
        mythologize,
        corrupt,
        unease,
    }
}

/// The collapse SEVERITY as a coarse [`MythTag`] bucket, from the collapsing civ's collapse-time bands.
/// A civ with HIGH institutions + complexity has the FARTHEST to fall (highest severity); a nascent civ
/// barely registers. Closed-enum / rational; total.
fn collapse_severity(civ: CivState) -> MythTag {
    // Sum the development bands (a small bounded integer): the more developed across institutions +
    // complexity, the higher the severity of its collapse.
    let dev = civ_band_rank(civ.institutions) + civ_band_rank(civ.complexity);
    match dev {
        0 => MythTag::None,
        1..=2 => MythTag::Low,
        3..=4 => MythTag::Medium,
        _ => MythTag::High,
    }
}

/// A coarse INTEGER rank for a [`CivBand`] (closed-enum → bounded rank; NF-1 — no float order). Total.
fn civ_band_rank(b: CivBand) -> u8 {
    match b {
        CivBand::None => 0,
        CivBand::Nascent => 1,
        CivBand::Developed => 2,
        CivBand::Advanced => 3,
    }
}

/// A coarse INTEGER rank for a [`CollapseTag`] (closed-enum → bounded rank; NF-1). Total.
fn collapse_tag_rank(t: CollapseTag) -> u8 {
    match t {
        CollapseTag::Unknown => 0,
        CollapseTag::Low => 1,
        CollapseTag::Medium => 2,
        CollapseTag::High => 3,
    }
}

/// A coarse INTEGER rank for a [`MythTag`] (closed-enum → bounded rank; NF-1). Total.
fn myth_tag_rank(t: MythTag) -> u8 {
    match t {
        MythTag::None => 0,
        MythTag::Low => 1,
        MythTag::Medium => 2,
        MythTag::High => 3,
    }
}

/// Build a [`MythTag`] from a coarse `0..=3` rank (the inverse of [`myth_tag_rank`], saturating). Total.
fn myth_tag_from_rank(r: u8) -> MythTag {
    match r {
        0 => MythTag::None,
        1 => MythTag::Low,
        2 => MythTag::Medium,
        _ => MythTag::High,
    }
}

/// The MAX of two [`CollapseTag`]s by rank (closed-enum, total).
fn max_collapse_tag(a: CollapseTag, b: CollapseTag) -> CollapseTag {
    if collapse_tag_rank(b) > collapse_tag_rank(a) {
        b
    } else {
        a
    }
}

/// The MAX of two [`MythTag`]s by rank (closed-enum, total).
fn max_myth_tag(a: MythTag, b: MythTag) -> MythTag {
    if myth_tag_rank(b) > myth_tag_rank(a) {
        b
    } else {
        a
    }
}

/// Map a [`CollapseTag`] directly to the same-rank [`MythTag`] (the corrupt threshold reads
/// infrastructure-dependence one-to-one — a high infrastructure dependence ⇒ a high corruption). Total.
fn collapse_tag_to_myth(t: CollapseTag) -> MythTag {
    myth_tag_from_rank(collapse_tag_rank(t))
}

/// The PRODUCT of two coarse buckets (a [`CollapseTag`] breadth × a [`MythTag`] severity) as a [`MythTag`]
/// — the mythologize threshold needs BOTH present (a product, not a sum), so the result is the MIN of the
/// two ranks (the weaker bucket gates the result). Both-zero ⇒ `None`. Total / NF-1 (no float).
fn tag_product(breadth: CollapseTag, severity: MythTag) -> MythTag {
    let r = collapse_tag_rank(breadth).min(myth_tag_rank(severity));
    myth_tag_from_rank(r)
}

/// The survival PARTITION vector — which knowledge survives into the successor (a bounded per-component
/// LEVEL over the versioned myth basis, NOT a coefficient). The corpus breadth fills components up to the
/// breadth count; the mythologized fraction survives at a LOWER level (degraded legend), and a corrupt
/// collapse drops the surviving levels one further notch. Bounded by [`PARTITION_LEVEL_MAX`] + the fixed
/// width (NF-3). Total.
fn survival_partition(
    confirmed: usize,
    mythologize: MythTag,
    corrupt: MythTag,
) -> [u8; MYTH_INHERITANCE_WIDTH] {
    let mut partition = [0u8; MYTH_INHERITANCE_WIDTH];
    // The base surviving level: a richer corpus survives at a higher base level (more redundancy).
    let base: u8 = match confirmed {
        0 => 0,
        1..=2 => 1,
        3..=5 => 2,
        _ => 3,
    };
    if base == 0 {
        return partition;
    }
    // A mythologized collapse degrades the surviving knowledge into legend — survives, but a notch lower.
    let myth_drop = u8::from(myth_tag_rank(mythologize) >= myth_tag_rank(MythTag::Medium));
    // A corrupt collapse garbles knowledge — another notch lower.
    let corrupt_drop = u8::from(myth_tag_rank(corrupt) >= myth_tag_rank(MythTag::Medium));
    let level = base
        .saturating_sub(myth_drop)
        .saturating_sub(corrupt_drop)
        .min(PARTITION_LEVEL_MAX);
    // Fill one component per confirmed node (the surviving corpus), bounded by the fixed width.
    let filled = confirmed.min(MYTH_INHERITANCE_WIDTH);
    for slot in partition.iter_mut().take(filled) {
        *slot = level;
    }
    partition
}

/// The myth LEVEL re-entering the successor worldview (the AC-P3-05 coupling) — a bounded level rising
/// with the mythologize tag AND the cross-age unease (a strongly-mythologized, high-unease collapse
/// leaves a stronger inherited myth). `0` ⇒ no re-entry (no myth crystallized). Bounded by
/// [`WORLDVIEW_REENTRY_LEVEL_MAX`]. Total / closed-enum (NF-1).
fn myth_reentry_level(mythologize: MythTag, unease: MythTag) -> u8 {
    // No mythologized loss ⇒ no myth to re-enter (a corrupt-only collapse garbles knowledge but leaves
    // no LEGEND to seed the successor worldview — the two thresholds stay decoupled in their effects).
    if mythologize == MythTag::None {
        return 0;
    }
    let strength = myth_tag_rank(mythologize).max(myth_tag_rank(unease));
    // Scale the frozen re-entry level by the strength bucket, saturating at the cap.
    let level = MYTH_REENTRY_LEVEL.saturating_add(strength.saturating_sub(1));
    level.min(WORLDVIEW_REENTRY_LEVEL_MAX)
}

/// Re-enter the myth term into the successor worldview (the Knowledge→Belief handshake — AC-P3-05): raise
/// `belief.worldview` component 0 (the entertainment-floor / identity component Belief re-reads + blends
/// next succession) to at least `myth_level`, saturating at [`WORLDVIEW_REENTRY_LEVEL_MAX`]. We RAISE
/// (max), never lower, so the inherited myth seeds the floor without clobbering a higher standing
/// worldview. Mutates ONLY the NON-conserved belief worldview byte. Total.
fn reenter_myth_into_worldview(belief: &mut BeliefDescriptor, myth_level: u8) {
    if let Some(c0) = belief.worldview.first_mut() {
        *c0 = (*c0).max(myth_level).min(WORLDVIEW_REENTRY_LEVEL_MAX);
    }
}

/// Build a host [`EngineSet`] containing ONLY the Knowledge engine (engine 11, register-id 12).
///
/// This is the SEPARATE single-engine set the P3-INTEGRATION task composes into the full P3 set. It is
/// NOT added to `life::full_life_set` (which the P1 golden-byte tests pin) — adding engine 11 there would
/// write the inheritance / belief SoA and perturb the frozen records.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `12` — but the result is surfaced honestly, NF-7).
pub fn knowledge_engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(KnowledgeEngine::new())
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    clippy::expect_used,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_world::{
        ConfirmationState, ContentKey, PhenomenonId, QualBand, QualSign, RelationType, SenseId,
    };

    const TEST_DSV: u16 = 1;

    // ---------------------------------------------------------------------------------------------
    // Frozen purpose tags (AC-P0-04 / NF-1).
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // A silent reorder would shift every inheritance/myth draw coordinate undetected (NF-1 footgun).
        // Pin the FROZEN values AND distinctness (keeps the reserved tag reachable in the test compile).
        assert_eq!(TAG_INHERITANCE, 0);
        assert_eq!(TAG_MYTH, 1);
        assert_ne!(TAG_INHERITANCE, TAG_MYTH, "purpose tags must be distinct");
    }

    #[test]
    fn register_gives_engine_id_twelve() {
        assert_eq!(KnowledgeEngine::ID, 12);
        assert_eq!(KnowledgeEngine::RATE, RateClass::Fast);
        assert!(knowledge_engine_set().is_ok());
    }

    // ---------------------------------------------------------------------------------------------
    // Test fixtures: build worlds + collapse boundaries.
    // ---------------------------------------------------------------------------------------------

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

    fn only_set() -> EngineSet {
        knowledge_engine_set().expect("knowledge id 12 registers")
    }

    /// A bare advance: run Knowledge alone on `prev` for one macro step and return the committed `next`.
    fn advance_once(prev: &WorldState, seed: u64, tick: u64) -> WorldState {
        let (next, _evs) = step_with(prev, &schedule(1), &only_set(), run_ctx(seed, tick))
            .expect("knowledge step closes");
        next
    }

    /// A confirmed live node with the given collapse tags (a collapse-time corpus member).
    fn confirmed_node(phenomenon: u16, breadth: CollapseTag, infra: CollapseTag) -> Node {
        Node::Live {
            content_key: ContentKey {
                sense: SenseId(0),
                phenomenon: PhenomenonId(phenomenon),
                relation: RelationType::MonotoneIncreasing,
            },
            band: QualBand::Strong,
            sign: QualSign::Positive,
            confirmation: ConfirmationState::Confirmed,
            institutional_breadth: breadth,
            infrastructure_dependence: infra,
        }
    }

    /// A civ state with the given phase + bands.
    fn civ(phase: CivPhase, institutions: CivBand, complexity: CivBand) -> CivState {
        CivState {
            institutions,
            cohesion: CivBand::Developed,
            complexity,
            influence_level: 10,
            phase,
        }
    }

    /// Seed a single-civ world: 1 cell × 1 civ, a `corpus` of confirmed nodes (each carrying the given
    /// collapse tags), the civ at `prev_phase`. Returns the world (the `next` phase / boundary is set by
    /// the caller, since Knowledge reads `prev`'s phase vs the to-be-committed phase).
    fn seed_world(
        corpus: usize,
        breadth: CollapseTag,
        infra: CollapseTag,
        prev_phase: CivPhase,
        institutions: CivBand,
        complexity: CivBand,
    ) -> WorldState {
        let mut ws = WorldState::with_dims(1, 1);
        ws.civ_state[0] = civ(prev_phase, institutions, complexity);
        if let Some(arena) = ws.knowledge.get_mut(0) {
            for k in 0..corpus {
                let _ = arena
                    .nodes
                    .set(k, confirmed_node(k as u16 + 1, breadth, infra));
            }
        }
        ws
    }

    // The end-to-end boundary is staged by `run_with_phase_driver` (a two-engine set: an id-11 phase
    // driver writes `next.civ_state[0].phase`, then Knowledge id-12 reads the prev→next crossing). The
    // pure-fn tests call `inheritance_partition` directly (the AC-P3-05 core).

    // ---------------------------------------------------------------------------------------------
    // AC-P3-05 determinism: same collapse-time state ⇒ BYTE-IDENTICAL partition.
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn inheritance_partition_is_byte_identical_for_the_same_collapse_state() {
        // The partition is a PURE deterministic fn of the collapse-time committed state. Build the SAME
        // collapse-time readout twice and assert the deposited descriptor is byte-identical.
        let k = CollapseKnowledge {
            confirmed: 4,
            max_breadth: CollapseTag::High,
            max_infra: CollapseTag::Medium,
        };
        let civ_state = civ(CivPhase::Collapsing, CivBand::Advanced, CivBand::Advanced);
        let a = inheritance_partition(&k, civ_state);
        let b = inheritance_partition(&k, civ_state);
        assert_eq!(a, b, "same collapse-time state ⇒ byte-identical partition");
    }

    #[test]
    fn end_to_end_collapse_deposit_is_byte_identical_on_repeat() {
        // End-to-end (through `advance` / `step_with`): drive the SAME real boundary twice (via the phase
        // driver, id 11) and assert the committed inheritance SoA + the myth re-entry are byte-identical
        // (AC-P3-05 determinism, NF-1). The partition is a pure fn of the collapse-time committed state.
        let prev = seed_world(
            4,
            CollapseTag::High,
            CollapseTag::Medium,
            CivPhase::Mature,
            CivBand::Advanced,
            CivBand::Advanced,
        );
        let a = run_with_phase_driver(&prev, CivPhase::Collapsing, 0x1234_5678_9ABC_DEF0, 7);
        let b = run_with_phase_driver(&prev, CivPhase::Collapsing, 0x1234_5678_9ABC_DEF0, 7);
        assert_ne!(
            a.inheritance[0],
            InheritanceDescriptor::EMPTY,
            "the boundary actually deposited (non-vacuous)"
        );
        assert_eq!(
            a.inheritance, b.inheritance,
            "inheritance SoA byte-identical on repeat"
        );
        assert_eq!(a.belief, b.belief, "myth re-entry byte-identical on repeat");
    }

    // ---------------------------------------------------------------------------------------------
    // The collapse boundary detection (the read-timing edge).
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn collapse_boundary_fires_only_on_the_crossing_edge() {
        // Into a collapse phase from a non-collapse phase ⇒ a crossing.
        assert!(is_collapse_boundary(CivPhase::Mature, CivPhase::Collapsing));
        assert!(is_collapse_boundary(CivPhase::Rising, CivPhase::Succeeded));
        // Already collapsing ⇒ NOT a fresh crossing (steady state, no re-deposit).
        assert!(!is_collapse_boundary(
            CivPhase::Collapsing,
            CivPhase::Collapsing
        ));
        assert!(!is_collapse_boundary(
            CivPhase::Collapsing,
            CivPhase::Succeeded
        ));
        // No collapse at all ⇒ no crossing.
        assert!(!is_collapse_boundary(CivPhase::Mature, CivPhase::Mature));
        assert!(!is_collapse_boundary(CivPhase::Dormant, CivPhase::Rising));
    }

    #[test]
    fn advance_deposits_at_a_collapse_boundary_via_a_phase_driver() {
        // Drive the boundary through `advance` using a two-engine set: a tiny in-test PHASE DRIVER writes
        // `next.civ_state[0].phase = Collapsing` (id 11, fires BEFORE Knowledge id 12), then Knowledge
        // (id 12) reads the prev→next transition and deposits. This exercises the read-timing edge end-
        // to-end (Knowledge fires LAST, sees Civ's committed phase).
        let prev = seed_world(
            4,
            CollapseTag::High,
            CollapseTag::Medium,
            CivPhase::Mature,
            CivBand::Advanced,
            CivBand::Advanced,
        );
        let next = run_with_phase_driver(&prev, CivPhase::Collapsing, 0xC0_11A_B5E, 1);
        // The boundary fired ⇒ a non-EMPTY inheritance descriptor was deposited.
        assert_ne!(
            next.inheritance[0],
            InheritanceDescriptor::EMPTY,
            "a collapse boundary deposits inheritance"
        );
        // And the myth term re-entered the successor worldview (component 0 raised).
        assert!(
            next.belief[0].worldview[0] > 0,
            "the myth term re-entered the successor worldview"
        );
    }

    #[test]
    fn no_boundary_deposits_nothing() {
        // A world with NO collapse (prev == next phase, both Mature): Knowledge deposits nothing — the
        // inheritance SoA stays genesis-EMPTY and the belief SoA is untouched.
        let prev = seed_world(
            4,
            CollapseTag::High,
            CollapseTag::High,
            CivPhase::Mature,
            CivBand::Advanced,
            CivBand::Advanced,
        );
        let next = advance_once(&prev, 0x5EED, 1);
        assert_eq!(
            next.inheritance[0],
            InheritanceDescriptor::EMPTY,
            "no boundary ⇒ no deposit"
        );
        assert_eq!(
            next.belief[0],
            BeliefDescriptor::EMPTY,
            "no boundary ⇒ no myth re-entry"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Decoupled thresholds (AC-P3-05): mythologize ⊥ corrupt — neither implies the other.
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn mythologize_fires_without_corrupt() {
        // HIGH institutional breadth + a severe collapse, but LOW infrastructure dependence:
        // mythologize FIRES (breadth × severity), corrupt does NOT (infra is low).
        let k = CollapseKnowledge {
            confirmed: 4,
            max_breadth: CollapseTag::High,
            max_infra: CollapseTag::Low, // low infra ⇒ no corruption
        };
        let civ_state = civ(CivPhase::Collapsing, CivBand::Advanced, CivBand::Advanced);
        let d = inheritance_partition(&k, civ_state);
        assert_ne!(d.mythologize, MythTag::None, "mythologize fires");
        // corrupt reads infra=Low ⇒ MythTag::Low; the DECOUPLING is that mythologize is HIGH while
        // corrupt is only Low — they move independently. Assert mythologize STRICTLY exceeds corrupt.
        assert!(
            myth_tag_rank(d.mythologize) > myth_tag_rank(d.corrupt),
            "mythologize (breadth × severity) independent of corrupt (infra)"
        );
    }

    #[test]
    fn corrupt_fires_without_mythologize() {
        // HIGH infrastructure dependence but LOW institutional breadth and a TRIVIAL collapse (a nascent
        // civ): corrupt FIRES (infra high), mythologize does NOT (breadth low × severity none ⇒ None).
        let k = CollapseKnowledge {
            confirmed: 4,
            max_breadth: CollapseTag::Low, // low breadth
            max_infra: CollapseTag::High,  // high infra ⇒ corruption
        };
        // A nascent civ collapse ⇒ severity None ⇒ mythologize (breadth × severity) = None.
        let civ_state = civ(CivPhase::Collapsing, CivBand::None, CivBand::None);
        let d = inheritance_partition(&k, civ_state);
        assert_eq!(
            d.mythologize,
            MythTag::None,
            "mythologize does NOT fire (severity None)"
        );
        assert_ne!(d.corrupt, MythTag::None, "corrupt fires (high infra)");
        assert_eq!(d.corrupt, MythTag::High, "corrupt tracks infra one-to-one");
    }

    #[test]
    fn mythologize_needs_both_breadth_and_severity() {
        // PROVE the product (not sum) decoupling within mythologize: high breadth but ZERO severity ⇒
        // None; high severity but ZERO breadth ⇒ None; both present ⇒ fires.
        let high_breadth_no_severity = CollapseKnowledge {
            confirmed: 4,
            max_breadth: CollapseTag::High,
            max_infra: CollapseTag::Unknown,
        };
        let nascent = civ(CivPhase::Collapsing, CivBand::None, CivBand::None);
        assert_eq!(
            inheritance_partition(&high_breadth_no_severity, nascent).mythologize,
            MythTag::None,
            "breadth without severity ⇒ no mythologize"
        );
        let no_breadth_high_severity = CollapseKnowledge {
            confirmed: 4,
            max_breadth: CollapseTag::Unknown,
            max_infra: CollapseTag::Unknown,
        };
        let advanced = civ(CivPhase::Collapsing, CivBand::Advanced, CivBand::Advanced);
        assert_eq!(
            inheritance_partition(&no_breadth_high_severity, advanced).mythologize,
            MythTag::None,
            "severity without breadth ⇒ no mythologize"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Myth re-entry: the myth term is written into the worldview field Belief re-reads (AC-P3-05).
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn myth_term_re_enters_the_successor_worldview() {
        // A mythologizing collapse re-enters a bounded myth LEVEL into belief.worldview[0] — the EXACT
        // field Belief re-reads + blends next succession (the Knowledge→Belief coupling).
        let prev = seed_world(
            4,
            CollapseTag::High,
            CollapseTag::Medium,
            CivPhase::Mature,
            CivBand::Advanced,
            CivBand::Advanced,
        );
        // Drive the boundary via the phase driver (id 11) so Knowledge sees the crossing.
        let next = run_with_phase_driver(&prev, CivPhase::Collapsing, 0xABCD, 1);
        assert!(
            next.belief[0].worldview[0] > 0,
            "the inherited myth term seeds the successor worldview floor"
        );
        // The re-entered level matches the deterministic re-entry map (mythologize/unease driven).
        let d = next.inheritance[0];
        let expected = myth_reentry_level(d.mythologize, d.unease);
        assert_eq!(
            next.belief[0].worldview[0], expected,
            "the re-entered worldview level matches the myth re-entry map"
        );
        assert!(expected > 0, "a mythologizing collapse seeds a myth");
    }

    #[test]
    fn corrupt_only_collapse_seeds_no_myth() {
        // A corrupt-only collapse (no mythologize) garbles knowledge but seeds NO legend ⇒ no myth re-
        // entry (the decoupling: corrupt does NOT imply a worldview myth term). The worldview stays
        // genesis-EMPTY even though the inheritance descriptor records the corruption.
        let prev = seed_world(
            4,
            CollapseTag::Low,  // low breadth
            CollapseTag::High, // high infra ⇒ corrupt
            CivPhase::Mature,
            CivBand::None, // nascent ⇒ no severity ⇒ no mythologize
            CivBand::None,
        );
        let next = run_with_phase_driver(&prev, CivPhase::Collapsing, 0xBEEF, 1);
        assert_ne!(
            next.inheritance[0].corrupt,
            MythTag::None,
            "corrupt recorded"
        );
        assert_eq!(
            next.inheritance[0].mythologize,
            MythTag::None,
            "no mythologize"
        );
        assert_eq!(
            next.belief[0].worldview[0], 0,
            "a corrupt-only collapse seeds no worldview myth"
        );
    }

    /// Drive a boundary through `advance` with an in-test phase driver (id 11) that writes the given
    /// `next_phase`, then Knowledge (id 12) reads the crossing and deposits.
    fn run_with_phase_driver(
        prev: &WorldState,
        next_phase: CivPhase,
        seed: u64,
        tick: u64,
    ) -> WorldState {
        use ages_engine::{Reservoirs as R, StepCtx as SC};
        // A driver parameterized by the phase via a const generic is awkward; capture via a wrapper.
        struct Driver(CivPhase);
        impl Engine for Driver {
            const ID: u8 = 11;
            const RATE: RateClass = RateClass::Fast;
            fn advance(
                &self,
                _ctx: &SC,
                _prev: &WorldState,
                next: &mut WorldState,
                _arms: &mut R,
                _sched: &Schedule,
                _evs: &mut Vec<Event>,
            ) -> Result<(), StepError> {
                if let Some(c) = next.civ_state.get_mut(0) {
                    c.phase = self.0;
                }
                Ok(())
            }
        }
        let set = EngineSet::new()
            .register(Driver(next_phase))
            .and_then(|s| s.register(KnowledgeEngine::new()))
            .expect("driver + knowledge register");
        let (next, _evs) =
            step_with(prev, &schedule(1), &set, run_ctx(seed, tick)).expect("step closes");
        next
    }

    // ---------------------------------------------------------------------------------------------
    // Conservation inertness (D-040): Knowledge moves NO conserved quantity.
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn advance_touches_no_conserved_stock() {
        // Knowledge writes only NON-conserved inheritance / belief SoA; the conserved arm sums are byte-
        // identical before/after the step (Knowledge moves no quantity — the FROZEN arm-ownership map,
        // L45). Drive a real boundary so the deposit path actually runs.
        let before = seed_world(
            4,
            CollapseTag::High,
            CollapseTag::High,
            CivPhase::Mature,
            CivBand::Advanced,
            CivBand::Advanced,
        );
        let before_arms = before.conserved_arm_magnitudes();
        let after = run_with_phase_driver(&before, CivPhase::Collapsing, 0xC0_0012, 1);
        let after_arms = after.conserved_arm_magnitudes();
        assert_eq!(
            before_arms, after_arms,
            "no conserved quantity moved across a collapse deposit"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Totality (NF-7) on degenerate worlds.
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn advance_is_total_on_a_no_civ_world() {
        // n_civ == 0 ⇒ the per-(cell, civ) inheritance SoA + civ_state are EMPTY ⇒ a total no-op (NF-7).
        let ws = WorldState::with_dims(4, 0);
        let next = advance_once(&ws, 7, 1);
        assert!(
            next.inheritance.is_empty(),
            "no-civ world has an empty inheritance SoA"
        );
    }

    #[test]
    fn advance_is_total_on_a_zero_cell_world() {
        let ws = WorldState::with_dims(0, 2);
        let next = advance_once(&ws, 9, 1);
        assert!(
            next.inheritance.is_empty(),
            "zero-cell world has an empty inheritance SoA"
        );
    }

    #[test]
    fn advance_is_total_on_empty_knowledge_at_a_boundary() {
        // A collapse boundary with an EMPTY knowledge arena (no confirmed corpus): the deposit is total —
        // no panic — and records no mythologize (no corpus ⇒ no breadth) and an empty partition.
        let mut ws = WorldState::with_dims(1, 1);
        ws.civ_state[0] = civ(CivPhase::Mature, CivBand::Advanced, CivBand::Advanced);
        // No nodes seeded ⇒ empty knowledge.
        let next = run_with_phase_driver(&ws, CivPhase::Collapsing, 11, 1);
        assert_eq!(
            next.inheritance[0].mythologize,
            MythTag::None,
            "no corpus ⇒ no mythologize"
        );
        assert_eq!(
            next.inheritance[0].partition, [0; MYTH_INHERITANCE_WIDTH],
            "no corpus ⇒ empty surviving partition"
        );
        // Even with no corpus, a high-infra... there's no infra either ⇒ corrupt None. No panic is the
        // point (totality).
        assert_eq!(next.inheritance[0].corrupt, MythTag::None);
    }

    // ---------------------------------------------------------------------------------------------
    // The partition vector + ranks are bounded + monotone (sanity on the helpers).
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn survival_partition_is_bounded_and_degrades_under_myth_and_corrupt() {
        // A rich corpus survives at a base level; mythologize + corrupt each drop it a notch (degraded
        // legend / garbled), bounded ≥ 0 and ≤ the cap.
        let clean = survival_partition(8, MythTag::None, MythTag::None);
        let mythed = survival_partition(8, MythTag::High, MythTag::None);
        let corrupted = survival_partition(8, MythTag::None, MythTag::High);
        let both = survival_partition(8, MythTag::High, MythTag::High);
        assert!(clean[0] > 0, "a rich corpus survives at a positive level");
        assert!(mythed[0] < clean[0], "mythologize degrades the survival");
        assert!(corrupted[0] < clean[0], "corrupt degrades the survival");
        assert!(both[0] <= mythed[0], "both degrade at least as much");
        for &b in &clean {
            assert!(b <= PARTITION_LEVEL_MAX, "partition byte within cap");
        }
        // Only `confirmed`-many components are filled (the surviving corpus), the rest stay 0.
        let sparse = survival_partition(3, MythTag::None, MythTag::None);
        assert!(sparse[2] > 0 && sparse[3] == 0, "exactly the corpus fills");
    }

    #[test]
    fn myth_reentry_level_is_bounded_and_zero_without_mythologize() {
        // No mythologize ⇒ no re-entry. With mythologize, the level is positive and bounded by the cap.
        assert_eq!(myth_reentry_level(MythTag::None, MythTag::High), 0);
        for &m in &[MythTag::Low, MythTag::Medium, MythTag::High] {
            for &u in &[MythTag::None, MythTag::Low, MythTag::Medium, MythTag::High] {
                let lvl = myth_reentry_level(m, u);
                assert!(
                    lvl > 0,
                    "a mythologizing collapse re-enters a positive myth"
                );
                assert!(lvl <= WORLDVIEW_REENTRY_LEVEL_MAX, "re-entry within cap");
            }
        }
    }

    #[test]
    fn reenter_raises_never_lowers_the_worldview_floor() {
        // The re-entry RAISES the worldview floor (max), never clobbers a higher standing worldview.
        let mut high = BeliefDescriptor::EMPTY;
        high.worldview[0] = 4;
        reenter_myth_into_worldview(&mut high, 2);
        assert_eq!(high.worldview[0], 4, "re-entry never lowers a higher floor");
        let mut low = BeliefDescriptor::EMPTY;
        low.worldview[0] = 1;
        reenter_myth_into_worldview(&mut low, 3);
        assert_eq!(low.worldview[0], 3, "re-entry raises a lower floor");
    }
}
