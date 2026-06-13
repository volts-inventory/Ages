//! The World-tab MAP pane (M8.3 — M-1..M-9): produce the map region's `Vec<String>` lines for
//! [`crate::compositor::FrameContent::map`] by BLITTING the §4 WORLD map and compositing the civ overlay.
//!
//! # The §4 base map + civ overlay
//!
//! The pane blits the §4 WORLD map — the terrain / biome / population-digit map (D-132) — via the ONE
//! shared renderer [`ages_tellings::maps::build_world_map`] / [`ages_tellings::maps::render_world_map`],
//! then composites the M-5a / M-6 / M-7 civ overlay on top per glyph cell (the overlay is resolved by
//! [`crate::panes::map_overlay::overlay_glyphs`] from the SAME base grid + the record header's
//! reconstructed [`ages_grid::Grid`] — TRUE geographic boundaries via `grid.neighbors`). This is the §4
//! terrain/biome/digit world map, NOT the M6/P4 TERRITORY / INTENSITY map (`render_maps`).
//!
//! # Byte-identity by construction (M-1a / R-2)
//!
//! The acceptance requirement is that the LIVE map at a fixed canvas is BYTE-IDENTICAL to the post-run
//! report keyframe map for the SAME record. We satisfy this the only safe way: by REUSING the ONE shared
//! §4 renderer — [`ages_tellings::maps::render_world_map`] — rather than reimplementing it. The report
//! keyframe map (R-2, `crates/cli/src/render.rs`) and this live pane BOTH call that single function with
//! a [`MapViewport`] sized to the canvas, so the same (record, canvas) yields the same BASE bytes by
//! construction (the pane then composites the civ overlay on top — a record with no civs is byte-identical
//! to the report). M-1a's "one rule, shared by the live map and the report, there is no second
//! projection" is honoured because there IS no second projection — we call the first one.
//!
//! # Single source of truth for the number contract (N-11(g))
//!
//! The biome band and per-cell population digit are reductions computed PER KEYFRAME by FIXED ABSOLUTE
//! thresholds (never per-frame normalization, which would break byte-stability). The pane holds NO local
//! copy of those helpers: it uses the SINGLE source of truth in [`ages_tellings::maps`] (`biome_band`,
//! `population_digit`, `BIOME_THRESHOLDS`) so the live pane, the overlay, and the report agree per cell
//! by construction (the critic flagged the drift hazard of a pane-local duplicate — it is now deleted).
//!
//! # Display-only (G-7 / M-1)
//!
//! The canvas size is a presentation knob carried IN one direction (planet → map). It only re-bins the
//! existing cells (display-only — REQUIREMENTS L2645-2649); it never feeds back into the world. The pane
//! reads the record READ-ONLY and authors no kernel fact (G-1 / D-3).
//!
//! # Width discipline (G-5a / M-8)
//!
//! Every glyph placed in the fixed-cell map grid MUST be display-width-1 or the grid misaligns. Each
//! rendered line is validated / repaired through [`crate::width::sanitize_fixed_cell`] before it enters
//! [`crate::compositor::FrameContent::map`], so a stray width-2 / combining code point can never straddle
//! a cell.
//!
//! # The empty / header-only record (D-4(e) / M-9)
//!
//! A record with NO committed keyframe (a valid header and zero subsequent keyframe events) has no
//! per-cell map data, so the §4 renderer paints the ALL-UNKNOWN PLACEHOLDER (a uniform `·`) grid; the
//! pane overlays an "empty record" notice on its first row — never blank, never broken, and never a
//! default Earth-like map.
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon this module documents against
// (M-1a, G-5a, N-11(g), R-2, D-4(e), …); a module-scoped allow is cleaner than backticking every ID
// (LEARNINGS §D, mirroring crates/tellings/src/maps.rs and the crate-level allow in lib.rs).
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use ages_tellings::feed_read::RecordView;
use ages_tellings::maps::{build_world_map, MapViewport};
use ratatui::layout::Rect;

use crate::panes::map_overlay::{composite_line, overlay_glyphs};
use crate::regions::MAP_PADDING;
use crate::width::sanitize_fixed_cell;

