//! `narrator` — the Rust prose NARRATOR (M8.8 — REQUIREMENTS-TUI.md §11 N-1..N-12, §2 C-14/C-15, §13).
//!
//! The narrator turns the event feed into human-readable PROSE (N-1), in two modes that share the ONE
//! canonical tellings renderer (N-10) AND the ONE shared narrator emitter ([`render::emit_narration`]) —
//! so there is exactly one prose ruleset for streaming and replay, byte-identical by construction (N-3a):
//!
//! - LIVE STREAMING ([`stream`], C-14 / N-2): drive a real run through the kernel↔UI seam
//!   ([`crate::seam::spawn_kernel`]) with a LOSSLESS `--out` tap, fold the EXACT byte sequence the record
//!   stores (never the lossy UI channel, T-3), and narrate it to an `impl Write` (stdout), INSTEAD of the
//!   dashboard, via [`render::emit_narration`].
//! - REPLAY ([`replay`], C-15 / N-3): SKIP the sim entirely and re-render prose from a stored
//!   record / NDJSON feed via the SAME [`render::emit_narration`] — never a re-run (so there is no
//!   FP-chaos; N-3 / N-8 determinism).
//!
//! # The canonical narrator prose form (the §11 / §13 reading)
//!
//! The canonical narrator prose is the INCREMENTAL, event-driven feed-order stream
//! ([`ages_tellings::live::render_live_from_record`] over the record's events in feed order) — NOT the
//! whole-record tale ([`ages_tellings::prose::render_prose`], the §13 R-1 POST-RUN REPORT, a separate
//! artifact from the live narrator). N-2 streams prose LIVE during the run event-by-event; N-3a requires
//! streaming and replay to select the identical token at the identical beat in feed order; §13 R-1
//! separates the report tale from the narrator. So BOTH modes drive the ONE incremental renderer over the
//! SAME [`ages_tellings::feed_read::RecordView`] (events in feed order) — see [`render`].
//!
//! # The N-1..N-12 mapping (how this module satisfies the narrator spec)
//!
//! - N-1 (feed → prose): both modes render via the ONE incremental renderer
//!   [`ages_tellings::live::render_live_from_record`] (driven by [`render::emit_narration`]). The narrator
//!   authors NO prose grammar of its own.
//! - N-2 (streaming): [`stream::narrate_stream`] narrates the run live over a LOSSLESS `--out` tap (C-14).
//! - N-3 / N-3a (replay byte-identity): [`replay::narrate_replay`] re-renders from the stored record via
//!   the SAME [`render::emit_narration`] over the SAME RecordView shape (events in feed order) the stream
//!   drives — so streaming and replay are BYTE-IDENTICAL by construction; the after-the-fact archetype
//!   labels (N-9a) resolve through the SAME [`ages_tellings::labels::archetype_label_text`] at the same
//!   beat, and the continuous keyframe / frame counters advance identically.
//! - N-4 (consistent naming) / N-9 / N-9a (verbatim categories + the development-character label): every
//!   label / band / mode string is surfaced VERBATIM from the feed via the tellings renderers — the
//!   narrator NEVER re-classifies (it is a renderer-side view, N-10).
//! - N-6 (quiet on per-tick noise): the cadence narrates only keyframes + beats + the terminal — never
//!   per-tick snapshots (the feed already drops per-tick noise; the streaming cadence keys on keyframes).
//! - N-8 (determinism): both modes are pure functions of the feed bytes through the deterministic tellings
//!   renderers (no clock / RNG / `HashMap` on the render path), so the same record narrates identically.
//! - N-10 (one canonical ruleset): BOTH modes route through the SAME `ages_tellings` renderers — there is
//!   no second prose grammar here (G-2: no LLM / network — all prose from the templated renderer).
//! - N-11 (formatting convention): the number formatting is the tellings renderers' own (`fmt_f64` etc.) —
//!   the narrator adds none of its own, so both modes format identically.
//!
//! # F-1 (the non-terminal stdout dump) reference
//!
//! When stdout is not a terminal (pipe / CI / file), the dashboard falls back to a human-readable dump
//! (F-1). The C-14 narration stream IS that human-readable prose form — it is the prose projection of the
//! same feed, written to stdout, with no tty interaction. A caller selecting `--narration` requests this
//! prose stream explicitly; a caller that merely PIPED the dashboard would get the F-1 fallback. Both are
//! human-readable projections of the one shared feed; this module owns the C-14/C-15 prose form.
//!
//! # G-2 firewall (no network / no LLM)
//!
//! All prose is produced by the templated `ages_tellings` renderers — there is NO LLM and NO network on
//! any path here (G-2). The narrator is a renderer-side VIEW over the feed: it drives the kernel (live) or
//! reads a stored record (replay) and projects prose; it authors no kernel fact and moves no conserved
//! quantity.
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon (N-1..N-12, C-14/C-15, F-1, G-2);
//! a module-scoped allow is cleaner than backticking every token (mirrors `crates/tui/src/lib.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds the
// `pub mod narrator;` declaration; THIS module owns its own `stream` / `replay` children).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

