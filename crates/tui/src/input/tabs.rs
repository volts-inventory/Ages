//! `input::tabs` — the 7-tab model + the PER-TAB focus-state store (REQUIREMENTS-TUI.md §3 L-4, §8
//! K-7/K-9a/K-9b/K-11).
//!
//! This module owns the TAB axis of the input state machine: the fixed 7-tab set (L-4), the number-key
//! jump (1-9; 1-7 occupied, 8-9 reserved → no-op), the Tab / Shift-Tab cycle (K-9a, wrapping), and the
//! store that keeps EACH tab's own focus state (NAV/ENGAGED level + highlighted pane + selection + scroll
//! offset). Switching tabs NEVER moves pane focus (K-7/K-9a) — it only changes which tab's preserved
//! state is active, restoring the target tab's state verbatim (K-9b/K-11/D-3).
//!
//! Per-tab pane sets and their FIXED canonical NAV order (K-9b "primary first"):
//! - World          : log → map → sidebar
//! - Civilizations  : civ-list → detail
//! - Planet         : card (SINGLE pane → permanently ENGAGED, V-6)
//! - Science        : relations-list → detail
//! - Technology     : capabilities-list → detail
//! - Culture        : culture → diplomacy-matrix
//! - Life           : lineages/figures-list → detail
//!
//! Everything here is PURE VIEW state (G-7 / D-3): it never touches the feed or the run. No terminal IO,
//! no rendering — the (later) PACE-CLOCK paint loop reads this state to drive the frame.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (L-4, K-7/K-9a/K-9b, NAV/ENGAGED);
//! a module-scoped allow is cleaner than backticking every token (mirrors `crate::lifecycle` /
//! `crate::pace`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// `pub mod input;`). `Tab` is a CLOSED enum — matched exhaustively, so every tab is handled with no
// fallthrough.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crate::input::focus::PaneFocus;

/// The 7 tabbed views (L-4), in their fixed bar order (1 World … 7 Life). A CLOSED enum: the number-key
/// jump (K-7), the Tab/Shift-Tab cycle (K-9a), and the per-tab store all enumerate it exhaustively, so a
/// new tab is a single edit here that the match arms force every site to handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    /// 1 — map-centric world view (§4). Panes: log → map → sidebar.
    World,
    /// 2 — per-civ sidebar + detail (§6). Panes: civ-list → detail.
    Civilizations,
    /// 3 — planet + species cards (§5). SINGLE pane (permanently engaged, V-6).
    Planet,
    /// 4 — knowledge-state summary (V-2). Panes: relations-list → detail.
    Science,
    /// 5 — capability / tool summary (V-3). Panes: capabilities-list → detail.
    Technology,
    /// 6 — belief / culture + diplomacy matrix (V-4). Panes: culture → diplomacy-matrix.
    Culture,
    /// 7 — lineages / ecology / figures summary (V-5). Panes: lineages-list → detail.
    Life,
}

/// The KIND of a focusable pane (K-9b) — what contextual keys it accepts. The binding table reads this
/// for the highlighted/engaged pane to decide whether `[`/`]` (page civ list, K-6), `f` (set focal,
/// K-6a), and `h`/`l` (matrix column, K-9b) apply, so those contextual keys fire EXACTLY where the
/// requirement scopes them and no-op everywhere else (K-11 "exactly one action per focus state").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneKind {
    /// The CIV list (the Civilizations tab's primary pane): accepts `[`/`]` page (K-6) and `f` focal
    /// (K-6a) when it is the active pane.
    CivList,
    /// The LIFE lineage list (the Life tab's primary pane): accepts `f` focal (K-6a, focal lineage), but
    /// NOT `[`/`]` (paging the civ list is civ-specific, K-6).
    LineageList,
    /// The diplomacy MATRIX (the Culture tab's second pane, V-4): accepts `h`/`l` column moves (K-9b)
    /// when engaged.
    Matrix,
    /// A plain LIST pane (Science / Technology primary, World sidebar) — vertical select/scroll only.
    List,
    /// A DETAIL / text pane (the `… → detail` second pane, civ detail, planet/species card) — scroll only.
    Detail,
    /// The World MAP pane — scroll/pan via the active-pane paging only.
    Map,
    /// The event LOG pane (World primary) — scroll only (E-4).
    Log,
}

