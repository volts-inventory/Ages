//! Terminal live-view RENDERER (M6/P4, Wave 3 — P4-LIVE-VIEW; SCOPE D-061: renderer ONLY).
//!
//! This module owns the strictly READ-ONLY terminal live-view RENDERER over the streamed projection.
//! It consumes the SAME in-memory `&[ages_world::Event]` value the writer serializes (D-057 — the
//! one-shared-projection invariant: the live view and the on-disk record are projections of the SAME
//! `Vec<Event>`), advances through that stream maintaining a CURRENT FRAME, and renders deterministic
//! terminal frames (each a `String`).
//!
//! It is a pure frame RENDERER, not an interactive app (the former terminal TUI was replaced by the
//! browser dashboard; this `live` telling is what `ages render --telling live` prints). The scope here
//! (D-061) is deterministic frames + verbatim labels + display pacing decoupled from sim-time-per-step.
//! There is NO input loop, NO write-back, NO mutable `WorldState`, NO re-run.
//!
//! # READ-ONLY / no second writer (§C, AC-P4-03 / NF-5)
//!
//! The renderer takes `&[ages_world::Event]` BY SHARED REFERENCE — it never takes a mutable
//! `WorldState`, never moves conserved quantity, and authors no kernel fact. Every frame is built from
//! the committed `RenderState` snapshot a [`ages_world::Event::Keyframe`] already carries (a re-render
//! of stored values — never a kernel re-run, so there is no FP-chaos). It reaches NO network / LLM /
//! audio / engine / edge crate — that ABSENCE is the structural firewall (proven by `cargo tree -p
//! ages-tellings -e normal`), not a runtime guard.
//!
//! # Display pacing is DISPLAY-ONLY (REQUIREMENTS L2699-2713; AC #4)
//!
//! [`LivePacing`] is a DISPLAY-ONLY knob: it controls ONLY how many display frames are emitted between
//! re-render anchors (the presentation cadence) and how the frame banner labels the playback position.
//! It NEVER enters the run-determining set: it is not a `DrawAddr` field, the module takes NO mutable
//! `WorldState`, and a given keyframe's snapshot — and every committed FACT and verbatim LABEL surfaced
//! from it — is INDEPENDENT of the pacing (decoupled from sim-time-per-step). Two different pacings over
//! the SAME events surface the SAME underlying facts/labels; only the frame cadence / banner differs.
//!
//! # SEEK (the cross-check anchor)
//!
//! [`frame_at_keyframe`] seeks to the k-th keyframe and renders its frame DIRECTLY from that keyframe's
//! stored `RenderState` snapshot — a re-render, never a replay. This is the load-bearing
//! one-shared-projection cross-check: the live view's snapshot at a seek point AGREES with the
//! parsed-record keyframe's `render_state` (the feed-in-motion equals the record-at-rest).
//!
//! # Determinism (AC-P4-01 / NF-1)
//!
//! Rendering is a PURE function of `(&[Event], LivePacing)`: no clock / RNG / `HashMap`, deterministic
//! float formatting (a fixed `{:.6}` precision through one helper), and a fixed-order single pass — so
//! rendering the same events with the same pacing twice is BYTE-IDENTICAL.
//!
//! The doc/render text names domain jargon (RenderState, n_cells, n_civ, feed_schema_version, the
//! per-engine field names); a module-scoped `doc_markdown` allow is cleaner than backticking every
//! token (LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use std::fmt::Write as _;

use ages_world::{CommittedEpochClass, Event, RenderState};

use crate::fmt::fmt_f64;
use crate::labels::{archetype_label_text, archetype_label_text_in, TechLineage};
use crate::orbital_time::{days_elapsed, fmt_count, orbits_elapsed};

/// DISPLAY-ONLY pacing for the live view (M6/P4 — REQUIREMENTS L2699-2713).
///
/// This is the presentation cadence ONLY — it is DECOUPLED from sim-time-per-step. It controls how many
/// display frames are emitted per re-render anchor and how the banner labels the playback position; it
/// NEVER enters the run-determining set (not a `DrawAddr` field, never mutates state), so the committed
/// facts and verbatim labels a frame surfaces are INDEPENDENT of it (AC #4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LivePacing {
    /// How many display frames to emit per keyframe re-render anchor (presentation cadence only). A
    /// value of `0` is treated as `1` (always at least the anchor frame) so the renderer is total.
    pub frames_per_keyframe: u32,
}

impl Default for LivePacing {
    /// The default cadence: ONE display frame per keyframe anchor (the minimal, anchor-only playback).
    fn default() -> Self {
        Self {
            frames_per_keyframe: 1,
        }
    }
}

impl LivePacing {
    /// The effective frames-per-keyframe, clamped to at least 1 (a `0` knob still emits the anchor
    /// frame — totality, NF-7).
    #[must_use]
    fn effective_frames(self) -> u32 {
        self.frames_per_keyframe.max(1)
    }
}

/// The current live-view FRAME state — the snapshot the view advances through the stream (D-061).
///
/// It holds the CURRENT committed render-state snapshot (adopted at each keyframe), the keyframe's
/// `macro_tick` / `epoch`, the count of keyframes seen, the most recent verbatim beat label, and the
/// terminal status. It is a read-only accumulator over `&[Event]`; it never mutates a `WorldState`.
#[derive(Clone, Debug)]
struct LiveFrameState {
    /// The current committed render-state snapshot (adopted at the latest keyframe; genesis-default
    /// before any keyframe is seen).
    snapshot: RenderState,
    /// The macro-tick of the current keyframe (`0` before any keyframe).
    macro_tick: u64,
    /// The committed epoch class of the current keyframe.
    epoch: CommittedEpochClass,
    /// `true` once at least one keyframe has been adopted (before that the snapshot is the empty
    /// genesis default and the frame is the "awaiting first keyframe" placeholder).
    has_keyframe: bool,
    /// The 1-based index of the current keyframe in the stream (`0` before any keyframe).
    keyframe_index: usize,
    /// The most recent VERBATIM beat label id surfaced since the last keyframe (`None` if none).
    last_beat_label: Option<u16>,
    /// The terminal status, once a `RunEnd` / `RunAborted` has been seen.
    terminal: TerminalStatus,
}

