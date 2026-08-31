//! Engine 7 (conceptual) / REGISTER `const ID = 8` — the **Science** engine (Fast tier), BACKLOG
//! `P2-ENGINE7-ADAPTER`, DECISIONS D-031 / D-033, SPEC §P2 engine-7 / `docs/architecture-build-plan.md`
//! (~243). It wires the VALIDATED `ages-science` bounded generate-and-select search LIVE into the
//! kernel as a thin ADAPTER — the algorithm is accepted in isolation (ages-science + the oracle
//! harness), so this module carries PLUMBING risk only and re-implements NO search logic.
//!
//! # REGISTER `const ID = 8`, RATE = Fast (D-033)
//!
//! Register slots 1..=7 are taken (1 Star, 2 Interior, 3 Climate, 4 Geology-deep, 5 Geology-surface,
//! 6 Life — D-020; 7 Senses/Minds — D-031). Science (the CONCEPTUAL engine 7) takes register slot `8`,
//! NOT 7 — the conceptual→register offset (D-033): the dual-tier Geology consumed an extra register
//! slot, so every P2 engine is offset by one. [`EngineSet::register`] enforces ID uniqueness, and the
//! engine_id is a [`DrawAddr`] field (NF-1), so the assignment is stable. It fires on the Fast tier
//! (per fine sub-step, after the Intermediate engines), reading the CURRENT sub-step's committed
//! physical + descriptor state.
//!
//! # The adapter pipeline (per `(cell, civ)` with a knowledge arena)
//!
//! For each `(cell, civ)` whose knowledge arena exists (`next.knowledge[cell * n_civ + civ]`, when
//! `n_civ > 0`), the adapter:
//!
//! 1. **Builds the observed channels** from the realized GATED-OBSERVABLE committed phenomena in
//!    `prev` (insolation, surface temperature, radiation dose, chemical/redox gradient proxies, the
//!    dynamo field) AS PERCEIVED by the cell's realized [`SenseModalitySet`] (engine 6's output — a
//!    modality gates which phenomena are observable). Each observable field becomes a
//!    [`RawObservation`] (an already-degraded sense-response sample) carried by an [`ObservedChannel`];
//!    the science search lowers it THROUGH [`ages_science::gate::observe`] — the gate is the SOLE
//!    observation writer (anti-omniscience, AC-P2-04).
//! 2. **Runs ONE** [`ages_science::search::step`] per `(cell, civ)`, which mutates the arena (inserts /
//!    confirms nodes / edges / publishes derived channels) within its versioned caps (AC-P2-06).
//!
//! # Anti-omniscience (AC-P2-04) — the data flow goes THROUGH the gate
//!
//! The adapter reads ONLY the OBSERVABLE physical SoA fields (`insolation` / `surface_temp` /
//! `radiation_dose` / `pressure` / `heat_flux` — and the global dynamo mode), each a `f64` PHYSICAL
//! field, and degrades it through [`ages_science::gate::observe`] into a qualitative summary. It NEVER
//! hands a true CONSERVED reservoir / `Stock` value into a model object: it does NOT read
//! `prev.carbon_arms()` / `prev.redox_arms()` (the conserved stocks) into a [`RawObservation`]; the
//! chemical / redox channels are built from the OBSERVABLE thermodynamic-state proxies (`pressure` ⇒
//! medium / chemical activity, `heat_flux` ⇒ redox-driving interior vigour), never the conserved
//! arm balances. The gate's output ([`ages_science::gate::GatedSummary`]) names no true value by
//! construction (the `ages-science` compile-fail firewall proves it at the type level); this adapter's
//! contribution is to route every observation THROUGH that gate.
//!
//! # Touches NO conserved stock (knowledge is NON-conserved)
//!
//! Knowledge / the per-cell model graph is NON-conserved. The adapter mutates ONLY the disjoint
//! [`WorldState::knowledge`] arenas; it NEVER calls `arms.transfer_*`, so conservation is TRIVIALLY
//! preserved (the host's per-invariant closure check sees an unchanged conserved sum).
//!
//! # The rotation-cursor persistence choice (NF-1)
//!
//! The science search's force-entertainment rotation cursor ([`ages_science::search::StepOutcome::rotation_cursor`])
//! is a per-`(cell, civ)` content-key POSITION. `WorldState` has NO field to persist it across macro
//! steps (it is search working-state, not committed render-determining world state). The adapter
//! therefore passes `prev_cursor = None` EVERY step and lets the search RE-DERIVE the rotation start
//! from the arena's current state each step. This is deterministic (NF-1) — `None` is a fixed input,
//! so two advances on the same `prev` + coordinates produce a byte-identical arena — and faithful to
//! the search's `prev_cursor` semantics (`None` = "start the rotation at the smallest below-floor key",
//! the documented wrap-to-start). The cursor's purpose (anti-stall churn over deep time) is served
//! across steps by the arena's PROGRESS state: a confirmed content-key is excluded from the frontier
//! (D-035 (a)), so the search advances regardless of cursor persistence.
//!
//! # Time-addressed draws (D-014 / NF-1)
//!
//! The search makes NO runtime-random draw; the one coordinate-addressed draw it computes (audit-
//! visible, never perturbing the content order — L40) is built from `seed` + `macro_tick` + `cell`
//! threaded from [`StepCtx`] + `engine_id = SCIENCE_ENGINE_ID (8)`, so any draw is coordinate-addressed
//! (NF-1) and per-cell independent.
#![allow(clippy::doc_markdown)] // domain jargon (SoA, NF-*, AC-*, D-0*, gate) reads better unbackticked

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, ChannelState, DerivedChannel, DynamoState, Event, KnowledgeArena, NodeId,
    PhenomenonId, SenseId, SenseModalitySet, StepError, WorldState, H, MAX_DERIVED_CHANNELS,
    MAX_EDGES,
};

use ages_constants::ConstantsTable;
use ages_science::channel::{Channel, JointSummary};
use ages_science::gate::{observe, RawObservation, SenseResponse};
use ages_science::graph::{confirmed_node_count, dependency_depth_cached, dependency_depth_memo};
use ages_science::search::{step as science_step, ObservedChannel, SCIENCE_ENGINE_ID};

/// The frozen `archetype_label` for a knowledge-CONFIRMED beat (BEATS-EMIT): a (cell, civ) arena's count
/// of [`ages_world::ConfirmationState::Confirmed`] nodes ROSE this firing — a hypothesis was newly
/// confirmed. A versioned label id in the Science engine's reserved range (DISTINCT from every other
/// engine's labels, incl. Knowledge's MYTHOLOGIZE 0x0C01). Reuses [`BeatKind`] — NO new event type, NO
/// feed-schema bump (NF-6).
const KNOWLEDGE_CONFIRMED_BEAT_LABEL: u16 = 0x0701;
/// The frozen `archetype_label` for a knowledge-OVERTURNED beat (BEATS-EMIT): a (cell, civ) arena's
/// confirmed-node count FELL this firing — a confirmation was retracted (overturned / evicted, the
/// `overturn_node` propagation). PROVISIONAL.
const KNOWLEDGE_OVERTURNED_BEAT_LABEL: u16 = 0x0702;

/// Engine 7's REGISTER `const ID = 8` (D-033 — conceptual engine 7 → register slot 8, NOT 7; the
/// dual-tier Geology consumed an extra register slot). Re-exports `ages_science`'s
/// [`SCIENCE_ENGINE_ID`] so the engine_id used in the engine's draw address (NF-1) and the host
/// register id are ONE value (single source of truth — a divergence would be a determinism footgun).
const SCIENCE_REGISTER_ID: u8 = SCIENCE_ENGINE_ID;

// =====================================================================================================
// Observation-channel basis (FROZEN per-channel sense/phenomenon ids). Each observable physical field
// maps to a distinct `(SenseId, PhenomenonId)` content-key, perceived through the cell's realized
// sense modality. The ids are an adapter-local versioned basis; perturbing them is a draw-schema bump,
// not a silent reorder. They are DISTINCT so each observable phenomenon is its own channel.
// =====================================================================================================

/// VISION sense id (bit 0 in engine 6's [`SenseModalitySet`]) — gates the INSOLATION phenomenon.
const SENSE_VISION: u16 = 0;
/// MECHANO sense id (bit 1) — gates the MEDIUM-PRESSURE phenomenon.
const SENSE_MECHANO: u16 = 1;
/// CHEMO sense id (bit 2) — gates the CHEMICAL / REDOX-GRADIENT phenomenon.
const SENSE_CHEMO: u16 = 2;
/// THERMO sense id (bit 3) — gates the SURFACE-TEMPERATURE phenomenon.
const SENSE_THERMO: u16 = 3;
/// ELECTRO / MAGNETO sense id (bit 4) — gates the DYNAMO-FIELD phenomenon.
const SENSE_ELECTRO: u16 = 4;
/// TOUCH sense id (bit 5) — gates the SURFACE-HAZARD (radiation-dose) contact phenomenon.
const SENSE_TOUCH: u16 = 5;

// --- Sense-modality BIT positions (mirror engine 6's frozen basis — `senses_minds.rs`). A modality bit
//     set in the cell's `SenseModalitySet` means that phenomenon is OBSERVABLE; absent ⇒ no channel. ---
/// Bit 0 — VISION (insolation observable).
const BIT_VISION: u8 = 0;
/// Bit 1 — MECHANO (medium pressure observable).
const BIT_MECHANO: u8 = 1;
/// Bit 2 — CHEMO (chemical / redox gradient observable).
const BIT_CHEMO: u8 = 2;
/// Bit 3 — THERMO (surface temperature observable).
const BIT_THERMO: u8 = 3;
/// Bit 4 — ELECTRO / MAGNETO (dynamo field observable).
const BIT_ELECTRO: u8 = 4;
/// Bit 5 — TOUCH (surface hazard / radiation dose observable).
const BIT_TOUCH: u8 = 5;

/// Phenomenon id `0` — the single physical phenomenon per sense channel (the per-sense observed field).
/// One phenomenon per modality keeps the channel basis minimal and distinct (the sense id carries the
/// channel identity); PROVISIONAL (D-006).
const PHENOMENON_FIELD: u16 = 0;

/// The sense-id BASE for a RE-INJECTED derived / published phase channel (F-M4-1). A published derived
/// channel sourced from arena slot `s` re-injects as content-key `(DERIVED_SENSE_BASE + s, source_node)`
/// — DISTINCT from every raw observed channel (sense ids 0..=5, phenomenon 0) AND distinct per published
/// slot, so the search forms a NEW co-periodic content-key node that COMPOSES atop the producer (it does
/// not collide with the raw base). The high base keeps the derived content-keys above the raw band.
/// PROVISIONAL versioned basis (D-006) — perturbing it is a draw-schema bump, not a silent reorder.
const DERIVED_SENSE_BASE: u16 = 0x1000;

/// The gate window a re-injected derived phase channel is degraded through — `[0.0, 8.0]`, a graded band
/// wide enough that the cross-field phase ramp (re-derived from two distinct committed observable fields)
/// lands a rich multi-band phase-lock pattern when the fields are genuinely phase-locked (so the
/// co-periodic clears `base - occam` on its joint merit, the D-035 (b) scoring). The two operand sweeps
/// are deterministic functions of committed observable state.
const DERIVED_WINDOW: (f64, f64) = (0.0, 8.0);

