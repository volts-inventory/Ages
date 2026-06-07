//! The `render` subcommand — the three-telling dispatch (D-055 / D-067), plus the preserved P0
//! classify-only census path.
//!
//! # Two coexisting surfaces
//!
//! 1. **The telling dispatch (P4, D-067):** `ages render <record> --telling {history|live|prose}`
//!    reads the record, parses it ONCE via [`ages_tellings::feed_read::parse_record`] (which applies
//!    the split version gate — a `feed_schema_version` mismatch is a returned value, NF-6/NF-7), and
//!    dispatches into `ages-tellings`. `history` / `prose` render directly off the parsed
//!    [`ages_tellings::feed_read::RecordView`]; `live` reconstructs a `Vec<ages_world::Event>` from the
//!    view via the CLI-local pure adapter [`view_to_events`] (the re-render-side inverse of the edge
//!    projection — it NEVER re-runs the kernel), then renders via `live::render_live`.
//!
//! 2. **The census path (P0, preserved):** [`classify_at`] / [`outcome_label`] / [`render_record`] +
//!    the std-only keyframe scanners + [`reconstruct_keyframe`] are UNCHANGED — the outcome-census
//!    harness calls [`classify_at`] directly (D-067), so this surface stays public and behaves
//!    identically.
//!
//! Both surfaces are RE-RENDER ONLY (they read the stored record, never re-run the kernel — D-006/D-067)
//! and TOTAL (every failure is a returned [`RenderError`] value, NF-7).
//!
//! # The `view_to_events` reconstruction limitation (documented)
//!
//! [`view_to_events`] rebuilds each keyframe's [`ages_world::RenderState`] by populating a
//! [`ages_world::WorldState`] from the view's PUBLICLY-WRITABLE committed fields and calling
//! [`ages_world::RenderState::from_committed`] (the only constructor of a populated `RenderState` — the
//! per-engine render sub-structs are not re-exported from the `ages_world` root, so a field-for-field
//! literal is not nameable from this crate). The conserved-arm-derived fields (atmosphere O2/CO2/
//! volatile, per-cell nutrient, lineage population) have NO public write route on `WorldState`, so they
//! reconstruct to their genesis-zero baseline rather than the stored value — a deterministic, documented
//! loss bounded to those derived scalars. Every directly-committed fact (epoch, counts, activity,
//! catastrophe, the tectonic/climate/dynamo modes, civ bands/phase/collapse/belief, claimed-cell /
//! tool counts, figures) reconstructs faithfully; the drift-guard test pins those.
//!
//! The doc text names crate identifiers / domain jargon (RenderState, WorldState, SoA, n_cells, the
//! per-engine field names, O2/CO2); a module-scoped `doc_markdown` allow is cleaner than backticking
//! every token (LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use std::fmt;
use std::fs;
use std::io::{self, Write};

use ages_classifier::{classify_record, OutcomeClass};
use ages_tellings::feed_read::{
    parse_record, BeliefDescriptorView, CellBiosphereRenderView, CivRenderView, CivStateView,
    CollapseScalarView, EventView, FeedReadError, FigureView, GlobalRenderView,
    PerCellMapRenderView, RecordView, RenderStateView,
};
use ages_tellings::highlight::render_highlights;
use ages_tellings::history::render_history;
use ages_tellings::live::{render_live, LivePacing};
use ages_tellings::maps::{render_maps, MapViewport};
use ages_tellings::prose::render_prose;
use ages_world::{
    AbortCause, BeatKind, BeliefDescriptor, BeliefIntensity, CivBand, CivPhase, CivState,
    ClimateMode, CollapseScalar, CollapseSeverity, CommittedEpochClass, Diagnostic, DynamoState,
    Event, FigureProminence, FigureRole, FigureSlot, FigureState, FinalPopulation, Keyframe,
    LifeExpectancyBand, PressureKind, RecordRef, RenderState, SurplusReserveBand, SurvivorFraction,
    TectonicMode, WorldState, BELIEF_DESCRIPTOR_WIDTH, FIGURE_CAP, N_PRESSURES,
};

use crate::args::Telling;

/// A `render` failure — a returned VALUE (NF-7).
#[derive(Debug)]
pub enum RenderError {
    /// Failed to read the record file.
    Read {
        /// The record path that could not be read.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// Writing the rendered summary line failed.
    Write(io::Error),
    /// The tellings record reader refused / failed to parse the record (NF-7): an empty / malformed
    /// record, a missing header, OR a `feed_schema_version` (render-key) mismatch — all returned as a
    /// value, never a panic (D-067 / D-064(e)).
    Feed {
        /// The record path that could not be parsed.
        path: String,
        /// The underlying feed-read error (carries the version mismatch / malformed-line detail).
        source: FeedReadError,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Read { path, source } => {
                write!(f, "cannot read record `{path}`: {source}")
            }
            RenderError::Write(e) => write!(f, "writing render summary failed: {e}"),
            RenderError::Feed { path, source } => {
                write!(f, "cannot render record `{path}`: {source}")
            }
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenderError::Read { source, .. } => Some(source),
            RenderError::Write(e) => Some(e),
            RenderError::Feed { source, .. } => Some(source),
        }
    }
}

/// The stable one-line label for an [`OutcomeClass`] (the P0 render summary).
#[must_use]
pub fn outcome_label(class: OutcomeClass) -> &'static str {
    match class {
        OutcomeClass::Dead => "dead",
        OutcomeClass::Frozen => "frozen",
        OutcomeClass::Boiled => "boiled",
        OutcomeClass::Microbial => "microbial",
    }
}

