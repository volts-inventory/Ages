//! `paint` — the ~30fps interactive PAINT / EVENT loop (REQUIREMENTS-TUI.md §9 T-5/T-6, §8
//! K-1..K-11, §2 C-6/C-7/C-17, §1 G-1/G-6/G-7, §14 H-4/H-5, D-4(b)).
//!
//! This is the M8.6 PACE-CLOCK task: the REAL launch body [`run_app`] the orchestrator points
//! [`crate::launch`] at. It wires the seam (`crate::seam`), the mirror (`crate::mirror`), the input state
//! machine (`crate::input`), the clock (`crate::clock`), the scrollbar (`crate::scrollbar`), the panes,
//! and the screen (`crate::screen`) into ONE running dashboard.
//!
//! # The SOLE paint loop (T-5 / T-6)
//!
//! The ~30fps poll is the SOLE paint loop. Each iteration:
//! 1. POLL crossterm for up to ~33ms ([`POLL_TIMEOUT`], [`crossterm::event::poll`]); read any pending
//!    events ([`crossterm::event::read`]).
//! 2. DRAIN the kernel channel into the [`crate::mirror::MirrorState`] (READ-ONLY — G-1 / D-3; the drain
//!    NEVER blocks the kernel — G-6: the channel is the lossy display path, T-3).
//! 3. SNAPSHOT the drained state into the RENDER MODEL at the C-7 `frame_every_ticks` cadence — a
//!    DATA-FRESHNESS throttle ONLY (T-6): the PAINT still happens every ~33ms regardless. While PAUSED
//!    (K-2) the render model holds its last adopted snapshot; a SINGLE-STEP (K-3 / H-5) adopts exactly one
//!    fresh keyframe then re-pauses and forces an immediate re-render.
//! 4. RESOLVE each key ([`crate::input::bindings::resolve`] → [`crate::input::InputState::apply`]) and
//!    handle the [`crate::input::Outcome`]: Quit → [`crate::lifecycle::request_quit`] + break;
//!    PauseResume / SpeedUp / SpeedDown adjust the LIVE [`crate::pace::DisplayPacing`] + speed ladder
//!    without restarting the run (K-4 / K-10); tab/focus/scroll update the [`crate::input::InputState`] /
//!    render model.
//! 5. RECOMPOSE on a settled resize ([`crate::resize`]) and RENDER the active tab's
//!    [`crate::compositor::FrameContent`] through [`crate::screen::Screen`].
//! 6. On a TERMINAL beat (`RunEnd` / `RunAborted`) STOP the clock (H-4), pin the lifecycle banner, keep
//!    the last good frame, and on loop exit return the [`crate::lifecycle::exit_code`].
//!
//! `frame_every_ticks` NEVER reduces UI responsiveness (T-6): it gates only how often map CONTENT
//! refreshes, never the ~33ms paint/poll cadence. `tick_rate_ms` is the display-only sim-thread pace
//! knob (G-7); the speed ladder (K-4) adjusts it LIVE.
//!
//! # Robustness (D-4 / H-4)
//!
//! The loop MUST never crash (D-4): no unwrap / expect / panic / todo. A kernel FAULT is NOT a loop crash
//! — it arrives as a `RunAborted` terminal beat the mirror folds (H-4), the loop pins the abort banner and
//! exits with the distinct non-zero code. A truncated stream (no terminal beat) is the D-4(d) partial-
//! record floor. An `io::Error` from the render flush (the tty went away) ends the loop cleanly.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors the M8 siblings).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): the loop must never crash.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::io::{self, Write as _};
use std::time::{Duration, Instant};

use ratatui::backend::Backend;

use ages_cli::ConstantsProfile;
use ages_tellings::feed_read::{parse_record, read_window, EventView, FeedWindow, RecordView};

use crate::clock::Clock;
use crate::compositor::{FrameContent, ResizeDebounce};
use crate::fmt_num::TempUnit;
use crate::input::tabs::Tab;
use crate::input::{InputState, Outcome, PageDir};
use crate::lifecycle::{clock_running, exit_code_with_join, terminal_banner, Lifecycle};
use crate::mirror::{MirrorState, MirrorTerminal, DEFAULT_EVENT_RING_CAPACITY};
use crate::pace::DisplayPacing;
use crate::panes::log::log_lines;
use crate::panes::map::render_map_pane;
use crate::panes::planet_card::render_planet_card;
use crate::panes::sidebar::SidebarModel;
use crate::regions::{LayoutFlags, Regions};
use crate::screen::Screen;
use crate::scrollbar::Scrollbar;
use crate::seam::{spawn_kernel, KernelExit, KernelHandle};

/// The ~30fps poll timeout (T-5): ~33ms so the loop paints/polls at roughly 30 frames per second EVEN
/// while paused or at a slow tick-rate (T-6). The SOLE paint cadence.
pub const POLL_TIMEOUT: Duration = Duration::from_millis(33);

/// The FIXED SPEED LADDER (K-4): the discrete `0.1x .. max` rungs, expressed as the sim-thread
/// `tick_rate_ms` each rung paces at (C-6). Higher index ⇒ FASTER ⇒ smaller delay. Index `0` is the
/// slowest rung (`0.1x` — a long delay); the last index is the fastest (`max` — `0` ms, "as fast as
/// possible"). Left/Right (K-4) step this ladder, clamping at the rails. DISPLAY-ONLY (G-7): the rung
/// changes only the sim-thread pace, never the run-determining state (H-3a).
pub const SPEED_LADDER_MS: [u64; 8] = [500, 250, 120, 50, 25, 10, 4, 0];

/// The ladder index whose `tick_rate_ms` is closest to `target` (the rung a startup `tick_rate_ms` maps
/// to). Used so a `--tick-rate-ms` flag value lands on a real rung the K-4 keys then step from. Picks the
/// rung with the smallest absolute distance; ties resolve to the SLOWER rung (the lower index, a larger
/// delay — the conservative default).
#[must_use]
pub fn nearest_ladder_index(target: u64) -> usize {
    let mut best = 0usize;
    let mut best_dist = u64::MAX;
    for (i, &ms) in SPEED_LADDER_MS.iter().enumerate() {
        let dist = ms.abs_diff(target);
        if dist < best_dist {
            best_dist = dist;
            best = i;
        }
    }
    best
}

/// The SPEED-LADDER cursor (K-4 / K-10): a clamped index into [`SPEED_LADDER_MS`]. Left/Right step it
/// LIVE; the rails clamp (the slowest / fastest rung does not wrap). Pure VIEW state (G-7 / D-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeedLadder {
    /// The current rung index in `0..SPEED_LADDER_MS.len()`. `0` is slowest (`0.1x`), the last is fastest.
    index: usize,
}

impl SpeedLadder {
    /// Build a ladder cursor seeded from a `tick_rate_ms` (it snaps to the nearest rung — K-4).
    #[must_use]
    pub fn from_tick_rate_ms(tick_rate_ms: u64) -> Self {
        Self {
            index: nearest_ladder_index(tick_rate_ms),
        }
    }

    /// The current rung's `tick_rate_ms` (C-6) — the sim-thread pace the loop applies LIVE (G-7).
    #[must_use]
    pub fn tick_rate_ms(self) -> u64 {
        // `index` is always a valid ladder index (every mutator clamps); the fallback keeps this total
        // without an unwrap (D-4) on the impossible out-of-range index.
        SPEED_LADDER_MS.get(self.index).copied().unwrap_or(0)
    }

    /// The current rung index (`0` slowest … last fastest).
    #[must_use]
    pub fn index(self) -> usize {
        self.index
    }

    /// SPEED UP one rung (Right / `+`, K-4): move toward the FASTER rail, CLAMPING at the fastest rung (no
    /// wrap). LIVE — no run restart (K-10). Returns `true` if the rung actually changed.
    pub fn faster(&mut self) -> bool {
        let last = SPEED_LADDER_MS.len() - 1;
        if self.index < last {
            self.index += 1;
            true
        } else {
            false // already at the fastest rail — clamp (K-4).
        }
    }

    /// SPEED DOWN one rung (Left / `-`, K-4): move toward the SLOWER rail, CLAMPING at the slowest rung (no
    /// wrap). LIVE — no run restart (K-10). Returns `true` if the rung actually changed.
    pub fn slower(&mut self) -> bool {
        if self.index > 0 {
            self.index -= 1;
            true
        } else {
            false // already at the slowest rail — clamp (K-4).
        }
    }
}

/// The DISPLAY-ONLY run/render configuration `run_app` is parametrized by (G-7) — none of it is
/// run-determining. The orchestrator builds this from the CLI flags and hands it to [`run_app`].
#[derive(Clone, Copy, Debug)]
pub struct RunParams {
    /// The world seed (run-determining — passed straight to the kernel via the seam).
    pub seed: u64,
    /// The cell-count override (`None` = the header default).
    pub cells: Option<u32>,
    /// The macro-step cap (`None` = a CONTINUOUS open-ended run until quit — CONT-LOOP).
    pub cap: Option<u64>,
    /// The constants profile the kernel runs under.
    pub profile: ConstantsProfile,
    /// The DISPLAY pacing model (C-6/C-7) — the initial tick-rate + frame-every cadence (G-7).
    pub pacing: DisplayPacing,
    /// The DISPLAY-ONLY layout knobs (G-7) — the L-1..L-8 region layout flags.
    pub flags: LayoutFlags,
    /// The temperature unit the planet card renders in (C-13). Display-only.
    pub temp_unit: TempUnit,
}

/// The RENDER MODEL — the snapshot of feed state the panes render from, advanced at the C-7 data-freshness
/// cadence (T-6) and held while paused (K-2). Bounded (D-3): it retains only the LATEST committed keyframe
/// line + the header line, so a continuous run never grows it. The PAINT reads this every ~33ms; the
/// SNAPSHOT step refreshes it at the frame-every cadence.
#[derive(Clone, Debug)]
struct RenderModel {
    /// The leading header line (D-2) — retained verbatim to re-parse the map/card mini-records.
    header_line: String,
    /// The LATEST committed keyframe NDJSON line adopted into the render model (`None` before the first
    /// snapshot, or while still awaiting the first keyframe — the D-4(e) header-only state).
    keyframe_line: Option<String>,
    /// The macro-tick of the adopted keyframe (so a snapshot only re-adopts a STRICTLY NEWER keyframe).
    adopted_tick: u64,
    /// The display clock (C-17 / D-4(b)) — advanced from the adopted keyframe, stopped at a terminal beat.
    clock: Clock,
}

impl RenderModel {
    /// A fresh render model seeded from the header line (the D-4(e) header-only state — no keyframe yet).
    fn new(header_line: String) -> Self {
        Self {
            header_line,
            keyframe_line: None,
            adopted_tick: 0,
            clock: Clock::new(),
        }
    }

    /// Build a `RecordView` for the map pane from the retained `header + latest keyframe` mini-record (the
    /// same 2-line public-API pattern the mirror uses). `None` until a keyframe is adopted (the map then
    /// shows its D-4(e) placeholder).
    fn record(&self) -> Option<RecordView> {
        let kf = self.keyframe_line.as_ref()?;
        let mini = format!("{}\n{kf}", self.header_line);
        parse_record(&mini).ok()
    }

    /// Build a bounded `FeedWindow` for the card panes from the retained mini-record (one source of truth —
    /// D-3). `None` on the (deterministic, practically-impossible) read failure — the caller then renders
    /// the card pane's D-4(e) placeholder instead of a window.
    ///
    /// FIX 5: the prior fallback self-recursed on the same fixed input on `Err`, an infinite recursion /
    /// stack-overflow risk — the ONE failure mode D-4 forbids. This is now TOTAL by construction: a single
    /// `read_window` attempt with a `None` base case (the card placeholder), never a recursive retry on a
    /// deterministic failure that can never succeed.
    fn window(&self) -> Option<FeedWindow> {
        let body = match self.keyframe_line.as_ref() {
            Some(kf) => format!("{}\n{kf}", self.header_line),
            None => format!("{}\n", self.header_line),
        };
        // The header was already accepted by `MirrorState::new`, so this read succeeds in practice; on the
        // impossible deterministic failure return `None` (a guaranteed-total base case — no recursion).
        read_window(body.as_bytes(), DEFAULT_EVENT_RING_CAPACITY).ok()
    }
}

