//! The V-3 TECHNOLOGY & TOOLS data tab (M8.7 — `M8-TECH-TAB`).
//!
//! A PURE, DETERMINISTIC, DISPLAY-ONLY summary view (G-7 / D-3) over the mirrored GROUP-LEVEL civ
//! aggregates the feed already commits, plus after-the-fact renderer-side labels (N-9 / N-9a). It is the
//! data-tab middle band for tab 5 (REQUIREMENTS-TUI.md §15 V-3 + V-1): a LIST pane and a DETAIL pane.
//!
//! # What this tab surfaces (V-3, summary-level only — R-1)
//!
//! * **LIST** — one line per civ: the renderer-side TECH-TIER label (N-9, derived from the committed
//!   `complexity` / `institutions` bands + the `tool_count`) and the civ's TOOL COUNT (the popcount the
//!   feed already commits in [`CivRenderView::tool_count`]). The list is scrollable; the `selection`
//!   ordinal is clamped into range.
//! * **DETAIL** — the SELECTED civ's realized "ROAD": which capability FOUNDATIONS it took, read as
//!   after-the-fact labels (N-9a) off the committed capability bitset
//!   ([`CivRenderView::capability`]). Because different civs hold DIFFERENT capability bitsets, they show
//!   DIFFERENT roads — the NO-SINGLE-LADDER property is visible on screen (V-3). Below the road, the
//!   back-action TRENDS — resource draw-down, emissions, land-use — DERIVED from the feed's per-cell
//!   resource-reservoir stocks / atmosphere / territory aggregates (V-1), rendered with the S-1 trend
//!   arrow idiom ([`crate::trend::TrendArrow`]). These are DERIVED summaries of exposed aggregates, never
//!   new kernel facts (G-1).
//!
//! # Empty state (V-6)
//!
//! With no civs (or a civ holding no tools), the placeholder `"no tools yet"` renders over the available
//! state, never blank (V-6(a)). On a header-only feed the same placeholder renders and is byte-stable.
//!
//! # Determinism (G-7 / D-3)
//!
//! No clock / RNG / `HashMap`: the LIST is the feed's DECLARED civ order, the ROAD walks the capability
//! bitset in ascending bit order, and the trends are a pure reduction of the exposed `f64` aggregates.
//! The same [`RenderStateView`] always renders byte-identical lines. Every line is hard-truncated to a
//! fixed panel width so the band is width-1-safe (G-5 / G-5a). No `unwrap` / `expect` / `panic` (D-4).

use ages_tellings::feed_read::{CivRenderView, RenderStateView};

use crate::panes::sidebar::civ_name;
use crate::trend::TrendArrow;
use crate::width::truncate_to_width;

/// The fixed display width of each rendered LIST / DETAIL line (the data-tab middle-band column budget,
/// L-8). A render constant so the tab is byte-stable at a fixed canvas (V-6 / D-4(e)).
pub const TECH_PANEL_WIDTH: usize = 30;

/// The V-6 empty-state placeholder for the Technology & Tools tab — rendered (truncated) over the
/// available state when there are no civs, or for a civ that holds no tools (V-6(a)).
pub const NO_TOOLS_PLACEHOLDER: &str = "no tools yet";

/// The after-the-fact CAPABILITY-FOUNDATION labels (N-9a), one per bit position of the committed
/// capability bitset ([`CivRenderView::capability`]). The bit INDEX is the foundation's identity in the
/// versioned capability basis; the label is a stable renderer-side name over that position (the feed
/// carries no capability name — N-9). A civ's realized ROAD is the SUBSET of these foundations whose bit
/// is set, walked in ascending bit order — so two civs with different bitsets show different roads (the
/// NO-SINGLE-LADDER property, V-3).
///
/// A capability = knowledge-subgraph × manipulator × resources (V-3); these names label the realized
/// foundation rungs in that joint space. A bit BEYOND this table still surfaces (as `"capability #N"`),
/// so an unrecognized foundation is never dropped (the N-9a verbatim-unknown discipline, mirroring the
/// archetype-label fallback).
const ROAD_FOUNDATIONS: [&str; 16] = [
    "fire & hearth",
    "stone tools",
    "agriculture",
    "animal husbandry",
    "pottery & storage",
    "metallurgy",
    "the wheel",
    "writing & record",
    "masonry & roads",
    "sailing & rivers",
    "mathematics",
    "mechanical power",
    "chemistry",
    "electricity",
    "computation",
    "spaceflight",
];

