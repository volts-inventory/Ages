//! The World-tab MAP pane (M8.3 — M-1..M-9): produce the map region's `Vec<String>` lines for
//! [`crate::compositor::FrameContent::map`] by BLITTING the M-1a projection.
//!
//! # Byte-identity by construction (M-1a / R-2)
//!
//! The acceptance requirement is that the LIVE map at a fixed canvas is BYTE-IDENTICAL to the post-run
//! report keyframe map for the SAME record. We satisfy this the only safe way: by REUSING the ONE
//! shared projection — [`ages_tellings::maps::render_maps`] — rather than reimplementing it. The report
//! keyframe map (R-2) and this live pane both call that single function with a [`MapViewport`] sized to
//! the canvas, so the same (record, canvas) yields the same bytes by construction. M-1a's "one rule,
//! shared by the live map and the report, there is no second projection" is honoured because there IS
//! no second projection here — we call the first one.
//!
//! # Display-only (G-7 / M-1)
//!
//! The canvas size is a presentation knob carried IN one direction (planet → map). It only re-bins the
//! existing cells (display-only — REQUIREMENTS L2645-2649); it never feeds back into the world. The
//! pane reads the record READ-ONLY and authors no kernel fact (G-1 / D-3).
//!
//! # The per-keyframe number contract (N-11(g))
//!
//! The biome band and the per-cell population digit are reductions computed PER KEYFRAME (not per
//! display frame), from the per-cell feed fields, by FIXED ABSOLUTE thresholds — never per-frame
//! min/max normalization (which would make a cell's band depend on the rest of the visible map and
//! break byte-stability). The pure threshold/floor helpers ([`biome_band`], [`population_digit`]) live
//! here so the live pane and any report consumer agree on every cell's band; they operate on a value
//! the feed already carries, rounded to the contract's fixed decimals before the comparison.
//!
//! # Width discipline (G-5a / M-8)
//!
//! Every glyph placed in the fixed-cell map grid MUST be display-width-1 or the grid misaligns. Each
//! rendered line is validated / repaired through [`crate::width::sanitize_fixed_cell`] before it enters
//! [`crate::compositor::FrameContent::map`], so a stray width-2 / combining code point can never
//! straddle a cell.
//!
//! # The empty / header-only record (D-4(e) / M-9)
//!
//! A record with NO committed keyframe (a valid header and zero subsequent keyframe events) has no
//! per-cell map data, so the map renders as the ALL-UNKNOWN PLACEHOLDER: a uniform [`EMPTY_FILL`] (`·`)
//! grid pinned to that single glyph (byte-stable at a fixed canvas, M-1a) with an "empty record" notice
//! overlaid — never blank, never broken, and never a default Earth-like map.
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon this module documents against
// (M-1a, G-5a, N-11(g), R-2, D-4(e), …); a module-scoped allow is cleaner than backticking every ID
// (LEARNINGS §D, mirroring crates/tellings/src/maps.rs and the crate-level allow in lib.rs).
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use ages_tellings::feed_read::{EventView, RecordView};
use ages_tellings::maps::{render_maps, MapViewport};
use ratatui::layout::Rect;

use crate::regions::MAP_PADDING;
use crate::width::sanitize_fixed_cell;

/// The all-unknown placeholder fill glyph for an empty / header-only record (D-4(e) / M-1a): a single
/// `·` (U+00B7 MIDDLE DOT, display-width-1), pinned so a re-rendered empty frame is byte-stable. NOT
/// the `?` glyph, which is reserved for a field that is PRESENT-BUT-UNPARSEABLE.
pub const EMPTY_FILL: char = '·';

/// The one-line overlay notice shown on an empty / header-only record (D-4(e)). The map is the
/// placeholder fill with this notice on its first row, so the frame is never blank or broken.
pub const EMPTY_NOTICE: &str = "empty record";

