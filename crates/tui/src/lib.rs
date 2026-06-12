//! `ages-tui` — the interactive terminal dashboard for the Ages simulation (REQUIREMENTS-TUI.md).
//!
//! A READ-ONLY pure VIEW over the already-stored record / live feed (G-1 / D-3): the dashboard NEVER
//! mutates the simulation — it drives the kernel through the [`ages_cli`] run seam
//! (`run_until_stop_to_writer` / `run_segment_to_writer` / `ResumePoint` / `reproduce_to_tick` /
//! `CONTINUOUS_RUN`) and renders the resulting record through the [`ages_tellings`] view seam
//! (`feed_read` DTOs such as [`FeedWindow`], plus the `live` / `maps` renderers). The lib holds the
//! render / lifecycle logic; `main.rs` is a thin shell over it.
//!
//! # Stack (D-129)
//!
//! Rendering uses `ratatui` 0.29 (default-features OFF — only the `crossterm` feature, dropping serde
//! and underline-color to trim the audit surface) over `crossterm` for terminal IO (raw mode,
//! alternate screen, key / resize events, color-depth — L-5). `unicode-width` arrives transitively
//! through `ratatui` for grapheme-width layout. This terminal stack is the DELIBERATE D-129 exception
//! to the workspace's serde-only dependency baseline.
//!
//! # Structural firewall (G-2): no network, no LLM
//!
//! This crate declares NO network crate (reqwest / hyper / tokio / ureq / async-std / …) and NO
//! LLM/AI crate (openai / llama / ggml / torch / tensorflow / onnx) — proven STRUCTURALLY by a
//! `Cargo.toml` that simply lacks them (the structural-absence pattern, LEARNINGS §F; verify with
//! `cargo tree -p ages-tui --edges normal`, enforced by `tests/firewall.rs`). It DOES pull
//! `ages-engine` / `ages-edge` TRANSITIVELY through the `ages-cli` run seam — that is the kernel-drive
//! path (the simulation the dashboard renders), NOT a firewall breach; the G-2 firewall forbids
//! network / LLM ONLY, never the engine.
//!
//! # M8.1 scope
//!
//! This bootstrap stands up the buildable skeleton plus the ONE real foundation later tasks
//! (THREAD-SEAM, COMPOSITOR) build on: the [`TerminalGuard`] RAII lifecycle (F-2). There are NO panes,
//! NO threading, and NO event loop yet — those land in later M8 tasks.
//
// `doc_markdown` (pedantic) fires on the domain jargon this crate's prose is dense with — REQUIREMENTS-
// TUI.md, D-129, G-1 / G-2, F-2, L-5, M8.1, THREAD-SEAM, unicode-width — a crate-scoped allow is cleaner
// than backticking every token (LEARNINGS §D, mirroring crates/cli/src/render.rs).
#![allow(clippy::doc_markdown)]

use std::io::{self, Stdout, Write};

use crossterm::cursor::{Hide, Show};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{execute, ExecutableCommand};

// Re-export the view seam's read window so downstream M8 tasks (and consumers) can name it as
// `ages_tui::FeedWindow` without reaching across crates — and so `ages-tellings` is a genuinely USED
// dependency, not a dead one. The render path reads the feed through this DTO.
pub use ages_tellings::feed_read::FeedWindow;

// M8.1 THREAD-SEAM (kernel↔UI thread fan-out): the TeeSink + kernel handle (seam), the bounded
// mirror the UI renders from (mirror), and the display-pacing/timing model (pace). §9/§14/§12.
pub mod mirror;
pub mod pace;
pub mod seam;
// M8.2 COMPOSITOR (off-screen frame compositor): the L-1..L-8 region/layout model (regions), the
// G-5/G-5a display-width discipline (width), and the G-4 flicker-free diff-paint compositor
// (compositor). Panes (M8.3+) blit their content through these.
pub mod compositor;
pub mod regions;
pub mod width;

// M8.1 LIFECYCLE-QUIT: clean quit (T-4) + kernel-fault handling (H-4 RunAborted banner + exit codes).
pub mod lifecycle;
// M8.2 RESIZE-DEGRADE: live resize ingestion (resize), the screen lifecycle surface (screen), and the
// L-6 too-small banner (degrade) — pure adapters over regions/compositor (L-5/L-6/L-8).
pub mod degrade;
pub mod resize;
pub mod screen;
// M8.8 NARRATOR: the Rust prose narrator — live stream (C-14) + replay (C-15) over ages_tellings prose.
pub mod narrator;

