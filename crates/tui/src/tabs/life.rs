//! The V-5 LIFE, LINEAGES & ECOLOGY data tab (M8.7) — a pure deterministic LIST + DETAIL view over the
//! mirrored render-state's per-cell biosphere aggregates and the bounded notable-figures cast.
//!
//! # What this shows (REQUIREMENTS-TUI.md §15 V-1 / V-5)
//!
//! V-5 summarizes the biosphere from the GROUP-LEVEL aggregates the core exposes in its render-feed
//! contract — never per-individual streams, never the post-run report's deep trait histograms (R-1):
//!
//! * The world's LINEAGE SLOTS (the fixed-`K` array, projected SPARSE / filled-slots-only —
//!   M75-SPARSE-BIOSPHERE) flattened across cells into the LIST pane, each as a one-liner: the slot's
//!   trophic level (producer vs consumer), a headline trait-distribution highlight
//!   (body-size/tempo envelope, sociality, manipulator capability, cognition topology, banded N-9-style
//!   from the aggregate trait vector), and the standing population.
//! * The world TROPHIC STRUCTURE (producer vs consumer biomass share, aggregated over the per-cell
//!   `producer_biomass` / `heterotroph_biomass`) and the FOCAL lineage, surfaced in the LIST header.
//! * The bounded NOTABLE-FIGURES cast ([`RenderStateView::figures`], N-9 — promoted individuals ONLY,
//!   never a per-birth stream), as the alternate LIST mode.
//! * DETAIL: the selected lineage's trait highlights + a population TREND arrow (the S-1 idiom,
//!   [`crate::trend`]); or a selected figure's memorial-style card (the S-6 idiom).
//! * EMPTY / sterile world (no filled lineage slots in any cell) → the `"no inhabitants arose"`
//!   placeholder (V-6, cf. P-4) — rendered over the available state, never blank.
//!
//! # Determinism & discipline (G-1 / G-7 / D-3 / D-4)
//!
//! Pure, display-only, byte-stable: a left fold over the feed's DECLARED file-order biosphere `Vec`
//! (and, within each cell, the slots' committed ascending-index order), no `HashMap`, no clock/RNG, no
//! `unwrap`/`expect`/`panic`/`todo`. Numbers pass through [`crate::fmt_num`] (locale-independent,
//! round-half-to-even). All text is free-flowing sidebar text (not the fixed-cell map grid), so it is
//! width-1-safe by construction; an empty canvas is handled by the caller's compositor.
//!
//! # Read-only (G-1)
//!
//! This view reads ONLY the exposed per-cell / per-lineage / per-figure aggregates ([`RenderStateView`])
//! — no per-individual data beyond the bounded N-9 figures cast, and no new kernel facts. The recent
//! speciation / HGT / extinction BEATS V-5 names are carried as `EventView::Beat`s in the FEED WINDOW,
//! NOT in a single committed `RenderStateView` snapshot, so this state-only view cannot surface them;
//! the trophic-structure and slot one-liners stand in as the steady-state biosphere summary. Likewise
//! the S-1 trend reduces a population HISTORY across keyframes; a single snapshot carries one sample, so
//! the DETAIL trend reads the FORMING / neutral arrow (the defined `<= W`-keyframes state, see
//! [`crate::trend::population_trend`]) until a windowed variant is wired through (NON-PUBLIC NEED, see
//! the task report).

#![allow(clippy::doc_markdown)]

use ages_tellings::feed_read::{FigureView, LineageRenderView, RenderStateView};

use crate::fmt_num::format_whole;
use crate::trend::{population_trend, TrendArrow};

/// The exact V-5 placeholder line shown when the world is sterile and NO lineage slots are filled in any
/// cell (V-6, cf. P-4). Rendered over the available state rather than a blank pane — matches the
/// `species_card` wording so the two surfaces agree.
pub const NO_INHABITANTS: &str = "no inhabitants arose";

/// Which kind of row the LIST pane enumerates — the lineage SLOTS or the notable-figures CAST (V-5: the
/// LIST pane is "lineages or figures"). The active mode is display-only view state (D-3); this view
/// renders whichever the caller selects via [`render_life_tab_mode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LifeListMode {
    /// Enumerate the world's filled lineage slots (the default V-5 LIST mode).
    #[default]
    Lineages,
    /// Enumerate the bounded notable-figures cast ([`RenderStateView::figures`], N-9).
    Figures,
}

