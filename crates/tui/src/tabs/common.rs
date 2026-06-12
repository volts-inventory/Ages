//! The shared DATA-TAB COMPACTION layout (§15 V-6(c)) for tabs 4-7 (Science / Technology / Culture /
//! Life) — how a data tab's `(list, detail)` content maps onto the middle-band regions as the terminal
//! narrows, and the focus predicate the loop's re-clamp reads.
//!
//! # The V-6(c) compaction split (mirrors the L-7/L-8 degrade order)
//!
//! A data tab repurposes the middle band as a LEFT LIST pane + a RIGHT DETAIL pane (V-1). As width
//! drops it degrades in a fixed order, the DETAIL pane giving way FIRST (just as the sidebar is the
//! first to give in L-8), and the World/map tab is the LAST to shrink (V-6(c) / L-8):
//!
//! * **LIST | DETAIL** ([`DataPaneSplit::ListDetail`]) — at full width the LIST goes in the LEFT (map)
//!   region and the DETAIL in the RIGHT (sidebar) region, divided by the L-1 rule. The two-pane model.
//! * **LIST-ONLY** / **SINGLE-PANE** ([`DataPaneSplit::ListOnly`]) — below the compact width threshold
//!   (L-6) the DETAIL pane is DROPPED: only the LIST is shown, in the surviving (map) region, which then
//!   becomes a single-pane scroll list as it narrows further. The data tab is now SINGLE-PANE.
//!
//! The two visual stages V-6(c) names — "drops its DETAIL pane first (list-only)" then "becomes a
//! single-pane scroll list" — are the SAME content decision from the data tab's side (only the LIST is
//! laid out); the further narrowing is the MAP region shrinking, which `regions.rs` already owns (the
//! map/World tab shrinks LAST). So the data tab's pane axis is just 2 → 1.
//!
//! # The permanently-engaged predicate (S-6(c))
//!
//! When the split collapses to [`DataPaneSplit::ListOnly`] the tab has ONE focusable pane, so per V-6
//! it is PERMANENTLY ENGAGED: [`DataPaneSplit::is_single_pane`] is the predicate the loop feeds to
//! [`crate::input::focus::PaneFocus::reclamp_for_pane_count`] (with [`DataPaneSplit::pane_count`]) so a
//! compaction that drops the ENGAGED (detail) pane re-clamps focus to the surviving LIST pane and the
//! now-single-pane tab becomes permanently engaged (V-6(c) / S-6(c) "re-clamp focus to the surviving
//! pane"). On re-expansion the loop reclamps back to 2 panes and the tab returns to NAV with the
//! primary (list) pane highlighted (V-6(c)).
//!
//! # Discipline
//!
//! PURE / TOTAL / no-panic (D-4) and deterministic / byte-stable for identical inputs (G-7 / D-3): the
//! split is a fixed function of the layout state (never a hash/map iteration), and every line placed is
//! hard-truncated to its region width via [`crate::width`] so nothing bleeds (G-5/G-5a / L-8). The
//! World/map tab's own degrade lives in `regions.rs`; this module handles ONLY the data tabs 4-7.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (V-6(c), S-6(c), L-7/L-8); a
//! module-scoped allow is cleaner than backticking every token (mirrors `crate::tabs::science`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crate::regions::Regions;
use crate::width::truncate_to_width;

/// How a data tab's `(list, detail)` content is laid out across the middle band at the current width
/// (V-6(c)). A fixed two-state axis: the two-pane LIST | DETAIL split, or the single-pane LIST-ONLY
/// form once the detail pane has been dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataPaneSplit {
    /// Full width: LIST in the left (map) region, DETAIL in the right (sidebar) region (V-1). Two panes.
    /// The DEFAULT split (the un-degraded full-width data tab).
    #[default]
    ListDetail,
    /// Below the compact threshold (L-6): the DETAIL pane is DROPPED — only the LIST is shown in the
    /// surviving region, becoming a single-pane scroll list as it narrows further (V-6(c)). One pane.
    ListOnly,
}

impl DataPaneSplit {
    /// The number of FOCUSABLE panes this split exposes (K-9b) — `2` for [`Self::ListDetail`], `1` for
    /// [`Self::ListOnly`]. The count the loop feeds to
    /// [`crate::input::focus::PaneFocus::reclamp_for_pane_count`] so focus re-clamps when the detail
    /// pane drops (S-6(c)).
    #[must_use]
    pub const fn pane_count(self) -> usize {
        match self {
            Self::ListDetail => 2,
            Self::ListOnly => 1,
        }
    }

