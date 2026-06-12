//! The V-2 SCIENCE & KNOWLEDGE data tab (M8.7) — a pure deterministic LIVE-SUMMARY view (V-1) over the
//! mirror's latest [`RenderStateView::knowledge`] aggregates (the bounded per-`(cell, civ)`
//! [`KnowledgeSummaryRenderView`]s the core exposes).
//!
//! # What this tab renders (V-2)
//!
//! Two panes over the middle band (V-1: a LEFT LIST pane + a RIGHT DETAIL pane, scannable summaries —
//! NEVER the post-run report's deep per-cell tables):
//!
//! * **LIST pane** — the discovered RELATIONS, one row each, as `status-glyph + after-the-fact name +
//!   holding civ` (V-2). A "relation" here is one sampled knowledge-graph node from a `(cell, civ)`
//!   arena's [`KnowledgeSummaryRenderView::top_nodes`] (the bounded per-node identity sample the feed
//!   commits); its after-the-fact NAME is templated from the committed `(band, sign)` identity ranks
//!   (N-9/N-4 — a renderer-side label over the aggregate, never a new kernel fact), and its HOLDING CIV
//!   is recovered from the arena's position in the `n_cells * n_civ` row-major `knowledge` Vec (the
//!   feed's declared order, D-3 — no `HashMap` iteration). Scrollable: the loop owns the scroll offset,
//!   this module renders the window given a `selection` index.
//! * **DETAIL pane** — the SELECTED relation's lineage (V-2): the holding arena's dependency parents
//!   (`DependsOn` edge count + max dependency depth), a confirming-evidence summary (the arena's
//!   confirmed / derived-channel tallies), and the relation's entrenchment band — followed by the
//!   GLOBAL status tallies (relations summed by status across every arena). Summary-level only
//!   (counts / top-N / status), NEVER the full per-cell graph (R-1).
//!
//! Empty (no arena exposes any sampled relation) ⇒ the V-6 placeholder `"no relations discovered yet"`.
//!
//! # Discipline
//!
//! READ-ONLY (G-1): every label is templated from the committed aggregates + after-the-fact names
//! (N-9/N-9a); no kernel fact is invented. PURE / TOTAL / no-panic (D-4) and deterministic / byte-stable
//! at a fixed canvas (G-7 / D-3): the relation order is the feed's declared `knowledge` order, the
//! `top_nodes` slot order, with NO `HashMap` iteration and no clock / RNG. Width-1-safe via
//! [`crate::width`].

use ages_tellings::feed_read::{
    KnowledgeNodeIdentityView, KnowledgeSummaryRenderView, RenderStateView,
};

use crate::panes::sidebar::civ_name;
use crate::width::truncate_to_width;

/// The V-6 empty-state placeholder (no arena exposes a sampled relation yet).
const EMPTY_PLACEHOLDER: &str = "no relations discovered yet";

/// The confirmation-lifecycle status of a sampled relation, derived from a node's committed identity
/// ranks (N-5/E-1 status family, projected onto the bounded per-node sample the feed commits). The
/// glyph + label are renderer-side after-the-fact names (N-9), never a kernel status record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationStatus {
    /// A confirmation-lifecycle rank `1` node — a confirmed relation.
    Confirmed,
    /// A confirmation-lifecycle rank `2` node — an overturned / falsified relation.
    Overturned,
    /// A confirmation-lifecycle rank `0` node — a proposed (un-confirmed) hypothesis.
    Proposed,
}

impl RelationStatus {
    /// Classify a sampled node's status from its committed `confirmation` rank (`0` Proposed, `1`
    /// Confirmed, `2` Overturned). An unrecognized / future rank is treated as Proposed (the most
    /// conservative live status — the relation still prints, never dropped, NF-7).
    #[must_use]
    pub const fn of_node(node: &KnowledgeNodeIdentityView) -> Self {
        match node.confirmation {
            1 => Self::Confirmed,
            2 => Self::Overturned,
            _ => Self::Proposed,
        }
    }

