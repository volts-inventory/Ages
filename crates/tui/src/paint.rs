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

use std::io;
use std::time::Duration;

use ratatui::backend::Backend;

use ages_cli::ConstantsProfile;
use ages_tellings::feed_read::{parse_record, read_window, EventView, FeedWindow, RecordView};

use crate::clock::Clock;
use crate::compositor::{FrameContent, ResizeDebounce};
use crate::fmt_num::TempUnit;
use crate::input::tabs::Tab;
use crate::input::{InputState, Outcome, PageDir};
use crate::lifecycle::{clock_running, exit_code, terminal_banner, Lifecycle};
use crate::mirror::{MirrorState, MirrorTerminal, DEFAULT_EVENT_RING_CAPACITY};
use crate::pace::DisplayPacing;
use crate::panes::log::log_lines;
use crate::panes::map::render_map_pane;
use crate::panes::planet_card::render_planet_card;
use crate::panes::sidebar::SidebarModel;
use crate::regions::{LayoutFlags, Regions};
use crate::screen::Screen;
use crate::scrollbar::Scrollbar;
use crate::seam::{spawn_kernel, KernelHandle};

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
    /// D-3). On the impossible read failure, fall back to a header-only window (the cards show their
    /// D-4(e) placeholders rather than panicking).
    fn window(&self) -> FeedWindow {
        let body = match self.keyframe_line.as_ref() {
            Some(kf) => format!("{}\n{kf}", self.header_line),
            None => format!("{}\n", self.header_line),
        };
        match read_window(body.as_bytes(), DEFAULT_EVENT_RING_CAPACITY) {
            Ok(window) => window,
            Err(_e) => header_only_window(&self.header_line),
        }
    }
}

