//! Map tellings over the equal-area cell grid (M6/P4, Wave 3 — P4-HISTORY-MAPS; §4 — M8-MAP-RENDER).
//!
//! This module owns TWO distinct, deterministic, DISPLAY-ONLY map renderers over the same record (both
//! read the [`crate::feed_read`] view only and author no kernel facts):
//!
//! * [`render_maps`] — the M6/P4 TERRITORY / INFLUENCE map (which civ holds influence per cell +
//!   population intensity), an index-binned projection of [`crate::feed_read::PerCellMapRenderView`];
//! * [`render_world_map`] / [`build_world_map`] — the §4 WORLD map (M-1a equirectangular projection of
//!   each cell's CENTROID; M-1 per-phase terrain alphabets (M-2 temperature-keyed surface phase) + M-3
//!   five-band biome ramp + M-4 world chemistry hue class + M-6 population digit). It
//!   RECONSTRUCTS the equal-area `ages_grid::Grid` from the record HEADER (`n_cells`, `planet_radius`)
//!   and reads `grid.centroid` — the centroid is a PURE function of `n_cells`, so the §4 map needs NO
//!   feed-schema change (D-132). The live pane and the post-run REPORT keyframe map (R-2) BOTH call the
//!   ONE `render_world_map` over the same record ⇒ byte-identical by construction.
//!
//! # The viewport is DISPLAY-ONLY
//!
//! [`render_maps`] takes a [`MapViewport`] (`width` x `height`) that ONLY rasterizes / bins the
//! existing cells for display. The viewport NEVER changes which cells exist or their values —
//! `n_cells` is a run constant carried in the header; the viewport is a presentation knob over the
//! equal-area grid (REQUIREMENTS L2645-2649). Two different viewports of the SAME record show the
//! SAME underlying cell values in a different layout.
//!
//! # What it renders
//!
//! * a TERRITORY map — which civ holds influence in each cell, from the per-cell
//!   `influence_peak` field (`0` = unclaimed), rendered as a deterministic per-civ glyph;
//! * an INFLUENCE / population intensity map — the per-cell `population` field binned to a
//!   deterministic intensity glyph ramp.
//!
//! # Determinism (AC-P4-01)
//!
//! Glyph selection is a PURE fn of the binned value — no clock / RNG / `HashMap`, no float-format
//! nondeterminism — so the SAME (record, viewport) renders BYTE-IDENTICAL text. Cells are visited
//! in stable index order; binning is integer arithmetic over the cell index.
//!
//! # No-panic (NF-7)
//!
//! Lib code never panics / unwraps / expects: a zero-cell record, a zero-size viewport, and a
//! short / mismatched per-cell vector are all handled gracefully.
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use ages_grid::Grid;

use crate::feed_read::{
    AtmosphereRenderView, CellBiosphereRenderView, EventView, PerCellMapRenderView, RecordView,
    RenderStateView,
};

/// A DISPLAY-ONLY viewport: the canvas size the equal-area cell grid is rasterized into.
///
/// `width` / `height` are presentation choices (REQUIREMENTS L2645-2649) — they bin the existing
/// cells into a grid of glyph columns / rows for display and NEVER alter the record (which cells
/// exist, or their values). Two viewports of the same record differ only in layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapViewport {
    /// Glyph columns the grid is rasterized into (clamped to `>= 1` on use).
    pub width: u32,
    /// Glyph rows the grid is rasterized into (clamped to `>= 1` on use).
    pub height: u32,
}

impl Default for MapViewport {
    /// A sensible default canvas (a compact terminal-friendly map).
    fn default() -> Self {
        Self {
            width: 32,
            height: 12,
        }
    }
}

impl MapViewport {
    /// The effective (clamped) column count — always `>= 1` so rasterization never divides by zero.
    fn cols(self) -> u32 {
        self.width.max(1)
    }
    /// The effective (clamped) row count — always `>= 1`.
    fn rows(self) -> u32 {
        self.height.max(1)
    }
}

/// Render the territory + influence maps for a parsed record as a single `String`.
///
/// PURE / DETERMINISTIC (AC-P4-01) and total / no-panic (NF-7). Reads the LAST committed keyframe's
/// per-cell map fields and projects them onto a `viewport`-sized ASCII canvas. The viewport is
/// DISPLAY-ONLY — it never alters the record.
#[must_use]
pub fn render_maps(record: &RecordView, viewport: MapViewport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "= TERRITORY & INFLUENCE MAPS =");
    let _ = writeln!(
        out,
        "viewport {}x{} (display-only) | {} cells (run constant)",
        viewport.cols(),
        viewport.rows(),
        record.header.n_cells
    );
    out.push('\n');

    match last_keyframe_state(record) {
        Some(state) => {
            render_territory_map(&mut out, &state.map, viewport);
            out.push('\n');
            render_intensity_map(&mut out, &state.map, viewport);
        }
        None => {
            let _ = writeln!(out, "[no committed keyframe — no map to project]");
        }
    }
    out
}

/// The LAST committed keyframe's render-state, if any (file order preserved by the reader).
fn last_keyframe_state(record: &RecordView) -> Option<&RenderStateView> {
    record.events.iter().rev().find_map(|e| match e {
        EventView::Keyframe { render_state, .. } => Some(render_state),
        _ => None,
    })
}

/// The TERRITORY map — which civ holds influence in each cell (from `influence_peak`; `0` =
/// unclaimed). The per-cell `u8` peak is rasterized into the viewport and rendered as a
/// deterministic per-civ glyph.
fn render_territory_map(out: &mut String, map: &PerCellMapRenderView, viewport: MapViewport) {
    let _ = writeln!(out, "-- TERRITORY (civ influence peak per cell) --");
    let n = map.influence_peak.len();
    if n == 0 {
        let _ = writeln!(out, "(no cells)");
        return;
    }
    rasterize(out, n, viewport, |cell| {
        let peak = map.influence_peak.get(cell).copied().unwrap_or(0);
        if peak == 0 && nomad_present(map, cell) {
            NOMAD_GLYPH
        } else {
            territory_glyph(peak)
        }
    });
    let _ = writeln!(
        out,
        "legend: '.' unclaimed | '{NOMAD_GLYPH}' nomads | a-z / + = civ influence peak"
    );
}

/// The INFLUENCE / population intensity map — per-cell `population` binned to an intensity ramp.
fn render_intensity_map(out: &mut String, map: &PerCellMapRenderView, viewport: MapViewport) {
    let _ = writeln!(out, "-- POPULATION INTENSITY (per cell) --");
    let n = map.population.len();
    if n == 0 {
        let _ = writeln!(out, "(no cells)");
        return;
    }
    // Deterministic max over the population field (a pure fold, no NaN drift: NaN ignored).
    let max_pop = map
        .population
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .fold(0.0_f64, f64::max);
    rasterize(out, n, viewport, |cell| {
        let pop = map.population.get(cell).copied().unwrap_or(0.0);
        intensity_glyph(pop, max_pop)
    });
    let _ = writeln!(out, "legend: ' .:-=+*#%@' increasing population intensity");
}

/// Rasterize `n_cells` cells onto a `viewport`-sized canvas, calling `glyph(cell_index)` for the
/// representative cell of each canvas position. PURE: the cell chosen for a canvas `(row, col)` is a
/// deterministic integer function of the position and `n_cells` — the viewport bins the EXISTING
/// cells (display-only) and never changes which cells exist or their values.
///
/// Each canvas position maps to a cell by an even split of the cell index range over the
/// `rows * cols` positions (`cell = pos * n_cells / total_positions`). Refining the viewport
/// re-bins the SAME cells; it never invents or drops a cell.
fn rasterize<F>(out: &mut String, n_cells: usize, viewport: MapViewport, glyph: F)
where
    F: Fn(usize) -> char,
{
    let cols = viewport.cols() as usize;
    let rows = viewport.rows() as usize;
    let total = rows.saturating_mul(cols).max(1);
    for r in 0..rows {
        let mut line = String::with_capacity(cols);
        for c in 0..cols {
            let pos = r.saturating_mul(cols).saturating_add(c);
            // Even split of the cell index range over the canvas positions (integer arithmetic).
            let cell = pos.saturating_mul(n_cells) / total;
            // Clamp to the last cell (the top-right position can land exactly at n_cells).
            let cell = cell.min(n_cells.saturating_sub(1));
            line.push(glyph(cell));
        }
        let _ = writeln!(out, "{line}");
    }
}

/// The per-civ territory glyph for an `influence_peak` value. PURE / deterministic / total: `0`
/// (unclaimed) renders `.`; `1..=26` render `a..z`; anything higher renders `+` (a stable
/// overflow glyph). Never panics.
fn territory_glyph(peak: u8) -> char {
    match peak {
        0 => '.',
        // 1..=26 → 'a'..='z' (deterministic per-civ glyph).
        p @ 1..=26 => {
            // p is in 1..=26, so (b'a' + p - 1) is in b'a'..=b'z' — in range, no overflow.
            let byte = b'a' + (p - 1);
            byte as char
        }
        _ => '+',
    }
}

/// The intensity glyph for a population value against the field max. PURE / deterministic / total:
/// bins `value / max` into a fixed ramp; a non-finite or non-positive max collapses to the empty
/// glyph. The ramp is a fixed `&[char]` indexed by an integer bin — no float-format nondeterminism.
fn intensity_glyph(value: f64, max: f64) -> char {
    const RAMP: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
    if !value.is_finite() || value <= 0.0 || !max.is_finite() || max <= 0.0 {
        return RAMP[0];
    }
    // Fraction in [0, 1]; bin into [0, RAMP.len()-1]. Scale to a fixed integer grid (no float→int
    // glyph ambiguity), round-to-nearest, then index by integer arithmetic.
    let frac = (value / max).clamp(0.0, 1.0);
    let last = RAMP.len() - 1;
    // The number of distinct bin steps is `last`; `frac * last` rounded to nearest is the bin. The
    // single float→usize cast goes through the clamped helper so it is always in `0..=last`.
    let bin = f64_to_bin(frac * f64_from_usize(last) + 0.5, last);
    RAMP[bin]
}

/// `last as f64` for a small ramp length (`last <= 9`) — exact, well below 2^53. The scoped allow is
/// the sanctioned narrow exception for this provably-lossless small-int widening (LEARNINGS §D).
#[allow(clippy::cast_precision_loss)]
fn f64_from_usize(v: usize) -> f64 {
    v as f64
}

