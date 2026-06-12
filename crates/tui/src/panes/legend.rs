//! The S-4 LEGEND — a pure fn producing the [`crate::compositor::FrameContent::legend`] lines, RECOMPUTED
//! from the current frame's ON-CANVAS glyphs each frame, in a FIXED CANONICAL ORDER (S-4).
//!
//! # Recompute from on-canvas glyphs (S-4)
//!
//! The legend explains the CURRENT phase's glyph alphabet, "recomputed from the current surface phase each
//! frame so it tracks phase changes mid-run", and "where the displayed map mixes phases it shall show all
//! glyphs currently on screen" (S-4). We honour this LITERALLY: [`build_legend`] scans the already-rendered
//! map lines (`crate::panes::map::render_map_pane`) for the SET of glyphs actually present, then keys ONLY
//! those — so a glyph absent from the canvas is absent from the legend, and the set is a pure function of
//! mirrored state + canvas size (byte-stable at a FIXED canvas, just like the map, S-4 / D-3).
//!
//! # Fixed canonical order (S-4)
//!
//! Entry ORDERING is FIXED — never discovery order. The canonical order is: the M-1 / M-4 / M-8 TERRAIN
//! alphabet (gas band, deep sea, sea, coast, plain, hill, peak — declaration order), then the M-3 biome
//! BANDS (color keys), then the overlay keys in the fixed declared order: civ territory / contested `#` /
//! nomad gray / the M-5a BOUNDARY glyphs / the M-6 fill-mode indicator. The boundary glyphs are keyed in
//! the mono / `<16-color` tiers (where color cannot distinguish territory, M-5a) — keyed by SHAPE there,
//! REUSING `crate::panes::territory::legend_boundary_glyphs` (the single source of truth).
//!
//! # 3 → 1 → 0 degrade under height pressure (L-7)
//!
//! The legend region collapses 3 → 1 → 0 rows in the FIXED degrade order (L-7, the rows handed out by
//! `crate::regions`). [`build_legend`] takes the available row count and folds the same canonical,
//! fixed-order entries into 3 rows (grouped), 1 row (a single packed key line), or 0 rows (dropped). It is
//! width-1-safe (G-5a): each keyed glyph is a vetted width-1 code point from the map alphabet.
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon (S-4, M-5a, M-1, L-7, G-5a, …); a
// module-scoped allow mirrors `crate::panes::map_overlay` and the crate-level allow in lib.rs.
#![allow(clippy::doc_markdown)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::color::ColorDepth;
use crate::panes::map_overlay::{CONTESTED, NOMAD};
use crate::panes::territory::{draw_boundary_in, is_boundary_glyph, legend_boundary_glyphs};
use crate::width::sanitize_fixed_cell;

/// The M-1 / M-4 / M-8 TERRAIN alphabet in canonical DECLARATION order, each paired with its label, so the
/// legend keys terrain glyphs in a FIXED order (S-4). The glyphs MIRROR
/// `ages_tellings::maps::terrain_glyph` (the single source of truth for the §4 base map): `≡` gas band,
/// `≈` deep sea, `~` sea, `░` coast, `·` plain, `△` hill, `▲` peak. Each is a vetted display-width-1
/// glyph (G-5a). (`·` is also the empty-record placeholder fill — labelled "plain" here is harmless: the
/// legend keys whatever shape is on the canvas, S-4.)
const TERRAIN_ALPHABET: [(char, &str); 7] = [
    ('≡', "gas band"),
    ('≈', "deep sea"),
    ('~', "sea"),
    ('░', "coast"),
    ('·', "plain"),
    ('△', "hill"),
    ('▲', "peak"),
];

/// The M-6 fill-mode indicator label (S-4): the `d` toggle (K-8) is reflected so the legend shows whether
/// the map is in DIGIT-fill or DENSITY mode. Display-only.
const FILL_MODE_DIGIT: &str = "fill: digit 1-9";
/// The DENSITY fill-mode label (S-4 / M-6) — the alternate of [`FILL_MODE_DIGIT`].
const FILL_MODE_DENSITY: &str = "fill: density";

