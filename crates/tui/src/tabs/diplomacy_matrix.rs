//! The V-4 DIPLOMACY pane — the STANDING-RELATIONS MATRIX (E-1a) and the selected-pair detail (S-3).
//!
//! # What this renders
//!
//! The DIPLOMACY half of the Culture & Diplomacy data tab (REQUIREMENTS-TUI §15 V-4) is an N×N grid of
//! civ-pair STANDING-RELATION bands — ALLIANCE / RIVALRY / TRADE-PARTNER / NEUTRAL (and the most-hostile
//! WAR band, E-1a / S-3) — laid out as a scrollable matrix where `row = civ a`, `col = civ b`, and the
//! cell is a single width-1 BAND GLYPH (G-5a fixed-cell discipline: every grid cell occupies exactly one
//! terminal column, so the matrix never misaligns). The directional stance byte for the ordered pair
//! `(a, b)` is read from [`RenderStateView::standing_relations`](ages_tellings::feed_read::RenderStateView::standing_relations)
//! at index `a * n_civ + b` and classified into a band by the SAME thresholds the sidebar uses
//! ([`RelationBand::from_stance`]) — so leaky-accumulator noise inside a band does not flicker the grid
//! (the S-2 deadband idiom, applied to bands by E-1a's contiguous partition of `0..=255`).
//!
//! The matrix is rendered in FIXED civ-index order (D-3 byte-stable; never a `HashMap`), the diagonal
//! (`a == b`, a self-pairing) drawn as the [`SELF_GLYPH`] sentinel.
//!
//! Beneath the grid, the SELECTED PAIR's detail (S-3) names the current band, and — when that pair sits
//! in the active-war band — surfaces the width-2 [`WAR_MARK`](crate::width::WAR_MARK) in FREE TEXT (never
//! in the fixed grid, where the FE0F emoji-presentation mark would consume two columns and misalign).
//!
//! Everything here is a pure, deterministic, display-only renderer-side band over the mirrored stance
//! aggregate (G-1 / G-7 / N-9): it authors no kernel relation fact.

use ages_tellings::feed_read::RenderStateView;

use crate::panes::sidebar::{civ_letter, civ_name, RelationBand, NO_CIVS_PLACEHOLDER};
use crate::width::{truncate_to_width, WAR_MARK};

/// The width-1 matrix-cell glyph for a self-pairing (the diagonal `a == b`, E-1a) — a civ holds no
/// standing relation toward itself, so the diagonal reads as this neutral sentinel rather than a band.
pub const SELF_GLYPH: char = '-';

/// The renderer-side WIDTH-1 band glyph for a matrix cell (G-5a fixed-cell discipline). Every cell of the
/// standing-relations grid occupies EXACTLY one terminal column, so the matrix never misaligns; the
/// width-2 [`WAR_MARK`](crate::width::WAR_MARK) is therefore NOT used in the grid (it lives only in the
/// free-text pair detail). The glyphs are a fixed renderer template over the E-1a bands:
///
/// * `W` — WAR (the most hostile band; the ⚔ mark itself appears only in the free-text detail);
/// * `R` — RIVALRY;
/// * `.` — NEUTRAL (the default band, drawn as a quiet dot so non-neutral pairs stand out);
/// * `T` — TRADE-PARTNER;
/// * `A` — ALLIANCE.
#[must_use]
pub const fn band_glyph(band: RelationBand) -> char {
    match band {
        RelationBand::War => 'W',
        RelationBand::Rivalry => 'R',
        RelationBand::Neutral => '.',
        RelationBand::TradePartner => 'T',
        RelationBand::Alliance => 'A',
    }
}

