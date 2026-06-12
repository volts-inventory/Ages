//! `replay/scrub.rs` — the SCRUB RENDERER for replay-seek (REQUIREMENTS-TUI.md §8 K-12 / K-12a, §11
//! C-15, §14 H-3).
//!
//! Given a [`crate::replay::mode::ReplayState`] at keyframe `k`, this module produces the frame's render
//! state AS OF that keyframe (K-12) — a deterministic, BYTE-STABLE re-render at a fixed canvas (D-3). A
//! seek SNAPS to the keyframe's reconstructed state (no interpolation, the sim is NEVER re-run from the
//! user's view, K-12); re-seeking to the same `k` re-renders byte-identically.
//!
//! # The two render paths
//!
//! 1. **Common path — the PARSED in-memory record (no re-run).** The record opened for scrubbing is
//!    already parsed into a [`RecordView`] whose keyframes carry their committed [`RenderStateView`]
//!    snapshots (C-15). [`snapshot_at_keyframe`] returns the `k`-th keyframe's snapshot DIRECTLY and
//!    [`scrub_frame`] re-renders it via the canonical faithful renderer
//!    ([`ages_tellings::render_live_from_record`] over a single-keyframe view) — a pure projection of
//!    stored values, byte-stable on re-seek (D-3). NO sim re-run, NO checkpoint needed: the keyframes
//!    are already in the record (the K-12a cadence guarantees a renderable map at keyframe resolution).
//!    This is the path the TUI uses for a record held in memory.
//!
//! 2. **Disk-stream path — a keyframe that must be RECONSTRUCTED (checkpoint-accelerated).** When a
//!    record is opened from disk and its prefix to tick `N` must be RECONSTRUCTED (rather than read from
//!    an in-memory keyframe), [`reconstruct_prefix_to_tick`] uses the checkpoint store
//!    (`ages_cli::reproduce_to_tick_via_checkpoint`, the `<rec>.ckpt` sidecar) to ACCELERATE rebuilding
//!    the prefix — resuming from the nearest provenance-matched sidecar instead of re-running from
//!    genesis. The emitted bytes are BYTE-IDENTICAL to a genesis `reproduce_to_tick` to the same target
//!    (D-124/D-131, NF-1): the checkpoint never changes the result, it only skips re-running the prefix.
//!    A missing / malformed / foreign sidecar degrades to the genesis reproduce automatically (the
//!    sidecar is pure acceleration, never a correctness dependency). The reconstructed bytes parse back
//!    to a [`RecordView`] whose keyframe `k` renders through path 1, so the disk-stream and in-memory
//!    paths converge on the SAME byte-stable frame.
//!
//!    The checkpoint-accelerated helper is gated behind the crate's `checkpoint` Cargo feature (it calls
//!    `ages_cli::reproduce_to_tick_via_checkpoint`, which `ages-cli` exposes ONLY under its own
//!    `checkpoint` feature — D-124). With the feature OFF (the default tui build) the non-accelerated
//!    [`reconstruct_prefix_to_tick`] falls back to the always-available `ages_cli::reproduce_to_tick`
//!    genesis reproduce, which is BYTE-IDENTICAL (D-124) — so the disk-stream path works either way; the
//!    feature only decides whether the sidecar accelerates the reconstruct. **The orchestrator wires the
//!    feature** by adding `checkpoint = ["ages-cli/checkpoint"]` to `crates/tui/Cargo.toml` (this module
//!    is cfg-correct WITH OR WITHOUT it).
//!
//! # Display-only / D-3 / NF-1
//!
//! Every render here is a PURE function of the stored snapshot (path 1) or of the reproduced bytes (path
//! 2, byte-identical to genesis). No clock / RNG / `HashMap`; the same `(record, k)` re-renders
//! BYTE-IDENTICALLY at a fixed canvas (D-3). This module mutates NO `WorldState` and never re-runs the
//! sim from the user's view (the path-2 reconstruct is a record-rebuild seam, not a user-visible
//! re-run, and is itself byte-identical to genesis — NF-1).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors `crates/tui/src/mirror.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt;

use ages_tellings::feed_read::{EventView, RecordView, RenderStateView};
use ages_tellings::{render_live_from_record, LivePacing};

use crate::replay::mode::ReplayState;

/// A scrub-render failure — a returned VALUE (D-4), never a panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScrubError {
    /// The requested keyframe index `k` is out of range (`>= keyframe_count`) — there is no `k`-th
    /// keyframe to snap to (e.g. a keyframe-less record, K-12 totality). Carries the requested index and
    /// the available count for the caller's banner.
    NoSuchKeyframe {
        /// The requested 0-based keyframe index.
        requested: usize,
        /// The number of keyframes available in the record.
        available: usize,
    },
}

