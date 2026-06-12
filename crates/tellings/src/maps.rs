//! Territory / influence maps telling (M6/P4, Wave 3 — P4-HISTORY-MAPS).
//!
//! This module owns the per-cell territory / influence maps over the equal-area cell grid: a
//! DISPLAY-ONLY projection of committed per-cell aggregate state ([`crate::feed_read::PerCellMapRenderView`])
//! onto a deterministic ASCII map. It reads the [`crate::feed_read`] view only and authors no new
//! kernel facts.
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

use crate::feed_read::{EventView, PerCellMapRenderView, RecordView, RenderStateView};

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
        territory_glyph(peak)
    });
    let _ = writeln!(out, "legend: '.' unclaimed | a-z / + = civ influence peak");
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
            mortality: vec![],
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
}
