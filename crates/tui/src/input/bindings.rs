//! `input::bindings` — the BINDING TABLE (REQUIREMENTS-TUI.md §8 K-1..K-12, K-11).
//!
//! [`resolve`] is a PURE function `(KeyEvent, &InputState) -> Action`: it maps EXACTLY ONE [`Action`] to
//! each key per FOCUS STATE (active tab + highlighted pane + engaged level + run mode), so the binding
//! table is unambiguous (K-11 "each key maps to exactly one action per focus state; no two keys collide
//! on one action in a state"). It is a pure lookup — no IO, no mutation, no view-state change (G-7 / D-3).
//!
//! # GLOBAL vs CONTEXTUAL separation (K-11)
//!
//! Resolution is two-phase, GLOBAL FIRST:
//! 1. [`resolve_global`] — the FOCUS-INDEPENDENT set (K-11): `q`/Ctrl-C/Ctrl-D quit (K-1), Space
//!    pause/resume (K-2), `s`/`.` single-step (K-3), `d` density (K-8), Left/Right (`+`/`-`) speed (K-4).
//!    These fire the SAME action in EVERY focus state and are never gated. Esc is NEVER here (it is
//!    cancel/disengage, K-9b) — so a stray Esc never quits (K-1).
//! 2. [`resolve_contextual`] — only reached when phase 1 returns `None`: the per-state keys (Enter/Esc
//!    focus, Up/Down highlight-or-select, h/l matrix column, PgUp/PgDn/Home/End paging, `[`/`]`/`f` civ
//!    contextual, 1-7/Tab/Shift-Tab tab switch, `<`/`>`/`g`/`G` replay seek). An unbound key →
//!    [`Action::NoOp`].
//!
//! Because the global phase runs first and the contextual phase NEVER re-binds a global key, the two sets
//! are disjoint by construction — every key resolves to exactly one action in every state (K-11).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (K-1..K-12, NAV/ENGAGED); a
//! module-scoped allow is cleaner than backticking every token (mirrors `crate::lifecycle`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::input::focus::{HorizDir, VertDir};
use crate::input::tabs::{PaneKind, Tab};
use crate::input::{Action, InputState, PageDir, SeekDir};

/// Resolve a key event to its SINGLE [`Action`] for the current focus state (K-11). GLOBAL set first
/// (focus-independent, K-1..K-4/K-8), then the contextual per-state binding; an unbound key →
/// [`Action::NoOp`].
///
/// Only KEY-PRESS (and key-repeat) events bind — a key RELEASE resolves to [`Action::NoOp`] so a terminal
/// that reports releases (the crossterm enhancement, Windows always) never double-fires an action.
#[must_use]
pub fn resolve(key: KeyEvent, ctx: &InputState) -> Action {
    // Ignore key releases: only Press / Repeat carry an intended action (D-4 totality — a Release is a
    // well-defined NoOp, never a second fire).
    if matches!(key.kind, KeyEventKind::Release) {
        return Action::NoOp;
    }
    // Phase 1: the FOCUS-INDEPENDENT global set (K-11) — same action in every state, never gated.
    if let Some(global) = resolve_global(key) {
        return global;
    }
    // Phase 2: the per-state contextual binding (never re-binds a global key, so the sets are disjoint).
    resolve_contextual(key, ctx)
}

/// The FOCUS-INDEPENDENT GLOBAL set (K-11): the SAME action in every focus state, never gated. Returns
/// `None` for any key NOT in the global set, so [`resolve`] falls through to the contextual phase.
///
/// Esc is deliberately ABSENT (K-1: Esc is never quit; it is cancel/disengage, handled contextually).
#[must_use]
fn resolve_global(key: KeyEvent) -> Option<Action> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        // q / Ctrl-C / Ctrl-D — quit (K-1).
        KeyCode::Char('q') => Some(Action::Quit),
        KeyCode::Char('c' | 'd') if ctrl => Some(Action::Quit),
        // Space — pause / resume (K-2).
        KeyCode::Char(' ') => Some(Action::PauseResume),
        // s / . — single-step (K-3).
        KeyCode::Char('s' | '.') => Some(Action::SingleStep),
        // d — density toggle (K-8).
        KeyCode::Char('d') if !ctrl => Some(Action::DensityToggle),
        // Left / Right (and + / -) — speed (K-4). Always drive speed, in every view; in an ENGAGED matrix
        // pane Left/Right STILL stay global speed and never move the cursor (K-9b) — that is why speed is
        // GLOBAL (resolved here, before any contextual matrix handling).
        KeyCode::Right | KeyCode::Char('+') => Some(Action::SpeedUp),
        KeyCode::Left | KeyCode::Char('-') => Some(Action::SpeedDown),
        _ => None,
    }
}