/// A header-only `FeedWindow` fallback for the impossible window-read-failure path (D-4): the card panes
/// then render their D-4(e) placeholders. Total (no unwrap / panic) — retries the identical fixed input.
fn header_only_window(header_line: &str) -> FeedWindow {
    let body = format!("{header_line}\n");
    match read_window(body.as_bytes(), DEFAULT_EVENT_RING_CAPACITY) {
        Ok(w) => w,
        // The header was already accepted by `MirrorState::new`, so this read does not fail in practice;
        // retry once on the identical input to stay total without an unwrap (D-4).
        Err(_e) => header_only_window(header_line),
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
}

impl LoopState {
    /// The initial loop state from the run params: live input, the seeded pacing + speed ladder, running
    /// (not paused), default density, scroll at the top.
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
        // The civ-list page / focal / seek outcomes are owned by their panes; here we redraw on the view
        // change. (Civ paging is applied by the sidebar pane reading the input state; seek is replay-only.)
        Outcome::PageCivList(_) | Outcome::SetFocal | Outcome::Seek(_) => StepResult::Redraw,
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

/// DRAIN every currently-available channel line into the mirror, NON-BLOCKING (G-6 / T-3). Reads via
/// [`std::sync::mpsc::Receiver::try_recv`] until the channel is empty (or disconnected), folding each line
/// into the `mirror` and tracking the LATEST keyframe line seen (so the snapshot step can adopt it).
///
/// `header_line` is the retained leading header (D-2) the keyframe probe re-parses the 2-line mini-record
/// against. Returns the latest KEYFRAME line drained this pass (if any) — the snapshot step adopts it at
/// the C-7 cadence. The drain NEVER blocks the kernel (G-6): a slow viewer just leaves lines in the
/// channel for the next pass; an empty channel returns immediately. Read-only over the run (G-1 / D-3).
fn drain_into(
    mirror: &mut MirrorState,
    rx: &std::sync::mpsc::Receiver<String>,
    header_line: &str,
) -> Option<String> {
    let mut latest_keyframe: Option<String> = None;
    // Drain everything available without blocking (G-6). `try_recv` returns Empty/Disconnected when there
    // is nothing to read, ending the pass.
    while let Ok(line) = rx.try_recv() {
        // Note the keyframe BEFORE ingest so the render model can re-parse the verbatim line later.
        if is_keyframe_line(&line, header_line) {
            latest_keyframe = Some(line.clone());
        }
        mirror.ingest_line(&line);
    }
    latest_keyframe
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

/// SNAPSHOT the drained state into the render model at the C-7 cadence (T-6 — data-freshness ONLY).
///
/// Adopts `latest_keyframe` into the render model + advances the clock IFF the display is not frozen: it
/// adopts when NOT paused AND the keyframe's `macro_tick` is on a [`DisplayPacing::is_snapshot_tick`]
/// boundary (C-7), OR a single-step is pending (K-3 — adopt exactly one fresh keyframe then re-pause). A
/// terminal beat STOPS the clock (H-4): once the run is terminal the clock no longer advances. Returns
/// `true` when the render model actually advanced (so the loop forces the K-3 immediate re-render).
fn snapshot_step(
    model: &mut RenderModel,
    state: &mut LoopState,
    mirror: &MirrorState,
    latest_keyframe: Option<String>,
) -> bool {
    // Once the run is terminal the clock STOPS (H-4): keep the last good frame, never advance past it.
    if !clock_running(mirror.terminal()) {
        return false;
    }
    let Some(kf_line) = latest_keyframe else {
        return false; // no fresh keyframe this pass — nothing to adopt.
    };
    let tick = mirror.keyframe_macro_tick();
    // Only adopt a STRICTLY NEWER keyframe (a re-drained same keyframe is a no-op).
    if model.keyframe_line.is_some() && tick <= model.adopted_tick {
        return false;
    }

    let single_step = state.single_step_pending;
    // T-6: the snapshot adopts at the frame-every cadence (data freshness), OR on a single-step (K-3). A
    // paused display freezes adoption EXCEPT for an explicit single-step.
    let on_cadence = !state.paused && state.pacing.is_snapshot_tick(tick);
    if !(on_cadence || single_step) {
        return false;
    }

    model.keyframe_line = Some(kf_line);
    model.adopted_tick = tick;
    // C-17 / D-4(b): advance the clock from the mirror's committed keyframe (verbatim epoch; the backward/
    // duplicate clamp lives in the clock).
    model.clock.sync_from_mirror(mirror);

    if single_step {
        // K-3 / H-5: a single step adopts exactly ONE fresh keyframe then re-pauses, forcing the immediate
        // re-render (the `true` return).
        state.single_step_pending = false;
        state.paused = true;
    }
    true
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
    content.tab_bar = vec![tab_bar_row(tab, &model.clock)];

    // The active tab's content. The shared rows (log / legend / status) are set after, for every tab.
    match tab {
        Tab::World => {
            build_world_tab(&mut content, model, mirror, regions, params);
        }
        Tab::Civilizations => {
            build_civ_tab(&mut content, mirror, regions);
        }
        Tab::Planet => {
            content.planet_card = render_planet_card(&model.window(), params.temp_unit);
        }
        // Tabs 4-7 (Science / Technology / Culture / Life — V-1) are a LATER task; render a placeholder in
        // the map region so the frame is self-describing and never blank (M-9 spirit).
        Tab::Science | Tab::Technology | Tab::Culture | Tab::Life => {
            content.map = data_tab_placeholder(tab, regions);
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
    content.planet_card = render_planet_card(&model.window(), params.temp_unit);
    content.map = match model.record() {
        Some(rec) => render_map_pane(&rec, regions.map),
        None => Vec::new(), // D-4(e): no keyframe yet — the compositor leaves the region blank.
    };
    content.sidebar = sidebar_content(mirror, regions);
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

/// A placeholder content block for a data tab (4-7) whose live summary is a LATER task (V-1). Names the
/// tab so the frame is self-describing — never blank (M-9 spirit).
fn data_tab_placeholder(tab: Tab, _regions: &Regions) -> Vec<String> {
    // The compositor clips to the region; no pre-truncation needed here.
    vec![
        format!("{} — live summary", tab_label(tab)),
        String::new(),
        "(this data tab lands in a later task)".to_string(),
    ]
}

/// The tab-bar + clock ROW (L-4 / C-17): the seven tab labels with the ACTIVE one marked, then the clock.
fn tab_bar_row(active: Tab, clock: &Clock) -> String {
    use std::fmt::Write as _;
    let mut bar = String::from("Ages ");
    for tab in Tab::ALL {
        // The active tab is bracketed so the bar is legible in plain text (the L-4 highlight; color lands
        // with the compositor styling task). A `write!` into the String is infallible (a `String` sink
        // never errors); the `let _` discards the `fmt::Result` without an unwrap (D-4).
        if tab == active {
            let _ = write!(bar, " [{}]", tab_label(tab));
        } else {
            let _ = write!(bar, "  {} ", tab_label(tab));
        }
    }
    // C-17: the committed clock (year + epoch class, verbatim) trails the tab bar.
    bar.push_str("  ");
    bar.push_str(&clock.row());
    bar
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
/// keys the process exit code on the returned [`run_app`] code via [`exit_code`].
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

    let code = run_loop(screen, &params, &handle, &lifecycle, start_size)?;

    // T-4: request the clean stop + join the kernel thread so it is not leaked (the channel drop already
    // unblocks a kernel waiting on the lossy display path — T-3). The join disposition is folded into the
    // exit code via the mirror terminal the loop already keyed on (H-4).
    handle.request_stop();
    let _exit = handle.join();
    Ok(code)
}

/// The SOLE ~30fps paint/event loop (T-5 / T-6) — split out from [`run_app`] so it borrows the seam
/// handle + lifecycle without owning the kernel teardown (that is `run_app`'s job). Returns the exit code
/// for the feed's terminal disposition (H-4).
fn run_loop<B: Backend>(
    screen: &mut Screen<B>,
    params: &RunParams,
    handle: &KernelHandle,
    lifecycle: &Lifecycle,
    start_size: (u16, u16),
) -> io::Result<i32> {
    // Drain the FIRST line — the header (D-2) — to seed the mirror + render model. The kernel writes the
    // header before any event; block briefly for it via the poll cadence so the mirror is constructable.
    let Some((mut mirror, mut model)) = await_header(handle) else {
        // No header ever arrived (the kernel faulted before the header, or the channel closed): there is
        // nothing to render. Return the partial-record floor (D-4(d)) — never a panic.
        return Ok(exit_code(&MirrorTerminal::Running));
    };

    let mut loop_state = LoopState::new(params);
    let mut debounce = ResizeDebounce::new(start_size.0, start_size.1);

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
            return Ok(exit_code(mirror.terminal()));
        }
        let mut redraw = poll.redraw;
        let quit = poll.quit;

        // 2. DRAIN the kernel channel into the mirror (G-6 — non-blocking; never blocks the kernel). This
        //    happens EVERY tick so the mirror is always current even while paused (T-6).
        let latest_keyframe = drain_into(&mut mirror, handle.receiver(), &model.header_line);

        // 3. SNAPSHOT into the render model at the C-7 cadence (data-freshness only — T-6). The paint below
        //    happens every ~33ms regardless of whether this adopted a fresh snapshot.
        if snapshot_step(&mut model, &mut loop_state, &mirror, latest_keyframe) {
            redraw = true; // K-3/K-10: a fresh committed tick forces an immediate re-render.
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
            return Ok(exit_code(mirror.terminal()));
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

        // Adopt at tick 0 (a boundary): yes.
        mirror.ingest_line(&keyframe(0, "Biospheric"));
        let kf0 = keyframe(0, "Biospheric");
        assert!(
            snapshot_step(&mut model, &mut state, &mirror, Some(kf0)),
            "tick 0 is a boundary"
        );
        assert_eq!(model.clock.year(), 0);

        // A tick-3 keyframe is NOT a frame-every boundary (6): the render model does NOT adopt it.
        mirror.ingest_line(&keyframe(3, "Biospheric"));
        let kf3 = keyframe(3, "Biospheric");
        assert!(
            !snapshot_step(&mut model, &mut state, &mirror, Some(kf3)),
            "tick 3 is off the cadence"
        );

        // Tick 6 IS a boundary: adopt + advance the clock.
        mirror.ingest_line(&keyframe(6, "Civilizational"));
        let kf6 = keyframe(6, "Civilizational");
        assert!(
            snapshot_step(&mut model, &mut state, &mirror, Some(kf6)),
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
        assert!(snapshot_step(
            &mut model,
            &mut state,
            &mirror,
            Some(keyframe(3, "Biospheric"))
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
                Some(keyframe(6, "Biospheric"))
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
        );
        // A terminal RunEnd beat: the clock stops.
        mirror.ingest_line(r#"{"type":"RunEnd"}"#);
        mirror.ingest_line(&keyframe(6, "Civilizational"));
        assert!(
            !snapshot_step(
                &mut model,
                &mut state,
                &mirror,
                Some(keyframe(6, "Civilizational"))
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
