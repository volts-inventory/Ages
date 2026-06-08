//! `ages-classifier` — the PURE record -> outcome-class reader (P0 AC-P0-07; M7/P5 extended).
//!
//! # What this is
//!
//! A pure, total, deterministic VIEW over the **committed record value only**: it reads the
//! sequence of [`Event`]s the kernel committed (the same in-memory `Vec<Event>` stream the edge
//! serializes as NDJSON) and labels the world's outcome class as one of
//! [`OutcomeClass::Dead`] / [`OutcomeClass::Frozen`] / [`OutcomeClass::Boiled`] /
//! [`OutcomeClass::Microbial`] (SPEC §7.1, lines 247-249), plus an ORTHOGONAL census-tier readout
//! ([`CensusTier`]) the P5 census harness grades the named rarity-floor extremes against (D-070).
//!
//! # Why it is a record-only view (the separation is the point)
//!
//! Like the renderer, the classifier depends ONLY on the committed record / keyframe values
//! (`ages_world::Event` / [`Keyframe`] / [`CommittedEpochClass`] / [`RenderState`]) — NEVER on live
//! simulation-model internals, the step kernel, or any FP-chaos surface. The separation is
//! **API-structural**: this crate's only dependency is `ages-record` (which re-exports the
//! committed `Event`/`Keyframe`/`RenderState` value types), so no model / scheduler / kernel /
//! numerics *API* is reachable from this crate — there is no code path that calls into `WorldState`,
//! the scheduler, or a numerics function. (Note: `ages-world` necessarily owns the `Event` types and
//! transitively links `ages-conserve`/`ages-numerics` into the artifact; the guarantee is that none
//! of that is *callable* here, not that those crates are absent from the link tree.) Because it is a
//! pure function of the persisted record, it cannot perturb determinism (AC-P0-01): it is read-only
//! over already-committed values.
//! No I/O, no clock, no global mutable state, no unwrap/expect/panic/indexing-that-can-panic in
//! non-test paths (NF-7); every failure-ish case is handled as a returned value.
//!
//! # The two readout axes (D-070 / D-073)
//!
//! - **Life + thermal axis ([`OutcomeClass`]) — COMPLETE.** The life axis (microbial vs not) is
//!   determined from the committed [`CommittedEpochClass`]: a biospheric/civilizational committed
//!   class ⇒ life present ⇒ [`OutcomeClass::Microbial`]; a sterile / pure-catastrophe committed
//!   class ⇒ no committed life signal ⇒ a lifeless world. A lifeless world is then thermally
//!   sub-classified Frozen / Boiled / Dead from the committed `RenderState.map.surface_temp`
//!   aggregate (see [`classify_lifeless_thermal`]). All four classes are produced + tested.
//!
//! - **Census-tier axis ([`CensusTier`]) — orthogonal readout for the P5 rarity floors (D-070).**
//!   `OutcomeClass::Microbial` conflates biospheric / civilizational / intelligence life; the P5
//!   census needs a distinct INTELLIGENCE tier separable from microbial. Rather than overload the
//!   FROZEN 4-class [`OutcomeClass`] (which downstream re-render / CLI code matches exhaustively),
//!   the named-extreme labels are surfaced ORTHOGONALLY via [`CensusTier`] + [`census_tier`], a
//!   pure function of the SAME committed record values. See [`CensusLabels`] for the raw committed
//!   civ/knowledge readouts the harness grades the floors against.
//!
//! # `D-001` (never over-claim) — what is committed and what is NOT
//!
//! The classifier reads ONLY what the committed record (the `RenderState` projection) carries. Some
//! D-070 named extremes are derivable here (thermal, intelligence/civilizational, tectonic mode —
//! all live in [`RenderState`]); others (`mind_type` / `metabolic_tempo` per-cell parity) are
//! `WorldState`-only fields that the committed `RenderState` projection does NOT carry, so they are
//! NOT derivable from the record and are NOT invented here (see the `tectonic_mode` note on
//! [`CensusLabels`] for why even the committed-but-not-re-exported enums cannot be surfaced as typed
//! readouts from this crate). Chemistry parity (D-070 item 13+) is graded via committed PROXIES
//! upstream, NOT a solvent-identity label — no such field exists, so none is read here.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

// Consume the committed record types via `ages-record`'s canonical re-export path (the record
// crate owns the emission/record contract and re-exports the FROZEN `ages-world` event/keyframe
// types so downstream readers build against ONE path — see `ages_record` docs). We depend ONLY on
// committed record values; never on the model/kernel.
use ages_record::{CommittedEpochClass, Event, Keyframe, RenderState};

/// The world's committed outcome class (SPEC §7.1, lines 247-249). FROZEN 4-class shape.
///
/// This is the label the classifier assigns to a completed (or partial) record. It is a pure
/// function of committed record values. The named INTELLIGENCE extreme is surfaced ORTHOGONALLY via
/// [`CensusTier`] (NOT a new `OutcomeClass` variant) so this FROZEN enum's exhaustive match sites
/// downstream (CLI / re-render) are not widened.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum OutcomeClass {
    /// A lifeless world whose committed surface-temperature aggregate sits in the temperate band
    /// (between the freezing and boiling thresholds), or which carries no usable committed thermal
    /// aggregate at all (empty / non-finite map). The defensible lifeless default.
    Dead,
    /// A lifeless, frozen world: committed surface-temperature aggregate at or below the freezing
    /// threshold (snowball — D-070 item 3). Produced by [`classify_lifeless_thermal`].
    Frozen,
    /// A lifeless, boiled world: committed surface-temperature aggregate at or above the boiling
    /// threshold (runaway greenhouse — D-070 item 2). Produced by [`classify_lifeless_thermal`].
    Boiled,
    /// A world carrying a committed life signal (biospheric or civilizational). The INTELLIGENCE
    /// sub-tier is separated out on the orthogonal [`CensusTier`] axis, not here.
    Microbial,
}

/// The orthogonal **census-tier** readout the P5 census harness grades the named rarity-floor
/// extremes against (D-070). Distinct from [`OutcomeClass`]: it does NOT widen the FROZEN 4-class
/// outcome enum, and it carves the life-bearing population into the tiers the rarity floors need —
/// at minimum a distinct INTELLIGENCE tier separable from microbial life (D-070 item 1, floor
/// ≥1/512). A pure function of committed record values via [`census_tier`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CensusTier {
    /// No committed life signal — a lifeless world (whatever its thermal class).
    Lifeless,
    /// A committed life signal but NO committed intelligence/civilizational signal: life-bearing,
    /// no mind (the "Microbial" census class of D-070 / REQUIREMENTS L14, target ~0.18).
    Microbial,
    /// A committed INTELLIGENCE / civilizational signal (D-070 item 1): `n_civ > 0` AND at least one
    /// committed civ clears the tool-count threshold (capability popcount) OR a committed
    /// confirmed-knowledge-node signal is present. The named extreme the ≥1/512 rarity floor grades.
    Intelligence,
}