/// The CONTEXTUAL per-state binding (K-9b/K-7/K-9a/K-6/K-9/K-12) — reached only when the key is NOT in the
/// global set. Maps the key to exactly one action for `(active tab, highlighted pane, engaged level, run
/// mode)`. An unbound key → [`Action::NoOp`].
#[must_use]
fn resolve_contextual(key: KeyEvent, ctx: &InputState) -> Action {
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    match key.code {
        // ---- TAB switching (K-7 / K-9a) — never moves pane focus, in every focus/engagement state. ----
        // Number keys 1-9: 1-7 jump to a tab, 8-9 reserved → NoOp (L-4 / K-7).
        KeyCode::Char(c @ '1'..='9') => digit_to_tab_action(c),
        // Tab cycles forward; Shift-Tab / BackTab cycles back (K-9a, wrapping).
        KeyCode::Tab => {
            if shift {
                Action::TabPrev
            } else {
                Action::TabNext
            }
        }
        KeyCode::BackTab => Action::TabPrev,

        // ---- TWO-LEVEL focus (K-9b). ----
        KeyCode::Enter => Action::Engage,
        // Esc: disengage / cancel (K-9b) — NEVER quit (K-1). The state machine no-ops it at NAV / on a
        // single-pane / placeholder tab; the binding is always Disengage so precedence (overlay close
        // first, K-9b) is the loop's concern, not the table's.
        KeyCode::Esc => Action::Disengage,

        // Up / Down (and j / k) — pane HIGHLIGHT at NAV, in-pane SELECT/scroll when ENGAGED (K-9b/K-5).
        // The action is FocusMove either way; `InputState::apply` picks highlight-vs-select from the live
        // level — so this is exactly one action per focus state (K-11).
        KeyCode::Up | KeyCode::Char('k') => Action::FocusMove(VertDir::Up),
        KeyCode::Down | KeyCode::Char('j') => Action::FocusMove(VertDir::Down),

        // h / l — matrix COLUMN move, ONLY when a MATRIX pane is the active (engaged) pane (K-9b). On any
        // other pane h / l are unbound (NoOp) — Left/Right are the global speed keys (resolved earlier),
        // so the matrix-column complement is the vi-pair h/l, never the arrows.
        KeyCode::Char('h') => matrix_column_action(ctx, HorizDir::Left),
        KeyCode::Char('l') => matrix_column_action(ctx, HorizDir::Right),

        // ---- ACTIVE-pane paging (K-9 / E-4) — both NAV and ENGAGED, every tab. ----
        KeyCode::PageUp => Action::PageScroll(PageDir::Up),
        KeyCode::PageDown => Action::PageScroll(PageDir::Down),
        // Home / End keep their K-9 paging meaning in EVERY mode (never reassigned to seek, K-12).
        KeyCode::Home => Action::PageScroll(PageDir::Home),
        KeyCode::End => Action::PageScroll(PageDir::End),

        // ---- CIV-LIST contextual (K-6 / K-6a) — only when the relevant list is the active pane. ----
        KeyCode::Char('[') => civ_page_action(ctx, PageDir::Up),
        KeyCode::Char(']') => civ_page_action(ctx, PageDir::Down),
        KeyCode::Char('f') => focal_action(ctx),

        // ---- REPLAY keyframe seek (K-12) — bound ONLY in replay mode; unbound (NoOp) in a live run. ----
        KeyCode::Char('<') => seek_step_action(ctx, SeekDir::Back),
        KeyCode::Char('>') => seek_step_action(ctx, SeekDir::Forward),
        KeyCode::Char('g') => seek_first_action(ctx),
        KeyCode::Char('G') => seek_last_action(ctx),

        // Any other key is unbound in this state (K-11) — a well-defined no-op.
        _ => Action::NoOp,
    }
}