/// Classify the record at `path` and return its [`OutcomeClass`] (the testable core).
///
/// Reads the record, reconstructs the committed `Keyframe`s from its keyframe lines, and runs the
/// classifier. A record with no keyframes classifies as the lifeless default (the classifier's own
/// `None` branch). Total / no-panic (NF-7).
///
/// # Errors
///
/// Returns a [`RenderError::Read`] if the record file cannot be read.
pub fn classify_at(path: &str) -> Result<OutcomeClass, RenderError> {
    let text = fs::read_to_string(path).map_err(|source| RenderError::Read {
        path: path.to_string(),
        source,
    })?;
    let events = reconstruct_keyframe_events(&text);
    Ok(classify_record(&events))
}

/// Render the record at `path` to `out` as a one-line summary (the testable core).
///
/// # Errors
///
/// Returns a [`RenderError`] if the record cannot be read or the summary cannot be written.
pub fn render_record<O: Write>(path: &str, out: &mut O) -> Result<(), RenderError> {
    let class = classify_at(path)?;
    writeln!(out, "outcome: {}", outcome_label(class)).map_err(RenderError::Write)
}

/// Execute the `render` subcommand: classify the record and print its summary line.
///
/// The legacy P0 entry (kept for any caller that wants the census summary line directly); the binary
/// dispatches through [`execute_telling`] (D-067). Total / no-panic (NF-7).
///
/// # Errors
///
/// Returns a [`RenderError`] (see [`render_record`]).
pub fn execute<O: Write>(record: &str, out: &mut O) -> Result<(), RenderError> {
    render_record(record, out)
}

/// Execute `ages render <record> --telling {history|live|prose}` — the D-067 telling dispatch.
///
/// Reads the record file, parses it ONCE via [`parse_record`] (applying the split version gate), and
/// dispatches into `ages-tellings`:
/// - [`Telling::History`] → `render_history` + `render_maps` (default viewport),
/// - [`Telling::Prose`] → `render_prose` + `render_highlights`,
/// - [`Telling::Live`] → reconstruct `Vec<Event>` from the view via [`view_to_events`], then
///   `render_live` (default pacing).
///
/// Re-render only (reads the STORED record, never re-runs the kernel — D-067). Total / no-panic
/// (NF-7): every failure is a returned [`RenderError`] value.
///
/// # Errors
///
/// Returns [`RenderError::Read`] if the record file cannot be read, [`RenderError::Feed`] if the
/// tellings reader refuses it (empty / malformed / missing-header / `feed_schema_version` mismatch),
/// or [`RenderError::Write`] if the rendered output cannot be written.
pub fn execute_telling<O: Write>(
    record: &str,
    telling: Telling,
    out: &mut O,
) -> Result<(), RenderError> {
    let text = fs::read_to_string(record).map_err(|source| RenderError::Read {
        path: record.to_string(),
        source,
    })?;
    let rv = parse_record(&text).map_err(|source| RenderError::Feed {
        path: record.to_string(),
        source,
    })?;
    let rendered = match telling {
        Telling::History => {
            let mut s = render_history(&rv);
            s.push_str(&render_maps(&rv, MapViewport::default()));
            s
        }
        Telling::Prose => {
            let mut s = render_prose(&rv);
            s.push_str(&render_highlights(&rv));
            s
        }
        Telling::Live => {
            let events = view_to_events(&rv);
            render_live(&events, LivePacing::default())
        }
    };
    out.write_all(rendered.as_bytes())
        .map_err(RenderError::Write)
}

// =====================================================================================================
// The D-067 live-telling reconstruction adapter: `view_to_events` (CLI-LOCAL, pure, no kernel re-run).
//
// Maps each `EventView` → `ages_world::Event`, reconstructing a keyframe's `RenderState` from the
// stored view. It is the re-render-side INVERSE of the edge's projection: each enum-string parser below
// is the inverse of an edge `*_tag` fn (crates/edge/src/projection.rs); an UNRECOGNIZED tag falls back
// to a deterministic, documented default (never a panic — NF-7 / forward-compat).
//
// See the module-doc limitation note: the conserved-arm-derived RenderState fields (atmosphere /
// nutrient / lineage population) reconstruct to genesis-zero (no public write route on WorldState);
// every directly-committed fact reconstructs faithfully via `RenderState::from_committed`.
// =====================================================================================================

/// Reconstruct the in-memory `Vec<Event>` from a parsed [`RecordView`] (the D-067 live-telling adapter).
///
/// Pure / deterministic: a fixed-order map over the view's events; it reads STORED values and NEVER
/// re-runs the kernel. An [`EventView::Unknown`] is SKIPPED (forward-compat — the build did not
/// recognize the event kind).
#[must_use]
pub fn view_to_events(rv: &RecordView) -> Vec<Event> {
    rv.events.iter().filter_map(event_from_view).collect()
}

/// Map one [`EventView`] → an [`Event`], or `None` for the forward-compatible [`EventView::Unknown`].
fn event_from_view(ev: &EventView) -> Option<Event> {
    Some(match ev {
        EventView::Keyframe {
            macro_tick,
            epoch,
            render_state,
        } => Event::Keyframe(Keyframe {
            macro_tick: *macro_tick,
            // An unknown epoch tag falls back to the lifeless `SterileQuiescent` baseline (documented;
            // never a panic) — keep the keyframe rather than drop it (lossless re-render).
            epoch: epoch_from_tag(epoch).unwrap_or(CommittedEpochClass::SterileQuiescent),
            render_state: render_state_from_view(render_state),
        }),
        EventView::Beat { archetype_label } => Event::Beat(BeatKind {
            archetype_label: *archetype_label,
        }),
        EventView::PromotionDeferred { civ } => Event::PromotionDeferred { civ: *civ },
        EventView::Diagnostic { code } => Event::Diagnostic(Diagnostic { code: *code }),
        EventView::RunEnd => Event::RunEnd,
        EventView::RunAborted { cause } => Event::RunAborted(abort_cause_from_tag(cause)),
        // FORWARD-COMPAT: an event kind this build does not recognize is skipped.
        EventView::Unknown => return None,
    })
}