/// PROVISIONAL thermal threshold constants — to be PROMOTED to `ConstantsTable` + FROZEN by task T6
/// (D-072 5→6 schema bump). They are declared here as plain module consts (NOT added to
/// `ConstantsTable` now) deliberately: adding fields to `ConstantsTable` would force a
/// `canonical_bytes` change owned by T6's single-owner edit of `constants/src/lib.rs`, which this
/// task must NOT touch (D-072). T6 moves these into the table; until then they live here so the
/// thermal split is reachable + testable without colliding with T6.
///
/// Units: the committed `RenderState.map.surface_temp` is the climate engine's NORMALIZED surface
/// temperature (not Kelvin). The placeholder values MIRROR the climate engine's existing PROVISIONAL
/// band edges (`engines/src/climate.rs` `SNOWBALL_TEMP = 0.6` / `RUNAWAY_TEMP = 2.2`, D-006) so the
/// classifier's lifeless thermal split lines up with the kernel's own snowball/runaway tips until T6
/// fits + freezes both ends against the realized census (D-071).
pub mod thermal_thresholds {
    /// PROVISIONAL — to be promoted to `ConstantsTable` + frozen by T6 (D-072). Freezing (snowball)
    /// aggregate edge: a lifeless world whose cell-weighted mean surface temperature is AT OR BELOW
    /// this is [`super::OutcomeClass::Frozen`]. Mirrors climate.rs `SNOWBALL_TEMP`.
    ///
    /// `pub` so the SINGLE thermal rule serves BOTH the classifier's lifeless thermal split AND the
    /// census's D-070 runaway/snowball gate (one source of truth — see [`super::thermal_extreme`]).
    pub const FREEZING_MEAN: f64 = 0.6;
    /// PROVISIONAL — to be promoted to `ConstantsTable` + frozen by T6 (D-072). Boiling (runaway)
    /// aggregate edge: a lifeless world whose cell-weighted mean surface temperature is AT OR ABOVE
    /// this is [`super::OutcomeClass::Boiled`]. Mirrors climate.rs `RUNAWAY_TEMP`.
    ///
    /// `pub` so the SINGLE thermal rule serves BOTH the classifier's lifeless thermal split AND the
    /// census's D-070 runaway/snowball gate (one source of truth — see [`super::thermal_extreme`]).
    pub const BOILING_MEAN: f64 = 2.2;
}

/// A named thermal extreme of a committed world's surface-temperature aggregate (D-070 items 2/3).
///
/// This is the SINGLE source of truth for "is this committed world thermally tipped, and which
/// way?" — the [`thermal_extreme`] verdict over the [`surface_temp_mean`] aggregate vs the
/// [`thermal_thresholds`] edges. BOTH consumers route through it so they agree BY CONSTRUCTION:
/// - [`classify_lifeless_thermal`] maps `Snowball ⇒ Frozen`, `Runaway ⇒ Boiled`, `None ⇒ Dead`
///   (the lifeless thermal split — D-073);
/// - the P5 census's Runaway/Snowball rarity gates bind to this verdict over the SAME committed
///   `RenderState.map.surface_temp` aggregate (D-070), NOT to the discrete `climate_mode` enum, so
///   the census's named-extreme axis can never disagree with the classifier's thermal class.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ThermalExtreme {
    /// Runaway greenhouse (boiling): the cell-mean surface-temperature aggregate is AT OR ABOVE
    /// [`thermal_thresholds::BOILING_MEAN`] (D-070 item 2). The classifier's `Boiled` class.
    Runaway,
    /// Snowball (freezing): the cell-mean surface-temperature aggregate is AT OR BELOW
    /// [`thermal_thresholds::FREEZING_MEAN`] (D-070 item 3). The classifier's `Frozen` class.
    Snowball,
}

/// The named thermal extreme of a committed world's per-cell surface-temperature slice, if any —
/// the ONE shared thermal rule (D-070 / D-073).
///
/// A PURE function of the committed `RenderState.map.surface_temp` slice (the same aggregate the
/// production render projects). It reduces the slice to its [`surface_temp_mean`] cell-weighted mean
/// and grades it against the two CALLER-SUPPLIED edges (`freezing_mean`/`boiling_mean`):
///
/// - mean AT OR ABOVE `boiling_mean` ⇒ `Some(ThermalExtreme::Runaway)`;
/// - mean AT OR BELOW `freezing_mean` ⇒ `Some(ThermalExtreme::Snowball)`;
/// - mean strictly between the two ⇒ `None` (temperate — no named extreme);
/// - no usable aggregate (empty / non-finite map) ⇒ `None` (NF-7 totality — never grades ±∞/NaN).
///
/// # Why the thresholds are PARAMS, not module consts (D-083 Fix B)
///
/// The edges are now passed BY VALUE so the SAME `surface_temp` mean can be graded against the LIVE
/// `census.freezing_mean`/`boiling_mean` `ConstantsTable` fields (D-072 promoted them; they were DEAD
/// until this threading — L106). They are NOT taken as a `&ConstantsTable`: `ages-classifier` depends
/// only on `ages-record`, and importing the table would add a crate edge that violates the layering
/// DAG (D-026). The caller reads the two `f64`s from whatever table it already holds (the census
/// `run_one_with_constants` / the production header) and passes them here — the shared-verdict
/// discipline (L104): one source of truth, threaded, never re-read from a parallel copy. Where NO
/// table is in scope (a unit test, the byte-identity baseline) the caller passes the documented
/// defaults [`thermal_thresholds::FREEZING_MEAN`] / [`thermal_thresholds::BOILING_MEAN`].
///
/// The `freezing_mean <= boiling_mean` ordering means the two extreme branches never overlap. The
/// boiling test comes first so a degenerate `freezing_mean == boiling_mean` would resolve to
/// `Runaway`; the lifeless thermal split (`classify_lifeless_thermal`) maps that tie to `Frozen`
/// independently, but the two are reachable-distinct at the canonical 0.6 < 2.2.
///
/// This is the SINGLE source of truth shared by [`classify_lifeless_thermal`] (production class) and
/// the P5 census's runaway/snowball gates, so — given the SAME two threshold values — the census and
/// the classifier agree BY CONSTRUCTION (L104).
#[must_use]
pub fn thermal_extreme(
    surface_temp: &[f64],
    freezing_mean: f64,
    boiling_mean: f64,
) -> Option<ThermalExtreme> {
    match surface_temp_mean(surface_temp) {
        Some(mean) if mean >= boiling_mean => Some(ThermalExtreme::Runaway),
        Some(mean) if mean <= freezing_mean => Some(ThermalExtreme::Snowball),
        // Temperate, OR no usable committed aggregate ⇒ no named thermal extreme.
        Some(_) | None => None,
    }
}