/// Convert a non-negative, finite `f64` to a bin index clamped into `0..=last`. The single `as`
/// cast is in range by the preceding clamp (LEARNINGS §D `f64_to_u32` pattern) — total / no-panic.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn f64_to_bin(x: f64, last: usize) -> usize {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    let top = f64_from_usize(last);
    if x >= top {
        return last;
    }
    // In `[0, last)` and finite: the truncating cast is exact-or-floored and in range.
    (x as usize).min(last)
}

// =====================================================================================================
// §4 WORLD MAP (M-1a) — the terrain / biome / population-digit map (D-132).
//
// This is the §4 WORLD map (terrain alphabet + five-band biome ramp + per-cell population digit), as
// DISTINCT from `render_maps` above (the M6/P4 territory / influence map, still the territory view). It
// reconstructs the equal-area `Grid` from the record HEADER (`n_cells`, `planet_radius`) and projects
// each cell's CENTROID by the M-1a equirectangular rule — so it needs NO feed-schema change (the
// centroid is a PURE function of `n_cells`). The live pane (M8-MAP-PANE) and the post-run REPORT
// keyframe map (R-2) BOTH call THIS one renderer over the same record ⇒ byte-identical by construction.
// =====================================================================================================

/// The all-unknown placeholder fill for an EMPTY / header-only record (M-9 / D-4(e)): a single
/// `·` (U+00B7 MIDDLE DOT, display-width-1), pinned so a re-rendered empty frame is byte-stable. This
/// is the "empty RECORD" fill — DISTINCT from the unmapped-canvas-cell fill (a SPACE) for a populated
/// record whose projection leaves a glyph cell with no source cell (M-1a / M-9).
pub const EMPTY_RECORD_FILL: char = '·';

/// The unmapped-canvas-cell fill (M-9): a SPACE for a glyph cell onto which NO sim cell projects (the
/// canvas background), DISTINCT from [`EMPTY_RECORD_FILL`] (the all-`·` fill of an empty record).
pub const UNMAPPED_FILL: char = ' ';

/// The M-7 nomad glyph on the territory map: a light (gray) shade over an unclaimed cell where
/// nomads stand. Width-1.
pub const NOMAD_GLYPH: char = '░';

/// Nomad standing below this is "no nomads here" (the Life engine's `PRESENCE_EPSILON`).
const NOMAD_PRESENCE: f64 = 1.0e-3;

/// `true` iff nomads stand on `cell` (feed v12 per-cell `nomads`; an absent entry reads none).
#[must_use]
pub fn nomad_present(map: &PerCellMapRenderView, cell: usize) -> bool {
    map.nomads.get(cell).is_some_and(|&n| n > NOMAD_PRESENCE)
}

/// The FIXED versioned biome-band thresholds (N-11(g) / M-3) on the per-cell producer-biomass index as
/// the feed carries it: ABSOLUTE, never per-frame normalized (per-frame min/max would make a cell's
/// band depend on the rest of the visible map and break byte-stability). `t1 < t2 < t3 < t4`; the band
/// is the count of thresholds the value is `>=` (`0` dead … `4` lush). "dead" is the index being
/// exactly `0` (no producers, M-3). A render constant — bumping it is a versioned change both narrators
/// share, and it MUST match the `crates/tui` pane's `BIOME_THRESHOLDS` so the two agree per cell.
pub const BIOME_THRESHOLDS: [f64; 4] = [1.0e-3, 0.25, 0.5, 0.75];

/// The contract's fixed decimal places a value is rounded to BEFORE a band / floor comparison
/// (N-11(g)). Rounding before the comparison keeps live and replay on the same side of a threshold.
const CONTRACT_DECIMALS: i32 = 4;

/// Round `x` to the nearest integer using ROUND-HALF-TO-EVEN (banker's rounding, N-11(c)) — NOT
/// `f64::round`'s ties-away. Total / no-panic: a non-finite input yields `0.0`. Mirrors the canonical
/// `round_half_even` used elsewhere (the `tui` `fmt_num` / `grid` discipline) so the M-1a projected
/// `(row, col)` is byte-stable across impls.
#[must_use]
fn round_half_even(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let floor = x.floor();
    let diff = x - floor;
    if diff < 0.5 {
        floor
    } else if diff > 0.5 {
        floor + 1.0
    } else {
        // Exact .5 tie → the EVEN neighbour. `floor` is integral; `rem_euclid(2.0)` is 0.0 (even) or
        // 1.0 (odd), avoiding an `as i64` cast that could overflow for a huge magnitude.
        if floor.rem_euclid(2.0) == 0.0 {
            floor
        } else {
            floor + 1.0
        }
    }
}

/// Round `v` to [`CONTRACT_DECIMALS`] decimal places with ROUND-HALF-TO-EVEN (N-11(c)), so the
/// quantized value is byte-stable and live/replay land on the same side of a threshold. Total /
/// no-panic: a non-finite input is returned unchanged (callers guard non-finite separately).
#[must_use]
fn round_contract(v: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    // 10^CONTRACT_DECIMALS as an exact small power of ten (well within f64 precision).
    let scale = 10f64.powi(CONTRACT_DECIMALS);
    round_half_even(v * scale) / scale
}

/// The five-band biome ramp (M-3 / N-11(g)) for a per-cell producer-biomass index, by FIXED absolute
/// thresholds ([`BIOME_THRESHOLDS`]). Returns `0..=4`: `0` dead (index exactly `0`, or non-finite /
/// negative collapsed to dead), rising to `4` lush. PURE / deterministic / total: the value is rounded
/// to the contract decimals before each comparison; no per-frame normalization.
#[must_use]
pub fn biome_band(producer_biomass: f64) -> u8 {
    if !producer_biomass.is_finite() || producer_biomass <= 0.0 {
        return 0; // dead: no producers (M-3).
    }
    let q = round_contract(producer_biomass);
    let mut band: u8 = 0;
    for t in BIOME_THRESHOLDS {
        if q >= t {
            band += 1;
        }
    }
    band
}

/// The per-cell population DIGIT for the M-6 default fill by the N-11(g) FLOOR rule. `population` is the
/// cell's standing population and `carrying_capacity` is the cell's OWN capacity (both from the feed).
///
/// Returns `None` (BLANK — terrain only, no digit) when `population` is exactly `0` (uninhabited, or a
/// non-finite / negative value collapsed to uninhabited); otherwise `Some(d)` with
/// `d = clamp(1, 9, floor(f * 9) + 1)`, `f = population / capacity` rounded to the contract decimals
/// before the FLOOR — biased so any nonzero-but-tiny population reads `1` (never `0`, which means
/// uninhabited) and a cell at or above its own capacity reads `9`. PURE / deterministic / total: a
/// non-positive / non-finite capacity collapses a nonzero population to the floor digit `1`.
#[must_use]
pub fn population_digit(population: f64, carrying_capacity: f64) -> Option<u8> {
    if !population.is_finite() || population <= 0.0 {
        return None; // uninhabited (M-6).
    }
    if !carrying_capacity.is_finite() || carrying_capacity <= 0.0 {
        return Some(1); // present but unscalable → the minimum digit.
    }
    let f = round_contract(population / carrying_capacity);
    let scaled = (f.clamp(0.0, 1.0) * 9.0).floor();
    let digit = digit_from_f64(scaled).saturating_add(1).clamp(1, 9);
    Some(digit)
}

/// Convert a small non-negative finite `f64` in `[0, 9]` to a `u8` bin — total / no-panic. The single
/// `as` cast is in range by the preceding clamp/floor (the `f64_to_u32` pattern, LEARNINGS §D).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn digit_from_f64(x: f64) -> u8 {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    if x >= 9.0 {
        return 9;
    }
    // In [0, 9) and finite: the truncating cast is exact-or-floored and in range.
    (x as u8).min(9)
}

/// The water FREEZE point (K) at ~1 atm — below this a solid-surface world reads as a [`SurfacePhase::Frozen`]
/// ice world (M-2). A FIXED render constant (not a per-frame normalization) so live and replay agree per
/// cell; bumping it is a versioned change both narrators share.
pub const FREEZE_POINT_K: f64 = 273.15;

/// The water BOIL point (K) at ~1 atm — at/above this a solid-surface world has boiled dry and reads as a
/// [`SurfacePhase::Scorched`] baked world (M-2): flooded basins render as dry land, not sea. A FIXED render
/// constant (see [`FREEZE_POINT_K`]).
pub const BOIL_POINT_K: f64 = 373.15;

/// The MOLTEN threshold (K) — at/above this the surface is a silicate melt and reads as a
/// [`SurfacePhase::Lava`] world (M-2 / M-1 Lava alphabet). A coarse FIXED render constant well above the
/// water boil point (rock/silicate solidus order). Bumping it is a versioned change both narrators share.
pub const LAVA_POINT_K: f64 = 1_200.0;

/// The coarse SURFACE PHASE the M-1 terrain alphabet is selected by (REQUIREMENTS §4 M-1 / M-2). Derived
/// deterministically from the committed keyframe's per-cell map fields: a gas world has no solid surface;
/// otherwise the phase is keyed on the world's MEAN surface temperature vs the FIXED freeze / boil / molten
/// render constants ([`FREEZE_POINT_K`] / [`BOIL_POINT_K`] / [`LAVA_POINT_K`]) — M-2: a frozen world reads
/// ice, a boiled-dry world reads baked/scorched, a molten world reads lava (not just land/sea presence).
/// This is a renderer-side coarse view, not a kernel enumeral (G-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SurfacePhase {
    /// A gas-only / no-solid-surface world — renders as cloud bands `≡` (M-8), never vegetated land.
    GasWorld,
    /// A FROZEN solid world (mean temp `< FREEZE_POINT_K`): the ice alphabet (M-1, `+` ice sheet + the
    /// land glyphs). Seas read as ice rather than open water.
    Frozen,
    /// An Earth-like solid surface with liquid seas (`FREEZE_POINT_K..BOIL_POINT_K`): the
    /// `~ ≈ ░ ▒ · △ ▲` alphabet (M-1).
    Earthlike,
    /// A SCORCHED / boiled-dry solid world (`BOIL_POINT_K..LAVA_POINT_K`): flooded basins render as dry
    /// baked land (`· / ▒`), not sea (M-1 Scorched, M-2).
    Scorched,
    /// A LAVA / molten silicate world (`>= LAVA_POINT_K`): the magma-crust alphabet (`* △ ▲ ·`, M-1 Lava).
    Lava,
}

