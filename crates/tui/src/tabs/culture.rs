//! The V-4 CULTURE & DIPLOMACY data tab (tab 6) — two stacked panes (REQUIREMENTS-TUI §15 V-4).
//!
//! # The two panes
//!
//! * **CULTURE** — one summary line per civ (in FIXED civ-index order, D-3 byte-stable): its dominant
//!   COSMOLOGY axis (slow-drift) + RELIGION axis (fast-divergent) + DOGMATISM band, each shown PAST a
//!   DEADBAND so leaky-accumulator noise does not flicker (the S-2 idiom). The deadband here is the
//!   coarse qualitative band the feed already commits: the cosmology axis is the renderer label over the
//!   committed worldview band vector ([`cosmology_axis_label`]), the religion axis is the committed
//!   religion id surfaced as a band ([`religion_axis_label`]), and the dogmatism band is the committed
//!   qualitative tag read VERBATIM — so a sub-band wobble never changes the label. These REUSE the
//!   `civ_detail` band-label helpers (G-1 / N-9: renderer-side labels, never typed kernel facts).
//! * **DIPLOMACY** — the STANDING-RELATIONS MATRIX (E-1a) and the selected-pair detail, delegated to
//!   [`crate::tabs::diplomacy_matrix`].
//!
//! Both panes are pure, deterministic, display-only renderer-side bands over the mirrored worldview /
//! stance aggregates (G-7 / D-3): no `HashMap`, fixed civ-index order, no panic on 0/1 civ.

use ages_tellings::feed_read::{CivRenderView, RenderStateView};

use crate::panes::civ_detail::{cosmology_axis_label, religion_axis_label};
use crate::panes::sidebar::{civ_name, NO_CIVS_PLACEHOLDER};
use crate::tabs::diplomacy_matrix::render_diplomacy_matrix;
use crate::width::truncate_to_width;

/// The Culture & Diplomacy tab's selection cursor (V-4) — held by the orchestrator across frames. The
/// `culture_row` is the focused civ in the CULTURE pane; the `pair` is the `(row, col)` cursor in the
/// DIPLOMACY matrix (K-9). Carries NO world state (D-3 / G-7): purely a display cursor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CultureSelection {
    /// The focused civ ordinal in the CULTURE pane (the row highlighted in its detail).
    pub culture_row: usize,
    /// The DIPLOMACY matrix cursor — the `(row civ, col civ)` ordered pair whose detail is shown (K-9).
    pub pair: (usize, usize),
}

/// Render the full Culture & Diplomacy tab (V-4) as TWO stacked panes' lines: `(culture, diplomacy)`.
/// Each pane's lines are hard-truncated to `panel_width` (G-5a / L-8). The orchestrator stacks the two
/// returned vectors (CULTURE above DIPLOMACY) into the tab's middle band.
///
/// With 0 civs both panes show the V-6 "no civilizations yet" placeholder (V-6 / S-5); with 1 civ the
/// CULTURE pane shows that civ's line and the DIPLOMACY pane shows the placeholder (no pair to relate).
/// No panic, no div-by-zero (D-4).
#[must_use]
pub fn render_culture_tab(
    state: &RenderStateView,
    selection: CultureSelection,
    panel_width: usize,
) -> (Vec<String>, Vec<String>) {
    let culture = render_culture_pane(&state.civs, selection.culture_row, panel_width);
    let diplomacy = render_diplomacy_matrix(state, Some(selection.pair), panel_width);
    (culture, diplomacy)
}

/// Render the CULTURE pane (V-4 / S-2): one summary line per civ in FIXED civ-index order, plus a
/// detail line for the focused civ. Each civ line names its dominant cosmology axis, religion axis, and
/// dogmatism band — each a coarse committed band so it surfaces only PAST the deadband (the S-2 idiom).
/// With 0 civs the V-6 placeholder is rendered (no panic).
#[must_use]
pub fn render_culture_pane(
    civs: &[CivRenderView],
    focus_row: usize,
    panel_width: usize,
) -> Vec<String> {
    if civs.is_empty() {
        return vec![truncate_to_width(NO_CIVS_PLACEHOLDER, panel_width)];
    }
    let mut lines = Vec::with_capacity(civs.len() + 2);
    for (index, civ) in civs.iter().enumerate() {
        lines.push(truncate_to_width(&culture_line(index, civ), panel_width));
    }
    lines.push(String::new());
    lines.extend(culture_detail_lines(civs, focus_row, panel_width));
    lines
}

/// One civ's CULTURE summary line (S-2): `"Civ X cosmology=<axis> religion=<axis> dogmatism=<band>"`.
/// Each field is a coarse committed band (the deadband), so a sub-band wobble never changes the line.
#[must_use]
fn culture_line(index: usize, civ: &CivRenderView) -> String {
    let cosmology = cosmology_axis_label(&civ.belief.worldview);
    let religion = religion_axis_label(civ.belief.religion);
    // The dogmatism band is the committed qualitative tag, read VERBATIM (the projection IS the band).
    let dogmatism = civ.belief.dogmatism.as_str();
    format!(
        "{} cosmology={cosmology} religion={religion} dogmatism={dogmatism}",
        civ_name(index)
    )
}