/// Render the V-3 Technology & Tools tab middle band — the `(LIST, DETAIL)` line pair the data-tab loop
/// fills. PURE / DETERMINISTIC / DISPLAY-ONLY (G-7 / D-3): a function of `(state, selection)` alone.
///
/// * **LIST** — one line per civ in the feed's declared order: `Civ X · <tier> · N tools` (the N-9
///   tech-tier label + the committed [`CivRenderView::tool_count`]). With no civs, a single
///   [`NO_TOOLS_PLACEHOLDER`] line (V-6).
/// * **DETAIL** — the selected civ's realized ROAD (the capability foundations it took, after-the-fact
///   labels — N-9a) followed by the back-action TRENDS (resource draw-down / emissions / land-use,
///   DERIVED from the per-cell aggregates with the S-1 arrow idiom). A civ holding no tools shows the
///   [`NO_TOOLS_PLACEHOLDER`] (V-6); an out-of-range / empty selection shows the same.
///
/// `selection` is CLAMPED into the civ range (it never indexes out of bounds — D-4). Every line is
/// hard-truncated to [`TECH_PANEL_WIDTH`] columns (width-1-safe — G-5a).
#[must_use]
pub fn render_technology_tab(
    state: &RenderStateView,
    selection: usize,
) -> (Vec<String>, Vec<String>) {
    let list = list_lines(&state.civs);

    // No civs at all ⇒ the V-6 placeholder in BOTH panes (nothing to detail).
    if state.civs.is_empty() {
        return (list, vec![truncated(NO_TOOLS_PLACEHOLDER)]);
    }

    // Clamp the selection into the civ range (D-4 — never an out-of-bounds index).
    let index = selection.min(state.civs.len() - 1);
    let detail = match state.civs.get(index) {
        Some(civ) => detail_lines(index, civ, state),
        // Defensive: the clamp above guarantees a hit, but a `None` still renders the placeholder
        // (never a panic — D-4).
        None => vec![truncated(NO_TOOLS_PLACEHOLDER)],
    };
    (list, detail)
}

/// The LIST pane: one line per civ — the N-9 tech-tier label + the committed tool count. With no civs,
/// the single V-6 placeholder line.
fn list_lines(civs: &[CivRenderView]) -> Vec<String> {
    if civs.is_empty() {
        return vec![truncated(NO_TOOLS_PLACEHOLDER)];
    }
    civs.iter()
        .enumerate()
        .map(|(index, civ)| {
            let name = civ_name(index);
            let tier = tech_tier_label(civ);
            let tools = civ.tool_count;
            truncated(&format!("{name} · {tier} · {tools} tools"))
        })
        .collect()
}

/// The DETAIL pane for civ `index`: its realized ROAD (capability foundations — N-9a) then the
/// back-action TRENDS (resource / emissions / land-use, the S-1 arrow idiom). A civ holding no tools
/// shows the V-6 placeholder instead of an empty road.
fn detail_lines(index: usize, civ: &CivRenderView, state: &RenderStateView) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(truncated(&civ_name(index)));
    lines.push(truncated(&format!("tier: {}", tech_tier_label(civ))));

    // The realized ROAD — the foundations whose capability bit is set, in ascending bit order. Different
    // civs hold different bitsets, so this list differs per civ (NO-SINGLE-LADDER, V-3).
    let road = road_foundations(&civ.capability);
    if road.is_empty() {
        // No realized foundations ⇒ no tools (V-6) — the road is the empty state for this civ.
        lines.push(truncated(NO_TOOLS_PLACEHOLDER));
    } else {
        lines.push(truncated("road:"));
        for rung in &road {
            lines.push(truncated(&format!("  • {rung}")));
        }
    }

    // Back-action TRENDS (V-3) — DERIVED from the per-cell resource / atmosphere / territory aggregates,
    // rendered with the S-1 trend arrow idiom. Summary-level (R-1), not the per-cell field.
    lines.push(truncated("back-action:"));
    let (draw_down, emissions, land_use) = back_action_trends(civ, state);
    lines.push(truncated(&format!(
        "  resource {} draw-down",
        draw_down.glyph()
    )));
    lines.push(truncated(&format!("  emissions {}", emissions.glyph())));
    lines.push(truncated(&format!("  land-use {}", land_use.glyph())));
    lines
}