/// The full mutable LOOP STATE the pure step-fn evolves — factored out so it is testable HEADLESS (no
/// tty, no real 30fps timing): a small deterministic test drives synthetic events / mirror lines through
/// [`apply_event`] / [`drain_into`] and asserts the state.
//
// `clippy::struct_excessive_bools`: the four flags (paused / single-step-pending / density / terminal-seen)
// are INDEPENDENT loop axes — pause is the K-2 toggle, single-step the K-3 latch, density the K-8 fill
// mode, terminal-seen the H-4 one-shot. Collapsing them into an enum would conflate orthogonal state; a
// reason-tagged allow is clearer than a contrived state machine over independent display bits.
#[allow(clippy::struct_excessive_bools)]
struct LoopState {
    /// The two-level input/focus/tab state machine (K-11) — the loop resolves keys into this.
    input: InputState,
    /// The DISPLAY pacing model (C-6/C-7) — frame-every cadence + tick-rate, adjusted live (G-7).
    pacing: DisplayPacing,
    /// The K-4 speed-ladder cursor — Left/Right step it live (K-10).
    ladder: SpeedLadder,
    /// Whether the display is PAUSED (K-2): while paused the render model holds its last snapshot, but the
    /// loop STILL polls + paints every ~33ms (T-6). Toggled by Space.
    paused: bool,
    /// A pending SINGLE-STEP request (K-3 / H-5): set by `s`/`.`, consumed by the next snapshot which
    /// adopts exactly one fresh keyframe then re-pauses + forces an immediate re-render.
    single_step_pending: bool,
    /// The MAP density-vs-digit fill toggle (K-8) — display-only (G-7). Flipped by `d`.
    density: bool,
    /// The active pane's scroll offset (K-9) — view-state (D-3); the scrollbar reads it. Reset on a tab /
    /// pane focus change so each pane scrolls from its own top.
    scroll_offset: usize,
    /// `true` once a terminal beat was seen and the loop has pinned the banner / stopped the clock (H-4) —
    /// so the post-terminal frame is composed once and the loop can then exit.
    terminal_seen: bool,
    /// The REPLAY-mode cursor over a stored record (K-12 / C-15), or `None` for a LIVE run. In replay mode
    /// the K-12 seek keys are bound (`input` is built via [`InputState::new_replay`]) and an
    /// [`Outcome::Seek`] moves this cursor; in live mode this is `None` and a seek is a no-op (K-12 is
    /// replay-only). Pure display-only view state (D-3) — it never re-runs the sim from the user's view.
    replay: Option<crate::replay::mode::ReplayState>,
}

impl LoopState {
    /// The initial LIVE loop state from the run params: live input (K-12 seek keys unbound), the seeded
    /// pacing + speed ladder, running (not paused), default density, scroll at the top, no replay cursor.
    fn new(params: &RunParams) -> Self {
        Self {
            input: InputState::new(),
            pacing: params.pacing,
            ladder: SpeedLadder::from_tick_rate_ms(params.pacing.tick_rate_ms()),
            paused: false,
            single_step_pending: false,
            density: false,
            scroll_offset: 0,
            terminal_seen: false,
            replay: None,
        }
    }

    /// The initial REPLAY loop state over a stored record (K-12 / C-15): REPLAY input
    /// ([`InputState::new_replay`], so `<` / `>` / `g` / `G` bind) carrying the supplied
    /// [`ReplayState`](crate::replay::mode::ReplayState) cursor. The pacing/ladder are still seeded (the
    /// status line reads them) but the replay path never
    /// runs a kernel — it re-renders the stored record at the cursor keyframe (display-only, D-3).
    fn new_replay(params: &RunParams, replay: crate::replay::mode::ReplayState) -> Self {
        Self {
            input: InputState::new_replay(),
            pacing: params.pacing,
            ladder: SpeedLadder::from_tick_rate_ms(params.pacing.tick_rate_ms()),
            paused: false,
            single_step_pending: false,
            density: false,
            scroll_offset: 0,
            terminal_seen: false,
            replay: Some(replay),
        }
    }
}

/// What a single resolved input event tells the loop to do beyond the view-state mutation `apply` already
/// performed — the OUTCOME the pure step-fn surfaces so the loop knows whether to quit / redraw (G-7: the
/// loop owns the quit seam + the single-step signal; the input module owns the view state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepResult {
    /// Nothing actionable changed — the loop need not redraw on this event's account (an Ignored action).
    None,
    /// A VIEW-state change (tab/focus/scroll/speed/pause/density) — redraw (K-10).
    Redraw,
    /// QUIT requested (K-1) — the loop drives the lifecycle stop + breaks (T-4).
    Quit,
}

/// Apply ONE resolved crossterm key event to the loop state (the PURE step-fn — tested headless).
///
/// Resolves `key` against the current input state ([`crate::input::bindings::resolve`]), applies it
/// ([`crate::input::InputState::apply`]), and folds the resulting [`Outcome`] into the loop state:
/// - `Quit` → [`StepResult::Quit`] (the loop sets the lifecycle stop flag + breaks, T-4);
/// - `PauseResume` (K-2) → toggle [`LoopState::paused`];
/// - `SingleStep` (K-3 / H-5) → arm [`LoopState::single_step_pending`] (the snapshot consumes it);
/// - `SpeedChanged` (K-4 / K-10) → step the speed ladder LIVE + push the new `tick_rate_ms` into the
///   pacing (no run restart);
/// - `DensityToggle` (K-8) → flip the map fill mode;
/// - `PageScroll` (K-9) → move the active pane's scroll offset (clamped against `content_len`);
/// - a pure view change (tab/focus) → redraw and RESET the scroll to the new pane's top.
///
/// `live_len` is the engaged pane's current row count (the civ list / engaged list length) and
/// `content_len` the active pane's total content rows — both feed-derived, passed IN so the loop state
/// never owns feed content (G-1 / D-3). A `viewport_height` bounds the page-scroll step.
fn apply_event(
    state: &mut LoopState,
    key: crossterm::event::KeyEvent,
    live_len: usize,
    content_len: usize,
    viewport_height: usize,
) -> StepResult {
    let action = crate::input::bindings::resolve(key, &state.input);
    let prev_tab = state.input.active_tab();
    let prev_highlight = state.input.focus().highlighted();
    let outcome = state.input.apply(action, live_len, 0);

    match outcome {
        Outcome::Quit => StepResult::Quit,
        Outcome::Ignored => StepResult::None,
        Outcome::PauseResume => {
            // K-2: flip the display pause. The loop STILL polls + paints every ~33ms (T-6) — pause only
            // freezes the data-freshness snapshot, never the paint/responsiveness.
            state.paused = !state.paused;
            StepResult::Redraw
        }
        Outcome::SingleStep => {
            // K-3 / H-5: arm a single step. The next snapshot adopts exactly one fresh keyframe then
            // re-pauses; this signals the scheduler (the ONE run-reaching action, G-7) without injecting
            // any cadence into the run (H-5).
            state.single_step_pending = true;
            state.paused = true;
            StepResult::Redraw
        }
        Outcome::SpeedChanged { faster } => {
            // K-4 / K-10: step the fixed ladder LIVE (clamp at the rails) and push the rung's tick-rate
            // into the pacing — no run restart, display-only (G-7).
            let changed = if faster {
                state.ladder.faster()
            } else {
                state.ladder.slower()
            };
            if changed {
                state.pacing = state.pacing.with_tick_rate_ms(state.ladder.tick_rate_ms());
            }
            StepResult::Redraw
        }
        Outcome::DensityToggle => {
            state.density = !state.density;
            StepResult::Redraw
        }
        Outcome::PageScroll(dir) => {
            scroll_active_pane(state, dir, content_len, viewport_height);
            StepResult::Redraw
        }
        // The civ-list page / focal outcomes are owned by their panes; here we redraw on the view change.
        // (Civ paging is applied by the sidebar pane reading the input state.)
        Outcome::PageCivList(_) | Outcome::SetFocal => StepResult::Redraw,
        Outcome::Seek(seek) => {
            // K-12: a keyframe seek is REPLAY-ONLY. In replay mode it moves the cursor and forces a redraw
            // (the next `build_frame_content` re-renders the stored record AT the cursor keyframe); in live
            // mode there is no replay cursor, so it is a no-op (the seek keys are unbound in live anyway,
            // but stay total here — D-4). Pure display-only view state (D-3) — never re-runs the sim.
            if let Some(replay) = state.replay.as_mut() {
                replay.apply(seek_outcome_to_action(seek));
                StepResult::Redraw
            } else {
                StepResult::None
            }
        }
        Outcome::ViewChanged => {
            // A tab switch or a pane-focus move resets the active pane's scroll to its own top (each pane
            // scrolls from its top — D-3 per-pane scroll is preserved by the tab store, but our single
            // loop-level offset tracks the ACTIVE pane, so re-zero it on a focus/tab change).
            if state.input.active_tab() != prev_tab
                || state.input.focus().highlighted() != prev_highlight
            {
                state.scroll_offset = 0;
            }
            StepResult::Redraw
        }
    }
}

/// Map a K-12 input [`SeekOutcome`](crate::input::SeekOutcome) (the loop-owned seek consequence) to the
/// replay engine's [`SeekAction`](crate::replay::mode::SeekAction) the cursor applies (`<` / `>` step,
/// `g` / `G` jump). A pure total mapping (D-4).
fn seek_outcome_to_action(seek: crate::input::SeekOutcome) -> crate::replay::mode::SeekAction {
    use crate::input::{SeekDir, SeekOutcome};
    use crate::replay::mode::SeekAction;
    match seek {
        SeekOutcome::Step(SeekDir::Forward) => SeekAction::SeekNext,
        SeekOutcome::Step(SeekDir::Back) => SeekAction::SeekPrev,
        SeekOutcome::First => SeekAction::SeekFirst,
        SeekOutcome::Last => SeekAction::SeekLast,
    }
}

/// Move the ACTIVE pane's scroll offset one page in `dir` (K-9 / E-4), clamped into `0..=max_offset`. A
/// page is the viewport height (PgUp/PgDn); Home/End jump to the first / last page. View-state only (D-3).
fn scroll_active_pane(
    state: &mut LoopState,
    dir: PageDir,
    content_len: usize,
    viewport_height: usize,
) {
    let max_offset = content_len.saturating_sub(viewport_height);
    let page = viewport_height.max(1);
    state.scroll_offset = match dir {
        PageDir::Up => state.scroll_offset.saturating_sub(page),
        PageDir::Down => state.scroll_offset.saturating_add(page).min(max_offset),
        PageDir::Home => 0,
        PageDir::End => max_offset,
    };
}

/// The outcome of one [`drain_into`] pass: the latest keyframe line drained (if any) and whether the
/// channel has CLOSED (the kernel thread's sender was dropped — `TryRecvError::Disconnected`).
///
/// FIX 3: the prior drain treated `Disconnected` identically to `Empty`, so a SILENT kernel death (a
/// panic where the edge's `catch_unwind` failed to flush a terminal beat, or any quiet close) left the
/// loop painting a dead channel at 30fps forever — the D-4(d) partial-record floor was never reached.
/// Distinguishing the two lets the loop BREAK to the terminal/floor path on a silent close (exit 3).
#[derive(Clone, Debug, Default)]
struct DrainResult {
    /// The latest KEYFRAME line drained this pass (if any) — the snapshot step adopts it at the C-7 cadence.
    latest_keyframe: Option<String>,
    /// `true` once the channel DISCONNECTED (the kernel sender was dropped). `Empty` (no more this tick)
    /// leaves this `false` — the loop keeps polling. A `true` here with a non-terminal mirror is a silent
    /// kernel death the loop routes to the D-4(d) floor (mirror stays `Running` ⇒ exit 3).
    channel_closed: bool,
}

