//! The World-tab MAP OVERLAY (M8.3 — M-5a / M-6 / M-7): the per-cell composition-precedence resolver
//! that layers civ territory / influence onto the base terrain.
//!
//! # What this owns
//!
//! [`render_map_pane`](crate::panes::map::render_map_pane) blits the BYTE-IDENTICAL base terrain via the
//! shared [`ages_tellings::maps`] projection (M-1a / R-2). THIS module owns the M-6 OVERLAY PRECEDENCE
//! — the rule that decides, for one cell, which single width-1 glyph wins when territory, a capital, a
//! contested marker, a population digit, nomad presence, and bare terrain all contend. The precedence
//! is computed PURELY from the [`ages_tellings::feed_read`] DTOs ([`OverlayCell`]); it does NOT extend
//! the shared `ages_tellings::maps` crate (see the report's "extend maps.rs?" flag — we did NOT need
//! to).
//!
//! # The M-6 precedence (highest wins), every combination a single width-1 glyph (G-5a)
//!
//! 1. CONTESTED — a cell claimed by more than one civ renders [`CONTESTED`] (`#`), top precedence so a
//!    disputed cell is never mistaken for a settled one (M-5 / M-6).
//! 2. CAPITAL — a civ's capital cell renders the civ's UPPERCASE capital letter (M-5), anchoring the
//!    interior of the territory.
//! 3. TERRITORY BOUNDARY — a claimed cell on the EDGE of its civ's territory (bordering a
//!    differently-owned, nomad, or unclaimed cell) renders a FIXED width-1 mono boundary glyph from the
//!    [`M5A_BOUNDARY`] micro-alphabet (`│ ─ ┼ ╌`, M-5a) so claimed territory survives mono / digit-fill
//!    mode with all color stripped.
//! 4. POPULATION DIGIT — a claimed INTERIOR cell renders its M-6 population digit (`1..=9`, the
//!    [`crate::panes::map::population_digit`] floor rule); a blank (uninhabited) claimed interior falls
//!    through to terrain.
//! 5. NOMAD — a pre-civ / no-flag cell with nomad presence renders the neutral [`NOMAD`] glyph (M-7),
//!    distinct from civ territory and the vegetation palette.
//! 6. TERRAIN — otherwise the base terrain glyph shows through (no overlay).
//!
//! The civ COLOR is a SEPARATE, display-only channel (M-5); this resolver returns the NON-COLOR glyph
//! so the discriminator survives mono and the digit-fill mode (M-5a / E-5). Styling lands with the
//! panes in a later task — here we resolve the glyph only.
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon this module documents against
// (M-5a, M-6, M-7, G-5a, E-5, …); a module-scoped allow is cleaner than backticking every ID
// (LEARNINGS §D, mirroring crates/tellings/src/maps.rs and the crate-level allow in lib.rs).
#![allow(clippy::doc_markdown)]

use ages_tellings::feed_read::{EventView, PerCellMapRenderView, RecordView, RenderStateView};

use crate::panes::map::population_digit;
use crate::width::sanitize_fixed_cell;

/// The contested-cell marker (M-5 / M-6): a cell claimed by more than one civ renders `#` (width-1).
pub const CONTESTED: char = '#';

/// The neutral nomad glyph (M-7): pre-civ / no-flag roaming presence, rendered in dim neutral gray (the
/// COLOR is applied by the styling pass; here it is the width-1 glyph only). `,` reads as a sparse,
/// unclaimed scatter distinct from civ territory and the vegetation palette.
pub const NOMAD: char = ',';

/// The M-5a FIXED width-1 mono territory-boundary micro-alphabet — the ONLY permitted boundary glyphs
/// (REQUIREMENTS M-5a): `│` (U+2502), `─` (U+2500), `┼` (U+253C), `╌` (U+254C). No impl may substitute
/// other box-rule / hatch code points, so boundary rendering is width-safe and identical across impls.
/// The boundary GLYPH chosen for a given edge geometry is deterministic (see [`boundary_glyph`]).
pub const M5A_BOUNDARY: [char; 4] = ['\u{2502}', '\u{2500}', '\u{253C}', '\u{254C}'];

