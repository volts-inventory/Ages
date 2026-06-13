//! `input::focus` — the TWO-LEVEL pane-focus model (REQUIREMENTS-TUI.md §8 K-9b/K-11/K-5, §6 S-6(c)).
//!
//! Within a tab, input is at one of two LEVELS (K-9b):
//! - NAV: Up/Down (j/k) move the pane HIGHLIGHT among the tab's focusable panes in a fixed cyclic order;
//!   Enter ENGAGES the highlighted pane.
//! - ENGAGED: Up/Down (j/k) act INSIDE the active pane — move the SELECTION (list) or scroll LINES
//!   (text/detail) — and h/l move the matrix COLUMN; Esc DISENGAGES back to NAV.
//!
//! Single-pane tabs (Planet, V-6) are PERMANENTLY ENGAGED: there is nothing to pick, so the level is
//! always Engaged and Esc is a no-op. Zero-focusable-pane tabs (placeholder, V-6a/S-5) treat
//! Enter/Esc/arrows as no-ops. The S-6(c) idiom — when a compaction drops the engaged pane, re-clamp
//! focus to the surviving pane — is [`PaneFocus::reclamp_for_pane_count`].
//!
//! This is PURE VIEW state (G-7 / D-3): selection / scroll / highlight never touch the feed or the run.
//! No terminal IO, no rendering — the (later) PACE-CLOCK loop and the binding table read this state.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (K-9b/K-11/K-5, NAV/ENGAGED,
//! S-6(c)); a module-scoped allow is cleaner than backticking every token (mirrors `crate::lifecycle`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

/// The two input LEVELS within a tab (K-9b). At [`FocusLevel::Nav`] arrows move the pane highlight and
/// Enter engages; at [`FocusLevel::Engaged`] arrows select/scroll inside the pane and Esc disengages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FocusLevel {
    /// NAVIGATION level: Up/Down move the pane HIGHLIGHT (cyclic), Enter ENGAGES (K-9b).
    Nav,
    /// ENGAGED level: Up/Down select/scroll INSIDE the active pane, Esc DISENGAGES (K-9b).
    Engaged,
}

/// A vertical move direction for an in-pane selection / scroll (K-5/K-9b). The horizontal matrix-column
/// move (h/l, K-9b) is [`HorizDir`]; pane-highlight moves at NAV reuse this same vertical direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VertDir {
    /// Up / k — previous selection, scroll up, or previous pane in the NAV cycle.
    Up,
    /// Down / j — next selection, scroll down, or next pane in the NAV cycle.
    Down,
}

/// A horizontal matrix-COLUMN move direction (h/l, K-9b) — used only when an ENGAGED matrix pane (the
/// V-4 diplomacy grid) is active; Left/Right stay GLOBAL speed (K-4) and never move the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HorizDir {
    /// Left / h — previous matrix column.
    Left,
    /// Right / l — next matrix column.
    Right,
}

/// The TWO-LEVEL focus state of ONE tab (K-9b/K-11): the focusable-pane count, the highlighted pane, the
/// engagement level, and the engaged pane's selection / scroll cursors.
///
/// Construct with [`PaneFocus::initial`] from the tab's [`crate::input::tabs::Tab::pane_count`]; the
/// per-tab store holds one of these per tab and restores it verbatim on a tab switch (D-3).
///
/// INVARIANTS (held by every transition):
/// - `highlighted < pane_count` whenever `pane_count > 0` (else `highlighted == 0`);
/// - a SINGLE-pane tab (`pane_count == 1`) is PERMANENTLY [`FocusLevel::Engaged`] (V-6);
/// - a ZERO-pane tab (`pane_count == 0`) is [`FocusLevel::Nav`] with `highlighted == 0` (no-op target).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaneFocus {
    /// The number of focusable panes in this tab (K-9b). `0` placeholder, `1` permanently engaged, `>=2`
    /// the full two-level model.
    pane_count: usize,
    /// The NAV-level highlighted pane index (`< pane_count` when `pane_count > 0`). Also the ENGAGED pane
    /// (you engage the highlighted one).
    highlighted: usize,
    /// The current level (K-9b). Forced to [`FocusLevel::Engaged`] for a single-pane tab.
    level: FocusLevel,
    /// The engaged pane's SELECTION / vertical SCROLL cursor (K-5/K-9b) — the selected list row or the
    /// top scroll line. A pure view cursor; its meaning (select vs scroll) is the pane's, not this type's.
    selection: usize,
    /// The engaged MATRIX pane's COLUMN cursor (h/l, K-9b) — meaningful only for the V-4 diplomacy grid;
    /// other panes ignore it. Kept here so the focus state is uniform across pane kinds.
    column: usize,
}