/// DRAIN every currently-available channel line into the mirror, NON-BLOCKING (G-6 / T-3). Reads via
/// [`std::sync::mpsc::Receiver::try_recv`] until the channel is empty OR disconnected, folding each line
/// into the `mirror` and tracking the LATEST keyframe line seen (so the snapshot step can adopt it).
///
/// `header_line` is the retained leading header (D-2) the keyframe probe re-parses the 2-line mini-record
/// against. Returns a [`DrainResult`]: the latest KEYFRAME line drained this pass, and whether the channel
/// CLOSED (FIX 3 — a silent kernel death the loop routes to the partial-record floor). The drain NEVER
/// blocks the kernel (G-6): a slow viewer just leaves lines in the channel for the next pass; an empty
/// channel returns immediately. Read-only over the run (G-1 / D-3).
fn drain_into(
    mirror: &mut MirrorState,
    rx: &std::sync::mpsc::Receiver<String>,
    header_line: &str,
) -> DrainResult {
    use std::sync::mpsc::TryRecvError;
    let mut result = DrainResult::default();
    // Drain everything available without blocking (G-6). `Empty` ends the pass (keep polling next tick);
    // `Disconnected` is the kernel sender dropping — flag it so the loop can break to the floor (FIX 3).
    loop {
        match rx.try_recv() {
            Ok(line) => {
                // Note the keyframe BEFORE ingest so the render model can re-parse the verbatim line later.
                if is_keyframe_line(&line, header_line) {
                    result.latest_keyframe = Some(line.clone());
                }
                mirror.ingest_line(&line);
            }
            Err(TryRecvError::Empty) => break, // no more this tick — keep looping next pass (T-6).
            Err(TryRecvError::Disconnected) => {
                // FIX 3: the kernel sender was dropped. We have drained every remaining buffered line
                // above (a `Disconnected` channel still yields its buffered lines first), so the mirror is
                // as complete as it will get; signal the close so the loop breaks to the terminal/floor.
                result.channel_closed = true;
                break;
            }
        }
    }
    result
}

/// `true` when `line` is a `Keyframe` event line (probed via the public feed_read 2-line mini-record over
/// `header_line`). A non-keyframe / unparseable line is `false` (D-4). Used to remember the verbatim
/// keyframe line for the render model's map/card re-parse.
fn is_keyframe_line(line: &str, header_line: &str) -> bool {
    let mini = format!("{header_line}\n{line}");
    match parse_record(&mini) {
        Ok(record) => matches!(record.events.first(), Some(EventView::Keyframe { .. })),
        Err(_e) => false,
    }
}

/// SNAPSHOT the drained state into the render model at the C-7 cadence AND the FIX 1 display-pace gate
/// (T-6 — data-freshness + DISPLAY pace; never run-determining, G-7/H-3a).
///
/// `elapsed_ms` is the WALL-CLOCK milliseconds since the LAST adopted keyframe (the loop tracks it with a
/// `std::time::Instant`; the test passes a synthetic value so the gate is exercised WITHOUT real sleeping).
/// It is the injectable-clock seam that keeps this pure step-fn testable.
///
/// Adopts `latest_keyframe` into the render model + advances the clock IFF the display is not frozen AND
/// the display pace permits it:
/// - NOT terminal (H-4 — a terminal beat stops the clock; the last good frame holds);
/// - a STRICTLY NEWER keyframe is available (a re-drained same keyframe is a no-op);
/// - NOT paused (K-2), and either the keyframe is on the C-7 [`DisplayPacing::is_snapshot_tick`] boundary
///   (data freshness) AND at least `tick_rate_ms` of wall-clock has ELAPSED since the last adoption
///   (FIX 1 — the DISPLAY-pace gate: Left/Right genuinely change how fast the DISPLAYED world advances,
///   live, without restarting the run — K-4/K-10; `tick_rate_ms == 0` is "max speed" — no gate);
/// - OR a single-step is pending (K-3 / H-5 — bypasses BOTH the pause and the pace gate, adopting exactly
///   one committed step then re-pausing).
///
/// FIX 1 — this paces the DISPLAY ADOPTION only (G-7); the ~30fps PAINT loop stays INDEPENDENT (T-6: it
/// keeps polling input + redrawing the clock every ~33ms even while the displayed world is paced slow or
/// paused), and the kernel's record is BYTE-IDENTICAL at any pace (H-3a — wall-clock pace is not
/// run-determining).
///
/// FIX 4 — single-step semantics (H-5 = "advance one COMMITTED step"). The mirror collapses its retained
/// snapshot to the LATEST keyframe only (a bounded D-3 window — it does not retain every intermediate
/// keyframe), so the smallest-tick-strictly-greater-than-`adopted_tick` keyframe is not reconstructable
/// from the mirror when several were drained while paused. The CHOSEN, documented semantics: a single step
/// adopts the NEXT keyframe that arrives STRICTLY AFTER `adopted_tick` — but it does NOT jump multiple
/// committed steps within one drained batch: if the drained batch already raced past several keyframes,
/// the step adopts the latest the mirror retained (the smallest representable step the bounded window can
/// surface). The step stays ARMED across passes until SOME strictly-newer keyframe is available (if none
/// is drained yet, this returns `false` and `single_step_pending` stays set for the next pass).
///
/// Returns `true` when the render model actually advanced (so the loop forces the K-3 immediate re-render).
fn snapshot_step(
    model: &mut RenderModel,
    state: &mut LoopState,
    mirror: &MirrorState,
    latest_keyframe: Option<String>,
    elapsed_ms: u64,
) -> bool {
    // Once the run is terminal the clock STOPS (H-4): keep the last good frame, never advance past it.
    if !clock_running(mirror.terminal()) {
        return false;
    }
    let Some(kf_line) = latest_keyframe else {
        return false; // no fresh keyframe this pass — nothing to adopt (a pending single-step stays armed).
    };
    let tick = mirror.keyframe_macro_tick();
    // Only adopt a STRICTLY NEWER keyframe (a re-drained same keyframe is a no-op). FIX 4: this is also the
    // "next committed step" gate — a single-step never re-adopts the already-shown keyframe.
    if model.keyframe_line.is_some() && tick <= model.adopted_tick {
        return false;
    }

    let single_step = state.single_step_pending;
    // FIX 1: the DISPLAY-pace gate. Adopt on the C-7 data-freshness boundary AND only once the required
    // wall-clock has elapsed since the last adoption — so the pace genuinely throttles the DISPLAYED world,
    // live, without ever restarting the run (G-7/H-3a — the record is byte-identical at any pace).
    //
    // The required wall-ms is the fixed `tick_rate_ms` cadence (the K-4 speed ladder; `--tick-rate-ms`/
    // `--tps`); `tick_rate_ms == 0` (max speed) ⇒ adopt every available keyframe (no gate).
    let pace_ok = {
        let pace_ms = state.pacing.tick_rate_ms();
        pace_ms == 0 || elapsed_ms >= pace_ms
    };
    let on_cadence = !state.paused && state.pacing.is_snapshot_tick(tick) && pace_ok;
    // K-3 / H-5: a single step BYPASSES both the pause and the pace gate (it is the one explicit advance).
    if !(on_cadence || single_step) {
        return false;
    }

    model.keyframe_line = Some(kf_line);
    model.adopted_tick = tick;
    // C-17 / D-4(b): advance the clock from the mirror's committed keyframe (verbatim epoch; the backward/
    // duplicate clamp lives in the clock).
    model.clock.sync_from_mirror(mirror);

    if single_step {
        // K-3 / H-5: a single step adopts exactly ONE committed step then re-pauses, forcing the immediate
        // re-render (the `true` return). The step is consumed only now that a strictly-newer keyframe was
        // actually adopted (it stayed armed across passes until one was available — FIX 4).
        state.single_step_pending = false;
        state.paused = true;
    }
    true
}

/// Sync the bottom event-log visibility to the active tab (the §11 reclaim), recomposing the screen only
/// when it actually flips. On the WORLD tab, when the narration column is present (a wide terminal fits
/// the three-column layout), the redundant bottom event log is DROPPED — the narration column already
/// carries the same significant beats — and the height-filling middle band reclaims its rows. Every other
/// tab, and the World tab on a terminal too narrow for the narration column, keeps the log.
///
/// The narration-column presence is purely WIDTH-driven (it does not depend on the log rows), so toggling
/// the log can never change it — the sync is stable (no oscillation) and idempotent once settled (D-3).
fn sync_log_visibility<B: Backend>(screen: &mut Screen<B>, state: &LoopState) {
    let world = state.input.active_tab() == Tab::World;
    let narration_present = screen.regions().narration.area() > 0;
    let show_log = !(world && narration_present);
    if screen.flags().show_event_log != show_log {
        let mut flags = screen.flags();
        flags.show_event_log = show_log;
        screen.set_flags(flags); // recompose at the current size (G-7 display-only)
    }
}

/// Build the ACTIVE TAB's [`FrameContent`] from the render model + mirror over the live `regions` (G-1 /
/// D-3). World → map + sidebar + log + planet-card; Civilizations → sidebar + civ-detail (+ shared log);
/// Planet → cards; the data tabs 4-7 render a placeholder content region (a LATER task fills them — V-1).
/// The tab-bar/clock, status, and legend rows are set for every tab. Pure / deterministic (D-3).
fn build_frame_content(
    model: &RenderModel,
    state: &LoopState,
    mirror: &MirrorState,
    regions: &Regions,
    params: &RunParams,
) -> FrameContent {
    let mut content = FrameContent::new();
    let tab = state.input.active_tab();

    // Tab bar + clock row (L-4 / C-17): the tab labels + the committed clock (year + epoch, verbatim).
    content.tab_bar = vec![tab_bar_row(
        tab,
        &model.clock,
        usize::from(regions.tab_bar.width),
    )];

    // The active tab's content. The shared rows (log / legend / status) are set after, for every tab.
    match tab {
        Tab::World => {
            build_world_tab(&mut content, model, mirror, regions, params);
        }
        Tab::Civilizations => {
            build_civ_tab(&mut content, mirror, regions);
        }
        Tab::Planet => {
            // D-4(e): no renderable window (no keyframe yet, or the impossible read failure) ⇒ the card
            // pane is left blank (its placeholder), never a panic.
            content.planet_card = model
                .window()
                .map(|w| render_planet_card(&w, params.temp_unit))
                .unwrap_or_default();
        }
        // Tabs 4-7 (Science / Technology / Culture / Life — §15 V-2..V-5): the data tab repurposes the
        // middle band as a left LIST pane (map region) + a right DETAIL pane (sidebar region), V-1.
        Tab::Science | Tab::Technology | Tab::Culture | Tab::Life => {
            build_data_tab(&mut content, tab, mirror, regions, state);
        }
    }

    // The scrolling log + legend ride every tab's L-7 allocation (L-1/L-3). The log reads the mirror; the
    // legend is the sidebar's glyph key.
    let log_rows = usize::from(regions.log.height);
    let log_width = usize::from(regions.log.width);
    content.log = log_lines(mirror, log_rows, log_width);
    content.legend = SidebarModel::legend_lines(usize::from(regions.legend.width));

    // The K-9 scroll-position indicator for the active scrollable pane (row r/N form in the status row;
    // the right-edge track is drawn by the pane that owns the region once styling lands). View-state only
    // (D-3) — computed from the loop's scroll offset + the active pane's content length.
    let viewport_height = usize::from(regions.map.height).max(1);
    let content_len = active_content_len(state, mirror);
    let scrollbar = Scrollbar::new(state.scroll_offset, viewport_height, content_len);

    // Status / key-hint row (L-7 / K-11) — mode-aware + the terminal banner (H-4) when terminal.
    content.status = vec![status_row(state, mirror, &model.clock, &scrollbar)];

    content
}

/// The World tab: the §4 map (over the render-model record) + the per-civ sidebar (S-1..S-5) + the planet
/// card (P-1). The log/legend are added by the caller (shared rows).
fn build_world_tab(
    content: &mut FrameContent,
    model: &RenderModel,
    mirror: &MirrorState,
    regions: &Regions,
    params: &RunParams,
) {
    // D-4(e): no renderable window yet ⇒ the card pane stays blank (its placeholder), never a panic.
    content.planet_card = model
        .window()
        .map(|w| render_planet_card(&w, params.temp_unit))
        .unwrap_or_default();
    content.map = match model.record() {
        Some(rec) => render_map_pane(&rec, regions.map),
        None => Vec::new(), // D-4(e): no keyframe yet — the compositor leaves the region blank.
    };
    content.sidebar = sidebar_content(mirror, regions);
    // The LIVE NARRATION chronicle (§11 N-1): a full-height year-prefixed prose stream of the run's
    // significant beats in the right column, alongside the live map. Present only on a WIDE terminal that
    // fits the three-column layout (`regions.narration` zero-area otherwise — `narration_lines` then
    // yields no lines). Always on for the World tab.
    content.narration = crate::panes::narration::narration_lines(
        mirror,
        usize::from(regions.narration.height),
        usize::from(regions.narration.width),
    );
}