/// The renderer-side TECH-TIER label (N-9) for a civ — a stable name over the committed complexity /
/// institutions bands and the tool count. The feed carries no tier NAME (N-9): this is an after-the-fact
/// label over the group aggregate, never a typed kernel fact (G-1). A civ with zero tools reads
/// `"pre-tool"` regardless of band, so the tier and the V-6 empty road agree.
#[must_use]
pub fn tech_tier_label(civ: &CivRenderView) -> &'static str {
    if civ.tool_count == 0 {
        return "pre-tool";
    }
    // The tool count is the popcount of the capability union the feed commits — a monotone proxy for how
    // far along the road the civ is. The coarse bands keep the label stable against single-tool wobble
    // (the committed band IS the deadband, the S-2 idiom).
    match civ.tool_count {
        1..=2 => "foundational",
        3..=5 => "developing",
        6..=9 => "industrial",
        // `0` is handled by the early return above; everything past 9 is "advanced".
        _ => "advanced",
    }
}

/// The realized ROAD: the capability FOUNDATIONS (N-9a labels) whose bit is set in the committed
/// capability bitset, walked in ASCENDING bit order (so the order is deterministic — D-3). A bit beyond
/// [`ROAD_FOUNDATIONS`] surfaces as `"capability #N"` (never dropped — the N-9a verbatim-unknown rule).
///
/// The bitset is a `[u64; basis.div_ceil(64)]` projected as a `Vec<u64>` (word 0 holds bits `0..64`); a
/// shorter / longer `Vec` is handled total-functionally (only the words present are walked).
#[must_use]
pub fn road_foundations(capability: &[u64]) -> Vec<String> {
    let mut road = Vec::new();
    for (word_index, &word) in capability.iter().enumerate() {
        for bit in 0..64usize {
            if word & (1u64 << bit) == 0 {
                continue;
            }
            let foundation = word_index * 64 + bit;
            let label = ROAD_FOUNDATIONS
                .get(foundation)
                .map_or_else(|| format!("capability #{foundation}"), |s| (*s).to_string());
            road.push(label);
        }
    }
    road
}

/// The back-action TRENDS (V-3) for a civ — `(resource draw-down, emissions, land-use)`, each a
/// [`TrendArrow`] DERIVED from the exposed per-cell resource / atmosphere / territory aggregates (V-1).
/// These are renderer-side reductions of exposed aggregates, never new kernel facts (G-1). The
/// resource and emissions axes summarize the WORLD back-action (the aggregate reservoirs / atmosphere);
/// the land-use axis is the SELECTED civ's claimed footprint (so it reads neutral for a civ that claims
/// no cell).
///
/// The reductions (all bounded, total, finite-safe — NF-7):
/// * **resource draw-down** — `Rising` (drawing the reservoir DOWN) when the mean per-cell mineral +
///   nutrient stock is depleted relative to the committed carrying-capacity baseline; `Falling` (the
///   reservoir is recovering / abundant) when stocks exceed it; else `Steady`.
/// * **emissions** — `Rising` when the aggregate atmospheric CO2 exceeds the biogenic free-oxygen level
///   (a net-emitting atmosphere); `Falling` when oxygen dominates; else `Steady`.
/// * **land-use** — `Rising` with the fraction of cells the civ has claimed against the grid; a wider
///   claimed footprint is more land under use. A civ that claims no cell reads `Steady`.
#[must_use]
pub fn back_action_trends(
    civ: &CivRenderView,
    state: &RenderStateView,
) -> (TrendArrow, TrendArrow, TrendArrow) {
    let draw_down = resource_draw_down_trend(
        &state.map.mineral_stocks,
        &state.map.nutrient,
        &state.map.carrying_capacity,
    );
    let emissions = emissions_trend(
        state.global.atmosphere.atmospheric_co2,
        state.global.atmosphere.free_oxygen,
    );
    let land_use = land_use_trend(civ.claimed_cell_count, state.global.n_cells);
    (draw_down, emissions, land_use)
}