/// Map a number-key digit `'1'..='9'` to a tab-switch action (K-7 / L-4): `1`-`7` jump to a tab; the
/// reserved `8`-`9` are an unbound digit → [`Action::NoOp`].
#[must_use]
fn digit_to_tab_action(c: char) -> Action {
    // `c` is in `'1'..='9'` (caller guard), so `to_digit(10)` is `Some(1..=9)`; the `map_or` keeps this
    // total without an `unwrap` (the None branch is unreachable but well-defined).
    c.to_digit(10).map_or(Action::NoOp, |d| {
        // `d` is 1..=9, well within u8.
        let digit = u8::try_from(d).unwrap_or(0);
        Tab::from_number_key(digit).map_or(Action::NoOp, Action::TabTo)
    })
}

/// `h`/`l` resolve to a matrix-column move ONLY when the active (engaged) pane is a [`PaneKind::Matrix`]
/// AND the focus is ENGAGED (K-9b); otherwise they are unbound ([`Action::NoOp`]).
#[must_use]
fn matrix_column_action(ctx: &InputState, dir: HorizDir) -> Action {
    let focus = ctx.focus();
    if focus.is_engaged() && active_pane_kind(ctx) == PaneKind::Matrix {
        Action::MatrixColumn(dir)
    } else {
        Action::NoOp
    }
}

/// `[`/`]` page the civ list ONLY when the active pane is the [`PaneKind::CivList`] (K-6, matching the K-5
/// gating); a no-op on any other pane.
#[must_use]
fn civ_page_action(ctx: &InputState, dir: PageDir) -> Action {
    if active_pane_kind(ctx) == PaneKind::CivList {
        Action::PageCivList(dir)
    } else {
        Action::NoOp
    }
}

/// `f` sets the FOCAL subject ONLY where a focal concept applies and NOT at the NAV level (K-6a): the
/// focal CIV when the civ list is the active pane, the focal LINEAGE when the Life lineage list is active.
/// A no-op elsewhere and at NAV.
#[must_use]
fn focal_action(ctx: &InputState) -> Action {
    let focus = ctx.focus();
    // K-6a: "no-op ... at the NAV level" — focal applies only to the engaged subject.
    if !focus.is_engaged() {
        return Action::NoOp;
    }
    match active_pane_kind(ctx) {
        PaneKind::CivList | PaneKind::LineageList => Action::SetFocal,
        _ => Action::NoOp,
    }
}

/// `<`/`>` step a keyframe ONLY in replay mode (K-12); unbound (NoOp) in a live run.
#[must_use]
fn seek_step_action(ctx: &InputState, dir: SeekDir) -> Action {
    if ctx.is_replay() {
        Action::SeekKeyframe(dir)
    } else {
        Action::NoOp
    }
}

/// `g` seeks the first keyframe ONLY in replay mode (K-12); unbound in a live run.
#[must_use]
fn seek_first_action(ctx: &InputState) -> Action {
    if ctx.is_replay() {
        Action::SeekFirst
    } else {
        Action::NoOp
    }
}

/// `G` seeks the last keyframe ONLY in replay mode (K-12); unbound in a live run.
#[must_use]
fn seek_last_action(ctx: &InputState) -> Action {
    if ctx.is_replay() {
        Action::SeekLast
    } else {
        Action::NoOp
    }
}