/// The per-cell facts the M-6 overlay precedence resolves over — a READ-ONLY projection of the feed
/// DTOs for ONE cell. PURE input: no clock / RNG / world mutation (G-1 / D-3).
// `struct_excessive_bools`: a flat read-only per-cell facts record (one independent boolean per
// M-5/M-6 overlay predicate), not a state machine — separate bools read clearer than a bitflag here.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayCell {
    /// `true` when MORE THAN ONE civ claims this cell (contested, M-5 / M-6).
    pub contested: bool,
    /// `true` when this cell is a civ CAPITAL (M-5); [`Self::capital_letter`] is its glyph.
    pub is_capital: bool,
    /// The capital's uppercase letter (M-5), valid only when [`Self::is_capital`]. The byte is vetted
    /// to `A..=Z` by [`Self::capital_letter`]; a non-letter is repaired to a width-1 fallback.
    pub capital_letter: char,
    /// `true` when this claimed cell lies on its civ's territory EDGE (borders a differently-owned,
    /// nomad, or unclaimed cell — M-5a), so it renders a mono boundary glyph.
    pub on_boundary: bool,
    /// A deterministic boundary-geometry selector (`0..` ) indexing [`M5A_BOUNDARY`] (M-5a). Only
    /// meaningful when [`Self::on_boundary`].
    pub boundary_kind: u8,
    /// `true` when a civ holds influence in this cell (claimed interior or boundary).
    pub claimed: bool,
    /// `true` when nomad (pre-civ, no-flag) presence is in this cell (M-7).
    pub nomad: bool,
    /// The cell's standing population (M-6 digit numerator).
    pub population: f64,
    /// The cell's OWN carrying capacity (M-6 digit denominator).
    pub carrying_capacity: f64,
}

impl OverlayCell {
    /// The civ capital letter as a VETTED width-1 uppercase glyph (M-5). A `capital_letter` outside
    /// `A..=Z` is repaired so the fixed-cell grid never misaligns (G-5a).
    #[must_use]
    pub fn capital_letter(self) -> char {
        if self.capital_letter.is_ascii_uppercase() {
            self.capital_letter
        } else {
            // A non-letter capital is a data anomaly; the width-1 fallback keeps the grid aligned.
            crate::width::FIXED_CELL_FALLBACK
        }
    }
}

/// The deterministic M-5a boundary glyph for a cell's boundary geometry (`boundary_kind`). PURE / total:
/// indexes the FIXED [`M5A_BOUNDARY`] micro-alphabet by `kind mod 4`, so it is ALWAYS one of the four
/// permitted glyphs and never panics (M-5a width-safety).
#[must_use]
pub fn boundary_glyph(boundary_kind: u8) -> char {
    // `% 4` is always a valid index into the 4-glyph array — no bounds risk, no unwrap.
    M5A_BOUNDARY[(boundary_kind % 4) as usize]
}

/// Resolve the SINGLE width-1 overlay glyph for one cell by the M-6 composition precedence, or `None`
/// when no overlay applies and the base terrain shows through (M-9: terrain + biome only).
///
/// Precedence (highest first): contested `#` > capital letter > M-5a mono boundary > M-6 population
/// digit (claimed interior) > nomad gray > terrain (None). PURE / deterministic / total (no panic): the
/// returned glyph is always display-width-1 (the capital is vetted; the boundary is from the FIXED
/// micro-alphabet; the digit is `1..=9`; the markers are ASCII).
#[must_use]
pub fn overlay_glyph(cell: OverlayCell) -> Option<char> {
    // 1. Contested — top precedence (M-5 / M-6).
    if cell.contested {
        return Some(CONTESTED);
    }
    // 2. Capital letter anchors the interior (M-5).
    if cell.is_capital {
        return Some(cell.capital_letter());
    }
    // 3 & 4 apply only to a CLAIMED cell (a civ holds influence here).
    if cell.claimed {
        // 3. Territory boundary (M-5a) — a claimed EDGE cell shows the mono boundary glyph so claimed
        //    territory survives mono / digit-fill with all color stripped.
        if cell.on_boundary {
            return Some(boundary_glyph(cell.boundary_kind));
        }
        // 4. Claimed INTERIOR — the M-6 population digit (BLANK falls through to terrain).
        if let Some(d) = population_digit(cell.population, cell.carrying_capacity) {
            // `d` is 1..=9 by population_digit's clamp; map it to its ASCII digit char (width-1).
            return Some(digit_char(d));
        }
        return None; // claimed but uninhabited interior — terrain shows through.
    }
    // 5. Nomad presence (M-7) — pre-civ, unclaimed roaming.
    if cell.nomad {
        return Some(NOMAD);
    }
    // 6. Terrain (no overlay).
    None
}