/// Render the V-5 LIFE, LINEAGES & ECOLOGY tab in the default ([`LifeListMode::Lineages`]) mode.
///
/// Returns `(list, detail)`: the LIST pane lines (per-slot one-liners over the world's filled lineage
/// slots, preceded by the trophic-structure / focal header) and the DETAIL pane lines for the
/// `selection`-th slot (its trait highlights + the S-1 population trend arrow). A sterile world (no
/// filled slots) yields the V-6 `"no inhabitants arose"` placeholder in BOTH panes. `selection` is
/// CLAMPED into range (an out-of-range index reads the last row), so the caller never indexes past the
/// list. Pure / deterministic / byte-stable (G-7 / D-3).
#[must_use]
pub fn render_life_tab(state: &RenderStateView, selection: usize) -> (Vec<String>, Vec<String>) {
    render_life_tab_mode(state, selection, LifeListMode::Lineages)
}

/// Render the V-5 tab in an explicit [`LifeListMode`] (lineages or the notable-figures cast).
///
/// Identical contract to [`render_life_tab`] but the caller chooses the LIST mode. In
/// [`LifeListMode::Figures`] the LIST enumerates the bounded figures cast and the DETAIL renders the
/// selected figure's memorial-style card (the S-6 idiom); an empty cast falls back to the lineage view's
/// placeholder so a world with biomass but no promoted figures is not mistaken for sterile.
#[must_use]
pub fn render_life_tab_mode(
    state: &RenderStateView,
    selection: usize,
    mode: LifeListMode,
) -> (Vec<String>, Vec<String>) {
    let lineages = world_lineages(state);
    if lineages.is_empty() {
        // V-6 (cf. P-4): a sterile world — no filled lineage slots in any cell. Placeholder over the
        // available state in BOTH panes, never blank.
        return (no_inhabitants_lines(), no_inhabitants_lines());
    }
    match mode {
        LifeListMode::Lineages => {
            let list = lineage_list_lines(state, &lineages);
            let clamped = clamp_selection(selection, lineages.len());
            let detail = lineage_detail_lines(&lineages[clamped]);
            (list, detail)
        }
        LifeListMode::Figures => {
            if state.figures.is_empty() {
                // No promoted figures yet: list the placeholder, but the world is NOT sterile, so the
                // DETAIL still shows the focal lineage rather than the V-6 line.
                let list = vec!["FIGURES".to_string(), NO_FIGURES.to_string()];
                let focal = focal_lineage(&lineages).unwrap_or(&lineages[0]);
                return (list, lineage_detail_lines(focal));
            }
            let list = figure_list_lines(&state.figures);
            let clamped = clamp_selection(selection, state.figures.len());
            let detail = figure_detail_lines(&state.figures[clamped], clamped);
            (list, detail)
        }
    }
}

/// The placeholder line shown in the FIGURES list when the world has biomass but no promoted figures yet
/// (N-9 — the cast is bounded and may be empty). Distinct from the V-6 sterile placeholder.
const NO_FIGURES: &str = "no notable figures yet";

/// One world lineage entry: a filled slot together with the cell index it was projected from, so the
/// LIST can disambiguate same-`slot` indices across cells deterministically.
struct WorldLineage<'a> {
    /// The cell index (file order) this slot was projected from.
    cell: usize,
    /// `true` when this slot is its cell's FOCAL lineage (its committed `slot == focal_lineage`).
    is_focal: bool,
    /// The slot's group-level aggregate projection.
    lineage: &'a LineageRenderView,
}

/// Flatten the world's FILLED lineage slots across all cells into a single deterministic LIST order:
/// cells in file order, and within a cell the slots in their committed ascending-index order (the order
/// the sparse feed emits them — M75-SPARSE-BIOSPHERE). Empty cells contribute nothing. No `HashMap` /
/// sort: the feed's declared order IS the byte-stable order (D-3).
fn world_lineages(state: &RenderStateView) -> Vec<WorldLineage<'_>> {
    let mut out: Vec<WorldLineage<'_>> = Vec::new();
    for (cell, bio) in state.biosphere.iter().enumerate() {
        for lineage in &bio.slots {
            out.push(WorldLineage {
                cell,
                is_focal: lineage.slot == bio.focal_lineage,
                lineage,
            });
        }
    }
    out
}