    /// `true` when the data tab has collapsed to a SINGLE pane (the detail pane dropped) — the predicate
    /// V-6(c) / S-6(c): a single-pane data tab is PERMANENTLY ENGAGED. The loop reads this to decide the
    /// permanently-engaged re-clamp (mirrors [`crate::input::focus::PaneFocus::is_single_pane`]).
    #[must_use]
    pub const fn is_single_pane(self) -> bool {
        matches!(self, Self::ListOnly)
    }
}

/// Decide the data-tab pane split for the current layout (V-6(c)). The DETAIL pane survives ONLY while
/// the framed SIDEBAR region survives: whenever a non-zero-width sidebar is present the split is
/// LIST | DETAIL; once the sidebar has dropped (the L-8 WIDTH degrade, `sidebar.width == 0`) the detail
/// pane is dropped FIRST and the tab is LIST-ONLY / single-pane.
///
/// The DETAIL rides the SIDEBAR (V-6(c)): the sole source of truth is the sidebar region's SURVIVAL, NOT
/// the [`DegradeMode`](crate::regions::DegradeMode). A [`Compact`](crate::regions::DegradeMode::Compact)
/// frame can be HEIGHT-driven (a short-but-WIDE terminal, where the sidebar keeps its full nominal width)
/// OR sit in the abbreviated-sidebar WIDTH window (~60..71 cols, where the sidebar SURVIVES at
/// `>= MIN_SIDEBAR_WIDTH`). In BOTH cases the sidebar region is fully present and painted on the other
/// tabs, so the detail must ride it — gating on `degrade == Full` would wrongly blank a present sidebar
/// column. The detail drops ONLY when the sidebar itself drops (a WIDTH degrade to `sidebar.width == 0`).
///
/// The World/map tab shrinks LAST and is NOT a data tab — its degrade lives in `regions.rs`; this
/// decision is for tabs 4-7 only. In [`Banner`](crate::regions::DegradeMode::Banner) there is no middle
/// band to split, so the caller paints the banner and never reaches this; the sidebar is zero-width
/// there, so we classify it LIST-ONLY for totality.
#[must_use]
pub fn data_pane_split(regions: &Regions) -> DataPaneSplit {
    // The DETAIL pane rides the sidebar region (V-6(c)): it is present exactly while the sidebar survived
    // (a non-zero width sidebar — at Full width OR an abbreviated/short-but-wide Compact frame), and goes
    // ONLY when the sidebar drops under WIDTH pressure (L-8). The degrade mode is NOT consulted: a
    // HEIGHT-driven Compact frame keeps a full sidebar, so the detail must survive with it.
    if regions.sidebar.width > 0 {
        DataPaneSplit::ListDetail
    } else {
        DataPaneSplit::ListOnly
    }
}

/// The placed content for a data tab's middle band: the LIST lines bound for the map region, and the
/// DETAIL lines bound for the sidebar region (empty when the detail pane is dropped, V-6(c)). Each
/// vector is hard-truncated to its region width (width-1-safe, G-5a / L-8). The caller blits `map_lines`
/// into `FrameContent.map` and `detail_lines` into `FrameContent.sidebar`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DataTabPlacement {
    /// LIST lines for the LEFT (map) region — always present (the LIST is the last pane to go).
    pub map_lines: Vec<String>,
    /// DETAIL lines for the RIGHT (sidebar) region — EMPTY when the split is LIST-ONLY (detail dropped).
    pub detail_lines: Vec<String>,
    /// The split chosen for this layout (so the caller can drive the focus re-clamp, S-6(c)).
    pub split: DataPaneSplit,
}