// M8.3–M8.5 PANES: the per-region content renderers (map / cards / sidebar / event log), plus the
// shared deterministic number formatting (fmt_num, round-half-even — P-1/C-13) and the population
// trend-arrow deadband (trend, S-1/S-2). Each fills the compositor's `FrameContent` regions.
pub mod fmt_num;
pub mod panes;
pub mod trend;

// M8.8 NON-INTERACTIVE DUMP: the §10 fallback — on a non-terminal stdout, emit a byte-stable text frame
// dump (one frame per snapshot interval + a final frame) with the lifecycle exit codes (F-1/D-4(d)/H-4).
pub mod noninteractive;

// M8.6 INPUT/FOCUS: the two-level NAV/ENGAGED focus model + K-1..K-11 binding table + tab switching — a
// pure (KeyEvent, InputState) -> Action state machine (the paint/event loop drives it). §8.
pub mod input;
// M8.3 COLOR: the C-9/E-5 color-depth model (truecolor/256/16/mono) + band/territory ramps with degrade.
pub mod color;

// M8.6 PACE-CLOCK: the ~30fps interactive paint/event loop (paint::run_app) + the feed clock (clock) +
// the scroll-position indicator (scrollbar). This is the loop `launch` drives. §9 T-5/T-6.
pub mod clock;
pub mod paint;
pub mod scrollbar;

// M8.7 DATA TABS: the live summary views for tabs 4-7 (Science/Technology/Culture/Life) — §15 V-2..V-5.
pub mod tabs;

// M8.9 REPLAY-SCRUB: the K-12 replay-seek over a stored record (live vs replay mode + keyframe scrub,
// checkpoint-accelerated reconstruct). Display-only view state (D-3).
pub mod replay;

/// The concrete `ratatui` backend this dashboard renders through: a `crossterm` backend writing to the
/// process's standard output. Naming it here makes both `ratatui` and `crossterm` genuinely-used
/// dependencies and gives later M8 tasks (COMPOSITOR) one canonical backend type to build the
/// `ratatui::Terminal` over.
pub type Backend = ratatui::backend::CrosstermBackend<Stdout>;

/// A `ratatui` terminal rendering through the [`Backend`] (crossterm over stdout) — the draw surface
/// later M8 tasks compose panes onto.
pub type Terminal = ratatui::Terminal<Backend>;

/// RAII guard for the interactive terminal lifecycle (F-2 — the ONE real foundation M8.1 lands).
///
/// On [`TerminalGuard::new`] it ENTERS interactive mode: enable raw mode, switch to the alternate
/// screen, and hide the cursor. On [`Drop`] it RESTORES the terminal to the state it found: show the
/// cursor, leave the alternate screen, disable raw mode. Restoration is best-effort — `Drop` MUST NOT
/// panic, so each step's error is deliberately ignored (a partially-restored terminal is still better
/// than an unwind through `Drop`).
///
/// The guard targets the process's standard output ([`Stdout`]). Hold it for the lifetime of the
/// interactive session; dropping it (including on an early `?` return or a panic unwind) hands the
/// terminal back to the shell.
#[must_use = "dropping the guard immediately restores the terminal, defeating interactive mode"]
pub struct TerminalGuard {
    /// The owned `stdout` handle the guard drives (enter on construction, restore on drop).
    out: Stdout,
}

impl TerminalGuard {
    /// Enter interactive terminal mode: enable raw mode, switch to the alternate screen, and hide the
    /// cursor. Returns the guard whose [`Drop`] restores the terminal.
    ///
    /// # Errors
    ///
    /// Returns the underlying [`io::Error`] if enabling raw mode or issuing the alternate-screen /
    /// cursor-hide commands to stdout fails. On the alternate-screen / cursor failure path raw mode is
    /// rolled back before returning, so a failed construction leaves the terminal as it was found.
    pub fn new() -> io::Result<Self> {
        let mut out = io::stdout();
        enable_raw_mode()?;
        // If entering the alternate screen / hiding the cursor fails, fully roll back so a failed `new`
        // leaves the terminal as it was found. `execute!` runs its commands in sequence, so a failure
        // can happen AFTER `EnterAlternateScreen` already succeeded (e.g. `Hide` fails); issue the FULL
        // reverse restore (leave the alternate screen + show the cursor, then disable raw mode) rather
        // than only rolling raw mode back. All rollback steps are best-effort (ignore their errors).
        if let Err(err) = execute!(out, EnterAlternateScreen, Hide) {
            let _ = execute!(out, LeaveAlternateScreen, Show);
            let _ = disable_raw_mode();
            return Err(err);
        }
        Ok(Self { out })
    }