/// The [`PaneKind`] of the currently active (highlighted/engaged) pane in the active tab — the lookup the
/// contextual gates (`h`/`l`, `[`/`]`, `f`) consult to scope themselves to the right pane (K-9b/K-6).
#[must_use]
fn active_pane_kind(ctx: &InputState) -> PaneKind {
    ctx.active_tab().pane_kind(ctx.focus().highlighted())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::input::focus::FocusLevel;

    /// A press KeyEvent with no modifiers.
    fn k(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }
    /// A press KeyEvent with the given modifiers.
    fn km(code: KeyCode, mods: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, mods)
    }
    /// A char press.
    fn ch(c: char) -> KeyEvent {
        k(KeyCode::Char(c))
    }

    /// Every focus state we sweep in the exhaustive test: an `InputState` at a given tab, highlighted
    /// pane, and engaged level. Built by switching the tab then driving the focus to the target pane/level
    /// through the public transitions (so the state is always a REACHABLE one, never hand-forged).
    fn state_at(tab: Tab, highlighted: usize, engaged: bool, replay: bool) -> InputState {
        let mut st = if replay {
            InputState::new_replay()
        } else {
            InputState::new()
        };
        // Switch to the target tab (never moves pane focus).
        st.apply(Action::TabTo(tab), 0, 0);
        // Move the NAV highlight to the target pane (no-op on single/placeholder tabs).
        // Drive via FocusMove(Down) `highlighted` times from pane 0.
        for _ in 0..highlighted {
            st.apply(Action::FocusMove(VertDir::Down), 0, 0);
        }
        // Engage if requested (and possible). Single-pane tabs are already engaged.
        if engaged {
            st.apply(Action::Engage, 0, 0);
        } else {
            // Make sure we are at NAV (multi-pane). A single-pane tab cannot be at NAV — skip it there.
            st.apply(Action::Disengage, 0, 0);
        }
        st
    }

    /// Enumerate EVERY reachable focus state: each tab × each focusable pane × {NAV, ENGAGED} (skipping
    /// the impossible NAV state of a single-pane tab and the engaged-only/placeholder edge), in both live
    /// and replay mode.
    fn all_focus_states() -> Vec<InputState> {
        let mut out = Vec::new();
        for replay in [false, true] {
            for tab in Tab::ALL {
                let panes = tab.pane_count().max(1);
                for hi in 0..panes {
                    if tab.pane_count() == 1 {
                        // Single-pane: only the permanently-engaged state exists.
                        out.push(state_at(tab, hi, true, replay));
                    } else {
                        out.push(state_at(tab, hi, false, replay)); // NAV
                        out.push(state_at(tab, hi, true, replay)); // ENGAGED
                    }
                }
            }
        }
        out
    }

    #[test]
    fn global_set_is_identical_across_every_focus_state() {
        // K-11: the FOCUS-INDEPENDENT global set fires the SAME action in every state, never gated.
        let globals: [(KeyEvent, Action); 9] = [
            (ch('q'), Action::Quit),
            (km(KeyCode::Char('c'), KeyModifiers::CONTROL), Action::Quit),
            (km(KeyCode::Char('d'), KeyModifiers::CONTROL), Action::Quit),
            (ch(' '), Action::PauseResume),
            (ch('s'), Action::SingleStep),
            (ch('.'), Action::SingleStep),
            (k(KeyCode::Left), Action::SpeedDown),
            (k(KeyCode::Right), Action::SpeedUp),
            // `d` (no ctrl) is the density toggle global.
            (ch('d'), Action::DensityToggle),
        ];
        for st in all_focus_states() {
            for (key, want) in globals {
                assert_eq!(
                    resolve(key, &st),
                    want,
                    "global key {key:?} must be {want:?} in tab {:?} hi {} engaged {}",
                    st.active_tab(),
                    st.focus().highlighted(),
                    st.focus().is_engaged()
                );
            }
        }
    }

    #[test]
    fn esc_is_never_quit_in_any_state() {
        // K-1: Esc is cancel/disengage, NEVER quit — in every focus state.
        for st in all_focus_states() {
            let a = resolve(k(KeyCode::Esc), &st);
            assert_ne!(a, Action::Quit, "Esc must never resolve to Quit");
            assert_eq!(a, Action::Disengage, "Esc is always the disengage binding");
        }
    }

    #[test]
    fn every_key_resolves_to_exactly_one_action_per_state() {
        // K-11: the binding table is a FUNCTION — each key maps to exactly one action per focus state.
        // `resolve` returns a single Action by construction; this asserts it is deterministic (same key,
        // same state → same action) and total over a representative key alphabet.
        let alphabet: Vec<KeyEvent> = vec![
            ch('q'),
            km(KeyCode::Char('c'), KeyModifiers::CONTROL),
            km(KeyCode::Char('d'), KeyModifiers::CONTROL),
            ch(' '),
            ch('s'),
            ch('.'),
            ch('d'),
            k(KeyCode::Left),
            k(KeyCode::Right),
            ch('+'),
            ch('-'),
            ch('1'),
            ch('2'),
            ch('3'),
            ch('4'),
            ch('5'),
            ch('6'),
            ch('7'),
            ch('8'),
            ch('9'),
            k(KeyCode::Tab),
            km(KeyCode::Tab, KeyModifiers::SHIFT),
            k(KeyCode::BackTab),
            k(KeyCode::Enter),
            k(KeyCode::Esc),
            k(KeyCode::Up),
            k(KeyCode::Down),
            ch('j'),
            ch('k'),
            ch('h'),
            ch('l'),
            k(KeyCode::PageUp),
            k(KeyCode::PageDown),
            k(KeyCode::Home),
            k(KeyCode::End),
            ch('['),
            ch(']'),
            ch('f'),
            ch('<'),
            ch('>'),
            ch('g'),
            ch('G'),
            ch('z'), // an unbound key
        ];
        for st in all_focus_states() {
            for key in &alphabet {
                // Determinism: two resolves agree (a function, K-11).
                assert_eq!(resolve(*key, &st), resolve(*key, &st));
            }
        }
    }

    #[test]
    fn number_keys_switch_tabs_and_reserved_digits_are_noop() {
        // K-7 / L-4: 1-7 → tabs, 8-9 reserved → NoOp, in every state.
        for st in all_focus_states() {
            assert_eq!(resolve(ch('1'), &st), Action::TabTo(Tab::World));
            assert_eq!(resolve(ch('7'), &st), Action::TabTo(Tab::Life));
            assert_eq!(resolve(ch('8'), &st), Action::NoOp);
            assert_eq!(resolve(ch('9'), &st), Action::NoOp);
        }
    }

    #[test]
    fn tab_keys_cycle_and_never_move_pane_focus() {
        // K-9a: Tab → next, Shift-Tab / BackTab → prev, in every focus/engagement state.
        for st in all_focus_states() {
            assert_eq!(resolve(k(KeyCode::Tab), &st), Action::TabNext);
            assert_eq!(
                resolve(km(KeyCode::Tab, KeyModifiers::SHIFT), &st),
                Action::TabPrev
            );
            assert_eq!(resolve(k(KeyCode::BackTab), &st), Action::TabPrev);
        }
    }

    #[test]
    fn up_down_and_vi_synonyms_are_focus_move() {
        // K-9b/K-5: Up/Down (== k/j) are the FocusMove pair in every state (the apply picks highlight vs
        // select from the live level).
        for st in all_focus_states() {
            assert_eq!(resolve(k(KeyCode::Up), &st), Action::FocusMove(VertDir::Up));
            assert_eq!(resolve(ch('k'), &st), Action::FocusMove(VertDir::Up));
            assert_eq!(
                resolve(k(KeyCode::Down), &st),
                Action::FocusMove(VertDir::Down)
            );
            assert_eq!(resolve(ch('j'), &st), Action::FocusMove(VertDir::Down));
        }
    }

    #[test]
    fn matrix_columns_bind_only_on_an_engaged_matrix_pane() {
        // K-9b: h/l move the matrix column ONLY on the engaged Culture diplomacy-matrix pane.
        let culture_matrix_engaged = state_at(Tab::Culture, 1, true, false);
        assert_eq!(culture_matrix_engaged.focus().level(), FocusLevel::Engaged);
        assert_eq!(
            culture_matrix_engaged.active_tab().pane_kind(1),
            PaneKind::Matrix
        );
        assert_eq!(
            resolve(ch('h'), &culture_matrix_engaged),
            Action::MatrixColumn(HorizDir::Left)
        );
        assert_eq!(
            resolve(ch('l'), &culture_matrix_engaged),
            Action::MatrixColumn(HorizDir::Right)
        );
        // On the matrix pane at NAV (not engaged): h/l are unbound.
        let culture_matrix_nav = state_at(Tab::Culture, 1, false, false);
        assert_eq!(resolve(ch('h'), &culture_matrix_nav), Action::NoOp);
        // On a non-matrix pane (World map): h/l are unbound everywhere.
        for st in all_focus_states() {
            if active_pane_kind(&st) != PaneKind::Matrix || !st.focus().is_engaged() {
                assert_eq!(resolve(ch('h'), &st), Action::NoOp);
                assert_eq!(resolve(ch('l'), &st), Action::NoOp);
            }
        }
    }

    #[test]
    fn civ_paging_and_focal_bind_only_on_their_panes() {
        // K-6: [ / ] page the civ list only when the civ list is the active pane.
        let civ_list_nav = state_at(Tab::Civilizations, 0, false, false);
        assert_eq!(civ_list_nav.active_tab().pane_kind(0), PaneKind::CivList);
        assert_eq!(
            resolve(ch('['), &civ_list_nav),
            Action::PageCivList(PageDir::Up)
        );
        assert_eq!(
            resolve(ch(']'), &civ_list_nav),
            Action::PageCivList(PageDir::Down)
        );
        // f at NAV is a no-op (K-6a "no-op ... at the NAV level").
        assert_eq!(resolve(ch('f'), &civ_list_nav), Action::NoOp);
        // f on the ENGAGED civ list sets focal.
        let civ_list_engaged = state_at(Tab::Civilizations, 0, true, false);
        assert_eq!(resolve(ch('f'), &civ_list_engaged), Action::SetFocal);
        // f on the ENGAGED Life lineage list sets focal (focal lineage).
        let life_list_engaged = state_at(Tab::Life, 0, true, false);
        assert_eq!(
            life_list_engaged.active_tab().pane_kind(0),
            PaneKind::LineageList
        );
        assert_eq!(resolve(ch('f'), &life_list_engaged), Action::SetFocal);
        // [ / ] on a non-civ pane is a no-op (e.g. World log).
        let world_log = state_at(Tab::World, 0, false, false);
        assert_eq!(resolve(ch('['), &world_log), Action::NoOp);
    }

    #[test]
    fn paging_keys_bind_in_both_levels_and_home_end_never_seek() {
        // K-9 / K-12: PgUp/PgDn/Home/End page the active pane in EVERY mode; Home/End are never reassigned
        // to keyframe seek (even in replay).
        for st in all_focus_states() {
            assert_eq!(
                resolve(k(KeyCode::PageUp), &st),
                Action::PageScroll(PageDir::Up)
            );
            assert_eq!(
                resolve(k(KeyCode::PageDown), &st),
                Action::PageScroll(PageDir::Down)
            );
            assert_eq!(
                resolve(k(KeyCode::Home), &st),
                Action::PageScroll(PageDir::Home)
            );
            assert_eq!(
                resolve(k(KeyCode::End), &st),
                Action::PageScroll(PageDir::End)
            );
        }
    }

    #[test]
    fn seek_keys_bind_only_in_replay_mode() {
        // K-12: < / > / g / G bind only in replay; unbound (NoOp) live.
        for st in all_focus_states() {
            if st.is_replay() {
                assert_eq!(resolve(ch('<'), &st), Action::SeekKeyframe(SeekDir::Back));
                assert_eq!(
                    resolve(ch('>'), &st),
                    Action::SeekKeyframe(SeekDir::Forward)
                );
                assert_eq!(resolve(ch('g'), &st), Action::SeekFirst);
                assert_eq!(resolve(ch('G'), &st), Action::SeekLast);
            } else {
                assert_eq!(resolve(ch('<'), &st), Action::NoOp);
                assert_eq!(resolve(ch('>'), &st), Action::NoOp);
                assert_eq!(resolve(ch('g'), &st), Action::NoOp);
                assert_eq!(resolve(ch('G'), &st), Action::NoOp);
            }
        }
    }

    #[test]
    fn enter_is_engage_and_unbound_keys_are_noop() {
        for st in all_focus_states() {
            assert_eq!(resolve(k(KeyCode::Enter), &st), Action::Engage);
            assert_eq!(resolve(ch('z'), &st), Action::NoOp);
            assert_eq!(resolve(ch('w'), &st), Action::NoOp);
        }
    }

    #[test]
    fn key_release_is_a_noop() {
        // A key RELEASE never fires an action (no double-fire on enhancement-capable terminals).
        let st = InputState::new();
        let release = KeyEvent::new_with_kind(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert_eq!(resolve(release, &st), Action::NoOp);
    }

    #[test]
    fn density_d_and_ctrl_d_quit_do_not_collide() {
        // `d` is density (K-8); Ctrl-D is quit (K-1) — distinct actions, no collision.
        let st = InputState::new();
        assert_eq!(resolve(ch('d'), &st), Action::DensityToggle);
        assert_eq!(
            resolve(km(KeyCode::Char('d'), KeyModifiers::CONTROL), &st),
            Action::Quit
        );
    }
}