/// Classify the directional standing-relation band the ordered pair `(a, b)` sits in (E-1a) — the stance
/// byte at `a * n_civ + b`, classified by [`RelationBand::from_stance`]. Returns [`None`] for a malformed
/// matrix length (not `n_civ * n_civ`) or an out-of-range index, so the caller can fall back safely
/// (D-4: no panic, no out-of-bounds index).
#[must_use]
pub fn pair_band(
    a: usize,
    b: usize,
    n_civ: usize,
    standing_relations: &[u8],
) -> Option<RelationBand> {
    if n_civ == 0 || a >= n_civ || b >= n_civ {
        return None;
    }
    if standing_relations.len() != n_civ.saturating_mul(n_civ) {
        return None;
    }
    let stance = *standing_relations.get(a * n_civ + b)?;
    Some(RelationBand::from_stance(stance))
}

/// Render the STANDING-RELATIONS MATRIX (E-1a) as a vector of display lines, each hard-truncated to
/// `panel_width` (G-5a / L-8). `selected` is the `(row, col)` pair the cursor sits on (K-9), highlighted
/// in the detail beneath the grid; an out-of-range selection is treated as "no pair".
///
/// The grid is rendered in FIXED civ-index order (D-3 byte-stable; no `HashMap`):
///
/// * a header row of column civ letters (M-5 identity glyphs, [`civ_letter`]);
/// * one row per civ `a`, led by its row letter, then one width-1 [`band_glyph`] per civ `b` (the
///   diagonal `a == b` drawn as [`SELF_GLYPH`]);
/// * a blank separator, then the selected-pair DETAIL ([`pair_detail_lines`]).
///
/// With 0 or 1 civ there is no pair to relate, so the V-6 placeholder ([`NO_CIVS_PLACEHOLDER`]) is
/// rendered instead of an empty grid (V-6 / S-5; no panic, no div-by-zero).
#[must_use]
pub fn render_diplomacy_matrix(
    state: &RenderStateView,
    selected: Option<(usize, usize)>,
    panel_width: usize,
) -> Vec<String> {
    let n_civ = state.civs.len();
    if n_civ < 2 {
        return vec![truncate_to_width(NO_CIVS_PLACEHOLDER, panel_width)];
    }

    let mut lines = Vec::with_capacity(n_civ + 4);

    // Header row: a leading pad cell (under the row-letter column) then each column civ's letter. The
    // header is fixed-cell-safe (every glyph width-1) and rendered in civ-index order.
    let mut header = String::with_capacity(n_civ + 1);
    header.push(' ');
    for b in 0..n_civ {
        header.push(civ_letter(b));
    }
    lines.push(truncate_to_width(&header, panel_width));

    // One row per civ `a`: the row letter, then a width-1 band glyph per column civ `b`.
    for a in 0..n_civ {
        let mut row = String::with_capacity(n_civ + 1);
        row.push(civ_letter(a));
        for b in 0..n_civ {
            if a == b {
                row.push(SELF_GLYPH);
            } else if let Some(band) = pair_band(a, b, n_civ, &state.standing_relations) {
                row.push(band_glyph(band));
            } else {
                // A malformed matrix length: draw the neutral sentinel rather than panic (D-4).
                row.push(SELF_GLYPH);
            }
        }
        lines.push(truncate_to_width(&row, panel_width));
    }

    lines.push(String::new());
    lines.extend(pair_detail_lines(state, selected, panel_width));
    lines
}