/// PROVISIONAL — to be promoted to `ConstantsTable` + frozen by T6 (D-072). The INTELLIGENCE
/// tool-count threshold: a committed civ counts as INTELLIGENCE if its committed capability popcount
/// (`CivRender.tool_count`) is AT OR ABOVE this (D-070 item 1, "capability popcount ≥ tool-count
/// threshold"). `1` = "holds at least one realized capability/tool" — the minimal non-vacuous
/// intelligence signal; T6 fits + freezes the final floor.
const INTELLIGENCE_TOOL_COUNT_THRESHOLD: u32 = 1;

/// Whether a committed epoch class carries a committed *life* signal (the life axis).
///
/// Total over all five [`CommittedEpochClass`] variants:
/// - `BiosphericQuiescent` / `BiosphericActive` / `Civilizational` ⇒ life present.
/// - `SterileQuiescent` ⇒ no life.
/// - `CatastropheActive` ⇒ no *committed life* signal: a catastrophe epoch commits no biospheric
///   class, so on the record alone it carries no life. It falls to the lifeless (thermal) branch.
///
/// This is the only place the life axis is decided; it is exhaustively matched so adding a future
/// `CommittedEpochClass` variant is a compile error here (no silent default).
#[must_use]
fn epoch_has_life(epoch: CommittedEpochClass) -> bool {
    match epoch {
        CommittedEpochClass::BiosphericQuiescent
        | CommittedEpochClass::BiosphericActive
        | CommittedEpochClass::Civilizational => true,
        CommittedEpochClass::SterileQuiescent | CommittedEpochClass::CatastropheActive => false,
    }
}

/// The committed surface-temperature **cell-weighted mean aggregate** — the ONE documented
/// deterministic reduction the thermal split reads (D-073).
///
/// # The rule (single, documented, deterministic)
///
/// The aggregate is the **uniform equal-weight (one weight per cell) arithmetic mean** of the
/// committed per-cell `RenderState.map.surface_temp` values, computed as a SEQUENTIAL index-order
/// sum divided by the cell count. Equal per-cell weights are the honest choice: the committed render
/// projection carries no per-cell *cell-area* weight (its `continental_area` is land area, a
/// distinct quantity we do NOT conflate with cell area — D-001). The index-order sequential sum
/// matches the established render-projection mean precedent in this codebase
/// (`AtmosphereRender::from_committed`'s `mean_pressure`), and being a single fixed-order pass it is
/// byte-stable per build (NF-1) — there is no parallel/sub-step partition to make pairwise
/// reduction necessary (this is a read-only reader, not a conserved-reservoir reduction).
///
/// # Totality (NF-7)
///
/// - Empty map (zero cells) ⇒ `None` (no defined mean; the caller maps `None` ⇒ `Dead`).
/// - A non-finite mean (any `±∞`/`NaN` cell makes the sum non-finite) ⇒ `None` (we never compare a
///   non-finite aggregate against a threshold; the caller maps `None` ⇒ `Dead`).
///
/// Total over every `&[f64]` input (empty, single-cell, non-finite, descending, …): it never
/// panics and never indexes-that-can-panic.
#[must_use]
pub fn surface_temp_mean(surface_temp: &[f64]) -> Option<f64> {
    if surface_temp.is_empty() {
        return None;
    }
    // SEQUENTIAL index-order sum (the documented deterministic reduction).
    let mut sum = 0.0f64;
    for &t in surface_temp {
        sum += t;
    }
    // The cell count is a small grid size (< 2^53); the cast is exact (this is a render-projection
    // mean, not a conserved quantity).
    #[allow(clippy::cast_precision_loss)]
    let n = surface_temp.len() as f64;
    let mean = sum / n;
    // Guard the threshold compare against a non-finite aggregate (NF-7): never grade ∞/NaN.
    if mean.is_finite() {
        Some(mean)
    } else {
        None
    }
}

/// Thermal sub-classification of a *lifeless* committed world (`Frozen` / `Boiled` / `Dead`).
///
/// Reads the committed `RenderState.map.surface_temp` aggregate (the [`surface_temp_mean`]
/// cell-weighted mean, D-073) and compares it against the PROVISIONAL freezing/boiling thresholds
/// (declared in [`thermal_thresholds`], to be frozen by T6 — D-072):
///
/// - mean AT OR BELOW `FREEZING_MEAN` ⇒ [`OutcomeClass::Frozen`] (snowball, D-070 item 3);
/// - mean AT OR ABOVE `BOILING_MEAN` ⇒ [`OutcomeClass::Boiled`] (runaway, D-070 item 2);
/// - mean strictly between the two ⇒ [`OutcomeClass::Dead`] (temperate-but-lifeless);
/// - no usable aggregate (empty / non-finite map) ⇒ [`OutcomeClass::Dead`] (the defensible default).
///
/// Pure / total / deterministic; reads ONLY the committed record. The `FREEZING_MEAN <= BOILING_MEAN`
/// ordering means the two extreme branches never overlap (a degenerate `FREEZING_MEAN == BOILING_MEAN`
/// would make Frozen take the tie; both are reachable in practice).
///
/// Routes through the SHARED [`thermal_extreme`] verdict (the single source of truth — D-070/D-073)
/// so this production thermal class and the P5 census's runaway/snowball gates agree BY
/// CONSTRUCTION. The mapping is byte-identical to the prior inline grading: `Snowball ⇒ Frozen`,
/// `Runaway ⇒ Boiled`, `None` (temperate / no usable aggregate) ⇒ `Dead`.
///
/// The two thermal edges are FORWARDED (D-083 Fix B) — see [`thermal_extreme`] for why they are
/// params, not a `&ConstantsTable`. At the canonical 0.6/2.2 this is byte-identical to the
/// pre-threading inline grading.
#[must_use]
fn classify_lifeless_thermal(
    render_state: &RenderState,
    freezing_mean: f64,
    boiling_mean: f64,
) -> OutcomeClass {
    match thermal_extreme(&render_state.map.surface_temp, freezing_mean, boiling_mean) {
        Some(ThermalExtreme::Snowball) => OutcomeClass::Frozen,
        Some(ThermalExtreme::Runaway) => OutcomeClass::Boiled,
        // Temperate-but-lifeless, OR no usable committed aggregate ⇒ the defensible lifeless default.
        None => OutcomeClass::Dead,
    }
}

/// Whether the committed record carries an INTELLIGENCE / civilizational signal (D-070 item 1).
///
/// Read from committed [`RenderState`] values ONLY:
/// - `global.n_civ > 0` (a committed civilization exists), AND
/// - at least one committed `civs[i].tool_count` (the popcount of that civ's committed capability
///   union) is AT OR ABOVE [`INTELLIGENCE_TOOL_COUNT_THRESHOLD`], OR a committed confirmed-knowledge
///   node is present (`knowledge[i].confirmed > 0`).
///
/// The capability-popcount OR confirmed-knowledge disjunction matches D-070's "capability popcount ≥
/// tool-count threshold / `KnowledgeSummaryRender` confirmed-node count > 0". Pure / total: empty
/// `civs` / `knowledge` vectors short-circuit to `false` (no panic, no indexing — iterator scans).
#[must_use]
fn has_intelligence_signal(render_state: &RenderState) -> bool {
    if render_state.global.n_civ == 0 {
        return false;
    }
    let capable_civ = render_state
        .civs
        .iter()
        .any(|civ| civ.tool_count >= INTELLIGENCE_TOOL_COUNT_THRESHOLD);
    let confirmed_knowledge = render_state.knowledge.iter().any(|k| k.confirmed > 0);
    capable_civ || confirmed_knowledge
}