/// The fixed tab order (L-4), index `0..ALL` matching the 1-based number keys (`Tab::ALL[0]` is the `1`
/// World tab). The single source of truth the cycle (K-9a) and the store iterate.
impl Tab {
    /// Every tab in bar order — the canonical L-4 sequence. `ALL.len()` is the active-tab count (7).
    pub const ALL: [Tab; 7] = [
        Tab::World,
        Tab::Civilizations,
        Tab::Planet,
        Tab::Science,
        Tab::Technology,
        Tab::Culture,
        Tab::Life,
    ];

    /// The number of bound number-key digits reserved for tabs (1-9, K-7): 9. Digits 1-7 select a tab;
    /// 8-9 are RESERVED → an unbound digit is a no-op (L-4 / K-7).
    pub const RESERVED_DIGITS: u8 = 9;

    /// The tab for a 1-based number key (K-7): `1` → World … `7` → Life. Returns `None` for the reserved
    /// `8`/`9` digits and for any out-of-range digit (`0`, `>9`) — the caller maps `None` to
    /// [`crate::input::Action::NoOp`] (L-4 "an unbound digit is a no-op").
    #[must_use]
    pub fn from_number_key(digit: u8) -> Option<Tab> {
        // Reserved / out-of-range digits (0, 8, 9, >9) have no tab — a no-op (L-4 / K-7).
        if digit == 0 {
            return None;
        }
        let idx = usize::from(digit - 1);
        Tab::ALL.get(idx).copied()
    }

    /// This tab's index in the fixed L-4 order (`0..7`). Total over the closed enum (no panic).
    #[must_use]
    pub fn index(self) -> usize {
        // Scan the 7-element fixed array — total, with a 0 fallback that is never reached (every variant
        // is in `ALL`); `unwrap_or` avoids an `unwrap` while staying exhaustive (D-4).
        Tab::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }

    /// The NEXT tab in the L-4 order, WRAPPING from Life back to World (K-9a Tab).
    #[must_use]
    pub fn next(self) -> Tab {
        let n = Tab::ALL.len();
        // `index()` is `< n` and `n == 7 > 0`, so `(index + 1) % n` is a valid array index; the `get`
        // keeps it total without an `unwrap` (the `unwrap_or(self)` never fires).
        Tab::ALL
            .get((self.index() + 1) % n)
            .copied()
            .unwrap_or(self)
    }

    /// The PREVIOUS tab in the L-4 order, WRAPPING from World back to Life (K-9a Shift-Tab).
    #[must_use]
    pub fn prev(self) -> Tab {
        let n = Tab::ALL.len();
        // `+ n - 1` then `% n` is the wrapping predecessor without an underflow (D-4).
        Tab::ALL
            .get((self.index() + n - 1) % n)
            .copied()
            .unwrap_or(self)
    }

    /// The number of FOCUSABLE panes this tab exposes (K-9b). Drives the focus model:
    /// - `1` (Planet) → a SINGLE-pane tab, PERMANENTLY ENGAGED (V-6: nothing to pick, Esc is a no-op);
    /// - `>= 2` → a multi-pane tab with the NAV/ENGAGED two-level model;
    /// - `0` → a placeholder/zero-focusable-pane tab (V-6a/S-5): Up/Down/Enter/Esc are no-ops.
    ///
    /// The data tabs (Civilizations / Science / Technology / Culture / Life) and World all carry their
    /// pane set STATICALLY here (the count is the canonical NAV-order length); a tab whose live content
    /// collapses to a placeholder is handled at the focus layer (re-clamp), not by changing this count.
    #[must_use]
    pub fn pane_count(self) -> usize {
        match self {
            // Planet is the single permanently-engaged card stack (V-6).
            Tab::Planet => 1,
            // World: log → map → sidebar (K-9b canonical order).
            Tab::World => 3,
            // Two-pane data/detail tabs: list → detail (or culture → matrix for Culture).
            Tab::Civilizations | Tab::Science | Tab::Technology | Tab::Culture | Tab::Life => 2,
        }
    }