// --- Sense-response WINDOWS for the gate (PROVISIONAL, D-006). The `[threshold, ceiling]` window each
//     modality degrades its observable field through — chosen so the gate's banded resolution lands a
//     structured field in the interior levels (a richly-varying field registers + bands; a flat field
//     reads the floor). Each is a documented physical range for its phenomenon. ---
/// Insolation window (vision): `[0.1, 8.0]` — a usable graded light band (mirrors engine 6's vision
/// band edges; below it is dark, above it is a saturating glare).
const VISION_WINDOW: (f64, f64) = (0.1, 8.0);
/// Medium-pressure window (mechano): `[0.0, 4.0]` — vibration carried by a medium.
const MECHANO_WINDOW: (f64, f64) = (0.0, 4.0);
/// Chemical / redox-gradient window (chemo): `[0.0, 2.0]` over the OBSERVABLE redox-driving proxy
/// (interior vigour `heat_flux` modulated by medium) — NEVER the conserved redox arm balance.
const CHEMO_WINDOW: (f64, f64) = (0.0, 2.0);
/// Surface-temperature window (thermo): `[0.0, 2.0]` — the observable thermal regime.
const THERMO_WINDOW: (f64, f64) = (0.0, 2.0);
/// Dynamo-field window (electro): `[0.0, 1.0]` — the dynamo is a binary global mode (on = 1.0).
const ELECTRO_WINDOW: (f64, f64) = (0.0, 1.0);
/// Radiation-dose window (touch / surface hazard): `[0.0, 4.0]` — the observable surface hazard.
const TOUCH_WINDOW: (f64, f64) = (0.0, 4.0);

/// The discrimination MARGIN (relative-position units) within which the secondary field is said to TRACK
/// the primary (a genuine cross-field phase relation): the two fields' relative positions in their
/// respective windows must agree to within this fraction for the phase ramp to land on the contingency
/// grid's main DIAGONAL (a true in-phase lock). A wider gap scatters the joint mass OFF the diagonal →
/// low phase-lock support → the co-periodic is NOT confirmed. CALIBRATED to the VERIFIED grid-borne
/// floor-crossing: probing `derived_channel(..).phase_lock_support()` against the relative-position gap
/// shows support holds at `>= SUPPORT_FLOOR` (3) for every gap up to and including `0.166`, then drops to
/// 2 at gap `0.167` (and to 1 at gap `0.250`). So this margin is the LARGEST gap that still keeps the
/// phase ramp's joint mass on the contingency grid's main diagonal at `>= SUPPORT_FLOOR` distinct bands
/// (the co-periodic confirms); a wider gap scatters below the floor. Used by the discrimination predicate
/// [`CrossFieldPhase::is_phase_locked`] (a clarifying boundary the tests assert the grid-borne
/// discrimination against — pinned by a near-boundary fixture so a mutation of this constant fails a
/// test; the grid is the authoritative signal). PROVISIONAL (D-006).
#[cfg(test)]
const PHASE_TRACK_MARGIN: f64 = 0.166;

/// SCIENCE-PHASE-DISCRIMINATION (M7/P5): the GENUINE cross-field phase relation a re-injected derived
/// (phase) channel measures — a relation between TWO DISTINCT REAL committed OBSERVABLE fields, NOT a
/// `structuring > 0` synthesis (the L241 anti-diagonal-synthesis defect this fixes).
///
/// The two fields are the primary the base periodicity tracks (INSOLATION, perceived by VISION) and a
/// second distinct field (SURFACE TEMPERATURE, perceived by THERMO). Each is read RELATIVE to its own
/// gate window: `relative_position(field, window) ∈ [0, 1]`. A GENUINE cross-field phase relation = the
/// two fields occupy the SAME relative position in their windows (phase-locked: both rise / fall
/// together). [`derived_channel`] folds a phase RAMP from these two relative positions into the
/// consumer channel's contingency grid: when the relative positions AGREE (within
/// [`PHASE_TRACK_MARGIN`]) the ramp lands on the grid's main diagonal → high
/// [`ages_science::channel::JointSummary::phase_lock_support`] → the depth>0 co-periodic clears the
/// support floor and CONFIRMS. When the second field does NOT track the first (flat / pinned / at an
/// uncorrelated relative position) the ramp's two operands diverge → the joint mass scatters OFF the
/// diagonal → low phase-lock support → the co-periodic is NOT confirmed (the discrimination, AC 2).
///
/// Both fields are the SAME observable basis the raw channels use — NEVER a conserved `Stock`
/// (anti-omniscience, AC-P2-04). A pure `Copy` function of committed `prev` observable state (NF-1).
#[derive(Clone, Copy, Debug, PartialEq)]
struct CrossFieldPhase {
    /// The PRIMARY observable field (INSOLATION) the base periodicity tracks.
    primary: f64,
    /// The primary field's gate window `(lo, hi)` — its relative position is taken within this.
    primary_window: (f64, f64),
    /// The SECONDARY observable field (SURFACE TEMPERATURE) tested for a phase relation to the primary.
    secondary: f64,
    /// The secondary field's gate window `(lo, hi)`.
    secondary_window: (f64, f64),
}

impl CrossFieldPhase {
    /// The PRIMARY field's relative position in its window `∈ [0, 1]` (a degenerate / non-finite window
    /// or field reads `0.0`). Total / panic-free (NF-7).
    fn primary_position(self) -> f64 {
        relative_position(self.primary, self.primary_window)
    }

    /// The SECONDARY field's relative position in its window `∈ [0, 1]`. Total / panic-free (NF-7).
    fn secondary_position(self) -> f64 {
        relative_position(self.secondary, self.secondary_window)
    }

    /// Whether the two distinct fields are GENUINELY PHASE-LOCKED — their relative positions in their
    /// respective windows agree to within [`PHASE_TRACK_MARGIN`] AND the primary actually varies (a
    /// floor-pinned primary carries no phase to track). This is the clarifying boundary the tests assert
    /// the grid-borne discrimination against (a phase-locked input must confirm the depth>0 co-periodic,
    /// an unlocked input must not). It reads ONLY observable relative positions (never a conserved
    /// value). Pure / total (NF-7).
    #[cfg(test)]
    fn is_phase_locked(self) -> bool {
        let pa = self.primary_position();
        let ps = self.secondary_position();
        // A floor-pinned primary (no observable signal) carries no phase relation to confirm.
        if pa <= 0.0 {
            return false;
        }
        (pa - ps).abs() <= PHASE_TRACK_MARGIN
    }
}

/// A field's RELATIVE POSITION within its gate window `(lo, hi)`, clamped to `[0, 1]` — the fraction of
/// the window the field reaches (the gate's own banding axis). A degenerate window (`hi <= lo`), a
/// non-finite field, or a sub-floor field reads `0.0`. Pure / total / panic-free (NF-7). Reads no
/// conserved value — `field` is an OBSERVABLE physical field.
fn relative_position(field: f64, window: (f64, f64)) -> f64 {
    let lo = window.0;
    let hi = window.1;
    let span = hi - lo;
    if !field.is_finite() || !span.is_finite() || span <= 0.0 {
        return 0.0;
    }
    ((field - lo) / span).clamp(0.0, 1.0)
}

/// Engine 7 (conceptual) / register-id 8 — the Science engine (D-031 / D-033). ZERO-SIZED: all run
/// coordinates arrive per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`ScienceEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`science_engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScienceEngine;

impl ScienceEngine {
    /// Build the Science engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Engine for ScienceEngine {
    /// Register-id `8` (D-033): register slots 1..=7 are Star/Interior/Climate/Geology-deep/
    /// Geology-surface/Life/Senses-Minds; `8` is the next unused (conceptual engine 7 → register 8 —
    /// the conceptual→register offset). [`EngineSet::register`] enforces ID uniqueness.
    const ID: u8 = SCIENCE_REGISTER_ID;
    /// Fast tier: engine 7 fires PER fine sub-step, AFTER the Intermediate engines, reading the CURRENT
    /// sub-step's committed physical + descriptor state (D-031). It mutates only the NON-conserved
    /// knowledge arenas and moves no quantity, so it is order-robust regardless of `n_sub`.
    const RATE: RateClass = RateClass::Fast;

    /// Advance one fast-tier firing (D-031): for each `(cell, civ)` with a knowledge arena, build the
    /// observed channels from the realized gated-observable committed phenomena (perceived through the
    /// cell's sense modalities) and run ONE bounded `ages_science::search::step` per `(cell, civ)`,
    /// mutating the arena within its versioned caps (AC-P2-06).
    ///
    /// # Anti-omniscience (AC-P2-04)
    ///
    /// Every observation is routed THROUGH [`ages_science::gate::observe`] (inside the search's refresh
    /// phase) — the adapter feeds the OBSERVABLE physical fields only, never a conserved `Stock` value
    /// into a model object.
    ///
    /// # Totality (NF-7)
    ///
    /// `n_civ == 0` (no knowledge arenas) and empty channel sets are no-ops; every per-cell read is a
    /// total `.get(..).copied().unwrap_or(0.0)`; the search is panic-free. Moves no conserved quantity,
    /// so the host's closure check trivially passes. Deterministic (NF-1).
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        _arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        let n_civ = next.n_civ;
        if n_civ == 0 {
            // No civilizations ⇒ no knowledge arenas ⇒ nothing to search (total, NF-7).
            return Ok(());
        }

        // The versioned constants table — the SOURCE of every search cap (NF-3) + the draw-schema
        // version (NF-1). `advance` carries no `&ConstantsTable` (the frozen signature, §G — the table
        // reaches engines only through the Schedule), so the adapter sources the PROVISIONAL table; its
        // `caps` MATCH the WorldState arena's type-level H / MAX_EDGES / MAX_DERIVED_CHANNELS by
        // construction (LEARNINGS L09 / `caps_match`). A pure constructor — deterministic (NF-1).
        //
        // M7.6 (D-114 — tech-tree DEPTH): the search caps are profile-INVARIANT, so reconstructing
        // provisional is correct for them. But the two D-114 depth levers (`phase_primary_window_hi`,
        // `deep_chain_publish`) VARY by profile (civ_rich ≠ provisional) and therefore can NOT be read
        // from the reconstructed provisional table — they must come through the COMMITTED MIRROR in
        // `prev` (`from_header` copies them from the run's real constants table, exactly like
        // `differentiation_rate`). OVERRIDE the reconstructed values from the mirror so everything
        // downstream (`cross_field` window, `commit_best` deep-publish) sees the real profile. At the
        // provisional neutral mirror values (8.0 / 0.0) this is a no-op ⇒ byte-identical OD-7.
        let mut constants = ConstantsTable::provisional();
        constants.emergence.phase_primary_window_hi = prev.phase_primary_window_hi;
        constants.emergence.deep_chain_publish = prev.deep_chain_publish;

        // The planetary dynamo is a GLOBAL mode (the electro / magneto observable). On ⇒ a field to
        // observe; Off ⇒ the electro channel is absent (gated out, like a dead-dynamo world).
        let dynamo_on = matches!(prev.dynamo_state, DynamoState::On);

        let n_cells = next.n_cells;
        let depth_cap = constants.caps.graph_depth_cap;
        let seed = ctx.seed;
        let macro_tick = ctx.macro_tick;