impl PaneFocus {
    /// The first-entry focus for a tab with `pane_count` focusable panes (K-9b "default ... NAV level
    /// with the PRIMARY pane highlighted"):
    /// - `0` → NAV, highlight 0 (a placeholder tab; all arrows/Enter/Esc are no-ops, V-6a/S-5);
    /// - `1` → ENGAGED, highlight 0 (a SINGLE-pane tab is permanently engaged, V-6);
    /// - `>= 2` → NAV, highlight 0 (the primary pane, K-9b canonical order).
    #[must_use]
    pub fn initial(pane_count: usize) -> Self {
        // A single-pane tab is permanently engaged (V-6); everything else starts at NAV on the primary.
        let level = if pane_count == 1 {
            FocusLevel::Engaged
        } else {
            FocusLevel::Nav
        };
        Self {
            pane_count,
            highlighted: 0,
            level,
            selection: 0,
            column: 0,
        }
    }

    /// The focusable-pane count this focus was built for (K-9b).
    #[must_use]
    pub fn pane_count(&self) -> usize {
        self.pane_count
    }

    /// The highlighted (and, when engaged, active) pane index (K-9b). `0` for a placeholder tab.
    #[must_use]
    pub fn highlighted(&self) -> usize {
        self.highlighted
    }

    /// The current focus level (K-9b).
    #[must_use]
    pub fn level(&self) -> FocusLevel {
        self.level
    }

    /// `true` when a pane is ENGAGED (K-9b) — i.e. arrows act inside the pane. Always `true` for a
    /// single-pane tab (V-6).
    #[must_use]
    pub fn is_engaged(&self) -> bool {
        matches!(self.level, FocusLevel::Engaged)
    }

    /// The engaged pane's selection / vertical-scroll cursor (K-5/K-9b).
    #[must_use]
    pub fn selection(&self) -> usize {
        self.selection
    }

    /// The engaged matrix pane's column cursor (h/l, K-9b).
    #[must_use]
    pub fn column(&self) -> usize {
        self.column
    }

    /// `true` for a SINGLE-pane tab (`pane_count == 1`) — permanently engaged, Esc is a no-op (V-6).
    #[must_use]
    pub fn is_single_pane(&self) -> bool {
        self.pane_count == 1
    }

    /// `true` for a ZERO-focusable-pane (placeholder) tab — Enter/Esc/arrows are no-ops (V-6a/S-5).
    #[must_use]
    pub fn is_placeholder(&self) -> bool {
        self.pane_count == 0
    }

    /// ENGAGE the highlighted pane (Enter at NAV, K-9b). A no-op when already engaged (K-9b "Enter while
    /// already ENGAGED is a no-op") or on a placeholder tab (nothing to engage, V-6a). On a single-pane
    /// tab it is already engaged, so this is also a no-op.
    pub fn engage(&mut self) {
        if self.pane_count == 0 {
            return; // placeholder: nothing to engage (V-6a/S-5).
        }
        self.level = FocusLevel::Engaged;
    }

    /// DISENGAGE back to the NAV level (Esc at ENGAGED, K-9b). A NO-OP on a single-pane tab (permanently
    /// engaged, V-6 "Esc is a no-op there") and on a placeholder tab. Resets neither selection nor scroll
    /// — re-engaging the same pane resumes where it left off (view state is sticky, D-3).
    pub fn disengage(&mut self) {
        // V-6: a single-pane tab is permanently engaged — Esc never disengages it. A placeholder tab has
        // no engaged level to leave. Both leave the level untouched.
        if self.is_single_pane() || self.is_placeholder() {
            return;
        }
        self.level = FocusLevel::Nav;
    }

    /// Move the pane HIGHLIGHT to the NEXT focusable pane, cyclically (Down/j at NAV, K-9b). No-op on a
    /// placeholder tab and on a single-pane tab (nothing to cycle). Wraps after the last pane.
    pub fn highlight_next(&mut self) {
        if self.pane_count <= 1 {
            return; // 0 or 1 pane: no NAV cycle (V-6 / V-6a).
        }
        self.highlighted = (self.highlighted + 1) % self.pane_count;
    }