    /// The [`PaneKind`] of the pane at `pane_index` in this tab's FIXED canonical NAV order (K-9b). Total
    /// over the closed [`Tab`] enum; an out-of-range index (never produced for a valid focus) falls back
    /// to [`PaneKind::Detail`] so the contextual keys simply no-op rather than panicking (D-4).
    ///
    /// Canonical orders (K-9b "primary first"):
    /// - World         : 0 log → 1 map → 2 sidebar
    /// - Civilizations : 0 civ-list → 1 detail
    /// - Planet        : 0 card (detail, single permanently-engaged pane)
    /// - Science       : 0 relations-list → 1 detail
    /// - Technology    : 0 capabilities-list → 1 detail
    /// - Culture       : 0 culture (detail) → 1 diplomacy-matrix
    /// - Life          : 0 lineage-list → 1 detail
    #[must_use]
    // The explicit `=> PaneKind::Detail` arms (World sidebar, Planet card, Culture pane) intentionally
    // DOCUMENT which panes are detail panes even though they share the `_` fallback's body.
    #[allow(clippy::match_same_arms)]
    pub fn pane_kind(self, pane_index: usize) -> PaneKind {
        match (self, pane_index) {
            (Tab::World, 0) => PaneKind::Log,
            (Tab::World, 1) => PaneKind::Map,
            (Tab::World, 2) => PaneKind::Detail, // sidebar reads as a detail/list pane (scroll/select).
            (Tab::Civilizations, 0) => PaneKind::CivList,
            (Tab::Planet, _) => PaneKind::Detail, // the single permanently-engaged card stack.
            (Tab::Science | Tab::Technology, 0) => PaneKind::List,
            (Tab::Culture, 0) => PaneKind::Detail, // the culture pane.
            (Tab::Culture, 1) => PaneKind::Matrix, // the V-4 diplomacy grid.
            (Tab::Life, 0) => PaneKind::LineageList,
            // Every tab's `… → detail` second pane (and any out-of-range index) is a detail pane.
            _ => PaneKind::Detail,
        }
    }
}

/// The PER-TAB focus-state store (K-9b/K-11/D-3): one [`PaneFocus`] per tab, plus the active tab.
///
/// This is the TAB axis of the input state machine. Switching tabs (number key K-7, Tab/Shift-Tab K-9a)
/// changes only [`Self::active`]; each tab's [`PaneFocus`] is preserved in place and restored verbatim on
/// return, so a switch NEVER moves pane focus (K-7/K-9a) and always restores the target tab's
/// NAV/ENGAGED + highlight + selection + scroll (K-11). All state is VIEW state (G-7 / D-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabStore {
    /// The currently active tab (the one the frame renders, K-7/K-9a).
    active: Tab,
    /// Per-tab focus state, indexed by [`Tab::index`]. One slot per L-4 tab; the array length matches
    /// [`Tab::ALL`] so every tab has exactly one preserved focus state.
    focus: [PaneFocus; 7],
}