/// The world's MEAN surface temperature (K) across the per-cell field — a deterministic finite-only fold
/// (NaN / non-finite entries ignored). Returns `None` when the field is empty or carries no finite entry,
/// so the caller keeps the phase keyed on land/sea presence rather than an undefined temperature. PURE /
/// total / no-panic.
fn mean_surface_temp(surface_temp: &[f64]) -> Option<f64> {
    let mut sum = 0.0_f64;
    let mut count: u32 = 0;
    for &t in surface_temp {
        if t.is_finite() {
            sum += t;
            count = count.saturating_add(1);
        }
    }
    if count == 0 {
        return None;
    }
    Some(sum / f64::from(count))
}

/// Derive the coarse [`SurfacePhase`] from a keyframe's per-cell map fields (M-1 / M-2). PURE /
/// deterministic / total:
///
/// * a world whose cells carry NO continental area AND no sea level across the whole field reads as a GAS
///   world (no solid surface to map, M-8) — regardless of temperature;
/// * otherwise the SOLID-surface phase is keyed on the world's MEAN surface temperature (M-2) vs the FIXED
///   render constants: `< FREEZE_POINT_K` → [`SurfacePhase::Frozen`], `>= LAVA_POINT_K` →
///   [`SurfacePhase::Lava`], `>= BOIL_POINT_K` → [`SurfacePhase::Scorched`], else
///   [`SurfacePhase::Earthlike`]. An empty / all-non-finite temperature field falls back to Earth-like (the
///   freeze/boil band) so a degenerate record still maps a solid surface.
fn surface_phase(map: &PerCellMapRenderView) -> SurfacePhase {
    // A solid surface shows positive continental area OR a defined sea level somewhere. If NEITHER is
    // ever positive across the whole field, there is no solid surface to map → a gas world (M-8).
    let any_land = map
        .continental_area
        .iter()
        .copied()
        .any(|a| a.is_finite() && a > 0.0);
    let any_sea = map
        .sea_level
        .iter()
        .copied()
        .any(|s| s.is_finite() && s > 0.0);
    if !any_land && !any_sea {
        return SurfacePhase::GasWorld;
    }
    // Solid surface: key the phase on the world's MEAN temperature vs the fixed freeze/boil/molten points
    // (M-2). A degenerate (empty / all-non-finite) field reads Earth-like (the temperate band).
    match mean_surface_temp(&map.surface_temp) {
        Some(t) if t < FREEZE_POINT_K => SurfacePhase::Frozen,
        Some(t) if t >= LAVA_POINT_K => SurfacePhase::Lava,
        Some(t) if t >= BOIL_POINT_K => SurfacePhase::Scorched,
        _ => SurfacePhase::Earthlike,
    }
}

/// A coarse 0..=3 ELEVATION rank from a cell's continental-area magnitude (a stable, cheap proxy):
/// `0` coast/low (`< 0.25`), `1` plain (`< 0.5`), `2` hill (`< 0.75`), `3` peak. A non-finite area reads
/// `0`. PURE / total — shared by every solid-surface phase's land alphabet so the elevation read is
/// identical across phases (only the glyph SET differs).
fn elevation_rank(continental_area: f64) -> u8 {
    let a = if continental_area.is_finite() {
        continental_area
    } else {
        0.0
    };
    if a < 0.25 {
        0
    } else if a < 0.5 {
        1
    } else if a < 0.75 {
        2
    } else {
        3
    }
}

/// The WORLD-level vegetation CHEMISTRY class (M-4) the biome HUE is keyed to. The atmosphere on the feed
/// is GLOBAL (not per-cell), so this is a single world classification applied to every vegetated cell — the
/// pane's color layer (color.rs) keys the M-4 hue off the [`WorldMapCell::vegetation_chem`] it is surfaced
/// on (the glyph alphabet is width-1 and carries no color; hue is the pane's separate channel). PURE /
/// deterministic; not a kernel enumeral (G-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VegetationChem {
    /// Earth-oxidizing aqueous chemistry (biogenic free oxygen present) → chlorophyll GREEN (M-4).
    Aqueous,
    /// Ammonia-rich reducing chemistry (volatile-dominated, little free O2 / CO2) → AmmoniacAL TEAL (M-4).
    Ammoniacal,
    /// Hydrocarbon / methane chemistry (volatile-dominated, oxygen-poor, low CO2) → VIOLET (M-4).
    Hydrocarbon,
    /// Silicate / high-CO2 chemistry (CO2-dominated, oxygen-poor) → silicate EMBER (M-4).
    Silicate,
}

/// The FIXED M-4 chemistry thresholds (render constants) the world's [`VegetationChem`] is classified by,
/// over the GLOBAL atmosphere composition. ABSOLUTE (never per-frame normalized) so live and replay agree.
/// `O2_PRESENT`: any biogenic free oxygen above this reads Earth-oxidizing aqueous. `CO2_DOMINANT`: CO2
/// above this (with little O2) reads silicate/high-CO2. `VOLATILE_AMMONIA`: the volatile share above which a
/// reducing (O2/CO2-poor) atmosphere reads ammoniacal vs hydrocarbon. Bumping any is a versioned change.
pub const M4_O2_PRESENT: f64 = 1.0e-3;
/// See [`M4_O2_PRESENT`] — the CO2-dominant threshold for the silicate / high-CO2 class.
pub const M4_CO2_DOMINANT: f64 = 0.25;
/// See [`M4_O2_PRESENT`] — the volatile-share threshold separating ammoniacal from hydrocarbon chemistry.
pub const M4_VOLATILE_AMMONIA: f64 = 0.5;

/// Classify the WORLD's vegetation [`VegetationChem`] (M-4) from the GLOBAL atmosphere composition. PURE /
/// deterministic / total over the FIXED [`M4_O2_PRESENT`] / [`M4_CO2_DOMINANT`] / [`M4_VOLATILE_AMMONIA`]
/// thresholds (a non-finite reading reads as 0 / absent):
///
/// 1. biogenic free oxygen present (`> M4_O2_PRESENT`) → [`VegetationChem::Aqueous`] (Earth chlorophyll);
/// 2. else CO2-dominant (`> M4_CO2_DOMINANT`) → [`VegetationChem::Silicate`] (high-CO2 ember);
/// 3. else volatile-rich (`> M4_VOLATILE_AMMONIA`) → [`VegetationChem::Ammoniacal`] (ammonia teal);
/// 4. else → [`VegetationChem::Hydrocarbon`] (methane violet — the default reducing case).
fn vegetation_chem(atmosphere: &AtmosphereRenderView) -> VegetationChem {
    let o2 = finite_or_zero(atmosphere.free_oxygen);
    let co2 = finite_or_zero(atmosphere.atmospheric_co2);
    let volatile = finite_or_zero(atmosphere.atmospheric_volatile);
    if o2 > M4_O2_PRESENT {
        VegetationChem::Aqueous
    } else if co2 > M4_CO2_DOMINANT {
        VegetationChem::Silicate
    } else if volatile > M4_VOLATILE_AMMONIA {
        VegetationChem::Ammoniacal
    } else {
        VegetationChem::Hydrocarbon
    }
}

/// `v` if finite, else `0.0` — a total guard for the M-4 atmosphere reads. PURE / no-panic.
fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The TERRAIN base glyph (M-1 per-phase alphabet) for one cell, before any biome/digit overlay. PURE /
/// total. Each phase has its OWN width-1 alphabet (G-5a), selected by [`surface_phase`] (M-2):
///
/// * GAS world → the cloud-band glyph `≡` (M-8), regardless of the cell fields.
/// * EARTH-LIKE (temperate) → sea vs land: `~` shallow sea, `≈` deep sea; land by elevation
///   `░` coast, `·` plain, `△` hill, `▲` peak (M-1).
/// * FROZEN (ice world) → seas freeze: `+` ice sheet for any sea/low cell; land by elevation
///   `+` ice sheet, `·` plain, `△` hill, `▲` peak (M-1 Ice: `+` ice sheet plus the land glyphs).
/// * SCORCHED (boiled dry) → flooded basins render as DRY baked land, NOT sea (M-1 Scorched): `▒` baked
///   basin for a sea/low cell; land by elevation `▒` dune, `·` plain, `△` hill, `▲` peak.
/// * LAVA (molten silicate) → `*` magma crust for a sea/low (melt-filled) cell; land by elevation
///   `*` magma crust, `·` plain, `△` outcrop, `▲` peak (M-1 Lava: `* △ ▲ ·`).
///
/// Every returned glyph is vetted display-width-1 (G-5a). This is the BASE layer; the biome ramp tints
/// it and the population digit may replace it (M-3 / M-6) in the compositing step.
fn terrain_glyph(phase: SurfacePhase, sea_level: f64, continental_area: f64) -> char {
    let land = continental_area.is_finite() && continental_area > 0.0;
    let rank = elevation_rank(continental_area);
    match phase {
        SurfacePhase::GasWorld => '≡',
        SurfacePhase::Earthlike => {
            if land {
                // Land: coarse elevation by continental-area magnitude (M-1 Earth-like alphabet).
                match rank {
                    0 => '░', // coast / low
                    1 => '·', // plain
                    2 => '△', // hill
                    _ => '▲', // peak
                }
            } else {
                // No land here → sea (deep vs shallow by the cell's sea level).
                let deep = sea_level.is_finite() && sea_level > 0.5;
                if deep {
                    '≈'
                } else {
                    '~'
                }
            }
        }
        SurfacePhase::Frozen => {
            // Frozen world (M-1 Ice): seas freeze to ice sheet; land keeps the upland glyphs (a low cell
            // is ice sheet too). `+` is the ice-sheet glyph (width-1).
            if land {
                match rank {
                    0 => '+', // ice sheet over low land
                    1 => '·', // ice plain
                    2 => '△', // ice hill
                    _ => '▲', // ice peak
                }
            } else {
                '+' // frozen sea → ice sheet
            }
        }
        SurfacePhase::Scorched => {
            // Scorched / boiled-dry world (M-1 Scorched): flooded basins render as DRY baked land (`▒`),
            // never sea. Land keeps the upland glyphs; a low cell is a baked dune basin.
            if land {
                match rank {
                    0 => '▒', // baked dune / low
                    1 => '·', // baked plain
                    2 => '△', // baked hill
                    _ => '▲', // baked peak
                }
            } else {
                '▒' // a (former) sea basin, baked dry
            }
        }
        SurfacePhase::Lava => {
            // Lava / molten world (M-1 Lava `* △ ▲ ·`): a low / melt-filled cell is magma crust; land keeps
            // the upland glyphs (outcrop / peak).
            if land {
                match rank {
                    0 => '*', // magma crust over low land
                    1 => '·', // cooled plain
                    2 => '△', // outcrop
                    _ => '▲', // peak
                }
            } else {
                '*' // melt-filled basin → magma crust
            }
        }
    }
}