/// The RESOURCE DRAW-DOWN trend (V-3) — compares the mean per-cell resource-reservoir stock (mineral +
/// nutrient) against the committed carrying-capacity baseline. A drawn-DOWN reservoir (stock below the
/// baseline) reads `Rising` (the draw-down pressure is rising); an abundant reservoir reads `Falling`;
/// within the [`crate::trend::TREND_DEADBAND`] reads `Steady`. Empty / non-finite inputs read `Steady`
/// (NF-7 — no division by zero, no `NaN` into the band).
fn resource_draw_down_trend(mineral: &[f64], nutrient: &[f64], carrying: &[f64]) -> TrendArrow {
    let stock = mean_finite(mineral) + mean_finite(nutrient);
    let baseline = mean_finite(carrying);
    if baseline <= 0.0 {
        // No defined baseline (a sterile / pre-life world) ⇒ no draw-down pressure to report.
        return TrendArrow::Steady;
    }
    // Relative DEPLETION: how far the stock sits below the baseline (positive ⇒ drawn down).
    let depletion = (baseline - stock) / baseline;
    if depletion > crate::trend::TREND_DEADBAND {
        TrendArrow::Rising
    } else if depletion < -crate::trend::TREND_DEADBAND {
        TrendArrow::Falling
    } else {
        TrendArrow::Steady
    }
}

/// The EMISSIONS trend (V-3) — a net-emitting atmosphere (aggregate CO2 above the biogenic free-oxygen
/// level) reads `Rising`; an oxygen-dominated atmosphere reads `Falling`; a balanced one reads `Steady`.
/// Non-finite inputs collapse to `0.0` (NF-7).
fn emissions_trend(co2: f64, free_oxygen: f64) -> TrendArrow {
    let co2 = finite_or_zero(co2);
    let oxygen = finite_or_zero(free_oxygen);
    let delta = co2 - oxygen;
    if delta > crate::trend::TREND_DEADBAND {
        TrendArrow::Rising
    } else if delta < -crate::trend::TREND_DEADBAND {
        TrendArrow::Falling
    } else {
        TrendArrow::Steady
    }
}

/// The LAND-USE trend (V-3) — the fraction of the grid the civ has CLAIMED (territory). A wider claimed
/// footprint is more land under use ⇒ `Rising`; a civ that claims no cell reads `Steady`. Total: a
/// zero / unknown grid size reads `Steady` (no division by zero — NF-7).
fn land_use_trend(claimed_cell_count: u32, n_cells: u32) -> TrendArrow {
    if n_cells == 0 || claimed_cell_count == 0 {
        return TrendArrow::Steady;
    }
    let fraction = f64::from(claimed_cell_count) / f64::from(n_cells);
    if fraction > crate::trend::TREND_DEADBAND {
        TrendArrow::Rising
    } else {
        TrendArrow::Steady
    }
}