impl Default for TabStore {
    /// The DEFAULT input state: the World tab active, every tab at its first-entry focus (NAV level with
    /// the PRIMARY pane highlighted, per K-9b; a single-pane tab permanently engaged). Built by seeding
    /// each tab's [`PaneFocus`] from its own [`Tab::pane_count`].
    fn default() -> Self {
        // Build one PaneFocus per tab, each initialized from THAT tab's pane count, so Planet starts
        // permanently engaged and the multi-pane tabs start at NAV with pane 0 highlighted (K-9b).
        let focus = Tab::ALL.map(|t| PaneFocus::initial(t.pane_count()));
        Self {
            active: Tab::World,
            focus,
        }
    }
}

impl TabStore {
    /// Build the default store (World active, every tab at first-entry focus). Mirrors [`Default`] for an
    /// explicit constructor at call sites that prefer it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The active tab (K-7/K-9a).
    #[must_use]
    pub fn active(&self) -> Tab {
        self.active
    }

    /// The active tab's focus state (read-only) — the highlighted pane + NAV/ENGAGED level + selection +
    /// scroll the renderer and the binding table read (K-9b/K-11).
    #[must_use]
    pub fn active_focus(&self) -> &PaneFocus {
        // `Tab::index()` is always `< 7 == focus.len()`, so the slot exists; `unwrap_or` keeps this total
        // (D-4) by falling back to the first slot on the impossible out-of-range index.
        self.focus
            .get(self.active.index())
            .unwrap_or(&self.focus[0])
    }

    /// The active tab's focus state (mutable) — the in-place handle the focus transitions (Enter/Esc/
    /// arrows) mutate. Only the ACTIVE tab's slot is ever mutated, so switching away preserves the others.
    #[must_use]
    pub fn active_focus_mut(&mut self) -> &mut PaneFocus {
        let idx = self.active.index();
        // `idx < 7 == focus.len()`; `get_mut(..).unwrap_or(first)` keeps this total without a panic
        // (D-4). Compute the fallback index first to satisfy the borrow checker.
        if idx < self.focus.len() {
            // The bound is just checked, so this index is in range; use it directly without `unwrap`.
            &mut self.focus[idx]
        } else {
            &mut self.focus[0]
        }
    }

    /// Read another tab's preserved focus state without switching to it (e.g. the renderer drawing a tab
    /// preview). Returns `None` for an index past the store (never happens for a real [`Tab`]).
    #[must_use]
    pub fn focus_of(&self, tab: Tab) -> &PaneFocus {
        self.focus.get(tab.index()).unwrap_or(&self.focus[0])
    }

    /// SWITCH directly to `tab` (K-7 number key). Changes ONLY the active tab — the target tab's focus
    /// state is left exactly as it was, so the switch NEVER moves pane focus and restores the target's
    /// NAV/ENGAGED + highlight + selection (K-7/K-9a/K-11). Switching to the already-active tab is a no-op.
    pub fn switch_to(&mut self, tab: Tab) {
        self.active = tab;
    }

    /// CYCLE to the NEXT tab (K-9a Tab), wrapping. Like [`Self::switch_to`] it never moves pane focus and
    /// restores the target tab's preserved state.
    pub fn cycle_next(&mut self) {
        self.active = self.active.next();
    }