    /// The width-1 status GLYPH for the LIST row (V-2). ASCII, fixed-cell-safe (each is display-width-1).
    #[must_use]
    pub const fn glyph(self) -> char {
        match self {
            Self::Confirmed => '+',
            Self::Overturned => 'x',
            Self::Proposed => '?',
        }
    }

    /// The verbatim status word for the DETAIL summary (a renderer-side after-the-fact label, N-9).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Overturned => "overturned",
            Self::Proposed => "proposed",
        }
    }
}

/// One flattened, after-the-fact-labelled relation row, derived from a single sampled node within a
/// `(cell, civ)` arena (V-2). Carries enough to render its LIST row and to recover its holding arena for
/// the DETAIL lineage. Construction order is the feed's declared order (arena order, then `top_nodes`
/// slot order), so the relation list is byte-stable for identical input (D-3).
#[derive(Clone, Debug, PartialEq)]
pub struct RelationRow {
    /// The relation's derived confirmation-lifecycle status.
    pub status: RelationStatus,
    /// The after-the-fact relation NAME, templated from the node's committed `(band, sign)` ranks
    /// (N-9/N-4) — a renderer label over the aggregate, never a kernel name.
    pub name: String,
    /// The holding civ's ordinal (recovered from the arena's row-major position in `knowledge`).
    pub civ_index: usize,
    /// The index of the holding arena within [`RenderStateView::knowledge`] (for the DETAIL lineage).
    pub arena_index: usize,
}

impl RelationRow {
    /// The LIST row text: `status-glyph + after-the-fact name + holding civ` (V-2).
    #[must_use]
    pub fn list_text(&self) -> String {
        format!(
            "{} {} — {}",
            self.status.glyph(),
            self.name,
            civ_name(self.civ_index)
        )
    }
}

/// Template an after-the-fact relation NAME from a node's committed qualitative `(band, sign)` identity
/// ranks (N-9/N-4) — a renderer-side label over the aggregate, never a kernel name. The strength band
/// (`0` Unknown … `4` Strong) and the sign (`0` Unknown, `1` Positive, `2` Negative) are read VERBATIM
/// and named from fixed renderer templates; an out-of-range rank falls through to a generic, raw-rank
/// surfacing form so the relation still prints (NF-7, never dropped).
#[must_use]
pub fn relation_name(node: &KnowledgeNodeIdentityView) -> String {
    let strength = match node.band {
        0 => "unmeasured",
        1 => "faint",
        2 => "moderate",
        3 => "marked",
        4 => "strong",
        other => return format!("relation (band {other})"),
    };
    let sign = match node.sign {
        0 => "association",
        1 => "reinforcing link",
        2 => "opposing link",
        other => return format!("{strength} relation (sign {other})"),
    };
    format!("{strength} {sign}")
}

/// A coarse renderer-side ENTRENCHMENT band label (V-2) over a `(cell, civ)` arena's committed
/// `entrenchment` rank (`0..=3`), read VERBATIM and named from a fixed template (N-9). An out-of-range
/// rank surfaces its raw value rather than being dropped.
#[must_use]
pub fn entrenchment_band(rank: u8) -> String {
    match rank {
        0 => "unentrenched".to_string(),
        1 => "settling".to_string(),
        2 => "entrenched".to_string(),
        3 => "canonical".to_string(),
        other => format!("entrenchment {other}"),
    }
}

/// Global relation status tallies (V-2) — relations summed by derived status across every arena's
/// sampled `top_nodes`. Counts only; the full per-cell graph is never surfaced (R-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusTally {
    /// Count of confirmed sampled relations.
    pub confirmed: usize,
    /// Count of overturned / falsified sampled relations.
    pub overturned: usize,
    /// Count of proposed (un-confirmed) sampled relations.
    pub proposed: usize,
}

impl StatusTally {
    /// Fold one relation's status into the running tally.
    fn record(&mut self, status: RelationStatus) {
        match status {
            RelationStatus::Confirmed => self.confirmed += 1,
            RelationStatus::Overturned => self.overturned += 1,
            RelationStatus::Proposed => self.proposed += 1,
        }
    }
}