/// The raw committed civ/knowledge readouts the P5 census harness grades the named rarity floors
/// against (D-070). A pure projection of committed [`RenderState`] values — NO judgement, just the
/// counts/flags the floor graders consume. Surfaced as a struct so the harness reads ONE typed
/// readout.
///
/// # Scope honesty (D-001) — what is and is NOT here
///
/// The committed `RenderState` carries the THERMAL, INTELLIGENCE, and TECTONIC-mode signals D-070
/// cites. It does NOT carry the `mind_type` / `metabolic_tempo` per-cell enums (those are
/// `WorldState`-only fields the render projection does not mirror), so those parity readouts are NOT
/// here — the classifier never invents an absent field.
///
/// Even the committed `global.tectonic_mode` is NOT surfaced as a typed readout: its enum type
/// (`ages_world::TectonicMode`) is not re-exported through `ages-record` (the classifier's sole dep)
/// and is therefore not nameable in this crate, so a typed tectonic readout would require a
/// re-export edit OUTSIDE this task's owned file (`ages-record` / `ages-world`). That is recorded as
/// a coordination need for T2/T3 rather than worked around with brittle `Debug`-string matching.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CensusLabels {
    /// `true` if the committed epoch class carries a life signal (the life axis).
    pub life_present: bool,
    /// `true` if a committed INTELLIGENCE / civilizational signal is present (D-070 item 1).
    pub intelligence_present: bool,
    /// Committed civilization count (`RenderState.global.n_civ`).
    pub n_civ: u32,
    /// The maximum committed `CivRender.tool_count` over all committed civs (`0` when none) — the
    /// capability-popcount signal the intelligence floor + foundation-parity grader read.
    pub max_tool_count: u32,
    /// The total committed confirmed-knowledge-node count summed over all `(cell, civ)` knowledge
    /// summaries (`KnowledgeSummaryRender.confirmed`), saturating at `u32::MAX`.
    pub total_confirmed_knowledge: u32,
}

/// Classify a single committed [`Keyframe`] into its [`OutcomeClass`] (pure, total).
///
/// The keyframe is the unit that carries a committed [`CommittedEpochClass`] + committed
/// [`RenderState`]. Reads ONLY those committed values.
///
/// `freezing_mean`/`boiling_mean` are the LIVE thermal edges the caller threads from its
/// `ConstantsTable` (`census.freezing_mean`/`boiling_mean`) — D-083 Fix B / L104: the census harness
/// and the production telling wire MUST pass the SAME two table values so their Frozen/Boiled split
/// agrees BY CONSTRUCTION. A caller with no table in scope passes the documented defaults
/// [`thermal_thresholds::FREEZING_MEAN`] / [`thermal_thresholds::BOILING_MEAN`].
#[must_use]
pub fn classify_keyframe(
    keyframe: &Keyframe,
    freezing_mean: f64,
    boiling_mean: f64,
) -> OutcomeClass {
    if epoch_has_life(keyframe.epoch) {
        OutcomeClass::Microbial
    } else {
        classify_lifeless_thermal(&keyframe.render_state, freezing_mean, boiling_mean)
    }
}

/// The orthogonal [`CensusTier`] of a single committed [`Keyframe`] (pure, total).
///
/// - No committed life signal ⇒ [`CensusTier::Lifeless`].
/// - Life present + a committed INTELLIGENCE signal ⇒ [`CensusTier::Intelligence`].
/// - Life present without an intelligence signal ⇒ [`CensusTier::Microbial`].
#[must_use]
pub fn census_tier_of_keyframe(keyframe: &Keyframe) -> CensusTier {
    if !epoch_has_life(keyframe.epoch) {
        CensusTier::Lifeless
    } else if has_intelligence_signal(&keyframe.render_state) {
        CensusTier::Intelligence
    } else {
        CensusTier::Microbial
    }
}

/// The committed [`CensusLabels`] of a single [`Keyframe`] (pure, total) — the raw readouts the
/// rarity-floor graders consume.
#[must_use]
pub fn census_labels_of_keyframe(keyframe: &Keyframe) -> CensusLabels {
    let rs = &keyframe.render_state;
    let max_tool_count = rs.civs.iter().map(|civ| civ.tool_count).max().unwrap_or(0);
    let total_confirmed_knowledge = rs
        .knowledge
        .iter()
        .fold(0u32, |acc, k| acc.saturating_add(k.confirmed));
    CensusLabels {
        life_present: epoch_has_life(keyframe.epoch),
        intelligence_present: has_intelligence_signal(rs),
        n_civ: rs.global.n_civ,
        max_tool_count,
        total_confirmed_knowledge,
    }
}

/// Classify a committed record (the in-memory `Vec<Event>` stream / `&[Event]` the edge
/// serializes) into a single [`OutcomeClass`] (pure, total, deterministic).
///
/// # Mapping
///
/// The outcome class reflects the world's **final committed state**, taken from the **last
/// committed [`Keyframe`]** in the record (keyframes are the only events carrying a committed epoch
/// class + render state). Non-keyframe events (beats, diagnostics, promotion-deferrals, `RunEnd`,
/// `RunAborted`) carry no committed outcome signal and are skipped for classification purposes.
///
/// # Totality on edge records
///
/// A record with **no keyframe at all** (empty record, a `RunAborted`-only record, a beats-only
/// record, …) carries no committed life-or-thermal signal, so it maps to the single defensible
/// lifeless default [`OutcomeClass::Dead`]. This is total: there is no input `&[Event]` for which
/// this function fails or panics.
///
/// `freezing_mean`/`boiling_mean` are forwarded to [`classify_keyframe`] — the production telling
/// wire passes the header table's `census.freezing_mean`/`boiling_mean` (D-083 Fix B / L104).
#[must_use]
pub fn classify_record(record: &[Event], freezing_mean: f64, boiling_mean: f64) -> OutcomeClass {
    match last_keyframe(record) {
        Some(keyframe) => classify_keyframe(keyframe, freezing_mean, boiling_mean),
        // No committed keyframe ⇒ no committed outcome signal ⇒ lifeless default.
        None => OutcomeClass::Dead,
    }
}

