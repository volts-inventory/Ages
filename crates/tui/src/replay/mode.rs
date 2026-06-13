//! `replay/mode.rs` — the REPLAY MODE state (REQUIREMENTS-TUI.md §8 K-12 / K-12a, §11 C-15, §14 H-3).
//!
//! This module owns the pure, display-only VIEW STATE that distinguishes a LIVE run from a REPLAY of a
//! STORED record opened for scrubbing (C-15). In replay mode the viewer SEEKS over the record's
//! keyframe index (the K-12 re-render anchors, in FEED ORDER — the same order the status line's `k / N`
//! reports, well-defined even under non-monotonic timestamps, K-12/D-4(b)). A seek is PURE view state
//! (D-3): it moves the current keyframe position `k` within `[0, keyframe_count)` and NEVER re-runs the
//! sim from the user's view — the actual re-render at `k` is byte-stable and lives in
//! [`crate::replay::scrub`].
//!
//! # The two modes (C-15)
//!
//! [`ReplayMode`] is the LIVE-vs-REPLAY discriminator. A live run has NO keyframe-seek (K-12: the `<` /
//! `>` and `g` / `G` keys are UNBOUND in live mode) — only a stored record opened for scrubbing carries
//! a [`ReplayState`] with a keyframe index and a seek cursor.
//!
//! # The seek (K-12)
//!
//! The four K-12 actions ([`SeekAction`]) step the cursor: `<` / `>` move one keyframe backward /
//! forward; `g` / `G` jump to the first / last keyframe. All four CLAMP at the ends — there is NO wrap
//! (a `<` at `k == 0` stays at `0`; a `>` at the last keyframe stays there). A record with ZERO
//! keyframes has an empty index and the cursor stays at `0` (totality, D-4 — no panic, no out-of-range).
//!
//! # Display-only / D-3 / NF-1
//!
//! [`ReplayState`] holds the PARSED record (the keyframe index is a projection of it) plus the cursor.
//! It owns NO run-determining state, mutates NO `WorldState`, and never re-runs the sim from the user's
//! view; seeking to the same `k` twice yields the same cursor, so the [`crate::replay::scrub`] re-render
//! at a fixed canvas is byte-stable (D-3). Per-tab focus / engagement / selection / scroll (K-9a/K-9b)
//! is SEPARATE viewer view-state and is preserved across a seek by the caller — it is NOT in this state
//! (a claim-3, not claim-2, concern; K-12).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors `crates/tui/src/mirror.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod replay;` + `replay/mod.rs` declaration).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use ages_tellings::feed_read::{parse_record, FeedReadError, RecordView};

/// Whether the dashboard is showing a LIVE run or REPLAYING a stored record (C-15).
///
/// The K-12 keyframe-seek keys (`<` / `>` / `g` / `G`) are active ONLY in [`ReplayMode::Replay`]; in
/// [`ReplayMode::Live`] they are UNBOUND (K-12). This is a pure display-mode discriminator — it owns no
/// run-determining state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplayMode {
    /// A live run (or a live-attach watcher) — the keyframe-seek keys are unbound (K-12).
    Live,
    /// A stored record opened for scrubbing (C-15) — the keyframe-seek keys are active (K-12).
    Replay,
}

impl ReplayMode {
    /// `true` iff this is [`ReplayMode::Replay`] — the K-12 seek keys are active only then.
    #[must_use]
    pub fn is_replay(self) -> bool {
        matches!(self, ReplayMode::Replay)
    }
}

/// One K-12 keyframe-seek action — the pure view-state transition a `<` / `>` / `g` / `G` key requests
/// (replay mode only; the keys are unbound in live mode).
///
/// Applied via [`ReplayState::apply`]; every action CLAMPS at the index ends (no wrap — K-12).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeekAction {
    /// `>` — step FORWARD one keyframe (clamps at the last keyframe; no wrap).
    SeekNext,
    /// `<` — step BACKWARD one keyframe (clamps at keyframe `0`; no wrap).
    SeekPrev,
    /// `g` — jump to the FIRST keyframe (`k == 0`).
    SeekFirst,
    /// `G` — jump to the LAST keyframe (`k == keyframe_count - 1`; `0` when the index is empty).
    SeekLast,
}