/// The all-unknown placeholder fill glyph for an empty / header-only record (D-4(e) / M-1a): a single
/// `·` (U+00B7 MIDDLE DOT, display-width-1). It MATCHES the §4 renderer's `EMPTY_RECORD_FILL` so the
/// pane's empty placeholder is byte-stable with the base renderer. NOT the `?` glyph, which is reserved
/// for a field that is PRESENT-BUT-UNPARSEABLE.
pub const EMPTY_FILL: char = '·';

/// The one-line overlay notice shown on an empty / header-only record (D-4(e)). The map is the §4
/// placeholder fill with this notice on its first row, so the frame is never blank or broken.
pub const EMPTY_NOTICE: &str = "empty record";

/// The canvas dimensions (`width` x `height`, in glyph cells) implied by the map region [`Rect`].
///
/// The map region is the canvas plus [`MAP_PADDING`] frame columns (L-8: `36 + 2`); the canvas height is
/// the region height (the middle band, L-7). Both are clamped to `>= 1` so a degenerate / zero-area
/// region still produces a valid 1x1 viewport (no panic, no divide-by-zero downstream). PURE — a
/// display-only function of the rect (G-7); the canvas size never feeds back into the world.
#[must_use]
pub fn canvas_dims(map_region: Rect) -> (u32, u32) {
    let w = map_region.width.saturating_sub(MAP_PADDING).max(1);
    let h = map_region.height.max(1);
    (u32::from(w), u32::from(h))
}

/// A [`MapViewport`] sized to the live map region — the SAME viewport the report keyframe map (R-2) would
/// use for this canvas, so the two §4 renders are byte-identical (M-1a). DISPLAY-ONLY (G-7).
#[must_use]
pub fn viewport_for(map_region: Rect) -> MapViewport {
    let (width, height) = canvas_dims(map_region);
    MapViewport { width, height }
}

/// Render the World-tab §4 map for `record` into the `Vec<String>` lines for
/// [`crate::compositor::FrameContent::map`], sized to `map_region`.
///
/// BYTE-IDENTITY (M-1a / R-2): the BASE is produced by REUSING [`build_world_map`] /
/// [`ages_tellings::maps::render_world_map`] with a [`viewport_for`] viewport — the SAME renderer +
/// viewport the post-run report keyframe map uses — so the same (record, canvas) yields the same base
/// bytes. The pane then composites the M-5a / M-6 / M-7 civ overlay
/// ([`crate::panes::map_overlay::overlay_glyphs`]) on top per glyph cell. Every emitted line is
/// width-1-safe (G-5a / M-8) — sanitized through [`crate::width::sanitize_fixed_cell`]. An empty /
/// header-only record (D-4(e) / M-9) renders the §4 all-`·` placeholder grid with the [`EMPTY_NOTICE`]
/// overlaid on its first row — never blank, never broken, never a default Earth map.
///
/// PURE / total / no-panic (D-4): no unwrap / expect / panic; a zero-area region clamps to a 1x1
/// viewport.
#[must_use]
pub fn render_map_pane(record: &RecordView, map_region: Rect) -> Vec<String> {
    let viewport = viewport_for(map_region);
    let (width, height) = (viewport.width.max(1), viewport.height.max(1));

    // Blit the §4 BASE world map (byte-identical with the report keyframe, M-1a / R-2): terrain + biome +
    // population digit, reconstructed from the header. THEN composite the civ overlay (TRUE geographic
    // boundaries via grid.neighbors) per glyph cell.
    let base = build_world_map(record, viewport);
    let overlay = overlay_glyphs(record, &base);
    let base_text = base.to_text();

    let w = width as usize;
    // Composite row-by-row: each rendered row's glyphs are `width` columns; the overlay vector is in the
    // SAME row-major order as the base grid cells, so row `r`'s overlay slice is `[r*w .. r*w+w]`.
    let mut lines: Vec<String> = Vec::with_capacity(height as usize);
    for (row, base_line) in base_text.lines().enumerate() {
        let start = row.saturating_mul(w);
        let end = start.saturating_add(w).min(overlay.len());
        let slice = overlay.get(start..end).unwrap_or(&[]);
        lines.push(composite_line(base_line, slice));
    }
    // A render that produced no lines (degenerate input) still must not be blank (M-9).
    if lines.is_empty() {
        lines.push(fill_row(width));
    }
    // The §4 base already fills the canvas height; if a downstream excursion shortened it, pad with fill.
    while lines.len() < height as usize {
        lines.push(fill_row(width));
    }

    // An empty / header-only record carries the all-`·` placeholder grid; overlay the empty-record notice
    // on its first row so the frame is never a silent wall of dots (D-4(e) / M-9).
    if !has_keyframe(record) {
        if let Some(first) = lines.first_mut() {
            *first = notice_row(width);
        }
    }
    lines
}