/// The M-6 fill mode reflected by the legend (the K-8 `d` toggle, S-4 / M-6). DISPLAY-ONLY (G-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillMode {
    /// Default: per-cell population as a digit `1..=9` (M-6).
    Digit,
    /// Density mode: the terrain glyph shaded by fill (M-6).
    Density,
}

/// Build the S-4 legend lines for the legend region of `legend_rows` rows (L-7: 3 → 1 → 0), recomputed
/// from the glyphs ACTUALLY ON the canvas this frame.
///
/// `map_lines` is the rendered map region (`crate::panes::map::render_map_pane`): the legend keys ONLY the
/// glyphs present in it (S-4 "all glyphs currently on screen"). `depth` selects whether the M-5a BOUNDARY
/// glyphs are keyed (mono / `<16-color`, where they are the claimed-cell discriminator, M-5a / E-5).
/// `fill` reflects the K-8 fill-mode toggle (M-6).
///
/// Returns the lines for the legend region, in FIXED CANONICAL ORDER (S-4):
/// * `legend_rows >= 3` → up to 3 grouped rows (terrain / biome-bands / overlay keys);
/// * `legend_rows == 1` → ONE packed key line (the fixed-order entries joined);
/// * `legend_rows == 0` → no lines (the legend is dropped under height pressure, L-7).
///
/// Every emitted line is width-1-safe (G-5a) — sanitized through `crate::width::sanitize_fixed_cell`.
/// PURE / deterministic / total / no-panic (D-4).
#[must_use]
pub fn build_legend(
    map_lines: &[String],
    legend_rows: u16,
    depth: ColorDepth,
    fill: FillMode,
) -> Vec<String> {
    if legend_rows == 0 {
        return Vec::new(); // dropped under height pressure (L-7).
    }
    let on_canvas = on_canvas_glyphs(map_lines);
    let entries = canonical_entries(&on_canvas, depth, fill);
    if entries.is_empty() {
        return Vec::new(); // header-only / empty canvas — nothing to key (still a valid frame, M-9).
    }
    if legend_rows == 1 {
        return vec![pack_one_row(&entries)];
    }
    // regions.rs only ever emits a legend height of {3, 1, 0} (L-7), but `build_legend` is `pub`: GUARD
    // the unreachable 2-row case so a caller passing 2 (or a future 2-row rung) never bleeds a 3rd row
    // past the region — truncate the grouped rows to the region height.
    let mut rows = group_three_rows(&entries);
    rows.truncate(legend_rows as usize);
    rows
}

/// The SET of glyphs present in the rendered `map_lines` (S-4 on-canvas scan). A [`BTreeSet`] keeps the
/// membership test deterministic (no hash iteration); the canonical ORDER is imposed later by
/// [`canonical_entries`], NOT by this set. PURE / total.
fn on_canvas_glyphs(map_lines: &[String]) -> BTreeSet<char> {
    let mut set = BTreeSet::new();
    for line in map_lines {
        for c in line.chars() {
            set.insert(c);
        }
    }
    set
}

/// One keyed legend entry: a glyph (or a glyph group, for the boundary set) plus its label, in the order
/// it is emitted. The `glyphs` string holds the width-1 key glyph(s); `label` is free text.
struct Entry {
    glyphs: String,
    label: &'static str,
}