/// The world FOCAL lineage: the first flattened slot that is its cell's focal lineage, else `None` (the
/// caller falls back to the first slot). A left scan over the already-ordered list (deterministic).
fn focal_lineage<'a>(lineages: &'a [WorldLineage<'a>]) -> Option<&'a WorldLineage<'a>> {
    lineages.iter().find(|wl| wl.is_focal)
}

/// Clamp a display-only selection index into `0..len` (V-1 / S-6 selection lifecycle): an out-of-range
/// index — a stale selection after the list shrank — reads the LAST row, never panics, never indexes
/// past the end. `len >= 1` is guaranteed by the caller (the sterile path returns earlier).
fn clamp_selection(selection: usize, len: usize) -> usize {
    // `len >= 1` here; `len - 1` does not underflow.
    selection.min(len - 1)
}

/// The world TROPHIC STRUCTURE header (V-5): aggregate producer vs consumer biomass share across all
/// cells, plus the slot/figure counts and the focal-lineage tag — the LIST pane's scannable summary line
/// set. Producer / consumer share is banded qualitatively (not a precise percentage) per the
/// summary-level discipline (V-5: bands, not the underlying values).
fn trophic_header_lines(state: &RenderStateView, lineages: &[WorldLineage<'_>]) -> Vec<String> {
    let producer: f64 = state.biosphere.iter().map(|b| b.producer_biomass).sum();
    let consumer: f64 = state.biosphere.iter().map(|b| b.heterotroph_biomass).sum();
    let focal_tag = match focal_lineage(lineages) {
        Some(wl) => format!("focal slot {} (cell {})", wl.lineage.slot, wl.cell),
        None => "focal (none)".to_string(),
    };
    vec![
        "LIFE, LINEAGES & ECOLOGY".to_string(),
        format!(
            "trophic: producer {}  consumer {}  ({})",
            format_whole(producer),
            format_whole(consumer),
            producer_share_band(producer, consumer),
        ),
        format!("lineages: {}   {focal_tag}", lineages.len()),
    ]
}

/// A coarse qualitative band over the producer share of total biomass (V-5 trophic structure, N-9-style
/// banding — never the raw fraction). Deterministic band edges; a zero total reads `barren` (no
/// division by zero — D-4).
fn producer_share_band(producer: f64, consumer: f64) -> &'static str {
    let total = producer + consumer;
    if total <= 0.0 {
        return "barren";
    }
    let share = producer / total;
    if share >= 0.75 {
        "producer-dominated"
    } else if share >= 0.45 {
        "balanced"
    } else if share > 0.0 {
        "consumer-heavy"
    } else {
        "consumer-only"
    }
}