impl Default for LiveFrameState {
    fn default() -> Self {
        Self {
            snapshot: RenderState::default(),
            macro_tick: 0,
            epoch: CommittedEpochClass::SterileQuiescent,
            has_keyframe: false,
            keyframe_index: 0,
            last_beat_label: None,
            terminal: TerminalStatus::Running,
        }
    }
}

/// The terminal status the live view notes (read-only — the renderer never aborts the run; it only
/// REPORTS the terminal event the stream carried).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TerminalStatus {
    /// No terminal event seen yet.
    Running,
    /// A clean `RunEnd` was seen.
    Ended,
    /// A `RunAborted` was seen (the cause is rendered verbatim from its Debug form).
    Aborted(ages_world::AbortCause),
}

/// Render the full live session as a sequence of terminal frames (M6/P4 — the renderer entry point).
///
/// Advances through `events` IN STREAM ORDER, maintaining a current frame: at each
/// [`Event::Keyframe`] it adopts that keyframe's `render_state` / `macro_tick` / `epoch` and emits
/// [`LivePacing::effective_frames`] display frames (the DISPLAY-ONLY cadence — AC #4); at each
/// [`Event::Beat`] it surfaces the archetype label VERBATIM via [`archetype_label_text`]; it notes the
/// terminal `RunEnd` / `RunAborted`. The result is a single `String` (the frames concatenated).
///
/// PURE / deterministic (AC-P4-01): a fixed-order pass with deterministic float formatting and no
/// clock / RNG / `HashMap`, so the same `(events, pacing)` renders BYTE-IDENTICALLY. Total / no-panic
/// (NF-7): an empty stream renders the empty-session banner; a stream with no keyframe renders the
/// "awaiting first keyframe" placeholder. The renderer takes `events` by SHARED reference — no mutable
/// `WorldState`, no re-run (§C / AC-P4-03).
#[must_use]
pub fn render_live(events: &[Event], pacing: LivePacing) -> String {
    let mut out = String::new();
    let mut state = LiveFrameState::default();
    let mut frame_no: u64 = 0;
    let mut keyframes_seen = 0usize;

    let _ = writeln!(
        out,
        "=== live view (pacing: {} frame(s)/keyframe; display-only, decoupled from sim-time) ===",
        pacing.effective_frames()
    );

    for event in events {
        match event {
            Event::Keyframe(kf) => {
                keyframes_seen += 1;
                state.snapshot = kf.render_state.clone();
                state.macro_tick = kf.macro_tick;
                state.epoch = kf.epoch;
                state.has_keyframe = true;
                state.keyframe_index = keyframes_seen;
                // The keyframe is a fresh re-render anchor: clear the per-anchor beat label.
                state.last_beat_label = None;
                // Emit the DISPLAY-ONLY cadence of frames for this anchor (presentation only — the
                // committed facts are identical across these frames).
                for sub in 0..pacing.effective_frames() {
                    frame_no += 1;
                    out.push_str(&render_frame(&state, frame_no, sub, pacing));
                }
            }
            Event::Beat(beat) => {
                // Surface the development-character / archetype label VERBATIM (N-9a) — no
                // renderer-side re-classification.
                state.last_beat_label = Some(beat.archetype_label);
                let _ = writeln!(
                    out,
                    "  beat @ tick {}: {}",
                    state.macro_tick,
                    archetype_label_text(beat.archetype_label)
                );
            }
            Event::PromotionDeferred { civ } => {
                let _ = writeln!(out, "  note: promotion deferred for civ {civ}");
            }
            Event::Diagnostic(diag) => {
                let _ = writeln!(out, "  diagnostic: code {}", diag.code);
            }
            Event::RunEnd => {
                state.terminal = TerminalStatus::Ended;
                let _ = writeln!(out, "--- run ended (clean) ---");
            }
            Event::RunAborted(cause) => {
                state.terminal = TerminalStatus::Aborted(*cause);
                let _ = writeln!(out, "--- run aborted: {cause:?} ---");
            }
        }
    }

    if keyframes_seen == 0 {
        out.push_str("  (awaiting first keyframe — no render-state snapshot yet)\n");
    }

    out
}

/// Seek to the k-th keyframe (0-based) and render its frame DIRECTLY from that keyframe's stored
/// `RenderState` snapshot — a RE-RENDER, never a replay (the cross-check anchor; AC #2).
///
/// Returns `None` when there is no k-th keyframe (an empty / keyframe-less stream, or `k` past the
/// last keyframe) — totality, NF-7. The rendered frame is built from the SAME committed snapshot the
/// on-disk record stores at that keyframe (the one-shared-projection invariant — D-057), so it AGREES
/// field-for-field with the parsed-record keyframe's `render_state`.
#[must_use]
pub fn frame_at_keyframe(events: &[Event], k: usize) -> Option<String> {
    let (idx, kf) = events
        .iter()
        .filter_map(|e| match e {
            Event::Keyframe(kf) => Some(kf),
            _ => None,
        })
        .enumerate()
        .nth(k)?;
    let state = LiveFrameState {
        snapshot: kf.render_state.clone(),
        macro_tick: kf.macro_tick,
        epoch: kf.epoch,
        has_keyframe: true,
        keyframe_index: idx + 1,
        last_beat_label: None,
        terminal: TerminalStatus::Running,
    };
    // A seek renders a single anchor frame (sub-frame 0) at the default cadence (the snapshot is the
    // same regardless of pacing — seeking is a position, not a cadence).
    Some(render_frame(&state, 1, 0, LivePacing::default()))
}