/// Flatten the mirror's `knowledge` arenas into the ordered RELATION rows (V-2), in the feed's DECLARED
/// order (arena order within the `n_cells * n_civ` row-major Vec, then `top_nodes` slot order) so the
/// result is byte-stable for identical input (D-3 — no `HashMap` iteration).
///
/// The holding civ for arena index `i` is `i % n_civ` (the `knowledge` Vec is cell-major: index
/// `cell * n_civ + civ`). With `n_civ == 0` (a degenerate header-only / no-civ state) no arena can
/// belong to a civ, so no rows are produced (the V-6 placeholder then applies).
#[must_use]
pub fn relation_rows(state: &RenderStateView) -> Vec<RelationRow> {
    let n_civ = state.global.n_civ as usize;
    let mut rows = Vec::new();
    if n_civ == 0 {
        return rows;
    }
    for (arena_index, arena) in state.knowledge.iter().enumerate() {
        let civ_index = arena_index % n_civ;
        for node in &arena.top_nodes {
            rows.push(RelationRow {
                status: RelationStatus::of_node(node),
                name: relation_name(node),
                civ_index,
                arena_index,
            });
        }
    }
    rows
}

/// The GLOBAL status tally over every sampled relation (V-2), in declared order.
#[must_use]
pub fn status_tally(rows: &[RelationRow]) -> StatusTally {
    let mut tally = StatusTally::default();
    for row in rows {
        tally.record(row.status);
    }
    tally
}

/// Clamp a raw selection index to a valid row position, or `None` when there are no rows.
#[must_use]
fn clamp_selection(selection: usize, row_count: usize) -> Option<usize> {
    if row_count == 0 {
        None
    } else {
        Some(selection.min(row_count - 1))
    }
}

/// Render the SCIENCE & KNOWLEDGE tab content (V-2) as `(LIST lines, DETAIL lines)` — the two panes the
/// data-tab loop blits into the middle band (V-1). Both pane vectors are hard-truncated to `panel_width`
/// (width-1-safe, G-5/G-5a) and are pure / deterministic / byte-stable for identical `(state, selection,
/// panel_width)` (G-7 / D-3).
///
/// * `selection` is the loop-owned selection index into the (windowed) relation list; it is CLAMPED to
///   range here, so an out-of-range value is defined (it pins to the last relation). The loop owns the
///   scroll offset; this returns the full ordered LIST and lets the loop window it.
/// * Empty (no arena exposes a sampled relation) ⇒ both panes render the V-6 placeholder
///   `"no relations discovered yet"`.
#[must_use]
pub fn render_science_tab(
    state: &RenderStateView,
    selection: usize,
    panel_width: usize,
) -> (Vec<String>, Vec<String>) {
    let rows = relation_rows(state);
    let Some(selected) = clamp_selection(selection, rows.len()) else {
        let empty = vec![truncate_to_width(EMPTY_PLACEHOLDER, panel_width)];
        return (empty.clone(), empty);
    };

    let list: Vec<String> = rows
        .iter()
        .map(|row| truncate_to_width(&row.list_text(), panel_width))
        .collect();

    let detail = detail_lines(state, &rows, selected, panel_width);
    (list, detail)
}

/// Build the DETAIL pane lines (V-2) for the SELECTED relation: its lineage (dependency parents + max
/// depth, a confirming-evidence summary, the entrenchment band) over the holding arena, followed by the
/// GLOBAL status tallies. Summary-level only — never the full per-cell graph (R-1).
fn detail_lines(
    state: &RenderStateView,
    rows: &[RelationRow],
    selected: usize,
    panel_width: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // `selected` is clamped to `rows.len() - 1` by the caller, so the `get` is defensive only.
    if let Some(row) = rows.get(selected) {
        lines.push(format!("{} [{}]", row.name, row.status.label()));
        lines.push(format!("holder: {}", civ_name(row.civ_index)));
        if let Some(arena) = state.knowledge.get(row.arena_index) {
            lines.extend(lineage_lines(arena));
        }
    }
    // The GLOBAL status tallies (relations by status across every arena, V-2).
    let tally = status_tally(rows);
    lines.push(format!(
        "global: {} confirmed / {} overturned / {} proposed",
        tally.confirmed, tally.overturned, tally.proposed
    ));
    lines
        .iter()
        .map(|l| truncate_to_width(l, panel_width))
        .collect()
}

