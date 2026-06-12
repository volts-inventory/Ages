//! `input` — the TUI INPUT STATE MACHINE (REQUIREMENTS-TUI.md §8 K-1..K-12, §3 L-4, §1 G-7).
//!
//! This module is the M8.6 INPUT-FOCUS task: a PURE state machine — the [`Action`] vocabulary every key
//! can map to, the [`InputState`] (the active tab + per-tab two-level focus), and the [`InputState::apply`]
//! transitions that drive it. It holds NO terminal IO and NO rendering: the (later) PACE-CLOCK paint /
//! event loop reads crossterm events, [`bindings::resolve`]s each to an [`Action`], and feeds it here; the
//! loop also performs the side-effecting actions (quit via [`crate::lifecycle`], single-step signalling
//! the scheduler) — this module only evolves the VIEW state (G-7 / D-3: input/focus/tab state never
//! touches the feed or the run).
//!
//! Children (owned here):
//! - [`focus`]    — the two-level pane-focus model (K-9b/K-11/S-6(c)).
//! - [`bindings`] — the binding table: `resolve(key, ctx) -> Action`, exactly one action per focus state.
//! - [`tabs`]     — the 7-tab set + per-tab focus-state store (L-4/K-7/K-9a).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (K-1..K-12, L-4, G-7, NAV/ENGAGED);
//! a module-scoped allow is cleaner than backticking every token (mirrors `crate::lifecycle`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. `Action` is a
// CLOSED enum — `apply` matches it exhaustively, so every command is handled with no fallthrough.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

pub mod bindings;
pub mod focus;
pub mod tabs;

use crate::input::focus::{HorizDir, VertDir};
use crate::input::tabs::{Tab, TabStore};

/// Every COMMAND a key can resolve to (K-1..K-12) — the closed action vocabulary [`bindings::resolve`]
/// produces and [`InputState::apply`] consumes. Split conceptually into:
/// - GLOBAL (focus-independent, K-11): [`Action::Quit`], [`Action::PauseResume`], [`Action::SingleStep`],
///   [`Action::DensityToggle`], [`Action::SpeedUp`] / [`Action::SpeedDown`] — fire the SAME action in
///   every focus state, never gated.
/// - TAB (K-7/K-9a): [`Action::TabTo`], [`Action::TabNext`], [`Action::TabPrev`] — change tab only, never
///   pane focus.
/// - FOCUS (K-9b): [`Action::Engage`], [`Action::Disengage`], [`Action::FocusMove`], [`Action::Select`],
///   [`Action::MatrixColumn`].
/// - PANE-PAGING (K-9): [`Action::PageScroll`].
/// - CIV-LIST (K-6/K-6a): [`Action::PageCivList`], [`Action::SetFocal`].
/// - REPLAY SEEK (K-12, replay only): [`Action::SeekKeyframe`], [`Action::SeekFirst`], [`Action::SeekLast`].
/// - [`Action::NoOp`]: an unbound key in this focus state (L-4 / K-7 unbound digit; K-9b inert key).
///
/// SIDE EFFECTS that escape this module are NOT performed here: [`Action::Quit`] is handled by the loop
/// via [`crate::lifecycle::Lifecycle::request_quit`]; [`Action::SingleStep`] signals the scheduler at the
/// seam (G-7: single-step is the ONE action that reaches the run, and even then it changes only WHEN the
/// next committed step is taken, never WHAT — D-3). [`InputState::apply`] returns a tag describing which
/// kind fired so the loop knows what to do beyond the view-state mutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    // ---- GLOBAL, focus-independent (K-11) ----
    /// q / Ctrl-C / Ctrl-D — quit (K-1). The loop calls the lifecycle seam; Esc is NEVER this.
    Quit,
    /// Space — pause / resume (K-2).
    PauseResume,
    /// s / . — single-step one tick then auto-pause (K-3). Signals the scheduler (the one run-reaching
    /// action, G-7); not a world mutation.
    SingleStep,
    /// d — toggle density vs digit-fill map mode (K-8).
    DensityToggle,
    /// Right / `+` — speed up along the fixed ladder (K-4).
    SpeedUp,
    /// Left / `-` — slow down along the fixed ladder (K-4).
    SpeedDown,

    // ---- TAB switching (K-7 / K-9a) — never moves pane focus ----
    /// 1-7 — jump DIRECTLY to a tab by number (K-7). (8-9 reserved → resolves to [`Action::NoOp`].)
    TabTo(Tab),
    /// Tab — cycle to the next tab, wrapping (K-9a).
    TabNext,
    /// Shift-Tab / BackTab — cycle to the previous tab, wrapping (K-9a).
    TabPrev,

    // ---- TWO-LEVEL pane focus (K-9b) ----
    /// Enter — ENGAGE the highlighted pane (K-9b).
    Engage,
    /// Esc — DISENGAGE / cancel back to NAV (K-9b); never quit (K-1).
    Disengage,
    /// Up / Down (j / k) — move the pane HIGHLIGHT at NAV, else select / scroll the engaged pane (K-9b).
    /// The level decides which; the action is fixed per focus state (K-11).
    FocusMove(VertDir),
    /// A direct in-pane SELECT (j / k vi-synonyms when engaged) — folded into [`Action::FocusMove`] by the
    /// binding table; kept distinct only where a synonym must force in-pane semantics regardless of level
    /// is NOT needed, so this is reserved for clarity in tests. (Up/Down already carry it via FocusMove.)
    Select(VertDir),
    /// h / l — move the engaged MATRIX pane's COLUMN (K-9b); only meaningful for the V-4 grid.
    MatrixColumn(HorizDir),

    // ---- ACTIVE-pane paging (K-9) — both levels ----
    /// PgUp / PgDn / Home / End — page-scroll the ACTIVE pane (K-9 / E-4), in both NAV and ENGAGED.
    PageScroll(PageDir),

    // ---- CIV-LIST contextual (K-6 / K-6a) ----
    /// `[` / `]` — page the civ list (K-6), only when the civ list is the active pane.
    PageCivList(PageDir),
    /// f — set the highlighted/selected subject FOCAL (K-6a), only where a focal concept applies.
    SetFocal,

    // ---- REPLAY keyframe seek (K-12, replay mode only) ----
    /// `<` / `>` — step one keyframe backward / forward (K-12). Unbound in a live run.
    SeekKeyframe(SeekDir),
    /// g — seek to the FIRST keyframe (K-12).
    SeekFirst,
    /// G — seek to the LAST keyframe (K-12).
    SeekLast,

    /// An UNBOUND key in this focus state (K-7 reserved digit, K-9b inert key) — does nothing.
    NoOp,
}