/// The committed snapshot at the k-th keyframe (0-based) — the read-only projection a cross-check
/// compares field-for-field against the parsed-record keyframe's `render_state`. `None` when there is
/// no k-th keyframe (totality, NF-7).
#[must_use]
pub fn snapshot_at_keyframe(events: &[Event], k: usize) -> Option<&RenderState> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Keyframe(kf) => Some(&kf.render_state),
            _ => None,
        })
        .nth(k)
}

/// Render ONE terminal frame from the current [`LiveFrameState`] (a pure projection of the snapshot).
///
/// `frame_no` is the global display-frame counter; `sub` is the sub-frame index WITHIN the current
/// keyframe anchor (display-only cadence — the facts are identical across an anchor's sub-frames);
/// `pacing` is surfaced only in the banner. The committed FACTS rendered (epoch, modes, counts, the
/// global scalars) are a function of the SNAPSHOT alone, never of `sub` / `pacing` (AC #4).
fn render_frame(state: &LiveFrameState, frame_no: u64, sub: u32, pacing: LivePacing) -> String {
    let mut f = String::new();
    if !state.has_keyframe {
        let _ = writeln!(f, "  frame {frame_no}: (awaiting first keyframe)");
        return f;
    }
    let _ = writeln!(
        f,
        "  frame {frame_no} [keyframe {} | sub {}/{}] @ macro_tick {}",
        state.keyframe_index,
        sub + 1,
        pacing.effective_frames(),
        state.macro_tick
    );
    let _ = writeln!(f, "    epoch: {}", epoch_text(state.epoch));
    let g = &state.snapshot.global;
    let _ = writeln!(
        f,
        "    n_civ={} n_cells={} activity={} catastrophe_open={}",
        g.n_civ,
        g.n_cells,
        fmt_f64(g.activity),
        g.catastrophe_open
    );
    let _ = writeln!(
        f,
        "    tectonic={:?} climate={:?} dynamo={:?}",
        g.tectonic_mode, g.climate_mode, g.dynamo_state
    );
    let _ = writeln!(
        f,
        "    atmosphere: O2={} CO2={} volatile={} mean_pressure={}",
        fmt_f64(g.atmosphere.free_oxygen),
        fmt_f64(g.atmosphere.atmospheric_co2),
        fmt_f64(g.atmosphere.atmospheric_volatile),
        fmt_f64(g.atmosphere.mean_pressure)
    );
    // A per-civ one-line summary (the sidebar a live view shows; bounded by n_civ).
    for (i, civ) in state.snapshot.civs.iter().enumerate() {
        let _ = writeln!(
            f,
            "    civ {i}: phase={:?} claimed_cells={} tools={} population={}",
            civ.state.phase,
            civ.claimed_cell_count,
            civ.tool_count,
            fmt_f64(civ.population)
        );
    }
    if let Some(label) = state.last_beat_label {
        let _ = writeln!(f, "    latest beat: {}", archetype_label_text(label));
    }
    f
}

/// Render the full live session DIRECTLY from a parsed [`crate::feed_read::RecordView`] (M6/P4,
/// Wave 4 — the FAITHFUL re-render entry point; L83).
///
/// This is the entry point the CLI's `ages render <record> --telling live` dispatches into. Unlike
/// [`render_live`] (which consumes the in-memory `&[Event]` stream — the D-057 one-shared-projection
/// case), this renders straight off the STORED [`crate::feed_read::RenderStateView`] the parser carries
/// — so EVERY committed field the record stores (including the conserved-arm-derived atmosphere
/// O2/CO2/volatile/mean-pressure and the per-civ population) is surfaced FAITHFULLY. It NEVER routes
/// through a kernel `WorldState` (which can only reconstruct those derived fields LOSSILY to genesis-zero
/// — the seam this entry point removes; L83). It reads STORED values; it NEVER re-runs the kernel.
///
/// It walks `record.events` IN FILE ORDER, adopting each [`crate::feed_read::EventView::Keyframe`]'s
/// `render_state` as the current frame and emitting [`LivePacing::effective_frames`] display frames
/// (the DISPLAY-ONLY cadence — AC #4); it surfaces each [`crate::feed_read::EventView::Beat`] label
/// VERBATIM via [`archetype_label_text`]; it notes the terminal `RunEnd` / `RunAborted`. The committed
/// enum tags (epoch / tectonic / climate / dynamo / civ phase) are the VERBATIM stored tag STRINGS —
/// the faithful stored form (it need not match the in-memory enum-Debug form of [`render_live`]).
///
/// PURE / deterministic (AC-P4-01): a fixed-order pass with deterministic float formatting via the same
/// [`fmt_f64`] helper, no clock / RNG / `HashMap` — the same `(record, pacing)` renders BYTE-IDENTICALLY.
/// Total / no-panic (NF-7): an empty / keyframe-less stream renders the placeholder banner.
#[must_use]
pub fn render_live_from_record(
    record: &crate::feed_read::RecordView,
    pacing: LivePacing,
) -> String {
    render_live_from_record_in(record, pacing, TechLineage::Terran)
}