/// Reconstruct a [`RenderState`] from a [`RenderStateView`] by populating a [`WorldState`] from the
/// view's PUBLICLY-WRITABLE committed fields and projecting via [`RenderState::from_committed`].
///
/// See the module-doc limitation note: the conserved-arm-derived fields (atmosphere / nutrient /
/// lineage population) reconstruct to genesis-zero (no public write route). Every directly-committed
/// fact is reconstructed here. Pure / deterministic; no kernel re-run.
fn render_state_from_view(rs: &RenderStateView) -> RenderState {
    let n_cells = rs.global.n_cells as usize;
    let n_civ = rs.global.n_civ as usize;
    let mut w = WorldState::with_dims(n_cells, n_civ);

    // ---- Global scalars + the committed modes (parsed from the verbatim tag strings). ----
    apply_global(&mut w, &rs.global);

    // ---- The per-cell map SoA (the directly-committed f64 streams). ----
    apply_map(&mut w, &rs.map);

    // ---- The per-cell biosphere slot descriptors (trophic + traits; population is a conserved Stock
    //      with no public writer, so it reconstructs to genesis-zero). ----
    apply_biosphere(&mut w, &rs.biosphere);

    // ---- Per-civ committed descriptors. ----
    apply_civs(&mut w, &rs.civs, n_cells, n_civ);

    // ---- The standing-relations matrix + the figures cast. ----
    if rs.standing_relations.len() == w.standing_relations.len() {
        w.standing_relations.clone_from(&rs.standing_relations);
    }
    apply_figures(&mut w, &rs.figures);

    RenderState::from_committed(&w)
}

/// Apply the view's global scalars + committed mode tags onto `w`.
fn apply_global(w: &mut WorldState, g: &GlobalRenderView) {
    w.activity = g.activity;
    w.catastrophe_open = g.catastrophe_open;
    w.tectonic_mode = tectonic_mode_from_tag(&g.tectonic_mode);
    w.climate_mode = climate_mode_from_tag(&g.climate_mode);
    w.dynamo_state = dynamo_state_from_tag(&g.dynamo_state);
}

/// Apply the view's per-cell map SoA onto `w` (each `Vec` `len == n_cells`; mismatched lengths are a
/// corrupt record and are SKIPPED for that field rather than panicking — NF-7).
fn apply_map(w: &mut WorldState, m: &PerCellMapRenderView) {
    clone_if_len(&mut w.surface_temp, &m.surface_temp);
    clone_if_len(&mut w.albedo, &m.albedo);
    clone_if_len(&mut w.pressure, &m.pressure);
    clone_if_len(&mut w.sea_level, &m.sea_level);
    clone_if_len(&mut w.continental_area, &m.continental_area);
    clone_if_len(&mut w.radiation_dose, &m.radiation_dose);
    clone_if_len(&mut w.mineral_stocks, &m.mineral_stocks);
    clone_if_len(&mut w.gpp, &m.gpp);
    clone_if_len(&mut w.mortality, &m.mortality);
    // `nutrient` / `population` / `carrying_capacity` / `influence_peak` are derived/conserved on the
    // project side (from arms / lineage stocks / the influence field) — not directly settable here.
}

/// Apply the view's biosphere slot descriptors (trophic level + trait bins) per cell onto `w`.
fn apply_biosphere(w: &mut WorldState, cells: &[CellBiosphereRenderView]) {
    for (cell, cb) in cells.iter().enumerate() {
        let Some(arena) = w.biosphere.get_mut(cell) else {
            break;
        };
        for (s, slot_view) in cb.slots.iter().enumerate() {
            if let Some(slot) = arena.get_mut(s) {
                slot.trophic = slot_view.trophic;
                apply_traits(&mut slot.traits.bins, &slot_view.traits);
            }
        }
    }
}

/// Apply the view's per-civ committed descriptors (state bands/phase, collapse, belief, dogmatism
/// accumulator, capability bits, claimed cells via the influence field) onto `w`.
fn apply_civs(w: &mut WorldState, civs: &[CivRenderView], n_cells: usize, n_civ: usize) {
    for (civ, cv) in civs.iter().enumerate() {
        if let Some(state) = w.civ_state.get_mut(civ) {
            *state = civ_state_from_view(&cv.state);
        }
        if let Some(collapse) = w.collapse.get_mut(civ) {
            *collapse = collapse_scalar_from_view(&cv.collapse);
        }
        // belief / dogmatism-accumulator / capability are read at the civ's HOME cell index
        // (civ % n_cells) * n_civ + civ — the same convention `project_civ` uses.
        if n_cells > 0 {
            let home = (civ % n_cells) * n_civ + civ;
            if let Some(b) = w.belief.get_mut(home) {
                *b = belief_descriptor_from_view(&cv.belief);
            }
            if let Some(d) = w.dogmatism_accumulator.get_mut(home) {
                *d = cv.dogmatism_accumulator;
            }
        }
        // `claimed_cell_count` / `tool_count` / `capability` are projected from the committed
        // `influence` + `tech_capability` fields: mark the first `claimed_cell_count` cells claimed and
        // OR the capability bits into each claimed cell so the projection recovers the same union/count.
        apply_civ_claims(w, civ, cv, n_cells, n_civ);
    }
}

