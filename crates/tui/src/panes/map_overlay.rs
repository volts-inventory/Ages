//! The World-tab MAP OVERLAY (M8.3 — M-5a / M-6 / M-7): the per-cell composition-precedence resolver
//! that layers civ territory / influence onto the §4 base world map.
//!
//! # What this owns
//!
//! [`render_map_pane`](crate::panes::map::render_map_pane) blits the BYTE-IDENTICAL §4 BASE map via the
//! shared [`ages_tellings::maps::build_world_map`] / [`ages_tellings::maps::render_world_map`] renderer
//! (M-1a / R-2). THIS module owns the M-6 OVERLAY PRECEDENCE — the rule that decides, for one CANVAS
//! cell, which single width-1 glyph wins when territory, a capital, a contested marker, a population
//! digit, nomad presence, and the bare terrain all contend. The precedence is computed PURELY from the
//! shared [`ages_tellings::maps::WorldMapCell`] base grid plus the per-cell feed DTOs
//! ([`OverlayCell`]); it does NOT extend the shared `ages_tellings::maps` crate.
//!
//! # TRUE geographic boundaries (M-5a)
//!
//! The M-5a territory boundary is now a TRUE GEOGRAPHIC adjacency test, NOT the old 1-D index proxy. The
//! base grid surfaces each canvas cell's representative sim cell as
//! [`WorldMapCell::owner_cell`](ages_tellings::maps::WorldMapCell::owner_cell); this module RECONSTRUCTS
//! the equal-area [`ages_grid::Grid`] from the record HEADER (`n_cells`, `planet_radius` — the SAME pure
//! reconstruction `build_world_map` does) and calls [`ages_grid::Grid::neighbors`] to find a cell's TRUE
//! geographic neighbours. A claimed canvas cell whose owner sim cell has a geographic neighbour owned by
//! a DIFFERENT civ (or unclaimed) is on the boundary (M-5a).
//!
//! # The M-6 precedence (highest wins), every combination a single width-1 glyph (G-5a)
//!
//! 1. CONTESTED — a cell claimed by more than one civ renders [`CONTESTED`] (`#`), top precedence so a
//!    disputed cell is never mistaken for a settled one (M-5 / M-6).
//! 2. CAPITAL — a civ's capital cell renders the civ's UPPERCASE capital letter (M-5), anchoring the
//!    interior of the territory.
//! 3. TERRITORY BOUNDARY — a claimed cell on the GEOGRAPHIC EDGE of its civ's territory (a grid neighbour
//!    is differently-owned / unclaimed — M-5a) renders a FIXED width-1 mono boundary glyph from the
//!    [`M5A_BOUNDARY`] micro-alphabet (`│ ─ ┼ ╌`) so claimed territory survives mono / digit-fill mode
//!    with all color stripped.
//! 4. POPULATION DIGIT — a claimed INTERIOR cell renders its M-6 population digit (`1..=9`, the shared
//!    [`ages_tellings::maps::population_digit`] floor rule); a blank (uninhabited) claimed interior falls
//!    through to terrain.
//! 5. NOMAD — a pre-civ / no-flag cell with nomad presence renders the neutral [`NOMAD`] glyph (M-7),
//!    distinct from civ territory and the vegetation palette.
//! 6. TERRAIN — otherwise the §4 base terrain glyph shows through (no overlay).
//!
//! The civ COLOR is a SEPARATE, display-only channel (M-5); this resolver returns the NON-COLOR glyph so
//! the discriminator survives mono and the digit-fill mode (M-5a / E-5). Styling lands with the panes in
//! a later task — here we resolve the glyph only. Contested / capital are not yet carried as DISTINCT
//! per-cell feed fields, so they default OFF (the precedence honours them when a richer feed surfaces
//! them — a smaller follow-up, NOT this task).
//
// `doc_markdown` (pedantic) fires on the dense REQUIREMENTS jargon this module documents against
// (M-5a, M-6, M-7, G-5a, E-5, …); a module-scoped allow is cleaner than backticking every ID
// (LEARNINGS §D, mirroring crates/tellings/src/maps.rs and the crate-level allow in lib.rs).
#![allow(clippy::doc_markdown)]

use ages_grid::Grid;
use ages_tellings::feed_read::{EventView, PerCellMapRenderView, RecordView, RenderStateView};
use ages_tellings::maps::{population_digit, WorldMapGrid};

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
/// DTOs for ONE canvas cell. PURE input: no clock / RNG / world mutation (G-1 / D-3).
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
    /// `true` when this claimed cell lies on its civ's territory EDGE — a TRUE GEOGRAPHIC neighbour
    /// (`grid.neighbors`) is differently-owned, nomad, or unclaimed (M-5a) — so it renders a mono
    /// boundary glyph.
    pub on_boundary: bool,
    /// A deterministic boundary-geometry selector (`0..`) indexing [`M5A_BOUNDARY`] (M-5a). Only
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
/// when no overlay applies and the §4 base terrain shows through (M-9: terrain + biome only).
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