/// The FIXED versioned biome-band thresholds (N-11(g) / M-3) on the per-cell producer-biomass index as
/// the feed carries it: ABSOLUTE, never per-frame normalized. `t1 < t2 < t3 < t4`; the band is the
/// count of thresholds the value is `>=`, so `0 -> dead … 4 -> lush`. "dead" is the index being exactly
/// `0` (no producers, M-3). A render constant: bumping it is a versioned change both narrators share.
pub const BIOME_THRESHOLDS: [f64; 4] = [1.0e-3, 0.25, 0.5, 0.75];

/// The contract's fixed decimal places a value is rounded to BEFORE a band / floor comparison
/// (N-11(g)). Rounding before the comparison keeps live and replay on the same side of a threshold.
const CONTRACT_DECIMALS: i32 = 4;

/// Round `v` to [`CONTRACT_DECIMALS`] decimal places with ROUND-HALF-TO-EVEN (N-11(c)), so the
/// quantized value is byte-stable and live/replay land on the same side of a threshold. Total /
/// no-panic: a non-finite input is returned unchanged (the callers guard non-finite separately).
#[must_use]
fn round_contract(v: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    // 10^CONTRACT_DECIMALS as an exact small power of ten (well within f64 precision).
    let scale = 10f64.powi(CONTRACT_DECIMALS);
    // `round_ties_even` is the std round-half-to-even (N-11(c)); scale, round, unscale.
    (v * scale).round_ties_even() / scale
}

/// The biome band for a per-cell producer-biomass index by the N-11(g) FIXED absolute thresholds
/// (M-3). Returns `0..=4`: `0` dead (index exactly `0`, or non-finite/negative collapsed to dead),
/// rising to `4` lush. PURE / deterministic / total: the value is rounded to the contract decimals
/// before each comparison; no per-frame normalization is involved.
#[must_use]
pub fn biome_band(producer_biomass: f64) -> u8 {
    if !producer_biomass.is_finite() || producer_biomass <= 0.0 {
        return 0; // dead: no producers (M-3).
    }
    let q = round_contract(producer_biomass);
    // band = count of thresholds the value is >= (0 -> dead … 4 -> lush).
    let mut band: u8 = 0;
    for t in BIOME_THRESHOLDS {
        if q >= t {
            band += 1;
        }
    }
    band
}

/// The per-cell population digit for the M-6 default fill by the N-11(g) FLOOR rule. `population` is the
/// cell's standing population and `carrying_capacity` is the cell's OWN capacity (both from the feed).
///
/// Returns `None` (BLANK — terrain only, no digit) when `population` is exactly `0` (uninhabited);
/// otherwise `Some(d)` with `d = clamp(1, 9, floor(f * 9) + 1)` where `f = population / capacity`
/// rounded to the contract decimals before the FLOOR — biased so any nonzero-but-tiny population reads
/// `1` (never `0`, which means uninhabited) and a cell at or above its own capacity reads `9`. PURE /
/// deterministic / total: a non-positive / non-finite capacity collapses a nonzero population to the
/// floor digit `1` (present but unscalable), never a panic or a divide-by-zero artifact.
#[must_use]
pub fn population_digit(population: f64, carrying_capacity: f64) -> Option<u8> {
    // Exactly-zero (or non-finite / negative) population is BLANK — uninhabited (M-6).
    if !population.is_finite() || population <= 0.0 {
        return None;
    }
    // A non-positive / non-finite capacity cannot scale the fraction; a present (nonzero) population
    // then reads the minimum digit `1` (inhabited but unscalable), never `0`.
    if !carrying_capacity.is_finite() || carrying_capacity <= 0.0 {
        return Some(1);
    }
    let f = round_contract(population / carrying_capacity);
    // floor(f * 9) + 1, clamped to 1..=9. f is already >= 0 here; clamp the fraction to [0, 1] so a
    // population above its own capacity still reads exactly `9` (never overflows the ramp).
    let scaled = (f.clamp(0.0, 1.0) * 9.0).floor();
    // `scaled` is in [0, 9]; +1 then clamp keeps it in 1..=9 without any lossy/at cast surprise.
    let digit = digit_from_f64(scaled).saturating_add(1).clamp(1, 9);
    Some(digit)
}