// The narrator owns these CHILD modules (children of `narrator`, which this task owns). `render` is the
// ONE SHARED prose emitter both modes drive (the N-3a byte-identity fix — see `render.rs`).
pub mod render;
pub mod replay;
pub mod stream;

use ages_cli::ConstantsProfile;

pub use replay::{narrate_replay, NarratorError};
pub use stream::narrate_stream;

/// DISPLAY-ONLY narrator configuration (G-7) — knobs that shape the PRESENTATION cadence of the prose,
/// never the run-determining state or the world.
///
/// Every field here is display-only (G-7): mutating it changes only the prose cadence / how the streaming
/// window is bounded, never the seed, the run constants, or any committed fact. The kernel never reads
/// this type — it lives entirely on the consumer (narrator) side of the seam (H-1), exactly like
/// [`crate::pace::DisplayPacing`]. A pure value type: construct it, read it; the narrator consumes the
/// values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NarratorConfig {
    /// The keyframe presentation cadence — how many display frames a keyframe anchor is held for when the
    /// streaming path renders a keyframe's prose (mirrors [`ages_tellings::live::LivePacing`]). Held
    /// clamped to `>= 1` by [`NarratorConfig::frames_per_keyframe`]. Display-only (G-7).
    frames_per_keyframe: u32,
    /// The bound on the streaming window's retained-event ring (the most-recent events kept in memory while
    /// the run streams — bounded-memory, mirrors [`crate::mirror::DEFAULT_EVENT_RING_CAPACITY`]). Held
    /// clamped to `>= 1` by [`NarratorConfig::event_ring_capacity`]. Display-only (G-7).
    event_ring_capacity: usize,
}

impl Default for NarratorConfig {
    /// The default narrator cadence: one display frame per keyframe anchor (the minimal, anchor-only
    /// prose cadence) and the mirror's default event-ring bound (bounded-memory streaming).
    fn default() -> Self {
        Self {
            frames_per_keyframe: 1,
            event_ring_capacity: crate::mirror::DEFAULT_EVENT_RING_CAPACITY,
        }
    }
}

impl NarratorConfig {
    /// Build a narrator config from explicit display-only knobs. Both are clamped to `>= 1` so the
    /// cadence / window are never degenerate (totality — NF-7).
    #[must_use]
    pub fn new(frames_per_keyframe: u32, event_ring_capacity: usize) -> Self {
        Self {
            frames_per_keyframe: frames_per_keyframe.max(1),
            event_ring_capacity: event_ring_capacity.max(1),
        }
    }

    /// The effective keyframe presentation cadence (clamped to `>= 1`). The committed FACTS a keyframe's
    /// prose surfaces are INDEPENDENT of this — it is the presentation cadence only (display-only, G-7).
    #[must_use]
    pub fn frames_per_keyframe(self) -> u32 {
        self.frames_per_keyframe.max(1)
    }

    /// The effective streaming-window event-ring bound (clamped to `>= 1`) — the bounded-memory cap on the
    /// retained-event ring while the run streams (display-only, G-7).
    #[must_use]
    pub fn event_ring_capacity(self) -> usize {
        self.event_ring_capacity.max(1)
    }

    /// The tellings live-view pacing this config maps to (the keyframe presentation cadence) — so the
    /// streaming path drives the ONE canonical [`ages_tellings::live`] renderer at the configured cadence
    /// (N-10). Display-only (G-7).
    #[must_use]
    pub fn live_pacing(self) -> ages_tellings::live::LivePacing {
        ages_tellings::live::LivePacing {
            frames_per_keyframe: self.frames_per_keyframe(),
        }
    }
}