/// Lay out a data tab's `(list, detail)` content into the middle-band regions per the current
/// [`Regions`] / [`DegradeMode`](crate::regions::DegradeMode) (V-6(c)) — the helper the loop's
/// `build_data_tab` calls.
///
/// * At [`DataPaneSplit::ListDetail`] the LIST is truncated to the MAP region width and the DETAIL to
///   the SIDEBAR region width, so each pane fits its column with no bleed (L-8).
/// * At [`DataPaneSplit::ListOnly`] the DETAIL is DROPPED (an empty vector) and the LIST is truncated to
///   the surviving MAP region width — the single-pane scroll list (V-6(c)).
///
/// Pure / deterministic / byte-stable for identical `(list, detail, regions)` (G-7 / D-3): the split is
/// a fixed function of the layout and the per-line truncation is deterministic. WIDTH-1-SAFE: a zero or
/// one-column region yields clipped (or empty) lines, never a panic or a bleed.
#[must_use]
pub fn layout_data_tab(list: &[String], detail: &[String], regions: &Regions) -> DataTabPlacement {
    let split = data_pane_split(regions);
    let map_w = usize::from(regions.map.width);
    let map_lines: Vec<String> = list.iter().map(|l| truncate_to_width(l, map_w)).collect();

    let detail_lines = match split {
        DataPaneSplit::ListDetail => {
            let sidebar_w = usize::from(regions.sidebar.width);
            detail
                .iter()
                .map(|l| truncate_to_width(l, sidebar_w))
                .collect()
        }
        // Detail pane DROPPED (V-6(c)): nothing rides the (now absent) sidebar region.
        DataPaneSplit::ListOnly => Vec::new(),
    };

    DataTabPlacement {
        map_lines,
        detail_lines,
        split,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::regions::{DegradeMode, LayoutFlags};
    use crate::width::str_width;

    /// A sample data tab's `(list, detail)` content.
    fn sample() -> (Vec<String>, Vec<String>) {
        let list = vec![
            "+ strong reinforcing link — Civ A".to_string(),
            "? faint association — Civ B".to_string(),
        ];
        let detail = vec![
            "strong reinforcing link [confirmed]".to_string(),
            "holder: Civ A".to_string(),
            "parents: 3 deps, depth 2".to_string(),
        ];
        (list, detail)
    }

    #[test]
    fn full_width_lays_out_list_then_detail() {
        // V-6(c): at the full frame the data tab is LIST | DETAIL — list in the map region, detail in the
        // sidebar region.
        let regions = Regions::compute(74, 40, LayoutFlags::default());
        assert_eq!(regions.degrade, DegradeMode::Full);
        let (list, detail) = sample();
        let placed = layout_data_tab(&list, &detail, &regions);
        assert_eq!(placed.split, DataPaneSplit::ListDetail);
        assert_eq!(placed.map_lines.len(), list.len());
        assert_eq!(placed.detail_lines.len(), detail.len(), "detail present");
        // Each pane fits its region width (no bleed, L-8).
        for l in &placed.map_lines {
            assert!(str_width(l) <= usize::from(regions.map.width));
        }
        for l in &placed.detail_lines {
            assert!(str_width(l) <= usize::from(regions.sidebar.width));
        }
    }

    #[test]
    fn abbreviated_sidebar_window_keeps_the_detail_pane() {
        // V-6(c) / FIX: in the abbreviated-sidebar WIDTH window (~60..71 cols) the sidebar SURVIVES at a
        // narrowed width while the frame reports DegradeMode::Compact. The DETAIL rides the sidebar, so it
        // MUST survive here — gating on `degrade == Full` (the old bug) wrongly blanked the present sidebar.
        let regions = Regions::compute(65, 40, LayoutFlags::default());
        assert_eq!(
            regions.degrade,
            DegradeMode::Compact,
            "the abbreviated-sidebar window is a (width-driven) Compact frame"
        );
        assert!(
            regions.sidebar.width > 0,
            "the sidebar SURVIVES (abbreviated, >= MIN_SIDEBAR_WIDTH) in this window"
        );
        let (list, detail) = sample();
        let placed = layout_data_tab(&list, &detail, &regions);
        assert_eq!(
            placed.split,
            DataPaneSplit::ListDetail,
            "the detail rides the surviving sidebar (V-6(c)) even under a Compact degrade"
        );
        assert_eq!(
            placed.detail_lines.len(),
            detail.len(),
            "detail present while the sidebar survives"
        );
        for l in &placed.detail_lines {
            assert!(str_width(l) <= usize::from(regions.sidebar.width));
        }
    }

    #[test]
    fn short_but_wide_frame_keeps_the_detail_pane() {
        // V-6(c) / FIX: a SHORT-but-WIDE terminal degrades by HEIGHT (the legend/log collapse) to
        // DegradeMode::Compact while the FULL-width sidebar is untouched (the middle band shrinks LAST).
        // The detail must ride the present sidebar — a height-driven Compact must NOT drop it.
        let regions = Regions::compute(74, 39, LayoutFlags::default());
        assert_eq!(
            regions.degrade,
            DegradeMode::Compact,
            "one row short is a height-driven Compact frame"
        );
        assert!(
            regions.sidebar.width > 0,
            "the wide frame keeps its full sidebar (the middle band shrinks LAST)"
        );
        let (list, detail) = sample();
        let placed = layout_data_tab(&list, &detail, &regions);
        assert_eq!(
            placed.split,
            DataPaneSplit::ListDetail,
            "a height-driven Compact keeps the detail (the sidebar survives, V-6(c))"
        );
        assert_eq!(placed.detail_lines.len(), detail.len(), "detail present");
    }

    #[test]
    fn below_compact_threshold_drops_the_detail_pane() {
        // V-6(c): below 60 cols the sidebar drops, so the DETAIL pane is dropped FIRST -> list-only.
        let regions = Regions::compute(55, 40, LayoutFlags::default());
        assert_eq!(
            regions.sidebar.width, 0,
            "sidebar dropped under width pressure"
        );
        let (list, detail) = sample();
        let placed = layout_data_tab(&list, &detail, &regions);
        assert_eq!(placed.split, DataPaneSplit::ListOnly);
        assert!(placed.detail_lines.is_empty(), "detail pane dropped");
        // The LIST survives in the (widened) map region.
        assert_eq!(placed.map_lines.len(), list.len());
        for l in &placed.map_lines {
            assert!(str_width(l) <= usize::from(regions.map.width));
        }
    }

    #[test]
    fn narrower_still_is_single_pane_scroll_list() {
        // V-6(c): narrower still the map region shrinks (the World/map tab shrinks LAST) but the data tab
        // stays a single-pane scroll list — only the LIST, clipped to the surviving width.
        let regions = Regions::compute(40, 40, LayoutFlags::default());
        let (list, detail) = sample();
        let placed = layout_data_tab(&list, &detail, &regions);
        assert_eq!(placed.split, DataPaneSplit::ListOnly);
        assert!(placed.detail_lines.is_empty());
        for l in &placed.map_lines {
            assert!(str_width(l) <= usize::from(regions.map.width));
        }
    }

    #[test]
    fn single_pane_predicate_and_pane_count_track_the_split() {
        // S-6(c): the predicate the loop reads — ListDetail is two panes (not single), ListOnly is the
        // single permanently-engaged pane.
        assert_eq!(DataPaneSplit::ListDetail.pane_count(), 2);
        assert!(!DataPaneSplit::ListDetail.is_single_pane());
        assert_eq!(DataPaneSplit::ListOnly.pane_count(), 1);
        assert!(DataPaneSplit::ListOnly.is_single_pane());
    }

    #[test]
    fn single_pane_reclamp_makes_focus_permanently_engaged_s6c() {
        // V-6(c) / S-6(c): feeding the single-pane count to a focus that had the DETAIL pane engaged
        // re-clamps to the surviving LIST pane and becomes permanently engaged.
        use crate::input::focus::{PaneFocus, VertDir};
        let mut focus = PaneFocus::initial(DataPaneSplit::ListDetail.pane_count());
        focus.highlight_move(VertDir::Down); // highlight the detail pane (index 1)
        focus.engage();
        assert_eq!(focus.highlighted(), 1);
        assert!(focus.is_engaged());
        // Detail pane drops -> reclamp to the ListOnly pane count.
        focus.reclamp_for_pane_count(DataPaneSplit::ListOnly.pane_count());
        assert!(focus.is_single_pane(), "now single-pane");
        assert!(focus.is_engaged(), "permanently engaged (V-6/S-6(c))");
        assert_eq!(focus.highlighted(), 0, "the surviving LIST pane");
    }

    #[test]
    fn width_one_safe_layout() {
        // WIDTH-1-SAFE / G-5a: at narrow widths the placement never produces a line wider than its
        // region and never panics.
        let (list, detail) = sample();
        for w in [36u16, 40, 55, 60, 74] {
            let regions = Regions::compute(w, 40, LayoutFlags::default());
            let placed = layout_data_tab(&list, &detail, &regions);
            for l in &placed.map_lines {
                assert!(str_width(l) <= usize::from(regions.map.width));
            }
            for l in &placed.detail_lines {
                assert!(str_width(l) <= usize::from(regions.sidebar.width));
            }
        }
    }

    #[test]
    fn byte_stable_for_identical_input() {
        // D-3 / G-7: identical (list, detail, regions) -> identical placement.
        let regions = Regions::compute(74, 40, LayoutFlags::default());
        let (list, detail) = sample();
        let a = layout_data_tab(&list, &detail, &regions);
        let b = layout_data_tab(&list, &detail, &regions);
        assert_eq!(a, b);
    }
}