/// A single CANVAS cell's resolved content for the §4 world map — the BASE layer (terrain + biome +
/// population digit), BEFORE any civ-territory overlay. The overlay (M-5a boundaries / M-6 digit
/// recolor / M-7 nomad gray) is composited by the PANE, which reads `owner_cell` to look up
/// `grid.neighbors()` for TRUE territory boundaries. PURE data — no color (the pane owns color).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldMapCell {
    /// The representative SIM cell index this canvas cell renders (the chosen owner on a many-to-one
    /// bin), or `None` for an UNMAPPED canvas cell (no sim cell projected here — M-9). The pane uses
    /// this to read `grid.neighbors(owner_cell)` for the M-5a territory boundary overlay.
    pub owner_cell: Option<u32>,
    /// The base glyph painted at this canvas cell: the M-1 per-phase terrain glyph (the M-2 surface phase's
    /// alphabet, tinted by the M-3 biome band and the M-4 chemistry hue) OR the M-6 population digit
    /// `1..=9` when the cell is inhabited, OR the M-9 fill when unmapped. Always display-width-1 (G-5a).
    pub glyph: char,
    /// The M-3 biome band `0..=4` (dead … lush) for `owner_cell`, or `0` when unmapped. The pane keys
    /// the biome BRIGHTNESS/band off this; it is part of the N-11(g) number contract so both narrators agree.
    pub biome: u8,
    /// The WORLD's M-4 vegetation CHEMISTRY class (chlorophyll green / ammoniacal teal / hydrocarbon
    /// violet / silicate ember) the pane's color layer (color.rs) keys the biome HUE off. The atmosphere is
    /// GLOBAL on the feed, so this is the SAME world-level class on every cell of a given record (it carries
    /// the chemistry CLASS only — color.rs owns the actual hue, since the width-1 glyph carries no color).
    pub vegetation_chem: VegetationChem,
    /// The M-6 population digit `1..=9` when the cell is inhabited, else `None` (terrain shows). The
    /// pane recolors this digit in the civ color over claimed cells (M-6).
    pub digit: Option<u8>,
    /// Nomads stand on `owner_cell` (feed v12). The pane paints such cells dim gray (M-7).
    pub nomad: bool,
}

/// The fully-projected §4 world map: a `height` x `width` grid of [`WorldMapCell`] in row-major order
/// (row 0 = north, M-1a), PLUS the canvas dimensions. The PANE composites the M-5a/M-6/M-7 civ overlay
/// on top of this base by reading each cell's `owner_cell` and `grid.neighbors()`; the report keyframe
/// map (R-2) renders the SAME base, so the two are byte-identical by construction.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldMapGrid {
    /// Canvas width in glyph columns (`>= 1`).
    pub width: u32,
    /// Canvas height in glyph rows (`>= 1`).
    pub height: u32,
    /// The canvas cells in row-major order (`len == width * height`); row 0 is the NORTH edge (M-1a:
    /// `row = (90 - lat)/180 * (H-1)`, so a north-pole cell at `lat = 90` lands on row 0).
    pub cells: Vec<WorldMapCell>,
}

impl WorldMapGrid {
    /// The canvas cell at `(row, col)` (row 0 = north), or `None` out of range. Total / no-panic.
    #[must_use]
    pub fn at(&self, row: u32, col: u32) -> Option<&WorldMapCell> {
        if row >= self.height || col >= self.width {
            return None;
        }
        let idx = (row as usize)
            .checked_mul(self.width as usize)
            .and_then(|r| r.checked_add(col as usize))?;
        self.cells.get(idx)
    }

    /// Render the resolved grid to a `String` (one line per row, `\n`-terminated rows in row-major
    /// order). This is the BASE map the report keyframe map (R-2) prints and the live pane composites
    /// the civ overlay over — byte-stable for a fixed canvas (M-1a). Every glyph is width-1 (G-5a).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::with_capacity((self.width as usize + 1) * self.height as usize);
        for row in 0..self.height {
            for col in 0..self.width {
                let glyph = self.at(row, col).map_or(UNMAPPED_FILL, |c| c.glyph);
                out.push(glyph);
            }
            out.push('\n');
        }
        out
    }
}

/// Build the §4 WORLD-MAP base grid (M-1a terrain + M-3 biome + M-6 digit) for `record` at `viewport`.
///
/// RECONSTRUCTS `Grid::new(header.n_cells, header.planet_radius)` (the equal-area tessellation is a pure
/// function of those two header fields — NO feed-schema change), then for each sim cell reads
/// `grid.centroid(cell)` → projects to `(col, row)` by the M-1a rule
/// (`col = round_half_even((long + 180)/360 * (W-1))`, `row = round_half_even((90 - lat)/180 * (H-1))`,
/// round-half-to-even, N-11) and paints the M-1 per-phase terrain glyph (the M-2 temperature-keyed surface
/// phase's own alphabet) tinted by the M-3 biome band + M-4 world chemistry class, with the M-6 population
/// digit replacing terrain on inhabited cells.
///
/// MANY-CELLS-PER-GLYPH: when several sim cells project to the same canvas cell, the representative is
/// the cell with the HIGHEST producer-biomass, ties broken by the LOWEST cell index — a deterministic
/// choice (no `HashMap` iteration; cells visited in fixed ascending index order). An UNMAPPED canvas
/// cell (no sim cell projected there) takes the SPACE fill (M-9); an EMPTY / header-only record takes
/// the all-`·` fill ([`EMPTY_RECORD_FILL`], M-9 / D-4(e)). The M-2 surface phase (Earth-like / Frozen /
/// Scorched / Lava / gas) selects the M-1 terrain alphabet; gas worlds paint cloud bands `≡` (M-8).
///
/// PURE / DETERMINISTIC (same `(record, viewport)` ⇒ same grid) and total / no-panic (D-4): a zero-cell
/// record, a zero-size viewport, and short / mismatched per-cell vectors are all handled gracefully.
#[must_use]
pub fn build_world_map(record: &RecordView, viewport: MapViewport) -> WorldMapGrid {
    let w = viewport.cols();
    let h = viewport.rows();
    let total = (w as usize).saturating_mul(h as usize).max(1);

    // An EMPTY / header-only record (no committed keyframe) → the all-`·` placeholder grid (M-9).
    let Some(state) = last_keyframe_state(record) else {
        return filled_grid(w, h, EMPTY_RECORD_FILL);
    };

    // Reconstruct the equal-area grid from the HEADER (pure fn of n_cells + planet_radius — no feed
    // change). `Grid::new` clamps a degenerate n_cells/radius internally (never panics).
    let grid = Grid::new(record.header.n_cells as usize, record.header.planet_radius);
    let n_cells = grid.n_cells();
    if n_cells == 0 {
        return filled_grid(w, h, EMPTY_RECORD_FILL);
    }

    let phase = surface_phase(&state.map);
    // The WORLD-level M-4 vegetation chemistry, classified ONCE from the GLOBAL atmosphere (the feed's
    // atmosphere is global, not per-cell) and surfaced on every cell for the pane's hue layer.
    let chem = vegetation_chem(&state.global.atmosphere);

    // The per-canvas-cell accumulator: the chosen representative sim cell + its biomass (for the
    // highest-biomass / lowest-index tiebreak). `None` ⇒ no sim cell has projected here yet (M-9).
    let mut owner: Vec<Option<(u32, f64)>> = vec![None; total];

    // Project every sim cell in ASCENDING index order (deterministic; the tiebreak relies on it).
    let last_col = f64::from(w.saturating_sub(1));
    let last_row = f64::from(h.saturating_sub(1));
    for cell in 0..n_cells {
        // `cell < n_cells <= u32::MAX` (Grid clamps to MAX_CELLS); the cast is in range.
        let cell_u32 = u32::try_from(cell).unwrap_or(u32::MAX);
        let (lat, long) = grid.centroid(cell_u32);
        // M-1a equirectangular projection with round-half-to-even (N-11).
        let col_f = round_half_even((long + 180.0) / 360.0 * last_col);
        let row_f = round_half_even((90.0 - lat) / 180.0 * last_row);
        let col = clamp_axis(col_f, w);
        let row = clamp_axis(row_f, h);
        let pos = (row as usize)
            .saturating_mul(w as usize)
            .saturating_add(col as usize);
        let Some(slot) = owner.get_mut(pos) else {
            continue; // pos is always < total by construction; defensive.
        };
        let biomass = cell_producer_biomass(&state.biosphere, cell);
        // Representative = highest producer-biomass; ties → lowest cell index. Since cells are visited
        // in ascending index order, a STRICTLY-greater biomass replaces; equal biomass keeps the
        // earlier (lower-index) cell already stored.
        match slot {
            Some((_, best)) if biomass <= *best => {}
            _ => *slot = Some((cell_u32, biomass)),
        }
    }

    // Resolve each canvas cell to its base content (M-1 terrain + M-3 biome + M-4 chem + M-6 digit), or
    // the unmapped fill.
    let mut cells = Vec::with_capacity(total);
    for slot in &owner {
        cells.push(match slot {
            Some((cell_u32, _)) => {
                resolve_cell(*cell_u32, phase, chem, &state.map, &state.biosphere)
            }
            None => WorldMapCell {
                owner_cell: None,
                glyph: UNMAPPED_FILL,
                biome: 0,
                vegetation_chem: chem,
                digit: None,
                nomad: false,
            },
        });
    }

    WorldMapGrid {
        width: w,
        height: h,
        cells,
    }
}