/// The Civilizations tab: the per-civ sidebar list (S-1..S-5) + the selected civ's detail (S-6). Reuses
/// the World sidebar list as the left pane and the civ-detail as the right (here folded into the sidebar
/// region; the dedicated detail pane lands with the data-tab task).
fn build_civ_tab(content: &mut FrameContent, mirror: &MirrorState, regions: &Regions) {
    content.sidebar = sidebar_content(mirror, regions);
}

/// The per-civ SIDEBAR lines (S-1..S-5) from the mirror's latest snapshot over the sidebar region width.
/// With no snapshot / no civs this is the sidebar's own placeholder (S-5). The pop-history is empty on the
/// live snapshot path (a neutral trend — byte-stable, D-3), mirroring the non-interactive path.
fn sidebar_content(mirror: &MirrorState, regions: &Regions) -> Vec<String> {
    let panel_width = usize::from(regions.sidebar.width);
    if panel_width == 0 {
        return Vec::new();
    }
    let sidebar = SidebarModel::new();
    let empty_history: Vec<Vec<f64>> = Vec::new();
    match mirror.latest_snapshot() {
        Some(snap) => sidebar.sidebar_lines(
            &snap.civs,
            &empty_history,
            &snap.standing_relations,
            panel_width,
        ),
        None => sidebar.sidebar_lines(&[], &empty_history, &[], panel_width),
    }
}

/// The number of civs in the mirror's latest snapshot — the `live_len` the input apply bounds the engaged
/// selection against (G-1 / D-3: feed-derived, passed into `apply`). `0` before any snapshot.
fn civ_count(mirror: &MirrorState) -> usize {
    mirror.latest_snapshot().map_or(0, |s| s.civs.len())
}

/// Build a DATA tab (4-7, §15 V-2..V-5) into the middle band: the left LIST pane → the map region, the
/// right DETAIL pane → the sidebar region (V-1). Each tab is a pure deterministic summary over the
/// mirror's latest committed [`RenderStateView`]; `selection` is the loop's display-only scroll/selection
/// (D-3). With no snapshot yet, the tab's own V-6 placeholder renders (the renderers handle empty state).
fn build_data_tab(
    content: &mut FrameContent,
    tab: Tab,
    mirror: &MirrorState,
    regions: &Regions,
    state: &LoopState,
) {
    let list_w = usize::from(regions.map.width).max(1);
    let selection = state.scroll_offset;
    let Some(snap) = mirror.latest_snapshot() else {
        // No keyframe yet → the tab's empty placeholder in the list pane (never blank, M-9/V-6 spirit).
        content.map = vec![format!("{} — no data yet", tab_label(tab))];
        return;
    };
    let (list, detail) = match tab {
        Tab::Science => crate::tabs::science::render_science_tab(snap, selection, list_w),
        Tab::Technology => crate::tabs::technology::render_technology_tab(snap, selection),
        Tab::Culture => {
            // Drive BOTH V-4 cursors from the single selection: the culture row, and the diplomacy matrix
            // pair as (civ 0, the selected col) so the selected-pair DETAIL (stance + S-3 war mark) is
            // REACHABLE through the loop (a default pair of (0,0) is a self-pairing that only ever prompts).
            let n_civ = snap.civs.len();
            let col = if n_civ >= 2 {
                1 + (selection % (n_civ - 1)) // 1..=n_civ-1 — never the self-diagonal (0,0).
            } else {
                0
            };
            let sel = crate::tabs::culture::CultureSelection {
                culture_row: selection,
                pair: (0, col),
            };
            crate::tabs::culture::render_culture_tab(snap, sel, list_w)
        }
        Tab::Life => crate::tabs::life::render_life_tab(snap, selection),
        // The non-data tabs never reach here (the caller matches them separately).
        Tab::World | Tab::Civilizations | Tab::Planet => (Vec::new(), Vec::new()),
    };
    // Lay the (list, detail) into the middle band per the V-6(c) compaction: list|detail at full width,
    // detail DROPPED below the compact threshold (list-only). The split feeds the focus reclamp (S-6(c)).
    let placement = crate::tabs::common::layout_data_tab(&list, &detail, regions);
    content.map = placement.map_lines;
    content.sidebar = placement.detail_lines;
}

/// The tab-bar + clock ROW (L-4 / C-17): the seven tab labels with the ACTIVE one marked, then the clock.
fn tab_bar_row(active: Tab, clock: &Clock, width: usize) -> String {
    // C-17: the committed clock (year + epoch class, verbatim) trails the tab bar. Budget the bar to the
    // width left after the clock, then let `render_tab_bar` DEGRADE (full names -> abbreviations ->
    // "N/7 Name") to fit (V-6(b); K-7 number access is unaffected — the bar is display-only, G-7).
    let clock_row = clock.row();
    let sep = "  ";
    // FIX (nit): the bar budgets in DISPLAY COLUMNS, so measure the clock in display width (parity with the
    // truncation the compositor applies), not the raw `char` count — a wide grapheme would otherwise
    // under-reserve. The `sep` is ASCII so its char count equals its column width.
    let reserve = crate::width::str_width(&clock_row) + crate::width::str_width(sep);
    let bar_width = width.saturating_sub(reserve).max(1);
    let mut row = crate::tabs::tab_bar::render_tab_bar(active, bar_width);
    row.push_str(sep);
    row.push_str(&clock_row);
    row
}

/// The short bar label for a tab (L-4 bar order).
fn tab_label(tab: Tab) -> &'static str {
    match tab {
        Tab::World => "1 World",
        Tab::Civilizations => "2 Civ",
        Tab::Planet => "3 Planet",
        Tab::Science => "4 Sci",
        Tab::Technology => "5 Tech",
        Tab::Culture => "6 Culture",
        Tab::Life => "7 Life",
    }
}

/// The STATUS / key-hint ROW (L-7 / K-11): the mode-aware hint (NAV vs ENGAGED), the live speed + pause
/// state, and the persistent terminal banner (H-4) once the run is terminal (the banner takes priority so
/// the user always learns WHY the run ended).
fn status_row(
    state: &LoopState,
    mirror: &MirrorState,
    clock: &Clock,
    scrollbar: &Scrollbar,
) -> String {
    // H-4: once terminal, pin the persistent banner (abort cause / partial-record floor) — it replaces the
    // key hint so the fault is always visible while the last frame stays painted.
    if let Some(banner) = terminal_banner(mirror.terminal(), clock.year()) {
        return banner;
    }
    // The D-4(b) clamp note, if the clock just clamped a non-monotonic timestamp.
    let clamp = clock.note().map_or(String::new(), |n| format!("  ({n})"));
    let hint = if state.input.focus().is_engaged() {
        "Up/Down scroll . Esc back"
    } else {
        "Up/Down pick . Enter engage"
    };
    let pace = if state.paused {
        "PAUSED".to_string()
    } else {
        format!("{}ms", state.ladder.tick_rate_ms())
    };
    // K-9: the scroll-position marker (row r/N) for the active scrollable pane, only when scrolling is
    // possible (the indicator is omitted when the content fits).
    let scroll = if scrollbar.is_scrollable() {
        format!(" . {}", scrollbar.marker())
    } else {
        String::new()
    };
    // K-8: the current map fill mode (density vs digit) — surfaced so the toggle is observable in the hint.
    let fill = if state.density { "density" } else { "digit" };
    format!("{hint} . Space pause . Left/Right speed [{pace}] . d {fill} . q quit{scroll}{clamp}")
}

/// LAUNCH the interactive dashboard loop (the real `launch()` body the orchestrator wires).
///
/// Owns the run lifecycle: spawns the kernel via [`spawn_kernel`] (seed/cells/cap/profile + the external
/// stop flag), runs the SOLE ~30fps paint/event loop ([`run_loop`]) over the supplied [`Screen`], and
/// returns the [`crate::lifecycle::exit_code`] for the feed's terminal disposition (H-4). The caller
/// (`launch`) holds the [`crate::TerminalGuard`] for the whole session and builds the [`Screen`] over the
/// guard's writer (lib.rs); `run_app` takes the screen + the run params, NOT the guard, so the guard's
/// RAII drop restores the terminal on every exit path (F-2).
///
/// Generic over the `ratatui` backend `B` so a test drives it headless over `TestBackend` and production
/// uses the crossterm [`Backend`](crate::Backend) — the same code path either way.
///
/// `start_size` is the startup terminal `(width, height)` the screen was built for; the loop seeds the
/// resize debounce from it and recomposes on a settled resize (L-5). `--out` is NOT written here (the
/// watch-only live path); a record-writing run is the seam's `out` parameter on a future caller.
///
/// # Errors
///
/// Returns an [`io::Error`] only if the render flush to the terminal fails (the tty went away). A KERNEL
/// FAULT is NOT an error — it is the `RunAborted` banner path (H-4); the loop exits cleanly and the caller
/// keys the process exit code on the returned code (the feed disposition folded with the bounded-join
/// outcome via [`crate::lifecycle::exit_code_with_join`] — FIX 2 / T-4(4)).
pub fn run_app<B: Backend>(
    screen: &mut Screen<B>,
    params: RunParams,
    start_size: (u16, u16),
) -> io::Result<i32> {
    // Spawn the kernel on its own FP-owning thread (H-1). Watch-only (no `--out` writer) on this path — a
    // record-writing run hands the seam an `out` writer from a future caller. `Vec<u8>` names a concrete
    // `Write + Send + 'static` for the `None` so the generic resolves.
    let handle: KernelHandle =
        spawn_kernel::<Vec<u8>>(params.seed, params.cells, params.cap, params.profile, None);
    let lifecycle = Lifecycle::new(handle.stop_flag());

    // The loop returns the feed's TERMINAL DISPOSITION (H-4) — not yet folded with the join, so the
    // bounded join below can layer the T-4(4) wedged-thread axis over it via `exit_code_with_join`.
    let terminal = run_loop(screen, &params, &handle, &lifecycle, start_size)?;

    // T-4: request the clean stop, then JOIN the kernel thread BOUNDED so it is not leaked (the channel
    // drop already unblocks a kernel waiting on the lossy display path — T-3). FIX 2: an UNBOUNDED join
    // HANGS the process forever on a WEDGED kernel (stuck mid-macro-step, never re-reading the stop flag)
    // with the terminal already restored — never block indefinitely (D-4).
    handle.request_stop();
    let join_clean = bounded_join(handle);
    if !join_clean {
        // The thread did not exit within the grace window — log AFTER the guard restores (the caller holds
        // the `TerminalGuard`; this reaches the restored stderr). Ignore the (rare) write error to stay
        // total (D-4).
        let mut err = io::stderr().lock();
        let _ = writeln!(err, "sim thread did not exit cleanly");
    }
    // T-4(4): fold the join disposition into the exit code — a clean join keeps the feed's disposition
    // code (0/2/3), a timed-out / panicked / write-failed join ⇒ EXIT_JOIN_TIMEOUT (4) even when the feed
    // itself ended cleanly.
    Ok(exit_code_with_join(&terminal, join_clean))
}

/// The grace window the bounded join waits for the kernel thread to exit before treating it as WEDGED
/// (FIX 2 / T-4(4)). A few seconds: long enough for the kernel to finish an in-flight macro-step and read
/// the stop flag at the next boundary, short enough that a genuinely wedged thread does not hang the
/// already-restored process. On timeout the thread is DETACHED (the process is exiting; the OS reclaims
/// it) — never a hang (D-4).
const JOIN_GRACE: Duration = Duration::from_secs(3);

/// JOIN the kernel thread BOUNDED (FIX 2): move the blocking [`KernelHandle::join`] onto a small helper
/// thread that signals its disposition over an `mpsc` channel, and `recv_timeout(JOIN_GRACE)` on it.
/// Returns `true` only if the kernel thread exited cleanly ([`KernelExit::Clean`]) within the grace
/// window; `false` if it timed out (WEDGED), panicked, or write-failed.
///
/// Never blocks the process indefinitely (D-4): on timeout the helper (and thus the kernel
/// [`std::thread::JoinHandle`] it owns) is DETACHED — the process is exiting and the OS reclaims it. A
/// detached helper whose later `send` finds the receiver dropped simply errors and is ignored.
fn bounded_join(handle: KernelHandle) -> bool {
    let (tx, rx) = std::sync::mpsc::channel::<bool>();
    // The helper owns the blocking join + the kernel JoinHandle; it signals clean-vs-not over the channel.
    std::thread::spawn(move || {
        let clean = matches!(handle.join(), KernelExit::Clean);
        let _ = tx.send(clean);
    });
    // Wait up to the grace window. A timeout (or a disconnected helper) is a non-clean join — we DETACH
    // (never `join`) the helper and return; the OS reclaims the wedged kernel thread on process exit.
    matches!(rx.recv_timeout(JOIN_GRACE), Ok(true))
}