    /// Move the pane HIGHLIGHT to the PREVIOUS focusable pane, cyclically (Up/k at NAV, K-9b). No-op on a
    /// placeholder / single-pane tab. Wraps before the first pane.
    pub fn highlight_prev(&mut self) {
        if self.pane_count <= 1 {
            return;
        }
        // `+ pane_count - 1` then `% pane_count` is the wrapping predecessor without underflow (D-4).
        self.highlighted = (self.highlighted + self.pane_count - 1) % self.pane_count;
    }

    /// Move the pane HIGHLIGHT one step in `dir` at NAV (K-9b). The vertical complement that the binding
    /// table calls for an Up/Down (j/k) at the NAV level.
    pub fn highlight_move(&mut self, dir: VertDir) {
        match dir {
            VertDir::Up => self.highlight_prev(),
            VertDir::Down => self.highlight_next(),
        }
    }

    /// Move the engaged pane's SELECTION / scroll cursor one step in `dir` (Up/Down/j/k at ENGAGED,
    /// K-5/K-9b). Bounded by `len` (the live row/line count the caller supplies, e.g. the civ-list
    /// length or the engaged pane's scroll range): the cursor stays in `0..len` and never wraps (a list
    /// selection clamps at the ends, matching K-5). A no-op when NOT engaged or when `len == 0`.
    ///
    /// `len` is passed IN rather than stored because it is live feed-derived content the focus state must
    /// not own (G-1 / D-3); the focus only holds the cursor.
    pub fn select_move(&mut self, dir: VertDir, len: usize) {
        if !self.is_engaged() || len == 0 {
            return;
        }
        match dir {
            VertDir::Up => self.selection = self.selection.saturating_sub(1),
            // Clamp at the last index (`len - 1`); `len >= 1` here so the subtraction never underflows.
            VertDir::Down => {
                let last = len - 1;
                if self.selection < last {
                    self.selection += 1;
                }
            }
        }
    }

    /// Move the engaged MATRIX pane's COLUMN cursor one step in `dir` (h/l at ENGAGED, K-9b), bounded by
    /// `cols`. A no-op when not engaged or `cols == 0`. The matrix-only horizontal complement to
    /// [`Self::select_move`]; Left/Right stay GLOBAL speed (K-4) and never reach this.
    pub fn column_move(&mut self, dir: HorizDir, cols: usize) {
        if !self.is_engaged() || cols == 0 {
            return;
        }
        match dir {
            HorizDir::Left => self.column = self.column.saturating_sub(1),
            HorizDir::Right => {
                let last = cols - 1;
                if self.column < last {
                    self.column += 1;
                }
            }
        }
    }

    /// Clamp the SELECTION cursor into `0..len` for a fresh live row count (K-5/S-6(c)) — the per-frame
    /// re-clamp the loop applies when the engaged list shrank (e.g. a civ collapsed). When `len == 0` the
    /// selection resets to 0 (the empty-list S-5 path).
    pub fn clamp_selection(&mut self, len: usize) {
        if len == 0 {
            self.selection = 0;
        } else if self.selection >= len {
            self.selection = len - 1;
        }
    }

    /// Clamp the matrix COLUMN cursor into `0..cols` (the horizontal companion to
    /// [`Self::clamp_selection`], for the V-4 grid).
    pub fn clamp_column(&mut self, cols: usize) {
        if cols == 0 {
            self.column = 0;
        } else if self.column >= cols {
            self.column = cols - 1;
        }
    }