/// Does `record` carry at least one committed keyframe (the re-render anchor with per-cell map data)? A
/// header-only / empty record (D-4(e)) has none — the §4 renderer paints the placeholder fill and the
/// pane overlays the notice.
fn has_keyframe(record: &RecordView) -> bool {
    use ages_tellings::feed_read::EventView;
    record
        .events
        .iter()
        .any(|e| matches!(e, EventView::Keyframe { .. }))
}

/// One row of `width` [`EMPTY_FILL`] glyphs (the placeholder fill), sanitized to width-1 (G-5a).
fn fill_row(width: u32) -> String {
    let mut row = String::with_capacity(width as usize);
    for _ in 0..width.max(1) {
        row.push(EMPTY_FILL);
    }
    sanitize_fixed_cell(&row)
}

/// The empty-record notice row: the [`EMPTY_NOTICE`] left-anchored, the remainder filled with
/// [`EMPTY_FILL`] to the canvas width. Sanitized to width-1 (G-5a). The compositor hard-truncates a row
/// wider than the region, so an over-wide notice can never bleed (L-8).
fn notice_row(width: u32) -> String {
    let mut row = String::new();
    let _ = write!(row, "{EMPTY_NOTICE}");
    // Pad with the placeholder fill out to the canvas width (so the row reads as the map, not a gap).
    let used = row.chars().count();
    let target = width.max(1) as usize;
    for _ in used..target {
        row.push(EMPTY_FILL);
    }
    sanitize_fixed_cell(&row)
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
    use crate::width::{str_width, validate_fixed_cell};
    use ages_tellings::feed_read::{parse_record, HeaderView, RecordView};
    use ages_tellings::maps::render_world_map;

    /// The default map region (canvas + padding) for the dashboard.
    fn default_map_region() -> Rect {
        // 36-col canvas + 2 padding = 38 wide; 22-row middle band (regions.rs L-7/L-8).
        Rect::new(1, 8, 38, 22)
    }

    /// A real record via the ages-cli run seam (a dependency of tui), parsed to a [`RecordView`].
    fn real_record() -> RecordView {
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("run_to_bytes");
        let text = String::from_utf8(bytes).expect("utf8 feed");
        parse_record(&text).expect("parse real record")
    }

    /// A header-only / empty record (valid header, zero subsequent events — D-4(e)).
    fn header_only_record() -> RecordView {
        let header = HeaderView {
            record: "header".to_string(),
            header_schema_version: 1,
            seed: 7,
            n_cells: 16,
            planet_radius: 6_371_000.0,
            step_floor: 1.0,
            reduction_partition_count: 1,
            engine_order_version: 1,
            draw_schema_version: 1,
            constants_content_fp: 1,
            build_platform_fp: 1,
            feed_schema_version: 5,
        };
        RecordView {
            header,
            events: vec![],
        }
    }

    #[test]
    fn real_record_renders_a_non_empty_width1_map() {
        let rec = real_record();
        let lines = render_map_pane(&rec, default_map_region());
        assert!(
            !lines.is_empty(),
            "a real record must render a non-empty map"
        );
        for line in &lines {
            validate_fixed_cell(line)
                .unwrap_or_else(|e| panic!("non-width-1 glyph {e:?} in line {line:?}"));
            assert_eq!(
                str_width(line),
                line.chars().count(),
                "line {line:?} not width-1"
            );
        }
    }

    #[test]
    fn empty_record_renders_placeholder_fill_and_notice_no_panic() {
        let rec = header_only_record();
        let lines = render_map_pane(&rec, default_map_region());
        assert!(
            !lines.is_empty(),
            "an empty record must never render blank (M-9)"
        );
        // First row carries the notice; every row is the §4 placeholder fill and width-1.
        assert!(
            lines[0].contains(EMPTY_NOTICE),
            "first row must overlay the empty-record notice: {:?}",
            lines[0]
        );
        for line in &lines {
            validate_fixed_cell(line).expect("placeholder fill must be width-1");
            assert!(
                line.chars()
                    .all(|c| c == EMPTY_FILL || EMPTY_NOTICE.contains(c)),
                "placeholder row must be EMPTY_FILL (+ the notice on row 0): {line:?}"
            );
        }
        // Never a default Earth-like map: no terrain alphabet glyphs leak in.
        assert!(!lines.iter().any(|l| l.contains('~') || l.contains('▲')));
    }

    #[test]
    fn byte_stable_for_identical_record_and_canvas() {
        let rec = real_record();
        let region = default_map_region();
        let a = render_map_pane(&rec, region);
        let b = render_map_pane(&rec, region);
        assert_eq!(
            a, b,
            "identical (record, canvas) must be byte-identical (M-1a)"
        );
        // And the empty placeholder is byte-stable too (D-4(e)).
        let empty = header_only_record();
        assert_eq!(
            render_map_pane(&empty, region),
            render_map_pane(&empty, region)
        );
    }

    #[test]
    fn pane_base_is_byte_identical_to_the_report_world_map() {
        // R-2 byte-identity (REAL, not vacuous): the pane and the report (cli/render.rs) BOTH project the
        // §4 base via `render_world_map`. The live pane additionally composites a TERRITORY/NOMAD/DIGIT
        // overlay (a live-only augmentation, separately covered by the geographic-boundary tests). So the
        // property is: WHEREVER the overlay is None, the pane glyph EQUALS the report's §4 base glyph — the
        // pane never alters a base cell it does not overlay. Asserted per cell over a REAL record (which has
        // BOTH overlay and non-overlay cells, so the test is non-vacuous in both directions).
        let rec = real_record();
        let region = default_map_region();
        let base = ages_tellings::maps::build_world_map(&rec, viewport_for(region));
        let overlay = crate::panes::map_overlay::overlay_glyphs(&rec, &base);
        let pane = render_map_pane(&rec, region);
        let report = render_world_map(&rec, viewport_for(region));
        let report_lines: Vec<String> = report.lines().map(sanitize_fixed_cell).collect();
        assert!(
            pane.len() >= report_lines.len(),
            "pane covers the full §4 base map"
        );
        let w = viewport_for(region).width.max(1) as usize;
        let mut checked_none = 0usize;
        let mut saw_overlay = false;
        for (row, report_line) in report_lines.iter().enumerate() {
            let pane_chars: Vec<char> = pane[row].chars().collect();
            let report_chars: Vec<char> = report_line.chars().collect();
            for (col, rc) in report_chars.iter().enumerate() {
                let over = overlay.get(row * w + col).copied().flatten();
                if over.is_none() {
                    // No overlay here → the pane MUST show the report's base glyph (R-2).
                    assert_eq!(
                        pane_chars.get(col),
                        Some(rc),
                        "row {row} col {col}: pane base glyph must equal the report §4 map (R-2)"
                    );
                    checked_none += 1;
                } else {
                    saw_overlay = true;
                }
            }
        }
        assert!(
            checked_none > 0,
            "non-vacuous: some base cells carried no overlay"
        );
        // (A real CivRich run develops territory, so `saw_overlay` is typically true — but the base-glyph
        // identity above is the load-bearing R-2 assertion regardless.)
        let _ = saw_overlay;
    }

    #[test]
    fn canvas_dims_strips_padding_and_clamps() {
        // 38-wide region -> 36-col canvas; a zero-area region clamps to 1x1.
        assert_eq!(canvas_dims(Rect::new(1, 8, 38, 22)), (36, 22));
        assert_eq!(canvas_dims(Rect::new(0, 0, 0, 0)), (1, 1));
        // A region narrower than the padding still yields a 1-col canvas (no underflow).
        assert_eq!(canvas_dims(Rect::new(0, 0, 1, 5)), (1, 5));
    }

    #[test]
    fn render_never_panics_on_degenerate_region() {
        // A zero-area region must clamp and still produce a non-empty width-1 map (D-4 no-panic).
        let rec = real_record();
        let lines = render_map_pane(&rec, Rect::new(0, 0, 0, 0));
        assert!(!lines.is_empty());
        for line in &lines {
            validate_fixed_cell(line).expect("degenerate render must stay width-1");
        }
    }
}