/// The verbatim NDJSON of a stored record opened for REPLAY (C-15 / K-12): the leading header line plus
/// the keyframe lines IN FEED ORDER. The replay loop rebuilds a [`MirrorState`] + [`RenderModel`] AT the
/// cursor keyframe from `header_line + keyframe_lines[cursor]`, so the existing panes re-render the stored
/// snapshot with no kernel re-run (the re-render is byte-stable at a fixed canvas — D-3 / K-12).
struct ReplayRecord {
    /// The leading header line (D-2) — the identity axes the panes read, and the base the keyframe
    /// mini-record re-parses against.
    header_line: String,
    /// The verbatim keyframe NDJSON lines IN FEED ORDER (the K-12 re-render anchors). Indexed by the
    /// replay cursor `k`.
    keyframe_lines: Vec<String>,
}

impl ReplayRecord {
    /// Split a stored record's NDJSON into the header line + the keyframe lines in feed order. The first
    /// non-blank line is the header (D-2); the keyframe lines are those the public 2-line mini-record probe
    /// classifies as a `Keyframe` (the SAME feed-order index the [`crate::replay::mode::ReplayState`]
    /// cursor walks). Returns `None` when there is no parseable header (the caller degrades — D-4).
    fn from_ndjson(ndjson: &str) -> Option<Self> {
        let mut lines = ndjson.lines().filter(|l| !l.trim().is_empty());
        let header_line = lines.next()?.to_string();
        // Validate the header parses (a schema mismatch / malformed header ⇒ no replay — D-4(f)).
        if MirrorState::new(&header_line).is_err() {
            return None;
        }
        let keyframe_lines = lines
            .filter(|l| is_keyframe_line(l, &header_line))
            .map(ToString::to_string)
            .collect();
        Some(Self {
            header_line,
            keyframe_lines,
        })
    }

    /// Build a fresh [`MirrorState`] + [`RenderModel`] snapped to the keyframe at `cursor` (K-12). A fresh
    /// mirror is seeded from the header and the cursor keyframe line is ingested + adopted, so the panes
    /// (which read the mirror's latest snapshot + the model's record/window) draw the world AS OF that
    /// keyframe. Rebuilding fresh each seek keeps the re-render byte-stable (D-3): the same cursor yields
    /// the same `(mirror, model)`. `None` when the header / keyframe line cannot be parsed (D-4(e)).
    fn render_at(&self, cursor: usize) -> Option<(MirrorState, RenderModel)> {
        let mut mirror = MirrorState::new(&self.header_line).ok()?;
        let mut model = RenderModel::new(self.header_line.clone());
        if let Some(kf_line) = self.keyframe_lines.get(cursor) {
            mirror.ingest_line(kf_line);
            // Adopt the cursor keyframe into the render model (the map/card re-parse the verbatim line) and
            // advance the clock to its committed epoch (C-17) — the scrub-frame state AS OF keyframe k.
            model.keyframe_line = Some(kf_line.clone());
            model.adopted_tick = mirror.keyframe_macro_tick();
            model.clock.sync_from_mirror(&mirror);
        }
        Some((mirror, model))
    }
}

/// ENTER the REPLAY dashboard from a stored record's NDJSON (K-12 / C-15) — the entry `launch_replay`
/// points at. Splits the record into its header + keyframe lines ([`ReplayRecord`]) and opens the K-12
/// scrub cursor ([`crate::replay::mode::ReplayState`]) over it, then runs the replay loop.
///
/// Replay re-renders a STORED record; it NEVER spawns a kernel (C-15 / K-12). A record with no parseable
/// header degrades to a stderr diagnostic + a non-zero exit code (never a panic — D-4); a keyframe-less
/// record opens and renders the awaiting-keyframe placeholder (D-4(e)).
///
/// # Errors
///
/// Returns an [`io::Error`] only if the render flush to the terminal fails (the tty went away).
pub fn run_replay_entry<B: Backend>(
    screen: &mut Screen<B>,
    params: RunParams,
    ndjson: &str,
    start_size: (u16, u16),
) -> io::Result<i32> {
    // Split the verbatim record into header + feed-order keyframe lines, and open the K-12 scrub cursor
    // over the parsed record. A malformed record (no header / schema mismatch) is a returned non-zero code
    // + a stderr diagnostic (the guard restores the terminal first) — never a panic (D-4).
    let (Some(record), Ok(replay)) = (
        ReplayRecord::from_ndjson(ndjson),
        crate::replay::mode::ReplayState::from_record(ndjson),
    ) else {
        let mut err = io::stderr().lock();
        let _ = writeln!(
            err,
            "ages-tui: cannot open record for replay (no parseable header)"
        );
        return Ok(crate::lifecycle::EXIT_PARTIAL_RECORD);
    };
    run_replay(screen, params, &record, replay, start_size)
}

/// LAUNCH the REPLAY loop over a prepared record + cursor (K-12 / C-15) — the replay sibling of
/// [`run_loop`], driven by [`run_replay_entry`].
///
/// Replay re-renders a STORED record; it NEVER spawns a kernel and NEVER re-runs the sim from the user's
/// view (C-15 / K-12). The loop drives the K-12 keyframe cursor (the seek keys are bound via
/// [`InputState::new_replay`]) and re-renders the panes AT the cursor keyframe (byte-stable at a fixed
/// canvas — D-3). Returns `0` on a clean exit (there is no kernel disposition to fold — the record is
/// already complete on disk).
///
/// # Errors
///
/// Returns an [`io::Error`] only if the render flush to the terminal fails (the tty went away).
fn run_replay<B: Backend>(
    screen: &mut Screen<B>,
    params: RunParams,
    record: &ReplayRecord,
    replay: crate::replay::mode::ReplayState,
    start_size: (u16, u16),
) -> io::Result<i32> {
    let mut loop_state = LoopState::new_replay(&params, replay);
    let mut debounce = ResizeDebounce::new(start_size.0, start_size.1);
    let mut redraw = true; // paint the opening frame (the first keyframe) at once.

    loop {
        // POLL crossterm for up to ~33ms (T-5) — the SOLE paint cadence. No kernel drain in replay (the
        // record is on disk; there is no channel — C-15). A poll/read error ends the loop cleanly (D-4).
        let poll = poll_events_replay(&mut loop_state, &mut debounce);
        if poll.poll_failed {
            return Ok(0);
        }
        redraw |= poll.redraw;
        let quit = poll.quit;

        // RECOMPOSE on a settled resize (L-5) — coalesced, so a drag burst recomposes once.
        if debounce.is_dirty() {
            let (w, h) = debounce.take();
            screen.resize_to(w, h);
            redraw = true;
        }

        if redraw {
            redraw = false;
            // Re-render the panes AT the cursor keyframe (K-12): rebuild the mirror+model snapped to the
            // cursor, then drive the existing pane builder. The clock/tab-bar/log read the cursor keyframe
            // too (the rebuilt model/mirror). A keyframe-less record renders the awaiting-keyframe state.
            let cursor = loop_state
                .replay
                .as_ref()
                .map_or(0, crate::replay::mode::ReplayState::cursor);
            if let Some((mirror, model)) = record.render_at(cursor) {
                sync_log_visibility(screen, &loop_state);
                let content =
                    build_frame_content(&model, &loop_state, &mirror, screen.regions(), &params);
                screen.render_auto_banner(&content)?;
            }
        }

        if quit {
            return Ok(0);
        }
    }
}

/// POLL crossterm for up to ~33ms (T-5) in REPLAY mode and drain every event available this tick — the
/// replay sibling of [`poll_events`]. No mirror / kernel is consulted (replay has neither): a key resolves
/// through [`apply_event`] with zero live/content lengths (the seek keys do not read them), a resize
/// coalesces (L-5), a poll/read error sets [`PollResult::poll_failed`].
fn poll_events_replay(state: &mut LoopState, debounce: &mut ResizeDebounce) -> PollResult {
    let mut out = PollResult::default();
    match crossterm::event::poll(POLL_TIMEOUT) {
        Ok(true) => {}
        Ok(false) => return out, // no event this tick — still paint the live clock/cursor (T-6).
        Err(_e) => {
            out.poll_failed = true;
            return out;
        }
    }
    while let Ok(true) = crossterm::event::poll(Duration::ZERO) {
        let Ok(event) = crossterm::event::read() else {
            out.poll_failed = true;
            return out;
        };
        match event {
            crossterm::event::Event::Resize(cols, rows) => {
                debounce.record(cols, rows);
                out.redraw = true;
            }
            crossterm::event::Event::Key(key) => {
                // The seek keys (K-12) and tab/quit do not need live/content lengths (those bound the civ
                // select, which replay does not drive via this path) — pass `0` (the moves then no-op).
                match apply_event(state, key, 0, 0, 1) {
                    StepResult::Quit => {
                        out.quit = true;
                        out.redraw = true;
                    }
                    StepResult::Redraw => out.redraw = true,
                    StepResult::None => {}
                }
            }
            _ => {}
        }
    }
    out
}

/// The SOLE ~30fps paint/event loop (T-5 / T-6) — split out from [`run_app`] so it borrows the seam
/// handle + lifecycle without owning the kernel teardown (that is `run_app`'s job).
///
/// Returns the feed's TERMINAL DISPOSITION ([`MirrorTerminal`], H-4) — NOT the exit code: `run_app` folds
/// it with the bounded-join outcome via [`exit_code_with_join`] (FIX 2 / T-4(4)), so the wedged-thread
/// axis can override even a clean feed disposition. A truncated stream / poll failure / silent channel
/// close reports [`MirrorTerminal::Running`] (the D-4(d) partial-record floor).
fn run_loop<B: Backend>(
    screen: &mut Screen<B>,
    params: &RunParams,
    handle: &KernelHandle,
    lifecycle: &Lifecycle,
    start_size: (u16, u16),
) -> io::Result<MirrorTerminal> {
    // Drain the FIRST line — the header (D-2) — to seed the mirror + render model. The kernel writes the
    // header before any event; block briefly for it via the poll cadence so the mirror is constructable.
    let Some((mut mirror, mut model)) = await_header(handle) else {
        // No header ever arrived (the kernel faulted before the header, or the channel closed): there is
        // nothing to render. Return the partial-record floor (D-4(d)) — never a panic.
        return Ok(MirrorTerminal::Running);
    };

    let mut loop_state = LoopState::new(params);
    let mut debounce = ResizeDebounce::new(start_size.0, start_size.1);
    // FIX 1: the instant of the LAST adopted keyframe — the display-pace gate measures wall-clock elapsed
    // against it (the kernel seam is untouched; this is a pure DISPLAY clock, H-3a). Seeded `None` so the
    // FIRST keyframe adopts immediately (no startup delay); set on each adoption.
    let mut last_adopt: Option<Instant> = None;

    loop {
        // 1. POLL crossterm for up to ~33ms (T-5) — the SOLE paint cadence. The poll drains every event
        //    available this tick into the loop state; a poll/read error (the tty went away) ends the loop
        //    cleanly (D-4) by reporting `poll_failed`.
        let poll = poll_events(
            &mut loop_state,
            &mut debounce,
            &mirror,
            screen.regions().map.height,
        );
        if poll.poll_failed {
            return Ok(mirror.terminal().clone());
        }
        let mut redraw = poll.redraw;
        let quit = poll.quit;

        // 2. DRAIN the kernel channel into the mirror (G-6 — non-blocking; never blocks the kernel). This
        //    happens EVERY tick so the mirror is always current even while paused (T-6).
        let drained = drain_into(&mut mirror, handle.receiver(), &model.header_line);

        // 3. SNAPSHOT into the render model at the C-7 cadence + the FIX 1 display-pace gate (T-6). The
        //    paint below happens every ~33ms regardless of whether this adopted a fresh snapshot. The
        //    elapsed-since-last-adoption (a `std::time::Instant`) is the wall-clock the pace gate reads;
        //    `None` (no adoption yet) reads as "long enough elapsed" so the first keyframe adopts at once.
        let elapsed_ms = last_adopt.map_or(u64::MAX, |t| {
            u64::try_from(t.elapsed().as_millis()).unwrap_or(u64::MAX)
        });
        if snapshot_step(
            &mut model,
            &mut loop_state,
            &mirror,
            drained.latest_keyframe,
            elapsed_ms,
        ) {
            // K-3/K-10: a fresh committed tick forces an immediate re-render; reset the pace clock so the
            // NEXT adoption is gated from this instant (FIX 1 — the display pace is measured adoption-to-
            // adoption).
            last_adopt = Some(Instant::now());
            redraw = true;
        }

        // FIX 3: a SILENT channel close (the kernel sender dropped with no terminal beat folded) — break to
        //    the terminal/floor path so a quiet kernel death reaches the D-4(d) partial-record floor
        //    (mirror stays `Running` ⇒ exit 3, the lifecycle banner pins, the clock stops). A channel that
        //    closed AFTER a clean `RunEnd` / `RunAborted` beat is already terminal — handled below as usual.
        if drained.channel_closed && !mirror.is_terminal() {
            // Pin the floor frame once (the partial-record banner), then exit on the disposition (Running
            // ⇒ EXIT_PARTIAL_RECORD). The compositor keeps the last good frame painted under the banner.
            sync_log_visibility(screen, &loop_state);
            let content =
                build_frame_content(&model, &loop_state, &mirror, screen.regions(), params);
            screen.render_auto_banner(&content)?;
            return Ok(mirror.terminal().clone());
        }

        // Re-clamp the active-tab focus selection against the live civ count (S-6(c)) so a collapsed civ
        // never leaves a stale selection (view-state only — D-3).
        loop_state.input.clamp_active_selection(civ_count(&mirror));

        // 4. RECOMPOSE on a settled resize (L-5) — coalesced, so a drag burst recomposes once.
        if debounce.is_dirty() {
            let (w, h) = debounce.take();
            screen.resize_to(w, h);
            redraw = true;
        }

        // 5. A terminal beat: pin the banner + stop the clock (H-4). Compose the post-terminal frame once,
        //    then the loop can exit (the last good frame stays painted by the compositor's diff — D-3).
        let is_terminal = mirror.is_terminal();
        if is_terminal && !loop_state.terminal_seen {
            loop_state.terminal_seen = true;
            redraw = true;
        }

        // 6. RENDER the active tab's frame (every ~33ms when anything changed, or on the first tick). The
        //    compositor diff-paints, so an unchanged frame flushes zero cells (G-4) — painting every tick
        //    is cheap and keeps the clock/cursor live (T-6). A flush error (tty gone) ends the loop.
        if redraw || !loop_state.terminal_seen {
            sync_log_visibility(screen, &loop_state);
            let content =
                build_frame_content(&model, &loop_state, &mirror, screen.regions(), params);
            screen.render_auto_banner(&content)?;
        }

        // EXIT: a user quit drives the T-4 stop (the loop then keeps draining until the kernel emits its
        // `RunEnd` terminal beat, so the exit code reflects the clean end — T-4). A terminal beat (after
        // its frame is painted) ends the loop with the disposition's exit code (H-4).
        if quit {
            lifecycle.request_quit();
        }
        if is_terminal {
            return Ok(mirror.terminal().clone());
        }
    }
}