/// Which narrator mode the entry point dispatches into — LIVE streaming (C-14) vs REPLAY (C-15).
///
/// This is the narrator's top-level dispatch selector: the CLI maps `--narration` to [`NarratorMode::Stream`]
/// and `--replay-narration <path>` to [`NarratorMode::Replay`]. Both modes render the SAME prose through
/// the ONE canonical tellings renderer (N-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NarratorMode {
    /// LIVE STREAMING (C-14 / N-2): drive a real run and stream prose to stdout INCREMENTALLY AS it
    /// progresses (prose appears LIVE as keyframes arrive, not render-at-end).
    ///
    /// `cells == None` uses the engine default cell count; `cap == None` runs CONTINUOUSLY (CONT-LOOP)
    /// until a STOP is requested — `cap == Some(n)` caps the run at `n` macro-steps (a bounded, terminating
    /// narration — the form a non-tty / test caller uses). The [`narrate`] dispatcher drives a `cap == None`
    /// run with a FRESH un-armed stop flag (so it would run until process exit); a caller that needs to
    /// stop a continuous run (a Ctrl-C handler / watchdog) calls [`narrate_stream`] DIRECTLY with its own
    /// shared `stop: Arc<AtomicBool>` and arms it to end the run cleanly (T-4).
    Stream {
        /// The single run seed.
        seed: u64,
        /// The grid cell count override (`None` = engine default).
        cells: Option<u32>,
        /// The macro-step cap (`None` = CONTINUOUS; `Some(n)` = a bounded run).
        cap: Option<u64>,
        /// The constants profile the run uses.
        profile: ConstantsProfile,
    },
    /// REPLAY (C-15 / N-3): re-render prose from a STORED record / NDJSON feed at `path`, skipping the sim.
    Replay {
        /// The path to the stored record / NDJSON feed to re-render.
        path: std::path::PathBuf,
    },
}