/// Resolve the overlay glyph for EVERY CANVAS cell of the §4 base world map `grid` (built by
/// [`ages_tellings::maps::build_world_map`] over the SAME `(record, viewport)` the base blit used).
///
/// Returns one `Option<char>` per CANVAS cell in row-major order (`None` = the §4 base terrain shows
/// through), aligned 1:1 with `grid.cells` and so with the rendered map columns. Each canvas cell's
/// representative sim cell is read from [`WorldMapCell::owner_cell`](ages_tellings::maps::WorldMapCell::owner_cell);
/// the M-5a boundary test uses the TRUE geographic neighbours from the reconstructed [`Grid`]
/// (`grid.neighbors(owner_cell)`), NOT the old 1-D index proxy.
///
/// PURE / deterministic / total: reads the feed DTOs READ-ONLY (G-1), reconstructs the grid
/// deterministically from the header, visits canvas cells in row-major order (no hash iteration), and
/// never panics (out-of-range indices / missing fields default to the no-overlay case).
#[must_use]
pub fn overlay_glyphs(record: &RecordView, base: &WorldMapGrid) -> Vec<Option<char>> {
    let Some(state) = last_keyframe_state(record) else {
        return vec![None; base.cells.len()]; // empty / header-only — no overlay; placeholder shows.
    };
    // Reconstruct the SAME equal-area grid build_world_map used (pure fn of the header — no feed change).
    let grid = Grid::new(record.header.n_cells as usize, record.header.planet_radius);
    let map = &state.map;
    base.cells
        .iter()
        .map(|canvas| match canvas.owner_cell {
            Some(owner) => overlay_glyph(overlay_cell_at(&grid, map, owner)),
            None => None, // unmapped canvas cell — the M-9 fill shows, never an overlay.
        })
        .collect()
}

/// Build the [`OverlayCell`] for the sim cell `owner` (the canvas cell's representative) from the
/// per-cell feed fields (M-6 / M-7 / M-5a), using `grid.neighbors(owner)` for the TRUE geographic
/// boundary test.
///
/// The feed carries `influence_peak` (`0` = unclaimed), `population`, and `carrying_capacity` per cell.
/// From those we DERIVE the overlay facts deterministically: a cell with a nonzero `influence_peak` is
/// CLAIMED; a claimed cell with a GEOGRAPHIC neighbour owned by a DIFFERENT civ (or unclaimed) marks a
/// BOUNDARY (M-5a edge, `grid.neighbors`); a cell that is unclaimed but carries standing population reads
/// as NOMAD presence (pre-civ roaming, M-7). Contested / capital are not yet distinct per-cell feed
/// fields, so they default off. Total / no-panic: out-of-range indices default to the no-overlay case.
fn overlay_cell_at(grid: &Grid, map: &PerCellMapRenderView, owner: u32) -> OverlayCell {
    let idx = owner as usize;
    let peak = map.influence_peak.get(idx).copied().unwrap_or(0);
    let claimed = peak != 0;
    let population = map.population.get(idx).copied().unwrap_or(0.0);
    let carrying_capacity = map.carrying_capacity.get(idx).copied().unwrap_or(0.0);
    // M-5a TRUE geographic boundary: a claimed cell is on the edge when a GRID neighbour (true adjacency,
    // not the 1-D index proxy) is owned by a DIFFERENT civ or is unclaimed.
    let on_boundary = claimed && cell_is_on_boundary(grid, map, owner, peak);
    // The boundary geometry selector: a deterministic function of the owner sim-cell index so the chosen
    // glyph is stable per cell (M-5a). `owner % 4` is in `0..=3`, so the narrowing to `u8` is lossless.
    let boundary_kind = u8::try_from(idx % M5A_BOUNDARY.len()).unwrap_or(0);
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

/// Is the claimed cell `cell` (owned by `peak`) on its civ's GEOGRAPHIC territory EDGE (M-5a)? True when
/// any TRUE geographic neighbour (`grid.neighbors`) is owned by a DIFFERENT civ or is unclaimed.
/// Deterministic / total: an out-of-range / fieldless neighbour reads as unclaimed (a differently-owned
/// border), so an edge cell is a boundary; never panics.
fn cell_is_on_boundary(grid: &Grid, map: &PerCellMapRenderView, cell: u32, peak: u8) -> bool {
    let neighbors = grid.neighbors(cell);
    // A pole / fully-surrounded cell still has neighbours; a cell with NONE (degenerate grid) reads as a
    // boundary (no same-civ neighbour to anchor an interior).
    if neighbors.is_empty() {
        return true;
    }
    neighbors.iter().any(|&n| {
        // A neighbour owned by the SAME civ keeps the interior; a different / unclaimed owner is an edge.
        map.influence_peak.get(n as usize).copied().unwrap_or(0) != peak
    })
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

/// Composite an overlay over a §4 base terrain LINE at glyph-cell granularity (M-6): for each glyph cell,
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
    clippy::float_cmp,
    // Test cell counts are tiny literals; the `n as u32` view-builders cannot truncate.
    clippy::cast_possible_truncation
)]
mod tests {
    use super::*;
    use crate::width::{str_width, validate_fixed_cell};
    use ages_tellings::feed_read::{
        parse_record, AtmosphereRenderView, CellBiosphereRenderView, GlobalRenderView, HeaderView,
        PlanetCardView, RenderStateView,
    };
    use ages_tellings::maps::{build_world_map, MapViewport};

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