impl fmt::Display for ScrubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScrubError::NoSuchKeyframe {
                requested,
                available,
            } => write!(
                f,
                "no keyframe at index {requested} (record has {available} keyframe(s))"
            ),
        }
    }
}

impl std::error::Error for ScrubError {}

/// The committed render snapshot AS OF the `k`-th keyframe (0-based, FEED ORDER) of a parsed record —
/// the read-only projection the panes draw the world from at a seek position (K-12).
///
/// This is the COMMON PATH (path 1): the keyframe's [`RenderStateView`] is read DIRECTLY from the parsed
/// in-memory record — no sim re-run, no checkpoint needed (the keyframes are already in the record,
/// C-15). Returns `None` when there is no `k`-th keyframe (totality — D-4).
#[must_use]
pub fn snapshot_at_keyframe(record: &RecordView, k: usize) -> Option<&RenderStateView> {
    record
        .events
        .iter()
        .filter_map(|e| match e {
            EventView::Keyframe { render_state, .. } => Some(render_state),
            _ => None,
        })
        .nth(k)
}

/// The committed render snapshot at the replay state's CURRENT cursor (K-12 — the seek position).
///
/// A convenience over [`snapshot_at_keyframe`] using [`ReplayState::cursor`]. `None` when the record has
/// no keyframe at the cursor (a keyframe-less record — D-4(e)).
#[must_use]
pub fn snapshot_at_cursor(state: &ReplayState) -> Option<&RenderStateView> {
    snapshot_at_keyframe(state.record(), state.cursor())
}

/// Re-render the frame AS OF the `k`-th keyframe (0-based, feed order) of a parsed record — the K-12
/// scrub frame, byte-stable at a fixed canvas (D-3).
///
/// The COMMON PATH (path 1): builds a single-keyframe [`RecordView`] over the `k`-th keyframe (cloned
/// from the parsed record) and renders it through the canonical faithful renderer
/// [`ages_tellings::render_live_from_record`] — a pure projection of the STORED committed snapshot
/// (atmosphere, per-civ population, the verbatim mode/epoch tags), never a kernel re-run (C-15/K-12). The
/// renderer is a pure fn of `(record, pacing)`, so re-seeking to the same `k` re-renders BYTE-IDENTICALLY
/// (D-3); the snap is to keyframe resolution with no interpolation (K-12).
///
/// # Errors
///
/// Returns [`ScrubError::NoSuchKeyframe`] when there is no `k`-th keyframe (e.g. a keyframe-less record,
/// or `k` past the last keyframe) — a returned value, never a panic (D-4).
pub fn scrub_frame(record: &RecordView, k: usize) -> Result<String, ScrubError> {
    let keyframes = record.keyframes();
    let available = keyframes.len();
    let keyframe = keyframes.get(k).ok_or(ScrubError::NoSuchKeyframe {
        requested: k,
        available,
    })?;
    // A single-keyframe view: the SAME header (the identity axes the renderer reads) + JUST the `k`-th
    // keyframe, so the faithful renderer emits exactly the one anchor frame AS OF keyframe `k`. Cloning
    // is bounded (one keyframe) and keeps this a pure, byte-stable re-render of stored values (D-3).
    let single = RecordView {
        header: record.header.clone(),
        events: vec![(*keyframe).clone()],
    };
    // The default pacing renders ONE anchor frame for the keyframe (the snapshot is pacing-independent —
    // seeking is a position, not a cadence; K-12). The output is a deterministic `String`.
    Ok(render_live_from_record(&single, LivePacing::default()))
}

/// Re-render the frame at the replay state's CURRENT cursor (K-12 — the seek position).
///
/// A convenience over [`scrub_frame`] using [`ReplayState::cursor`].
///
/// # Errors
///
/// Returns [`ScrubError::NoSuchKeyframe`] when the record has no keyframe at the cursor (D-4).
pub fn scrub_frame_at_cursor(state: &ReplayState) -> Result<String, ScrubError> {
    scrub_frame(state.record(), state.cursor())
}