/// The focused-civ CULTURE detail (S-2): the dominant axes spelled out for the row the cursor sits on.
/// An out-of-range focus row clamps to the LAST civ (a defined fallback; no panic, D-4).
#[must_use]
fn culture_detail_lines(
    civs: &[CivRenderView],
    focus_row: usize,
    panel_width: usize,
) -> Vec<String> {
    // `civs` is non-empty here (the pane guards 0 civs); clamp a stale cursor to the last valid row.
    let index = focus_row.min(civs.len() - 1);
    let Some(civ) = civs.get(index) else {
        // Unreachable given the clamp + non-empty guard, but stays total (D-4).
        return vec![truncate_to_width("no civ focused", panel_width)];
    };
    let cosmology = cosmology_axis_label(&civ.belief.worldview);
    let religion = religion_axis_label(civ.belief.religion);
    vec![
        truncate_to_width(&format!("{} — culture", civ_name(index)), panel_width),
        truncate_to_width(&format!("cosmology {cosmology}"), panel_width),
        truncate_to_width(&format!("religion {religion}"), panel_width),
        truncate_to_width(&format!("dogmatism {}", civ.belief.dogmatism), panel_width),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::panes::sidebar::RelationBand;
    use crate::tabs::diplomacy_matrix::{band_glyph, SELF_GLYPH};
    use crate::width::{str_width, WAR_MARK};
    use ages_tellings::feed_read::{parse_record, EventView, RenderStateView};

    /// Build a synthetic render state from a keyframe with the given civs + directional matrix.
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

    fn civ_json(worldview: &str, religion: u16, dogmatism: &str) -> String {
        format!(
            r#"{{"state":{{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12}},"collapse":{{"severity":"none","survivor_fraction":"all","final_population":"high","pressures":["none"]}},"belief":{{"worldview":{worldview},"dogmatism":"{dogmatism}","cultural_distance":"low","religion":{religion}}},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":1,"tool_count":8,"population":1000.0}}"#
        )
    }

    fn two_civ_war() -> RenderStateView {
        let civs = format!(
            "[{},{}]",
            civ_json("[1,5,2]", 7, "high"),
            civ_json("[3,1,1]", 0, "low")
        );
        // (0,1) = 10 -> WAR.
        snapshot(2, &civs, "[128,10,10,128]")
    }

    #[test]
    fn culture_pane_shows_axes_and_dogmatism_past_deadband() {
        let snap = two_civ_war();
        let lines = render_culture_pane(&snap.civs, 0, 60);
        // Civ A: worldview [1,5,2] -> index-1 dominant -> "animist"; religion 7 non-secular; dogm "high".
        assert!(lines[0].contains("cosmology=animist"));
        assert!(lines[0].contains("dogmatism=high"));
        // Civ B: religion 0 -> "secular".
        assert!(lines[1].contains("religion=secular"));
        for l in &lines {
            assert!(str_width(l) <= 60);
        }
    }

    #[test]
    fn culture_tab_returns_two_panes_with_matrix() {
        let snap = two_civ_war();
        let sel = CultureSelection {
            culture_row: 0,
            pair: (0, 1),
        };
        let (culture, diplomacy) = render_culture_tab(&snap, sel, 60);
        // Culture pane has a per-civ line; diplomacy pane has the N×N matrix band glyphs.
        assert!(culture.iter().any(|l| l.contains("cosmology=")));
        assert!(diplomacy
            .iter()
            .any(|l| l.contains(band_glyph(RelationBand::War))));
        assert!(diplomacy.iter().any(|l| l.contains(SELF_GLYPH)));
        // The ⚔ war mark appears in the diplomacy DETAIL (free text), accounted within the width.
        assert!(diplomacy.iter().any(|l| l.contains(WAR_MARK)));
        for l in culture.iter().chain(diplomacy.iter()) {
            assert!(str_width(l) <= 60);
        }
    }

    #[test]
    fn zero_civ_both_panes_placeholder_no_panic() {
        let empty = snapshot(0, "[]", "[]");
        let sel = CultureSelection::default();
        let (culture, diplomacy) = render_culture_tab(&empty, sel, 40);
        assert!(culture[0].contains(NO_CIVS_PLACEHOLDER));
        assert!(diplomacy[0].contains(NO_CIVS_PLACEHOLDER));
    }

    #[test]
    fn one_civ_culture_shown_diplomacy_placeholder() {
        let one = snapshot(1, &format!("[{}]", civ_json("[2,0,0]", 0, "low")), "[128]");
        let sel = CultureSelection::default();
        let (culture, diplomacy) = render_culture_tab(&one, sel, 40);
        assert!(culture.iter().any(|l| l.contains("cosmology=")));
        assert_eq!(diplomacy.len(), 1);
        assert!(diplomacy[0].contains(NO_CIVS_PLACEHOLDER));
    }

    #[test]
    fn stale_focus_row_clamps_no_panic() {
        let snap = two_civ_war();
        // focus_row past the active set clamps to the last civ rather than panicking.
        let lines = render_culture_pane(&snap.civs, 99, 40);
        assert!(lines.iter().any(|l| l.contains("culture")));
    }

    #[test]
    fn render_is_byte_stable() {
        let snap = two_civ_war();
        let sel = CultureSelection {
            culture_row: 1,
            pair: (1, 0),
        };
        let a = render_culture_tab(&snap, sel, 50);
        let b = render_culture_tab(&snap, sel, 50);
        assert_eq!(a, b);
    }
}
