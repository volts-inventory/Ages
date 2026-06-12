//! `pace` — the DISPLAY timing model for the live dashboard (REQUIREMENTS-TUI.md §9 T-6, §2 C-6/C-7,
//! §1 G-7).
//!
//! This module owns the three *display-only* cadences and NOTHING run-determining (G-7): changing any
//! value here changes only WHEN drained sim state is snapshotted into the render model and how fast the
//! sim thread is paced — NEVER the seed, the run constants, or the world. The `step()` kernel never
//! reads any of these; they live entirely on the consumer side of the seam (H-1).
//!
//! The three composed clocks (T-6):
//! - `--tick-rate-ms` (C-6): the wall-clock pace of the sim thread. Live-adjustable. Display-only — it
//!   changes how FAST history is produced, never WHAT history is produced (H-3a: wall-clock pace is not
//!   run-determining).
//! - `--frame-every-ticks` (C-7): the data-freshness throttle — how often newly drained sim state is
//!   snapshotted into the render model. MUST be `> 0`. It NEVER gates the ~30fps paint loop (T-6); it
//!   only gates map-content freshness.
//! - the keyframe cadence (`frames_per_keyframe`, mirroring [`ages_tellings::live::LivePacing`]) — how
//!   many display frames a keyframe anchor is held for.
//!
//! This is a PURE VALUE TYPE plus clock helpers. The actual ~30fps paint loop / sleep loop is wired by a
//! LATER task (INPUT-FOCUS / PACE-CLOCK); this module only models the cadences and the clamps so the
//! loop can read them. No global sleeping happens here.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (C-6/C-7, T-6, G-7, H-1/H-3a);
//! a module-scoped allow is cleaner than backticking every token (mirrors `crates/tui/src/lib.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (which this task does not
// own — the orchestrator adds the `pub mod pace;` declaration, L274).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::time::Duration;

/// The default sim-thread wall-clock pace, in milliseconds (per run.sh defaults, C-16: tick-rate 50ms).
pub const DEFAULT_TICK_RATE_MS: u64 = 50;

/// The default data-freshness throttle, in macro-ticks (per run.sh defaults, C-16: frame-every 6 ticks).
pub const DEFAULT_FRAME_EVERY_TICKS: u32 = 6;

/// The DISPLAY pacing model — the three composed, display-only cadences (T-6).
///
/// Every field is DISPLAY-ONLY (G-7): mutating any of them changes only the presentation cadence, never
/// the run-determining state or the world. The kernel never reads this type (H-1) — it lives on the
/// consumer side of the seam. A pure value type: construct it, clamp it, read it; the paint/sleep loop
/// (wired later — INPUT-FOCUS/PACE-CLOCK) consumes the values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DisplayPacing {
    /// `--tick-rate-ms` (C-6): the wall-clock pace of the sim thread, in milliseconds. Live-adjustable
    /// (see [`DisplayPacing::with_tick_rate_ms`]). Display-only (G-7/H-3a) — it never enters the run.
    tick_rate_ms: u64,
    /// `--frame-every-ticks` (C-7): how often drained sim state is snapshotted into the render model.
    /// Held clamped to `>= 1` (the C-7 "must be > 0" invariant) by every constructor / setter.
    frame_every_ticks: u32,
    /// How many display frames a keyframe anchor is held for — the keyframe presentation cadence,
    /// mirroring [`ages_tellings::live::LivePacing::frames_per_keyframe`]. Held clamped to `>= 1`.
    frames_per_keyframe: u32,
}

impl Default for DisplayPacing {
    /// The run.sh defaults (C-16): tick-rate 50ms, frame-every 6 ticks, one frame per keyframe anchor.
    fn default() -> Self {
        Self {
            tick_rate_ms: DEFAULT_TICK_RATE_MS,
            frame_every_ticks: DEFAULT_FRAME_EVERY_TICKS,
            frames_per_keyframe: 1,
        }
    }
}

impl DisplayPacing {
    /// Build a pacing model from raw flag values, CLAMPING `frame_every_ticks` to `>= 1` (the C-7
    /// "must be > 0" invariant) and `frames_per_keyframe` to `>= 1` (a `0` keyframe cadence still emits
    /// the anchor frame — totality, never a divide-by-zero in the consumer). `tick_rate_ms` is taken
    /// verbatim (`0` is a legitimate "as fast as possible" pace; it never divides anything).
    ///
    /// All three knobs are DISPLAY-ONLY (G-7): this constructor cannot affect the run.
    #[must_use]
    pub fn new(tick_rate_ms: u64, frame_every_ticks: u32, frames_per_keyframe: u32) -> Self {
        Self {
            tick_rate_ms,
            frame_every_ticks: frame_every_ticks.max(1),
            frames_per_keyframe: frames_per_keyframe.max(1),
        }
    }

    /// The sim-thread wall-clock pace in milliseconds (C-6). Display-only (G-7).
    #[must_use]
    pub fn tick_rate_ms(self) -> u64 {
        self.tick_rate_ms
    }