/// A page-scroll direction for the active pane / civ list (K-9 / K-6). `Up`/`Down` are PgUp/PgDn;
/// `Home`/`End` jump to the first / last page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageDir {
    /// PgUp / `[` — page toward the start.
    Up,
    /// PgDn / `]` — page toward the end.
    Down,
    /// Home — jump to the first page (K-9; never reassigned to seek, K-12).
    Home,
    /// End — jump to the last page (K-9).
    End,
}

/// A replay keyframe-seek direction (K-12, replay mode only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeekDir {
    /// `<` — one keyframe backward.
    Back,
    /// `>` — one keyframe forward.
    Forward,
}

/// What KIND of action [`InputState::apply`] just handled — so the loop knows the side effect to perform
/// beyond the view-state mutation this module already applied. The view state (tab / focus) is ALWAYS
/// already updated by `apply`; this tag reports the EXTRA, loop-owned consequence (G-7: the loop owns the
/// quit seam and the single-step signal; this module owns only the view state).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// A pure VIEW-state change (tab switch, focus move, paging) the loop just needs to redraw (K-10).
    ViewChanged,
    /// The action was a NO-OP — nothing changed; the loop need not even redraw on its account.
    Ignored,
    /// QUIT requested (K-1) — the loop must drive [`crate::lifecycle`] / the T-4 shutdown.
    Quit,
    /// PAUSE/RESUME toggled (K-2) — the loop flips the shared pace controller.
    PauseResume,
    /// SINGLE-STEP requested (K-3) — the loop signals the scheduler one tick then auto-pauses.
    SingleStep,
    /// DENSITY toggled (K-8) — the loop flips the map fill mode (view state owned by the render model).
    DensityToggle,
    /// SPEED changed (K-4) — the loop nudges the pace ladder; `true` is faster (`SpeedUp`).
    SpeedChanged { faster: bool },
    /// A civ-list PAGE (K-6) the loop applies to the sidebar page index.
    PageCivList(PageDir),
    /// SET-FOCAL (K-6a) the loop applies to the focal subject.
    SetFocal,
    /// ACTIVE-pane PAGE-SCROLL (K-9) the loop applies to the engaged/highlighted pane's scroll offset.
    PageScroll(PageDir),
    /// A replay keyframe SEEK (K-12) the loop applies to the keyframe cursor.
    Seek(SeekOutcome),
}