/// The REPLAY-MODE view state: a parsed stored record (C-15) plus the current keyframe seek cursor `k`.
///
/// Construct from a record's NDJSON bytes via [`ReplayState::from_record`] (or from an already-parsed
/// [`RecordView`] via [`ReplayState::new`]). The cursor starts at the FIRST keyframe (`k == 0`) — the
/// natural replay entry point — and is stepped by [`ReplayState::apply`] over the four K-12 actions,
/// always clamped to `[0, keyframe_count)` (no wrap). It is PURE view state (D-3): it never re-runs the
/// sim from the user's view; the byte-stable re-render at `k` lives in [`crate::replay::scrub`].
#[derive(Clone, Debug)]
pub struct ReplayState {
    /// The parsed stored record (C-15) — the keyframe index is a projection of its events in FEED ORDER.
    record: RecordView,
    /// The number of keyframes (re-render anchors) in the record, in feed order (the `N` of `k / N`).
    keyframe_count: usize,
    /// The current seek position — a 0-based keyframe index in `[0, keyframe_count)` (clamped; `0` when
    /// the record has no keyframe).
    cursor: usize,
}

impl ReplayState {
    /// Build a replay state from an already-parsed [`RecordView`] (C-15). The cursor starts at the first
    /// keyframe (`k == 0`); a record with no keyframe has `keyframe_count == 0` and a `0` cursor.
    #[must_use]
    pub fn new(record: RecordView) -> Self {
        let keyframe_count = record.keyframes().len();
        Self {
            record,
            keyframe_count,
            cursor: 0,
        }
    }

    /// Parse a stored record's NDJSON bytes (C-15) into a replay state, starting at the first keyframe.
    ///
    /// # Errors
    ///
    /// Returns the [`FeedReadError`] from [`parse_record`] (empty / no-header / feed-schema-mismatch /
    /// malformed-line) — a malformed record is a RETURNED error, never a panic (D-4). On a schema
    /// mismatch the keyframe payload is not deserialized (the split gate — D-054); the caller degrades
    /// with a banner (D-4(f)) rather than entering replay mode.
    pub fn from_record(ndjson: &str) -> Result<Self, FeedReadError> {
        Ok(Self::new(parse_record(ndjson)?))
    }

    /// The parsed record this replay scrubs over (C-15) — the [`crate::replay::scrub`] renderer reads
    /// the keyframe at the cursor from it.
    #[must_use]
    pub fn record(&self) -> &RecordView {
        &self.record
    }

    /// The total keyframe count (the `N` of the `k / N` status index — feed order, K-12).
    #[must_use]
    pub fn keyframe_count(&self) -> usize {
        self.keyframe_count
    }

    /// The current 0-based keyframe seek position `k` in `[0, keyframe_count)` (`0` when the index is
    /// empty). The status line shows `k + 1 / keyframe_count` (1-based for the operator).
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// `true` when the record carries at least one keyframe (a scrubbable index). A keyframe-less record
    /// (C-15 header-only / truncated) has nothing to seek — the caller renders the awaiting-keyframe
    /// placeholder (D-4(e)).
    #[must_use]
    pub fn has_keyframes(&self) -> bool {
        self.keyframe_count > 0
    }