/// The LIST pane lines for the lineage mode: the trophic-structure header followed by a one-liner per
/// world lineage slot. Each one-liner carries the slot's trophic descriptor, a focal marker, the headline
/// trait highlight band, and the standing population (V-5: "per-lineage one-liners", never histograms).
fn lineage_list_lines(state: &RenderStateView, lineages: &[WorldLineage<'_>]) -> Vec<String> {
    let mut lines = trophic_header_lines(state, lineages);
    for wl in lineages {
        let marker = if wl.is_focal { '*' } else { ' ' };
        lines.push(format!(
            "{marker}slot {:>3} {}  {}  pop {}",
            wl.lineage.slot,
            trophic_label(wl.lineage.trophic),
            headline_trait_band(wl.lineage),
            format_whole(wl.lineage.population),
        ));
    }
    lines
}

/// The DETAIL pane lines for a selected lineage slot (V-5): its trait HIGHLIGHTS (banded N-9 views over
/// the aggregate trait vector — body-size/tempo envelope, sociality, manipulator capability, cognition
/// topology) plus the population TREND arrow (the S-1 idiom). Summary-level one-liners, never the full
/// trait histogram (R-1).
fn lineage_detail_lines(wl: &WorldLineage<'_>) -> Vec<String> {
    let l = wl.lineage;
    let focal = if wl.is_focal { " (FOCAL)" } else { "" };
    vec![
        format!("LINEAGE slot {}{focal}", l.slot),
        format!(
            "trophic: {}   biomass: {}   pop: {} {}",
            trophic_label(l.trophic),
            crate::fmt_num::format_fixed(l.biomass, 3),
            format_whole(l.population),
            single_sample_trend(l.population).glyph(),
        ),
        format!(
            "size/tempo: {}   sociality: {}",
            body_tempo_band(l),
            sociality_band(l),
        ),
        format!(
            "manipulator: {}   cognition: {}",
            manipulator_band(l),
            cognition_band(l),
        ),
        format!("origin: cell {}", wl.cell),
    ]
}

/// The S-1 population trend arrow for a SINGLE committed snapshot. A single `RenderStateView` carries one
/// population sample, which is `<= W` keyframes of history, so this is the defined FORMING / neutral
/// arrow (see the module docs and [`crate::trend::population_trend`]). Built through the canonical
/// reduction so a future windowed variant drops in without changing the glyph contract.
fn single_sample_trend(population: f64) -> TrendArrow {
    population_trend(&[population])
}

/// The LIST pane lines for the FIGURES mode (the bounded notable-figures cast, N-9): a one-liner per
/// FILLED cast slot in the feed's declared order. Promoted individuals only — never a per-birth stream.
fn figure_list_lines(figures: &[FigureView]) -> Vec<String> {
    let mut lines = vec![
        "NOTABLE FIGURES".to_string(),
        format!("cast: {}", figures.len()),
    ];
    for (i, fig) in figures.iter().enumerate() {
        lines.push(format!("{i:>3}  {}", figure_one_liner(fig)));
    }
    lines
}

/// A one-line summary of a notable-figure cast slot for the LIST (N-9). Reads the VERBATIM role /
/// prominence tag strings for a live figure; a retired figure surfaces its small-integer record ref; an
/// unrecognized `kind` (forward-compat catch-all) reads a neutral placeholder rather than dropping the
/// slot (D-4(a) / NF-7).
fn figure_one_liner(fig: &FigureView) -> String {
    match fig {
        FigureView::Live {
            civ,
            role,
            prominence,
            promoted_at,
            ..
        } => format!("civ {civ}  {role} ({prominence})  @ tick {promoted_at}"),
        FigureView::Retired { record_ref } => format!("retired figure #{record_ref}"),
        FigureView::Unknown => "(unrecognized figure)".to_string(),
    }
}

/// The DETAIL pane for a selected figure — the memorial-style card (the S-6 idiom): a read-only,
/// after-the-fact card naming the figure's owning civ, cultural role, prominence band, and promotion
/// tick (V-5: "a selected figure's memorial-style card"). A retired figure shows its record ref; an
/// unrecognized `kind` still produces a card (D-4(a)). `ordinal` is the figure's cast index, surfaced
/// for the header.
fn figure_detail_lines(fig: &FigureView, ordinal: usize) -> Vec<String> {
    match fig {
        FigureView::Live {
            civ,
            content_key,
            promoted_at,
            role,
            prominence,
        } => vec![
            format!("FIGURE #{ordinal} — {role}"),
            format!("of civ {civ}   prominence: {prominence}"),
            format!("promoted at tick {promoted_at}   key {content_key}"),
            "(notable figure, N-9 cast — after-the-fact)".to_string(),
        ],
        FigureView::Retired { record_ref } => vec![
            format!("FIGURE #{ordinal} — retired"),
            format!("record ref #{record_ref}"),
            "(retired from the active cast)".to_string(),
        ],
        FigureView::Unknown => vec![
            format!("FIGURE #{ordinal}"),
            "(unrecognized figure kind)".to_string(),
        ],
    }
}

/// The V-6 placeholder lines (cf. P-4): a header plus the `"no inhabitants arose"` line, so the pane is
/// never blank on a sterile / dead world.
fn no_inhabitants_lines() -> Vec<String> {
    vec![
        "LIFE, LINEAGES & ECOLOGY".to_string(),
        NO_INHABITANTS.to_string(),
    ]
}

// =====================================================================================================
// Templated band helpers — N-9 qualitative views over the GROUP-LEVEL aggregates. NEVER kernel facts,
// NEVER the full histogram. Deterministic band edges, no float-format dependence.
// =====================================================================================================

/// A coarse trait-distribution magnitude in `[0, 1]` — the mean of the lineage's aggregate trait vector
/// (`0.0` for an empty basis). Deterministic + panic-free (no division by zero — D-4). The single
/// reduction the trait bands key on, so they agree with one another.
fn trait_magnitude(l: &LineageRenderView) -> f64 {
    if l.traits.is_empty() {
        return 0.0;
    }
    let sum: f64 = l.traits.iter().copied().sum();
    #[allow(clippy::cast_precision_loss)]
    let count = l.traits.len() as f64;
    sum / count
}

/// Read one component of the aggregate trait vector by index, total / panic-free: an out-of-range index
/// (a shorter basis than this renderer expects) reads `0.0` rather than panicking (D-4 / forward-compat).
fn trait_at(l: &LineageRenderView, index: usize) -> f64 {
    l.traits.get(index).copied().unwrap_or(0.0)
}

/// Map a `[0, 1]` magnitude to a coarse qualitative TIER label (a templated N-9 view; deterministic band
/// edges). The shared 3-band primitive the highlight bands reuse.
fn tier_label(magnitude: f64) -> &'static str {
    if magnitude >= 0.66 {
        "high"
    } else if magnitude >= 0.33 {
        "moderate"
    } else {
        "low"
    }
}