/// Reconstruct a record's prefix to `target_tick` from DISK — the path-2 disk-stream reconstruct for a
/// keyframe that must be REBUILT (rather than read from an in-memory keyframe).
///
/// The emitted bytes are BYTE-IDENTICAL to a genesis `reproduce_to_tick` to the same target (D-124,
/// NF-1). The reconstructed bytes parse back to a [`RecordView`] (via
/// [`ages_tellings::feed_read::parse_record`]) whose keyframe `k` then renders through the COMMON PATH
/// ([`scrub_frame`]) — so the disk-stream and in-memory paths converge on the SAME byte-stable frame.
///
/// **Checkpoint acceleration (D-124/D-131).** Under the crate's `checkpoint` Cargo feature this resolves
/// the `<record>.ckpt` sidecar and resumes from the nearest provenance-matched checkpoint at-or-before
/// the target — recomputing only the segment `[checkpoint.tick, target)` instead of re-running from
/// genesis. WITH the feature OFF (the default tui build) it falls back to the always-available
/// `ages_cli::reproduce_to_tick` GENESIS reproduce. EITHER WAY the bytes are byte-identical (D-124): the
/// sidecar is pure acceleration, never a correctness dependency; an absent / malformed / foreign sidecar
/// is handled inside `reproduce_to_tick_via_checkpoint` by degrading to genesis.
///
/// # Errors
///
/// Returns the rendered reproduce-error string (the path/header/`reproduce_key`/I/O failure) — a
/// returned value, never a panic (D-4).
#[cfg(feature = "checkpoint")]
pub fn reconstruct_prefix_to_tick(record_path: &str, target_tick: u64) -> Result<Vec<u8>, String> {
    // The checkpoint-ACCELERATED reconstruct: resume from the provenance-matched `<rec>.ckpt` sidecar
    // when one is available (D-124/D-131). Byte-identical to the genesis path below.
    let mut writer = ages_edge::FeedWriter::new(Vec::<u8>::new());
    ages_cli::reproduce_to_tick_via_checkpoint(record_path, target_tick, &mut writer)
        .map_err(|e| e.to_string())?;
    Ok(writer.into_inner())
}