    /// Apply a K-12 [`SeekAction`], moving the cursor with CLAMPING at the index ends (no wrap).
    ///
    /// `SeekNext` / `SeekPrev` step one keyframe forward / backward, saturating at the last / first
    /// keyframe; `SeekFirst` / `SeekLast` jump to keyframe `0` / `keyframe_count - 1`. A record with no
    /// keyframe keeps the cursor at `0` (totality, D-4). Pure view-state (D-3) — it never re-runs the
    /// sim. Returns the new cursor for the caller's convenience.
    pub fn apply(&mut self, action: SeekAction) -> usize {
        // The last valid index is `keyframe_count - 1`; an empty index pins every action at `0`.
        let last = self.keyframe_count.saturating_sub(1);
        self.cursor = match action {
            // Saturating so `>` at the last keyframe stays put (no wrap), then clamped to `last` in case
            // the index is empty (`last == 0`, `cursor == 0`).
            SeekAction::SeekNext => self.cursor.saturating_add(1).min(last),
            // Saturating so `<` at keyframe 0 stays at 0 (no wrap).
            SeekAction::SeekPrev => self.cursor.saturating_sub(1),
            SeekAction::SeekFirst => 0,
            SeekAction::SeekLast => last,
        };
        self.cursor
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::supported_feed_schema_version;

    /// A minimal header line whose `feed_schema_version` matches this build (so the split gate accepts).
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":0,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    /// A minimal keyframe line with an empty render-state body (a valid `RenderStateView` payload).
    fn keyframe_line(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    /// A record with three keyframes (feed order), a couple of interleaved beats, and a clean RunEnd.
    fn three_keyframe_record() -> String {
        format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            header_line(),
            keyframe_line(0, "SterileQuiescent"),
            r#"{"type":"Beat","archetype_label":1}"#,
            keyframe_line(100, "Biospheric"),
            r#"{"type":"Beat","archetype_label":2}"#,
            keyframe_line(200, "Civilizational"),
            r#"{"type":"RunEnd"}"#,
        )
    }

    #[test]
    fn live_mode_is_not_replay() {
        // K-12: the seek keys are active only in replay mode.
        assert!(!ReplayMode::Live.is_replay());
        assert!(ReplayMode::Replay.is_replay());
    }

    #[test]
    fn opens_a_stored_record_at_the_first_keyframe() {
        // C-15: a stored record opened for scrubbing starts at keyframe 0 with the full index.
        let st = ReplayState::from_record(&three_keyframe_record()).expect("record parses");
        assert_eq!(st.keyframe_count(), 3);
        assert_eq!(st.cursor(), 0);
        assert!(st.has_keyframes());
    }

    #[test]
    fn next_and_prev_step_and_clamp_at_the_ends() {
        // K-12: `>` / `<` step one keyframe and CLAMP at the ends (no wrap).
        let mut st = ReplayState::from_record(&three_keyframe_record()).expect("parses");
        assert_eq!(
            st.apply(SeekAction::SeekPrev),
            0,
            "< at k=0 clamps (no wrap)"
        );
        assert_eq!(st.apply(SeekAction::SeekNext), 1);
        assert_eq!(st.apply(SeekAction::SeekNext), 2);
        assert_eq!(
            st.apply(SeekAction::SeekNext),
            2,
            "> at the last keyframe clamps (no wrap)"
        );
        assert_eq!(st.apply(SeekAction::SeekPrev), 1);
    }

    #[test]
    fn first_and_last_jump_to_the_index_ends() {
        // K-12: `g` / `G` jump to the first / last keyframe.
        let mut st = ReplayState::from_record(&three_keyframe_record()).expect("parses");
        assert_eq!(st.apply(SeekAction::SeekLast), 2, "G -> last keyframe");
        assert_eq!(st.apply(SeekAction::SeekFirst), 0, "g -> first keyframe");
    }

    #[test]
    fn seeking_is_idempotent_for_a_fixed_position() {
        // D-3: re-seeking to the same `k` yields the same cursor (the byte-stable re-render anchor).
        let mut a = ReplayState::from_record(&three_keyframe_record()).expect("parses");
        let mut b = ReplayState::from_record(&three_keyframe_record()).expect("parses");
        a.apply(SeekAction::SeekLast);
        a.apply(SeekAction::SeekFirst);
        a.apply(SeekAction::SeekNext);
        b.apply(SeekAction::SeekNext);
        assert_eq!(a.cursor(), b.cursor());
    }

    #[test]
    fn keyframeless_record_clamps_every_action_at_zero() {
        // D-4 totality: a header-only / keyframe-less record (C-15) has an empty index — every seek pins
        // the cursor at 0, no panic, no out-of-range.
        let header_only = format!("{}\n{}", header_line(), r#"{"type":"RunEnd"}"#);
        let mut st = ReplayState::from_record(&header_only).expect("header-only record parses");
        assert_eq!(st.keyframe_count(), 0);
        assert!(!st.has_keyframes());
        for action in [
            SeekAction::SeekNext,
            SeekAction::SeekPrev,
            SeekAction::SeekFirst,
            SeekAction::SeekLast,
        ] {
            assert_eq!(
                st.apply(action),
                0,
                "every seek clamps at 0 on an empty index"
            );
        }
    }

    #[test]
    fn malformed_record_is_a_returned_error_not_a_panic() {
        // D-4: a malformed record is a RETURNED FeedReadError, never a panic.
        let err = ReplayState::from_record("not a record").unwrap_err();
        assert!(matches!(
            err,
            FeedReadError::NoHeader | FeedReadError::Empty | FeedReadError::MalformedLine { .. }
        ));
    }
}