/// Reconstruct the committed `influence` / `tech_capability` per-(cell, civ) entries so that the
/// project side recovers this civ's `claimed_cell_count`, `capability` union, and `tool_count`.
fn apply_civ_claims(
    w: &mut WorldState,
    civ: usize,
    cv: &CivRenderView,
    n_cells: usize,
    n_civ: usize,
) {
    let claimed = (cv.claimed_cell_count as usize).min(n_cells);
    for cell in 0..claimed {
        let idx = cell * n_civ + civ;
        if let Some(v) = w.influence.get_mut(idx) {
            *v = 1; // any > 0 marks the cell claimed (the project side tests `> 0`).
        }
        if let Some(set) = w.tech_capability.get_mut(idx) {
            for (word, src) in set.bits.iter_mut().zip(cv.capability.iter()) {
                *word = *src;
            }
        }
    }
}

/// Apply the view's figures cast onto `w.figures` (a `FixedCap<FigureSlot, FIGURE_CAP>`): each FILLED
/// view slot maps to its `FigureSlot` variant; the remaining slots stay `Empty`. Slots past
/// [`FIGURE_CAP`] are dropped (bounded — NF-3).
fn apply_figures(w: &mut WorldState, figures: &[FigureView]) {
    for (i, fv) in figures.iter().enumerate() {
        if i >= FIGURE_CAP {
            break;
        }
        match fv {
            FigureView::Live {
                civ,
                content_key,
                promoted_at,
                role,
                prominence,
            } => {
                let _ = w.figures.set(
                    i,
                    FigureSlot::Live(FigureState {
                        civ: *civ,
                        content_key: *content_key,
                        promoted_at: *promoted_at,
                        role: figure_role_from_tag(role),
                        prominence: figure_prominence_from_tag(prominence),
                    }),
                );
            }
            FigureView::Retired { record_ref } => {
                let _ = w
                    .figures
                    .set(i, FigureSlot::Retired(RecordRef(*record_ref)));
            }
            // FORWARD-COMPAT: an unrecognized figure kind leaves the slot Empty.
            FigureView::Unknown => {}
        }
    }
}

/// Clone `src` into `dst` only when the lengths match (a length mismatch is a corrupt record — skip
/// rather than resize, so the projection's `len == n_cells` invariant holds; NF-7).
fn clone_if_len(dst: &mut [f64], src: &[f64]) {
    if dst.len() == src.len() {
        dst.copy_from_slice(src);
    }
}

/// Copy the view's trait bins into the fixed `[f64; N_BINS]` slot, up to the array width (extra view
/// bins are dropped, missing ones stay 0.0 — bounded by the versioned basis, NF-3).
fn apply_traits(bins: &mut [f64], src: &[f64]) {
    for (dst, v) in bins.iter_mut().zip(src.iter()) {
        *dst = *v;
    }
}

/// Reconstruct a [`CivState`] from its view (bands / phase / surplus / life-expectancy parsed from the
/// verbatim tag strings; the level + founding tick copied).
fn civ_state_from_view(v: &CivStateView) -> CivState {
    CivState {
        institutions: civ_band_from_tag(&v.institutions),
        cohesion: civ_band_from_tag(&v.cohesion),
        complexity: civ_band_from_tag(&v.complexity),
        influence_level: v.influence_level,
        phase: civ_phase_from_tag(&v.phase),
        surplus_reserve: surplus_reserve_from_tag(&v.surplus_reserve),
        life_expectancy: life_expectancy_from_tag(&v.life_expectancy),
        founding_tick: v.founding_tick,
    }
}

/// Reconstruct a [`CollapseScalar`] from its view (bands + the ranked pressure vector parsed from tags).
fn collapse_scalar_from_view(v: &CollapseScalarView) -> CollapseScalar {
    let mut pressures = [PressureKind::None; N_PRESSURES];
    for (dst, tag) in pressures.iter_mut().zip(v.pressures.iter()) {
        *dst = pressure_kind_from_tag(tag);
    }
    CollapseScalar {
        severity: collapse_severity_from_tag(&v.severity),
        survivor_fraction: survivor_fraction_from_tag(&v.survivor_fraction),
        final_population: final_population_from_tag(&v.final_population),
        pressures,
    }
}

/// Reconstruct a [`BeliefDescriptor`] from its view (worldview levels + dogmatism / cultural-distance
/// tags + religion id).
fn belief_descriptor_from_view(v: &BeliefDescriptorView) -> BeliefDescriptor {
    let mut worldview = [0u8; BELIEF_DESCRIPTOR_WIDTH];
    for (dst, src) in worldview.iter_mut().zip(v.worldview.iter()) {
        *dst = *src;
    }
    BeliefDescriptor {
        worldview,
        dogmatism: belief_intensity_from_tag(&v.dogmatism),
        cultural_distance: belief_intensity_from_tag(&v.cultural_distance),
        religion: v.religion,
    }
}

// ----- The inverse-of-edge enum-tag parsers. Each is the inverse of an edge `*_tag` fn; an unknown
//       tag returns a deterministic, documented default (the `#[default]` / genesis variant) — NF-7. ---

/// Inverse of edge `tectonic_mode_tag`. Unknown ⇒ the genesis [`TectonicMode::Stagnant`] baseline.
fn tectonic_mode_from_tag(tag: &str) -> TectonicMode {
    match tag {
        "mobile" => TectonicMode::Mobile,
        "episodic" => TectonicMode::Episodic,
        _ => TectonicMode::Stagnant,
    }
}

/// Inverse of edge `climate_mode_tag`. Unknown ⇒ the genesis [`ClimateMode::Temperate`] baseline.
fn climate_mode_from_tag(tag: &str) -> ClimateMode {
    match tag {
        "runaway" => ClimateMode::Runaway,
        "snowball" => ClimateMode::Snowball,
        "tide_locked" => ClimateMode::TideLocked,
        _ => ClimateMode::Temperate,
    }
}