    /// A record whose single keyframe carries a per-cell `influence_peak` (the M-5a boundary source) plus
    /// land + capacity so cells render. `n_cells` is set on the header so the grid reconstructs.
    fn record_with_territory(influence_peak: Vec<u8>) -> RecordView {
        let n = influence_peak.len();
        let map = PerCellMapRenderView {
            surface_temp: vec![288.0; n],
            albedo: vec![],
            pressure: vec![],
            sea_level: vec![0.0; n],
            continental_area: vec![0.5; n],
            radiation_dose: vec![],
            mineral_stocks: vec![],
            nutrient: vec![],
            gpp: vec![],
            population: vec![0.0; n],
            carrying_capacity: vec![1.0; n],
            influence_peak,
            mortality: vec![],
        };
        let state = RenderStateView {
            global: global(n as u32),
            map,
            biosphere: Vec::<CellBiosphereRenderView>::new(),
            civs: vec![],
            standing_relations: vec![],
            knowledge: vec![],
            figures: vec![],
        };
        RecordView {
            header: header(n as u32),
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
        let base = build_world_map(&rec, MapViewport::default());
        let a = overlay_glyphs(&rec, &base);
        let b = overlay_glyphs(&rec, &base);
        assert_eq!(a, b, "overlay must be byte-stable for an identical record");
        // One overlay slot per CANVAS cell (aligned with the base grid).
        assert_eq!(a.len(), base.cells.len());
        for g in a.into_iter().flatten() {
            assert_eq!(
                crate::width::char_width(g),
                Some(1),
                "overlay glyph {g:?} not width-1"
            );
        }
    }

    #[test]
    fn overlay_glyphs_empty_record_is_all_none() {
        let rec = RecordView {
            header: real_record().header,
            events: vec![],
        };
        let base = build_world_map(&rec, MapViewport::default());
        let overlay = overlay_glyphs(&rec, &base);
        assert_eq!(overlay.len(), base.cells.len());
        assert!(
            overlay.iter().all(Option::is_none),
            "header-only record has no overlay"
        );
    }

    #[test]
    fn geographic_boundary_uses_grid_neighbors_two_civs() {
        // A multi-cell world split between two civs (peak 1 vs 2) on geographic borders MUST surface a
        // boundary glyph from the M-5a micro-alphabet via grid.neighbors — NOT the old 1-D index proxy.
        // 16 cells: first half civ 1, second half civ 2. The equal-area grid puts band neighbours across
        // the divide, so SOME cell has a differently-owned geographic neighbour → a boundary.
        let mut peak = vec![1u8; 16];
        for p in peak.iter_mut().skip(8) {
            *p = 2;
        }
        let rec = record_with_territory(peak);
        let base = build_world_map(
            &rec,
            MapViewport {
                width: 16,
                height: 8,
            },
        );
        let overlay = overlay_glyphs(&rec, &base);
        assert!(
            overlay.iter().flatten().any(|g| M5A_BOUNDARY.contains(g)),
            "two civs that are geographic neighbours must show an M-5a boundary glyph: {overlay:?}"
        );
    }

    #[test]
    fn single_civ_world_has_only_perimeter_boundaries_not_interior() {
        // A world entirely owned by ONE civ: an INTERIOR cell (all geographic neighbours same-civ) is NOT
        // a boundary — it shows the digit / terrain, not a boundary glyph. (Perimeter cells whose grid
        // neighbour set is fully same-civ are interior too; a fully-claimed closed sphere has no unclaimed
        // neighbour, so NO boundary glyph appears — proving the test is geographic, not index-adjacency
        // which would mark grid-array ends as edges.)
        let rec = record_with_territory(vec![1u8; 16]);
        let base = build_world_map(
            &rec,
            MapViewport {
                width: 16,
                height: 8,
            },
        );
        let overlay = overlay_glyphs(&rec, &base);
        assert!(
            !overlay.iter().flatten().any(|g| M5A_BOUNDARY.contains(g)),
            "a single-civ closed world has no differently-owned geographic neighbour → no boundary: {overlay:?}"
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