    /// The sim-thread wall-clock pace as a [`Duration`] — the value the (later) sleep loop sleeps by
    /// between sim steps. Display-only (G-7/H-3a): pacing the sim thread changes only how fast history
    /// is produced, never what history is produced.
    #[must_use]
    pub fn tick_interval(self) -> Duration {
        Duration::from_millis(self.tick_rate_ms)
    }

    /// The data-freshness throttle in macro-ticks (C-7), always `>= 1`.
    #[must_use]
    pub fn frame_every_ticks(self) -> u32 {
        self.frame_every_ticks
    }

    /// The keyframe presentation cadence — display frames per keyframe anchor, always `>= 1` (mirrors
    /// [`ages_tellings::live::LivePacing`]).
    #[must_use]
    pub fn frames_per_keyframe(self) -> u32 {
        self.frames_per_keyframe
    }

    /// Live-adjust the sim-thread wall-clock pace (C-6 is live-adjustable). Returns the updated model.
    ///
    /// This is a DISPLAY-ONLY adjustment (G-7): it changes only how fast the sim thread is paced, never
    /// the run-determining state — so two runs at different tick rates produce the byte-identical record
    /// (H-3a: wall-clock pace is not run-determining).
    #[must_use]
    pub fn with_tick_rate_ms(mut self, tick_rate_ms: u64) -> Self {
        self.tick_rate_ms = tick_rate_ms;
        self
    }

    /// Set the data-freshness throttle (C-7), CLAMPING to `>= 1` (the "must be > 0" invariant). Returns
    /// the updated model. Display-only (G-7): it gates only map-content freshness, never the run and
    /// never the paint loop (T-6).
    #[must_use]
    pub fn with_frame_every_ticks(mut self, frame_every_ticks: u32) -> Self {
        self.frame_every_ticks = frame_every_ticks.max(1);
        self
    }

    /// Whether `macro_tick` lands on a data-freshness snapshot boundary (C-7): `true` when the render
    /// model should adopt newly drained state at this tick. Always `true` when `frame_every_ticks == 1`.
    ///
    /// This is the DATA-FRESHNESS gate ONLY (T-6): it decides WHEN drained state is snapshotted into the
    /// render model — it NEVER gates the ~30fps paint loop (which redraws clock/cursor regardless of sim
    /// progress) and NEVER affects the run.
    #[must_use]
    pub fn is_snapshot_tick(self, macro_tick: u64) -> bool {
        // `frame_every_ticks` is clamped `>= 1` by every constructor/setter, so the divisor is never
        // zero. `is_multiple_of` is the clippy-preferred form (no manual modulo).
        macro_tick.is_multiple_of(u64::from(self.frame_every_ticks))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_run_sh_defaults() {
        let p = DisplayPacing::default();
        assert_eq!(p.tick_rate_ms(), DEFAULT_TICK_RATE_MS);
        assert_eq!(p.frame_every_ticks(), DEFAULT_FRAME_EVERY_TICKS);
        assert_eq!(p.frames_per_keyframe(), 1);
    }

    #[test]
    fn frame_every_ticks_clamps_to_at_least_one() {
        // C-7 "must be > 0": a 0 knob is clamped to 1 (never a divide-by-zero in the consumer).
        assert_eq!(DisplayPacing::new(50, 0, 1).frame_every_ticks(), 1);
        assert_eq!(
            DisplayPacing::default()
                .with_frame_every_ticks(0)
                .frame_every_ticks(),
            1
        );
        // A legitimate value is preserved verbatim.
        assert_eq!(DisplayPacing::new(50, 9, 1).frame_every_ticks(), 9);
    }

    #[test]
    fn frames_per_keyframe_clamps_to_at_least_one() {
        assert_eq!(DisplayPacing::new(50, 6, 0).frames_per_keyframe(), 1);
        assert_eq!(DisplayPacing::new(50, 6, 4).frames_per_keyframe(), 4);
    }

    #[test]
    fn tick_rate_adjust_is_display_only_and_preserves_other_cadences() {
        // C-6 live-adjust changes ONLY the wall-clock pace (G-7): frame-every and keyframe cadence are
        // untouched, so the data-freshness/keyframe behaviour — and thus the record — is unaffected.
        let base = DisplayPacing::new(50, 6, 3);
        let faster = base.with_tick_rate_ms(5);
        assert_eq!(faster.tick_rate_ms(), 5);
        assert_eq!(faster.tick_interval(), Duration::from_millis(5));
        assert_eq!(faster.frame_every_ticks(), base.frame_every_ticks());
        assert_eq!(faster.frames_per_keyframe(), base.frames_per_keyframe());
        // tick_rate_ms == 0 is a legitimate "as fast as possible" pace (no clamp, never divides).
        assert_eq!(base.with_tick_rate_ms(0).tick_interval(), Duration::ZERO);
    }

    #[test]
    fn snapshot_tick_gates_on_frame_every() {
        let p = DisplayPacing::new(50, 3, 1);
        assert!(p.is_snapshot_tick(0));
        assert!(!p.is_snapshot_tick(1));
        assert!(!p.is_snapshot_tick(2));
        assert!(p.is_snapshot_tick(3));
        // frame_every == 1 ⇒ every tick is a snapshot tick.
        let every = DisplayPacing::new(50, 1, 1);
        assert!(every.is_snapshot_tick(7));
    }
}