/// The FIXED CANONICAL list of legend entries for the glyphs ON the canvas (S-4): terrain alphabet (decl
/// order) → biome bands → civ / contested `#` / nomad gray / M-5a boundary glyphs / fill-mode indicator.
/// ONLY entries whose glyph is actually on the canvas are kept (S-4), EXCEPT the fill-mode indicator (a
/// mode key, always shown) and the M-5a boundary set (keyed whenever the tier draws it AND a boundary glyph
/// is on the canvas). PURE / deterministic.
fn canonical_entries(on_canvas: &BTreeSet<char>, depth: ColorDepth, fill: FillMode) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();

    // 1. TERRAIN alphabet (M-1 / M-4 / M-8) in declaration order — only glyphs on the canvas.
    for (g, label) in TERRAIN_ALPHABET {
        if on_canvas.contains(&g) {
            entries.push(Entry {
                glyphs: g.to_string(),
                label,
            });
        }
    }

    // 2. BIOME bands (M-3) — keyed when ANY vegetated terrain is on the canvas (the band is a COLOR ramp
    //    on the terrain glyph, so it is keyed as a span, not a distinct glyph). Shown only when color is
    //    available (in mono the band ramp collapses and carries no information, E-5).
    if depth != ColorDepth::Mono && has_any_terrain(on_canvas) {
        entries.push(Entry {
            glyphs: String::new(),
            label: "biome: dead..lush",
        });
    }

    // 3. OVERLAY keys, fixed declared order: civ / contested `#` / nomad gray / boundary / fill-mode.
    // 3a. Civ territory — keyed when a capital letter (A..=Z) or a population digit (1..=9) is on canvas.
    if on_canvas.iter().any(char::is_ascii_uppercase) {
        entries.push(Entry {
            glyphs: "A".to_string(),
            label: "civ capital",
        });
    }
    if on_canvas.iter().any(|c| ('1'..='9').contains(c)) {
        entries.push(Entry {
            glyphs: "5".to_string(),
            label: "pop 1-9",
        });
    }
    // 3b. Contested `#`.
    if on_canvas.contains(&CONTESTED) {
        entries.push(Entry {
            glyphs: CONTESTED.to_string(),
            label: "contested",
        });
    }
    // 3c. Nomad gray (M-7).
    if on_canvas.contains(&NOMAD) {
        entries.push(Entry {
            glyphs: NOMAD.to_string(),
            label: "nomad",
        });
    }
    // 3d. The M-5a territory BOUNDARY glyphs — keyed in the mono / <16-color tiers (the claimed-cell
    //     discriminator, M-5a) WHEN a boundary glyph is actually on the canvas. REUSE the single source of
    //     truth `territory::legend_boundary_glyphs` — never redefine the alphabet.
    if draw_boundary_in(depth) && on_canvas.iter().any(|c| is_boundary_glyph(*c)) {
        let glyphs: String = legend_boundary_glyphs().iter().collect();
        entries.push(Entry {
            glyphs,
            label: "territory",
        });
    }
    // 3e. The M-6 fill-mode indicator (the K-8 `d` toggle) — always shown (it is a MODE key, S-4).
    entries.push(Entry {
        glyphs: String::new(),
        label: match fill {
            FillMode::Digit => FILL_MODE_DIGIT,
            FillMode::Density => FILL_MODE_DENSITY,
        },
    });

    entries
}

/// Is any TERRAIN-alphabet glyph on the canvas (so a biome band could be keyed)? PURE / total.
fn has_any_terrain(on_canvas: &BTreeSet<char>) -> bool {
    TERRAIN_ALPHABET.iter().any(|(g, _)| on_canvas.contains(g))
}

/// Format one entry as a `glyph label` (or just `label` when the entry has no glyph, e.g. the biome ramp
/// or the fill-mode indicator). Width-1-safe by construction (the glyphs are vetted map-alphabet code
/// points). PURE.
fn format_entry(e: &Entry) -> String {
    if e.glyphs.is_empty() {
        e.label.to_string()
    } else {
        format!("{} {}", e.glyphs, e.label)
    }
}

/// Pack ALL canonical entries into ONE legend row (the L-7 collapsed-to-1 form), joined by `  ` so the
/// fixed-order keys read on a single line. Sanitized to width-1 (G-5a); the compositor hard-truncates an
/// over-wide row to the legend region width (L-8), so the packed line never bleeds. PURE.
fn pack_one_row(entries: &[Entry]) -> String {
    let mut row = String::new();
    for (i, e) in entries.iter().enumerate() {
        if i > 0 {
            row.push_str("  ");
        }
        // `write!` into a String is infallible; ignore the Result per the writeln/write discipline.
        let _ = write!(row, "{}", format_entry(e));
    }
    sanitize_fixed_cell(&row)
}