/// Render the §4 WORLD MAP for `record` at `viewport` as a single `String` — the ONE renderer the live
/// pane (M8-MAP-PANE) and the post-run REPORT keyframe map (R-2) BOTH call, so they are byte-identical
/// by construction (M-1a). It is the terrain / biome / population-digit BASE map (the pane composites
/// the M-5a/M-6/M-7 civ overlay on top via [`build_world_map`] + `grid.neighbors()`).
///
/// PURE / DETERMINISTIC (same `(record, viewport)` ⇒ same bytes) and total / no-panic (D-4).
#[must_use]
pub fn render_world_map(record: &RecordView, viewport: MapViewport) -> String {
    build_world_map(record, viewport).to_text()
}

/// A `w` x `h` grid uniformly filled with `fill` (the M-9 placeholder paths). PURE / total. The empty /
/// header-only record carries NO atmosphere, so the M-4 chemistry on the placeholder cells defaults to
/// [`VegetationChem::Aqueous`] (the placeholder fill is colorless anyway — no vegetated cell renders here).
fn filled_grid(w: u32, h: u32, fill: char) -> WorldMapGrid {
    let total = (w as usize).saturating_mul(h as usize);
    let cell = WorldMapCell {
        owner_cell: None,
        glyph: fill,
        biome: 0,
        vegetation_chem: VegetationChem::Aqueous,
        digit: None,
        nomad: false,
    };
    WorldMapGrid {
        width: w,
        height: h,
        cells: vec![cell; total],
    }
}

/// Clamp a round-half-to-even projected axis coordinate into `0..extent` (extent `>= 1`). Total /
/// no-panic: a non-finite / negative input clamps to `0`; an at-or-above-extent input clamps to the
/// last valid index. The single `as` cast is in range by the preceding clamp (LEARNINGS §D).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn clamp_axis(coord: f64, extent: u32) -> u32 {
    let last = extent.saturating_sub(1);
    if !coord.is_finite() || coord <= 0.0 {
        return 0;
    }
    if coord >= f64::from(last) {
        return last;
    }
    // In [0, last) and finite: the truncating cast is exact-or-floored and in range.
    (coord as u32).min(last)
}

/// The per-cell aggregate producer biomass for sim `cell`, read from the (index-aligned) biosphere
/// view (M-3 source). Total / no-panic: a missing / short entry reads `0.0` (dead).
fn cell_producer_biomass(biosphere: &[CellBiosphereRenderView], cell: usize) -> f64 {
    biosphere.get(cell).map_or(0.0, |b| {
        if b.producer_biomass.is_finite() {
            b.producer_biomass
        } else {
            0.0
        }
    })
}

/// Resolve one SIM cell to its base [`WorldMapCell`] content (M-1 per-phase terrain + M-3 biome + the
/// world's M-4 `chem` class + M-6 digit), BEFORE the pane's civ overlay. PURE / total: missing per-cell
/// vector entries read benign defaults.
fn resolve_cell(
    cell: u32,
    phase: SurfacePhase,
    chem: VegetationChem,
    map: &PerCellMapRenderView,
    biosphere: &[CellBiosphereRenderView],
) -> WorldMapCell {
    let idx = cell as usize;
    let sea_level = map.sea_level.get(idx).copied().unwrap_or(0.0);
    let continental_area = map.continental_area.get(idx).copied().unwrap_or(0.0);
    let biomass = cell_producer_biomass(biosphere, idx);
    let biome = biome_band(biomass);

    let population = map.population.get(idx).copied().unwrap_or(0.0);
    let capacity = map.carrying_capacity.get(idx).copied().unwrap_or(0.0);
    let digit = population_digit(population, capacity);

    // The base glyph: an inhabited cell shows its M-6 population DIGIT (terrain underneath is conveyed
    // by the biome band the pane tints); an uninhabited cell shows the M-1 per-phase terrain glyph.
    let glyph = match digit {
        Some(d) => digit_char(d),
        None => terrain_glyph(phase, sea_level, continental_area),
    };

    WorldMapCell {
        owner_cell: Some(cell),
        glyph,
        biome,
        vegetation_chem: chem,
        digit,
        nomad: nomad_present(map, idx),
    }
}