/// The keyframe-seek consequence the loop applies (K-12). Distinct from the live-only actions so the loop
/// can ignore them outside replay mode (the binding table only emits seek actions in replay).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekOutcome {
    /// Step one keyframe in `dir` (`<` / `>`).
    Step(SeekDir),
    /// Seek to the first keyframe (g).
    First,
    /// Seek to the last keyframe (G).
    Last,
}

/// The top-level INPUT STATE (K-11): the active tab + every tab's two-level focus, plus the run MODE
/// (live vs replay) the binding table consults for the K-12 seek keys.
///
/// PURE VIEW state (G-7 / D-3): nothing here is run-determining. The loop owns this, resolves each key to
/// an [`Action`] via [`bindings::resolve`], and calls [`Self::apply`]; the returned [`Outcome`] tells the
/// loop which side effect (if any) to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputState {
    /// The per-tab focus store (the active tab + each tab's preserved NAV/ENGAGED + highlight + selection).
    tabs: TabStore,
    /// Whether the session is REPLAY (K-12 seek keys active) or LIVE (`<`/`>`/`g`/`G` unbound). Set once
    /// at construction from the run mode; the binding table reads it to gate the seek keys (K-12).
    replay: bool,
}

impl Default for InputState {
    /// The default LIVE input state (K-12 seek keys unbound): World tab active, every tab at first-entry
    /// focus (K-9b). Use [`InputState::new_replay`] for a replay session.
    fn default() -> Self {
        Self {
            tabs: TabStore::default(),
            replay: false,
        }
    }
}

impl InputState {
    /// A fresh LIVE input state (the default; K-12 seek keys are unbound in a live run).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A fresh REPLAY input state — the K-12 keyframe-seek keys (`<` / `>` / `g` / `G`) are bound; all
    /// other bindings are identical to the live state.
    #[must_use]
    pub fn new_replay() -> Self {
        Self {
            tabs: TabStore::default(),
            replay: true,
        }
    }

    /// `true` in a replay session (K-12 seek keys bound). The binding table reads this.
    #[must_use]
    pub fn is_replay(&self) -> bool {
        self.replay
    }

    /// The active tab (K-7/K-9a).
    #[must_use]
    pub fn active_tab(&self) -> Tab {
        self.tabs.active()
    }

    /// The active tab's focus state (K-9b/K-11) — the binding table reads this to pick the per-state
    /// action, and the renderer reads it to draw the NAV highlight / ENGAGED border (K-11).
    #[must_use]
    pub fn focus(&self) -> &focus::PaneFocus {
        self.tabs.active_focus()
    }

    /// The per-tab store (read-only) — for a renderer that previews other tabs' state (D-3).
    #[must_use]
    pub fn tabs(&self) -> &TabStore {
        &self.tabs
    }