        // PERF #2 (D-107 PERF re-profile) — PARALLELIZE the per-cell loop across CPU cores,
        // BYTE-IDENTICAL. The per-(cell, civ) work is INDEPENDENT across cells:
        //   * it WRITES ONLY `next.knowledge[cell * n_civ + civ]` (its own disjoint slot, via
        //     `Arc::make_mut`) — cells map to CONTIGUOUS idx ranges, so cell-chunks map to disjoint
        //     `next.knowledge` sub-slices (`split_at_mut`, SAFE non-aliasing `&mut`);
        //   * it READS only `prev` (immutable, shareable), `constants`, and `ctx` fields (Copy);
        //   * it touches NO conserved reservoir (`_arms` is unused — knowledge is NON-conserved, never
        //     summed) and the SEARCH itself pushes NO events (the BEATS-EMIT knowledge-confirmed/-overturned
        //     beats are emitted AFTER this loop, in a SINGLE SERIAL canonical-idx pass over `evs` — never
        //     from inside a parallel chunk, which would make the beat order thread-partition-dependent);
        //   * RNG is STATELESS coordinate-addressed (`rotation_draw` is a pure hash of seed+tick+cell,
        //     no shared stream), so per-pair draws are order-independent.
        // Because there is NO cross-pair float accumulation, the result is BYTE-IDENTICAL for ANY
        // partition count, so the thread count is read from hardware (NOT header-recorded). Each cell's
        // setup (`build_channels` etc.) is a PURE function of `prev` + cell, so recomputing it inside the
        // worker is byte-identical. Contrast: Technology CANNOT be parallelized (intentional intra-step
        // `arms` resource-contention path-dependence, L149).
        //
        // Choose the partition count from the hardware, clamped to `[1, n_cells]`. Fall back to a serial
        // sweep when `P == 1` or the world is tiny (avoids thread-spawn overhead — NF-7 totality holds on
        // empty/out-of-range chunks: each is a no-op).
        //
        // D-121: `AGES_SCIENCE_THREADS` env OVERRIDE — a CORPUS driver that parallelizes ACROSS seeds
        // (each seed sim on its own thread) sets this to `1` so the INNER per-cell science stays SERIAL,
        // avoiding N_seeds × hw oversubscription. The result is BYTE-IDENTICAL for ANY partition count
        // (the per-cell writes are disjoint, no cross-cell float accumulation — the parallelization
        // invariant), so forcing serial changes NOTHING but the thread count. Unset/invalid ⇒ hardware
        // default (the standard single-sim path keeps its ~2.45× inner parallelism). Total / no panic.
        let hw = std::env::var("AGES_SCIENCE_THREADS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&n| n >= 1)
            .unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(std::num::NonZeroUsize::get)
                    .unwrap_or(1)
            });
        let partitions = hw.clamp(1, n_cells.max(1));

        // Serial below this cell count (avoids thread-spawn overhead on tiny worlds; NF-7 holds).
        if partitions <= 1 || n_cells < 8 {
            // SERIAL fallback (P == 1 / tiny world): walk every cell over the full knowledge slice.
            science_cell_chunk(
                next.knowledge.as_mut_slice(),
                0,
                n_cells,
                n_civ,
                prev,
                &constants,
                dynamo_on,
                depth_cap,
                seed,
                macro_tick,
            );
        } else {
            // Split `0..n_cells` into `partitions` contiguous cell-chunks (ceil-balanced). Each chunk owns a
            // DISJOINT `&mut [Arc<..>]` sub-slice of `next.knowledge` covering exactly its cells' idx range
            // (`chunk_start_cell * n_civ .. chunk_end_cell * n_civ`), carved by repeated `split_at_mut`.
            let chunk_cells = n_cells.div_ceil(partitions);
            let prev_ref = prev; // shared immutable borrow across threads
            let constants_ref = &constants;
            let mut remaining: &mut [std::sync::Arc<
                KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>,
            >] = next.knowledge.as_mut_slice();

            std::thread::scope(|scope| {
                let mut cell_start = 0usize;
                while cell_start < n_cells {
                    let cell_end = (cell_start + chunk_cells).min(n_cells);
                    // The slice length for this chunk = (cells in chunk) * n_civ. Clamp to the remaining
                    // slice length (NF-7 totality: a short `knowledge` Vec yields a no-op tail).
                    let slice_len = (cell_end - cell_start)
                        .saturating_mul(n_civ)
                        .min(remaining.len());
                    let (chunk_slice, rest) = remaining.split_at_mut(slice_len);
                    remaining = rest;

                    scope.spawn(move || {
                        science_cell_chunk(
                            chunk_slice,
                            cell_start,
                            cell_end,
                            n_civ,
                            prev_ref,
                            constants_ref,
                            dynamo_on,
                            depth_cap,
                            seed,
                            macro_tick,
                        );
                    });

                    cell_start = cell_end;
                }
            });
        }

        // --- BEATS-EMIT: knowledge-CONFIRMED / -OVERTURNED beats. AFTER the (possibly parallel) search has
        //     committed every arena, do a SINGLE SERIAL pass over all (cell, civ) idx in CANONICAL ascending
        //     order, comparing the committed-`prev` arena's confirmed-node count to the just-written `next`
        //     arena's. A RISE = a hypothesis newly confirmed; a FALL = a confirmation retracted (overturned /
        //     evicted). Emitting HERE (not inside the parallel chunks, which push no events) keeps the beat
        //     order DETERMINISTIC (canonical idx order, independent of thread partitioning — NF-1) and adds NO
        //     draw + moves NO conserved quantity. Reuses `BeatKind` (NO feed-schema bump, NF-6). ---
        for idx in 0..next.knowledge.len() {
            let prev_confirmed = prev
                .knowledge
                .get(idx)
                .map_or(0, |a| confirmed_node_count(a));
            let next_confirmed = next
                .knowledge
                .get(idx)
                .map_or(0, |a| confirmed_node_count(a));
            if next_confirmed > prev_confirmed {
                evs.push(Event::Beat(BeatKind::at(
                    KNOWLEDGE_CONFIRMED_BEAT_LABEL,
                    macro_tick,
                )));
            } else if next_confirmed < prev_confirmed {
                evs.push(Event::Beat(BeatKind::at(
                    KNOWLEDGE_OVERTURNED_BEAT_LABEL,
                    macro_tick,
                )));
            }
        }

        Ok(())
    }
}

/// Process a CONTIGUOUS chunk of cells `[cell_start, cell_end)` — the per-cell work the serial loop did,
/// now factored so it can run on its own thread over a DISJOINT `&mut` knowledge sub-slice (PERF #2).
///
/// `chunk` is the sub-slice `next.knowledge[cell_start * n_civ .. cell_end * n_civ]` — its local index 0
/// is global idx `cell_start * n_civ`, so a global `idx = cell * n_civ + civ` maps to local
/// `idx - cell_start * n_civ`. Reads `prev` / `constants` / the scalar coords by shared ref. Writes ONLY
/// `chunk[..]` slots (`Arc::make_mut`), pushes no events, moves no conserved quantity — so concurrent
/// chunks over disjoint sub-slices are race-free in SAFE Rust and BYTE-IDENTICAL to the serial sweep
/// (each cell's setup is a pure function of `prev` + cell; the search's only draw is the stateless
/// coordinate-addressed `rotation_draw`). NF-7: out-of-range local indices are no-ops.
#[allow(clippy::too_many_arguments)]
fn science_cell_chunk(
    chunk: &mut [std::sync::Arc<KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>>],
    cell_start: usize,
    cell_end: usize,
    n_civ: usize,
    prev: &WorldState,
    constants: &ConstantsTable,
    dynamo_on: bool,
    depth_cap: u32,
    seed: u64,
    macro_tick: u64,
) {
    let base = cell_start.saturating_mul(n_civ); // global idx of `chunk[0]`
    for cell in cell_start..cell_end {
        let cell_index = u32::try_from(cell).unwrap_or(u32::MAX);

        // --- Read the OBSERVABLE physical state (proxies documented at module scope). Total reads;
        //     NEVER a conserved `Stock` (anti-omniscience). ---
        let insolation = finite_nonneg(prev.insolation.get(cell).copied().unwrap_or(0.0));
        let temp = finite_nonneg(prev.surface_temp.get(cell).copied().unwrap_or(0.0));
        let dose = finite_nonneg(prev.radiation_dose.get(cell).copied().unwrap_or(0.0));
        let medium = finite_nonneg(prev.pressure.get(cell).copied().unwrap_or(0.0));
        // The OBSERVABLE redox-driving proxy: interior vigour (`heat_flux`) modulated by the medium
        // — a thermodynamic-state observable, NOT the conserved redox arm balance (anti-omniscience).
        let vigour = finite_nonneg(prev.heat_flux.get(cell).copied().unwrap_or(0.0));
        let chemical_gradient = vigour * medium_factor(medium);

        // The cell's realized sense-modality set (engine 6's output) gates which phenomena are
        // OBSERVABLE — a modality absent ⇒ that channel does not exist for this cell.
        let modalities = prev
            .sense_modalities
            .get(cell)
            .copied()
            .unwrap_or(SenseModalitySet::EMPTY);

        // --- Build the observed channels: one per OBSERVABLE phenomenon (a sense bit set). Each
        //     observable field becomes a RawObservation degraded THROUGH the gate by the search. ---
        let channels = build_channels(
            modalities,
            insolation,
            medium,
            chemical_gradient,
            temp,
            dose,
            dynamo_on,
        );

        // SCIENCE-PHASE-DISCRIMINATION (M7/P5): the cross-field phase relation a re-injected derived
        // (phase) channel measures. It is a relation between TWO DISTINCT REAL committed observable
        // fields — the primary field the base periodicity tracks (INSOLATION, perceived by VISION)
        // and a SECOND distinct field (SURFACE TEMPERATURE, perceived by THERMO). A genuine
        // cross-field phase relation = the two fields occupy the SAME RELATIVE POSITION in their
        // observable windows (both extreme together / both moderate together — phase-locked). A
        // world where the second field tracks the first confirms the depth>0 co-periodic; a world
        // with NO real cross-field relation (the second field flat / pinned / mis-aligned) yields a
        // scattered grid → low phase-lock support → the co-periodic is NOT confirmed (the L241
        // anti-diagonal-synthesis discrimination defect, fixed). NEVER a conserved Stock — both
        // fields are the SAME observable basis the raw channels use. Deterministic — a pure function
        // of committed `prev` observable state.
        // D-114 (tech-tree DEPTH — band-1 fix): the primary window's HI edge is the civ_rich-gated
        // `phase_primary_window_hi` lever (provisional NEUTRAL 8.0 = the historical `VISION_WINDOW` hi ⇒
        // byte-identical OD-7; civ_rich ~1.3 puts a WARM world's insolation at a relative position that
        // MATCHES its temperature's, so the genuine "warm tracks bright" relation phase-locks and a
        // depth-1 co-periodic confirms ON MERIT). This CORRECTS the window scale; it does NOT widen
        // `PHASE_TRACK_MARGIN` (the anti-vacuity discrimination D-035 is preserved). The lo edge is
        // unchanged. `constants` here is the reconstructed provisional table with the two D-114 levers
        // OVERRIDDEN from the committed mirror (`prev`), so this reads the REAL run profile's value.
        let cross_field = CrossFieldPhase {
            primary: insolation,
            primary_window: (VISION_WINDOW.0, constants.emergence.phase_primary_window_hi),
            secondary: temp,
            secondary_window: THERMO_WINDOW,
        };

        // --- Run ONE bounded search step per (cell, civ), mutating that civ's knowledge arena. The
        //     search reads ONLY the post-gate readouts (anti-omniscience) and stays within its caps
        //     (AC-P2-06). The rotation cursor is RE-DERIVED each step (prev_cursor = None — see the
        //     module docs; deterministic, NF-1). ---
        for civ in 0..n_civ {
            let idx = cell.saturating_mul(n_civ).saturating_add(civ);

            // F-M4-1 RE-INJECTION: in ADDITION to the raw depth-0 channels, re-emit each PUBLISHED
            // derived (phase) channel committed in `prev`'s per-(cell,civ) arena as a DERIVED
            // ObservedChannel (`derived_source = Some((source, depth))`). This feeds the live search
            // a derived operand it can compose a depth>0 co-periodic ATOP — exactly what the isolated
            // oracle proved. Read from the COMMITTED `prev` arena (NOT `next`, which the search
            // mutates in-loop) in CANONICAL DerivedChannelId slot order, so the reinjection is a pure,
            // deterministic function of committed state (NF-1). Bounded by `max_derived_channels`.
            let derived_channels = match prev.knowledge.get(idx) {
                Some(prev_arena) => reinject_derived_channels(prev_arena, cross_field, depth_cap),
                None => Vec::new(),
            };

            // INACTIVE-PAIR FAST-SKIP (D-107 PERF re-profile — the M75-SPARSE-BIOSPHERE precedent).
            // The search's per-(cell, civ) cost (frontier GENERATE over the bootstrap-adjacency complete
            // graph + the anomaly fixed point) is paid on EVERY pair. But with NO channel to observe the
            // search is a proven NO-OP: `civ_channels` is empty ⇒ `admit_channels` yields nothing ⇒ the
            // frontier is empty ⇒ `commit_best` commits nothing (no insert/confirm/publish, no edge) and
            // `anomaly_fixed_point` over an empty frontier writes nothing — the arena ends BYTE-IDENTICAL
            // to its pre-step value. The cell's raw channels (`channels`) come from the cell's realized
            // sense modalities (NOT the arena), and the per-pair derived re-injection from `prev`'s
            // published channels; when BOTH are empty the pair has nothing to perceive, so we skip the
            // `make_mut` clone + the whole search. RNG-PARITY: the search's only draw is the STATELESS
            // coordinate-addressed `rotation_draw` (a pure hash of seed+tick+cell, computed but NEVER
            // used to perturb order, and addressed independently per pair — no shared RNG stream); a
            // skipped pair simply does not compute that unused hash, which cannot desync any other
            // pair's draw. (Skipping `make_mut` leaves the arena Arc shared — identical at the
            // serialized-record level, where Arc identity is invisible.)
            if channels.is_empty() && derived_channels.is_empty() {
                continue;
            }

            // The local slot in this chunk's disjoint sub-slice (`idx - base`). NF-7: an out-of-range
            // local index is a no-op (a short `knowledge` Vec / mis-sized chunk).
            let Some(arena_arc) = idx.checked_sub(base).and_then(|local| chunk.get_mut(local))
            else {
                continue;
            };
            // M75-CLONE-COW (D-102): `make_mut` clones-on-write only the one arena being written
            // (and only while still shared with the prior clone), keeping `prev` untouched.
            let arena = std::sync::Arc::make_mut(arena_arc);

            // The per-(cell,civ) channel set: the raw depth-0 channels PLUS the re-injected derived
            // operands. A clone of the raw set keeps the per-cell base channels intact across civs.
            let mut civ_channels = channels.clone();
            civ_channels.extend(derived_channels);

            let input = ages_science::search::StepInput {
                channels: &civ_channels,
                constants,
                seed,
                macro_tick,
                cell_index,
            };
            // The search mutates the arena (insert / confirm / publish, within caps). The outcome
            // is the search's working report; the adapter persists no cursor (NF-1 — None each step).
            let _ = science_step(arena, &input, None);
        }
    }
}