/// The outcome of one poll tick: whether to redraw, whether a quit was requested, and whether the
/// crossterm poll/read failed (the tty went away — the loop exits cleanly on the current disposition).
#[derive(Clone, Copy, Debug, Default)]
struct PollResult {
    /// A view/state change this tick warrants a redraw (K-10).
    redraw: bool,
    /// A quit key (K-1) fired this tick — the loop drives the T-4 stop.
    quit: bool,
    /// The crossterm poll or read errored (the tty went away) — the loop exits cleanly (D-4).
    poll_failed: bool,
}

/// POLL crossterm for up to ~33ms (T-5) and drain every event available this tick into `state` /
/// `debounce` — the SOLE paint cadence's input step (split out of [`run_loop`] for clarity + headless
/// testability of the surrounding loop). A poll/read error sets [`PollResult::poll_failed`]; a resize
/// coalesces into `debounce` (L-5); a key resolves through [`apply_event`]. Mouse / paste / focus events
/// are unbound (K-11) and ignored. `map_height` is the active pane viewport height (the page step).
fn poll_events(
    state: &mut LoopState,
    debounce: &mut ResizeDebounce,
    mirror: &MirrorState,
    map_height: u16,
) -> PollResult {
    let mut out = PollResult::default();
    match crossterm::event::poll(POLL_TIMEOUT) {
        Ok(true) => {}
        Ok(false) => return out, // no event this tick — still drain + paint (T-6).
        Err(_e) => {
            out.poll_failed = true;
            return out;
        }
    }
    // Read every immediately-available event this tick (a paste / burst). A read error ends the loop.
    while let Ok(true) = crossterm::event::poll(Duration::ZERO) {
        let Ok(event) = crossterm::event::read() else {
            out.poll_failed = true;
            return out;
        };
        match event {
            crossterm::event::Event::Resize(cols, rows) => {
                debounce.record(cols, rows);
                out.redraw = true;
            }
            crossterm::event::Event::Key(key) => {
                let live_len = civ_count(mirror);
                let vh = usize::from(map_height).max(1);
                let content_len = active_content_len(state, mirror);
                match apply_event(state, key, live_len, content_len, vh) {
                    StepResult::Quit => {
                        out.quit = true;
                        out.redraw = true;
                    }
                    StepResult::Redraw => out.redraw = true,
                    StepResult::None => {}
                }
            }
            // Mouse / paste / focus events are not bound (K-11) — ignored.
            _ => {}
        }
    }
    out
}

/// The active pane's total content length (rows) — the `content_len` the scroll clamp + scrollbar use
/// (K-9). The civ list on the Civilizations tab, else the log (a reasonable default scrollable). Bounded,
/// feed-derived (G-1 / D-3).
fn active_content_len(state: &LoopState, mirror: &MirrorState) -> usize {
    match state.input.active_tab() {
        Tab::Civilizations => civ_count(mirror),
        // The event log is the World/other tabs' default scrollable content; use the retained event count.
        _ => mirror.recent_events().count(),
    }
}