/// The single headline trait HIGHLIGHT for the LIST one-liner (V-5): the dominant of the four banded axes
/// is too verbose for one line, so the one-liner shows the overall trait tier plus the size/tempo
/// envelope, the most legible at a glance.
fn headline_trait_band(l: &LineageRenderView) -> String {
    format!(
        "{} / {}",
        tier_label(trait_magnitude(l)),
        body_tempo_band(l)
    )
}

/// Body-size / metabolic-tempo envelope band (V-5 headline highlight): a templated band over the first
/// trait component (the size/tempo axis of the versioned basis), falling back to the overall magnitude
/// when the basis is too short. Slow-large vs fast-small is the legible envelope contrast.
fn body_tempo_band(l: &LineageRenderView) -> &'static str {
    let axis = if l.traits.is_empty() {
        trait_magnitude(l)
    } else {
        trait_at(l, 0)
    };
    if axis >= 0.66 {
        "large/slow"
    } else if axis >= 0.33 {
        "mid"
    } else {
        "small/fast"
    }
}

/// Sociality band (V-5 highlight): a templated band over the standing-population group size (the
/// sociality proxy the feed carries group-level), keyed on the SAME round-half-even value the cards
/// print, so the band tracks the displayed count (byte-stable, not the digit count — G-1 / N-11).
fn sociality_band(l: &LineageRenderView) -> &'static str {
    let pop = crate::fmt_num::round_half_even(l.population).abs();
    if pop < 1.0e2 {
        "solitary"
    } else if pop < 1.0e4 {
        "communal"
    } else {
        "eusocial"
    }
}

/// Manipulator-capability band (V-5 highlight): a templated band over the second trait component (the
/// manipulator axis), falling back to the overall magnitude for a short basis.
fn manipulator_band(l: &LineageRenderView) -> &'static str {
    let axis = if l.traits.len() >= 2 {
        trait_at(l, 1)
    } else {
        trait_magnitude(l)
    };
    tier_label(axis)
}

/// Cognition-topology band (V-5 highlight): a templated band over the third trait component (the
/// cognition axis), qualified by the trophic level (the topology proxy the feed carries group-level),
/// falling back to the overall magnitude for a short basis.
fn cognition_band(l: &LineageRenderView) -> String {
    let axis = if l.traits.len() >= 3 {
        trait_at(l, 2)
    } else {
        trait_magnitude(l)
    };
    format!("trophic-{} / {}", l.trophic, tier_label(axis))
}