/// The mean of the FINITE entries of `xs`, or `0.0` for an empty / all-non-finite slice (NF-7 — never a
/// `NaN` / `inf` into the band selection, never a division by zero).
fn mean_finite(xs: &[f64]) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for &x in xs {
        if x.is_finite() {
            sum += x;
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    // Divide by the finite-entry count. The cell count fits `u32` for any realistic grid (and saturates
    // rather than truncating otherwise — NF-7), and `f64::from(u32)` is the precision-safe widening.
    sum / f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

/// `x` if finite, else `0.0` (NF-7 — keep `NaN` / `inf` out of the band arithmetic).
fn finite_or_zero(x: f64) -> f64 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

/// Hard-truncate a line to [`TECH_PANEL_WIDTH`] columns (G-5a / L-8) — the single width discipline every
/// rendered line passes through.
fn truncated(s: &str) -> String {
    truncate_to_width(s, TECH_PANEL_WIDTH)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::{parse_record, EventView};

    /// Build a `RenderStateView` from a synthetic keyframe with TWO civs at different tech states (civ 0:
    /// many tools, a wide capability bitset; civ 1: a single distinct foundation). The header carries the
    /// supported feed schema version so the record parses.
    fn two_civ_state() -> RenderStateView {
        // Civ 0: capability word 0 == 0b1011 (bits 0,1,3 set) ⇒ fire & hearth / stone tools / animal
        // husbandry, tool_count 3. Civ 1: capability word 0 == 0b100 (bit 2 set) ⇒ agriculture only,
        // tool_count 1. The two roads are DIFFERENT (the no-single-ladder property).
        let kf = r#"{"type":"Keyframe","macro_tick":7,"epoch":"civilizational","render_state":{"global":{"activity":0.5,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":2,"n_cells":4,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.1,"atmospheric_co2":0.4,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":1,"axial_obliquity_deg":20.0,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.0,288.0,288.0,288.0],"albedo":[0.1,0.1,0.1,0.1],"pressure":[1.0,1.0,1.0,1.0],"sea_level":[0.0,0.0,0.0,0.0],"continental_area":[0.5,0.5,0.5,0.5],"radiation_dose":[0.0,0.0,0.0,0.0],"mineral_stocks":[0.1,0.1,0.1,0.1],"nutrient":[0.1,0.1,0.1,0.1],"gpp":[0.4,0.4,0.4,0.4],"population":[1.0,1.0,1.0,1.0],"carrying_capacity":[1.0,1.0,1.0,1.0],"influence_peak":[1,1,0,0],"mortality":[0.01,0.01,0.01,0.01]},"biosphere":[],"civs":[{"state":{"institutions":"developed","cohesion":"strong","complexity":"complex","influence_level":3,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":1},"collapse":{"severity":"none","survivor_fraction":"all","final_population":"high","pressures":["none"]},"belief":{"worldview":[1,2,3],"dogmatism":"low","cultural_distance":"low","religion":0},"dogmatism_accumulator":1,"capability":[11,0],"claimed_cell_count":3,"tool_count":3,"population":1000.0},{"state":{"institutions":"nascent","cohesion":"nascent","complexity":"nascent","influence_level":1,"phase":"forming","surplus_reserve":"deficit","life_expectancy":"low","founding_tick":5},"collapse":{"severity":"none","survivor_fraction":"all","final_population":"low","pressures":["none"]},"belief":{"worldview":[0,1,0],"dogmatism":"low","cultural_distance":"low","religion":0},"dogmatism_accumulator":0,"capability":[4,0],"claimed_cell_count":0,"tool_count":1,"population":50.0}],"standing_relations":[0,0,0,0],"knowledge":[],"figures":[]}}"#;
        keyframe_state(kf)
    }

    /// Build an EMPTY `RenderStateView` (no civs, header-only-style render-state — V-6).
    fn empty_state() -> RenderStateView {
        let kf = r#"{"type":"Keyframe","macro_tick":0,"epoch":"sterile_quiescent","render_state":{"global":{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"off","n_civ":0,"n_cells":0,"atmosphere":{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0},"planet_card":{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":1.0,"orbital_period":1.0}},"map":{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}"#;
        keyframe_state(kf)
    }

    /// Parse a single-keyframe record (a valid header + the given keyframe line) and return its
    /// render-state.
    fn keyframe_state(kf: &str) -> RenderStateView {
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{}}}"#,
            ages_tellings::feed_read::supported_feed_schema_version()
        );
        let record = parse_record(&format!("{header}\n{kf}\n")).unwrap();
        record
            .events
            .into_iter()
            .find_map(|e| match e {
                EventView::Keyframe { render_state, .. } => Some(render_state),
                _ => None,
            })
            .unwrap()
    }

    #[test]
    fn list_shows_per_civ_tier_and_tool_count() {
        let state = two_civ_state();
        let (list, _detail) = render_technology_tab(&state, 0);
        assert_eq!(list.len(), 2, "one LIST line per civ");
        assert!(list[0].contains("Civ A"));
        assert!(list[0].contains("3 tools"));
        assert!(list[1].contains("Civ B"));
        assert!(list[1].contains("1 tools"));
        // Width-1-safe (G-5a): no line exceeds the panel width.
        for l in &list {
            assert!(crate::width::str_width(l) <= TECH_PANEL_WIDTH);
        }
    }

    #[test]
    fn detail_shows_selected_civ_road_and_trends() {
        let state = two_civ_state();
        let (_list, detail) = render_technology_tab(&state, 0);
        // Civ 0's ROAD: bits 0,1,3 ⇒ fire & hearth / stone tools / animal husbandry.
        assert!(detail.iter().any(|l| l.contains("road:")));
        assert!(detail.iter().any(|l| l.contains("fire & hearth")));
        assert!(detail.iter().any(|l| l.contains("stone tools")));
        assert!(detail.iter().any(|l| l.contains("animal husbandry")));
        // The back-action TRENDS section renders with arrow glyphs (the S-1 idiom).
        assert!(detail.iter().any(|l| l.contains("back-action:")));
        assert!(detail.iter().any(|l| l.contains("draw-down")));
        assert!(detail.iter().any(|l| l.contains("emissions")));
        assert!(detail.iter().any(|l| l.contains("land-use")));
        for l in &detail {
            assert!(crate::width::str_width(l) <= TECH_PANEL_WIDTH);
        }
    }

    #[test]
    fn different_civs_show_different_roads_no_single_ladder() {
        // The NO-SINGLE-LADDER property (V-3): civ 0 and civ 1 hold DIFFERENT capability bitsets, so
        // their realized roads DIFFER — not the same ladder reached late.
        let state = two_civ_state();
        let road0 = road_foundations(&state.civs[0].capability);
        let road1 = road_foundations(&state.civs[1].capability);
        assert_ne!(road0, road1, "different civs take different roads");
        assert_eq!(
            road0,
            vec!["fire & hearth", "stone tools", "animal husbandry"]
        );
        assert_eq!(road1, vec!["agriculture"]);
        // And the rendered DETAIL differs between the two selections.
        let (_l0, d0) = render_technology_tab(&state, 0);
        let (_l1, d1) = render_technology_tab(&state, 1);
        assert_ne!(d0, d1, "the rendered roads differ on screen");
        assert!(d1.iter().any(|l| l.contains("agriculture")));
        assert!(!d1.iter().any(|l| l.contains("fire & hearth")));
    }

    #[test]
    fn empty_state_renders_v6_placeholder() {
        let state = empty_state();
        let (list, detail) = render_technology_tab(&state, 0);
        assert_eq!(list, vec![NO_TOOLS_PLACEHOLDER.to_string()]);
        assert_eq!(detail, vec![NO_TOOLS_PLACEHOLDER.to_string()]);
    }

    #[test]
    fn civ_with_no_tools_shows_placeholder_in_road() {
        // A civ whose capability bitset is all-zero (no realized foundation) ⇒ the V-6 placeholder
        // stands in for its empty road, and its tier reads "pre-tool".
        let kf = r#"{"type":"Keyframe","macro_tick":1,"epoch":"civilizational","render_state":{"global":{"activity":0.1,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.1,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":1,"axial_obliquity_deg":20.0,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.0,288.0],"albedo":[0.1,0.1],"pressure":[1.0,1.0],"sea_level":[0.0,0.0],"continental_area":[0.5,0.5],"radiation_dose":[0.0,0.0],"mineral_stocks":[1.0,1.0],"nutrient":[1.0,1.0],"gpp":[0.4,0.4],"population":[1.0,1.0],"carrying_capacity":[1.0,1.0],"influence_peak":[0,0],"mortality":[0.01,0.01]},"civs":[{"state":{"institutions":"nascent","cohesion":"nascent","complexity":"nascent","influence_level":0,"phase":"forming","surplus_reserve":"deficit","life_expectancy":"low","founding_tick":0},"collapse":{"severity":"none","survivor_fraction":"all","final_population":"low","pressures":["none"]},"belief":{"worldview":[0],"dogmatism":"low","cultural_distance":"low","religion":0},"dogmatism_accumulator":0,"capability":[0,0],"claimed_cell_count":0,"tool_count":0,"population":10.0}],"biosphere":[],"standing_relations":[0],"knowledge":[],"figures":[]}}"#;
        let state = keyframe_state(kf);
        assert_eq!(tech_tier_label(&state.civs[0]), "pre-tool");
        let (list, detail) = render_technology_tab(&state, 0);
        assert!(list[0].contains("pre-tool"));
        assert!(list[0].contains("0 tools"));
        assert!(detail.iter().any(|l| l.contains(NO_TOOLS_PLACEHOLDER)));
    }

    #[test]
    fn selection_clamps_into_range() {
        let state = two_civ_state();
        // A selection far past the civ count clamps to the last civ (civ 1 — "Civ B" / agriculture).
        let (_list, detail) = render_technology_tab(&state, 999);
        assert!(detail[0].contains("Civ B"));
        assert!(detail.iter().any(|l| l.contains("agriculture")));
    }

    #[test]
    fn render_is_byte_stable() {
        // D-3: the same render-state renders byte-identical lines across calls (no clock / RNG / HashMap).
        let state = two_civ_state();
        let a = render_technology_tab(&state, 0);
        let b = render_technology_tab(&state, 0);
        assert_eq!(a, b, "the same state renders byte-identically");
    }

    #[test]
    fn back_action_trends_are_derived_and_total() {
        let state = two_civ_state();
        // Civ 0: depleted stocks (0.2 mean total) vs carrying baseline (1.0) ⇒ resource draw-down RISING;
        // CO2 (0.4) above free-oxygen (0.1) ⇒ emissions RISING; claims 3/4 cells ⇒ land-use RISING.
        let (draw, emit, land) = back_action_trends(&state.civs[0], &state);
        assert_eq!(draw, TrendArrow::Rising);
        assert_eq!(emit, TrendArrow::Rising);
        assert_eq!(land, TrendArrow::Rising);
        // Civ 1 claims no cell ⇒ land-use STEADY (the per-civ footprint axis).
        let (_d, _e, land1) = back_action_trends(&state.civs[1], &state);
        assert_eq!(land1, TrendArrow::Steady);
    }

    #[test]
    fn unknown_capability_bit_surfaces_verbatim() {
        // A bit beyond the ROAD_FOUNDATIONS table still surfaces (N-9a verbatim-unknown), never dropped.
        let road = road_foundations(&[0, 0b10]); // word 1, bit 1 ⇒ foundation index 65.
        assert_eq!(road, vec!["capability #65"]);
    }

    #[test]
    fn tier_label_is_total_over_tool_count() {
        // The tier label is a total function of the tool count (the N-9 deadband bands).
        let mut civ = two_civ_state().civs[0].clone();
        civ.tool_count = 0;
        assert_eq!(tech_tier_label(&civ), "pre-tool");
        civ.tool_count = 2;
        assert_eq!(tech_tier_label(&civ), "foundational");
        civ.tool_count = 4;
        assert_eq!(tech_tier_label(&civ), "developing");
        civ.tool_count = 8;
        assert_eq!(tech_tier_label(&civ), "industrial");
        civ.tool_count = 20;
        assert_eq!(tech_tier_label(&civ), "advanced");
    }
}