/// Render the SELECTED-PAIR detail (S-3): the current standing-relation band for the ordered pair
/// `(row, col)`, and — for the active-war band — the width-2 [`WAR_MARK`](crate::width::WAR_MARK) in FREE
/// TEXT (never the fixed grid). Each line is hard-truncated to `panel_width` (the truncation accounts for
/// the width-2 mark, G-5a).
///
/// A self-pairing (`row == col`), an out-of-range selection, or a malformed matrix renders a quiet
/// "select a pair" prompt rather than panicking (D-4 / V-6). The "recent stance-change beats" the
/// requirement names are a beat stream the data tab does not carry here, so the detail surfaces the
/// CURRENT committed band only (a summary-level label, V-4 — never the underlying accumulator value).
#[must_use]
pub fn pair_detail_lines(
    state: &RenderStateView,
    selected: Option<(usize, usize)>,
    panel_width: usize,
) -> Vec<String> {
    let n_civ = state.civs.len();
    let Some((a, b)) = selected else {
        return vec![truncate_to_width("select a pair", panel_width)];
    };
    if a >= n_civ || b >= n_civ || a == b {
        return vec![truncate_to_width("select a pair", panel_width)];
    }
    let Some(band) = pair_band(a, b, n_civ, &state.standing_relations) else {
        return vec![truncate_to_width("select a pair", panel_width)];
    };

    let mut lines = Vec::with_capacity(2);
    lines.push(truncate_to_width(
        &format!("{} -> {}", civ_name(a), civ_name(b)),
        panel_width,
    ));
    if band.is_war() {
        // S-3 active war: the width-2 FE0F mark in FREE TEXT (truncate_to_width accounts for its span).
        lines.push(truncate_to_width(
            &format!("{WAR_MARK} war: {}", civ_name(b)),
            panel_width,
        ));
    } else {
        lines.push(truncate_to_width(
            &format!("band: {}", band.label()),
            panel_width,
        ));
    }
    lines
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::width::str_width;
    use ages_tellings::feed_read::{parse_record, EventView, RenderStateView};

    /// Build a synthetic two-civ render state from a keyframe with the given directional
    /// `standing_relations` matrix (JSON array literal, `n_civ * n_civ` bytes in `a * n_civ + b` order).
    fn snapshot(n_civ: u32, civs_json: &str, relations_json: &str) -> RenderStateView {
        let kf = format!(
            r#"{{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{{"global":{{"activity":0.5,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":{n_civ},"n_cells":1,"atmosphere":{{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":1.0,"orbital_period":1.0}}}},"map":{{"surface_temp":[288.0],"albedo":[0.1],"pressure":[1.0],"sea_level":[0.0],"continental_area":[0.0],"radiation_dose":[0.0],"mineral_stocks":[0.0],"nutrient":[0.0],"gpp":[0.4],"population":[0.0],"carrying_capacity":[0.4],"influence_peak":[0],"mortality":[0.01]}},"biosphere":[],"civs":{civs_json},"standing_relations":{relations_json},"knowledge":[],"figures":[]}}}}"#
        );
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":1,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{}}}"#,
            ages_tellings::feed_read::supported_feed_schema_version()
        );
        let mini = format!("{header}\n{kf}\n");
        let record = parse_record(&mini).unwrap();
        record
            .events
            .into_iter()
            .find_map(|e| match e {
                EventView::Keyframe { render_state, .. } => Some(render_state),
                _ => None,
            })
            .unwrap()
    }

    /// A single civ JSON literal with the given belief worldview / religion / dogmatism.
    fn civ_json(worldview: &str, religion: u16, dogmatism: &str) -> String {
        format!(
            r#"{{"state":{{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12}},"collapse":{{"severity":"none","survivor_fraction":"all","final_population":"high","pressures":["none"]}},"belief":{{"worldview":{worldview},"dogmatism":"{dogmatism}","cultural_distance":"low","religion":{religion}}},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":1,"tool_count":8,"population":1000.0}}"#
        )
    }

    fn two_civ_war() -> RenderStateView {
        let civs = format!(
            "[{},{}]",
            civ_json("[1,2,3]", 7, "high"),
            civ_json("[3,1,1]", 0, "low")
        );
        // Directional matrix, a*n+b order: (0,0)=self 128, (0,1)=10 WAR, (1,0)=10 WAR, (1,1)=128.
        snapshot(2, &civs, "[128,10,10,128]")
    }

    #[test]
    fn matrix_renders_band_glyphs_in_index_order() {
        let snap = two_civ_war();
        let lines = render_diplomacy_matrix(&snap, Some((0, 1)), 40);
        // Header row: a pad then the two civ letters A, B.
        assert!(lines[0].contains('A'));
        assert!(lines[0].contains('B'));
        // Two data rows whose off-diagonal cell is the WAR glyph, diagonal is the self sentinel.
        assert!(lines[1].contains(band_glyph(RelationBand::War)));
        assert!(lines[1].contains(SELF_GLYPH));
        // Every grid line is width-1-safe (no width-2 glyph in the fixed cells).
        for l in &lines[..=2] {
            assert_eq!(str_width(l), l.chars().count());
        }
    }

    #[test]
    fn war_pair_detail_shows_war_mark_in_free_text_only() {
        let snap = two_civ_war();
        let lines = render_diplomacy_matrix(&snap, Some((0, 1)), 40);
        // The ⚔ mark appears in the DETAIL (free text), never inside the fixed grid rows.
        assert!(lines.iter().any(|l| l.contains(WAR_MARK)));
        let grid_rows = &lines[1..=2];
        assert!(!grid_rows.iter().any(|l| l.contains(WAR_MARK)));
        // The detail line's width is accounted for the width-2 mark (<= panel_width).
        for l in &lines {
            assert!(str_width(l) <= 40);
        }
    }

    #[test]
    fn neutral_pair_detail_names_the_band() {
        // (0,1) stance 128 -> NEUTRAL; the detail names the band, no war mark.
        let civs = format!(
            "[{},{}]",
            civ_json("[1,0,0]", 1, "low"),
            civ_json("[0,1,0]", 2, "low")
        );
        let snap = snapshot(2, &civs, "[128,128,128,128]");
        let lines = pair_detail_lines(&snap, Some((0, 1)), 40);
        assert!(lines
            .iter()
            .any(|l| l.contains(RelationBand::Neutral.label())));
        assert!(!lines.iter().any(|l| l.contains(WAR_MARK)));
    }

    #[test]
    fn self_pairing_renders_prompt_not_panic() {
        let snap = two_civ_war();
        let lines = pair_detail_lines(&snap, Some((1, 1)), 40);
        assert!(lines[0].contains("select a pair"));
    }

    #[test]
    fn zero_and_one_civ_render_placeholder_no_panic() {
        // Zero civs.
        let empty = snapshot(0, "[]", "[]");
        let lines0 = render_diplomacy_matrix(&empty, Some((0, 0)), 40);
        assert_eq!(lines0.len(), 1);
        assert!(lines0[0].contains(NO_CIVS_PLACEHOLDER));
        // One civ — still no pair to relate.
        let one = snapshot(1, &format!("[{}]", civ_json("[1]", 0, "low")), "[128]");
        let lines1 = render_diplomacy_matrix(&one, None, 40);
        assert_eq!(lines1.len(), 1);
        assert!(lines1[0].contains(NO_CIVS_PLACEHOLDER));
    }

    #[test]
    fn malformed_matrix_length_does_not_panic() {
        // A standing_relations length that is not n_civ^2 -> pair_band returns None, drawn as the
        // self sentinel rather than an out-of-bounds index.
        let civs = format!(
            "[{},{}]",
            civ_json("[1]", 0, "low"),
            civ_json("[1]", 0, "low")
        );
        let snap = snapshot(2, &civs, "[128]"); // len 1, not 4
        let lines = render_diplomacy_matrix(&snap, Some((0, 1)), 40);
        assert!(pair_band(0, 1, 2, &snap.standing_relations).is_none());
        // Off-diagonal falls back to the self sentinel; no panic.
        assert!(lines[1].contains(SELF_GLYPH));
    }

    #[test]
    fn render_is_byte_stable() {
        let snap = two_civ_war();
        let a = render_diplomacy_matrix(&snap, Some((0, 1)), 40);
        let b = render_diplomacy_matrix(&snap, Some((0, 1)), 40);
        assert_eq!(a, b);
    }
}