/// The orthogonal [`CensusTier`] of a committed record (pure, total). Same last-keyframe selection
/// as [`classify_record`]; a record with no keyframe is [`CensusTier::Lifeless`].
#[must_use]
pub fn census_tier(record: &[Event]) -> CensusTier {
    match last_keyframe(record) {
        Some(keyframe) => census_tier_of_keyframe(keyframe),
        None => CensusTier::Lifeless,
    }
}

/// The committed [`CensusLabels`] of a record (pure, total). Same last-keyframe selection as
/// [`classify_record`]; a record with no keyframe yields the all-default (lifeless) labels.
#[must_use]
pub fn census_labels(record: &[Event]) -> CensusLabels {
    match last_keyframe(record) {
        Some(keyframe) => census_labels_of_keyframe(keyframe),
        None => CensusLabels::default(),
    }
}

/// The last committed [`Keyframe`] in the record, if any. Pure, no panics, no indexing.
///
/// "Last" is by **stream position**, which equals "latest committed `macro_tick`" because
/// `ages-record` appends keyframes in monotonic `macro_tick` order (one committed transition at a
/// time) — so position order IS commit order for any legitimately-produced record. A hand-built
/// out-of-order `&[Event]` would not satisfy that, but no producer emits one.
#[must_use]
fn last_keyframe(record: &[Event]) -> Option<&Keyframe> {
    record.iter().rev().find_map(|event| match event {
        Event::Keyframe(keyframe) => Some(keyframe),
        _ => None,
    })
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_record::{AbortCause, BeatKind, Diagnostic};

    /// The documented DEFAULT thermal edges a no-table unit test passes (D-083 Fix B): the canonical
    /// 0.6/2.2 module consts that double as the byte-identity baseline (a threaded `classify_*` call at
    /// these values MUST equal the pre-threading verdict).
    const DFRZ: f64 = thermal_thresholds::FREEZING_MEAN;
    const DBOIL: f64 = thermal_thresholds::BOILING_MEAN;

    // ---- fixtures ----------------------------------------------------------

    fn keyframe(epoch: CommittedEpochClass) -> Keyframe {
        Keyframe {
            macro_tick: 0,
            epoch,
            render_state: RenderState::default(),
        }
    }

    /// A lifeless keyframe (`SterileQuiescent`) carrying a hand-picked per-cell `surface_temp` map.
    fn lifeless_with_temps(temps: Vec<f64>) -> Keyframe {
        let mut kf = keyframe(CommittedEpochClass::SterileQuiescent);
        kf.render_state.map.surface_temp = temps;
        kf
    }

    /// A civilizational keyframe with `n_civ` committed civs whose committed `tool_count` + a single
    /// confirmed-knowledge summary are planted (the INTELLIGENCE signal). `epoch` chooses the life
    /// axis.
    ///
    /// We do NOT name `CivRender` / `KnowledgeSummaryRender` (not re-exported through ages-record),
    /// so we grow the public typed `RenderState.civs` / `.knowledge` vectors with `resize_with(_,
    /// Default::default)` (both element types derive `Default`) and mutate the planted element's
    /// committed fields in place — purely through the public `RenderState` value.
    fn intelligent_keyframe(
        epoch: CommittedEpochClass,
        n_civ: u32,
        tool_count: u32,
        confirmed: u32,
    ) -> Keyframe {
        let mut kf = keyframe(epoch);
        kf.render_state.global.n_civ = n_civ;
        kf.render_state.civs.resize_with(1, Default::default);
        kf.render_state.civs[0].tool_count = tool_count;
        kf.render_state.knowledge.resize_with(1, Default::default);
        kf.render_state.knowledge[0].confirmed = confirmed;
        kf
    }

    // ---- life axis ---------------------------------------------------------

    #[test]
    fn life_axis_covers_all_five_epoch_classes() {
        assert!(!epoch_has_life(CommittedEpochClass::SterileQuiescent));
        assert!(epoch_has_life(CommittedEpochClass::BiosphericQuiescent));
        assert!(epoch_has_life(CommittedEpochClass::BiosphericActive));
        assert!(epoch_has_life(CommittedEpochClass::Civilizational));
        assert!(!epoch_has_life(CommittedEpochClass::CatastropheActive));
    }

    #[test]
    fn biospheric_and_civilizational_keyframes_are_microbial() {
        // OutcomeClass collapses all life to Microbial; the INTELLIGENCE split is on CensusTier.
        assert_eq!(
            classify_keyframe(
                &keyframe(CommittedEpochClass::BiosphericQuiescent),
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Microbial
        );
        assert_eq!(
            classify_keyframe(
                &keyframe(CommittedEpochClass::BiosphericActive),
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Microbial
        );
        assert_eq!(
            classify_keyframe(&keyframe(CommittedEpochClass::Civilizational), DFRZ, DBOIL),
            OutcomeClass::Microbial
        );
    }

    // ---- the surface_temp_mean aggregate (the documented reduction) --------

    #[test]
    fn surface_temp_mean_empty_is_none() {
        // Totality: empty map ⇒ no defined aggregate.
        assert_eq!(surface_temp_mean(&[]), None);
    }

    #[test]
    fn surface_temp_mean_is_equal_weight_arithmetic_mean() {
        // EXACT value: mean of {0.0, 1.0, 2.0, 3.0} = 1.5 (a threshold flip / wrong divisor dies).
        assert_eq!(surface_temp_mean(&[0.0, 1.0, 2.0, 3.0]), Some(1.5));
        // Single cell ⇒ that cell's value.
        assert_eq!(surface_temp_mean(&[0.42]), Some(0.42));
    }

    #[test]
    fn surface_temp_mean_non_finite_is_none() {
        // Totality: any ∞/NaN cell makes the aggregate non-finite ⇒ None (never graded).
        assert_eq!(surface_temp_mean(&[f64::INFINITY, 1.0]), None);
        assert_eq!(surface_temp_mean(&[f64::NEG_INFINITY, 1.0]), None);
        assert_eq!(surface_temp_mean(&[f64::NAN]), None);
        // A finite-but-descending vector still has a well-defined mean (totality over order).
        assert_eq!(surface_temp_mean(&[3.0, 2.0, 1.0, 0.0]), Some(1.5));
    }

    // ---- thermal split (Frozen / Boiled / Dead) ----------------------------

    #[test]
    fn thermal_split_frozen_boiled_temperate_dead_at_and_across_boundaries() {
        let frz = thermal_thresholds::FREEZING_MEAN;
        let boil = thermal_thresholds::BOILING_MEAN;
        // Below freezing ⇒ Frozen.
        assert_eq!(
            classify_lifeless_thermal(
                &lifeless_with_temps(vec![frz - 0.1]).render_state,
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Frozen
        );
        // AT the freezing edge ⇒ Frozen (inclusive `<=`).
        assert_eq!(
            classify_lifeless_thermal(&lifeless_with_temps(vec![frz]).render_state, DFRZ, DBOIL),
            OutcomeClass::Frozen
        );
        // Above boiling ⇒ Boiled.
        assert_eq!(
            classify_lifeless_thermal(
                &lifeless_with_temps(vec![boil + 0.1]).render_state,
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Boiled
        );
        // AT the boiling edge ⇒ Boiled (inclusive `>=`).
        assert_eq!(
            classify_lifeless_thermal(&lifeless_with_temps(vec![boil]).render_state, DFRZ, DBOIL),
            OutcomeClass::Boiled
        );
        // Strictly between ⇒ Dead (temperate-but-lifeless). Midpoint is in-band by construction.
        let mid = f64::midpoint(frz, boil);
        assert!(mid > frz && mid < boil);
        assert_eq!(
            classify_lifeless_thermal(&lifeless_with_temps(vec![mid]).render_state, DFRZ, DBOIL),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn thermal_split_empty_map_is_dead_totality() {
        // Totality: a lifeless world with NO committed surface_temp aggregate ⇒ Dead.
        assert_eq!(
            classify_lifeless_thermal(&lifeless_with_temps(vec![]).render_state, DFRZ, DBOIL),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn thermal_split_non_finite_map_is_dead_totality() {
        // Totality: a non-finite aggregate is never graded ⇒ Dead.
        assert_eq!(
            classify_lifeless_thermal(
                &lifeless_with_temps(vec![f64::INFINITY, 0.0]).render_state,
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn thermal_mean_uses_all_cells_not_just_first() {
        // A frozen-cold cell + a hot cell average into the temperate band ⇒ Dead, NOT Frozen/Boiled.
        // (Kills a "read only cell 0" or "max/min instead of mean" mutant.)
        let frz = thermal_thresholds::FREEZING_MEAN;
        let boil = thermal_thresholds::BOILING_MEAN;
        let cold = frz - 0.5;
        let hot = boil + 0.5;
        let mean = f64::midpoint(cold, hot);
        assert!(mean > frz && mean < boil, "fixture must average in-band");
        assert_eq!(
            classify_lifeless_thermal(
                &lifeless_with_temps(vec![cold, hot]).render_state,
                DFRZ,
                DBOIL
            ),
            OutcomeClass::Dead
        );
    }

    // ---- the SHARED thermal verdict (single source of truth) ---------------

    #[test]
    fn thermal_extreme_grades_the_named_extremes() {
        let frz = thermal_thresholds::FREEZING_MEAN;
        let boil = thermal_thresholds::BOILING_MEAN;
        // Snowball at/below the freezing edge; Runaway at/above the boiling edge; None between.
        assert_eq!(
            thermal_extreme(&[frz - 0.1], DFRZ, DBOIL),
            Some(ThermalExtreme::Snowball)
        );
        assert_eq!(
            thermal_extreme(&[frz], DFRZ, DBOIL),
            Some(ThermalExtreme::Snowball)
        );
        assert_eq!(
            thermal_extreme(&[boil + 0.1], DFRZ, DBOIL),
            Some(ThermalExtreme::Runaway)
        );
        assert_eq!(
            thermal_extreme(&[boil], DFRZ, DBOIL),
            Some(ThermalExtreme::Runaway)
        );
        assert_eq!(
            thermal_extreme(&[f64::midpoint(frz, boil)], DFRZ, DBOIL),
            None
        );
        // Totality: empty / non-finite ⇒ None (never graded).
        assert_eq!(thermal_extreme(&[], DFRZ, DBOIL), None);
        assert_eq!(thermal_extreme(&[f64::INFINITY, 0.0], DFRZ, DBOIL), None);
    }

    #[test]
    fn classify_lifeless_thermal_agrees_with_shared_thermal_extreme() {
        // The production class is the shared verdict BY CONSTRUCTION: Snowball⇒Frozen, Runaway⇒Boiled,
        // None⇒Dead. Pin the equivalence over every facet (boundary, between, empty, non-finite) so a
        // future drift between classify_lifeless_thermal and thermal_extreme is a test failure.
        let cases: Vec<Vec<f64>> = vec![
            vec![],
            vec![f64::INFINITY, 0.0],
            vec![f64::NAN],
            vec![thermal_thresholds::FREEZING_MEAN],
            vec![thermal_thresholds::FREEZING_MEAN - 0.5],
            vec![thermal_thresholds::BOILING_MEAN],
            vec![thermal_thresholds::BOILING_MEAN + 0.5],
            vec![f64::midpoint(
                thermal_thresholds::FREEZING_MEAN,
                thermal_thresholds::BOILING_MEAN,
            )],
            vec![0.6, 2.2, 1.4],
        ];
        for temps in cases {
            let rs = lifeless_with_temps(temps.clone()).render_state;
            let expected = match thermal_extreme(&temps, DFRZ, DBOIL) {
                Some(ThermalExtreme::Snowball) => OutcomeClass::Frozen,
                Some(ThermalExtreme::Runaway) => OutcomeClass::Boiled,
                None => OutcomeClass::Dead,
            };
            assert_eq!(
                classify_lifeless_thermal(&rs, DFRZ, DBOIL),
                expected,
                "thermal class must equal the shared verdict for {temps:?}"
            );
        }
    }

    // ---- classify_record produces ALL FOUR OutcomeClass values -------------

    #[test]
    fn classify_record_produces_all_four_classes() {
        let frz = thermal_thresholds::FREEZING_MEAN;
        let boil = thermal_thresholds::BOILING_MEAN;
        // Dead: lifeless, temperate aggregate.
        let dead = vec![Event::Keyframe(lifeless_with_temps(vec![f64::midpoint(
            frz, boil,
        )]))];
        // Frozen: lifeless, below freezing.
        let frozen = vec![Event::Keyframe(lifeless_with_temps(vec![frz - 0.2]))];
        // Boiled: lifeless, above boiling.
        let boiled = vec![Event::Keyframe(lifeless_with_temps(vec![boil + 0.2]))];
        // Microbial: a committed life signal.
        let microbial = vec![Event::Keyframe(keyframe(
            CommittedEpochClass::BiosphericQuiescent,
        ))];
        assert_eq!(classify_record(&dead, DFRZ, DBOIL), OutcomeClass::Dead);
        assert_eq!(classify_record(&frozen, DFRZ, DBOIL), OutcomeClass::Frozen);
        assert_eq!(classify_record(&boiled, DFRZ, DBOIL), OutcomeClass::Boiled);
        assert_eq!(
            classify_record(&microbial, DFRZ, DBOIL),
            OutcomeClass::Microbial
        );

        // Non-vacuity: all four are distinct values actually produced.
        let produced = [
            classify_record(&dead, DFRZ, DBOIL),
            classify_record(&frozen, DFRZ, DBOIL),
            classify_record(&boiled, DFRZ, DBOIL),
            classify_record(&microbial, DFRZ, DBOIL),
        ];
        assert!(produced.contains(&OutcomeClass::Dead));
        assert!(produced.contains(&OutcomeClass::Frozen));
        assert!(produced.contains(&OutcomeClass::Boiled));
        assert!(produced.contains(&OutcomeClass::Microbial));
    }

    // ---- INTELLIGENCE census tier, separable from microbial ----------------

    #[test]
    fn intelligence_tier_separable_from_microbial() {
        // A civilizational keyframe holding ≥1 tool ⇒ Intelligence (separable from microbial).
        let intel = intelligent_keyframe(CommittedEpochClass::Civilizational, 1, 1, 0);
        assert_eq!(census_tier_of_keyframe(&intel), CensusTier::Intelligence);

        // Bare biospheric life (no civ, no tools) ⇒ Microbial, NOT Intelligence.
        let micro = keyframe(CommittedEpochClass::BiosphericActive);
        assert_eq!(census_tier_of_keyframe(&micro), CensusTier::Microbial);

        // A lifeless world ⇒ Lifeless.
        let dead = lifeless_with_temps(vec![1.0]);
        assert_eq!(census_tier_of_keyframe(&dead), CensusTier::Lifeless);

        // The three tiers are genuinely distinct (non-vacuous separation).
        assert_ne!(
            census_tier_of_keyframe(&intel),
            census_tier_of_keyframe(&micro)
        );
        assert_ne!(
            census_tier_of_keyframe(&micro),
            census_tier_of_keyframe(&dead)
        );
    }

    #[test]
    fn intelligence_requires_civ_and_a_committed_signal() {
        // n_civ == 0 ⇒ NOT intelligence even with confirmed knowledge planted (no committed civ).
        let mut no_civ = intelligent_keyframe(CommittedEpochClass::Civilizational, 0, 5, 9);
        no_civ.render_state.global.n_civ = 0;
        assert_eq!(census_tier_of_keyframe(&no_civ), CensusTier::Microbial);

        // n_civ > 0 but tool_count BELOW threshold AND no confirmed knowledge ⇒ Microbial.
        let below = intelligent_keyframe(CommittedEpochClass::Civilizational, 1, 0, 0);
        assert_eq!(census_tier_of_keyframe(&below), CensusTier::Microbial);

        // n_civ > 0, tool_count below threshold, BUT confirmed knowledge present ⇒ Intelligence
        // (the OR disjunction of D-070).
        let via_knowledge = intelligent_keyframe(CommittedEpochClass::Civilizational, 1, 0, 1);
        assert_eq!(
            census_tier_of_keyframe(&via_knowledge),
            CensusTier::Intelligence
        );
    }

    #[test]
    fn intelligence_tool_count_threshold_boundary() {
        let thr = INTELLIGENCE_TOOL_COUNT_THRESHOLD;
        // AT the threshold ⇒ Intelligence (inclusive `>=`).
        let at = intelligent_keyframe(CommittedEpochClass::Civilizational, 1, thr, 0);
        assert_eq!(census_tier_of_keyframe(&at), CensusTier::Intelligence);
        // One below the threshold (and no confirmed knowledge) ⇒ Microbial.
        let below = intelligent_keyframe(CommittedEpochClass::Civilizational, 1, thr - 1, 0);
        assert_eq!(census_tier_of_keyframe(&below), CensusTier::Microbial);
    }

    // ---- CensusLabels readouts ---------------------------------------------

    #[test]
    fn census_labels_read_committed_values() {
        let kf = intelligent_keyframe(CommittedEpochClass::Civilizational, 2, 3, 4);
        let labels = census_labels_of_keyframe(&kf);
        assert!(labels.life_present);
        assert!(labels.intelligence_present);
        assert_eq!(labels.n_civ, 2);
        assert_eq!(labels.max_tool_count, 3);
        assert_eq!(labels.total_confirmed_knowledge, 4);
    }

    #[test]
    fn census_labels_default_for_no_keyframe() {
        let labels = census_labels(&[]);
        assert_eq!(labels, CensusLabels::default());
        assert!(!labels.life_present);
        assert!(!labels.intelligence_present);
        assert_eq!(labels.n_civ, 0);
        assert_eq!(labels.max_tool_count, 0);
        assert_eq!(labels.total_confirmed_knowledge, 0);
    }

    #[test]
    fn census_labels_confirmed_knowledge_saturates() {
        // Sum over knowledge summaries saturates at u32::MAX (no overflow panic, NF-7).
        let mut kf = keyframe(CommittedEpochClass::Civilizational);
        kf.render_state.global.n_civ = 1;
        kf.render_state.knowledge.resize_with(2, Default::default);
        kf.render_state.knowledge[0].confirmed = u32::MAX;
        kf.render_state.knowledge[1].confirmed = 5;
        let labels = census_labels_of_keyframe(&kf);
        assert_eq!(labels.total_confirmed_knowledge, u32::MAX);
    }

    // ---- record selection / totality (carried over from P0) ----------------

    #[test]
    fn record_uses_last_keyframe() {
        let record = vec![
            Event::Keyframe(keyframe(CommittedEpochClass::SterileQuiescent)),
            Event::Beat(BeatKind { archetype_label: 7 }),
            Event::Keyframe(keyframe(CommittedEpochClass::Civilizational)),
        ];
        assert_eq!(
            classify_record(&record, DFRZ, DBOIL),
            OutcomeClass::Microbial
        );
        assert_eq!(census_tier(&record), CensusTier::Microbial);

        let record2 = vec![
            Event::Keyframe(keyframe(CommittedEpochClass::Civilizational)),
            Event::Keyframe(lifeless_with_temps(vec![0.0])),
            Event::RunEnd,
        ];
        // last keyframe is lifeless, mean 0.0 <= freezing ⇒ Frozen.
        assert_eq!(classify_record(&record2, DFRZ, DBOIL), OutcomeClass::Frozen);
        assert_eq!(census_tier(&record2), CensusTier::Lifeless);
    }

    #[test]
    fn non_keyframe_events_are_skipped() {
        let record = vec![
            Event::Beat(BeatKind { archetype_label: 1 }),
            Event::Keyframe(keyframe(CommittedEpochClass::BiosphericActive)),
            Event::Diagnostic(Diagnostic { code: 3 }),
            Event::PromotionDeferred { civ: 2 },
            Event::RunEnd,
        ];
        assert_eq!(
            classify_record(&record, DFRZ, DBOIL),
            OutcomeClass::Microbial
        );
    }

    #[test]
    fn empty_record_is_dead_and_lifeless() {
        assert_eq!(classify_record(&[], DFRZ, DBOIL), OutcomeClass::Dead);
        assert_eq!(census_tier(&[]), CensusTier::Lifeless);
    }

    #[test]
    fn run_aborted_only_record_is_dead() {
        let record = vec![Event::RunAborted(AbortCause::PanicUnwind)];
        assert_eq!(classify_record(&record, DFRZ, DBOIL), OutcomeClass::Dead);
        assert_eq!(census_tier(&record), CensusTier::Lifeless);
    }

    #[test]
    fn beats_and_diagnostics_only_record_is_dead() {
        let record = vec![
            Event::Beat(BeatKind { archetype_label: 9 }),
            Event::Diagnostic(Diagnostic { code: 1 }),
            Event::PromotionDeferred { civ: 0 },
        ];
        assert_eq!(classify_record(&record, DFRZ, DBOIL), OutcomeClass::Dead);
    }

    // ---- determinism (purity) ----------------------------------------------

    #[test]
    fn classify_record_is_deterministic() {
        let frz = thermal_thresholds::FREEZING_MEAN;
        let records = [
            vec![Event::Keyframe(keyframe(
                CommittedEpochClass::Civilizational,
            ))],
            vec![Event::Keyframe(lifeless_with_temps(vec![frz - 0.3]))],
            vec![Event::Keyframe(lifeless_with_temps(vec![5.0]))],
            vec![Event::Keyframe(keyframe(
                CommittedEpochClass::BiosphericQuiescent,
            ))],
        ];
        for record in &records {
            assert_eq!(
                classify_record(record, DFRZ, DBOIL),
                classify_record(record, DFRZ, DBOIL)
            );
            assert_eq!(census_tier(record), census_tier(record));
            assert_eq!(census_labels(record), census_labels(record));
        }
    }

    // (b) Reads ONLY the record: records are constructed directly here — no WorldState, no
    // scheduler, no kernel stepping is involved anywhere in this crate (enforced by the absence of
    // those deps in Cargo.toml). This exercises the full classifier against hand-built records.
    #[test]
    fn classifies_directly_built_records_without_model() {
        let microbial = vec![Event::Keyframe(keyframe(
            CommittedEpochClass::BiosphericQuiescent,
        ))];
        let dead = vec![Event::Keyframe(lifeless_with_temps(vec![1.0]))];
        assert_eq!(
            classify_record(&microbial, DFRZ, DBOIL),
            OutcomeClass::Microbial
        );
        assert_eq!(classify_record(&dead, DFRZ, DBOIL), OutcomeClass::Dead);
    }

    // ---- D-083 Fix B: the thermal edges are now VALUE-tunable ConstantsTable fields -----

    /// BYTE-IDENTITY (D-083 Fix B): threading the edges as params is behaviour-IDENTICAL to the
    /// pre-threading inline grading WHEN the caller passes the canonical 0.6/2.2 (== the module
    /// consts that mirror `census.freezing_mean`/`boiling_mean`). The pre-change verdicts are the
    /// inline grading recomputed here directly from [`surface_temp_mean`] vs the module consts; the
    /// threaded `classify_record(.., DFRZ, DBOIL)` must equal them over a fixture corpus spanning all
    /// four classes + the boundaries + the totality holes. (L104: the default consts ARE the
    /// byte-identity baseline the census's 0.6/2.2 table fields also realise.)
    #[test]
    fn threading_at_default_edges_is_byte_identical_to_inline_grading() {
        // Reference: the pre-threading inline rule, recomputed against the module consts directly.
        fn pre_change_lifeless(temps: &[f64]) -> OutcomeClass {
            match surface_temp_mean(temps) {
                Some(m) if m >= thermal_thresholds::BOILING_MEAN => OutcomeClass::Boiled,
                Some(m) if m <= thermal_thresholds::FREEZING_MEAN => OutcomeClass::Frozen,
                Some(_) | None => OutcomeClass::Dead,
            }
        }
        let corpus: Vec<Vec<f64>> = vec![
            vec![],                           // totality: empty ⇒ Dead
            vec![f64::INFINITY, 0.0],         // totality: non-finite ⇒ Dead
            vec![f64::NAN],                   // totality: NaN ⇒ Dead
            vec![DFRZ - 0.5],                 // below freezing ⇒ Frozen
            vec![DFRZ],                       // at freezing edge ⇒ Frozen
            vec![f64::midpoint(DFRZ, DBOIL)], // temperate ⇒ Dead
            vec![DBOIL],                      // at boiling edge ⇒ Boiled
            vec![DBOIL + 0.5],                // above boiling ⇒ Boiled
            vec![0.6, 2.2, 1.4],              // multi-cell mean ⇒ temperate ⇒ Dead
        ];
        for temps in &corpus {
            let rec = vec![Event::Keyframe(lifeless_with_temps(temps.clone()))];
            assert_eq!(
                classify_record(&rec, DFRZ, DBOIL),
                pre_change_lifeless(temps),
                "threading at 0.6/2.2 must equal the pre-change inline grading for {temps:?}"
            );
        }
        // A LIFE keyframe is unaffected by the thermal edges (the split is lifeless-only): Microbial
        // at the defaults exactly as before.
        let life = vec![Event::Keyframe(keyframe(
            CommittedEpochClass::BiosphericActive,
        ))];
        assert_eq!(classify_record(&life, DFRZ, DBOIL), OutcomeClass::Microbial);
    }

    /// TUNABILITY (D-083 Fix B): moving the thermal edges MOVES the realized Frozen/Boiled/Dead
    /// split. A world that is temperate-Dead at the canonical 0.6/2.2 becomes Frozen once
    /// `freezing_mean` is RAISED above its mean, and Boiled once `boiling_mean` is LOWERED below it —
    /// the whole point of activating the previously-DEAD `census.freezing_mean`/`boiling_mean` fields
    /// (D-083 GAP 2 / L106: a dead field is only proven live when perturbing it changes an output).
    #[test]
    fn perturbing_the_edges_moves_the_thermal_split() {
        // A temperate world (single-cell mean 1.4) that is Dead at the canonical edges.
        let temperate = vec![1.4f64];
        assert_eq!(surface_temp_mean(&temperate), Some(1.4));
        // The fixture sits strictly inside the canonical temperate band (a const fact — L57).
        const { assert!(1.4 > DFRZ && 1.4 < DBOIL) };
        assert_eq!(
            thermal_extreme(&temperate, DFRZ, DBOIL),
            None,
            "temperate at the canonical edges"
        );
        let rec = vec![Event::Keyframe(lifeless_with_temps(temperate.clone()))];
        assert_eq!(classify_record(&rec, DFRZ, DBOIL), OutcomeClass::Dead);

        // RAISE freezing_mean above the world's mean ⇒ now Snowball/Frozen.
        let raised_frz = 1.5;
        assert_eq!(
            thermal_extreme(&temperate, raised_frz, DBOIL),
            Some(ThermalExtreme::Snowball)
        );
        assert_eq!(
            classify_record(&rec, raised_frz, DBOIL),
            OutcomeClass::Frozen
        );

        // LOWER boiling_mean below the world's mean ⇒ now Runaway/Boiled.
        let lowered_boil = 1.3;
        assert_eq!(
            thermal_extreme(&temperate, DFRZ, lowered_boil),
            Some(ThermalExtreme::Runaway)
        );
        assert_eq!(
            classify_record(&rec, DFRZ, lowered_boil),
            OutcomeClass::Boiled
        );
    }
}