    /// Borrow the guarded `stdout` writer (e.g. to build the [`Backend`] / [`Terminal`] over it).
    #[must_use]
    pub fn writer(&mut self) -> &mut Stdout {
        &mut self.out
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // Best-effort restoration — `Drop` never panics, so every step's error is ignored. Order
        // mirrors `new` in reverse: show the cursor + leave the alternate screen, then disable raw
        // mode. Each command is issued independently so one failing does not skip the others.
        let _ = self.out.execute(Show);
        let _ = self.out.execute(LeaveAlternateScreen);
        let _ = disable_raw_mode();
        let _ = self.out.flush();
    }
}

/// Launch the interactive dashboard.
///
/// Enter interactive mode and drive the §9 ~30fps paint/event loop to completion, returning the process
/// EXIT CODE (T-4/H-4: 0 clean / 2 named-abort / 3 truncated — see [`lifecycle::exit_code`]).
///
/// Owns the session [`TerminalGuard`] (F-2 — raw mode + alternate screen, restored on return/unwind),
/// builds a `ratatui` [`Terminal`] over a SEPARATE `stdout` handle (L133: `CrosstermBackend::new` takes
/// ownership of a writer, so the guard's handle is NOT lent to the terminal — both serialize through the
/// process-global stdout lock), queries the startup canvas size, and hands the [`Screen`] + the
/// [`paint::RunParams`] to [`paint::run_app`]. The kernel runs on its own FP-owning thread via the seam
/// (H-1); this loop reads the mirror READ-ONLY (G-1/D-3) and never blocks the kernel (G-6).
///
/// # Errors
///
/// Returns an [`io::Error`] if entering raw mode / the alternate screen fails, the terminal cannot be
/// built, or the paint loop's diff-paint flush fails (e.g. the tty went away). A KERNEL fault is NOT an
/// error — it surfaces as the `RunAborted` banner + a non-zero exit code (H-4), not an `Err`.
pub fn launch(params: paint::RunParams) -> io::Result<i32> {
    let _guard = TerminalGuard::new()?;
    let backend = ratatui::backend::CrosstermBackend::new(io::stdout());
    let terminal = ratatui::Terminal::new(backend)?;
    // The startup canvas size; fall back to the L-2 design size if the query fails (e.g. a non-tty).
    let (width, height) = crossterm::terminal::size().unwrap_or((74, 40));
    let mut screen = screen::Screen::new(terminal, width, height, params.flags);
    paint::run_app(&mut screen, params, (width, height))
    // `_guard` drops here — raw mode + alternate screen are restored even on an early `?` return.
}

/// Launch the dashboard in REPLAY mode over a STORED record (K-12 / C-15).
///
/// The replay sibling of [`launch`]: it reads the record NDJSON at `record_path`, opens it for scrubbing,
/// and drives the §9 ~30fps loop in REPLAY mode (the K-12 seek keys `<` / `>` / `g` / `G` bound) — never
/// spawning a kernel and never re-running the sim from the user's view (C-15 / K-12). The frame re-renders
/// the stored record AT the cursor keyframe, byte-stable at a fixed canvas (D-3). Returns the process exit
/// code (`0` on a clean exit; a record-open failure surfaces below as a non-zero code with a stderr line).
///
/// `params` supplies the DISPLAY-ONLY knobs (layout flags / temp unit / pacing the status line reads);
/// its `seed` / `cells` / `cap` / `profile` are IGNORED in replay (no kernel runs — the record is already
/// on disk).
///
/// # Errors
///
/// Returns an [`io::Error`] if entering raw mode / the alternate screen fails, the terminal cannot be
/// built, the record file cannot be READ, or the paint loop's diff-paint flush fails (the tty went away).
/// A MALFORMED record (no parseable header / schema mismatch) is NOT an `io::Error` — it surfaces as a
/// returned non-zero exit code (the caller prints the diagnostic), never a panic (D-4).
pub fn launch_replay(params: paint::RunParams, record_path: &std::path::Path) -> io::Result<i32> {
    // Read the stored record BEFORE entering interactive mode (so a read failure prints cleanly, not over
    // the alternate screen). A malformed/keyframe-less record still opens — replay renders the
    // awaiting-keyframe placeholder rather than refusing (D-4(e)).
    let ndjson = std::fs::read_to_string(record_path)?;
    let _guard = TerminalGuard::new()?;
    let backend = ratatui::backend::CrosstermBackend::new(io::stdout());
    let terminal = ratatui::Terminal::new(backend)?;
    let (width, height) = crossterm::terminal::size().unwrap_or((74, 40));
    let mut screen = screen::Screen::new(terminal, width, height, params.flags);
    paint::run_replay_entry(&mut screen, params, &ndjson, (width, height))
    // `_guard` drops here — raw mode + alternate screen are restored even on an early `?` return.
}