/// Reconstruct a record's prefix to `target_tick` from DISK — the path-2 disk-stream reconstruct
/// (NON-accelerated GENESIS reproduce; the `checkpoint` feature is OFF).
///
/// Identical CONTRACT to the `checkpoint`-feature form: byte-identical to a genesis `reproduce_to_tick`
/// (it IS the genesis reproduce). The two forms differ ONLY in whether the `<rec>.ckpt` sidecar
/// accelerates the reconstruct; the emitted bytes are the same (D-124). The orchestrator lights up the
/// acceleration by adding `checkpoint = ["ages-cli/checkpoint"]` to `crates/tui/Cargo.toml`.
///
/// # Errors
///
/// Returns the rendered reproduce-error string (path/header/`reproduce_key`/I/O failure) — never a panic.
#[cfg(not(feature = "checkpoint"))]
pub fn reconstruct_prefix_to_tick(record_path: &str, target_tick: u64) -> Result<Vec<u8>, String> {
    // The always-available genesis reproduce (D-003 std-only reader). BYTE-IDENTICAL to the accelerated
    // form (D-124) — the sidecar only skips re-running the prefix; it never changes the bytes.
    ages_cli::reproduce_to_tick(record_path, target_tick).map_err(|e| e.to_string())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::{parse_record, supported_feed_schema_version};

    use crate::replay::mode::{ReplayState, SeekAction};

    /// A minimal header line whose `feed_schema_version` matches this build (the split gate accepts it).
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{v}}}"#
        )
    }

    /// A keyframe line carrying a DISTINCTIVE `activity` + verbatim epoch tag so each keyframe's snapshot
    /// is identifiable in the rendered frame.
    fn keyframe_line(macro_tick: u64, epoch: &str, activity: f64) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":{activity},"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":0,"n_cells":2,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[288.0,300.0],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    /// A record with three keyframes (distinct activity per anchor) + a clean RunEnd.
    fn three_keyframe_record() -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}",
            header_line(),
            keyframe_line(0, "sterile / quiescent", 0.111),
            keyframe_line(100, "biospheric / active", 0.555),
            keyframe_line(200, "civilizational", 0.999),
            r#"{"type":"RunEnd"}"#,
        )
    }

    #[test]
    fn snapshot_at_keyframe_returns_the_kth_stored_snapshot() {
        // Path 1: the snapshot is read DIRECTLY from the parsed record — no re-run.
        let rec = parse_record(&three_keyframe_record()).expect("parses");
        let s0 = snapshot_at_keyframe(&rec, 0).expect("k=0");
        let s2 = snapshot_at_keyframe(&rec, 2).expect("k=2");
        assert_eq!(s0.global.activity, 0.111);
        assert_eq!(s2.global.activity, 0.999);
        // Out-of-range is None (totality — D-4).
        assert!(snapshot_at_keyframe(&rec, 3).is_none());
    }

    #[test]
    fn scrub_frame_renders_the_world_as_of_keyframe_k() {
        // K-12: the frame at `k` carries that keyframe's committed facts (epoch + activity).
        let rec = parse_record(&three_keyframe_record()).expect("parses");
        let f0 = scrub_frame(&rec, 0).expect("k=0");
        let f2 = scrub_frame(&rec, 2).expect("k=2");
        assert!(f0.contains("sterile / quiescent"));
        assert!(f0.contains("activity=0.111000"));
        assert!(f2.contains("civilizational"));
        assert!(f2.contains("activity=0.999000"));
        // The two seek frames differ — seeking re-renders a DIFFERENT keyframe (K-12 snap, no interp).
        assert_ne!(f0, f2);
    }

    #[test]
    fn re_seeking_to_the_same_k_is_byte_identical() {
        // D-3: a re-render at a fixed canvas is byte-stable — re-seeking to the same `k` is identical.
        let rec = parse_record(&three_keyframe_record()).expect("parses");
        let a = scrub_frame(&rec, 1).expect("k=1");
        let b = scrub_frame(&rec, 1).expect("k=1 again");
        assert_eq!(
            a, b,
            "re-seek to the same keyframe re-renders byte-identically"
        );
    }

    #[test]
    fn scrub_frame_out_of_range_is_a_returned_error_not_a_panic() {
        // D-4: an out-of-range `k` is a RETURNED ScrubError, never a panic.
        let rec = parse_record(&three_keyframe_record()).expect("parses");
        let err = scrub_frame(&rec, 99).unwrap_err();
        assert_eq!(
            err,
            ScrubError::NoSuchKeyframe {
                requested: 99,
                available: 3,
            }
        );
        // A keyframe-less record: every seek is NoSuchKeyframe with available == 0.
        let header_only = format!("{}\n{}", header_line(), r#"{"type":"RunEnd"}"#);
        let rec0 = parse_record(&header_only).expect("header-only parses");
        let err0 = scrub_frame(&rec0, 0).unwrap_err();
        assert!(matches!(
            err0,
            ScrubError::NoSuchKeyframe { available: 0, .. }
        ));
    }

    #[test]
    fn scrub_cursor_helpers_track_the_replay_state() {
        // The cursor helpers render AS OF the ReplayState's K-12 seek position.
        let mut st = ReplayState::from_record(&three_keyframe_record()).expect("parses");
        st.apply(SeekAction::SeekLast);
        let snap = snapshot_at_cursor(&st).expect("cursor snapshot");
        assert_eq!(snap.global.activity, 0.999, "G -> last keyframe snapshot");
        let frame = scrub_frame_at_cursor(&st).expect("cursor frame");
        assert!(frame.contains("civilizational"));
        st.apply(SeekAction::SeekFirst);
        let frame0 = scrub_frame_at_cursor(&st).expect("cursor frame");
        assert!(frame0.contains("sterile / quiescent"));
    }

    #[test]
    fn disk_stream_reconstruct_is_byte_identical_to_genesis() {
        // Path 2 (D-124): the disk-stream reconstruct to tick N is byte-identical to a genesis
        // reproduce_to_tick — WITH the checkpoint feature OFF this IS the genesis path, and the contract
        // is that turning the feature ON (sidecar acceleration) does NOT change the bytes. Drive a real
        // run, write it to a temp file, reconstruct its prefix, and assert byte-identity to the
        // always-available genesis reproduce.
        let bytes = ages_cli::run_to_bytes(7, Some(16), 16, ages_cli::ConstantsProfile::Default)
            .expect("run produces a record");
        let dir = std::env::temp_dir().join(format!("ages_scrub_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("rec.ndjson");
        std::fs::write(&path, &bytes).expect("write record");
        let path_str = path.to_str().expect("utf-8 path");

        let target = 8u64;
        let reconstructed = reconstruct_prefix_to_tick(path_str, target).expect("reconstruct");
        let genesis = ages_cli::reproduce_to_tick(path_str, target).expect("genesis reproduce");
        assert_eq!(
            reconstructed, genesis,
            "the disk-stream reconstruct is byte-identical to the genesis reproduce (D-124)"
        );

        // The reconstructed bytes parse back to a record whose keyframe 0 renders through the common
        // path — the disk-stream and in-memory paths converge on the same byte-stable frame.
        let ndjson = String::from_utf8(reconstructed).expect("utf-8 record");
        let rec = parse_record(&ndjson).expect("reconstructed record parses");
        if rec.keyframes().is_empty() {
            // A very short prefix may carry no keyframe yet — then there is nothing to scrub (D-4).
            assert!(scrub_frame(&rec, 0).is_err());
        } else {
            let frame_a = scrub_frame(&rec, 0).expect("k=0 frame");
            let frame_b = scrub_frame(&rec, 0).expect("k=0 frame again");
            assert_eq!(frame_a, frame_b, "re-render byte-stable (D-3)");
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