/// The SELECTED relation's lineage summary (V-2) over its holding arena: dependency parents
/// (`DependsOn` edge count + max dependency depth), a confirming-evidence summary (confirmed-node +
/// derived-channel tallies), and the entrenchment band. Summary-level only (R-1).
fn lineage_lines(arena: &KnowledgeSummaryRenderView) -> Vec<String> {
    vec![
        format!(
            "parents: {} deps, depth {}",
            arena.depends_on_edges, arena.max_depth
        ),
        format!(
            "evidence: {} confirmed, {} channels",
            arena.confirmed, arena.derived_channels
        ),
        format!("entrenchment: {}", entrenchment_band(arena.entrenchment)),
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::{parse_record, EventView};

    /// Build a `RenderStateView` from a synthetic single-keyframe record, with the supplied
    /// `n_civ` / `n_cells` / `knowledge` JSON spliced in. The header carries the supported feed schema
    /// version so `parse_record` accepts it (mirrors the civ_detail pane test harness).
    fn snapshot(n_civ: u32, n_cells: u32, knowledge_json: &str, map_len: usize) -> RenderStateView {
        let zeros = vec!["0.0"; map_len].join(",");
        let izeros = vec!["0"; map_len].join(",");
        let kf = format!(
            r#"{{"type":"Keyframe","macro_tick":1,"epoch":"civilizational","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":{n_civ},"n_cells":{n_cells},"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":1.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":24.0,"orbital_period":365.0}}}},"map":{{"surface_temp":[{zeros}],"albedo":[{zeros}],"pressure":[{zeros}],"sea_level":[{zeros}],"continental_area":[{zeros}],"radiation_dose":[{zeros}],"mineral_stocks":[{zeros}],"nutrient":[{zeros}],"gpp":[{zeros}],"population":[{zeros}],"carrying_capacity":[{zeros}],"influence_peak":[{izeros}],"mortality":[{zeros}]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":{knowledge_json},"figures":[]}}}}"#
        );
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":1,"n_cells":{n_cells},"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{}}}"#,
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

    /// One arena JSON with the given `top_nodes` body and tallies (the rest zeroed).
    fn arena(
        top_nodes: &str,
        depends_on: u32,
        max_depth: u32,
        confirmed: u32,
        entrench: u8,
    ) -> String {
        format!(
            r#"{{"confirmed":{confirmed},"overturned":0,"proposed":0,"mythologized":0,"corrupted":0,"unease":0,"entrenchment":{entrench},"depends_on_edges":{depends_on},"refines_edges":0,"contradicts_edges":0,"derived_channels":2,"max_depth":{max_depth},"derived_node_count":0,"top_nodes":[{top_nodes}]}}"#
        )
    }

    /// A node identity JSON.
    fn node(band: u8, sign: u8, confirmation: u8) -> String {
        format!(r#"{{"band":{band},"sign":{sign},"confirmation":{confirmation}}}"#)
    }

    #[test]
    fn non_empty_list_has_glyph_name_and_civ() {
        // n_civ=2, n_cells=1 -> 2 arenas (civ 0, civ 1). Arena 0: a confirmed strong reinforcing link.
        let a0 = arena(&node(4, 1, 1), 3, 2, 1, 2);
        let a1 = arena(&node(2, 2, 0), 0, 0, 0, 0);
        let knowledge = format!("[{a0},{a1}]");
        let snap = snapshot(2, 1, &knowledge, 1);
        let (list, detail) = render_science_tab(&snap, 0, 60);
        assert_eq!(list.len(), 2);
        // First row: confirmed glyph '+', the after-the-fact name, holding Civ A.
        assert!(
            list[0].starts_with('+'),
            "status glyph leads the row: {}",
            list[0]
        );
        assert!(
            list[0].contains("strong reinforcing link"),
            "name: {}",
            list[0]
        );
        assert!(list[0].contains("Civ A"), "holding civ: {}", list[0]);
        // Second row belongs to civ 1 (arena_index 1 % n_civ 2 == 1).
        assert!(list[1].contains("Civ B"), "holding civ: {}", list[1]);
        // DETAIL surfaces the lineage + global tallies for the selected (first) relation.
        assert!(detail.iter().any(|l| l.contains("confirmed")));
        assert!(detail.iter().any(|l| l.contains("parents")));
        assert!(detail.iter().any(|l| l.contains("entrenchment")));
        assert!(detail.iter().any(|l| l.contains("global:")));
        for l in list.iter().chain(detail.iter()) {
            assert!(crate::width::str_width(l) <= 60);
        }
    }

    #[test]
    fn empty_knowledge_renders_v6_placeholder() {
        let snap = snapshot(1, 1, "[]", 1);
        let (list, detail) = render_science_tab(&snap, 0, 40);
        assert_eq!(list, vec![EMPTY_PLACEHOLDER.to_string()]);
        assert_eq!(detail, vec![EMPTY_PLACEHOLDER.to_string()]);
    }

    #[test]
    fn arena_with_no_sampled_nodes_is_empty_v6() {
        // Arenas exist but expose no top_nodes -> no relations -> the V-6 placeholder.
        let a0 = arena("", 0, 0, 0, 0);
        let snap = snapshot(1, 1, &format!("[{a0}]"), 1);
        let (list, _) = render_science_tab(&snap, 5, 40);
        assert_eq!(list, vec![EMPTY_PLACEHOLDER.to_string()]);
    }

    #[test]
    fn no_civ_state_produces_no_relations() {
        // n_civ == 0 -> no arena can belong to a civ -> the V-6 placeholder (even if arenas existed).
        let snap = snapshot(0, 0, "[]", 0);
        let (list, _) = render_science_tab(&snap, 0, 40);
        assert_eq!(list, vec![EMPTY_PLACEHOLDER.to_string()]);
    }

    #[test]
    fn selection_clamps_past_the_end() {
        let a0 = arena(&format!("{},{}", node(1, 0, 0), node(3, 2, 2)), 1, 1, 0, 1);
        let snap = snapshot(1, 1, &format!("[{a0}]"), 1);
        // selection far past the end pins to the LAST relation (the overturned node).
        let (_, detail) = render_science_tab(&snap, 999, 60);
        assert!(
            detail.iter().any(|l| l.contains("overturned")),
            "{detail:?}"
        );
    }

    #[test]
    fn byte_stable_for_identical_input() {
        let a0 = arena(&node(4, 1, 1), 2, 1, 1, 3);
        let a1 = arena(&node(0, 0, 0), 0, 0, 0, 0);
        let snap = snapshot(2, 1, &format!("[{a0},{a1}]"), 1);
        let first = render_science_tab(&snap, 1, 50);
        let second = render_science_tab(&snap, 1, 50);
        assert_eq!(first, second);
    }

    #[test]
    fn relation_name_is_total_for_out_of_range_ranks() {
        // An out-of-range band / sign still produces a printable, raw-surfacing name (NF-7).
        let n = KnowledgeNodeIdentityView {
            band: 9,
            sign: 0,
            confirmation: 0,
        };
        assert!(relation_name(&n).contains("band 9"));
        let n2 = KnowledgeNodeIdentityView {
            band: 2,
            sign: 9,
            confirmation: 0,
        };
        assert!(relation_name(&n2).contains("sign 9"));
    }

    #[test]
    fn entrenchment_band_is_total() {
        assert_eq!(entrenchment_band(0), "unentrenched");
        assert_eq!(entrenchment_band(3), "canonical");
        assert!(entrenchment_band(7).contains('7'));
    }

    #[test]
    fn status_glyphs_are_width_one() {
        for s in [
            RelationStatus::Confirmed,
            RelationStatus::Overturned,
            RelationStatus::Proposed,
        ] {
            assert_eq!(crate::width::char_width(s.glyph()), Some(1));
        }
    }
}