    /// CYCLE to the PREVIOUS tab (K-9a Shift-Tab), wrapping. Never moves pane focus; restores the target.
    pub fn cycle_prev(&mut self) {
        self.active = self.active.prev();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn number_keys_map_one_to_seven_to_the_seven_tabs() {
        // K-7 / L-4: 1 World … 7 Life, in bar order.
        assert_eq!(Tab::from_number_key(1), Some(Tab::World));
        assert_eq!(Tab::from_number_key(2), Some(Tab::Civilizations));
        assert_eq!(Tab::from_number_key(3), Some(Tab::Planet));
        assert_eq!(Tab::from_number_key(4), Some(Tab::Science));
        assert_eq!(Tab::from_number_key(5), Some(Tab::Technology));
        assert_eq!(Tab::from_number_key(6), Some(Tab::Culture));
        assert_eq!(Tab::from_number_key(7), Some(Tab::Life));
    }

    #[test]
    fn reserved_and_out_of_range_digits_have_no_tab() {
        // L-4 / K-7: 8-9 reserved, 0 / >9 out of range — all an unbound (no-op) digit.
        assert_eq!(Tab::from_number_key(0), None);
        assert_eq!(Tab::from_number_key(8), None);
        assert_eq!(Tab::from_number_key(9), None);
        assert_eq!(Tab::from_number_key(10), None);
    }

    #[test]
    fn next_and_prev_wrap_in_bar_order() {
        // K-9a: Tab wraps Life → World, Shift-Tab wraps World → Life.
        assert_eq!(Tab::World.next(), Tab::Civilizations);
        assert_eq!(Tab::Life.next(), Tab::World);
        assert_eq!(Tab::World.prev(), Tab::Life);
        assert_eq!(Tab::Civilizations.prev(), Tab::World);
        // A full forward cycle returns to the start.
        let mut t = Tab::World;
        for _ in 0..Tab::ALL.len() {
            t = t.next();
        }
        assert_eq!(t, Tab::World);
    }

    #[test]
    fn index_round_trips_with_all() {
        for (i, t) in Tab::ALL.iter().enumerate() {
            assert_eq!(t.index(), i);
        }
    }

    #[test]
    fn pane_counts_match_the_canonical_pane_sets() {
        // K-9b canonical sets: World 3, Planet 1 (single/permanently engaged), the rest 2.
        assert_eq!(Tab::World.pane_count(), 3);
        assert_eq!(Tab::Planet.pane_count(), 1);
        for t in [
            Tab::Civilizations,
            Tab::Science,
            Tab::Technology,
            Tab::Culture,
            Tab::Life,
        ] {
            assert_eq!(t.pane_count(), 2, "{t:?} is a two-pane tab");
        }
    }

    #[test]
    fn default_store_starts_on_world_with_each_tab_at_first_entry_focus() {
        let store = TabStore::default();
        assert_eq!(store.active(), Tab::World);
        // Each tab seeded from its own pane count: Planet permanently engaged, multi-pane tabs at NAV.
        assert!(store.focus_of(Tab::Planet).is_engaged());
        assert!(!store.focus_of(Tab::World).is_engaged());
        assert_eq!(store.focus_of(Tab::World).highlighted(), 0);
    }

    #[test]
    fn switching_tabs_never_moves_pane_focus_and_restores_per_tab_state() {
        // K-7/K-9a/K-11: switching tabs preserves+restores each tab's NAV/ENGAGED + highlight.
        let mut store = TabStore::default();
        // Engage + move highlight on World (3 panes): NAV→move→engage.
        store.active_focus_mut().highlight_next();
        let world_highlight = store.active_focus().highlighted();
        store.active_focus_mut().engage();
        assert!(store.active_focus().is_engaged());

        // Switch to Civilizations: World's state must be untouched.
        store.switch_to(Tab::Civilizations);
        assert_eq!(store.active(), Tab::Civilizations);
        assert!(
            !store.active_focus().is_engaged(),
            "switch did not move Civ focus"
        );
        // Civ's own state is at first entry (NAV, pane 0).
        assert_eq!(store.active_focus().highlighted(), 0);

        // Switch back to World: its engaged state + highlight are restored verbatim.
        store.switch_to(Tab::World);
        assert!(
            store.active_focus().is_engaged(),
            "World engaged state restored"
        );
        assert_eq!(store.active_focus().highlighted(), world_highlight);
    }

    #[test]
    fn cycle_next_prev_change_only_active_tab() {
        let mut store = TabStore::default();
        store.cycle_next();
        assert_eq!(store.active(), Tab::Civilizations);
        store.cycle_prev();
        assert_eq!(store.active(), Tab::World);
        store.cycle_prev();
        assert_eq!(store.active(), Tab::Life, "Shift-Tab wraps to the last tab");
    }
}