    /// RE-CLAMP focus for a NEW focusable-pane count (S-6(c)): when a compaction DROPS panes — including
    /// the one currently engaged — re-clamp the highlight to a surviving pane and fix the level so the
    /// invariants hold. This is the S-6(c) idiom "when a compaction drops the engaged pane, re-clamp
    /// focus to the surviving pane".
    ///
    /// Rules:
    /// - `new_count == 0` → become a placeholder: NAV, highlight 0 (nothing focusable, V-6a/S-5);
    /// - `new_count == 1` → become single-pane: permanently ENGAGED, highlight 0 (V-6);
    /// - `new_count >= 2` → clamp the highlight into `0..new_count`; if the highlighted pane was DROPPED
    ///   (`highlighted >= new_count`) the highlight moves to the last surviving pane and, when it had been
    ///   ENGAGED, the engagement re-targets that surviving pane (stays ENGAGED — the engaged pane simply
    ///   shifts; the user keeps an engaged pane rather than being silently kicked to NAV). When the
    ///   highlighted pane SURVIVES, both highlight and level are preserved.
    ///
    /// The selection / column cursors are NOT touched here (they are clamped against the live row/col
    /// COUNT by [`Self::clamp_selection`] / [`Self::clamp_column`], a separate, content-driven concern);
    /// this fixes the PANE axis only.
    pub fn reclamp_for_pane_count(&mut self, new_count: usize) {
        self.pane_count = new_count;
        if new_count == 0 {
            // Placeholder: nothing to focus (V-6a/S-5).
            self.highlighted = 0;
            self.level = FocusLevel::Nav;
            return;
        }
        if new_count == 1 {
            // Single pane is permanently engaged (V-6); the lone surviving pane is index 0.
            self.highlighted = 0;
            self.level = FocusLevel::Engaged;
            return;
        }
        // >= 2 panes: if the highlighted pane was dropped, fall back to the last surviving pane (S-6(c))
        // and keep the engaged level pointed at it; otherwise preserve highlight + level verbatim.
        if self.highlighted >= new_count {
            self.highlighted = new_count - 1;
            // The engaged pane was dropped → the engagement re-targets the surviving pane (stays engaged
            // per S-6(c): re-clamp focus to the surviving pane, do not silently disengage).
        }
        // Level is preserved (NAV stays NAV, ENGAGED stays ENGAGED on the — now possibly re-targeted —
        // surviving pane).
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn initial_focus_depends_on_pane_count() {
        // Placeholder: NAV, nothing engaged (V-6a/S-5).
        let zero = PaneFocus::initial(0);
        assert!(zero.is_placeholder());
        assert!(!zero.is_engaged());
        // Single pane: permanently engaged (V-6).
        let one = PaneFocus::initial(1);
        assert!(one.is_single_pane());
        assert!(one.is_engaged());
        // Multi pane: NAV on the primary (K-9b).
        let three = PaneFocus::initial(3);
        assert!(!three.is_engaged());
        assert_eq!(three.highlighted(), 0);
    }

    #[test]
    fn enter_engages_then_esc_disengages() {
        // K-9b: Enter engages the highlighted pane, Esc disengages back to NAV.
        let mut f = PaneFocus::initial(2);
        assert_eq!(f.level(), FocusLevel::Nav);
        f.engage();
        assert_eq!(f.level(), FocusLevel::Engaged);
        // Enter while already engaged is a no-op (still engaged).
        f.engage();
        assert!(f.is_engaged());
        f.disengage();
        assert_eq!(f.level(), FocusLevel::Nav);
        // Esc at NAV (nothing engaged) leaves the level at NAV (the binding table maps it to NoOp; the
        // state itself is unchanged).
        f.disengage();
        assert_eq!(f.level(), FocusLevel::Nav);
    }

    #[test]
    fn single_pane_is_permanently_engaged_and_esc_is_a_noop() {
        // V-6: a single-pane tab (Planet) is permanently engaged; Esc never disengages it.
        let mut f = PaneFocus::initial(1);
        assert!(f.is_engaged());
        f.disengage();
        assert!(f.is_engaged(), "Esc is a no-op on a single-pane tab");
        // Highlight cycling is a no-op (nothing to cycle).
        f.highlight_next();
        assert_eq!(f.highlighted(), 0);
    }

    #[test]
    fn placeholder_tab_treats_engage_disengage_and_arrows_as_noops() {
        // V-6a/S-5: a zero-focusable-pane tab is inert.
        let mut f = PaneFocus::initial(0);
        f.engage();
        assert!(!f.is_engaged());
        f.highlight_next();
        assert_eq!(f.highlighted(), 0);
        f.select_move(VertDir::Down, 5);
        assert_eq!(f.selection(), 0);
    }

    #[test]
    fn nav_highlight_cycles_and_wraps() {
        // K-9b: Up/Down move the highlight cyclically among focusable panes.
        let mut f = PaneFocus::initial(3);
        f.highlight_move(VertDir::Down);
        assert_eq!(f.highlighted(), 1);
        f.highlight_move(VertDir::Down);
        assert_eq!(f.highlighted(), 2);
        f.highlight_move(VertDir::Down);
        assert_eq!(f.highlighted(), 0, "wraps after the last pane");
        f.highlight_move(VertDir::Up);
        assert_eq!(f.highlighted(), 2, "wraps before the first pane");
    }

    #[test]
    fn engaged_selection_moves_and_clamps_at_the_ends() {
        // K-5: in-pane selection clamps at 0 and len-1, never wraps.
        let mut f = PaneFocus::initial(2);
        f.engage();
        f.select_move(VertDir::Up, 4);
        assert_eq!(f.selection(), 0, "clamps at the top");
        for _ in 0..10 {
            f.select_move(VertDir::Down, 4);
        }
        assert_eq!(f.selection(), 3, "clamps at len-1");
        // A NAV-level selection move is a no-op.
        f.disengage();
        f.select_move(VertDir::Up, 4);
        assert_eq!(f.selection(), 3, "no in-pane move at NAV");
    }

    #[test]
    fn engaged_matrix_column_moves_and_clamps() {
        // K-9b: h/l move the matrix column when engaged; clamp at the edges.
        let mut f = PaneFocus::initial(2);
        f.engage();
        f.column_move(HorizDir::Right, 3);
        assert_eq!(f.column(), 1);
        for _ in 0..5 {
            f.column_move(HorizDir::Right, 3);
        }
        assert_eq!(f.column(), 2, "clamps at cols-1");
        f.column_move(HorizDir::Left, 3);
        assert_eq!(f.column(), 1);
    }

    #[test]
    fn clamp_selection_handles_shrink_and_empty() {
        // S-6(c): selection re-clamps to the new live row count.
        let mut f = PaneFocus::initial(2);
        f.engage();
        for _ in 0..5 {
            f.select_move(VertDir::Down, 6);
        }
        assert_eq!(f.selection(), 5);
        f.clamp_selection(3); // list shrank to 3 rows
        assert_eq!(f.selection(), 2);
        f.clamp_selection(0); // list emptied (S-5)
        assert_eq!(f.selection(), 0);
    }

    #[test]
    fn reclamp_drops_engaged_pane_to_surviving_pane_s6c() {
        // S-6(c): a compaction that drops the engaged pane re-clamps focus to a surviving pane,
        // staying engaged (not silently kicked to NAV).
        let mut f = PaneFocus::initial(3);
        f.highlight_move(VertDir::Down);
        f.highlight_move(VertDir::Down); // highlight pane 2
        f.engage();
        assert_eq!(f.highlighted(), 2);
        assert!(f.is_engaged());
        // Two panes drop away (3 → 1): becomes the permanently-engaged single pane at index 0.
        f.reclamp_for_pane_count(1);
        assert_eq!(f.highlighted(), 0);
        assert!(f.is_engaged());
        assert!(f.is_single_pane());
    }

    #[test]
    fn reclamp_keeps_surviving_highlight_and_level() {
        // A surviving highlighted pane keeps its index and level.
        let mut f = PaneFocus::initial(3);
        f.highlight_move(VertDir::Down); // highlight pane 1
        f.engage();
        f.reclamp_for_pane_count(2); // pane 2 dropped; pane 1 survives
        assert_eq!(f.highlighted(), 1);
        assert!(f.is_engaged());
    }

    #[test]
    fn reclamp_to_zero_becomes_placeholder() {
        let mut f = PaneFocus::initial(2);
        f.engage();
        f.reclamp_for_pane_count(0);
        assert!(f.is_placeholder());
        assert!(!f.is_engaged());
        assert_eq!(f.highlighted(), 0);
    }

    #[test]
    fn reclamp_drops_a_dropped_engaged_pane_to_the_last_survivor() {
        // 4 → 2 with the engaged highlight at pane 3 (dropped): falls back to the last survivor (1),
        // staying engaged (S-6(c)).
        let mut f = PaneFocus::initial(4);
        for _ in 0..3 {
            f.highlight_move(VertDir::Down);
        }
        assert_eq!(f.highlighted(), 3);
        f.engage();
        f.reclamp_for_pane_count(2);
        assert_eq!(f.highlighted(), 1, "re-clamped to the last surviving pane");
        assert!(f.is_engaged(), "stays engaged on the surviving pane");
    }
}