/// A coarse trophic-level descriptor (producer vs consumer) for the one-liners and DETAIL (V-5 trophic
/// structure). Level `0` is the autotroph / producer base; higher levels are consumers.
fn trophic_label(trophic: u8) -> &'static str {
    if trophic == 0 {
        "producer"
    } else {
        "consumer"
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::{
        AtmosphereRenderView, CellBiosphereRenderView, GlobalRenderView, PerCellMapRenderView,
        PlanetCardView, RenderStateView,
    };

    /// A minimal valid global block (the values are irrelevant to V-5; only the biosphere / figures are).
    fn global() -> GlobalRenderView {
        GlobalRenderView {
            activity: 0.5,
            catastrophe_open: false,
            tectonic_mode: "mobile".to_string(),
            climate_mode: "temperate".to_string(),
            dynamo_state: "on".to_string(),
            n_civ: 0,
            n_cells: 0,
            atmosphere: AtmosphereRenderView {
                atmospheric_volatile: 0.1,
                free_oxygen: 0.2,
                atmospheric_co2: 0.3,
                mean_pressure: 1.0,
            },
            planet_card: PlanetCardView {
                modeled: true,
                moon_count: 1,
                axial_obliquity_deg: 23.5,
                day_length: 24.0,
                orbital_period: 365.0,
            },
        }
    }

    /// An empty per-cell map block (V-5 reads none of these fields, so empties are fine).
    fn empty_map() -> PerCellMapRenderView {
        PerCellMapRenderView {
            surface_temp: vec![],
            albedo: vec![],
            pressure: vec![],
            sea_level: vec![],
            continental_area: vec![],
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population: vec![],
            carrying_capacity: vec![],
            influence_peak: vec![],
            mortality: vec![],
        }
    }

    fn lineage(slot: u32, trophic: u8, population: f64, biomass: f64) -> LineageRenderView {
        LineageRenderView {
            slot,
            trophic,
            population,
            biomass,
            traits: vec![0.7, 0.4, 0.8],
        }
    }

    /// A populated world: one cell with two filled lineage slots (a producer + a consumer focal) and one
    /// live notable figure.
    fn populated_state() -> RenderStateView {
        RenderStateView {
            global: global(),
            map: empty_map(),
            biosphere: vec![CellBiosphereRenderView {
                slots: vec![lineage(0, 0, 50_000.0, 0.9), lineage(3, 2, 1_200.0, 0.4)],
                focal_lineage: 3,
                producer_biomass: 2.0,
                heterotroph_biomass: 0.5,
            }],
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![FigureView::Live {
                civ: 1,
                content_key: 42,
                promoted_at: 99,
                role: "founder".to_string(),
                prominence: "renowned".to_string(),
            }],
        }
    }

    /// A sterile world: cells exist but no cell carries a filled lineage slot (V-6 / P-4 path).
    fn sterile_state() -> RenderStateView {
        RenderStateView {
            global: global(),
            map: empty_map(),
            biosphere: vec![CellBiosphereRenderView {
                slots: vec![],
                focal_lineage: 0,
                producer_biomass: 0.0,
                heterotroph_biomass: 0.0,
            }],
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        }
    }

    #[test]
    fn populated_world_renders_slot_one_liners_and_detail() {
        let state = populated_state();
        let (list, detail) = render_life_tab(&state, 0);
        // LIST: header + trophic structure + one one-liner per filled slot.
        assert!(list.iter().any(|l| l.contains("LIFE, LINEAGES & ECOLOGY")));
        assert!(list.iter().any(|l| l.contains("trophic: producer")));
        assert!(list.iter().any(|l| l.contains("slot   0")));
        assert!(list.iter().any(|l| l.contains("slot   3")));
        // The focal slot (3) carries the focal marker.
        assert!(list
            .iter()
            .any(|l| l.starts_with('*') && l.contains("slot   3")));
        // DETAIL of the first slot: trait highlights + a trend glyph.
        assert!(detail.iter().any(|l| l.contains("LINEAGE slot 0")));
        assert!(detail.iter().any(|l| l.contains("size/tempo")));
        assert!(detail.iter().any(|l| l.contains("cognition")));
    }

    #[test]
    fn focal_lineage_is_surfaced_in_the_header() {
        let state = populated_state();
        let (list, _) = render_life_tab(&state, 0);
        assert!(list.iter().any(|l| l.contains("focal slot 3")));
    }

    #[test]
    fn detail_trend_reads_neutral_for_a_single_snapshot() {
        // A single committed snapshot is <= W keyframes of history -> the FORMING neutral arrow (S-1).
        let state = populated_state();
        let (_, detail) = render_life_tab(&state, 0);
        assert!(
            detail.iter().any(|l| l.contains('→')),
            "single-snapshot trend reads neutral: {detail:?}"
        );
    }

    #[test]
    fn figure_mode_renders_memorial_card() {
        let state = populated_state();
        let (list, detail) = render_life_tab_mode(&state, 0, LifeListMode::Figures);
        assert!(list.iter().any(|l| l.contains("NOTABLE FIGURES")));
        assert!(list.iter().any(|l| l.contains("founder")));
        // The S-6 memorial-style card for the selected figure.
        assert!(detail.iter().any(|l| l.contains("FIGURE #0")));
        assert!(detail.iter().any(|l| l.contains("of civ 1")));
        assert!(detail.iter().any(|l| l.contains("prominence: renowned")));
    }

    #[test]
    fn figure_mode_with_no_figures_shows_placeholder_but_not_sterile() {
        // A world with biomass but no promoted figures: the FIGURES list shows its own placeholder, and
        // the DETAIL still shows a lineage (NOT the V-6 sterile line).
        let mut state = populated_state();
        state.figures.clear();
        let (list, detail) = render_life_tab_mode(&state, 0, LifeListMode::Figures);
        assert!(list.iter().any(|l| l.contains(NO_FIGURES)));
        assert!(detail.iter().any(|l| l.contains("LINEAGE slot")));
        assert!(!detail.iter().any(|l| l.contains(NO_INHABITANTS)));
    }

    #[test]
    fn sterile_world_renders_v6_placeholder() {
        // V-6 (cf. P-4): no filled lineage slots -> the placeholder in BOTH panes, never blank.
        let (list, detail) = render_life_tab(&sterile_state(), 0);
        assert!(list.iter().any(|l| l.contains(NO_INHABITANTS)));
        assert!(detail.iter().any(|l| l.contains(NO_INHABITANTS)));
        assert!(!list.is_empty() && !detail.is_empty());
    }

    #[test]
    fn selection_clamps_past_the_end() {
        // A stale selection beyond the slot count reads the LAST slot (S-6 lifecycle), never panics.
        let state = populated_state();
        let (_, detail) = render_life_tab(&state, 999);
        // The last filled slot is slot 3 (the consumer / focal).
        assert!(detail.iter().any(|l| l.contains("LINEAGE slot 3")));
    }

    #[test]
    fn render_is_byte_stable() {
        // D-3: identical state + selection -> byte-identical output across renders.
        let state = populated_state();
        let a = render_life_tab(&state, 0);
        let b = render_life_tab(&state, 0);
        assert_eq!(a, b);
    }

    #[test]
    fn trophic_share_band_is_total_and_panic_free() {
        // No division by zero on a barren total (D-4).
        assert_eq!(producer_share_band(0.0, 0.0), "barren");
        assert_eq!(producer_share_band(9.0, 1.0), "producer-dominated");
        assert_eq!(producer_share_band(5.0, 5.0), "balanced");
        assert_eq!(producer_share_band(1.0, 9.0), "consumer-heavy");
    }

    #[test]
    fn parse_record_populated_keyframe_renders_via_the_public_feed() {
        // Construct a synthetic keyframe through the PUBLIC feed reader (a valid header needs all fields
        // + the supported feed_schema_version), then render the V-5 tab from its committed render-state.
        use ages_tellings::feed_read::{parse_record, supported_feed_schema_version, EventView};
        let v = supported_feed_schema_version();
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":1,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{v}}}"#
        );
        let keyframe = r#"{"type":"Keyframe","macro_tick":1,"epoch":"biospheric","render_state":{"global":{"activity":0.5,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":0,"n_cells":1,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":1,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.0],"albedo":[0.1],"pressure":[1.0],"sea_level":[0.0],"continental_area":[0.0],"radiation_dose":[0.0],"mineral_stocks":[0.0],"nutrient":[0.0],"gpp":[0.4],"population":[0.0],"carrying_capacity":[0.4],"influence_peak":[0],"mortality":[0.01]},"biosphere":[{"slots":[{"slot":0,"trophic":0,"population":1000.0,"biomass":0.8,"traits":[0.5,0.6,0.7]}],"focal_lineage":0,"producer_biomass":1.0,"heterotroph_biomass":0.5}],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}"#;
        let record = format!("{header}\n{keyframe}\n");
        let parsed = parse_record(&record).expect("synthetic record parses");
        let EventView::Keyframe { render_state, .. } = parsed
            .events
            .iter()
            .find(|e| matches!(e, EventView::Keyframe { .. }))
            .expect("a keyframe is present")
        else {
            unreachable!("filtered to keyframe")
        };
        let (list, detail) = render_life_tab(render_state, 0);
        assert!(list.iter().any(|l| l.contains("slot   0")));
        assert!(detail.iter().any(|l| l.contains("LINEAGE slot 0")));
    }
}