/// Convert a small non-negative, finite `f64` in `[0, 9]` to a `u8` bin — total / no-panic. The single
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

/// The canvas dimensions (`width` x `height`, in glyph cells) implied by the map region [`Rect`].
///
/// The map region is the canvas plus [`MAP_PADDING`] frame columns (L-8: `36 + 2`); the canvas height
/// is the region height (the middle band, L-7). Both are clamped to `>= 1` so a degenerate / zero-area
/// region still produces a valid 1x1 viewport (no panic, no divide-by-zero downstream). PURE — a
/// display-only function of the rect (G-7); the canvas size never feeds back into the world.
#[must_use]
pub fn canvas_dims(map_region: Rect) -> (u32, u32) {
    let w = map_region.width.saturating_sub(MAP_PADDING).max(1);
    let h = map_region.height.max(1);
    (u32::from(w), u32::from(h))
}

/// A [`MapViewport`] sized to the live map region — the SAME viewport the report keyframe map (R-2)
/// would use for this canvas, so the two renders are byte-identical (M-1a). DISPLAY-ONLY (G-7).
#[must_use]
pub fn viewport_for(map_region: Rect) -> MapViewport {
    let (width, height) = canvas_dims(map_region);
    MapViewport { width, height }
}

/// Does `record` carry at least one committed keyframe (the re-render anchor with per-cell map data)?
/// A header-only / empty record (D-4(e)) has none — it renders the placeholder fill.
fn has_keyframe(record: &RecordView) -> bool {
    record
        .events
        .iter()
        .any(|e| matches!(e, EventView::Keyframe { .. }))
}

/// Render the World-tab map for `record` into the `Vec<String>` lines for
/// [`crate::compositor::FrameContent::map`], sized to `map_region`.
///
/// BYTE-IDENTITY (M-1a / R-2): the body is produced by REUSING [`ages_tellings::maps::render_maps`] with
/// a [`viewport_for`] viewport, so the same (record, canvas) is byte-identical to the post-run report
/// keyframe map. Every emitted line is width-1-safe (G-5a / M-8) — sanitized through
/// [`crate::width::sanitize_fixed_cell`]. An empty / header-only record (D-4(e) / M-9) renders the
/// all-unknown [`EMPTY_FILL`] grid with the [`EMPTY_NOTICE`] overlaid on its first row — never blank,
/// never broken, never a default Earth map.
///
/// PURE / total / no-panic (D-4): no unwrap / expect / panic; a zero-area region clamps to a 1x1
/// viewport.
#[must_use]
pub fn render_map_pane(record: &RecordView, map_region: Rect) -> Vec<String> {
    let (width, height) = canvas_dims(map_region);

    if !has_keyframe(record) {
        return empty_placeholder(width, height);
    }

    // REUSE the ONE shared projection (byte-identity with the report keyframe, M-1a / R-2). Splitting
    // its output into lines and width-sanitizing each keeps the fixed-cell grid aligned (G-5a / M-8)
    // while preserving the exact projected glyphs.
    let projected = render_maps(record, viewport_for(map_region));
    let mut lines: Vec<String> = projected.lines().map(sanitize_fixed_cell).collect();
    // A render that produced no lines (degenerate input) still must not be blank (M-9): fall back to
    // the placeholder grid rather than handing the compositor an empty map.
    if lines.is_empty() {
        return empty_placeholder(width, height);
    }
    // Guarantee at least the canvas height so the region is never under-filled by the projection (the
    // compositor leaves extra rows blank; we only ensure the floor of `height` rows of content/fill).
    while lines.len() < height as usize {
        lines.push(fill_row(width));
    }
    lines
}