/// The ASCII digit char for `d` in `1..=9` (the M-6 population digit), clamped to that range so the
/// result is ALWAYS one width-1 ASCII digit — total / no-panic.
#[must_use]
fn digit_char(d: u8) -> char {
    // Clamp into 1..=9 then map to its ASCII code point: b'0' + d is in b'1'..=b'9' — in range.
    let d = d.clamp(1, 9);
    (b'0' + d) as char
}

/// Resolve the overlay glyph for EVERY cell of a record's LAST committed keyframe (the re-render
/// anchor), in stable cell-index order, building each [`OverlayCell`] from the per-cell feed fields.
///
/// Returns one `Option<char>` per cell (`None` = terrain shows through). PURE / deterministic / total:
/// reads the feed DTOs READ-ONLY (G-1), visits cells in index order (no hash iteration), and never
/// panics on a short / mismatched per-cell vector (missing fields default to the no-overlay case).
///
/// NOTE on byte-identity: the BASE terrain blit (the byte-identical layer, M-1a / R-2) is produced by
/// [`crate::panes::map::render_map_pane`] via the shared projection. This overlay is the SEPARATE M-6
/// precedence layer; a caller composes the two PER GLYPH CELL (overlay wins where `Some`). The overlay
/// itself is deterministic, so the composed result is byte-stable for an identical (record, canvas).
#[must_use]
pub fn overlay_glyphs(record: &RecordView) -> Vec<Option<char>> {
    let Some(state) = last_keyframe_state(record) else {
        return Vec::new(); // empty / header-only record (D-4(e)) — no overlay; placeholder fill shows.
    };
    let map = &state.map;
    let n = map.influence_peak.len();
    let mut out = Vec::with_capacity(n);
    for cell in 0..n {
        out.push(overlay_glyph(overlay_cell_at(map, cell)));
    }
    out
}

/// Build the [`OverlayCell`] for cell index `cell` from the per-cell feed fields (M-6 / M-7 / M-5a).
///
/// The feed carries `influence_peak` (`0` = unclaimed), `population`, and `carrying_capacity` per cell.
/// From those we DERIVE the overlay facts deterministically: a cell with a nonzero `influence_peak` is
/// CLAIMED; a claimed cell whose claimed-neighbour set differs marks a BOUNDARY (M-5a edge); a cell that
/// is unclaimed but carries standing population reads as NOMAD presence (pre-civ roaming, M-7). The
/// contested / capital facts are not yet carried as DISTINCT per-cell feed fields, so they default off
/// here (the precedence honours them when a richer feed surfaces them — see the report's non-public
/// need note). Total / no-panic: out-of-range indices default to the no-overlay case.
fn overlay_cell_at(map: &PerCellMapRenderView, cell: usize) -> OverlayCell {
    let peak = map.influence_peak.get(cell).copied().unwrap_or(0);
    let claimed = peak != 0;
    let population = map.population.get(cell).copied().unwrap_or(0.0);
    let carrying_capacity = map.carrying_capacity.get(cell).copied().unwrap_or(0.0);
    // A claimed cell is on the M-5a boundary when an orthogonal-in-index neighbour is owned by a
    // DIFFERENT civ (or is unclaimed) — a deterministic edge test over the stable cell order. (The feed
    // is a 1-D SoA; we use index adjacency as the deterministic neighbour proxy until a cell-adjacency
    // field is surfaced — see the report's non-public need.)
    let on_boundary = claimed && cell_is_on_boundary(map, cell, peak);
    // The boundary geometry selector: a deterministic function of the cell index so the chosen glyph is
    // stable per cell (M-5a). It indexes the FIXED 4-glyph micro-alphabet. `cell % 4` is in `0..=3`, so
    // the narrowing to `u8` is always lossless (the fallback keeps it total / no-panic).
    let boundary_kind = u8::try_from(cell % M5A_BOUNDARY.len()).unwrap_or(0);
    // NOMAD: unclaimed but carrying standing population reads as pre-civ roaming presence (M-7).
    let nomad = !claimed && population > 0.0;
    OverlayCell {
        contested: false,
        is_capital: false,
        capital_letter: ' ',
        on_boundary,
        boundary_kind,
        claimed,
        nomad,
        population,
        carrying_capacity,
    }
}