/// Inverse of edge `dynamo_state_tag`. Unknown ⇒ the genesis [`DynamoState::Off`] baseline.
fn dynamo_state_from_tag(tag: &str) -> DynamoState {
    match tag {
        "on" => DynamoState::On,
        _ => DynamoState::Off,
    }
}

/// Inverse of edge `civ_band_tag`. Unknown ⇒ the genesis [`CivBand::None`].
fn civ_band_from_tag(tag: &str) -> CivBand {
    match tag {
        "nascent" => CivBand::Nascent,
        "developed" => CivBand::Developed,
        "advanced" => CivBand::Advanced,
        _ => CivBand::None,
    }
}

/// Inverse of edge `civ_phase_tag`. Unknown ⇒ the genesis [`CivPhase::Dormant`].
fn civ_phase_from_tag(tag: &str) -> CivPhase {
    match tag {
        "rising" => CivPhase::Rising,
        "mature" => CivPhase::Mature,
        "collapsing" => CivPhase::Collapsing,
        "succeeded" => CivPhase::Succeeded,
        _ => CivPhase::Dormant,
    }
}

/// Inverse of edge `surplus_reserve_band_tag`. Unknown ⇒ the genesis-neutral [`SurplusReserveBand::Stable`].
fn surplus_reserve_from_tag(tag: &str) -> SurplusReserveBand {
    match tag {
        "exhausted" => SurplusReserveBand::Exhausted,
        "deficit" => SurplusReserveBand::Deficit,
        "surplus" => SurplusReserveBand::Surplus,
        _ => SurplusReserveBand::Stable,
    }
}

/// Inverse of edge `life_expectancy_band_tag`. Unknown ⇒ the genesis-neutral [`LifeExpectancyBand::Medium`].
fn life_expectancy_from_tag(tag: &str) -> LifeExpectancyBand {
    match tag {
        "low" => LifeExpectancyBand::Low,
        "high" => LifeExpectancyBand::High,
        _ => LifeExpectancyBand::Medium,
    }
}

/// Inverse of edge `collapse_severity_tag`. Unknown ⇒ the genesis [`CollapseSeverity::None`].
fn collapse_severity_from_tag(tag: &str) -> CollapseSeverity {
    match tag {
        "mild" => CollapseSeverity::Mild,
        "moderate" => CollapseSeverity::Moderate,
        "severe" => CollapseSeverity::Severe,
        _ => CollapseSeverity::None,
    }
}

/// Inverse of edge `survivor_fraction_tag`. Unknown ⇒ the genesis [`SurvivorFraction::None`].
fn survivor_fraction_from_tag(tag: &str) -> SurvivorFraction {
    match tag {
        "few" => SurvivorFraction::Few,
        "some" => SurvivorFraction::Some,
        "most" => SurvivorFraction::Most,
        _ => SurvivorFraction::None,
    }
}

/// Inverse of edge `final_population_tag`. Unknown ⇒ the genesis [`FinalPopulation::None`].
fn final_population_from_tag(tag: &str) -> FinalPopulation {
    match tag {
        "negligible" => FinalPopulation::Negligible,
        "low" => FinalPopulation::Low,
        "moderate" => FinalPopulation::Moderate,
        "high" => FinalPopulation::High,
        _ => FinalPopulation::None,
    }
}

/// Inverse of edge `pressure_kind_tag`. Unknown ⇒ the padding [`PressureKind::None`].
fn pressure_kind_from_tag(tag: &str) -> PressureKind {
    match tag {
        "environmental" => PressureKind::Environmental,
        "resource_depletion" => PressureKind::ResourceDepletion,
        "social_fracture" => PressureKind::SocialFracture,
        "external" => PressureKind::External,
        "disease" => PressureKind::Disease,
        _ => PressureKind::None,
    }
}

/// Inverse of edge `belief_intensity_tag`. Unknown ⇒ the genesis [`BeliefIntensity::None`].
fn belief_intensity_from_tag(tag: &str) -> BeliefIntensity {
    match tag {
        "low" => BeliefIntensity::Low,
        "moderate" => BeliefIntensity::Moderate,
        "high" => BeliefIntensity::High,
        _ => BeliefIntensity::None,
    }
}

/// Inverse of edge `figure_role_tag`. Unknown ⇒ the genesis [`FigureRole::None`].
fn figure_role_from_tag(tag: &str) -> FigureRole {
    match tag {
        "founder" => FigureRole::Founder,
        "ruler" => FigureRole::Ruler,
        "sage" => FigureRole::Sage,
        "prophet" => FigureRole::Prophet,
        "rebel" => FigureRole::Rebel,
        _ => FigureRole::None,
    }
}

/// Inverse of edge `figure_prominence_tag`. Unknown ⇒ the genesis [`FigureProminence::None`].
fn figure_prominence_from_tag(tag: &str) -> FigureProminence {
    match tag {
        "local" => FigureProminence::Local,
        "regional" => FigureProminence::Regional,
        "epochal" => FigureProminence::Epochal,
        _ => FigureProminence::None,
    }
}

/// Inverse of edge `abort_cause_tag`. Unknown ⇒ the deterministic [`AbortCause::PanicUnwind`] default.
fn abort_cause_from_tag(tag: &str) -> AbortCause {
    match tag {
        "conservation_residual" => AbortCause::ConservationResidual,
        "admissibility_exhaustion" => AbortCause::AdmissibilityExhaustion,
        _ => AbortCause::PanicUnwind,
    }
}