/// The all-unknown placeholder grid for an empty / header-only record (D-4(e) / M-9): `height` rows of
/// `width` [`EMPTY_FILL`] glyphs, with the [`EMPTY_NOTICE`] overlaid on the first row. Width-1-safe and
/// byte-stable for a fixed canvas (M-1a).
fn empty_placeholder(width: u32, height: u32) -> Vec<String> {
    let mut lines = Vec::with_capacity(height.max(1) as usize);
    // First row: the notice, then placeholder fill to the canvas width, sanitized to width-1.
    lines.push(notice_row(width));
    for _ in 1..height.max(1) {
        lines.push(fill_row(width));
    }
    lines
}

/// One row of `width` [`EMPTY_FILL`] glyphs (the placeholder fill), sanitized to width-1 (G-5a).
fn fill_row(width: u32) -> String {
    let mut row = String::with_capacity(width as usize);
    for _ in 0..width.max(1) {
        row.push(EMPTY_FILL);
    }
    sanitize_fixed_cell(&row)
}

/// The first placeholder row: the [`EMPTY_NOTICE`] left-anchored, the remainder filled with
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
        // First row carries the notice; every row is the placeholder fill and width-1.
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
    fn live_map_is_byte_identical_to_the_shared_projection() {
        // The pane REUSES ages_tellings::maps::render_maps — so the sanitized projection lines ARE the
        // report keyframe map for the same (record, viewport). Prove the bytes match the shared
        // projection line-for-line (the byte-identity acceptance, R-2).
        let rec = real_record();
        let region = default_map_region();
        let pane = render_map_pane(&rec, region);
        let projected = render_maps(&rec, viewport_for(region));
        let shared: Vec<String> = projected.lines().map(sanitize_fixed_cell).collect();
        // The pane is the shared projection (possibly padded to the canvas height with fill rows).
        assert!(
            pane.len() >= shared.len(),
            "pane must contain the full shared projection"
        );
        for (p, s) in pane.iter().zip(shared.iter()) {
            assert_eq!(p, s, "live line must equal the shared-projection line");
        }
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
    fn biome_band_uses_fixed_absolute_thresholds() {
        // dead: exactly 0 (or non-finite / negative).
        assert_eq!(biome_band(0.0), 0);
        assert_eq!(biome_band(-1.0), 0);
        assert_eq!(biome_band(f64::NAN), 0);
        // Just-above-zero crosses t1 (barren); each threshold adds a band.
        assert_eq!(biome_band(0.01), 1);
        assert_eq!(biome_band(0.25), 2);
        assert_eq!(biome_band(0.5), 3);
        assert_eq!(biome_band(0.75), 4);
        assert_eq!(biome_band(1.0), 4);
        // Pure: not per-frame normalized — the SAME value always yields the SAME band.
        assert_eq!(biome_band(0.5), biome_band(0.5));
    }

    #[test]
    fn population_digit_floor_rule_is_biased_and_clamped() {
        // Exactly-zero population is BLANK (uninhabited).
        assert_eq!(population_digit(0.0, 100.0), None);
        assert_eq!(population_digit(-5.0, 100.0), None);
        // Any nonzero-but-tiny population reads 1 (never 0).
        assert_eq!(population_digit(1.0e-9, 100.0), Some(1));
        // floor(f*9)+1: f = 0.5 -> floor(4.5)+1 = 5.
        assert_eq!(population_digit(50.0, 100.0), Some(5));
        // At or above capacity reads 9.
        assert_eq!(population_digit(100.0, 100.0), Some(9));
        assert_eq!(population_digit(500.0, 100.0), Some(9));
        // A non-positive capacity collapses a present population to the minimum digit 1 (no panic).
        assert_eq!(population_digit(5.0, 0.0), Some(1));
        assert_eq!(population_digit(5.0, f64::NAN), Some(1));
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