/// Dispatch the narrator: LIVE streaming (C-14) vs REPLAY (C-15), writing prose to `out`.
///
/// Both branches render the SAME prose through the ONE canonical `ages_tellings` renderers (N-10) — there
/// is no second grammar here. The `cfg` knobs are display-only (G-7) and shape only the presentation
/// cadence / streaming window, never the run.
///
/// # Errors
///
/// Returns a [`NarratorError`] if a replay file is missing / unreadable / malformed (C-15 — surfaced as a
/// returned error / banner, never a panic — D-4), or an I/O error if writing the prose to `out` fails. The
/// streaming branch's kernel faults are NOT errors here — they reach the prose as a terminal `RunAborted`
/// line (H-4), exactly as the dashboard surfaces them.
pub fn narrate<W: std::io::Write>(
    mode: &NarratorMode,
    cfg: NarratorConfig,
    out: &mut W,
) -> Result<(), NarratorError> {
    match mode {
        NarratorMode::Stream {
            seed,
            cells,
            cap,
            profile,
        } => {
            // Dispatch drives the stream with a FRESH un-armed stop flag (G-7 / T-4): a `cap == Some(n)`
            // run ends naturally; a `cap == None` run would run until process exit through this entry. A
            // caller that needs to STOP a continuous run holds its own `stop` and calls `narrate_stream`
            // directly (see `NarratorMode::Stream`). The flag is local so dispatch stays a pure value call.
            let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            narrate_stream(*seed, *cells, *cap, *profile, cfg, stop, out)
        }
        NarratorMode::Replay { path } => narrate_replay(path, cfg, out),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn config_clamps_display_only_knobs_to_at_least_one() {
        // Totality (NF-7): a 0 cadence / 0 window clamps to 1 (never degenerate).
        let cfg = NarratorConfig::new(0, 0);
        assert_eq!(cfg.frames_per_keyframe(), 1);
        assert_eq!(cfg.event_ring_capacity(), 1);
        // The default is the minimal anchor-only cadence + the mirror's default ring bound.
        let d = NarratorConfig::default();
        assert_eq!(d.frames_per_keyframe(), 1);
        assert_eq!(
            d.event_ring_capacity(),
            crate::mirror::DEFAULT_EVENT_RING_CAPACITY
        );
        // The live-pacing mapping carries the configured cadence (display-only).
        assert_eq!(
            NarratorConfig::new(5, 64).live_pacing(),
            ages_tellings::live::LivePacing {
                frames_per_keyframe: 5
            }
        );
    }

    #[test]
    fn dispatch_routes_replay_to_a_missing_file_error_not_a_panic() {
        // C-15 / D-4: a replay over a missing path returns an ERROR (never a panic).
        let mode = NarratorMode::Replay {
            path: std::path::PathBuf::from("/nonexistent/ages-narrator-test-missing.ndjson"),
        };
        let mut out: Vec<u8> = Vec::new();
        let err = narrate(&mode, NarratorConfig::default(), &mut out).unwrap_err();
        assert!(
            matches!(err, NarratorError::ReadFile { .. }),
            "a missing replay file surfaces a returned error: {err:?}"
        );
    }

    #[test]
    fn dispatch_routes_stream_into_bounded_prose() {
        // C-14 / N-2: dispatch into a tiny bounded streaming run; prose is emitted to the in-memory sink.
        let mode = NarratorMode::Stream {
            seed: 7,
            cells: Some(16),
            cap: Some(8),
            profile: ConstantsProfile::Default,
        };
        let mut out: Vec<u8> = Vec::new();
        narrate(&mode, NarratorConfig::default(), &mut out).expect("stream narration");
        assert!(!out.is_empty(), "a streamed run emits prose");
    }

    // =================================================================================================
    // THE ACCEPTANCE PROOF (N-3 / N-3a): the CROSS-MODE BYTE-EQUALITY test.
    //
    // Drive a small run for seed S (a few cells, capped steps) two ways:
    //   (a) STREAMING — `narrate_stream` drives the run live and narrates the LOSSLESS record;
    //   (b) REPLAY — `narrate_replay` over the SAME run's stored record bytes (`ages_cli::run_to_bytes`,
    //       the same seed / cells / steps / profile, via the edge's ONE shared projection — H-2).
    // Assert the streamed prose == the replayed prose, BYTE-IDENTICAL.
    //
    // This FAILED before the unification (streaming rendered the live-view frame grammar with resetting
    // counters; replay rendered the whole-record `render_prose` tale — two different grammars). It passes
    // now because BOTH modes drive the ONE shared `render::emit_narration` over the SAME RecordView shape
    // (events in feed order). The cap is the same macro-step count `spawn_kernel(cap)` and `run_to_bytes`
    // drive from genesis, so the streamed lossless record equals the `run_to_bytes` record (H-2).
    // =================================================================================================

    #[test]
    fn stream_and_replay_prose_are_byte_identical_for_the_same_run() {
        const SEED: u64 = 7;
        const CELLS: u32 = 16;
        const STEPS: u64 = 16;
        let cfg = NarratorConfig::default();

        // (a) STREAMING prose — drive the live run and narrate its LOSSLESS record (N-2).
        let mut stream_out: Vec<u8> = Vec::new();
        narrate(
            &NarratorMode::Stream {
                seed: SEED,
                cells: Some(CELLS),
                cap: Some(STEPS),
                profile: ConstantsProfile::Default,
            },
            cfg,
            &mut stream_out,
        )
        .expect("the streaming narration runs cleanly");
        let stream_prose = String::from_utf8(stream_out).expect("stream prose is utf8");

        // (b) REPLAY prose — store the SAME run's record (the edge's one shared projection — H-2), write
        // it to a temp file, and re-render via `narrate_replay` (the sim is skipped; C-15 / N-3).
        let record = ages_cli::run_to_bytes(
            SEED,
            Some(CELLS),
            STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("a real run produces a record");
        let mut path = std::env::temp_dir();
        path.push(format!(
            "ages-narrator-crossmode-{}.ndjson",
            std::process::id()
        ));
        std::fs::write(&path, &record).expect("write the temp record");
        let mut replay_out: Vec<u8> = Vec::new();
        let result = narrate(
            &NarratorMode::Replay { path: path.clone() },
            cfg,
            &mut replay_out,
        );
        let _ = std::fs::remove_file(&path);
        result.expect("the replay narration re-renders cleanly");
        let replay_prose = String::from_utf8(replay_out).expect("replay prose is utf8");

        // THE ACCEPTANCE ASSERTION (N-3a): the streamed and replayed prose are BYTE-IDENTICAL.
        assert_eq!(
            stream_prose, replay_prose,
            "streaming (N-2) and replay (N-3) MUST produce byte-identical prose for the same run (N-3a)"
        );
        // Sanity: the prose is the unified incremental form (the banner + the feed-order frame stream),
        // not the whole-record `render_prose` tale (the §13 R-1 report) and not empty.
        assert!(stream_prose.contains("=== narration"), "{stream_prose}");
        assert!(stream_prose.contains("keyframe 1"), "{stream_prose}");
        assert!(
            !stream_prose.contains("shaped a world"),
            "the narrator is the incremental stream, not the render_prose R-1 tale: {stream_prose}"
        );
    }
}