/// The ASCII digit char `'1'..='9'` for a population digit `1..=9` (M-6). Total: an out-of-range digit
/// clamps into `1..=9` so the glyph is always one width-1 ASCII digit (G-5a).
fn digit_char(digit: u8) -> char {
    let d = digit.clamp(1, 9);
    // `b'0' + d` with d in 1..=9 is in b'1'..=b'9' — in range, a width-1 ASCII digit.
    (b'0' + d) as char
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;
    use crate::feed_read::{
        AtmosphereRenderView, GlobalRenderView, HeaderView, PlanetCardView, RenderStateView,
    };

    fn header(n_cells: u32) -> HeaderView {
        HeaderView {
            record: "header".to_string(),
            header_schema_version: 1,
            seed: 7,
            n_cells,
            planet_radius: 6_371_000.0,
            step_floor: 1.0,
            reduction_partition_count: 1,
            engine_order_version: 1,
            draw_schema_version: 1,
            constants_content_fp: 123,
            build_platform_fp: 456,
            feed_schema_version: 5,
        }
    }

    fn global(n_cells: u32) -> GlobalRenderView {
        GlobalRenderView {
            activity: 0.0,
            catastrophe_open: false,
            tectonic_mode: "mobile".to_string(),
            climate_mode: "temperate".to_string(),
            dynamo_state: "on".to_string(),
            n_civ: 0,
            n_cells,
            atmosphere: AtmosphereRenderView {
                atmospheric_volatile: 0.0,
                free_oxygen: 0.0,
                atmospheric_co2: 0.0,
                mean_pressure: 0.0,
            },
            hydrosphere: 0.0,
            world_era: "civilized".to_string(),
            planet_card: PlanetCardView {
                modeled: true,
                moon_count: 0,
                axial_obliquity_deg: 0.0,
                day_length: 24.0,
                orbital_period: 365.0,
            },
        }
    }

    /// A record with a single keyframe carrying the given per-cell influence + population fields.
    fn record_with(influence_peak: Vec<u8>, population: Vec<f64>) -> RecordView {
        let n = influence_peak.len().max(population.len()) as u32;
        let map = PerCellMapRenderView {
            surface_temp: vec![0.0; n as usize],
            albedo: vec![],
            pressure: vec![],
            sea_level: vec![],
            continental_area: vec![],
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population,
            carrying_capacity: vec![],
            influence_peak,
            influence_owner: vec![-1; n as usize],
            mortality: vec![],
            nomads: vec![],
        };
        let state = RenderStateView {
            global: global(n),
            map,
            biosphere: vec![],
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(n),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "civilizational".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        }
    }

    #[test]
    fn same_record_and_viewport_render_byte_identically() {
        let rec = record_with(
            vec![0, 1, 2, 0, 3, 0, 1, 2],
            vec![0.0, 5.0, 9.0, 0.0, 2.0, 0.0, 8.0, 1.0],
        );
        let vp = MapViewport::default();
        let a = render_maps(&rec, vp);
        let b = render_maps(&rec, vp);
        assert_eq!(a, b, "AC-P4-01: same (record, viewport) is byte-identical");
    }

    #[test]
    fn two_viewports_differ_in_layout_but_share_underlying_values() {
        // A territory field where civ 1 and civ 2 are present. Both viewports must show those civ
        // glyphs (the SAME underlying cell values) even though the layout (line lengths) differs.
        let rec = record_with(vec![1, 1, 2, 2], vec![1.0, 1.0, 2.0, 2.0]);
        let small = render_maps(
            &rec,
            MapViewport {
                width: 4,
                height: 1,
            },
        );
        let wide = render_maps(
            &rec,
            MapViewport {
                width: 8,
                height: 1,
            },
        );
        // Layout differs (different viewport dims are reported, lines have different widths).
        assert!(small.contains("viewport 4x1"), "{small}");
        assert!(wide.contains("viewport 8x1"), "{wide}");
        assert_ne!(small, wide, "different viewports produce different layouts");
        // The SAME underlying civ glyphs appear in both (display-only projection).
        assert!(small.contains('a') && small.contains('b'), "{small}");
        assert!(wide.contains('a') && wide.contains('b'), "{wide}");
    }

    #[test]
    fn territory_glyph_is_deterministic_and_total() {
        assert_eq!(territory_glyph(0), '.');
        assert_eq!(territory_glyph(1), 'a');
        assert_eq!(territory_glyph(26), 'z');
        assert_eq!(territory_glyph(27), '+');
        assert_eq!(territory_glyph(255), '+');
        // Pure: stable across calls for every u8.
        for code in 0u8..=255 {
            assert_eq!(territory_glyph(code), territory_glyph(code));
        }
    }

    #[test]
    fn intensity_glyph_ramp_is_deterministic_and_total() {
        // Zero / non-finite collapse to the empty glyph.
        assert_eq!(intensity_glyph(0.0, 10.0), ' ');
        assert_eq!(intensity_glyph(f64::NAN, 10.0), ' ');
        assert_eq!(intensity_glyph(5.0, 0.0), ' ');
        // Max value reaches the top of the ramp.
        assert_eq!(intensity_glyph(10.0, 10.0), '@');
        // Stable across calls.
        assert_eq!(intensity_glyph(5.0, 10.0), intensity_glyph(5.0, 10.0));
    }

    #[test]
    fn zero_cells_and_zero_viewport_are_graceful() {
        // Zero cells.
        let rec = record_with(vec![], vec![]);
        let out = render_maps(&rec, MapViewport::default());
        assert!(out.contains("(no cells)"), "{out}");

        // Zero-size viewport clamps to 1x1 (no divide-by-zero / panic).
        let rec2 = record_with(vec![1, 2], vec![1.0, 2.0]);
        let out2 = render_maps(
            &rec2,
            MapViewport {
                width: 0,
                height: 0,
            },
        );
        assert!(out2.contains("viewport 1x1"), "{out2}");
    }

    #[test]
    fn no_keyframe_is_graceful() {
        let rec = RecordView {
            header: header(4),
            events: vec![EventView::RunEnd],
        };
        let out = render_maps(&rec, MapViewport::default());
        assert!(out.contains("no committed keyframe"), "{out}");
    }

    #[test]
    fn rasterize_never_indexes_out_of_range() {
        // A 1-cell field with a large viewport: every position must map to cell 0 (no OOB).
        let rec = record_with(vec![5], vec![3.0]);
        let out = render_maps(
            &rec,
            MapViewport {
                width: 10,
                height: 3,
            },
        );
        // The single civ-5 glyph ('e') fills the territory map.
        assert!(out.contains('e'), "{out}");
    }

    /// Generate a REAL record via the ages-cli dev-dep and render its maps — deterministic.
    #[test]
    fn renders_a_real_record_deterministically() {
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let rec = crate::feed_read::parse_record(&text).unwrap();
        let vp = MapViewport::default();
        let a = render_maps(&rec, vp);
        let b = render_maps(&rec, vp);
        assert_eq!(a, b, "real-record maps are byte-identical");
        assert!(a.contains("-- TERRITORY"), "{a}");
        assert!(a.contains("-- POPULATION INTENSITY"), "{a}");
    }

    /// `MapViewport::rows` must return the clamped HEIGHT, not a constant 1 (the `-> 1` mutant at :69).
    /// A height-3 viewport must report "viewport WxH" with H=3 AND emit 3 territory rows.
    #[test]
    fn viewport_rows_reflects_height_not_a_constant() {
        let rec = record_with(vec![1, 2, 3, 4], vec![0.0, 0.0, 0.0, 0.0]);
        let out = render_maps(
            &rec,
            MapViewport {
                width: 2,
                height: 3,
            },
        );
        // The banner reports the actual clamped rows (3), not 1.
        assert!(out.contains("viewport 2x3"), "{out}");
        // The territory map body is 3 rows of width 2 (a `rows -> 1` mutant emits a single row).
        let territory = out
            .split("-- TERRITORY")
            .nth(1)
            .and_then(|s| s.split("legend:").next())
            .unwrap_or("");
        let body_rows = territory
            .lines()
            .filter(|l| {
                l.len() == 2
                    && l.chars()
                        .all(|c| c == '.' || c.is_ascii_alphabetic() || c == '+')
            })
            .count();
        assert_eq!(
            body_rows, 3,
            "rows() must yield 3 territory rows, got: {territory:?}"
        );
    }

    /// The intensity map's OWN `n == 0` early-return (:133): a record with a populated TERRITORY field
    /// but an EMPTY population field must show "(no cells)" UNDER the POPULATION INTENSITY heading
    /// (not rasterize a zero-length field). Flipping `== 0`→`!= 0` would skip the early-return.
    #[test]
    fn intensity_map_handles_empty_population_independently() {
        // influence_peak has 4 cells; population is empty. surface_temp len follows max(4,0)=4 so the
        // keyframe is otherwise well-formed; only the population field is empty.
        let rec = record_with(vec![1, 2, 3, 4], vec![]);
        let out = render_maps(&rec, MapViewport::default());
        let intensity = out.split("-- POPULATION INTENSITY").nth(1).unwrap_or("");
        assert!(
            intensity.contains("(no cells)"),
            "the intensity section must report (no cells) for an empty population field: {intensity}"
        );
    }

    /// `rasterize` maps canvas position → cell by `pos * n_cells / total` (:171). The `/`→`*` mutant
    /// makes every position past 0 index OOB (clamped to the LAST cell), so a graded territory field
    /// would collapse to a single glyph. Pin the exact one-row layout that only the `/` math produces.
    #[test]
    fn rasterize_distributes_cells_across_the_row_not_collapsed() {
        // 4 cells, distinct civ glyphs a,b,c,d; viewport 4x1 → one position per cell → "abcd".
        let rec = record_with(vec![1, 2, 3, 4], vec![0.0; 4]);
        let out = render_maps(
            &rec,
            MapViewport {
                width: 4,
                height: 1,
            },
        );
        // With pos*n/total = pos (total==4, n==4): positions 0,1,2,3 → cells 0,1,2,3 → "abcd".
        // The `/`→`*` mutant gives pos*n*total which clamps every pos>=1 to the last cell → "addd"/"aaaa".
        assert!(
            out.contains("abcd"),
            "cells must spread across the row: {out}"
        );
        assert!(
            !out.contains("addd"),
            "the / -> * mutant collapses to the last cell: {out}"
        );
    }

    /// `intensity_glyph` binning math (:206 `/`, :210 `*`). Pin EXACT glyphs for specific (value, max)
    /// pairs so the division (value/max) and the scale (frac*last) are load-bearing. (The :201 `||`→`&&`
    /// guard flips are EQUIVALENT mutants — justified in MUTATION-P4.md: the downstream
    /// `(value/max).clamp(0,1)` + round-to-nearest collapses any non-positive/non-finite value to the
    /// empty glyph regardless, and the separate `max <= 0.0` disjunct (NOT one of the mutated `||`)
    /// always guards the max==0 divide.)
    #[test]
    fn intensity_glyph_binning_is_exact() {
        const RAMP: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];
        // frac = value/max; bin = round(frac*9 + 0.5). value/max = 0.5 → 0.5*9+0.5 = 5.0 → bin 5 → '+'.
        // The `/`→`*` mutant gives value*max = 50 → clamps to '@'; the `*`→`+` mutant gives
        // (0.5 + 9 + 0.5 = 10) → clamps to '@'. So '+' pins BOTH 206 and 210.
        assert_eq!(intensity_glyph(5.0, 10.0), RAMP[5]); // '+'
                                                         // value/max = 1/9 ≈ 0.111 → *9 = 1.0 → +0.5 = 1.5 → bin 1 → '.'.
        assert_eq!(intensity_glyph(1.0, 9.0), RAMP[1]); // '.'
                                                        // value/max = 4/9 → *9 = 4 → +0.5 = 4.5 → bin 4 → '='.
        assert_eq!(intensity_glyph(4.0, 9.0), RAMP[4]); // '='
                                                        // The empty-glyph guard cases (documented total behavior, not a 201 kill).
        assert_eq!(intensity_glyph(0.0, 10.0), RAMP[0]); // value <= 0
        assert_eq!(intensity_glyph(5.0, 0.0), RAMP[0]); // max <= 0 (the separate disjunct)
        assert_eq!(intensity_glyph(f64::INFINITY, 10.0), RAMP[0]); // !value.is_finite()
        assert_eq!(intensity_glyph(5.0, f64::INFINITY), RAMP[0]); // !max.is_finite()
    }

    /// `f64_to_bin` saturation + the guard disjunct (:225). At/above the top the bin is `last`; below
    /// it truncates; non-finite / non-positive short-circuit to 0. (The :229 `>=`→`<` flip is an
    /// EQUIVALENT mutant — justified in MUTATION-P4.md: when reached, `x as usize` already floors to
    /// `top == last` so `(x as usize).min(last) == last`, identical to the `>=` return.)
    #[test]
    fn f64_to_bin_saturates_and_truncates() {
        assert_eq!(f64_to_bin(9.0, 9), 9);
        assert_eq!(f64_to_bin(9.5, 9), 9);
        // Just below: x = 8.4 → bin 8.
        assert_eq!(f64_to_bin(8.4, 9), 8);
        // The empty/guard cases (225): a non-finite OR non-positive x → bin 0. Each disjunct alone.
        assert_eq!(f64_to_bin(0.0, 9), 0); // x <= 0 alone
        assert_eq!(f64_to_bin(-1.0, 9), 0); // x <= 0 (negative)
        assert_eq!(f64_to_bin(f64::NAN, 9), 0); // !x.is_finite() alone
        assert_eq!(f64_to_bin(f64::INFINITY, 9), 0); // !x.is_finite() (inf) — finite & positive but inf
                                                     // The ramp TOP via the public glyph: value==max → frac 1.0 → 1.0*9+0.5 = 9.5 → '@'.
        assert_eq!(intensity_glyph(10.0, 10.0), '@');
    }

    #[test]
    fn nomad_cells_render_the_gray_glyph_on_unclaimed_cells_only() {
        let mut rec = record_with(vec![0, 0, 3, 0], vec![1.0; 4]);
        if let EventView::Keyframe { render_state, .. } = &mut rec.events[0] {
            render_state.map.nomads = vec![5.0, 0.0, 5.0, 1.0e-4];
        }
        let out = render_maps(
            &rec,
            MapViewport {
                width: 4,
                height: 1,
            },
        );
        let territory = out
            .lines()
            .skip_while(|l| !l.starts_with("-- TERRITORY"))
            .nth(1)
            .expect("territory row");
        assert_eq!(territory, format!("{NOMAD_GLYPH}.c."));
        assert!(out.contains("'░' nomads"), "{out}");
    }

    #[test]
    fn world_map_flags_nomad_cells_for_the_pane() {
        let mut rec = world_record(
            4,
            vec![0.5; 4],
            vec![0.0; 4],
            vec![0.0; 4],
            vec![0.0; 4],
            vec![1.0; 4],
        );
        if let EventView::Keyframe { render_state, .. } = &mut rec.events[0] {
            render_state.map.nomads = vec![2.0; 4];
        }
        let grid = build_world_map(&rec, MapViewport::default());
        assert!(grid
            .cells
            .iter()
            .filter(|c| c.owner_cell.is_some())
            .all(|c| c.nomad));
    }

    // ----- §4 WORLD MAP (M-1a terrain / biome / digit) -------------------------------------------

    /// A biosphere view carrying just a per-cell producer biomass (the M-3 source the world map reads).
    fn bio(producer_biomass: f64) -> CellBiosphereRenderView {
        CellBiosphereRenderView {
            slots: vec![],
            focal_lineage: 0,
            producer_biomass,
            heterotroph_biomass: 0.0,
            ..Default::default()
        }
    }

    /// A record with one keyframe carrying a full per-cell map + biosphere for the §4 world map. Each
    /// per-cell vector is length `n_cells`; `n_cells` is set on the header so the grid reconstructs.
    fn world_record(
        n_cells: u32,
        continental_area: Vec<f64>,
        sea_level: Vec<f64>,
        population: Vec<f64>,
        carrying_capacity: Vec<f64>,
        producer_biomass: Vec<f64>,
    ) -> RecordView {
        let n = n_cells as usize;
        let map = PerCellMapRenderView {
            surface_temp: vec![288.0; n],
            albedo: vec![],
            pressure: vec![],
            sea_level,
            continental_area,
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population,
            carrying_capacity,
            influence_peak: vec![0; n],
            influence_owner: vec![-1; n],
            mortality: vec![],
            nomads: vec![],
        };
        let biosphere: Vec<CellBiosphereRenderView> =
            producer_biomass.into_iter().map(bio).collect();
        let state = RenderStateView {
            global: global(n_cells),
            map,
            biosphere,
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(n_cells),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "biospheric".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        }
    }

    #[test]
    fn biome_band_uses_fixed_absolute_thresholds() {
        // dead = exactly 0; bands rise by the count of thresholds the value is >= (M-3 / N-11(g)).
        assert_eq!(biome_band(0.0), 0); // dead (no producers)
        assert_eq!(biome_band(-1.0), 0); // negative collapses to dead
        assert_eq!(biome_band(f64::NAN), 0); // non-finite collapses to dead
        assert_eq!(biome_band(1.0e-4), 0); // below t1 → still dead
        assert_eq!(biome_band(0.01), 1); // >= t1 only → barren
        assert_eq!(biome_band(0.25), 2); // >= t2 → sparse
        assert_eq!(biome_band(0.5), 3); // >= t3 → healthy
        assert_eq!(biome_band(0.99), 4); // >= t4 → lush
    }

    #[test]
    fn population_digit_floor_rule_is_total() {
        // BLANK on exactly 0 (uninhabited); else clamp(1, 9, floor(f*9)+1).
        assert_eq!(population_digit(0.0, 10.0), None); // uninhabited
        assert_eq!(population_digit(1.0e-9, 10.0), Some(1)); // nonzero-but-tiny → 1, never 0
        assert_eq!(population_digit(10.0, 10.0), Some(9)); // at capacity → 9
        assert_eq!(population_digit(20.0, 10.0), Some(9)); // above capacity still 9 (clamped)
        assert_eq!(population_digit(5.0, 10.0), Some(5)); // floor(0.5*9)+1 = floor(4.5)+1 = 5
        assert_eq!(population_digit(3.0, 0.0), Some(1)); // unscalable capacity → minimum digit
        assert_eq!(population_digit(f64::NAN, 10.0), None); // non-finite pop → blank
    }

    #[test]
    fn world_map_renders_non_empty_width1_map() {
        // A small Earth-like world: some land, some sea, some producers. Every glyph is width-1.
        let n = 16;
        let rec = world_record(
            n,
            (0..n).map(|i| f64::from(i % 4) * 0.3).collect(), // continental area
            vec![1.0; n as usize],                            // sea level present
            vec![0.0; n as usize],                            // no population (terrain only)
            vec![1.0; n as usize],
            (0..n).map(|i| f64::from(i) * 0.05).collect(), // graded biomass
        );
        let vp = MapViewport {
            width: 12,
            height: 6,
        };
        let text = render_world_map(&rec, vp);
        assert!(!text.is_empty(), "world map must be non-empty");
        for line in text.lines() {
            // Each rendered row is exactly `width` glyphs, each a single char (width-1 alphabet).
            assert_eq!(
                line.chars().count(),
                vp.width as usize,
                "row {line:?} must be width {} chars",
                vp.width
            );
        }
        // The body has the canvas height rows.
        assert_eq!(text.lines().count(), vp.height as usize);
    }

    #[test]
    fn world_map_empty_record_is_all_dot_fill() {
        // A header-only record (no keyframe) → the all-'·' placeholder fill (M-9 / D-4(e)).
        let rec = RecordView {
            header: header(16),
            events: vec![EventView::RunEnd],
        };
        let vp = MapViewport {
            width: 8,
            height: 4,
        };
        let text = render_world_map(&rec, vp);
        // Every glyph is the empty-record fill '·' — never a terrain glyph, never blank.
        for line in text.lines() {
            assert!(
                line.chars().all(|c| c == EMPTY_RECORD_FILL),
                "empty record must be all '·': {line:?}"
            );
            assert_eq!(line.chars().count(), vp.width as usize);
        }
        assert_eq!(text.lines().count(), vp.height as usize);
    }

    #[test]
    fn world_map_is_byte_stable_for_identical_input() {
        let n = 24;
        let rec = world_record(
            n,
            (0..n).map(|i| f64::from(i % 5) * 0.2).collect(),
            vec![1.0; n as usize],
            (0..n).map(f64::from).collect(),
            vec![n.into(); n as usize],
            (0..n).map(|i| f64::from(i) * 0.04).collect(),
        );
        let vp = MapViewport {
            width: 16,
            height: 8,
        };
        let a = render_world_map(&rec, vp);
        let b = render_world_map(&rec, vp);
        assert_eq!(a, b, "M-1a: same (record, viewport) is byte-identical");
    }

    #[test]
    fn world_map_population_digit_overrides_terrain() {
        // An inhabited cell shows its M-6 population digit (not the terrain glyph). Single-cell world,
        // 1x1 canvas → the one cell projects to the only canvas cell, and it is inhabited at capacity.
        let rec = world_record(
            4,
            vec![0.5; 4], // land
            vec![0.0; 4],
            vec![100.0; 4], // full population
            vec![100.0; 4], // == capacity → digit 9
            vec![0.0; 4],
        );
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 1,
                height: 1,
            },
        );
        assert!(
            text.contains('9'),
            "inhabited at capacity → digit 9: {text:?}"
        );
    }

    #[test]
    fn world_map_gas_world_renders_cloud_bands() {
        // A world with NO continental area and NO sea level anywhere → a gas world → cloud bands '≡'.
        let n = 8;
        let rec = world_record(
            n,
            vec![0.0; n as usize], // no land
            vec![0.0; n as usize], // no sea
            vec![0.0; n as usize], // no population
            vec![1.0; n as usize],
            vec![0.0; n as usize],
        );
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 8,
                height: 4,
            },
        );
        assert!(
            text.contains('≡'),
            "a gas world must render cloud bands: {text:?}"
        );
        // And never a vegetated-land glyph.
        assert!(!text.contains('▲') && !text.contains('~'));
    }

    #[test]
    fn world_map_unmapped_canvas_cell_is_space() {
        // A 2-cell (caps-only) world on a WIDE canvas: only two canvas cells get a sim cell (the two
        // poles project to row 0 / row H-1, col 0), the rest are UNMAPPED → SPACE fill (M-9), DISTINCT
        // from the empty-record '·' fill.
        let rec = world_record(
            2,
            vec![0.0; 2],
            vec![0.0; 2],
            vec![0.0; 2],
            vec![1.0; 2],
            vec![0.0; 2],
        );
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 6,
                height: 3,
            },
        );
        assert!(
            text.contains(UNMAPPED_FILL),
            "a sparse projection must leave SPACE-filled unmapped cells: {text:?}"
        );
        // The unmapped fill is a SPACE, never the empty-record '·' (the two fills are distinct, M-9).
        assert!(!text.contains(EMPTY_RECORD_FILL));
    }

    #[test]
    fn world_map_zero_viewport_is_graceful() {
        // A zero-size viewport clamps to 1x1 (no divide-by-zero / panic, D-4).
        let rec = world_record(
            4,
            vec![0.5; 4],
            vec![0.0; 4],
            vec![0.0; 4],
            vec![1.0; 4],
            vec![1.0; 4],
        );
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 0,
                height: 0,
            },
        );
        // One row of one glyph.
        assert_eq!(text.lines().count(), 1);
        assert_eq!(text.lines().next().unwrap_or("").chars().count(), 1);
    }

    #[test]
    fn build_world_map_exposes_owner_cell_for_overlay() {
        // The pane reads `owner_cell` to look up grid.neighbors() for the M-5a boundary overlay. A
        // populated 1x1 canvas over a small world must carry SOME owner cell (Some, not None).
        let rec = world_record(
            4,
            vec![0.5; 4],
            vec![0.0; 4],
            vec![0.0; 4],
            vec![1.0; 4],
            vec![1.0; 4],
        );
        let grid = build_world_map(
            &rec,
            MapViewport {
                width: 1,
                height: 1,
            },
        );
        let cell = grid.at(0, 0).expect("the single canvas cell exists");
        assert!(
            cell.owner_cell.is_some(),
            "a populated canvas cell must expose its representative sim cell for the overlay"
        );
        // The biome band is surfaced for the pane's M-4 hue keying.
        assert_eq!(cell.biome, biome_band(1.0));
    }

    #[test]
    fn build_world_map_representative_is_highest_biomass_then_lowest_index() {
        // Many cells per glyph: the representative is the HIGHEST producer-biomass, ties → lowest cell
        // index. With a 1x1 canvas every cell bins to (0,0); the chosen owner is the max-biomass cell.
        let n = 6;
        // Cell 4 has the unique max biomass; cells 0..n have ascending biomass except a tie we control.
        let mut biomass = vec![0.1, 0.1, 0.1, 0.1, 0.9, 0.1];
        // A tie at the max would resolve to the LOWEST index; here the max is unique (cell 4).
        let rec = world_record(
            n,
            vec![0.5; n as usize],
            vec![0.0; n as usize],
            vec![0.0; n as usize],
            vec![1.0; n as usize],
            std::mem::take(&mut biomass),
        );
        let grid = build_world_map(
            &rec,
            MapViewport {
                width: 1,
                height: 1,
            },
        );
        let cell = grid.at(0, 0).expect("the single canvas cell exists");
        assert_eq!(
            cell.owner_cell,
            Some(4),
            "the highest-biomass cell (4) must be the representative"
        );
    }

    // ----- §4 M-2 TEMPERATURE SURFACE PHASE + M-1 ALPHABETS + M-4 CHEMISTRY ----------------------

    /// A record with a SOLID surface at a UNIFORM `temp_k` surface temperature and the given GLOBAL
    /// atmosphere — for the M-2 phase + M-1 alphabet + M-4 chemistry tests. The continental area is GRADED
    /// (some cells `0.0` = sea / low basin, rising to peaks) so each phase's FULL alphabet (its sea/low
    /// glyph AND its upland glyphs) is exercised; a defined sea level marks the surface solid (not gas).
    fn world_record_temp_atmo(
        n_cells: u32,
        temp_k: f64,
        atmosphere: AtmosphereRenderView,
    ) -> RecordView {
        let n = n_cells as usize;
        // Graded continental area: cell i mod 4 → {0.0 sea/low, 0.3 plain, 0.6 hill, 0.9 peak}.
        let continental_area: Vec<f64> = (0..n).map(|i| f64::from(i as u32 % 4) * 0.3).collect();
        let map = PerCellMapRenderView {
            surface_temp: vec![temp_k; n],
            albedo: vec![],
            pressure: vec![],
            sea_level: vec![1.0; n], // a defined sea level → a SOLID surface (not gas)
            continental_area,
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population: vec![0.0; n],
            carrying_capacity: vec![1.0; n],
            influence_peak: vec![0; n],
            influence_owner: vec![-1; n],
            mortality: vec![],
            nomads: vec![],
        };
        let mut g = global(n_cells);
        g.atmosphere = atmosphere;
        let state = RenderStateView {
            global: g,
            map,
            biosphere: vec![],
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(n_cells),
            events: vec![
                EventView::Keyframe {
                    macro_tick: 1,
                    epoch: "biospheric".to_string(),
                    render_state: state,
                },
                EventView::RunEnd,
            ],
        }
    }

    /// An atmosphere with the given oxygen / CO2 / volatile (M-4 chemistry inputs).
    fn atmo(
        free_oxygen: f64,
        atmospheric_co2: f64,
        atmospheric_volatile: f64,
    ) -> AtmosphereRenderView {
        AtmosphereRenderView {
            atmospheric_volatile,
            free_oxygen,
            atmospheric_co2,
            mean_pressure: 1.0,
        }
    }

    #[test]
    fn surface_phase_keys_on_temperature_not_just_land_sea() {
        let earth = atmo(0.21, 0.0, 0.0);
        // Frozen: a cold solid world → ice phase (the ice-sheet glyph '+').
        let frozen = world_record_temp_atmo(8, 200.0, earth.clone());
        let frozen_state = last_keyframe_state(&frozen).expect("keyframe");
        assert_eq!(surface_phase(&frozen_state.map), SurfacePhase::Frozen);

        // Earth-like: a temperate solid world.
        let temperate = world_record_temp_atmo(8, 288.0, earth.clone());
        let temperate_state = last_keyframe_state(&temperate).expect("keyframe");
        assert_eq!(surface_phase(&temperate_state.map), SurfacePhase::Earthlike);

        // Scorched: a boiled-dry world (above boil, below molten).
        let scorched = world_record_temp_atmo(8, 500.0, earth.clone());
        let scorched_state = last_keyframe_state(&scorched).expect("keyframe");
        assert_eq!(surface_phase(&scorched_state.map), SurfacePhase::Scorched);

        // Lava: a molten silicate world.
        let lava = world_record_temp_atmo(8, 1_500.0, earth);
        let lava_state = last_keyframe_state(&lava).expect("keyframe");
        assert_eq!(surface_phase(&lava_state.map), SurfacePhase::Lava);
    }

    #[test]
    fn surface_phase_thresholds_are_inclusive_as_documented() {
        let earth = atmo(0.21, 0.0, 0.0);
        // Exactly the freeze point is NOT frozen (the band is `< FREEZE_POINT_K`).
        let at_freeze = world_record_temp_atmo(4, FREEZE_POINT_K, earth.clone());
        assert_eq!(
            surface_phase(&last_keyframe_state(&at_freeze).expect("kf").map),
            SurfacePhase::Earthlike
        );
        // Just below freeze IS frozen.
        let below_freeze = world_record_temp_atmo(4, FREEZE_POINT_K - 0.01, earth.clone());
        assert_eq!(
            surface_phase(&last_keyframe_state(&below_freeze).expect("kf").map),
            SurfacePhase::Frozen
        );
        // Exactly the boil point IS scorched (`>= BOIL_POINT_K`).
        let at_boil = world_record_temp_atmo(4, BOIL_POINT_K, earth.clone());
        assert_eq!(
            surface_phase(&last_keyframe_state(&at_boil).expect("kf").map),
            SurfacePhase::Scorched
        );
        // Exactly the lava point IS lava (`>= LAVA_POINT_K`).
        let at_lava = world_record_temp_atmo(4, LAVA_POINT_K, earth);
        assert_eq!(
            surface_phase(&last_keyframe_state(&at_lava).expect("kf").map),
            SurfacePhase::Lava
        );
    }

    #[test]
    fn frozen_world_renders_ice_glyph_not_open_water() {
        // A frozen world: the ice-sheet glyph '+' appears; the open-water glyphs never do.
        let rec = world_record_temp_atmo(16, 200.0, atmo(0.21, 0.0, 0.0));
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 8,
                height: 4,
            },
        );
        assert!(
            text.contains('+'),
            "a frozen world must show the ice sheet '+': {text:?}"
        );
        assert!(
            !text.contains('~') && !text.contains('≈'),
            "no open water on ice: {text:?}"
        );
    }

    #[test]
    fn scorched_world_renders_baked_land_not_sea() {
        // A boiled-dry world: the baked-basin glyph '▒' appears; open water never does.
        let rec = world_record_temp_atmo(16, 500.0, atmo(0.0, 0.3, 0.0));
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 8,
                height: 4,
            },
        );
        assert!(
            text.contains('▒'),
            "a scorched world must show baked land '▒': {text:?}"
        );
        assert!(
            !text.contains('~') && !text.contains('≈'),
            "no open water on baked land: {text:?}"
        );
    }

    #[test]
    fn lava_world_renders_magma_crust() {
        // A molten world: the magma-crust glyph '*' appears.
        let rec = world_record_temp_atmo(16, 1_500.0, atmo(0.0, 0.0, 0.0));
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 8,
                height: 4,
            },
        );
        assert!(
            text.contains('*'),
            "a lava world must show magma crust '*': {text:?}"
        );
    }

    #[test]
    fn every_phase_terrain_glyph_is_width1() {
        // The CLOSED set of vetted display-width-1 glyphs the per-phase alphabets draw from (G-5a). Each is
        // ASCII (`+ * ·`) or a Block-Elements / Geometric-Shapes glyph in the same width-1 family as the
        // already-shipped Earth-like alphabet. The `tui` crate's `validate_fixed_cell` (unicode-width) is
        // the runtime G-5a guard on the composited frame; this test pins membership.
        const VETTED_WIDTH1: &[char] = &['≡', '~', '≈', '░', '▒', '·', '△', '▲', '+', '*'];
        // Every per-phase alphabet glyph (every elevation rank, sea and land) is display-width-1 (G-5a).
        let phases = [
            SurfacePhase::GasWorld,
            SurfacePhase::Frozen,
            SurfacePhase::Earthlike,
            SurfacePhase::Scorched,
            SurfacePhase::Lava,
        ];
        // Sea + a sweep of continental-area magnitudes covering all four elevation ranks.
        let areas = [0.0, 0.1, 0.3, 0.6, 0.9];
        let seas = [0.0, 1.0];
        for phase in phases {
            for &area in &areas {
                for &sea in &seas {
                    let g = terrain_glyph(phase, sea, area);
                    assert_eq!(
                        g.to_string().chars().count(),
                        1,
                        "phase {phase:?} glyph {g:?} must be a single char (G-5a)"
                    );
                    assert!(
                        VETTED_WIDTH1.contains(&g),
                        "phase {phase:?} glyph {g:?} must be a vetted display-width-1 glyph (G-5a)"
                    );
                }
            }
        }
    }

    #[test]
    fn vegetation_chem_is_derived_from_the_atmosphere() {
        // Earth-oxidizing: free oxygen present → aqueous (green).
        assert_eq!(
            vegetation_chem(&atmo(0.21, 0.0, 0.0)),
            VegetationChem::Aqueous
        );
        // CO2-dominant, no O2 → silicate (ember).
        assert_eq!(
            vegetation_chem(&atmo(0.0, 0.9, 0.0)),
            VegetationChem::Silicate
        );
        // Volatile-rich reducing, no O2 / low CO2 → ammoniacal (teal).
        assert_eq!(
            vegetation_chem(&atmo(0.0, 0.0, 0.9)),
            VegetationChem::Ammoniacal
        );
        // Reducing, oxygen-poor, low CO2 + low volatile → hydrocarbon (violet, the default).
        assert_eq!(
            vegetation_chem(&atmo(0.0, 0.0, 0.0)),
            VegetationChem::Hydrocarbon
        );
        // A non-finite reading is treated as absent (total).
        assert_eq!(
            vegetation_chem(&atmo(f64::NAN, f64::NAN, f64::NAN)),
            VegetationChem::Hydrocarbon
        );
    }

    #[test]
    fn world_map_cell_surfaces_world_chemistry_class() {
        // The M-4 chemistry CLASS is surfaced on every cell for the pane's hue layer (color.rs owns hue).
        let rec = world_record_temp_atmo(16, 288.0, atmo(0.0, 0.0, 0.9));
        let grid = build_world_map(
            &rec,
            MapViewport {
                width: 4,
                height: 2,
            },
        );
        assert!(
            grid.cells
                .iter()
                .all(|c| c.vegetation_chem == VegetationChem::Ammoniacal),
            "every cell carries the world-level M-4 chemistry class"
        );
    }

    #[test]
    fn world_map_with_new_phase_is_byte_stable() {
        // A frozen world renders byte-identically for identical input (deterministic, M-1a).
        let rec = world_record_temp_atmo(24, 200.0, atmo(0.0, 0.0, 0.9));
        let vp = MapViewport {
            width: 16,
            height: 8,
        };
        let a = render_world_map(&rec, vp);
        let b = render_world_map(&rec, vp);
        assert_eq!(
            a, b,
            "M-1a: a non-Earthlike phase still renders byte-stably"
        );
    }

    #[test]
    fn earthlike_civrich_world_still_renders_earthlike() {
        // REGRESSION: an Earth-like temperate world (288K, sea + land) still reads Earthlike — the new
        // temperature keying does not perturb the canonical case (open water glyphs present, no ice/magma).
        let rec = world_record_temp_atmo(16, 288.0, atmo(0.21, 0.0, 0.0));
        let state = last_keyframe_state(&rec).expect("keyframe");
        assert_eq!(surface_phase(&state.map), SurfacePhase::Earthlike);
        let text = render_world_map(
            &rec,
            MapViewport {
                width: 8,
                height: 4,
            },
        );
        assert!(!text.contains('+'), "no ice on Earthlike: {text:?}");
        assert!(!text.contains('*'), "no magma on Earthlike: {text:?}");
    }
}