    /// APPLY a resolved [`Action`] to the input state (K-11). Updates the VIEW state (tab / focus) in
    /// place and returns the [`Outcome`] the loop acts on for any side effect beyond the view change.
    ///
    /// `live_len` is the engaged pane's current live row/line COUNT (e.g. the civ-list length) and
    /// `live_cols` the engaged matrix's column count — both feed-derived, passed IN so the focus state
    /// never owns feed content (G-1 / D-3). They bound the in-pane select / column moves (K-5/K-9b); pass
    /// `0` when there is nothing to bound (the move then no-ops).
    ///
    /// The action is the one [`bindings::resolve`] already chose for THIS focus state, so `apply` never
    /// re-checks gating — it just executes the chosen transition (K-11 "exactly one action per state").
    pub fn apply(&mut self, action: Action, live_len: usize, live_cols: usize) -> Outcome {
        match action {
            // ---- GLOBAL (K-11): no view-state change here; the loop performs the effect. ----
            Action::Quit => Outcome::Quit,
            Action::PauseResume => Outcome::PauseResume,
            Action::SingleStep => Outcome::SingleStep,
            Action::DensityToggle => Outcome::DensityToggle,
            Action::SpeedUp => Outcome::SpeedChanged { faster: true },
            Action::SpeedDown => Outcome::SpeedChanged { faster: false },

            // ---- TAB switching (K-7/K-9a): change tab only, never pane focus. ----
            Action::TabTo(tab) => {
                self.tabs.switch_to(tab);
                Outcome::ViewChanged
            }
            Action::TabNext => {
                self.tabs.cycle_next();
                Outcome::ViewChanged
            }
            Action::TabPrev => {
                self.tabs.cycle_prev();
                Outcome::ViewChanged
            }

            // ---- TWO-LEVEL focus (K-9b). ----
            Action::Engage => {
                let f = self.tabs.active_focus_mut();
                let was = *f;
                f.engage();
                if *f == was {
                    Outcome::Ignored
                } else {
                    Outcome::ViewChanged
                }
            }
            Action::Disengage => {
                let f = self.tabs.active_focus_mut();
                let was = *f;
                f.disengage();
                if *f == was {
                    Outcome::Ignored
                } else {
                    Outcome::ViewChanged
                }
            }
            Action::FocusMove(dir) | Action::Select(dir) => {
                let f = self.tabs.active_focus_mut();
                let was = *f;
                if f.is_engaged() {
                    f.select_move(dir, live_len);
                } else {
                    f.highlight_move(dir);
                }
                if *f == was {
                    Outcome::Ignored
                } else {
                    Outcome::ViewChanged
                }
            }
            Action::MatrixColumn(dir) => {
                let f = self.tabs.active_focus_mut();
                let was = *f;
                f.column_move(dir, live_cols);
                if *f == was {
                    Outcome::Ignored
                } else {
                    Outcome::ViewChanged
                }
            }

            // ---- ACTIVE-pane paging (K-9): the loop owns the scroll offset. ----
            Action::PageScroll(dir) => Outcome::PageScroll(dir),

            // ---- CIV-LIST contextual (K-6/K-6a): the loop owns the page index / focal subject. ----
            Action::PageCivList(dir) => Outcome::PageCivList(dir),
            Action::SetFocal => Outcome::SetFocal,

            // ---- REPLAY seek (K-12): the loop owns the keyframe cursor. ----
            Action::SeekKeyframe(dir) => Outcome::Seek(SeekOutcome::Step(dir)),
            Action::SeekFirst => Outcome::Seek(SeekOutcome::First),
            Action::SeekLast => Outcome::Seek(SeekOutcome::Last),

            // ---- Unbound. ----
            Action::NoOp => Outcome::Ignored,
        }
    }

    /// RE-CLAMP the active tab's focus for a new focusable-pane count (S-6(c)) — the per-frame hook the
    /// loop calls when a compaction drops panes (e.g. a civ collapse shrinks a tab's pane set). Delegates
    /// to [`focus::PaneFocus::reclamp_for_pane_count`]. View state only (D-3).
    pub fn reclamp_active_focus(&mut self, new_pane_count: usize) {
        self.tabs
            .active_focus_mut()
            .reclamp_for_pane_count(new_pane_count);
    }