/// Build the observed channels for one cell: one [`ObservedChannel`] per OBSERVABLE phenomenon (a sense
/// modality bit set in `modalities`). Each observable physical field is wrapped as a [`RawObservation`]
/// (degraded sense-response samples) the search lowers THROUGH the gate — the adapter feeds the
/// OBSERVABLE field only, never a conserved value (anti-omniscience, AC-P2-04). A modality absent ⇒ that
/// phenomenon is NOT observable ⇒ no channel (the gate-observability gating engine 6's `sense_modalities`
/// expresses). All channels are RAW observed (`derived_source: None` — depth-0 candidate operands).
/// Bounded by the modality count (≤ 6); total / no panic.
fn build_channels(
    modalities: SenseModalitySet,
    insolation: f64,
    medium: f64,
    chemical_gradient: f64,
    temp: f64,
    dose: f64,
    dynamo_on: bool,
) -> Vec<ObservedChannel> {
    let mut channels: Vec<ObservedChannel> = Vec::new();

    // VISION ⇐ insolation (a usable light band gated by the vision modality).
    if modalities.has(BIT_VISION) {
        channels.push(raw_channel(SENSE_VISION, VISION_WINDOW, insolation));
    }
    // MECHANO ⇐ medium pressure (vibration carried by a medium).
    if modalities.has(BIT_MECHANO) {
        channels.push(raw_channel(SENSE_MECHANO, MECHANO_WINDOW, medium));
    }
    // CHEMO ⇐ the OBSERVABLE chemical / redox-gradient proxy (NOT the conserved redox arm).
    if modalities.has(BIT_CHEMO) {
        channels.push(raw_channel(SENSE_CHEMO, CHEMO_WINDOW, chemical_gradient));
    }
    // THERMO ⇐ surface temperature (the observable thermal regime).
    if modalities.has(BIT_THERMO) {
        channels.push(raw_channel(SENSE_THERMO, THERMO_WINDOW, temp));
    }
    // ELECTRO / MAGNETO ⇐ the dynamo field (a global mode; observable ONLY where the modality is
    // realized AND the dynamo is on — a dead dynamo offers no field to observe).
    if modalities.has(BIT_ELECTRO) && dynamo_on {
        channels.push(raw_channel(SENSE_ELECTRO, ELECTRO_WINDOW, 1.0));
    }
    // TOUCH ⇐ radiation dose (the observable surface hazard contact channel).
    if modalities.has(BIT_TOUCH) {
        channels.push(raw_channel(SENSE_TOUCH, TOUCH_WINDOW, dose));
    }

    channels
}

/// Build one RAW [`ObservedChannel`] for sense `sense` over its `[threshold, ceiling]` gate window,
/// carrying (a) a persisted [`JointSummary`] folded from a structured spread of the observable `field`
/// across the window — the structured-variation the search admits + scores the base periodicity on —
/// and (b) a strong registering [`RawObservation`] of the field for THIS step's passive-observation
/// support bonus. A richly-valued, in-window field spreads across the gate's bands (multiple occupied
/// derived / grid cells ⇒ structured variation > 0 ⇒ a confirmable base periodicity); a FLAT / zero
/// field collapses every sample to the floor band (single band ⇒ no spread ⇒ score 0 ⇒ no spurious
/// node — the non-vacuity guarantee). All observations are degraded THROUGH the gate ([`observe`]) —
/// the adapter feeds the OBSERVABLE field only, never a conserved value (anti-omniscience, AC-P2-04).
/// All-raw operand (`derived_source: None`) — a depth-0 candidate operand. Bounded / total / no panic.
fn raw_channel(sense: u16, window: (f64, f64), field: f64) -> ObservedChannel {
    let response = SenseResponse::linear(window.0, window.1);
    let mut channel = Channel::new(SenseId(sense), PhenomenonId(PHENOMENON_FIELD));

    // Fold a STRUCTURED spread of the observable field across the gate window into the channel's joint
    // summary: a co-varying pair (A rises across the window scaled by the field, B falls) so a
    // non-trivial field occupies multiple derived / grid bands (an anti-diagonal contingency pattern →
    // structured_variation > 0). The spread MAGNITUDE scales with the field, so a zero / out-of-band
    // field produces NO spread (every sample reads the floor) → score 0 → no spurious admission. Each
    // sample is lowered THROUGH the gate (`observe`) — the sole observation writer (AC-P2-04).
    let v = finite_nonneg(field);
    let lo = window.0.max(0.0);
    let hi = window.1.max(lo);
    let span = (hi - lo).max(0.0);
    let reach = (v / hi.max(1.0)).clamp(0.0, 1.0); // field strength as a fraction of the window
    let mut summ = JointSummary::empty();
    // OBSERVABILITY GATE (M-OVERTURN fix): fold a structured spread ONLY when the field is genuinely
    // observable — i.e. its PEAK in-window sample clears the sensing threshold (`registered`). A dead /
    // out-of-window field (`reach == 0`, or too weak to clear the modality threshold) collapses every
    // sample to the floor band; the OLD code folded that degenerate single point 5× anyway, occupying
    // 1 grid cell + 1 derived band ⇒ a spurious `structured_variation == 2`. That floor-of-2 is what put
    // `OVERTURN_FLOOR` (score < 1) permanently out of reach, so a confirmed base node whose field went
    // dead could never be retired (overturn was dead code). Leaving the summary EMPTY here yields
    // `structured_variation == 0`, so such a node now scores below the overturn floor and IS retired.
    // A live field folds all five samples EXACTLY as before ⇒ its score is byte-identical (OD-7); only a
    // dead field changes (2 → 0). Reads only the gated observable (anti-omniscience-safe, AC-P2-04).
    let peak = observe(&RawObservation::new(response, &[lo + span * reach]));
    if peak.registered() {
        for k in 0..=4u8 {
            // An in-window sample rising with k (scaled to the field's strength), B the mirror falling —
            // a structured anti-diagonal co-variation across the gate bands.
            let frac = f64::from(k) / 4.0;
            let a = lo + span * frac * reach;
            let b = lo + span * (1.0 - frac) * reach;
            let ga = observe(&RawObservation::new(response, &[a]));
            let gb = observe(&RawObservation::new(response, &[b]));
            summ.observe_joint(&ga, &gb);
        }
    }
    *channel.summary_mut() = summ;

    // This step's passive-observation sample (a strong registering observation of the field) — the
    // +registered / +saturated support bonus (AC-P2-05 anti-stall). 3 samples ≤ MAX_SAMPLES; total.
    let samples = [v, v, v];
    ObservedChannel {
        channel,
        observation: RawObservation::new(response, &samples),
        derived_source: None,
    }
}