/// Reconstruct the committed [`Event::Keyframe`]s from a record's text (std-only — D-003).
///
/// Scans each line for a `"type":"Keyframe"` object and rebuilds the committed `Keyframe` from its
/// `macro_tick` + `epoch` tag. Non-keyframe lines (header, beats, terminal) are ignored — the
/// classifier reads only the keyframe stream. The reconstructed `RenderState` is the P0 empty
/// default (the record carries none — `feed_schema_version` 1).
fn reconstruct_keyframe_events(text: &str) -> Vec<Event> {
    text.lines()
        .filter_map(reconstruct_keyframe)
        .map(Event::Keyframe)
        .collect()
}

/// Reconstruct one committed [`Keyframe`] from a keyframe line, or `None` for any other line.
fn reconstruct_keyframe(line: &str) -> Option<Keyframe> {
    if scan_str(line, "type")? != "Keyframe" {
        return None;
    }
    let macro_tick = scan_u64(line, "macro_tick")?;
    let epoch = epoch_from_tag(scan_str(line, "epoch")?)?;
    Some(Keyframe {
        macro_tick,
        epoch,
        render_state: RenderState::default(),
    })
}

/// Map a feed epoch tag string back to its [`CommittedEpochClass`] (the inverse of the edge's
/// `epoch_tag`). Returns `None` for an unrecognized tag (forward-compatible — never a panic).
fn epoch_from_tag(tag: &str) -> Option<CommittedEpochClass> {
    match tag {
        "sterile_quiescent" => Some(CommittedEpochClass::SterileQuiescent),
        "biospheric_quiescent" => Some(CommittedEpochClass::BiosphericQuiescent),
        "biospheric_active" => Some(CommittedEpochClass::BiosphericActive),
        "civilizational" => Some(CommittedEpochClass::Civilizational),
        "catastrophe_active" => Some(CommittedEpochClass::CatastropheActive),
        _ => None,
    }
}

/// Scan a `"key":<digits>` integer field out of a flat JSON object line (std-only). See
/// `reproduce::scan_u64` — duplicated here to keep each subcommand module self-contained. Tolerates
/// OPTIONAL whitespace around the `:` for robustness against spec-legal padded headers.
fn scan_u64(line: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let after_colon = line[start..].trim_start().strip_prefix(':')?;
    let digits: String = after_colon
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u64>().ok()
}