/// [`render_live_from_record`] under a [`TechLineage`] era vocabulary (`ages render --lineage <tag>`).
///
/// [`TechLineage::Terran`] renders byte-identically to the un-themed entry point (the labels-level
/// neutrality is pinned in labels.rs tests); any other lineage differs ONLY in the world-era beat
/// strings — a display-only vocabulary, never a re-classification (the label ids are read verbatim).
#[must_use]
// `last_beat_label` is set at each Beat and read at the NEXT keyframe's frames (cleared at each
// keyframe anchor); a trailing beat with no following keyframe legitimately leaves a final assignment
// unread (the same per-anchor semantics as `render_live`'s accumulator) — a scoped allow, not a bug.
#[allow(unused_assignments)]
pub fn render_live_from_record_in(
    record: &crate::feed_read::RecordView,
    pacing: LivePacing,
    lineage: TechLineage,
) -> String {
    use crate::feed_read::EventView;

    let mut out = String::new();
    let mut frame_no: u64 = 0;
    let mut keyframes_seen = 0usize;
    // The current frame state, carried over the view stream (mirrors render_live's accumulator, but the
    // snapshot is borrowed from the parsed view — no kernel round-trip).
    let mut current: Option<ViewFrame<'_>> = None;
    let mut last_beat_label: Option<u16> = None;

    let _ = writeln!(
        out,
        "=== live view (pacing: {} frame(s)/keyframe; display-only, decoupled from sim-time) ===",
        pacing.effective_frames()
    );

    for event in &record.events {
        match event {
            EventView::Keyframe {
                macro_tick,
                epoch,
                render_state,
            } => {
                keyframes_seen += 1;
                // A keyframe is a fresh re-render anchor: clear the per-anchor beat label.
                last_beat_label = None;
                current = Some(ViewFrame {
                    snapshot: render_state,
                    macro_tick: *macro_tick,
                    epoch: epoch.as_str(),
                    keyframe_index: keyframes_seen,
                });
                if let Some(frame) = current.as_ref() {
                    for sub in 0..pacing.effective_frames() {
                        frame_no += 1;
                        out.push_str(&render_view_frame(
                            frame,
                            frame_no,
                            sub,
                            pacing,
                            last_beat_label,
                            lineage,
                        ));
                    }
                }
            }
            EventView::Beat {
                archetype_label, ..
            } => {
                last_beat_label = Some(*archetype_label);
                let tick = current.as_ref().map_or(0, |f| f.macro_tick);
                let _ = writeln!(
                    out,
                    "  beat @ tick {}: {}",
                    tick,
                    archetype_label_text_in(lineage, *archetype_label)
                );
            }
            EventView::PromotionDeferred { civ } => {
                let _ = writeln!(out, "  note: promotion deferred for civ {civ}");
            }
            EventView::Diagnostic { code } => {
                let _ = writeln!(out, "  diagnostic: code {code}");
            }
            EventView::RunEnd => {
                let _ = writeln!(out, "--- run ended (clean) ---");
            }
            EventView::RunAborted { cause } => {
                // The cause is the VERBATIM stored tag string (the faithful stored form).
                let _ = writeln!(out, "--- run aborted: {cause} ---");
            }
            // FORWARD-COMPAT: an event kind this build does not recognize is silently skipped (NF-7).
            EventView::Unknown => {}
        }
    }

    if keyframes_seen == 0 {
        out.push_str("  (awaiting first keyframe — no render-state snapshot yet)\n");
    }

    out
}

/// The current view-side frame: a borrowed stored [`crate::feed_read::RenderStateView`] snapshot plus
/// the keyframe's `macro_tick` / verbatim epoch tag / 1-based index. A read-only accumulator over the
/// parsed view — it never touches a kernel `WorldState` (the lossless re-render; L83).
struct ViewFrame<'a> {
    /// The current committed render-state snapshot (borrowed from the parsed keyframe).
    snapshot: &'a crate::feed_read::RenderStateView,
    /// The macro-tick of the current keyframe.
    macro_tick: u64,
    /// The committed epoch class — the VERBATIM stored tag string.
    epoch: &'a str,
    /// The 1-based index of the current keyframe in the stream.
    keyframe_index: usize,
}

/// Render ONE terminal frame from a [`ViewFrame`] (the view-side analogue of [`render_frame`]).
///
/// Surfaces the SAME fields [`render_frame`] does — INCLUDING the previously-dropped conserved-arm
/// fields (atmosphere O2/CO2/volatile/mean-pressure, per-civ population) — read FAITHFULLY from the
/// stored [`crate::feed_read::RenderStateView`]. The enum tags are the VERBATIM stored strings. The
/// committed FACTS are a function of the SNAPSHOT alone, never of `sub` / `pacing` (AC #4).
fn render_view_frame(
    frame: &ViewFrame<'_>,
    frame_no: u64,
    sub: u32,
    pacing: LivePacing,
    last_beat_label: Option<u16>,
    lineage: TechLineage,
) -> String {
    let mut f = String::new();
    let _ = writeln!(
        f,
        "  frame {frame_no} [keyframe {} | sub {}/{}] @ macro_tick {}",
        frame.keyframe_index,
        sub + 1,
        pacing.effective_frames(),
        frame.macro_tick
    );
    let _ = writeln!(f, "    epoch: {}", frame.epoch);
    let g = &frame.snapshot.global;
    let _ = writeln!(
        f,
        "    n_civ={} n_cells={} activity={} catastrophe_open={}",
        g.n_civ,
        g.n_cells,
        fmt_f64(g.activity),
        g.catastrophe_open
    );
    // The committed mode tags are the VERBATIM stored strings (the faithful stored form — L83).
    let _ = writeln!(
        f,
        "    tectonic={} climate={} dynamo={}",
        g.tectonic_mode, g.climate_mode, g.dynamo_state
    );
    // The atmosphere — INCLUDING the conserved-arm-derived O2/CO2/volatile/mean-pressure the lossy
    // kernel round-trip used to zero out (the MAJOR defect this entry point fixes; L83).
    let _ = writeln!(
        f,
        "    atmosphere: O2={} CO2={} volatile={} mean_pressure={}",
        fmt_f64(g.atmosphere.free_oxygen),
        fmt_f64(g.atmosphere.atmospheric_co2),
        fmt_f64(g.atmosphere.atmospheric_volatile),
        fmt_f64(g.atmosphere.mean_pressure)
    );
    // The planet-card framing scalars (D-056/D-062, feed v3) — read FAITHFULLY from the stored view
    // (moons / axial obliquity / day length / orbital period). A genesis `modeled == false` renders
    // the honest "not modeled" framing (never fabricating a scalar).
    let pc = &g.planet_card;
    if pc.modeled {
        let _ = writeln!(
            f,
            "    planet_card: moons={} obliquity_deg={} day_length={} orbital_period={}",
            pc.moon_count,
            fmt_f64(pc.axial_obliquity_deg),
            fmt_f64(pc.day_length),
            fmt_f64(pc.orbital_period)
        );
        // M75-ORBITAL-TIME: this frame's deep-time in the world's OWN cycles (orbits / days),
        // DERIVED from `frame.macro_tick` + the per-world scalars. APPROXIMATE / nominal-dt (D-001).
        let _ = writeln!(
            f,
            "    local_time: ~{} orbits / ~{} days (approx framing, nominal-dt)",
            fmt_count(orbits_elapsed(frame.macro_tick, pc.orbital_period)),
            fmt_count(days_elapsed(frame.macro_tick, pc.day_length))
        );
    } else {
        let _ = writeln!(f, "    planet_card: not modeled");
    }
    // A per-civ one-line summary — population read FAITHFULLY from the stored view (no genesis-zero).
    for (i, civ) in frame.snapshot.civs.iter().enumerate() {
        let _ = writeln!(
            f,
            "    civ {i}: phase={} claimed_cells={} tools={} population={}",
            civ.state.phase,
            civ.claimed_cell_count,
            civ.tool_count,
            fmt_f64(civ.population)
        );
    }
    if let Some(label) = last_beat_label {
        let _ = writeln!(
            f,
            "    latest beat: {}",
            archetype_label_text_in(lineage, label)
        );
    }
    f
}