/// Re-inject every PUBLISHED derived (phase) channel committed in `prev_arena` as a DERIVED
/// [`ObservedChannel`] the live search can compose a depth>0 co-periodic ATOP (F-M4-1, audit finding —
/// closes the gap where the live adapter only ever fed raw depth-0 channels so the live engine stayed
/// pinned at depth 0 even though [`ages_science::search::step`] supports depth>0).
///
/// # The read (CANONICAL order, committed `prev` — NF-1)
///
/// Scans `prev_arena.derived` in STABLE [`ages_world::DerivedChannelId`] SLOT order (never an unsorted
/// map, never a float) and re-emits each [`DerivedChannel::Live`] whose [`ChannelState`] is `Active`
/// (its publishing node is Confirmed — the D-032 co-periodic prerequisite). `prev_arena` is the
/// COMMITTED arena (the immutable search input), NOT the `next` arena the search mutates in-loop, so the
/// reinjection is a pure deterministic function of committed state. The producer [`NodeId`] is a slot ref
/// that is identical in `next` (a clone of `prev` at fire start), so the search's `producer_is_publishing`
/// gate sees the same Active channel.
///
/// # The depth carry + cap guard (NF-3)
///
/// Each re-injected channel carries `derived_source = Some((source, source_depth))` where `source_depth`
/// is the producer node's [`dependency_depth`] in `prev_arena` — so the search forms a `1 + source_depth`
/// co-periodic (the operand-kind depth, D-032). A channel whose composition would EXCEED `graph_depth_cap`
/// (`source_depth + 1 > cap`) is NOT fed (the search's own cap enforcement also holds; we never feed an
/// over-cap depth). The re-injected count is bounded by the arena's `max_derived_channels` slot count.
///
/// # The shape (a GENUINE cross-field phase relation — SCIENCE-PHASE-DISCRIMINATION, M7/P5)
///
/// Each re-injected channel gets a DISTINCT content-key `(DERIVED_SENSE_BASE + slot, source_node)` (above
/// the raw band, distinct per published slot) and a [`JointSummary`] whose contingency grid is folded
/// from the ACTUAL cross-field phase relation between two distinct REAL committed observable fields
/// (the [`CrossFieldPhase`]): when the two fields are genuinely phase-locked the grid mass lands on the
/// main diagonal (high phase-lock support → the co-periodic confirms); when there is NO real relation
/// the mass scatters OFF the diagonal (low support → the co-periodic is NOT confirmed). This REPLACES
/// the L241 `structuring > 0` anti-diagonal synthesis (which always confirmed given a publisher + a
/// nonzero field). NEVER reads a conserved Stock. Bounded / total / no panic (NF-7).
fn reinject_derived_channels<const HH: usize, const EE: usize, const DD: usize>(
    prev_arena: &KnowledgeArena<HH, EE, DD>,
    cross_field: CrossFieldPhase,
    graph_depth_cap: u32,
) -> Vec<ObservedChannel> {
    let mut out: Vec<ObservedChannel> = Vec::new();
    // D-119 PERF: build the cap-independent longest-chain memo ONCE per arena (LAZILY, on the first
    // live slot — an arena with no published channel pays nothing) and do O(1) cached lookups per slot
    // — instead of `dependency_depth` PER SLOT, which REBUILDS the whole O(nodes+edges) memo each call
    // (the exact D-107 memo-rebuild anti-pattern; at ~128 live slots this was ~128× the memo cost per
    // (cell,civ) per step). BYTE-IDENTICAL: `dependency_depth(a, id, cap) == dependency_depth_cached(
    // &dependency_depth_memo(a), id, cap)` by construction (graph.rs — one source of truth).
    let mut depth_memo: Option<Vec<u32>> = None;
    // CANONICAL DerivedChannelId slot order (NF-1) — never a map iteration.
    for slot in 0..prev_arena.derived.capacity() {
        let Some(&DerivedChannel::Live {
            source,
            state: ChannelState::Active,
        }) = prev_arena.derived.get(slot)
        else {
            continue; // Empty / Deprecated / Retired slots carry no live phase signal — skip.
        };
        // The producer's dependency depth in the COMMITTED arena (the operand-kind depth, D-032),
        // via the hoisted memo (built on first use). Bounded by `graph_depth_cap`.
        let memo = depth_memo.get_or_insert_with(|| dependency_depth_memo(prev_arena).to_vec());
        let source_depth = dependency_depth_cached(memo, source, graph_depth_cap);
        // CAP GUARD (NF-3): the co-periodic atop this operand would sit at `source_depth + 1`. If that
        // would exceed the cap, do NOT feed it (never feed an over-cap depth).
        if source_depth.saturating_add(1) > graph_depth_cap {
            continue;
        }
        // After the cap guard `source_depth < graph_depth_cap`; the cap is a small u8-range depth, so
        // the cast is lossless. `u8::MAX` is a never-taken total fallback (NF-7).
        let depth = u8::try_from(source_depth).unwrap_or(u8::MAX);
        // A DISTINCT content-key per published slot (above the raw band) so the co-periodic is a NEW node.
        let sense = DERIVED_SENSE_BASE.saturating_add(u16::try_from(slot).unwrap_or(u16::MAX));
        out.push(derived_channel(sense, source.0, source, depth, cross_field));
    }
    out
}

/// Build ONE re-injected DERIVED [`ObservedChannel`] (F-M4-1 + SCIENCE-PHASE-DISCRIMINATION, M7/P5) — a
/// published phase channel re-emitted as a derived operand the search composes a depth>0 co-periodic
/// atop. Flags `derived_source = Some((source, source_depth))` (operand kind `Derived`, D-032); the
/// content-key `(sense, phenomenon)` is DISTINCT from every raw channel + per published slot.
///
/// # The contingency grid is a GENUINE cross-field phase relation (not an L241 synthesis)
///
/// The consumer channel's [`JointSummary`] grid is folded from the ACTUAL phase relation between the two
/// distinct REAL committed observable fields in `cross_field`. A phase RAMP `frac ∈ {0,…,1}` drives two
/// operands: operand A walks the PRIMARY field's relative window position scaled by the ramp
/// (`primary_position · frac`), operand B walks the SECONDARY field's relative position by the SAME ramp
/// (`secondary_position · frac`). When the two fields occupy the SAME relative position (phase-locked,
/// `is_phase_locked`), A and B land in the SAME band at every ramp step → the joint mass concentrates on
/// the grid's MAIN DIAGONAL `grid[k][k]` → high [`ages_science::channel::JointSummary::phase_lock_support`]
/// → the co-periodic clears `(base - occam)` and CONFIRMS (D-035 (b)). When the second field does NOT
/// track the first (flat / pinned / at an uncorrelated relative position) the two operands diverge → the
/// mass scatters OFF the diagonal → low phase-lock support → the co-periodic is NOT confirmed (the
/// discrimination — AC 2; the L241 anti-diagonal-synthesis defect fixed).
///
/// Each sample is lowered THROUGH the gate (`observe`) — the sole observation writer (AC-P2-04). Both
/// fields are committed OBSERVABLE state, NEVER a conserved Stock. Bounded / total / no panic (NF-7).
fn derived_channel(
    sense: u16,
    phenomenon: u16,
    source: NodeId,
    source_depth: u8,
    cross_field: CrossFieldPhase,
) -> ObservedChannel {
    let response = SenseResponse::linear(DERIVED_WINDOW.0, DERIVED_WINDOW.1);
    let mut channel = Channel::new(SenseId(sense), PhenomenonId(phenomenon));

    let lo = DERIVED_WINDOW.0.max(0.0);
    let hi = DERIVED_WINDOW.1.max(lo);
    let span = (hi - lo).max(0.0);
    // The two operands' relative positions in their OWN windows — the genuine cross-field phase the
    // co-periodic discriminates on. Each is a deterministic function of a committed observable field.
    let pa = cross_field.primary_position();
    let ps = cross_field.secondary_position();
    // The PHASE GAP between the two distinct real fields' relative positions. A genuine phase relation =
    // a small gap (the secondary tracks the primary). The gap SHIFTS operand B's ramp off operand A's:
    // a zero gap leaves B==A (a full main-diagonal sweep → strong phase-lock support), a large gap
    // shifts B's band trajectory off A's (off-diagonal scatter → weak support → the co-periodic is NOT
    // confirmed). A floor-pinned primary (`pa == 0`) carries no phase, so the gap is forced large
    // (the non-vacuity / no-real-relation guarantee). Both operands sweep the FULL window so a genuine
    // lock spreads multi-band diagonal mass (≥ SUPPORT_FLOOR), not a single low-band cell.
    let gap = if pa <= 0.0 { 1.0 } else { (ps - pa).abs() };
    let mut summ = JointSummary::empty();
    for k in 0..=4u8 {
        let frac = f64::from(k) / 4.0;
        // A sweeps the FULL window (band 0→top). B sweeps the full window SHIFTED by the phase gap:
        // locked fields (gap≈0) ⇒ B tracks A band-for-band (main diagonal); an unlocked / pinned field
        // (gap large) ⇒ B's bands land off A's (off-diagonal scatter). Clamped to the window (total).
        let a = lo + span * frac;
        let b = (lo + span * (frac + gap)).clamp(lo, hi);
        let ga = observe(&RawObservation::new(response, &[a]));
        let gb = observe(&RawObservation::new(response, &[b]));
        summ.observe_joint(&ga, &gb);
    }
    *channel.summary_mut() = summ;

    // This step's passive-observation sample (a strong registering observation) — the +registered
    // support bonus. The PRIMARY field's in-window value carries the registering phase signal; 3 samples
    // ≤ MAX_SAMPLES; total. NEVER a conserved Stock.
    let v = (lo + span * pa).clamp(lo, hi);
    let samples = [v, v, v];
    ObservedChannel {
        channel,
        observation: RawObservation::new(response, &samples),
        derived_source: Some((source, source_depth)),
    }
}

/// The medium factor modulating the OBSERVABLE chemical / redox-gradient proxy — a bounded `(0, 1]`
/// attenuation rising toward 1 with medium density (a denser medium carries a stronger observable
/// chemical gradient). Rational, total (NF-7). Never reads a conserved value.
fn medium_factor(medium: f64) -> f64 {
    // 1 - 1/(1+medium) ∈ [0, 1): a denser medium ⇒ a stronger observable gradient. Plus a small floor
    // so a present medium always carries SOME observable gradient. Bounded, rational.
    let m = medium.max(0.0);
    (m / (1.0 + m)).clamp(0.0, 1.0)
}

/// Map any input to a finite, non-negative value (`NaN` / `∞` → `0.0`). Keeps the observable reads TOTAL
/// (NF-7) — a non-finite physical field must not produce a `NaN` sample or escape a gate window.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Science engine (engine 7, register-id 8).
///
/// This is the SEPARATE single-engine set the P2-INTEGRATION task (Wave 6) composes into the full
/// 6 + 7 engine set. It is NOT added to `life::full_life_set` (which the P1 golden-byte tests pin) —
/// adding engine 7 there would change the committed knowledge arenas and perturb those frozen records.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `8` — but the result is surfaced honestly, NF-7).
pub fn science_engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(ScienceEngine::new())
}

