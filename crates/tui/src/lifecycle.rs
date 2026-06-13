//! `lifecycle` — the quit / abort LIFECYCLE that sits between the thread seam (`crate::seam`) and the
//! (later) event loop (REQUIREMENTS-TUI.md §8 K-1/K-3, §1 T-4, §14 H-4/H-5, §10 F-1).
//!
//! This module owns the small, PURE policy that turns a terminal disposition into the right user-visible
//! behavior: a clean quit, the process exit code, the persistent abort banner, and the clock-stop /
//! keep-last-frame rule. It deliberately holds NO terminal IO, NO threading, and NO rendering — it is a
//! handful of pure functions plus a tiny [`Lifecycle`] holder over the seam's shared stop flag, so the
//! later INPUT-FOCUS / event-loop tasks can wire keybindings and the paint loop to it without re-deriving
//! the policy.
//!
//! # Quit (T-4 / K-1)
//!
//! [`request_quit`] (and the equivalent [`Lifecycle::request_quit`]) sets the seam's shared
//! `Arc<AtomicBool>` stop flag — the SAME flag [`crate::seam::KernelHandle::request_stop`] sets — so the
//! kernel reads it at the top of its next macro-step and ends the run with a proper terminal `RunEnd`
//! beat (T-4). The clean-quit path is thus a single cooperative store; the actual keybinding
//! (`q` / `Ctrl-C` / `Ctrl-D` → quit, K-1; note Esc is NOT a quit key — it is cancel/disengage, K-9b)
//! is bound by the later INPUT-FOCUS task, which calls into here. Single-step (K-3 / H-5) changes only
//! WHEN the next committed step is taken, never WHAT it is, so it is NOT part of this stop-flag lifecycle
//! (it never sets the stop flag) — it is noted here only to mark the boundary.
//!
//! # Abort vs clean end, and the exit code (H-4 / T-4 / §10 F-1)
//!
//! The mirror folds the feed's terminal beat into a [`MirrorTerminal`] (read-only — H-4): a clean
//! `RunEnd` ⇒ [`MirrorTerminal::Ended`]; a faulting `RunAborted` ⇒ [`MirrorTerminal::Aborted`] carrying
//! the verbatim cause; and a still-live OR TRUNCATED stream (no terminal beat reached — the D-4(d) hard-
//! panic floor per H-4) stays [`MirrorTerminal::Running`]. [`exit_code`] maps that disposition onto a
//! process exit code: a clean end (or a user quit, which ends in `RunEnd`) ⇒ success; an abort ⇒ a
//! DISTINCT non-zero code (H-4 "the process exit code reflects the abort, as distinct from a clean
//! `RunEnd` exit"); a truncated/never-terminal stream ⇒ the D-4(d) "end of stream (partial record)"
//! non-zero floor. The SAME mapping applies on the §10 F-1 non-interactive path (stdout not a tty): a
//! piped / headless frame dump exits with the abort-vs-clean status just like the live watcher, so a CI
//! consumer sees the fault in `$?`.
//!
//! # Keep-last-frame / clock-stop (H-4)
//!
//! At a terminal beat the watcher STOPS the clock and KEEPS painting the last good frame plus the banner
//! (H-4, reusing the D-4(d) partial-record affordance). [`clock_running`] is the predicate the paint loop
//! reads — it is `false` once the disposition is terminal — and the doc-stated rule the loop honors is:
//! once `clock_running` is `false`, do not advance the sim-year/clock; keep painting the last adopted
//! frame and overlay the persistent banner from [`abort_banner`] / [`partial_record_banner`].
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors `crate::seam` / `crate::mirror`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod lifecycle;` declaration, L137/L274). MirrorTerminal is a CLOSED enum — matched
// exhaustively below, so every terminal case is handled without a fallthrough.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::mirror::MirrorTerminal;

/// The process exit code for a CLEAN end — a `RunEnd` terminal, or a user quit (which ends the run with a
/// proper `RunEnd`, T-4). The only success code. Matches the workspace convention (`ages_cli::EXIT_OK`)
/// so a TUI run and a headless CLI run agree on "0 means clean".
pub const EXIT_CLEAN: i32 = 0;

/// The process exit code for a NAMED kernel fault — a `RunAborted` terminal beat with a cause (H-4:
/// conservation-residual / admissibility-exhaustion / panic-unwind). Non-zero AND DISTINCT from
/// [`EXIT_PARTIAL_RECORD`] so a consumer can tell "the run faulted and told us why" (a terminal beat
/// reached us) apart from "the stream was truncated before any terminal beat" (the floor below). This is
/// the H-4 "exit code reflects the abort, as distinct from a clean `RunEnd` exit".
pub const EXIT_ABORTED: i32 = 2;

/// The process exit code for a TRUNCATED / non-terminal stream — no `RunEnd` AND no `RunAborted` beat was
/// ever read (the disposition is still [`MirrorTerminal::Running`]). This is the D-4(d) "end of stream
/// (partial record)" GUARANTEED-OBSERVABLE FLOOR (H-4 panic-unwind fallback: a hard panic can prevent the
/// terminal beat from being flushed). Non-zero so the run is NEVER silently treated as a clean end, and
/// distinct from [`EXIT_ABORTED`] so the truncation case is separable from the named-fault case.
pub const EXIT_PARTIAL_RECORD: i32 = 3;

/// The process exit code for a WEDGED kernel thread — the feed reached a clean `RunEnd` (or any other
/// disposition) but the kernel thread did NOT exit cleanly within the bounded join (T-4(4): "logs 'sim
/// thread did not exit cleanly' and exits non-zero"). This is OWNED by the join/teardown code, NOT the
/// [`MirrorTerminal`] disposition map (the enum cannot represent "terminal beat seen yet thread wedged"),
/// so it is applied via [`exit_code_with_join`]. Non-zero AND distinct from the named-fault / truncation
/// codes so a wedged-thread exit is separable from a clean end and from a kernel fault.
pub const EXIT_JOIN_TIMEOUT: i32 = 4;

/// Map a mirror terminal disposition (H-4) onto the process exit code (T-4 / H-4 / §10 F-1).
///
/// Exhaustive over the closed [`MirrorTerminal`] enum:
/// - [`MirrorTerminal::Ended`] ⇒ [`EXIT_CLEAN`] (a clean `RunEnd`, or a user quit that ended in one);
/// - [`MirrorTerminal::Aborted`] ⇒ [`EXIT_ABORTED`] (a named fault — distinct non-zero, H-4);
/// - [`MirrorTerminal::Running`] ⇒ [`EXIT_PARTIAL_RECORD`] (no terminal beat seen — the D-4(d)
///   truncation floor; e.g. a hard panic-unwind that prevented the `RunAborted` flush, H-4).
///
/// This maps the DISPOSITION only. The T-4(4) "kernel thread wedged past the bounded join" outcome is a
/// SEPARATE axis (the feed can be cleanly `Ended` yet the thread still wedge), handled by
/// [`exit_code_with_join`]; do NOT infer a clean exit from a clean disposition without also checking the
/// join. The SAME mapping is used on the live path and the §10 F-1 non-interactive dump.
#[must_use]
pub fn exit_code(terminal: &MirrorTerminal) -> i32 {
    match terminal {
        MirrorTerminal::Ended => EXIT_CLEAN,
        MirrorTerminal::Aborted { .. } => EXIT_ABORTED,
        MirrorTerminal::Running => EXIT_PARTIAL_RECORD,
    }
}

/// The process exit code accounting for BOTH the feed disposition AND the kernel-thread join (T-4).
///
/// `join_clean` is whether the kernel thread exited cleanly within the bounded join. A NON-clean join is
/// the T-4(4) "sim thread did not exit cleanly" case and yields [`EXIT_JOIN_TIMEOUT`] regardless of the
/// disposition — a clean `RunEnd` feed with a WEDGED thread must STILL exit non-zero. When the join IS
/// clean this is exactly [`exit_code`]. The event loop / non-interactive dump calls THIS at teardown (it
/// knows the join outcome); [`exit_code`] alone is the disposition-only view.
#[must_use]
pub fn exit_code_with_join(terminal: &MirrorTerminal, join_clean: bool) -> i32 {
    if join_clean {
        exit_code(terminal)
    } else {
        EXIT_JOIN_TIMEOUT
    }
}

/// The same disposition→exit mapping as [`exit_code`], but as a [`std::process::ExitCode`] for a `main`
/// that returns one directly (mirrors `ages_cli::main`'s `ExitCode::from(u8)` shape). The three codes
/// (0 / 2 / 3) are all small and in-range, so the `u8` conversion is exact (no truncation possible).
#[must_use]
pub fn exit_status(terminal: &MirrorTerminal) -> std::process::ExitCode {
    // `exit_code` only ever yields 0 / 2 / 3 (all valid `u8`); `unwrap_or` keeps this total (D-4 / NF-7)
    // without an `unwrap`, defaulting to the partial-record floor on the impossible out-of-range value.
    let code = exit_code(terminal);
    let byte = u8::try_from(code).unwrap_or(EXIT_PARTIAL_RECORD_U8);
    std::process::ExitCode::from(byte)
}

/// The `u8` form of [`EXIT_PARTIAL_RECORD`] — the in-range default for the (impossible) out-of-range
/// branch in [`exit_status`], kept as a const so the floor value lives in one place. A direct `u8`
/// literal (not an `i32 as u8` cast) so clippy's pedantic `cast_possible_truncation` has nothing to fire
/// on; a debug assert ties it to the `i32` const.
const EXIT_PARTIAL_RECORD_U8: u8 = 3;
// Keep the two forms in lock-step: a compile-time check that the `u8` floor equals the `i32` floor.
// `as` (not `i32::from`) because `From::from` is not yet const-stable; the widening `u8 -> i32` is
// lossless so this can never misfire.
#[allow(clippy::cast_lossless)]
const _: () = assert!(EXIT_PARTIAL_RECORD_U8 as i32 == EXIT_PARTIAL_RECORD);

/// `true` while the sim clock should keep ADVANCING — i.e. the run is still live (no terminal beat). Once
/// the disposition is terminal (`Ended` or `Aborted`) this is `false` and the paint loop STOPS the clock
/// (H-4): it keeps painting the LAST GOOD FRAME and overlays the persistent banner, but never advances
/// the sim-year past the terminal beat. This is the predicate form of [`MirrorState::is_terminal`]'s
/// negation, placed here so the lifecycle owns the clock-stop policy the loop honors.
///
/// [`MirrorState::is_terminal`]: crate::mirror::MirrorState::is_terminal
#[must_use]
pub fn clock_running(terminal: &MirrorTerminal) -> bool {
    matches!(terminal, MirrorTerminal::Running)
}

/// Build the PERSISTENT abort banner (H-4): `run aborted: ‹cause› at year ‹Y›`.
///
/// `cause` is the verbatim abort-cause tag the mirror folded from the `RunAborted` beat (e.g.
/// `"ConservationResidual"` / `"AdmissibilityExhausted"` / `"PanicUnwind"`). `year` is the sim-year /
/// clock value the caller reads from the mirror's latest keyframe (passed in so this stays a pure string
/// builder with no mirror coupling — the loop reads the clock and hands it here). The banner is the one
/// the watcher pins after the terminal beat (H-4): the clock is stopped, the last good frame stays
/// painted, and this line is overlaid so the consumer learns WHY the run ended rather than seeing it
/// merely stop.
#[must_use]
pub fn abort_banner(cause: &str, year: u64) -> String {
    format!("run aborted: {cause} at year {year}")
}

/// Build the D-4(d) "end of stream (partial record)" banner — the TRUNCATION floor for the case where NO
/// terminal beat reached the consumer (the H-4 panic-unwind fallback: a hard panic prevented the
/// `RunAborted` flush, so the mirror stays [`MirrorTerminal::Running`]). The watcher pins this persistent
/// line over the last available frame and exits with [`EXIT_PARTIAL_RECORD`], so a truncated run is never
/// silently treated as a clean end. The `year` is the last keyframe's sim-year the consumer reached.
#[must_use]
pub fn partial_record_banner(year: u64) -> String {
    format!("end of stream (partial record) at year {year}")
}

/// Build the persistent terminal banner appropriate for a disposition (H-4), or `None` for a clean end
/// (which needs no persistent fault banner). A convenience over [`abort_banner`] /
/// [`partial_record_banner`] for the loop that just wants "the banner to pin, if any":
/// - [`MirrorTerminal::Aborted`] ⇒ the H-4 abort banner with the verbatim cause + `year`;
/// - [`MirrorTerminal::Running`] (terminal-but-truncated, at end of stream) ⇒ the D-4(d) partial-record
///   banner with `year`;
/// - [`MirrorTerminal::Ended`] ⇒ `None` (a clean `RunEnd`/quit shows no fault banner).
///
/// NOTE: a `Running` disposition only warrants the partial-record banner once the STREAM HAS ENDED (the
/// drain is complete with no terminal beat); a still-live run is also `Running` but mid-flight — the
/// caller pins this banner only at end-of-stream, not on every poll.
#[must_use]
pub fn terminal_banner(terminal: &MirrorTerminal, year: u64) -> Option<String> {
    match terminal {
        MirrorTerminal::Ended => None,
        MirrorTerminal::Aborted { cause } => Some(abort_banner(cause, year)),
        MirrorTerminal::Running => Some(partial_record_banner(year)),
    }
}

/// Request a CLEAN QUIT (T-4 / K-1): set the seam's shared cooperative `stop` flag so the kernel reads it
/// at the top of its next macro-step and ends the run with a proper terminal `RunEnd` beat.
///
/// This is the function the later INPUT-FOCUS task binds `q` / `Ctrl-C` / `Ctrl-D` to (K-1; Esc is NOT a
/// quit key — it is cancel/disengage, K-9b). It is the SAME shared flag
/// [`crate::seam::KernelHandle::request_stop`] sets (obtain a clone via
/// [`crate::seam::KernelHandle::stop_flag`]); setting it from the UI thread is a single relaxed store —
/// idempotent (a second quit request is a no-op) and side-effect-minimal (no IO, no join here; the loop
/// drains-and-joins per the T-4 protocol after observing the channel close).
pub fn request_quit(stop: &Arc<AtomicBool>) {
    stop.store(true, Ordering::Relaxed);
}

/// `true` if a clean quit has been requested on this shared stop flag — the UI-side read of the
/// cooperative quit bit (so the paint/input loop can reflect "quitting…" while it drains-and-joins per
/// T-4). A relaxed load mirroring [`request_quit`]'s relaxed store.
#[must_use]
pub fn quit_requested(stop: &Arc<AtomicBool>) -> bool {
    stop.load(Ordering::Relaxed)
}

/// A tiny holder over the seam's shared cooperative stop flag — the UI-side quit handle (T-4 / K-1).
///
/// Construct it from the flag the seam exposes (`KernelHandle::stop_flag`) so the event loop can call
/// [`Lifecycle::request_quit`] on a key event without threading the raw `Arc<AtomicBool>` through every
/// layer. It holds ONLY the shared flag — no terminal IO, no kernel handle — keeping the quit path pure
/// and side-effect-minimal (the flag is the one bit of shared state).
#[derive(Clone, Debug)]
pub struct Lifecycle {
    /// The shared cooperative stop flag (the SAME `Arc<AtomicBool>` the seam's `KernelHandle` holds);
    /// setting it requests a clean stop on the next tick boundary (T-4).
    stop: Arc<AtomicBool>,
}

impl Lifecycle {
    /// Build the quit handle over the seam's shared stop flag (clone it from
    /// `KernelHandle::stop_flag`). The flag is shared, so the UI thread and the kernel thread observe the
    /// same quit bit.
    #[must_use]
    pub fn new(stop: Arc<AtomicBool>) -> Self {
        Self { stop }
    }

    /// Request a clean quit (T-4 / K-1) — sets the shared stop flag (see the free [`request_quit`]).
    /// Idempotent and side-effect-minimal (a single relaxed store; no IO, no join).
    pub fn request_quit(&self) {
        request_quit(&self.stop);
    }

    /// `true` if a clean quit has been requested (see [`quit_requested`]) — the loop's "quitting…" read.
    #[must_use]
    pub fn quit_requested(&self) -> bool {
        quit_requested(&self.stop)
    }

    /// A clone of the shared stop flag — to hand to another thread / a signal handler that should also be
    /// able to request the quit (mirrors `KernelHandle::stop_flag`).
    #[must_use]
    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.stop)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn exit_code_maps_clean_end_to_success() {
        // T-4: a clean RunEnd (and a user quit, which ends in RunEnd) ⇒ success (0).
        assert_eq!(exit_code(&MirrorTerminal::Ended), EXIT_CLEAN);
        assert_eq!(EXIT_CLEAN, 0);
    }

    #[test]
    fn exit_code_maps_abort_to_distinct_nonzero() {
        // H-4: a named RunAborted ⇒ non-zero, AND distinct from the truncation floor.
        let code = exit_code(&MirrorTerminal::Aborted {
            cause: "ConservationResidual".to_string(),
        });
        assert_ne!(code, EXIT_CLEAN, "an abort is never a clean exit");
        assert_eq!(code, EXIT_ABORTED);
        assert_ne!(
            EXIT_ABORTED, EXIT_PARTIAL_RECORD,
            "abort and truncation must be separable exit codes"
        );
    }

    #[test]
    fn exit_code_maps_running_to_partial_record_floor() {
        // D-4(d) / H-4 panic-unwind fallback: no terminal beat seen ⇒ the non-zero truncation floor.
        let code = exit_code(&MirrorTerminal::Running);
        assert_ne!(code, EXIT_CLEAN, "a truncated stream is never a clean exit");
        assert_eq!(code, EXIT_PARTIAL_RECORD);
    }

    #[test]
    fn exit_code_with_join_forces_nonzero_on_a_wedged_thread_even_when_clean() {
        // T-4(4): a clean `RunEnd` feed but a kernel thread that did NOT exit cleanly must STILL be
        // non-zero — the wedged-join axis overrides the clean disposition.
        let clean = exit_code_with_join(&MirrorTerminal::Ended, true);
        assert_eq!(
            clean, EXIT_CLEAN,
            "a clean disposition + clean join is success"
        );
        let wedged = exit_code_with_join(&MirrorTerminal::Ended, false);
        assert_eq!(wedged, EXIT_JOIN_TIMEOUT);
        assert_ne!(wedged, EXIT_CLEAN, "a wedged thread is never a clean exit");
        // A non-clean join overrides even a named abort (the thread wedged regardless of cause).
        assert_eq!(
            exit_code_with_join(
                &MirrorTerminal::Aborted {
                    cause: "x".to_string()
                },
                false
            ),
            EXIT_JOIN_TIMEOUT
        );
    }

    #[test]
    fn exit_status_matches_exit_code_bytes() {
        // The ExitCode form agrees with the i32 form for all three dispositions.
        for term in [
            MirrorTerminal::Ended,
            MirrorTerminal::Aborted {
                cause: "PanicUnwind".to_string(),
            },
            MirrorTerminal::Running,
        ] {
            let expected = u8::try_from(exit_code(&term)).expect("codes are in u8 range");
            assert_eq!(exit_status(&term), std::process::ExitCode::from(expected));
        }
    }

    #[test]
    fn clock_running_is_true_only_while_live() {
        assert!(clock_running(&MirrorTerminal::Running));
        assert!(!clock_running(&MirrorTerminal::Ended));
        assert!(!clock_running(&MirrorTerminal::Aborted {
            cause: "AdmissibilityExhausted".to_string()
        }));
    }

    #[test]
    fn abort_banner_formats_the_h4_string_with_cause_and_year() {
        // H-4: "run aborted: ‹cause› at year ‹Y›".
        assert_eq!(
            abort_banner("ConservationResidual", 12_345),
            "run aborted: ConservationResidual at year 12345"
        );
    }

    #[test]
    fn partial_record_banner_formats_the_d4d_floor_string() {
        assert_eq!(
            partial_record_banner(900),
            "end of stream (partial record) at year 900"
        );
    }

    #[test]
    fn terminal_banner_picks_the_right_persistent_line() {
        assert_eq!(terminal_banner(&MirrorTerminal::Ended, 5), None);
        assert_eq!(
            terminal_banner(
                &MirrorTerminal::Aborted {
                    cause: "PanicUnwind".to_string()
                },
                42
            ),
            Some("run aborted: PanicUnwind at year 42".to_string())
        );
        assert_eq!(
            terminal_banner(&MirrorTerminal::Running, 7),
            Some("end of stream (partial record) at year 7".to_string())
        );
    }

    #[test]
    fn request_quit_sets_the_shared_stop_flag() {
        // T-4 / K-1: a quit request is a single cooperative store on the shared flag.
        let stop = Arc::new(AtomicBool::new(false));
        assert!(!quit_requested(&stop));
        request_quit(&stop);
        assert!(stop.load(Ordering::Relaxed));
        assert!(quit_requested(&stop));
        // Idempotent: a second request leaves it set (no toggle).
        request_quit(&stop);
        assert!(quit_requested(&stop));
    }

    #[test]
    fn lifecycle_holder_requests_quit_on_the_shared_flag() {
        // The Lifecycle holder sets the SAME shared flag a clone observes (the kernel-thread view).
        let stop = Arc::new(AtomicBool::new(false));
        let kernel_view = Arc::clone(&stop);
        let lifecycle = Lifecycle::new(stop);
        assert!(!lifecycle.quit_requested());
        lifecycle.request_quit();
        assert!(lifecycle.quit_requested());
        // The clone the seam handed the kernel thread sees the same bit (shared Arc).
        assert!(kernel_view.load(Ordering::Relaxed));
        // `stop_flag` hands out another clone that also observes the set bit.
        assert!(lifecycle.stop_flag().load(Ordering::Relaxed));
    }
}