/// Group the canonical entries into THREE rows (the L-7 full legend): row 0 the TERRAIN alphabet, row 1
/// the BIOME band(s), row 2 the OVERLAY keys (civ / contested / nomad / boundary / fill-mode). Each entry
/// is classified by its position in the canonical list so the grouping is FIXED, not discovery-order
/// (S-4). Empty groups still emit an (empty) row so the region keeps its 3-row shape; the caller's region
/// is exactly `legend_rows` tall. Sanitized to width-1 (G-5a). PURE.
fn group_three_rows(entries: &[Entry]) -> Vec<String> {
    let mut terrain = String::new();
    let mut biome = String::new();
    let mut overlay = String::new();
    for e in entries {
        let target = if is_terrain_entry(e) {
            &mut terrain
        } else if e.label.starts_with("biome") {
            &mut biome
        } else {
            &mut overlay
        };
        if !target.is_empty() {
            target.push_str("  ");
        }
        let _ = write!(target, "{}", format_entry(e));
    }
    vec![
        sanitize_fixed_cell(&terrain),
        sanitize_fixed_cell(&biome),
        sanitize_fixed_cell(&overlay),
    ]
}

/// Is `e` a TERRAIN-alphabet entry (its single glyph is one of the M-1/M-4/M-8 terrain glyphs)? Used to
/// route an entry to the terrain row of the 3-row legend. PURE / total.
fn is_terrain_entry(e: &Entry) -> bool {
    let mut chars = e.glyphs.chars();
    match (chars.next(), chars.next()) {
        // Exactly one glyph, and it is a terrain glyph.
        (Some(g), None) => TERRAIN_ALPHABET.iter().any(|(t, _)| *t == g),
        _ => false,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::width::{str_width, validate_fixed_cell};

    /// A canvas with a representative mix of glyphs on screen (terrain + digit + nomad + boundary).
    fn mixed_canvas() -> Vec<String> {
        vec![
            "~~░·△▲".to_string(),           // terrain alphabet
            "5,#A".to_string(),             // digit, nomad, contested, capital
            "\u{2502}\u{2500}".to_string(), // two M-5a boundary glyphs
        ]
    }

    #[test]
    fn recomputes_only_glyphs_on_canvas() {
        // S-4: a glyph absent from the canvas is absent from the legend. A bare-sea canvas keys `~` but
        // NOT `▲` (no peak on screen).
        let sea = vec!["~~~~".to_string()];
        let lines = build_legend(&sea, 1, ColorDepth::TrueColor, FillMode::Digit);
        let joined = lines.join(" ");
        assert!(joined.contains('~'), "sea glyph must be keyed: {joined:?}");
        assert!(
            !joined.contains('▲'),
            "absent peak must NOT be keyed: {joined:?}"
        );
    }

    #[test]
    fn canonical_order_is_fixed_terrain_then_overlay() {
        // S-4: terrain alphabet precedes the overlay keys regardless of discovery order. Build a canvas
        // whose FIRST line is overlay glyphs and whose later line is terrain — the legend must still list
        // terrain first.
        let canvas = vec!["#5,".to_string(), "~△".to_string()];
        let one = build_legend(&canvas, 1, ColorDepth::TrueColor, FillMode::Digit);
        let line = &one[0];
        // `~` (terrain) appears before `#` (contested overlay) in the packed line.
        let pos_sea = line.find('~').expect("sea keyed");
        let pos_contested = line.find('#').expect("contested keyed");
        assert!(
            pos_sea < pos_contested,
            "terrain must precede overlay in canonical order: {line:?}"
        );
    }

    #[test]
    fn collapses_three_to_one_to_zero_under_height_pressure() {
        let canvas = mixed_canvas();
        // 3 rows: terrain / biome / overlay grouping.
        let three = build_legend(&canvas, 3, ColorDepth::TrueColor, FillMode::Digit);
        assert_eq!(three.len(), 3, "full legend is 3 grouped rows (L-7)");
        // 1 row: a single packed key line.
        let one = build_legend(&canvas, 1, ColorDepth::TrueColor, FillMode::Digit);
        assert_eq!(one.len(), 1, "collapsed legend is 1 packed row (L-7)");
        // 0 rows: dropped entirely.
        let zero = build_legend(&canvas, 0, ColorDepth::TrueColor, FillMode::Digit);
        assert!(
            zero.is_empty(),
            "legend drops to 0 rows under pressure (L-7)"
        );
    }

    #[test]
    fn boundary_glyphs_keyed_in_mono_not_in_truecolor() {
        // M-5a / S-4: the boundary glyphs are keyed as the claimed-cell discriminator in mono (color
        // unavailable), and the four permitted glyphs are exactly │ ─ ┼ ╌. In full color the boundary may
        // be suppressed, so the legend need not key it.
        let canvas = mixed_canvas();
        let mono = build_legend(&canvas, 1, ColorDepth::Mono, FillMode::Digit);
        let mono_line = &mono[0];
        for g in legend_boundary_glyphs() {
            assert!(
                mono_line.contains(g),
                "mono legend must key boundary glyph {g:?}: {mono_line:?}"
            );
        }
        // Truecolor: the boundary key is suppressed (color distinguishes territory).
        let tc = build_legend(&canvas, 1, ColorDepth::TrueColor, FillMode::Digit);
        let tc_line = &tc[0];
        assert!(
            legend_boundary_glyphs()
                .iter()
                .all(|g| !tc_line.contains(*g)),
            "truecolor legend may suppress the boundary key: {tc_line:?}"
        );
    }

    #[test]
    fn fill_mode_indicator_reflects_the_toggle() {
        let canvas = mixed_canvas();
        let digit = build_legend(&canvas, 1, ColorDepth::TrueColor, FillMode::Digit);
        assert!(
            digit[0].contains("digit"),
            "digit fill mode keyed: {:?}",
            digit[0]
        );
        let density = build_legend(&canvas, 1, ColorDepth::TrueColor, FillMode::Density);
        assert!(
            density[0].contains("density"),
            "density fill mode keyed: {:?}",
            density[0]
        );
    }

    #[test]
    fn every_legend_line_is_width1_safe() {
        // G-5a: every emitted line passes the fixed-cell validator (no width-2 / combining code point
        // straddles a cell). Sweep both the 3-row and 1-row forms across tiers.
        let canvas = mixed_canvas();
        for rows in [3u16, 1] {
            for depth in [ColorDepth::Mono, ColorDepth::Ansi16, ColorDepth::TrueColor] {
                let lines = build_legend(&canvas, rows, depth, FillMode::Digit);
                for line in &lines {
                    validate_fixed_cell(line)
                        .unwrap_or_else(|e| panic!("non-width-1 legend glyph {e:?} in {line:?}"));
                    assert_eq!(str_width(line), line.chars().count());
                }
            }
        }
    }

    #[test]
    fn empty_canvas_keys_nothing_but_does_not_panic() {
        // An all-placeholder (·) header-only canvas keys the `·` terrain glyph (it IS on the canvas) but
        // never panics; an utterly empty canvas yields no lines.
        let empty: Vec<String> = Vec::new();
        let lines = build_legend(&empty, 3, ColorDepth::TrueColor, FillMode::Digit);
        // No on-canvas glyphs → only the always-on fill-mode indicator survives (overlay row), terrain &
        // biome rows are empty. The function must not panic and the rows are width-1.
        for line in &lines {
            validate_fixed_cell(line).expect("empty-canvas legend must stay width-1");
        }
    }

    #[test]
    fn legend_is_byte_stable_for_identical_inputs() {
        // S-4 / D-3: a fixed (canvas, rows, depth, fill) yields a fixed legend (byte-stable re-render).
        let canvas = mixed_canvas();
        let a = build_legend(&canvas, 3, ColorDepth::Mono, FillMode::Digit);
        let b = build_legend(&canvas, 3, ColorDepth::Mono, FillMode::Digit);
        assert_eq!(a, b);
    }
}