/// Scan a `"key":"<value>"` string field out of a flat JSON object line (std-only). Returns the value
/// between the quotes (the P0 tags contain no escapes), or `None` if the key/quoted value is absent.
/// Tolerates OPTIONAL whitespace around the `:` for robustness against spec-legal padded headers.
fn scan_str<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let after_colon = line[start..].trim_start().strip_prefix(':')?;
    let rest = after_colon.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;
    use crate::run::{run_to_bytes, DEFAULT_STEPS};

    fn write_record(bytes: &[u8], tag: &str) -> String {
        let path =
            std::env::temp_dir().join(format!("ages_render_{}_{tag}.ndjson", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn render_runs_over_a_record_without_panicking() {
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS).unwrap();
        let path = write_record(&bytes, "ok");
        let mut out = Vec::<u8>::new();
        render_record(&path, &mut out).unwrap();
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("outcome: "), "summary line, got {text:?}");
        // The real lower-half set on a NON-SEEDED genesis world stays sterile ⇒ the lifeless default
        // class. `seed_lineage_population` is testonly-gated (D-010) and NOT enabled in the production
        // CLI, so the genesis world carries no starter biosphere; the run's committed keyframes only
        // ever reach `sterile_quiescent` / `catastrophe_active`, neither of which is a committed-life
        // signal (`epoch_has_life` is false for both), so the classifier returns its `Dead` default.
        assert!(
            text.contains("dead"),
            "non-seeded genesis run stays sterile ⇒ dead, got {text:?}"
        );
    }

    #[test]
    fn scan_str_reads_quoted_value() {
        let line = r#"{"type":"Keyframe","macro_tick":3,"epoch":"sterile_quiescent"}"#;
        assert_eq!(scan_str(line, "type"), Some("Keyframe"));
        assert_eq!(scan_str(line, "epoch"), Some("sterile_quiescent"));
        assert_eq!(scan_u64(line, "macro_tick"), Some(3));
        assert_eq!(scan_str(line, "absent"), None);
    }

    #[test]
    fn scans_tolerate_whitespace_around_colon() {
        // Spec-legal padding around the `:` still scans (robustness); the edge never emits this form.
        let line = r#"{"type" : "Keyframe" , "macro_tick" :  3 , "epoch": "sterile_quiescent"}"#;
        assert_eq!(scan_str(line, "type"), Some("Keyframe"));
        assert_eq!(scan_str(line, "epoch"), Some("sterile_quiescent"));
        assert_eq!(scan_u64(line, "macro_tick"), Some(3));
    }

    #[test]
    fn reconstructs_only_keyframe_lines() {
        let text = concat!(
            r#"{"record":"header","seed":1}"#,
            "\n",
            r#"{"type":"Keyframe","macro_tick":0,"epoch":"sterile_quiescent","render_state":{}}"#,
            "\n",
            r#"{"type":"Beat","archetype_label":2}"#,
            "\n",
            r#"{"type":"RunEnd"}"#,
            "\n",
        );
        let events = reconstruct_keyframe_events(text);
        assert_eq!(events.len(), 1, "only the one keyframe line");
        assert_eq!(classify_record(&events), OutcomeClass::Dead);
    }

    #[test]
    fn biospheric_keyframe_classifies_microbial() {
        // A reconstructed biospheric keyframe drives the classifier's life branch (the classifier
        // wiring is exercised end to end, not just the P0 sterile default).
        let line = r#"{"type":"Keyframe","macro_tick":4,"epoch":"biospheric_quiescent","render_state":{}}"#;
        let kf = reconstruct_keyframe(line).unwrap();
        assert_eq!(
            classify_record(&[Event::Keyframe(kf)]),
            OutcomeClass::Microbial
        );
    }

    #[test]
    fn unknown_epoch_tag_is_none_not_panic() {
        let line = r#"{"type":"Keyframe","macro_tick":0,"epoch":"future_tag"}"#;
        assert!(reconstruct_keyframe(line).is_none());
    }

    #[test]
    fn empty_record_classifies_dead() {
        assert_eq!(reconstruct_keyframe_events("").len(), 0);
        assert_eq!(
            classify_record(&reconstruct_keyframe_events("")),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn missing_file_is_read_error() {
        let mut out = Vec::<u8>::new();
        let res = render_record("/no/such/record.ndjson", &mut out);
        assert!(matches!(res, Err(RenderError::Read { .. })));
    }

    // =================================================================================================
    // P4 telling dispatch (D-067).
    // =================================================================================================

    #[test]
    fn each_telling_produces_nonempty_output_over_a_real_record() {
        // Behavioral: render a REAL record (run_to_bytes → temp file) under each telling; each is
        // non-empty. The default (no flag) == history.
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS).unwrap();
        let path = write_record(&bytes, "tellings");
        for telling in [Telling::History, Telling::Live, Telling::Prose] {
            let mut out = Vec::<u8>::new();
            execute_telling(&path, telling, &mut out).unwrap();
            assert!(!out.is_empty(), "telling {telling:?} produced empty output");
        }
        // The default verb (no --telling) is history (D-067): execute_telling with History matches.
        let mut hist = Vec::<u8>::new();
        execute_telling(&path, Telling::History, &mut hist).unwrap();
        let mut live = Vec::<u8>::new();
        execute_telling(&path, Telling::Live, &mut live).unwrap();
        assert_ne!(hist, live, "history and live render differently");
        // The live telling renders frames from reconstructed keyframes.
        assert!(
            String::from_utf8(live).unwrap().contains("live view"),
            "live telling renders the live-view banner"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_record_for_telling_is_read_error_not_panic() {
        let mut out = Vec::<u8>::new();
        let res = execute_telling("/no/such/record.ndjson", Telling::History, &mut out);
        assert!(matches!(res, Err(RenderError::Read { .. })));
    }

    #[test]
    fn feed_version_mismatch_is_feed_error_not_panic() {
        // NF-7 / D-067: a record at the WRONG feed_schema_version returns RenderError::Feed
        // (FeedSchemaMismatch), never a panic. Build a synthetic header at feed v1 (≠ supported v2).
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":16,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":1}"#;
        let record = format!("{header}\n{{\"type\":\"RunEnd\"}}\n");
        let path = write_record(record.as_bytes(), "mismatch");
        let mut out = Vec::<u8>::new();
        let res = execute_telling(&path, Telling::Live, &mut out);
        let _ = std::fs::remove_file(&path);
        match res {
            Err(RenderError::Feed {
                source:
                    FeedReadError::FeedSchemaMismatch {
                        recorded,
                        supported,
                    },
                ..
            }) => {
                assert_eq!(recorded, 1);
                assert_eq!(supported, 2);
            }
            other => panic!("expected RenderError::Feed(FeedSchemaMismatch), got {other:?}"),
        }
    }

    #[test]
    fn empty_record_for_telling_is_feed_error() {
        let path = write_record(b"", "empty");
        let mut out = Vec::<u8>::new();
        let res = execute_telling(&path, Telling::History, &mut out);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(
            res,
            Err(RenderError::Feed {
                source: FeedReadError::Empty,
                ..
            })
        ));
    }

    #[test]
    fn unknown_event_view_is_skipped_in_view_to_events() {
        // FORWARD-COMPAT: an EventView::Unknown is skipped (the build did not recognize the kind).
        let rv = RecordView {
            header: parse_real_header(),
            events: vec![EventView::Unknown, EventView::RunEnd],
        };
        let events = view_to_events(&rv);
        assert_eq!(events, vec![Event::RunEnd]);
    }

    /// Parse the header off a freshly-written real record (a HeaderView at the supported feed version).
    fn parse_real_header() -> ages_tellings::feed_read::HeaderView {
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        parse_record(&text).unwrap().header
    }

    // =================================================================================================
    // DRIFT-GUARD (D-067): seed a WorldState → RenderState::from_committed → Event::Keyframe →
    // ages_edge::project_event → serialize → feed_read::parse_record → view_to_events → assert the
    // reconstructed RenderState equals the original committed RenderState on the directly-committed
    // fields (enums + a civ + a figure). This proves the adapter is the faithful inverse of the edge
    // projection and would FAIL on a producer/reader/adapter tag drift.
    //
    // NOTE: the seed touches ONLY publicly-writable committed fields (the conserved-arm-derived
    // atmosphere / nutrient / lineage-population have no public write route and reconstruct to
    // genesis-zero — see the module-doc limitation), so the round-trip is faithful on every field the
    // adapter reconstructs.
    // =================================================================================================

    #[test]
    fn drift_guard_render_state_round_trips_through_the_adapter() {
        // (1) Seed a populated committed world (2 cells, 1 civ) — only publicly-writable fields.
        let mut w = WorldState::with_dims(2, 1);
        w.activity = 0.625;
        w.catastrophe_open = true;
        w.tectonic_mode = TectonicMode::Mobile;
        w.climate_mode = ClimateMode::Snowball;
        w.dynamo_state = DynamoState::On;
        w.surface_temp = vec![288.5, 300.25];
        w.albedo = vec![0.1, 0.2];
        w.civ_state[0].phase = CivPhase::Mature;
        w.civ_state[0].institutions = CivBand::Developed;
        w.civ_state[0].surplus_reserve = SurplusReserveBand::Surplus;
        w.civ_state[0].life_expectancy = LifeExpectancyBand::High;
        w.civ_state[0].founding_tick = 12;
        w.collapse[0].severity = CollapseSeverity::Severe;
        w.collapse[0].pressures[0] = PressureKind::SocialFracture;
        w.belief[0].dogmatism = BeliefIntensity::High;
        w.belief[0].religion = 7;
        // Civ 0 claims cell 1 (influence > 0) so claimed_cell_count + capability project non-trivially.
        w.influence[0] = 1; // (cell 0, civ 0)
        w.tech_capability[0].bits[0] = 0b1011; // 3 tools
        assert!(w.figures.set(
            0,
            FigureSlot::Live(FigureState {
                civ: 0,
                content_key: 99,
                promoted_at: 12,
                role: FigureRole::Prophet,
                prominence: FigureProminence::Epochal,
            })
        ));
        assert!(w.figures.set(1, FigureSlot::Retired(RecordRef(77))));
        let original = RenderState::from_committed(&w);

        // (2) Wrap → project via the REAL edge → serialize → parse via feed_read → view_to_events.
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":2}"#;
        let event = Event::Keyframe(Keyframe {
            macro_tick: 42,
            epoch: CommittedEpochClass::Civilizational,
            render_state: original.clone(),
        });
        let line = ages_edge::project_event(&event);
        let record = format!(
            "{header}\n{}",
            serde_json::to_string(&line).expect("edge DTO serializes")
        );
        let rv = parse_record(&record).expect("the generated record parses");
        let events = view_to_events(&rv);
        assert_eq!(events.len(), 1, "one keyframe reconstructed");
        let Event::Keyframe(kf) = &events[0] else {
            panic!("expected a Keyframe");
        };
        assert_eq!(kf.macro_tick, 42);
        assert_eq!(kf.epoch, CommittedEpochClass::Civilizational);
        let recon = &kf.render_state;

        // (3) The reconstructed RenderState equals the original on every directly-committed field.
        let og = &original.global;
        let rg = &recon.global;
        assert_eq!(rg.n_civ, og.n_civ);
        assert_eq!(rg.n_cells, og.n_cells);
        assert_eq!(rg.activity, og.activity);
        assert_eq!(rg.catastrophe_open, og.catastrophe_open);
        assert_eq!(rg.tectonic_mode, og.tectonic_mode);
        assert_eq!(rg.climate_mode, og.climate_mode);
        assert_eq!(rg.dynamo_state, og.dynamo_state);
        // The per-cell map f64 streams round-trip exactly.
        assert_eq!(recon.map.surface_temp, original.map.surface_temp);
        assert_eq!(recon.map.albedo, original.map.albedo);
        // A civ: bands / phase / collapse / belief + the derived claimed-cell / tool counts.
        let oc = &original.civs[0];
        let rc = &recon.civs[0];
        assert_eq!(rc.state.phase, oc.state.phase);
        assert_eq!(rc.state.institutions, oc.state.institutions);
        assert_eq!(rc.state.surplus_reserve, oc.state.surplus_reserve);
        assert_eq!(rc.state.life_expectancy, oc.state.life_expectancy);
        assert_eq!(rc.state.founding_tick, oc.state.founding_tick);
        assert_eq!(rc.collapse.severity, oc.collapse.severity);
        assert_eq!(rc.collapse.pressures[0], oc.collapse.pressures[0]);
        assert_eq!(rc.belief.dogmatism, oc.belief.dogmatism);
        assert_eq!(rc.belief.religion, oc.belief.religion);
        assert_eq!(rc.capability, oc.capability);
        assert_eq!(rc.claimed_cell_count, oc.claimed_cell_count);
        assert_eq!(rc.claimed_cell_count, 1);
        assert_eq!(rc.tool_count, oc.tool_count);
        assert_eq!(rc.tool_count, 3);
        // A figure: the Live + Retired slots round-trip with their enums.
        assert_eq!(recon.figures.capacity(), FIGURE_CAP);
        assert_eq!(recon.figures.get(0), original.figures.get(0));
        assert_eq!(recon.figures.get(1), original.figures.get(1));
    }

    #[test]
    fn enum_tag_parsers_are_the_inverse_of_the_edge_tags() {
        // Spot-check each parser against its known tag + the unknown-tag deterministic fallback (NF-7).
        assert_eq!(tectonic_mode_from_tag("episodic"), TectonicMode::Episodic);
        assert_eq!(tectonic_mode_from_tag("???"), TectonicMode::Stagnant);
        assert_eq!(climate_mode_from_tag("snowball"), ClimateMode::Snowball);
        assert_eq!(climate_mode_from_tag("???"), ClimateMode::Temperate);
        assert_eq!(dynamo_state_from_tag("on"), DynamoState::On);
        assert_eq!(dynamo_state_from_tag("???"), DynamoState::Off);
        assert_eq!(civ_phase_from_tag("succeeded"), CivPhase::Succeeded);
        assert_eq!(civ_phase_from_tag("???"), CivPhase::Dormant);
        assert_eq!(
            abort_cause_from_tag("conservation_residual"),
            AbortCause::ConservationResidual
        );
        assert_eq!(abort_cause_from_tag("???"), AbortCause::PanicUnwind);
        assert_eq!(figure_role_from_tag("prophet"), FigureRole::Prophet);
        assert_eq!(figure_role_from_tag("???"), FigureRole::None);
    }
}
