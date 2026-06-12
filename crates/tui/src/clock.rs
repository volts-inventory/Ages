//! `clock` — the display CLOCK model (REQUIREMENTS-TUI.md §2 C-17, §14 D-4(b), §11 N-1(b), §14 H-4).
//!
//! The clock is a PURE, DISPLAY-ONLY view (G-7 / D-3) over the mirrored feed: it reads the latest
//! keyframe's sim-time (`macro_tick` / sim-year) and the COMMITTED epoch class string the feed carries
//! — both read VERBATIM from [`crate::mirror::MirrorState`] (C-17: the epoch class is the feed's
//! committed value, NEVER a renderer classification). It formats the tab-bar clock row and tracks the
//! D-4(b) non-monotonic-timestamp rule.
//!
//! # Monotonic clamp (D-4(b) / N-1(b))
//!
//! The displayed clock is treated as MONOTONIC. A FORWARD timestamp ADVANCES the clock (a forward gap is
//! a normal large leap — C-17, not an error). A BACKWARD or DUPLICATE timestamp is CLAMPED — the clock
//! HOLDS its last value (never advances backward) and surfaces a one-line "non-monotonic timestamp,
//! clamped" note (D-4(b)). The log keeps its RAW feed-timestamp prefix even when that disagrees with the
//! clamped clock — that disagreement is the DEFINED behavior for non-monotonic input, not a bug
//! (N-1(b)); this module owns ONLY the clock value + the note, never the log's prefixes.
//!
//! # Clock stop at a terminal beat (H-4)
//!
//! Once the feed reaches a terminal beat the watcher STOPS the clock (H-4): the loop reads
//! [`crate::lifecycle::clock_running`] and simply stops feeding new ticks here, so the clock holds its
//! last advanced value while the last good frame stays painted. This module is the value holder; the
//! STOP policy lives in `crate::lifecycle` and is applied by the loop (it never calls [`Clock::advance_to`]
//! once the run is terminal).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (C-17, D-4(b), N-1(b), H-4); a
//! module-scoped allow is cleaner than backticking every token (mirrors the M8 siblings).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod clock;` declaration).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use crate::mirror::MirrorState;

/// The DISPLAY clock model (C-17 / D-4(b)) — a pure, deterministic holder of the monotonic sim-year +
/// the committed epoch class, plus the D-4(b) non-monotonic note.
///
/// Construct with [`Clock::new`] and drive it from the mirror each frame via [`Clock::sync_from_mirror`]
/// (the loop's per-frame hook), or feed raw values with [`Clock::advance_to`] (the unit-test / lower-level
/// entry). The clock NEVER advances backward (the D-4(b) clamp); a backward/duplicate timestamp HOLDS the
/// value and records the [`Clock::non_monotonic`] note.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Clock {
    /// The current displayed sim-year (the latest ADVANCED keyframe `macro_tick`, C-17). Monotonic — it
    /// only ever increases (or holds, on the D-4(b) clamp). Starts at `0` (the pre-first-keyframe state).
    year: u64,
    /// The committed epoch class string, read VERBATIM from the latest keyframe (C-17 — never a renderer
    /// classification). Held even across a clamp (the epoch is the feed's committed value). Empty before
    /// any keyframe (the D-4(e) header-only state).
    epoch: String,
    /// Whether the MOST RECENT sync/advance was a non-monotonic (backward or duplicate) timestamp that was
    /// CLAMPED (D-4(b)). The loop surfaces the [`Clock::note`] when this is set. A subsequent FORWARD tick
    /// clears it (the clock resumed advancing).
    clamped: bool,
}

/// The one-line note surfaced when a non-monotonic (backward / duplicate) timestamp was clamped (D-4(b)).
pub const NON_MONOTONIC_NOTE: &str = "non-monotonic timestamp, clamped";

impl Clock {
    /// A fresh clock at the pre-first-keyframe state: year `0`, empty epoch, no clamp note (C-17 / D-4(e)).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The current displayed sim-year (the latest advanced `macro_tick`, C-17). Monotonic.
    #[must_use]
    pub fn year(&self) -> u64 {
        self.year
    }

    /// The committed epoch class string, read VERBATIM from the latest keyframe (C-17). Empty before any
    /// keyframe.
    #[must_use]
    pub fn epoch(&self) -> &str {
        &self.epoch
    }

    /// `true` when the most recent advance was a CLAMPED non-monotonic timestamp (D-4(b)) — the loop pins
    /// the [`Clock::note`] in this case.
    #[must_use]
    pub fn is_clamped(&self) -> bool {
        self.clamped
    }