/// Block (at the poll cadence) for the FIRST channel line — the header (D-2) — and build the mirror +
/// render model from it. Returns `None` if the channel closes before a parseable header arrives (the
/// kernel faulted pre-header — the loop falls back to the partial-record floor).
fn await_header(handle: &KernelHandle) -> Option<(MirrorState, RenderModel)> {
    let rx = handle.receiver();
    // Wait up to a bounded number of poll intervals so a slow kernel start does not hang the UI forever;
    // each `recv_timeout` yields the header the moment it arrives.
    for _ in 0..HEADER_WAIT_POLLS {
        match rx.recv_timeout(POLL_TIMEOUT) {
            Ok(line) => {
                if line.trim().is_empty() {
                    continue;
                }
                // The first non-blank line is the header (D-2). A schema mismatch is a value error (D-4(f)) —
                // surface it as "no renderable header" (the floor), never a panic.
                return MirrorState::new(&line)
                    .ok()
                    .map(|mirror| (mirror, RenderModel::new(line)));
            }
            // A timeout just means the header is not ready yet — keep waiting up to the bound.
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            // The channel disconnected before any header — the kernel ended pre-header.
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
    None
}

/// The bounded number of ~33ms poll intervals [`await_header`] waits for the leading header before giving
/// up (≈ 5s) — long enough for a slow kernel spin-up, short enough that a wedged kernel does not hang the
/// UI indefinitely (D-4 totality).
const HEADER_WAIT_POLLS: u32 = 150;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    /// A press KeyEvent with no modifiers.
    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn params() -> RunParams {
        RunParams {
            seed: 7,
            cells: Some(6),
            cap: Some(8),
            profile: ConstantsProfile::Default,
            pacing: DisplayPacing::new(50, 6, 1),
            flags: LayoutFlags::default(),
            temp_unit: TempUnit::default(),
        }
    }

    // ---- speed ladder (K-4 / K-10) ----------------------------------------------------------------

    #[test]
    fn speed_ladder_steps_live_and_clamps_at_the_rails() {
        // K-4: Right speeds up (smaller ms), Left slows down (larger ms), both clamp at the rails (no wrap).
        let mut ladder = SpeedLadder::from_tick_rate_ms(50); // a mid rung
        let start = ladder.index();
        assert!(ladder.faster(), "speeds up off a mid rung");
        assert!(ladder.tick_rate_ms() < SPEED_LADDER_MS[start]);
        // Drive to the fast rail and clamp.
        while ladder.faster() {}
        assert_eq!(ladder.tick_rate_ms(), 0, "fastest rung is 0ms");
        assert!(!ladder.faster(), "clamps at the fast rail (no wrap)");
        // Drive to the slow rail and clamp.
        while ladder.slower() {}
        assert_eq!(
            ladder.tick_rate_ms(),
            SPEED_LADDER_MS[0],
            "slowest rung is the 0.1x rail"
        );
        assert!(!ladder.slower(), "clamps at the slow rail (no wrap)");
    }

    #[test]
    fn nearest_ladder_index_snaps_a_tick_rate_to_a_real_rung() {
        // A flag tick-rate snaps to the closest rung the K-4 keys then step from.
        assert_eq!(SPEED_LADDER_MS[nearest_ladder_index(50)], 50);
        assert_eq!(SPEED_LADDER_MS[nearest_ladder_index(0)], 0);
        assert_eq!(
            SPEED_LADDER_MS[nearest_ladder_index(1000)],
            500,
            "clamps to the slowest rung"
        );
    }

    #[test]
    fn speed_change_adjusts_pacing_live_without_restarting() {
        // K-4 / K-10: a SpeedUp key steps the ladder AND pushes the new tick-rate into the pacing LIVE —
        // the frame-every cadence (the data-freshness/record behaviour) is UNTOUCHED (display-only, G-7).
        let p = params();
        let mut state = LoopState::new(&p);
        let before_frame_every = state.pacing.frame_every_ticks();
        let before_ms = state.pacing.tick_rate_ms();
        let r = apply_event(&mut state, key(KeyCode::Right), 0, 0, 10);
        assert_eq!(r, StepResult::Redraw);
        assert!(
            state.pacing.tick_rate_ms() < before_ms,
            "speed up lowers the live tick-rate"
        );
        assert_eq!(
            state.pacing.frame_every_ticks(),
            before_frame_every,
            "speed change never touches the frame-every cadence (G-7)"
        );
    }

    // ---- pause / single-step (K-2 / K-3 / H-5) -----------------------------------------------------

    #[test]
    fn space_toggles_pause_and_s_arms_single_step() {
        let p = params();
        let mut state = LoopState::new(&p);
        assert!(!state.paused);
        assert_eq!(
            apply_event(&mut state, key(KeyCode::Char(' ')), 0, 0, 10),
            StepResult::Redraw
        );
        assert!(state.paused, "Space pauses (K-2)");
        // 's' arms a single step + re-pauses (K-3).
        assert_eq!(
            apply_event(&mut state, key(KeyCode::Char('s')), 0, 0, 10),
            StepResult::Redraw
        );
        assert!(state.single_step_pending);
        assert!(state.paused);
    }

    // ---- quit (K-1) --------------------------------------------------------------------------------

    #[test]
    fn q_resolves_to_quit_and_esc_never_does() {
        let p = params();
        let mut state = LoopState::new(&p);
        assert_eq!(
            apply_event(&mut state, key(KeyCode::Char('q')), 0, 0, 10),
            StepResult::Quit
        );
        // K-1: Esc is disengage/cancel, NEVER quit.
        let r = apply_event(&mut state, key(KeyCode::Esc), 0, 0, 10);
        assert_ne!(r, StepResult::Quit, "Esc must never quit (K-1)");
    }

    // ---- pacing: snapshot cadence != paint cadence (T-6) -------------------------------------------

    #[test]
    fn frame_every_gates_snapshot_not_paint_t6() {
        // T-6: the snapshot adopts only on a frame-every boundary, but the PAINT (the loop's render) is
        // independent of that — proven here by driving the snapshot step at off-boundary vs on-boundary
        // ticks and asserting only the on-boundary tick (every 6) adopts, while the paint cadence (the
        // ~33ms poll) never consults frame-every.
        let p = params(); // frame_every_ticks = 6
        let mut state = LoopState::new(&p);
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());

        // `u64::MAX` elapsed ⇒ the FIX 1 display-pace gate is always satisfied here, isolating the
        // frame-every (C-7) behaviour under test (the pace gate has its own dedicated tests below).
        let elapsed = u64::MAX;
        // Adopt at tick 0 (a boundary): yes.
        mirror.ingest_line(&keyframe(0, "Biospheric"));
        let kf0 = keyframe(0, "Biospheric");
        assert!(
            snapshot_step(&mut model, &mut state, &mirror, Some(kf0), elapsed),
            "tick 0 is a boundary"
        );
        assert_eq!(model.clock.year(), 0);

        // A tick-3 keyframe is NOT a frame-every boundary (6): the render model does NOT adopt it.
        mirror.ingest_line(&keyframe(3, "Biospheric"));
        let kf3 = keyframe(3, "Biospheric");
        assert!(
            !snapshot_step(&mut model, &mut state, &mirror, Some(kf3), elapsed),
            "tick 3 is off the cadence"
        );

        // Tick 6 IS a boundary: adopt + advance the clock.
        mirror.ingest_line(&keyframe(6, "Civilizational"));
        let kf6 = keyframe(6, "Civilizational");
        assert!(
            snapshot_step(&mut model, &mut state, &mirror, Some(kf6), elapsed),
            "tick 6 is a boundary"
        );
        assert_eq!(model.clock.year(), 6);
        assert_eq!(model.clock.epoch(), "Civilizational");
    }

    #[test]
    fn single_step_adopts_one_keyframe_off_cadence_then_repauses() {
        // K-3 / H-5: a single step adopts ONE fresh keyframe even OFF the frame-every cadence, then
        // re-pauses (the visible change is always shown).
        let p = params();
        let mut state = LoopState::new(&p);
        state.paused = true;
        state.single_step_pending = true;
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());
        // Tick 3 is OFF the cadence — but the single step forces adoption.
        mirror.ingest_line(&keyframe(3, "Biospheric"));
        // elapsed `0`: the single step BYPASSES the FIX 1 pace gate too (it is the one explicit advance).
        assert!(snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(3, "Biospheric")),
            0
        ));
        assert_eq!(
            model.clock.year(),
            3,
            "single step adopted the off-cadence keyframe"
        );
        assert!(!state.single_step_pending, "the step was consumed");
        assert!(state.paused, "re-paused after one step");
    }

    #[test]
    fn paused_freezes_snapshot_adoption() {
        // K-2: while paused (no pending single step) the render model does NOT adopt a fresh keyframe.
        let p = params();
        let mut state = LoopState::new(&p);
        state.paused = true;
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());
        mirror.ingest_line(&keyframe(6, "Biospheric")); // a boundary tick
        assert!(
            !snapshot_step(
                &mut model,
                &mut state,
                &mirror,
                Some(keyframe(6, "Biospheric")),
                u64::MAX
            ),
            "paused freezes adoption even on a boundary"
        );
        assert!(model.keyframe_line.is_none());
    }

    // ---- terminal beat stops the clock (H-4) -------------------------------------------------------

    #[test]
    fn terminal_beat_stops_the_clock() {
        // H-4: once the run is terminal the snapshot step never advances the clock.
        let p = params();
        let mut state = LoopState::new(&p);
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());
        mirror.ingest_line(&keyframe(0, "Biospheric"));
        snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(0, "Biospheric")),
            u64::MAX,
        );
        // A terminal RunEnd beat: the clock stops.
        mirror.ingest_line(r#"{"type":"RunEnd"}"#);
        mirror.ingest_line(&keyframe(6, "Civilizational"));
        assert!(
            !snapshot_step(
                &mut model,
                &mut state,
                &mirror,
                Some(keyframe(6, "Civilizational")),
                u64::MAX
            ),
            "a terminal beat stops the clock (H-4)"
        );
        assert_eq!(model.clock.year(), 0, "the clock holds its last good value");
    }

    // ---- scroll (K-9) ------------------------------------------------------------------------------

    #[test]
    fn page_scroll_moves_and_clamps_the_active_pane() {
        let p = params();
        let mut state = LoopState::new(&p);
        // content_len 100, viewport 10 -> max_offset 90.
        scroll_active_pane(&mut state, PageDir::Down, 100, 10);
        assert_eq!(state.scroll_offset, 10, "PgDn pages one viewport");
        scroll_active_pane(&mut state, PageDir::End, 100, 10);
        assert_eq!(state.scroll_offset, 90, "End jumps to the last page");
        scroll_active_pane(&mut state, PageDir::Down, 100, 10);
        assert_eq!(state.scroll_offset, 90, "clamps at the last page");
        scroll_active_pane(&mut state, PageDir::Home, 100, 10);
        assert_eq!(state.scroll_offset, 0, "Home jumps to the top");
        scroll_active_pane(&mut state, PageDir::Up, 100, 10);
        assert_eq!(state.scroll_offset, 0, "clamps at the top");
    }

    #[test]
    fn tab_switch_resets_the_active_pane_scroll() {
        let p = params();
        let mut state = LoopState::new(&p);
        state.scroll_offset = 40;
        // A number-key tab switch is a ViewChanged that re-zeroes the active pane scroll.
        let r = apply_event(&mut state, key(KeyCode::Char('2')), 0, 0, 10);
        assert_eq!(r, StepResult::Redraw);
        assert_eq!(state.input.active_tab(), Tab::Civilizations);
        assert_eq!(
            state.scroll_offset, 0,
            "scroll resets to the new pane's top"
        );
    }

    // ---- the extracted step-fn over a synthetic mini-sequence (the headless loop test) -------------

    #[test]
    fn synthetic_event_sequence_drives_the_step_fn_deterministically() {
        // A SMALL deterministic test driving a few synthetic key events through the extracted step-fn (no
        // tty, no real 30fps timing) — the loop's pure core.
        let p = params();
        let mut state = LoopState::new(&p);
        // Pause, single-step, speed up, tab to Civ, quit.
        let seq = [
            (key(KeyCode::Char(' ')), StepResult::Redraw), // pause
            (key(KeyCode::Char('s')), StepResult::Redraw), // single step
            (key(KeyCode::Right), StepResult::Redraw),     // speed up
            (key(KeyCode::Char('2')), StepResult::Redraw), // tab to Civ
            (key(KeyCode::Char('q')), StepResult::Quit),   // quit
        ];
        for (k, want) in seq {
            assert_eq!(apply_event(&mut state, k, 3, 50, 10), want);
        }
        assert!(state.paused);
        assert_eq!(state.input.active_tab(), Tab::Civilizations);
    }

    // ---- frame content builds for every tab without panic (D-4) ------------------------------------

    #[test]
    fn build_frame_content_is_total_for_every_tab() {
        // D-4: building the active tab's content never panics, for every tab, with or without a snapshot.
        let p = params();
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        mirror.ingest_line(&keyframe(0, "Biospheric"));
        let mut model = RenderModel::new(header.clone());
        model.keyframe_line = Some(keyframe(0, "Biospheric"));
        let regions = crate::regions::default_frame();
        for tab in Tab::ALL {
            let mut state = LoopState::new(&p);
            state.input.apply(crate::input::Action::TabTo(tab), 0, 0);
            let content = build_frame_content(&model, &state, &mirror, &regions, &p);
            // The tab bar + status rows are always present (self-describing frame).
            assert_eq!(content.tab_bar.len(), 1);
            assert_eq!(content.status.len(), 1);
        }
    }

    #[test]
    fn wide_world_tab_fills_the_narration_column_default_does_not() {
        // §11: on a WIDE terminal the World tab populates the right-hand narration column with the live
        // chronicle (a significant beat surfaces as a year-prefixed line); on the default two-column frame
        // there is no narration column, so the field stays empty.
        let p = params();
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        mirror.ingest_line(&keyframe(4200, "Civilizational"));
        mirror.ingest_line(r#"{"type":"Beat","archetype_label":3329}"#); // 0x0D01 oxygenation
        let mut model = RenderModel::new(header.clone());
        model.keyframe_line = Some(keyframe(4200, "Civilizational"));

        let mut state = LoopState::new(&p);
        state.input.apply(crate::input::Action::TabTo(Tab::World), 0, 0);

        // Wide terminal → the three-column layout has a narration column the World tab fills.
        let wide = crate::regions::Regions::compute(140, 40, p.flags);
        assert!(wide.narration.area() > 0, "wide layout has a narration column");
        let content = build_frame_content(&model, &state, &mirror, &wide, &p);
        assert!(
            content.narration.iter().any(|l| l.contains("oxygenation")),
            "the narration column carries the live chronicle: {:?}",
            content.narration
        );

        // Default ~74-col frame → no narration column, so the field is empty (the event log carries on
        // in the bottom region instead).
        let narrow = crate::regions::default_frame();
        assert_eq!(narrow.narration.area(), 0);
        let narrow_content = build_frame_content(&model, &state, &mirror, &narrow, &p);
        assert!(narrow_content.narration.is_empty());
    }

    #[test]
    fn world_tab_drops_the_log_when_the_narration_column_is_present() {
        use ratatui::backend::TestBackend;
        use ratatui::Terminal;
        let p = params();

        // A WIDE screen → the narration column is present, so the World tab drops the redundant log and
        // the height-filling band reclaims its rows.
        let mut screen =
            Screen::new(Terminal::new(TestBackend::new(120, 40)).unwrap(), 120, 40, p.flags);
        assert!(screen.regions().narration.area() > 0, "wide screen has a narration column");
        let mut state = LoopState::new(&p);
        state.input.apply(crate::input::Action::TabTo(Tab::World), 0, 0);
        sync_log_visibility(&mut screen, &state);
        assert!(!screen.flags().show_event_log, "World + narration drops the log");
        assert_eq!(screen.regions().log.area(), 0, "log region reclaimed for the band");

        // Switching off the World tab restores the log (it is not redundant there).
        state
            .input
            .apply(crate::input::Action::TabTo(Tab::Civilizations), 0, 0);
        sync_log_visibility(&mut screen, &state);
        assert!(screen.flags().show_event_log, "other tabs keep the log");
        assert!(screen.regions().log.area() > 0);

        // A NARROW World screen has no narration column → it KEEPS the log (so the beat stream is not lost).
        let mut narrow =
            Screen::new(Terminal::new(TestBackend::new(74, 40)).unwrap(), 74, 40, p.flags);
        assert_eq!(narrow.regions().narration.area(), 0);
        let mut wstate = LoopState::new(&p);
        wstate.input.apply(crate::input::Action::TabTo(Tab::World), 0, 0);
        sync_log_visibility(&mut narrow, &wstate);
        assert!(narrow.flags().show_event_log, "narrow World keeps the log");
    }

    // ---- FIX 1: the display-pace gate (injectable elapsed clock) -----------------------------------

    /// Drive `n` strictly-increasing keyframes (ticks `1..=n`, every tick a freshness boundary) through
    /// `snapshot_step` with a FIXED synthetic `elapsed_ms` per pass, returning how many were ADOPTED.
    /// This is the injectable-clock test seam: the pace gate is exercised WITHOUT any real sleeping —
    /// `elapsed_ms` stands in for the wall-clock the loop would measure with a `std::time::Instant`.
    fn adopted_over_timeline(tick_rate_ms: u64, elapsed_ms_per_pass: u64, n: u64) -> u64 {
        let p = params();
        let mut state = LoopState::new(&p);
        // frame_every == 1 ⇒ every tick is a freshness boundary, so ONLY the FIX 1 pace gate is under test.
        state.pacing = DisplayPacing::new(tick_rate_ms, 1, 1);
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());
        let mut adopted = 0;
        for tick in 1..=n {
            mirror.ingest_line(&keyframe(tick, "Biospheric"));
            if snapshot_step(
                &mut model,
                &mut state,
                &mirror,
                Some(keyframe(tick, "Biospheric")),
                elapsed_ms_per_pass,
            ) {
                adopted += 1;
            }
        }
        adopted
    }

    #[test]
    fn tick_rate_gate_paces_display_adoption_fast_vs_slow() {
        // FIX 1 (H-3a): over the SAME synthetic timeline (10 keyframes, ~10ms of wall-clock elapsed per
        // pass) a FAST clock (tick_rate 10ms — gate satisfied every pass) adopts strictly MORE than a SLOW
        // clock (tick_rate 500ms — gate satisfied at most rarely). The pace gates the DISPLAY adoption,
        // never the kernel (the record is byte-identical at any pace, H-3a).
        let fast = adopted_over_timeline(10, 10, 10);
        let slow = adopted_over_timeline(500, 10, 10);
        assert!(
            fast > slow,
            "a fast display pace adopts more keyframes than a slow one over the same timeline \
             (fast={fast}, slow={slow})"
        );
        assert_eq!(
            fast, 10,
            "a 10ms pace with ~10ms elapsed per pass adopts every keyframe"
        );
    }

    #[test]
    fn tick_rate_zero_is_max_speed_no_gate() {
        // FIX 1: tick_rate_ms == 0 (the fastest ladder rung) bypasses the pace gate — every available
        // keyframe is adopted even with ZERO elapsed (no wall-clock has passed).
        assert_eq!(
            adopted_over_timeline(0, 0, 8),
            8,
            "tick_rate 0 (max speed) adopts every keyframe with no gate"
        );
    }

    #[test]
    fn tick_rate_gate_blocks_adoption_when_too_little_elapsed() {
        // FIX 1: a slow pace (500ms) with only ~1ms elapsed per pass adopts NOTHING — the displayed world
        // is held back even though fresh keyframes are arriving (the gate paces the DISPLAY, G-7).
        assert_eq!(
            adopted_over_timeline(500, 1, 10),
            0,
            "a slow pace with too little elapsed adopts no keyframe"
        );
    }

    // ---- FIX 4: single-step advances to the NEXT committed step, not the newest --------------------

    #[test]
    fn single_step_advances_to_next_committed_step_not_the_newest() {
        // FIX 4 / H-5: a single step adopts the NEXT committed step strictly after `adopted_tick`, NEVER
        // re-adopting the already-shown keyframe, and never advancing while paused without a step.
        let p = params();
        let mut state = LoopState::new(&p);
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());

        // Adopt tick 6 (a boundary) as the baseline shown step.
        mirror.ingest_line(&keyframe(6, "Biospheric"));
        assert!(snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(6, "Biospheric")),
            u64::MAX
        ));
        assert_eq!(model.adopted_tick, 6);

        // Pause; a single step must advance PAST tick 6 (not re-adopt it). The mirror now holds tick 12.
        state.paused = true;
        state.single_step_pending = true;
        mirror.ingest_line(&keyframe(12, "Civilizational"));
        assert!(snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(12, "Civilizational")),
            0
        ));
        assert_eq!(
            model.adopted_tick, 12,
            "the single step advanced to the next committed step strictly after 6"
        );
        assert!(!state.single_step_pending, "the step was consumed");
        assert!(state.paused, "re-paused after the one step");
    }

    #[test]
    fn single_step_stays_armed_until_a_strictly_newer_keyframe_arrives() {
        // FIX 4: if no strictly-newer keyframe is available yet, the single step stays ARMED across passes
        // (it does NOT re-adopt the already-shown keyframe, and is not silently consumed).
        let p = params();
        let mut state = LoopState::new(&p);
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let mut model = RenderModel::new(header.clone());
        mirror.ingest_line(&keyframe(6, "Biospheric"));
        assert!(snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(6, "Biospheric")),
            u64::MAX
        ));

        state.paused = true;
        state.single_step_pending = true;
        // The same tick 6 is re-drained (no newer keyframe yet): the step must NOT consume and NOT re-adopt.
        assert!(
            !snapshot_step(
                &mut model,
                &mut state,
                &mirror,
                Some(keyframe(6, "Biospheric")),
                0
            ),
            "no strictly-newer keyframe ⇒ the step does not advance"
        );
        assert!(
            state.single_step_pending,
            "the single step stays armed until the next committed step is available"
        );
        assert_eq!(
            model.adopted_tick, 6,
            "no re-adoption of the already-shown step"
        );
    }

    // ---- FIX 3: a Disconnected drain breaks to the partial-record floor ----------------------------

    #[test]
    fn disconnected_drain_signals_channel_closed_for_the_floor() {
        // FIX 3 / D-4(d): a SILENTLY closed channel (sender dropped, no terminal beat) drains the buffered
        // lines, then reports `channel_closed` so the loop breaks to the floor (mirror stays Running ⇒
        // EXIT_PARTIAL_RECORD). An `Empty` channel (sender still alive) does NOT set the flag.
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();

        // (a) sender alive but nothing queued ⇒ Empty, NOT closed.
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let open = drain_into(&mut mirror, &rx, &header);
        assert!(!open.channel_closed, "an empty live channel is not closed");
        drop(tx); // (b) the kernel sender drops with NO terminal beat folded — a silent death.
        let closed = drain_into(&mut mirror, &rx, &header);
        assert!(
            closed.channel_closed,
            "a dropped sender is observed as closed"
        );
        // The mirror never saw a terminal beat: it is still Running ⇒ the partial-record floor (exit 3).
        assert!(
            !mirror.is_terminal(),
            "a silent close leaves the mirror Running"
        );
        assert_eq!(
            crate::lifecycle::exit_code(mirror.terminal()),
            crate::lifecycle::EXIT_PARTIAL_RECORD,
            "a silent kernel death routes to the D-4(d) partial-record floor (exit 3)"
        );
    }

    #[test]
    fn disconnected_drain_still_yields_buffered_lines_then_closes() {
        // FIX 3: a Disconnected channel still hands over its BUFFERED lines before the close is reported,
        // so the mirror is as complete as it will get (the latest keyframe is still surfaced).
        let header = test_header();
        let mut mirror = MirrorState::new(&header).unwrap();
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        tx.send(keyframe(4, "Biospheric")).unwrap();
        drop(tx); // close AFTER queueing a line.
        let drained = drain_into(&mut mirror, &rx, &header);
        assert!(drained.channel_closed, "the close is reported");
        assert_eq!(
            drained.latest_keyframe.as_deref(),
            Some(keyframe(4, "Biospheric").as_str()),
            "the buffered keyframe is still drained before the close"
        );
        assert_eq!(
            mirror.keyframe_macro_tick(),
            4,
            "the buffered line folded into the mirror"
        );
    }

    // ---- FIX 2: the replay loop seam (Seek drives the cursor; the frame reflects keyframe k) ---------

    /// A stored record with three keyframes (ticks 0/6/12, distinct epochs) + a clean RunEnd — the
    /// synthetic record the replay-loop tests scrub over (no real tty, no kernel).
    fn three_keyframe_record() -> String {
        format!(
            "{}\n{}\n{}\n{}",
            test_header(),
            keyframe(0, "Biospheric"),
            keyframe(6, "Civilizational"),
            keyframe(12, "Stellar"),
        )
    }

    #[test]
    fn replay_record_splits_header_and_keyframes_in_feed_order() {
        // FIX 2: the verbatim record splits into the header + the keyframe lines in feed order (the same
        // index the K-12 cursor walks). A non-keyframe line (RunEnd) is not counted as a keyframe.
        let ndjson = format!("{}\n{}", three_keyframe_record(), r#"{"type":"RunEnd"}"#);
        let record = ReplayRecord::from_ndjson(&ndjson).expect("parseable header");
        assert_eq!(
            record.keyframe_lines.len(),
            3,
            "three keyframes in feed order"
        );
        // render_at(k) snaps the mirror+model to the k-th keyframe (the clock reads its committed epoch).
        let (_m0, model0) = record.render_at(0).expect("k=0");
        assert_eq!(model0.clock.year(), 0);
        let (_m2, model2) = record.render_at(2).expect("k=2");
        assert_eq!(
            model2.clock.year(),
            12,
            "the cursor-2 frame is keyframe 2 (tick 12)"
        );
    }

    #[test]
    fn seek_in_replay_mode_moves_the_cursor_and_frame_reflects_keyframe_k() {
        // FIX 2 / K-12: a `>` seek in REPLAY mode moves the cursor (the next render snaps to keyframe k);
        // `g` / `G` jump to the ends. Driven through the extracted pure step-fn over a synthetic record —
        // no real tty.
        let p = params();
        let ndjson = three_keyframe_record();
        let replay = crate::replay::mode::ReplayState::from_record(&ndjson).expect("parses");
        let record = ReplayRecord::from_ndjson(&ndjson).expect("header");
        let mut state = LoopState::new_replay(&p, replay);
        // The seek keys bind only in replay (K-12).
        assert!(state.input.is_replay());

        // Opening cursor is keyframe 0; the rendered frame reflects tick 0.
        let cursor0 = state
            .replay
            .as_ref()
            .map_or(0, crate::replay::mode::ReplayState::cursor);
        assert_eq!(cursor0, 0);
        let (_m, model0) = record.render_at(cursor0).expect("k=0");
        assert_eq!(model0.clock.year(), 0);

        // `>` (SeekNext) advances the cursor to keyframe 1; the frame now reflects tick 6.
        let r = apply_event(&mut state, key(KeyCode::Char('>')), 0, 0, 1);
        assert_eq!(r, StepResult::Redraw, "a seek in replay redraws");
        let cursor1 = state
            .replay
            .as_ref()
            .map_or(0, crate::replay::mode::ReplayState::cursor);
        assert_eq!(cursor1, 1, "the seek moved the cursor");
        let (_m, model1) = record.render_at(cursor1).expect("k=1");
        assert_eq!(
            model1.clock.year(),
            6,
            "the rendered frame reflects keyframe 1 (tick 6)"
        );

        // `G` (SeekLast) jumps to the last keyframe (tick 12).
        let r = apply_event(&mut state, key(KeyCode::Char('G')), 0, 0, 1);
        assert_eq!(r, StepResult::Redraw);
        let cursor_last = state
            .replay
            .as_ref()
            .map_or(0, crate::replay::mode::ReplayState::cursor);
        assert_eq!(cursor_last, 2);
        let (_m, model_last) = record.render_at(cursor_last).expect("k=2");
        assert_eq!(model_last.clock.year(), 12);
    }

    #[test]
    fn seek_in_live_mode_is_a_no_op() {
        // K-12 is replay-only: in LIVE mode there is no replay cursor, so a seek outcome is a no-op (the
        // live `LoopState` carries `replay: None`; the seek keys are unbound in live anyway). Drive the
        // seek OUTCOME directly through the step-fn's apply path to prove the live branch stays None.
        let p = params();
        let mut state = LoopState::new(&p);
        assert!(
            state.replay.is_none(),
            "the live loop carries no replay cursor"
        );
        assert!(
            !state.input.is_replay(),
            "live input does not bind the seek keys"
        );
        // In live mode the binding table never emits a seek, but if one were applied it stays a no-op (the
        // `Outcome::Seek` arm returns None when `replay` is None — proven via the mapping + the arm).
        let r = apply_event(&mut state, key(KeyCode::Char('>')), 0, 0, 1);
        assert_eq!(r, StepResult::None, "`>` is unbound in live mode (no-op)");
    }

    #[test]
    fn replay_render_is_byte_stable_for_a_fixed_cursor() {
        // D-3 / K-12: re-rendering the same cursor keyframe is byte-stable — the same `(record, k)` yields
        // the same frame content (a fresh mirror+model rebuilt identically each seek).
        let p = params();
        let record = ReplayRecord::from_ndjson(&three_keyframe_record()).expect("header");
        let replay = crate::replay::mode::ReplayState::from_record(&three_keyframe_record())
            .expect("parses");
        let state = LoopState::new_replay(&p, replay);
        let regions = crate::regions::default_frame();
        let (m_a, model_a) = record.render_at(1).expect("k=1");
        let (m_b, model_b) = record.render_at(1).expect("k=1 again");
        let a = build_frame_content(&model_a, &state, &m_a, &regions, &p);
        let b = build_frame_content(&model_b, &state, &m_b, &regions, &p);
        // FrameContent does not derive PartialEq; compare the rendered pane vectors (the byte-stable
        // content the compositor paints) field by field.
        assert_eq!(a.tab_bar, b.tab_bar, "tab-bar byte-stable (D-3)");
        assert_eq!(a.map, b.map, "map byte-stable (D-3)");
        assert_eq!(a.sidebar, b.sidebar, "sidebar byte-stable (D-3)");
        assert_eq!(a.status, b.status, "status byte-stable (D-3)");
        assert_eq!(a.log, b.log, "log byte-stable (D-3)");
    }

    #[test]
    fn run_replay_entry_rejects_a_record_with_no_header() {
        // D-4: a malformed record (no parseable header) does not panic — `ReplayRecord::from_ndjson`
        // returns None so the entry degrades to the partial-record exit code.
        assert!(ReplayRecord::from_ndjson("not a record").is_none());
        assert!(ReplayRecord::from_ndjson("").is_none());
    }

    // ---- test fixtures (mirror the noninteractive / mirror test feeds) -----------------------------

    fn test_header() -> String {
        let v = ages_tellings::feed_read::supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    fn keyframe(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }
}