/// Is the claimed cell `cell` (owned by `peak`) on its civ's territory EDGE (M-5a)? True when an
/// index-adjacent neighbour is owned by a DIFFERENT civ or is unclaimed. Deterministic / total: missing
/// neighbours (the grid ends) count as a differently-owned border (an edge cell is a boundary).
fn cell_is_on_boundary(map: &PerCellMapRenderView, cell: usize, peak: u8) -> bool {
    let same = |idx: usize| map.influence_peak.get(idx).copied() == Some(peak);
    // Left / right index neighbours; the grid boundary (no neighbour) is itself an edge.
    let left_same = cell.checked_sub(1).is_some_and(same);
    let right_same = same(cell + 1);
    !(left_same && right_same)
}

/// The LAST committed keyframe's render-state, if any (file order preserved by the reader). Mirrors the
/// shared `ages_tellings::maps` keyframe selection so the overlay reads the SAME anchor the base blit
/// does (M-1a / R-2 agreement).
fn last_keyframe_state(record: &RecordView) -> Option<&RenderStateView> {
    record.events.iter().rev().find_map(|e| match e {
        EventView::Keyframe { render_state, .. } => Some(render_state),
        _ => None,
    })
}

/// Composite an overlay over a base terrain LINE at glyph-cell granularity (M-6): for each glyph cell,
/// the overlay glyph WINS where present, else the base terrain glyph shows through. The result is
/// sanitized to width-1 (G-5a) so the composed line is grid-safe.
///
/// `overlay` holds one `Option<char>` per glyph cell of the line, in column order; a shorter overlay
/// leaves the remaining base cells unchanged (total / no-panic). PURE / deterministic.
#[must_use]
pub fn composite_line(base: &str, overlay: &[Option<char>]) -> String {
    let mut out = String::with_capacity(base.len());
    for (col, base_glyph) in base.chars().enumerate() {
        match overlay.get(col).copied().flatten() {
            Some(g) => out.push(g),
            None => out.push(base_glyph),
        }
    }
    sanitize_fixed_cell(&out)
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
    use ages_tellings::feed_read::parse_record;

    /// A real record via the ages-cli run seam (a dependency of tui).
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

    /// A base [`OverlayCell`] (unclaimed, no overlay) callers tweak field-by-field.
    fn cell() -> OverlayCell {
        OverlayCell {
            contested: false,
            is_capital: false,
            capital_letter: ' ',
            on_boundary: false,
            boundary_kind: 0,
            claimed: false,
            nomad: false,
            population: 0.0,
            carrying_capacity: 0.0,
        }
    }

    #[test]
    fn precedence_contested_beats_everything() {
        let c = OverlayCell {
            contested: true,
            is_capital: true,
            capital_letter: 'A',
            on_boundary: true,
            claimed: true,
            nomad: true,
            population: 50.0,
            carrying_capacity: 100.0,
            ..cell()
        };
        assert_eq!(overlay_glyph(c), Some(CONTESTED));
    }

    #[test]
    fn precedence_capital_beats_boundary_and_digit() {
        let c = OverlayCell {
            is_capital: true,
            capital_letter: 'B',
            on_boundary: true,
            claimed: true,
            population: 50.0,
            carrying_capacity: 100.0,
            ..cell()
        };
        assert_eq!(overlay_glyph(c), Some('B'));
        // A non-uppercase capital is repaired to the width-1 fallback (G-5a).
        let bad = OverlayCell {
            is_capital: true,
            capital_letter: '中',
            ..cell()
        };
        assert_eq!(overlay_glyph(bad), Some(crate::width::FIXED_CELL_FALLBACK));
    }

    #[test]
    fn precedence_boundary_then_digit_then_terrain_for_claimed() {
        // Boundary wins for a claimed edge cell — and it is one of the FIXED M-5a glyphs.
        let edge = OverlayCell {
            claimed: true,
            on_boundary: true,
            boundary_kind: 2,
            population: 50.0,
            carrying_capacity: 100.0,
            ..cell()
        };
        let g = overlay_glyph(edge).unwrap();
        assert!(
            M5A_BOUNDARY.contains(&g),
            "boundary glyph must be from M5A_BOUNDARY"
        );
        assert_eq!(g, '\u{253C}'); // kind 2 -> ┼
                                   // Claimed interior with population -> the M-6 digit.
        let interior = OverlayCell {
            claimed: true,
            population: 50.0,
            carrying_capacity: 100.0,
            ..cell()
        };
        assert_eq!(overlay_glyph(interior), Some('5')); // floor(0.5*9)+1 = 5
                                                        // Claimed but uninhabited interior -> terrain (None).
        let empty = OverlayCell {
            claimed: true,
            population: 0.0,
            carrying_capacity: 100.0,
            ..cell()
        };
        assert_eq!(overlay_glyph(empty), None);
    }

    #[test]
    fn precedence_nomad_then_terrain_for_unclaimed() {
        let nomad = OverlayCell {
            nomad: true,
            ..cell()
        };
        assert_eq!(overlay_glyph(nomad), Some(NOMAD));
        // Unclaimed, no nomad -> terrain (None).
        assert_eq!(overlay_glyph(cell()), None);
    }

    #[test]
    fn boundary_glyph_is_always_one_of_the_fixed_four() {
        // Every kind (including past the alphabet length) maps into the FIXED 4-glyph micro-alphabet.
        for k in 0u8..=255 {
            let g = boundary_glyph(k);
            assert!(
                M5A_BOUNDARY.contains(&g),
                "kind {k} produced {g:?} outside M5A_BOUNDARY"
            );
            assert_eq!(
                crate::width::char_width(g),
                Some(1),
                "boundary glyph must be width-1"
            );
        }
    }

    #[test]
    fn every_overlay_glyph_is_width1() {
        // Sweep the precedence arms: every produced overlay glyph is display-width-1 (G-5a / M-8).
        let cases = [
            OverlayCell {
                contested: true,
                ..cell()
            },
            OverlayCell {
                is_capital: true,
                capital_letter: 'Z',
                ..cell()
            },
            OverlayCell {
                claimed: true,
                on_boundary: true,
                boundary_kind: 3,
                ..cell()
            },
            OverlayCell {
                claimed: true,
                population: 10.0,
                carrying_capacity: 10.0,
                ..cell()
            },
            OverlayCell {
                nomad: true,
                ..cell()
            },
        ];
        for c in cases {
            if let Some(g) = overlay_glyph(c) {
                assert_eq!(crate::width::char_width(g), Some(1), "{g:?} not width-1");
            }
        }
    }

    #[test]
    fn overlay_glyphs_real_record_is_deterministic_and_width1() {
        let rec = real_record();
        let a = overlay_glyphs(&rec);
        let b = overlay_glyphs(&rec);
        assert_eq!(a, b, "overlay must be byte-stable for an identical record");
        for g in a.into_iter().flatten() {
            assert_eq!(
                crate::width::char_width(g),
                Some(1),
                "overlay glyph {g:?} not width-1"
            );
        }
    }

    #[test]
    fn overlay_glyphs_empty_record_is_empty() {
        let rec = RecordView {
            header: real_record().header,
            events: vec![],
        };
        assert!(
            overlay_glyphs(&rec).is_empty(),
            "header-only record has no overlay"
        );
    }

    #[test]
    fn composite_overlays_win_and_stays_width1() {
        // Base terrain "....."; overlay puts a digit at col 1 and a boundary at col 3.
        let base = ".....";
        let overlay = vec![None, Some('5'), None, Some('\u{2502}'), None];
        let out = composite_line(base, &overlay);
        assert_eq!(out, ".5.\u{2502}.");
        validate_fixed_cell(&out).expect("composited line must be width-1");
        assert_eq!(str_width(&out), out.chars().count());
        // A shorter overlay leaves trailing base cells unchanged (no panic).
        assert_eq!(composite_line("abcd", &[Some('#')]), "#bcd");
    }
}