    /// The D-4(b) one-line note to surface when [`Clock::is_clamped`] — `Some(NON_MONOTONIC_NOTE)` after a
    /// backward/duplicate timestamp was held, `None` while the clock is advancing normally.
    #[must_use]
    pub fn note(&self) -> Option<&'static str> {
        if self.clamped {
            Some(NON_MONOTONIC_NOTE)
        } else {
            None
        }
    }

    /// Advance the clock to a fresh `(tick, epoch)` from a keyframe, applying the D-4(b) monotonic clamp.
    ///
    /// - a STRICTLY FORWARD `tick` (`> year`) ADVANCES the clock (a forward gap is a normal large leap,
    ///   C-17) and clears the clamp note; the epoch is adopted VERBATIM (C-17);
    /// - a BACKWARD or DUPLICATE `tick` (`<= year`) is CLAMPED: the year HOLDS, the clamp note is SET
    ///   (D-4(b)). The epoch is STILL adopted verbatim — the committed epoch class is the feed's value
    ///   regardless of the timestamp ordering, and an out-of-order keyframe can legitimately carry a fresh
    ///   committed epoch; only the YEAR is held.
    ///
    /// Returns `true` when the year ADVANCED, `false` when it was clamped — so the loop can force the K-3
    /// immediate re-render on a real advance while still redrawing the note on a clamp.
    pub fn advance_to(&mut self, tick: u64, epoch: &str) -> bool {
        // The committed epoch class is read verbatim either way (C-17) — it is the feed's value, never a
        // renderer classification.
        if self.epoch != epoch {
            self.epoch.clear();
            self.epoch.push_str(epoch);
        }
        if tick > self.year {
            self.year = tick;
            self.clamped = false;
            true
        } else {
            // D-4(b): a backward / duplicate timestamp is CLAMPED — the clock HOLDS, never advances.
            self.clamped = true;
            false
        }
    }

    /// Sync the clock from the mirror's latest committed keyframe (the loop's per-frame hook, C-17). Reads
    /// the mirror's `keyframe_macro_tick` + `keyframe_epoch` VERBATIM and applies the D-4(b) clamp via
    /// [`Clock::advance_to`]. Read-only over the mirror (G-1 / D-3). Returns `true` if the clock advanced.
    ///
    /// Before any keyframe the mirror reports tick `0` / empty epoch; syncing from that is a no-op advance
    /// (year already `0`), which is the correct D-4(e) header-only state — the clock simply stays at `0`.
    pub fn sync_from_mirror(&mut self, mirror: &MirrorState) -> bool {
        self.advance_to(mirror.keyframe_macro_tick(), mirror.keyframe_epoch())
    }

    /// Format the CLOCK ROW for the tab bar (C-17): `year ‹Y›  ‹epoch class›`, with the committed epoch
    /// read verbatim. Before any keyframe the epoch is empty, so only the year shows. The caller composes
    /// this with the tab labels into the single tab-bar/clock row (L-4 / C-17).
    #[must_use]
    pub fn row(&self) -> String {
        if self.epoch.is_empty() {
            format!("year {}", self.year)
        } else {
            format!("year {}  {}", self.year, self.epoch)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn new_clock_is_pre_first_keyframe() {
        // C-17 / D-4(e): a fresh clock is year 0, empty epoch, no clamp note.
        let c = Clock::new();
        assert_eq!(c.year(), 0);
        assert_eq!(c.epoch(), "");
        assert!(!c.is_clamped());
        assert_eq!(c.note(), None);
        assert_eq!(c.row(), "year 0");
    }

    #[test]
    fn forward_timestamp_advances_and_adopts_epoch_verbatim() {
        // C-17: a strictly forward tick advances; the epoch class is read VERBATIM.
        let mut c = Clock::new();
        assert!(c.advance_to(42, "Biospheric"), "forward tick advances");
        assert_eq!(c.year(), 42);
        assert_eq!(c.epoch(), "Biospheric");
        assert!(!c.is_clamped());
        assert_eq!(c.row(), "year 42  Biospheric");
        // A forward GAP is a normal large leap (C-17), not an error.
        assert!(c.advance_to(10_000, "Civilizational"));
        assert_eq!(c.year(), 10_000);
        assert_eq!(c.epoch(), "Civilizational");
    }

    #[test]
    fn backward_timestamp_clamps_and_notes_d4b() {
        // D-4(b): a BACKWARD timestamp CLAMPS — the clock HOLDS its last value and surfaces the note.
        let mut c = Clock::new();
        c.advance_to(100, "Biospheric");
        let advanced = c.advance_to(50, "Biospheric");
        assert!(!advanced, "a backward tick must not advance");
        assert_eq!(c.year(), 100, "the clock holds (never advances backward)");
        assert!(c.is_clamped());
        assert_eq!(c.note(), Some(NON_MONOTONIC_NOTE));
    }

    #[test]
    fn duplicate_timestamp_clamps_and_notes_d4b() {
        // D-4(b): a DUPLICATE timestamp is also non-monotonic — it clamps (holds) + notes.
        let mut c = Clock::new();
        c.advance_to(100, "Biospheric");
        let advanced = c.advance_to(100, "Biospheric");
        assert!(!advanced, "a duplicate tick must not advance");
        assert_eq!(c.year(), 100);
        assert!(c.is_clamped());
        assert_eq!(c.note(), Some(NON_MONOTONIC_NOTE));
    }

    #[test]
    fn a_forward_tick_after_a_clamp_clears_the_note() {
        // The clamp note is transient: once the clock resumes advancing it clears (D-4(b)).
        let mut c = Clock::new();
        c.advance_to(100, "Biospheric");
        c.advance_to(50, "Biospheric"); // clamp
        assert!(c.is_clamped());
        assert!(c.advance_to(150, "Civilizational"), "resumes advancing");
        assert_eq!(c.year(), 150);
        assert!(!c.is_clamped(), "the clamp note clears on a real advance");
        assert_eq!(c.note(), None);
    }

    #[test]
    fn an_out_of_order_keyframe_still_adopts_its_committed_epoch_verbatim() {
        // C-17: the committed epoch class is the feed's value regardless of timestamp ordering. Only the
        // YEAR is held on a clamp; the epoch is still read verbatim from the (out-of-order) keyframe.
        let mut c = Clock::new();
        c.advance_to(100, "Biospheric");
        c.advance_to(50, "Civilizational"); // backward tick, fresh committed epoch
        assert_eq!(c.year(), 100, "year held");
        assert_eq!(c.epoch(), "Civilizational", "epoch adopted verbatim");
        assert!(c.is_clamped());
    }

    #[test]
    fn row_omits_epoch_before_the_first_keyframe() {
        let c = Clock::new();
        assert_eq!(
            c.row(),
            "year 0",
            "no epoch shown before the first keyframe"
        );
    }
}