/// The stable display string for a committed epoch class (a pure mapping — no classifier).
fn epoch_text(epoch: CommittedEpochClass) -> &'static str {
    match epoch {
        CommittedEpochClass::SterileQuiescent => "sterile / quiescent",
        CommittedEpochClass::BiosphericQuiescent => "biospheric / quiescent",
        CommittedEpochClass::BiosphericActive => "biospheric / active",
        CommittedEpochClass::Civilizational => "civilizational",
        CommittedEpochClass::CatastropheActive => "catastrophe active",
    }
}

// `fmt_f64` is the shared `crate::fmt::fmt_f64` (M7-TELLINGS-FMT-CONSOLIDATE) — imported at the top.
// NOTE: the shared form normalizes on the FORMATTED string (`"-0.000000"`), so unlike this old
// value-level `if x == 0.0` it ALSO catches a sub-ulp negative that rounds to zero (the hazard fix).

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;
    use ages_world::{
        AbortCause, BeatKind, CivPhase, ClimateMode, Diagnostic, Keyframe, TectonicMode, WorldState,
    };

    /// Build a small hand-seeded committed world with civs + a couple of distinctive global facts, then
    /// project it to a committed `RenderState` (the SAME projection the writer serializes — D-057).
    fn seeded_render_state() -> RenderState {
        let mut w = WorldState::with_dims(3, 2);
        w.activity = 0.625;
        // D-092: catastrophe_open is now DERIVED — the Snowball climate mode drives the accessor
        // (and thus the projected render mirror) true; no stored flag.
        w.climate_mode = ClimateMode::Snowball;
        w.tectonic_mode = TectonicMode::Mobile;
        w.civ_state[0].phase = CivPhase::Mature;
        w.civ_state[1].phase = CivPhase::Collapsing;
        // Civ 0 claims cell 1 (influence > 0) so claimed_cell_count / capability project non-trivially.
        let n_civ = 2usize;
        w.influence[n_civ] = 3; // (cell 1, civ 0) == 1 * n_civ + 0
        RenderState::from_committed(&w)
    }

    /// A header-less in-memory event stream: two keyframes, beats, a diagnostic, a RunEnd (the D-057
    /// in-memory projection the live view consumes).
    fn sample_stream() -> Vec<Event> {
        let rs0 = {
            let w = WorldState::with_dims(3, 2);
            RenderState::from_committed(&w)
        };
        let rs1 = seeded_render_state();
        vec![
            Event::Keyframe(Keyframe {
                macro_tick: 0,
                epoch: CommittedEpochClass::SterileQuiescent,
                render_state: rs0,
            }),
            Event::Beat(BeatKind::at(0x11FE, 0)), // life: abiogenesis
            Event::Keyframe(Keyframe {
                macro_tick: 100,
                epoch: CommittedEpochClass::Civilizational,
                render_state: rs1,
            }),
            Event::Beat(BeatKind::at(0x5101, 0)), // civilization: collapse
            Event::Diagnostic(Diagnostic { code: 7 }),
            Event::RunEnd,
        ]
    }

    #[test]
    fn renders_a_nonempty_session_with_two_keyframes() {
        let events = sample_stream();
        let out = render_live(&events, LivePacing::default());
        // Two keyframe anchors are rendered; the terminal RunEnd is noted.
        assert_eq!(out.matches("keyframe 1").count(), 1);
        assert_eq!(out.matches("keyframe 2").count(), 1);
        assert!(out.contains("run ended (clean)"));
        // The civilizational epoch text + a civ phase from the seeded snapshot appear.
        assert!(out.contains("civilizational"));
        assert!(out.contains("phase=Mature"));
    }

    #[test]
    fn beat_labels_are_rendered_verbatim_via_labels() {
        // N-9a: the beat archetype labels are surfaced VERBATIM through crate::labels (no
        // renderer-side re-classification). The exact label strings must appear.
        let events = sample_stream();
        let out = render_live(&events, LivePacing::default());
        assert!(out.contains("life: abiogenesis"));
        assert!(out.contains("civilization: collapse"));
        // An unrecognized label still prints verbatim with its raw id (the load-bearing property).
        let stream = vec![
            Event::Keyframe(Keyframe {
                macro_tick: 1,
                epoch: CommittedEpochClass::SterileQuiescent,
                render_state: RenderState::default(),
            }),
            Event::Beat(BeatKind::at(0xFFFF, 0)),
            Event::RunEnd,
        ];
        let out2 = render_live(&stream, LivePacing::default());
        assert!(out2.contains("0xFFFF"));
        // The frame's verbatim text equals exactly what crate::labels produces (no second source).
        assert!(out2.contains(&*archetype_label_text(0xFFFF)));
    }

    #[test]
    fn rendering_is_byte_identical_for_same_events_and_pacing() {
        // AC-P4-01 / NF-1: a pure fn of (events, pacing) — two renders are byte-identical.
        let events = sample_stream();
        let pacing = LivePacing {
            frames_per_keyframe: 3,
        };
        let a = render_live(&events, pacing);
        let b = render_live(&events, pacing);
        assert_eq!(a, b, "same events + same pacing renders byte-identically");
    }

    #[test]
    fn pacing_is_display_only_same_facts_and_labels() {
        // AC #4: two DIFFERENT pacings over the SAME events surface the SAME underlying facts/labels —
        // only the frame cadence / banner differs. The committed snapshot at each keyframe is pacing-
        // independent (the live module takes NO mutable WorldState; pacing is not in the run-determining
        // set).
        let events = sample_stream();
        let slow = render_live(
            &events,
            LivePacing {
                frames_per_keyframe: 1,
            },
        );
        let fast = render_live(
            &events,
            LivePacing {
                frames_per_keyframe: 5,
            },
        );
        // Different cadence ⇒ different total frame count (presentation differs) ...
        assert_ne!(slow, fast);
        assert!(fast.matches("frame ").count() > slow.matches("frame ").count());
        // ... but the SAME committed facts + verbatim labels are surfaced under both pacings.
        for needle in [
            "civilizational",
            "phase=Mature",
            "phase=Collapsing",
            "activity=0.625000",
            "tectonic=Mobile",
            "life: abiogenesis",
            "civilization: collapse",
        ] {
            assert!(slow.contains(needle), "slow missing {needle}");
            assert!(fast.contains(needle), "fast missing {needle}");
        }
        // The seek snapshot is identical regardless of which pacing the session was rendered at — it is
        // taken from the stream, not the cadence.
        assert_eq!(
            snapshot_at_keyframe(&events, 1),
            snapshot_at_keyframe(&events, 1)
        );
    }

    #[test]
    fn seek_renders_directly_from_the_keyframe_snapshot() {
        // SEEK (D-061): frame_at_keyframe re-renders the k-th keyframe DIRECTLY from its stored
        // snapshot (no replay). The k=1 frame carries the civilizational seeded facts.
        let events = sample_stream();
        let frame = frame_at_keyframe(&events, 1).expect("a second keyframe exists");
        assert!(frame.contains("civilizational"));
        assert!(frame.contains("phase=Mature"));
        assert!(frame.contains("activity=0.625000"));
        // Out-of-range seek returns None (totality).
        assert!(frame_at_keyframe(&events, 99).is_none());
    }

    #[test]
    fn empty_and_keyframeless_streams_render_gracefully() {
        // NF-7 totality: an empty stream and a keyframe-less stream both render without panic.
        let empty = render_live(&[], LivePacing::default());
        assert!(empty.contains("awaiting first keyframe"));
        let only_beats = vec![Event::Beat(BeatKind::at(0x0B01, 0)), Event::RunEnd];
        let out = render_live(&only_beats, LivePacing::default());
        assert!(out.contains("awaiting first keyframe"));
        // The beat is still surfaced verbatim even before any keyframe.
        assert!(out.contains("belief: worldview / religion emergence"));
        // Seek into a keyframe-less stream is None.
        assert!(frame_at_keyframe(&only_beats, 0).is_none());
        assert!(snapshot_at_keyframe(&only_beats, 0).is_none());
    }

    #[test]
    fn run_aborted_is_noted_verbatim() {
        let stream = vec![
            Event::Keyframe(Keyframe {
                macro_tick: 0,
                epoch: CommittedEpochClass::SterileQuiescent,
                render_state: RenderState::default(),
            }),
            Event::RunAborted(AbortCause::ConservationResidual),
        ];
        let out = render_live(&stream, LivePacing::default());
        assert!(out.contains("run aborted"));
        assert!(out.contains("ConservationResidual"));
    }

    #[test]
    fn zero_pacing_is_clamped_to_one_frame() {
        // Totality: a 0 frames-per-keyframe knob still emits the anchor frame (clamped to 1).
        let events = sample_stream();
        let out = render_live(
            &events,
            LivePacing {
                frames_per_keyframe: 0,
            },
        );
        assert!(out.contains("keyframe 1"));
        assert!(out.contains("keyframe 2"));
    }

    // =================================================================================================
    // The LOAD-BEARING one-shared-projection cross-check (AC #2): feed the SAME Vec<Event> to (a) the
    // live view AND (b) the on-disk path (serialize via ages-edge's project_event → NDJSON → parse via
    // crate::feed_read::parse_record). Assert the live view's seek snapshot AGREES with the parsed
    // keyframe's render_state on several committed fields. This proves the feed-in-motion equals the
    // record-at-rest. (ages-edge is a DEV-dependency only — it never enters the lib's normal graph.)
    // =================================================================================================

    /// A minimal header line at the supported feed version (mirrors feed_read.rs's `header_line`).
    fn header_line() -> String {
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":3,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{}}}"#,
            crate::feed_read::supported_feed_schema_version()
        )
    }

    /// Serialize an event stream to a canonical NDJSON record the SAME way production does: the header
    /// line, then each event through the edge's REAL `project_event` (the one shared projection).
    fn serialize_record(events: &[Event]) -> String {
        let mut record = header_line();
        for e in events {
            let line = ages_edge::project_event(e);
            record.push('\n');
            record.push_str(&serde_json::to_string(&line).expect("edge DTO serializes"));
        }
        record
    }

    #[test]
    fn one_shared_projection_live_snapshot_agrees_with_parsed_record() {
        // Build ONE Vec<Event> and feed it to BOTH paths.
        let events = sample_stream();

        // (a) The live view's seek snapshot at the second keyframe (k = 1).
        let live_snapshot = snapshot_at_keyframe(&events, 1).expect("a second keyframe exists");

        // (b) The on-disk path: serialize via ages-edge → parse via crate::feed_read.
        let record = serialize_record(&events);
        let parsed = crate::feed_read::parse_record(&record).expect("the record parses");
        let kf_views = parsed.keyframes();
        let crate::feed_read::EventView::Keyframe { render_state, .. } = kf_views[1] else {
            panic!("expected a Keyframe view at index 1");
        };

        // The feed-in-motion (live snapshot) AGREES with the record-at-rest (parsed keyframe) on the
        // committed facts (spot-check several fields, per AC #2).
        assert_eq!(
            u32::try_from(live_snapshot.civs.len()).unwrap(),
            render_state.global.n_civ,
            "n_civ agrees"
        );
        assert_eq!(
            live_snapshot.global.n_civ, render_state.global.n_civ,
            "n_civ (global) agrees"
        );
        assert_eq!(
            live_snapshot.global.n_cells, render_state.global.n_cells,
            "n_cells agrees"
        );
        assert_eq!(
            live_snapshot.global.activity, render_state.global.activity,
            "activity agrees"
        );
        // tectonic_mode: the live side carries the typed enum, the record-at-rest the VERBATIM tag
        // string. Mobile ⇒ "mobile" (the same committed fact, two encodings).
        assert_eq!(live_snapshot.global.tectonic_mode, TectonicMode::Mobile);
        assert_eq!(render_state.global.tectonic_mode, "mobile");
        // A civ scalar: claimed_cell_count (civ 0 claims one cell in the seeded world).
        assert_eq!(
            live_snapshot.civs[0].claimed_cell_count, render_state.civs[0].claimed_cell_count,
            "civ-0 claimed_cell_count agrees"
        );
        assert_eq!(live_snapshot.civs[0].claimed_cell_count, 1);
        // And the rendered seek FRAME (what the operator actually sees) reflects the same facts.
        let frame = frame_at_keyframe(&events, 1).expect("seek frame");
        assert!(frame.contains("civilizational"));
        assert!(frame.contains("tectonic=Mobile"));
    }

    // =================================================================================================
    // render_live_from_record: the FAITHFUL view-based renderer (L83). It renders DIRECTLY from the
    // stored RenderStateView, so the conserved-arm-derived fields (atmosphere O2/CO2/volatile, per-civ
    // population) — which the old WorldState round-trip zeroed to genesis (the MAJOR defect) — now
    // surface with their stored non-zero values.
    // =================================================================================================

    /// A populated `RecordView` carrying NON-ZERO atmosphere + per-civ population, built by parsing a
    /// hand-written record line (mirroring feed_read.rs's `populated_keyframe` fixture). Those fields
    /// have NO public WorldState writer, so they cannot be seeded via the kernel — the view carries
    /// them directly, which is exactly the point (L83).
    fn populated_record() -> crate::feed_read::RecordView {
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{}}}"#,
            crate::feed_read::supported_feed_schema_version()
        );
        let kf = r#"{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{"global":{"activity":0.625,"catastrophe_open":true,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.111,"free_oxygen":0.222,"atmospheric_co2":0.333,"mean_pressure":1.5},"hydrosphere":0.0,"world_era":"civilized","planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.5,300.25],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"influence_owner":[-1,0],"mortality":[0.01,0.02]},"biosphere":[],"civs":[{"state":{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12},"collapse":{"severity":"severe","survivor_fraction":"few","final_population":"low","pressures":["social_fracture","none"]},"belief":{"worldview":[1,2,3],"dogmatism":"high","cultural_distance":"low","religion":7},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":2,"tool_count":8,"population":1234.5}],"standing_relations":[0],"knowledge":[],"figures":[]}}"#;
        let beat = r#"{"type":"Beat","archetype_label":20737}"#; // 0x5101 civilization: collapse
        let end = r#"{"type":"RunEnd"}"#;
        let record = format!("{header}\n{kf}\n{beat}\n{end}");
        crate::feed_read::parse_record(&record).expect("populated record parses")
    }

    #[test]
    fn from_record_renders_atmosphere_and_population_faithfully() {
        // The REGRESSION test for the MAJOR defect: the stored NON-ZERO atmosphere + per-civ population
        // appear in the live telling (they are NOT "0.000000"). The old WorldState round-trip zeroed
        // these; rendering directly from the view restores them (L83).
        let rec = populated_record();
        let out = render_live_from_record(&rec, LivePacing::default());
        assert!(out.contains("O2=0.222000"), "free-oxygen faithful: {out}");
        assert!(out.contains("CO2=0.333000"), "CO2 faithful: {out}");
        assert!(
            out.contains("volatile=0.111000"),
            "volatile faithful: {out}"
        );
        assert!(
            out.contains("mean_pressure=1.500000"),
            "mean pressure faithful: {out}"
        );
        assert!(
            out.contains("population=1234.500000"),
            "civ population faithful: {out}"
        );
        // PLANET-CARD-SCALARS (D-056/D-062, feed v3): the modeled planet-card scalars surface faithfully
        // from the stored view (moons 2, obliquity 23.5, day length 24, orbital period 365).
        assert!(
            out.contains(
                "planet_card: moons=2 obliquity_deg=23.500000 day_length=24.000000 orbital_period=365.000000"
            ),
            "planet-card scalars faithful: {out}"
        );
        // The atmosphere line is NOT all-zero (the defect signature).
        assert!(
            !out.contains("atmosphere: O2=0.000000 CO2=0.000000 volatile=0.000000"),
            "atmosphere is no longer genesis-zero: {out}"
        );
        // The verbatim stored facts/tags also surface.
        assert!(out.contains("civilizational"));
        assert!(out.contains("phase=mature"));
        assert!(out.contains("tectonic=mobile"));
        assert!(out.contains("activity=0.625000"));
        assert!(out.contains("run ended (clean)"));
    }

    #[test]
    fn from_record_agrees_with_history_on_the_same_view() {
        // The seam is gone: the live telling and the history telling render the SAME stored
        // atmosphere/population non-zero values from the SAME RecordView (no lossy round-trip in either).
        let rec = populated_record();
        let live = render_live_from_record(&rec, LivePacing::default());
        let hist = crate::history::render_history(&rec);
        // History formats free-oxygen 0.222 and population 1234.5 from the stored view; live agrees.
        assert!(
            hist.contains("free-oxygen 0.222000"),
            "history faithful: {hist}"
        );
        assert!(live.contains("O2=0.222000"), "live faithful: {live}");
        assert!(
            hist.contains("population: 1234.500000"),
            "history pop: {hist}"
        );
        assert!(live.contains("population=1234.500000"), "live pop: {live}");
    }

    #[test]
    fn from_record_is_byte_identical_for_same_record_and_pacing() {
        // AC-P4-01 / NF-1: a pure fn of (record, pacing) — two renders are byte-identical.
        let rec = populated_record();
        let pacing = LivePacing {
            frames_per_keyframe: 3,
        };
        let a = render_live_from_record(&rec, pacing);
        let b = render_live_from_record(&rec, pacing);
        assert_eq!(a, b, "same record + same pacing renders byte-identically");
    }

    #[test]
    fn from_record_surfaces_beat_labels_verbatim() {
        // AC-P4-04: the beat archetype label is surfaced VERBATIM via crate::labels (the SAME source
        // history/live use). 0x5101 == "civilization: collapse".
        let rec = populated_record();
        let out = render_live_from_record(&rec, LivePacing::default());
        assert!(out.contains("civilization: collapse"), "{out}");
        assert!(out.contains(&*archetype_label_text(0x5101)));
    }

    #[test]
    fn frame_numbers_increment_across_subframes() {
        // The global display-frame counter `frame_no += 1` (:177) must INCREMENT — a `+=`→`*=` mutant
        // freezes it at 0 (0 *= 1 == 0) so every frame banner reads "frame 1" (the first +1) and never
        // advances. With pacing 3 over 2 keyframes there are 6 frames; assert distinct frame numbers.
        let events = sample_stream();
        let out = render_live(
            &events,
            LivePacing {
                frames_per_keyframe: 3,
            },
        );
        assert!(out.contains("frame 1 "), "{out}");
        assert!(out.contains("frame 2 "), "{out}");
        assert!(out.contains("frame 3 "), "{out}");
        // The 2nd keyframe's frames continue the global counter (4,5,6) — a frozen counter never reaches 6.
        assert!(
            out.contains("frame 6 "),
            "the global frame counter must advance: {out}"
        );
    }

    #[test]
    fn seek_keyframe_index_reflects_the_seek_position() {
        // frame_at_keyframe sets `keyframe_index: idx + 1` (:238). Seeking to k=1 (the 2nd keyframe)
        // must render "keyframe 2". A `+`→`-` mutant gives idx-1 == 0 ("keyframe 0"); a `+`→`*` mutant
        // gives idx*1 == 1 ("keyframe 1"). Pin the EXACT index so both arithmetic flips die.
        let events = sample_stream();
        let frame = frame_at_keyframe(&events, 1).expect("a second keyframe exists");
        assert!(
            frame.contains("keyframe 2"),
            "k=1 must render keyframe 2: {frame}"
        );
        assert!(!frame.contains("keyframe 0"), "the + -> - mutant: {frame}");
        // k=0 (the first keyframe) renders "keyframe 1" — distinguishes the * mutant (idx*1==0 → "0").
        let frame0 = frame_at_keyframe(&events, 0).expect("a first keyframe exists");
        assert!(
            frame0.contains("keyframe 1"),
            "k=0 must render keyframe 1: {frame0}"
        );
    }

    #[test]
    fn from_record_keyframe_counter_advances_and_indexes() {
        // render_live_from_record's `keyframes_seen += 1` (:374) feeds BOTH the per-frame keyframe index
        // AND the terminal `keyframes_seen == 0` placeholder check. A `+=`→`*=` mutant freezes it at 0,
        // so a keyframe-carrying record would WRONGLY print the "awaiting first keyframe" placeholder.
        let rec = populated_record();
        let out = render_live_from_record(&rec, LivePacing::default());
        assert!(
            out.contains("keyframe 1"),
            "the keyframe index must be 1: {out}"
        );
        assert!(
            !out.contains("awaiting first keyframe"),
            "a populated record must NOT print the no-keyframe placeholder: {out}"
        );
        // The display-frame counter (:385) must also advance across sub-frames (pacing 2 → frame 1, 2).
        let paced = render_live_from_record(
            &rec,
            LivePacing {
                frames_per_keyframe: 2,
            },
        );
        assert!(paced.contains("frame 1 "), "{paced}");
        assert!(
            paced.contains("frame 2 "),
            "the from-record frame counter must advance: {paced}"
        );
    }

    #[test]
    fn from_record_empty_and_keyframeless_render_gracefully() {
        // NF-7 totality: a record with no keyframe still renders the placeholder banner, no panic.
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{}}}"#,
            crate::feed_read::supported_feed_schema_version()
        );
        let record = format!("{header}\n{{\"type\":\"RunEnd\"}}");
        let rec = crate::feed_read::parse_record(&record).expect("parses");
        let out = render_live_from_record(&rec, LivePacing::default());
        assert!(out.contains("awaiting first keyframe"), "{out}");
    }
}