    /// CLAMP the active tab's engaged selection to a fresh live row count (K-5/S-6(c)) — the loop's
    /// per-frame guard when the engaged list shrank (a collapsed civ, S-6). View state only (D-3).
    pub fn clamp_active_selection(&mut self, live_len: usize) {
        self.tabs.active_focus_mut().clamp_selection(live_len);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn default_is_live_world_tab_at_first_entry() {
        let st = InputState::new();
        assert!(!st.is_replay());
        assert_eq!(st.active_tab(), Tab::World);
        assert!(!st.focus().is_engaged()); // World is multi-pane → NAV at first entry.
    }

    #[test]
    fn global_actions_report_their_outcome_without_changing_view() {
        let mut st = InputState::new();
        let before = st.clone();
        assert_eq!(st.apply(Action::Quit, 0, 0), Outcome::Quit);
        assert_eq!(st.apply(Action::PauseResume, 0, 0), Outcome::PauseResume);
        assert_eq!(st.apply(Action::SingleStep, 0, 0), Outcome::SingleStep);
        assert_eq!(
            st.apply(Action::DensityToggle, 0, 0),
            Outcome::DensityToggle
        );
        assert_eq!(
            st.apply(Action::SpeedUp, 0, 0),
            Outcome::SpeedChanged { faster: true }
        );
        assert_eq!(
            st.apply(Action::SpeedDown, 0, 0),
            Outcome::SpeedChanged { faster: false }
        );
        // None of the global actions mutated the tab/focus view state.
        assert_eq!(st, before);
    }

    #[test]
    fn tab_actions_switch_tab_without_moving_pane_focus() {
        let mut st = InputState::new();
        // Engage World, then switch tabs: focus is preserved per tab.
        st.apply(Action::Engage, 0, 0);
        assert!(st.focus().is_engaged());
        assert_eq!(
            st.apply(Action::TabTo(Tab::Civilizations), 0, 0),
            Outcome::ViewChanged
        );
        assert_eq!(st.active_tab(), Tab::Civilizations);
        assert!(!st.focus().is_engaged(), "switch did not move Civ focus");
        // Back to World: engaged state restored.
        st.apply(Action::TabTo(Tab::World), 0, 0);
        assert!(st.focus().is_engaged());
        // Tab/Shift-Tab cycle.
        assert_eq!(st.apply(Action::TabNext, 0, 0), Outcome::ViewChanged);
        assert_eq!(st.active_tab(), Tab::Civilizations);
        assert_eq!(st.apply(Action::TabPrev, 0, 0), Outcome::ViewChanged);
        assert_eq!(st.active_tab(), Tab::World);
    }

    #[test]
    fn enter_engages_then_esc_disengages_through_apply() {
        let mut st = InputState::new(); // World: NAV.
        assert_eq!(st.apply(Action::Engage, 0, 0), Outcome::ViewChanged);
        assert!(st.focus().is_engaged());
        // Enter again is a no-op (already engaged).
        assert_eq!(st.apply(Action::Engage, 0, 0), Outcome::Ignored);
        assert_eq!(st.apply(Action::Disengage, 0, 0), Outcome::ViewChanged);
        assert!(!st.focus().is_engaged());
        // Esc at NAV is a no-op.
        assert_eq!(st.apply(Action::Disengage, 0, 0), Outcome::Ignored);
    }

    #[test]
    fn focus_move_picks_highlight_at_nav_and_selection_when_engaged() {
        let mut st = InputState::new(); // World, 3 panes, NAV.
        assert_eq!(
            st.apply(Action::FocusMove(VertDir::Down), 0, 0),
            Outcome::ViewChanged
        );
        assert_eq!(st.focus().highlighted(), 1);
        // Engage and move selection (bounded by live_len).
        st.apply(Action::Engage, 0, 0);
        assert_eq!(
            st.apply(Action::FocusMove(VertDir::Down), 5, 0),
            Outcome::ViewChanged
        );
        assert_eq!(st.focus().selection(), 1);
        // At the end of the list the move is a no-op.
        st.apply(Action::FocusMove(VertDir::Down), 2, 0);
        let sel = st.focus().selection();
        assert_eq!(
            st.apply(Action::FocusMove(VertDir::Down), 2, 0),
            Outcome::Ignored
        );
        assert_eq!(st.focus().selection(), sel);
    }

    #[test]
    fn paging_and_contextual_and_seek_route_to_outcomes() {
        let mut st = InputState::new();
        assert_eq!(
            st.apply(Action::PageScroll(PageDir::Down), 0, 0),
            Outcome::PageScroll(PageDir::Down)
        );
        assert_eq!(
            st.apply(Action::PageCivList(PageDir::Up), 0, 0),
            Outcome::PageCivList(PageDir::Up)
        );
        assert_eq!(st.apply(Action::SetFocal, 0, 0), Outcome::SetFocal);
        // Seek actions route to seek outcomes (only emitted in replay by the binding table).
        let mut rp = InputState::new_replay();
        assert_eq!(
            rp.apply(Action::SeekKeyframe(SeekDir::Forward), 0, 0),
            Outcome::Seek(SeekOutcome::Step(SeekDir::Forward))
        );
        assert_eq!(
            rp.apply(Action::SeekFirst, 0, 0),
            Outcome::Seek(SeekOutcome::First)
        );
        assert_eq!(
            rp.apply(Action::SeekLast, 0, 0),
            Outcome::Seek(SeekOutcome::Last)
        );
    }

    #[test]
    fn noop_is_ignored() {
        let mut st = InputState::new();
        let before = st.clone();
        assert_eq!(st.apply(Action::NoOp, 0, 0), Outcome::Ignored);
        assert_eq!(st, before);
    }

    #[test]
    fn reclamp_and_clamp_helpers_apply_s6c_to_the_active_tab() {
        let mut st = InputState::new(); // World, 3 panes.
        st.apply(Action::FocusMove(VertDir::Down), 0, 0);
        st.apply(Action::FocusMove(VertDir::Down), 0, 0); // highlight pane 2
        st.apply(Action::Engage, 0, 0);
        st.reclamp_active_focus(1); // panes dropped to 1: permanently engaged at 0 (S-6(c)).
        assert_eq!(st.focus().highlighted(), 0);
        assert!(st.focus().is_engaged());
        // Selection clamp.
        let mut st2 = InputState::new();
        st2.apply(Action::Engage, 0, 0);
        for _ in 0..4 {
            st2.apply(Action::FocusMove(VertDir::Down), 6, 0);
        }
        assert_eq!(st2.focus().selection(), 4);
        st2.clamp_active_selection(2);
        assert_eq!(st2.focus().selection(), 1);
    }
}