#[cfg(test)]
#[allow(
    clippy::float_cmp,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_science::gate::N_GATE_LEVELS;
    use ages_science::graph::{live_node_count, max_graph_depth};
    use ages_world::{H, MAX_DERIVED_CHANNELS, MAX_EDGES};

    const TEST_DSV: u16 = 1;

    /// SCIENCE-FORM-FIT adapter link: an EXTREME observable field (at/past its gate window's ceiling)
    /// reaches the search as a SATURATED top-band gated level, and a mid-window field as a mid band —
    /// the environment-side halves of the form-fit chain. Together with the search-side tests
    /// (`edge_pinned_pair_entertains_threshold_first`), this pins the full path: an extreme-regime
    /// cell's channel pair carries an edge-pinned banded pattern ⇒ the Threshold form is entertained
    /// first there — the fire road opens where the world's fields actually visit their edges, and
    /// NOT on a temperate mid-band world.
    #[test]
    fn extreme_field_reaches_the_search_as_a_saturated_edge_level() {
        // A field far past the thermo ceiling (a hot / regime-edge cell): saturated top band.
        let hot = raw_channel(SENSE_THERMO, THERMO_WINDOW, 1000.0);
        let hot_gate = observe(&hot.observation);
        assert!(hot_gate.saturated(), "an over-ceiling field saturates");
        assert_eq!(
            hot_gate.level(),
            N_GATE_LEVELS - 1,
            "a saturated field is pinned at the TOP band (the regime edge the Threshold fit reads)"
        );
        // A mid-window field (a temperate cell): a registered INTERIOR band, not an edge.
        let mild = raw_channel(SENSE_THERMO, THERMO_WINDOW, 1.0);
        let mild_gate = observe(&mild.observation);
        assert!(mild_gate.registered() && !mild_gate.saturated());
        assert!(
            mild_gate.level() > 0 && mild_gate.level() < N_GATE_LEVELS - 1,
            "a mid-window field sits in an interior band — no threshold signature"
        );
    }

    /// A genuinely PHASE-LOCKED cross-field input: the two distinct real fields occupy the SAME relative
    /// position in their windows (gap ≈ 0). The POSITIVE discrimination fixture — the depth>0 co-periodic
    /// MUST confirm. insolation rel pos (3.95-0.1)/7.9 ≈ 0.487; surface_temp rel pos 0.974/2.0 ≈ 0.487.
    fn locked_phase() -> CrossFieldPhase {
        CrossFieldPhase {
            primary: 3.95,
            primary_window: VISION_WINDOW,
            secondary: 0.974,
            secondary_window: THERMO_WINDOW,
        }
    }

    /// A NON-tracking cross-field input: the secondary sits at an UNCORRELATED relative position (near its
    /// floor) far from the primary's (gap ≈ 0.49 ≫ PHASE_TRACK_MARGIN). The NEGATIVE discrimination
    /// fixture — the depth>0 co-periodic must NOT confirm. insolation rel pos ≈ 0.487; surface_temp ≈ 0.01.
    fn unlocked_phase() -> CrossFieldPhase {
        CrossFieldPhase {
            primary: 3.95,
            primary_window: VISION_WINDOW,
            secondary: 0.02,
            secondary_window: THERMO_WINDOW,
        }
    }

    /// Build a `CrossFieldPhase` whose two fields' relative positions differ by exactly `gap` (the primary
    /// fixed at a mid-band rel position ≈ 0.487, the secondary placed `gap` above it within THERMO). Used
    /// to probe the grid floor-crossing against the predicate boundary at the exact margin.
    fn phase_with_gap(gap: f64) -> CrossFieldPhase {
        let pa = relative_position(3.95, VISION_WINDOW);
        let ps = (pa + gap).clamp(0.0, 1.0);
        let secondary = THERMO_WINDOW.0 + (THERMO_WINDOW.1 - THERMO_WINDOW.0) * ps;
        CrossFieldPhase {
            primary: 3.95,
            primary_window: VISION_WINDOW,
            secondary,
            secondary_window: THERMO_WINDOW,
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

    fn only_set() -> EngineSet {
        science_engine_set().expect("science id 8 registers")
    }

    /// A perceiving world: `n_cells` cells × `n_civ` civs, each cell with rich, richly-VARYING observable
    /// physical state and a FULL realized sense-modality set (engine-6-style output) so every phenomenon
    /// is observable and structured. Built by hand (no engine-6 dependency — we set the descriptors
    /// directly, the inputs engine 7 reads).
    fn perceiving_world(n_cells: usize, n_civ: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            // Richly-varying observable fields so the gate sees structured, registering observations.
            let insol = 1.0 + 0.5 * c as f64;
            ws.insolation[c] = insol;
            // SURFACE TEMPERATURE genuinely PHASE-LOCKED to insolation: it occupies the SAME relative
            // position in its own (THERMO) window as insolation does in the VISION window (a real
            // cross-field phase relation — the secondary tracks the primary). This is what makes the
            // depth>0 co-periodic confirmable in this perceiving world (SCIENCE-PHASE-DISCRIMINATION):
            // a world whose second field does NOT track the first does NOT confirm it (the negative
            // discrimination tests below). rel_pos(insol, VISION) ∈ [0,1] → mapped into THERMO_WINDOW.
            let rel = relative_position(insol, VISION_WINDOW);
            ws.surface_temp[c] = THERMO_WINDOW.0 + (THERMO_WINDOW.1 - THERMO_WINDOW.0) * rel;
            ws.radiation_dose[c] = 0.5 + 0.2 * c as f64;
            ws.pressure[c] = 1.0 + 0.4 * c as f64;
            ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
            // A full realized modality set (all six bits) so every phenomenon is observable.
            ws.sense_modalities[c] = SenseModalitySet(0b11_1111);
        }
        ws.dynamo_state = DynamoState::On;
        ws
    }

    /// Drive engine 7 alone on `prev` for one macro step; return the committed `next`.
    fn advance_once(prev: &WorldState, seed: u64) -> WorldState {
        let (next, _evs) = step_with(prev, &schedule(1), &only_set(), run_ctx(seed, 1))
            .expect("engine 7 step closes");
        next
    }

    /// Drive engine 7 alone for `steps` macro steps; return the final committed state.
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

    /// A perceiving world like [`perceiving_world`] (the base periodicity still bootstraps + publishes)
    /// that differs in exactly TWO ways: (1) the PRIMARY (insolation) sits in a HIGHER magnitude band
    /// (`4.0 + 0.5·c` vs `1.0 + 0.5·c`) — this is REQUIRED, not incidental: a low primary gives a small
    /// relative position whose gap to a floor-pinned secondary would be accidentally small (the L87
    /// negative-fixture trap), so the negative world needs a high-band primary (rel pos ≈ 0.5) to make the
    /// gap genuinely large; (2) the SECONDARY field (surface temperature) does NOT track the primary — it
    /// is PINNED near its window floor, at a relative position UNCORRELATED with insolation's. The
    /// secondary's NON-tracking is the DISCRIMINATING cause (proven by the headline test: forcing the
    /// secondary to track flips the assertion). There is NO genuine cross-field phase relation, so the
    /// re-injected derived (phase) channel's contingency grid scatters off the diagonal → low phase-lock
    /// support → the depth>0 co-periodic is NOT confirmed (the negative discrimination — AC 2). Every
    /// OTHER raw channel (radiation_dose / pressure / heat_flux / modalities / dynamo) is set EXACTLY as
    /// in `perceiving_world`.
    fn non_tracking_world(n_cells: usize, n_civ: usize) -> WorldState {
        let mut ws = WorldState::with_dims(n_cells, n_civ);
        for c in 0..n_cells {
            // A HIGH-band insolation (primary relative position ≈ 0.5+) so the primary genuinely carries a
            // phase — paired with a secondary PINNED near its floor that does NOT track it. The relative
            // gap (≈ 0.49) is far above PHASE_TRACK_MARGIN, so there is NO genuine cross-field relation.
            let insol = 4.0 + 0.5 * c as f64;
            ws.insolation[c] = insol;
            // PINNED secondary: a constant near the THERMO floor, NOT tracking insolation's relative
            // position. rel pos ≈ 0.01 ≪ insolation's ≈ 0.5 → gap ≫ PHASE_TRACK_MARGIN → no phase lock.
            ws.surface_temp[c] = 0.02;
            ws.radiation_dose[c] = 0.5 + 0.2 * c as f64;
            ws.pressure[c] = 1.0 + 0.4 * c as f64;
            ws.heat_flux[c] = 0.6 + 0.3 * c as f64;
            ws.sense_modalities[c] = SenseModalitySet(0b11_1111);
        }
        ws.dynamo_state = DynamoState::On;
        ws
    }

    // =================================================================================================
    // Register-id 8 + no collision (D-033).
    // =================================================================================================

    #[test]
    fn register_gives_engine_id_eight() {
        // D-033: Science (conceptual engine 7) registers at register-id 8, NOT 7.
        assert_eq!(ScienceEngine::ID, 8);
        assert_eq!(SCIENCE_REGISTER_ID, 8);
        assert_eq!(
            SCIENCE_ENGINE_ID, 8,
            "engine_id matches the science crate's draw addr"
        );
        assert!(science_engine_set().is_ok());
    }

    #[test]
    fn registers_alongside_engines_one_through_seven_without_collision() {
        // Registering engine 7 (id 8) alongside ids 1..=7 (incl. senses-minds id 7) succeeds — no
        // DuplicateId. We register a fixture engine for each id 1..=7, then add Science at id 8.
        use ages_engine::Engine as EngineTrait;

        // The senses-minds engine occupies register id 7; Science must not collide with it.
        let with_six = crate::senses_minds::engine_set().expect("senses-minds id 7 registers");
        let with_seven = with_six.register(ScienceEngine::new());
        assert!(
            with_seven.is_ok(),
            "Science (id 8) registers alongside senses-minds (id 7) without collision"
        );
        // And the ids are distinct (8 != 7).
        assert_ne!(
            ScienceEngine::ID,
            crate::senses_minds::SensesMindsEngine::ID
        );
        assert_eq!(
            <crate::senses_minds::SensesMindsEngine as EngineTrait>::ID,
            7
        );
    }

    // =================================================================================================
    // Engine 7 steps a seeded world: a confirmable knowledge node appears for a perceiving lineage,
    // caps respected (AC-P2-06).
    // =================================================================================================

    #[test]
    fn engine_seven_grows_a_confirmable_node_on_a_perceiving_cell() {
        // The headline (AC-P2-06 live path): a perceiving cell (full sense modalities + structured
        // observable phenomena) with a knowledge arena grows a CONFIRMED knowledge node over a run.
        let prev = perceiving_world(1, 1);
        // arena starts empty.
        assert_eq!(
            live_node_count(&prev.knowledge[0]),
            0,
            "genesis-empty arena"
        );
        let next = run_many(&prev, 0x5C1E_8CE0_u64, 8);
        let arena = &next.knowledge[0];
        assert!(
            live_node_count(arena) >= 1,
            "a perceiving lineage grows at least one knowledge node (got {})",
            live_node_count(arena)
        );
        // Caps respected (AC-P2-06): the arena stays within H / edges / derived / depth bounds.
        assert!(
            live_node_count(arena) <= H,
            "live node count within the H cap"
        );
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;
        assert!(
            max_graph_depth(arena, cap + 4) <= cap,
            "graph depth within the cap (measured with headroom)"
        );
    }

    #[test]
    fn knowledge_confirmed_beat_fires_on_the_step_a_node_is_first_confirmed() {
        // BEATS-EMIT: on the step a (cell, civ) arena's confirmed-node count RISES, the engine emits the
        // KNOWLEDGE_CONFIRMED beat (0x0701). We step a perceiving world one macro tick at a time, tracking
        // the committed confirmed-count; on the FIRST step it increases, that step's events MUST carry a
        // confirmed beat (and a step with NO increase must NOT carry one — the beat tracks the transition).
        let set = only_set();
        let mut ws = perceiving_world(1, 1);
        let mut prev_confirmed = confirmed_node_count(&ws.knowledge[0]);
        let mut saw_first_confirm = false;
        for t in 0..16u64 {
            let (next, evs) = step_with(&ws, &schedule(1), &set, run_ctx(0x5C1E_8CE0, t + 1))
                .expect("step closes");
            let now_confirmed = confirmed_node_count(&next.knowledge[0]);
            let beat = evs.iter().any(|e| matches!(
                e,
                Event::Beat(BeatKind { archetype_label, .. }) if *archetype_label == KNOWLEDGE_CONFIRMED_BEAT_LABEL
            ));
            if now_confirmed > prev_confirmed {
                assert!(
                    beat,
                    "a confirmed-count RISE (step {t}) emits the knowledge-confirmed beat"
                );
                saw_first_confirm = true;
            } else if now_confirmed == prev_confirmed {
                assert!(
                    !beat,
                    "no confirmed-count change (step {t}) ⇒ no knowledge-confirmed beat"
                );
            }
            prev_confirmed = now_confirmed;
            ws = next;
            if saw_first_confirm {
                break;
            }
        }
        assert!(
            saw_first_confirm,
            "the perceiving world confirms at least one node over the run"
        );
    }

    #[test]
    fn caps_respected_over_a_long_run() {
        // AC-P2-06 over deep time: the arena never exceeds its caps no matter how far we step.
        let prev = perceiving_world(2, 1);
        let next = run_many(&prev, 0xCA95_0007_u64, 200);
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;
        for arena in &next.knowledge {
            assert!(live_node_count(arena) <= H, "H cap respected");
            assert!(
                max_graph_depth(arena, cap + 4) <= cap,
                "depth cap respected"
            );
        }
    }

    // =================================================================================================
    // Anti-omniscience (live): the adapter feeds observations ONLY through the gate. We assert by
    // construction that the channels carry only OBSERVABLE physical fields, never a conserved Stock.
    // =================================================================================================

    #[test]
    fn observations_flow_only_through_the_gate_no_conserved_value() {
        // The adapter builds channels from OBSERVABLE physical fields and routes them through the gate
        // (the search's refresh phase calls `gate::observe`). Here we confirm the ADAPTER's data flow:
        // `build_channels` produces only RawObservations (the gate's input boundary) over observable
        // fields — there is no path that names a conserved `carbon_arms()` / `redox_arms()` value.
        let modalities = SenseModalitySet(0b11_1111);
        let channels = build_channels(modalities, 1.5, 1.0, 0.5, 0.9, 0.4, true);
        // Six observable phenomena ⇒ six channels (one per realized modality).
        assert_eq!(channels.len(), 6, "one channel per observable phenomenon");
        // Each channel's observation is a RawObservation (the gate's input type) — the ONLY way the
        // search obtains a GatedSummary is `gate::observe(&RawObservation)` (the sole-writer firewall).
        // A channel carries no f64-returning model accessor (anti-omniscience is structural in
        // ages-science; here we confirm the adapter feeds the gate, not a model object).
        for oc in &channels {
            assert!(
                oc.derived_source.is_none(),
                "raw observed operand (depth 0)"
            );
        }
        // A modality-poor cell observes FEWER phenomena (the modality gates observability).
        let poor = build_channels(
            SenseModalitySet(1 << BIT_VISION),
            1.5,
            1.0,
            0.5,
            0.9,
            0.4,
            true,
        );
        assert_eq!(poor.len(), 1, "only the vision phenomenon is observable");
        // A dead dynamo removes the electro channel even with the modality realized.
        let dead = build_channels(modalities, 1.5, 1.0, 0.5, 0.9, 0.4, false);
        assert_eq!(dead.len(), 5, "no dynamo field ⇒ no electro channel");
    }

    #[test]
    fn dead_field_scores_zero_so_overturn_can_engage() {
        // M-OVERTURN fix (the adapter, not the OVERTURN_FLOOR constant): a DEAD / out-of-window field must
        // yield structured_variation 0, NOT the old spurious 2 (1 grid cell + 1 derived band from folding
        // a floor-collapsed single point 5×). The old floor-of-2 put `OVERTURN_FLOOR` (score < 1)
        // permanently out of reach, so a confirmed base node whose field went dead could never be retired
        // — overturn was dead code. With the observability gate, a dead field folds nothing ⇒ score 0 ⇒
        // below the overturn floor ⇒ the node is retired. A live in-window field still folds a structured
        // spread ⇒ score > 0 (byte-identical to before), so confirmation is unaffected.
        let window = (0.0, 2.0);
        assert_eq!(
            raw_channel(BIT_VISION.into(), window, 0.0).channel.score(),
            0,
            "a dead (zero) field folds no structure ⇒ score 0 (overturn can now engage)"
        );
        assert!(
            raw_channel(BIT_VISION.into(), window, 1.5).channel.score() > 0,
            "a live in-window field folds a structured spread ⇒ score > 0 (confirmation unaffected)"
        );
    }

    // =================================================================================================
    // Conservation untouched: the conserved arm magnitudes are unchanged across advance.
    // =================================================================================================

    #[test]
    fn advance_touches_no_conserved_stock() {
        // Engine 7 mutates only the NON-conserved knowledge arenas; the conserved arm sums are UNCHANGED
        // (so the host's closure check trivially passes — `expect` in advance_once proves the step
        // closes). conserved_arm_magnitudes() is byte-identical before/after.
        let before = perceiving_world(3, 1);
        let before_arms = before.conserved_arm_magnitudes();
        let after = advance_once(&before, 42);
        let after_arms = after.conserved_arm_magnitudes();
        assert_eq!(before_arms, after_arms, "no conserved quantity moved");
    }

    // =================================================================================================
    // Determinism (NF-1): byte-identical knowledge on repeat + per-cell independence.
    // =================================================================================================

    #[test]
    fn advance_is_byte_identical_on_repeat() {
        // NF-1: advance twice on the same prev + coords ⇒ byte-identical next.knowledge (the arena's
        // derived PartialEq). The rotation cursor is re-derived (None each step), so determinism holds.
        let ws = perceiving_world(4, 2);
        let a = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        let b = advance_once(&ws, 0x1234_5678_9ABC_DEF0);
        assert_eq!(
            a.knowledge, b.knowledge,
            "knowledge arenas are byte-identical on repeat (NF-1)"
        );
    }

    #[test]
    fn one_cells_observations_do_not_change_anothers_arena() {
        // AC-P0-04 / per-cell independence: changing ONE cell's observable state (which feeds only its
        // own channels + its own draw coordinate) does not change another cell's knowledge arena.
        let build = |cell0_insol: f64| {
            let mut ws = perceiving_world(3, 1);
            ws.insolation[0] = cell0_insol; // ONLY cell 0 differs
            ws
        };
        let a = run_many(&build(1.0), 0xFEED_FACE_CAFE_B0BA, 5);
        let b = run_many(&build(7.5), 0xFEED_FACE_CAFE_B0BA, 5);
        // Cell 0's arena may differ (its own observation changed); cells 1.. must be byte-identical.
        for cell in 1..3 {
            assert_eq!(
                a.knowledge[cell], b.knowledge[cell],
                "cell {cell}'s arena is unchanged by cell 0's observation"
            );
        }
    }

    // =================================================================================================
    // Totality (NF-7).
    // =================================================================================================

    #[test]
    fn advance_is_total_on_a_no_civ_world() {
        // n_civ == 0 ⇒ no knowledge arenas ⇒ a no-op (no panic). The world is unchanged.
        let ws = WorldState::with_dims(4, 0);
        let next = advance_once(&ws, 7);
        assert_eq!(next.n_civ, 0);
        assert!(next.knowledge.is_empty());
    }

    #[test]
    fn advance_is_total_on_non_finite_physical_state() {
        // NF-7: NaN / ∞ observable inputs map through `finite_nonneg` to finite gate samples (no NaN
        // escape, no panic). The step closes; the arena is well-defined.
        let mut ws = perceiving_world(2, 1);
        ws.insolation[0] = f64::NAN;
        ws.surface_temp[0] = f64::INFINITY;
        ws.radiation_dose[0] = f64::NEG_INFINITY;
        ws.pressure[0] = f64::NAN;
        ws.heat_flux[0] = f64::INFINITY;
        let next = advance_once(&ws, 9);
        // The step closed (no panic) and produced a valid arena set.
        assert_eq!(next.knowledge.len(), 2);
    }

    #[test]
    fn flat_world_grows_no_spurious_node() {
        // Non-vacuity: a FLAT, unstructured world (zero observable fields, no modalities) does NOT grow
        // a confirmable node — the node growth keys on genuine observable structure, not always-confirm.
        let mut ws = WorldState::with_dims(1, 1);
        // Empty modality set ⇒ no channels; zero fields anyway.
        ws.sense_modalities[0] = SenseModalitySet::EMPTY;
        let next = run_many(&ws, 0xF1A7_0000, 10);
        assert_eq!(
            live_node_count(&next.knowledge[0]),
            0,
            "a flat, modality-poor world grows no knowledge node"
        );
    }

    #[test]
    fn medium_factor_is_bounded_and_total() {
        // The observable chemical-gradient medium factor stays in [0, 1] and is total on non-finite.
        assert_eq!(medium_factor(0.0), 0.0);
        assert!((medium_factor(1.0) - 0.5).abs() < 1e-12);
        assert!(medium_factor(1e9) < 1.0 && medium_factor(1e9) > 0.99);
        assert_eq!(medium_factor(f64::NAN.max(0.0)), 0.0);
    }

    #[test]
    fn arena_caps_match_the_world_type_level_caps() {
        // The provisional table's caps MATCH the WorldState arena's type-level H / MAX_EDGES /
        // MAX_DERIVED_CHANNELS (LEARNINGS L09) — the adapter's `ConstantsTable::provisional()` is the
        // consistent cap source.
        let caps = ConstantsTable::provisional().caps;
        assert_eq!(caps.h_live_hypotheses as usize, H);
        assert_eq!(caps.max_edges as usize, MAX_EDGES);
        assert_eq!(caps.max_derived_channels as usize, MAX_DERIVED_CHANNELS);
    }

    // =================================================================================================
    // F-M4-1 — the depth>0 WITNESS: re-injection makes the LIVE engine compose a depth>0 science wave.
    // =================================================================================================

    /// Plant a CONFIRMED base periodicity node that has PUBLISHED an Active derived (phase) channel into
    /// cell-0's arena (mirroring the AC-P2-01 bootstrap a real first step produces) — the committed
    /// prerequisite the F-M4-1 reinjection re-emits. Returns the producer node id.
    fn plant_published_base(ws: &mut WorldState) -> NodeId {
        use ages_science::graph::{confirm_node, insert_node, publish_channel, InsertOutcome};
        use ages_world::{QualBand, QualSign, RelationType};
        let arena = std::sync::Arc::make_mut(&mut ws.knowledge[0]);
        let key = ages_world::ContentKey {
            sense: SenseId(0),
            phenomenon: PhenomenonId(PHENOMENON_FIELD),
            relation: RelationType::Periodic,
        };
        let InsertOutcome::Inserted(id) =
            insert_node(arena, key, QualBand::Strong, QualSign::Positive)
        else {
            panic!("planted base inserts into the empty arena");
        };
        assert!(confirm_node(arena, id), "planted base confirms");
        assert!(
            matches!(
                publish_channel(arena, id),
                ages_science::graph::PublishOutcome::Published(_)
            ),
            "the confirmed base publishes a derived phase channel"
        );
        id
    }

    #[test]
    fn reinjection_lets_the_live_engine_climb_depth_one_f_m4_1() {
        // F-M4-1 (the headline AC): with a PUBLISHED derived channel committed in `prev`, the live
        // adapter re-injects it as a DERIVED operand, so the live search COMPOSES a depth-1 co-periodic
        // ATOP it (a DependsOn edge onto the producer) — the live engine genuinely climbs depth>0.
        //
        // REGRESSION GUARD for the old raw-only adapter: before this fix `build_channels` produced ONLY
        // `derived_source: None` channels, so the search could never generate a co-periodic over a
        // published channel and the live graph stayed pinned at depth 0. The `>= 1` assertion below
        // would FAIL under that old adapter (no derived operand is ever fed).
        let mut prev = perceiving_world(1, 1);
        let producer = plant_published_base(&mut prev);
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;

        // Baseline (committed prev): the producer is at depth 0 with no dependent — the wave has not
        // composed yet, so the graph depth is 0.
        assert_eq!(
            ages_science::graph::dependency_depth(&prev.knowledge[0], producer, cap + 4),
            0,
            "planted base periodicity node is at depth 0"
        );
        assert_eq!(
            max_graph_depth(&prev.knowledge[0], cap + 4),
            0,
            "baseline graph depth is 0 (no wave has composed)"
        );

        // Drive the live engine: the reinjection feeds the published derived channel every step; once the
        // depth-0 raw frontier is exhausted (every raw base + binary content-key confirmed → excluded by
        // the D-035 (a) progress filter), the co-periodic over the re-injected derived operand becomes the
        // best candidate, COMMITS, and wires the DependsOn edge — the live graph climbs to depth 1.
        let next = run_many(&prev, 0x0DE9_7C11_u64, 32);
        let arena = &next.knowledge[0];
        assert!(
            max_graph_depth(arena, cap + 4) >= 1,
            "F-M4-1: the LIVE engine composes a depth>0 science wave (got depth {})",
            max_graph_depth(arena, cap + 4)
        );
        // The producer now has a live descendant — a co-periodic composed onto it (the wave is real, not
        // a stray deep node).
        assert!(
            ages_science::graph::has_live_descendant(arena, producer),
            "F-M4-1: a co-periodic composed onto the published base periodicity node"
        );
        // BOUNDED (NF-3): the depth never exceeds the cap.
        assert!(
            max_graph_depth(arena, cap + 4) <= cap,
            "depth stays within graph_depth_cap"
        );
    }

    #[test]
    fn reinjecting_step_is_byte_identical_and_touches_no_conserved_stock() {
        // F-M4-1 determinism + non-conserved: a step that RE-INJECTS published channels is byte-identical
        // on repeat (NF-1, canonical-order read of committed prev) AND moves no conserved quantity (the
        // 9 P0/P1 arm magnitudes are byte-identical — no new conserved arm, §C / NF-2).
        let mut prev = perceiving_world(2, 1);
        let _ = plant_published_base(&mut prev);

        let before_arms = prev.conserved_arm_magnitudes();
        let a = advance_once(&prev, 0xABCD_1234_5678_9F0E);
        let b = advance_once(&prev, 0xABCD_1234_5678_9F0E);
        assert_eq!(
            a.knowledge, b.knowledge,
            "a reinjecting step is byte-identical on repeat (NF-1)"
        );
        assert_eq!(
            before_arms,
            a.conserved_arm_magnitudes(),
            "no conserved quantity moved by a reinjecting step (no new arm, NF-2)"
        );
        // The 9 P0/P1 conserved arms — the reinjection adds NONE.
        assert_eq!(
            before_arms.len(),
            10,
            "still the 10 conserved arms (incl. Silicate, unchanged)"
        );
    }

    #[test]
    fn reinjection_respects_the_depth_cap_and_channel_bound() {
        // F-M4-1 bounded (NF-3): the re-injected channel set never feeds an over-cap depth, and its count
        // is bounded by the arena's derived-channel slot count (max_derived_channels). We build the
        // reinjection directly against a planted arena and assert the cap guard + bound.
        let mut prev = perceiving_world(1, 1);
        let _ = plant_published_base(&mut prev);
        let arena = &prev.knowledge[0];

        // A generous cap: the single published channel (producer depth 0) re-injects at depth 0.
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;
        let chans = reinject_derived_channels(arena, locked_phase(), cap);
        assert_eq!(chans.len(), 1, "one published Active channel re-injects");
        let (src, depth) = chans[0]
            .derived_source
            .expect("a re-injected channel carries a derived source");
        assert_eq!(depth, 0, "the producer (depth 0) re-injects at depth 0");
        assert_eq!(src.0, 0, "the source node is the planted producer (slot 0)");
        // BOUND: the count cannot exceed the arena's derived-channel slot count.
        assert!(
            chans.len() <= arena.derived.capacity(),
            "re-injected count bounded by max_derived_channels"
        );

        // CAP GUARD: with `graph_depth_cap = 0`, composing atop the depth-0 producer would be depth 1 >
        // 0, so the channel is NOT fed (never feed an over-cap depth).
        let none = reinject_derived_channels(arena, locked_phase(), 0);
        assert!(
            none.is_empty(),
            "the cap guard drops a channel whose composition would exceed the cap"
        );
    }

    #[test]
    fn empty_arena_reinjects_no_derived_channel() {
        // Non-vacuity: a cell with NO published derived channel re-injects NOTHING (the reinjection only
        // re-emits genuinely-published Active channels — no spurious derived operand).
        let prev = perceiving_world(1, 1); // genesis-empty arena, no published channel
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;
        let chans = reinject_derived_channels(&prev.knowledge[0], locked_phase(), cap);
        assert!(
            chans.is_empty(),
            "an arena with no published channel re-injects no derived operand"
        );
    }

    // =================================================================================================
    // SCIENCE-PHASE-DISCRIMINATION (M7/P5) — the depth>0 co-periodic reflects a GENUINE cross-field
    // phase relation between two distinct real fields, NOT a `structuring > 0` synthesis (L241). A world
    // WITH a real relation confirms it; a world with NO real relation does NOT (the discrimination).
    // =================================================================================================

    #[test]
    fn is_phase_locked_matches_the_grid_borne_discrimination() {
        // AC 1: the predicate boundary [`is_phase_locked`] (the two distinct fields at the same relative
        // position, within the calibrated margin) AGREES with the grid-borne phase-lock support — a
        // locked input clears SUPPORT_FLOOR; an unlocked one does not. This pins that the depth>0
        // co-periodic's support reflects a real cross-field relation, not a structural-capability witness.
        use ages_science::search::SUPPORT_FLOOR;

        let locked = locked_phase();
        assert!(
            locked.is_phase_locked(),
            "the fixture is genuinely phase-locked"
        );
        let lch = derived_channel(DERIVED_SENSE_BASE, 0, NodeId(0), 0, locked);
        let lsupport = lch.channel.summary().phase_lock_support();
        assert!(
            lsupport >= SUPPORT_FLOOR,
            "a genuine cross-field phase relation clears the support floor (support {lsupport} \
             >= floor {SUPPORT_FLOOR})"
        );

        let unlocked = unlocked_phase();
        assert!(
            !unlocked.is_phase_locked(),
            "the fixture has no genuine phase relation"
        );
        let uch = derived_channel(DERIVED_SENSE_BASE, 0, NodeId(0), 0, unlocked);
        let usupport = uch.channel.summary().phase_lock_support();
        assert!(
            usupport < SUPPORT_FLOOR,
            "no cross-field phase relation stays BELOW the support floor (support {usupport} \
             < floor {SUPPORT_FLOOR})"
        );
        // The discrimination is real, not a tie: the locked grid out-supports the unlocked one.
        assert!(
            lsupport > usupport,
            "the locked phase relation has strictly more phase-lock support ({lsupport} > {usupport})"
        );

        // NEAR-BOUNDARY: PIN `PHASE_TRACK_MARGIN` to the VERIFIED grid floor-crossing. The predicate
        // `is_phase_locked(gap)` MUST agree with the grid signal (`grid_support(gap) >= SUPPORT_FLOOR`)
        // for fixtures straddling the crossing — just-below (0.166, support 3) and just-above (0.167,
        // support 2). If the constant drifts off 0.166 (e.g. ±0.05) these two assertions disagree with
        // the grid and FAIL, so the constant is actually constrained (a mutation must fail a test).
        for &gap in &[0.166_f64, 0.167_f64] {
            let cf = phase_with_gap(gap);
            let grid_support = derived_channel(DERIVED_SENSE_BASE, 0, NodeId(0), 0, cf)
                .channel
                .summary()
                .phase_lock_support();
            let grid_says_locked = grid_support >= SUPPORT_FLOOR;
            assert_eq!(
                cf.is_phase_locked(),
                grid_says_locked,
                "is_phase_locked must agree with the grid at the boundary (gap {gap}: \
                 predicate {}, grid_support {grid_support} ⇒ grid_locked {grid_says_locked})",
                cf.is_phase_locked()
            );
        }
    }

    #[test]
    fn a_floor_pinned_primary_carries_no_phase_relation() {
        // Non-vacuity edge: a primary field pinned at its window floor (pa == 0) carries NO phase to
        // track, so even a secondary at the same floor is NOT phase-locked (the grid collapses to the
        // floor band → minimal support). This guards against a degenerate "both flat ⇒ trivially locked".
        use ages_science::search::SUPPORT_FLOOR;
        let pinned = CrossFieldPhase {
            primary: VISION_WINDOW.0, // at the floor → relative position 0
            primary_window: VISION_WINDOW,
            secondary: THERMO_WINDOW.0,
            secondary_window: THERMO_WINDOW,
        };
        assert!(
            !pinned.is_phase_locked(),
            "a floor-pinned primary carries no phase relation to confirm"
        );
        let ch = derived_channel(DERIVED_SENSE_BASE, 0, NodeId(0), 0, pinned);
        assert!(
            ch.channel.summary().phase_lock_support() < SUPPORT_FLOOR,
            "a floor-pinned primary yields below-floor phase-lock support"
        );
    }

    #[test]
    fn live_engine_confirms_depth_one_only_with_a_real_cross_field_relation() {
        // THE HEADLINE DISCRIMINATION (AC 1 + AC 2), END-TO-END through the live engine:
        //  - a world WHERE the second field (surface temperature) genuinely tracks the first (insolation)
        //    in relative position CONFIRMS the depth-1 co-periodic (climbs depth>0);
        //  - a world where the second field does NOT track the first (pinned, uncorrelated) does NOT
        //    confirm it (the depth stays 0) — the L241 anti-diagonal-synthesis defect FIXED.
        // The two worlds are identical in every raw channel except the primary's magnitude band and the
        // secondary's phase relation; the secondary's non-tracking is the DISCRIMINATING cause (proven
        // below: forcing it to track flips the assertion), NOT a `structuring > 0` synthesis. (The primary
        // band must differ too — a low primary gives an accidentally-small gap; see `non_tracking_world`
        // and L87's negative-fixture trap.)
        let cap = ConstantsTable::provisional().caps.graph_depth_cap;

        // POSITIVE: a real cross-field phase relation → the co-periodic confirms.
        let mut tracking = perceiving_world(1, 1);
        let producer_t = plant_published_base(&mut tracking);
        let next_t = run_many(&tracking, 0x0DE9_7C11_u64, 32);
        let arena_t = &next_t.knowledge[0];
        assert!(
            max_graph_depth(arena_t, cap + 4) >= 1,
            "a world WITH a real cross-field phase relation confirms the depth>0 co-periodic (depth {})",
            max_graph_depth(arena_t, cap + 4)
        );
        assert!(
            ages_science::graph::has_live_descendant(arena_t, producer_t),
            "the co-periodic composed onto the published base (a real wave)"
        );

        // NEGATIVE (the discrimination): NO real cross-field relation → the co-periodic is NOT confirmed.
        // The base periodicity still bootstraps + publishes (every raw channel is identical), so a publisher
        // + a nonzero field IS present — exactly the L241 always-confirm condition — yet the depth-1
        // co-periodic does NOT confirm because the grid has no genuine phase-lock support.
        //
        // DEPTH-SCIENCE NON-VACUITY (D-113): the planted base here is CONFIRMED + entrenched (it publishes),
        // so the depth-1 co-periodic CAN see an entrenchment bonus — but the bonus is GATED on a genuine
        // multi-band phase-lock (>= ENTRENCHMENT_PHASELOCK_GATE) and BOUNDED < SUPPORT_FLOOR. The
        // non-tracking grid scatters off the diagonal (phase-lock 0–1 < the gate), so entrenchment adds
        // NOTHING and the co-periodic still stays below the floor. AC-P2-07 non-vacuity holds: convergent
        // discovery never fabricates a relation that is not there.
        let mut non_tracking = non_tracking_world(1, 1);
        let producer_n = plant_published_base(&mut non_tracking);
        let next_n = run_many(&non_tracking, 0x0DE9_7C11_u64, 32);
        let arena_n = &next_n.knowledge[0];
        assert_eq!(
            max_graph_depth(arena_n, cap + 4),
            0,
            "a world with NO real cross-field phase relation does NOT confirm the depth>0 co-periodic"
        );
        assert!(
            !ages_science::graph::has_live_descendant(arena_n, producer_n),
            "no co-periodic composes onto the base without a genuine cross-field relation"
        );
    }

    #[test]
    fn discrimination_step_is_byte_identical_and_touches_no_conserved_stock() {
        // AC 3: a discriminating step (positive AND negative) is byte-identical on repeat (NF-1) and moves
        // NO conserved quantity (NF-2 — the 9 P0/P1 arm magnitudes unchanged, no new arm).
        for world in [non_tracking_world(2, 1), {
            let mut w = perceiving_world(2, 1);
            let _ = plant_published_base(&mut w);
            w
        }] {
            let before = world.conserved_arm_magnitudes();
            let a = advance_once(&world, 0x5151_2727_3737_4242);
            let b = advance_once(&world, 0x5151_2727_3737_4242);
            assert_eq!(
                a.knowledge, b.knowledge,
                "a discriminating step is byte-identical on repeat (NF-1)"
            );
            assert_eq!(
                before,
                a.conserved_arm_magnitudes(),
                "no conserved quantity moved (NF-2)"
            );
            assert_eq!(
                before.len(),
                10,
                "still the 10 conserved arms (incl. Silicate, unchanged)"
            );
        }
    }
}
