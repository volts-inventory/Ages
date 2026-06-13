//! `mirror` — the UI-side MIRROR of the live feed (REQUIREMENTS-TUI.md G-1/D-3, §14 H-3/H-3a/H-4,
//! §2 C-17).
//!
//! The mirror is the consumer-side fold of the byte stream the kernel produces: it drains the bounded
//! UI channel (the [`String`] lines [`crate::seam::TeeSink`] forwards), parses each line through the
//! `ages_tellings::feed_read` view layer, and folds it into a BOUNDED live state the panes read. It is
//! READ-ONLY (G-1/D-3): it NEVER mutates a `WorldState`; it is a pure deterministic fold over the bytes,
//! so a re-render at a fixed canvas is byte-stable (D-3). It owns no run-determining state.
//!
//! What it holds (bounded — O(capacity), so a continuous run is consumable without loading it whole,
//! mirroring `feed_read::read_window`):
//! - the LATEST committed render snapshot (a [`RenderStateView`]), adopted at each keyframe;
//! - the keyframe `macro_tick` + committed epoch class string (C-17 — read VERBATIM from the keyframe,
//!   never a renderer classification);
//! - a bounded ring of the most recent parsed events (the log / beat-driven panes);
//! - the keyframe count, the latest beat label, and the terminal status (running / ended / aborted).
//!
//! # H-3 resync prefix
//!
//! A freshly-attached subscriber is given `header + latest keyframe + the events FROM that keyframe
//! forward to the live cursor`. The mirror models this with [`MirrorState::resync_prefix`]: it returns
//! the header view, the latest adopted keyframe (if any), and the bounded run of events the mirror has
//! retained SINCE that keyframe — so a late drain reconstructs a complete state and never a mid-event
//! fragment, and never misses the beats that fell between the latest keyframe and the next live event
//! (H-3). This prefix is a UI-CHANNEL SUBSCRIBER AFFORDANCE only; it is OUTSIDE the H-2 byte-identity
//! scope (which covers the emit-order `--out` feed).
//!
//! `doc_markdown` (pedantic) fires on the dense requirement-ID jargon; a module-scoped allow is cleaner
//! than backticking every token (mirrors `crates/tui/src/lib.rs`).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code. Set at the
// module file head so the policy holds regardless of the crate-root attributes (the orchestrator adds
// the `pub mod mirror;` declaration, L274).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::collections::VecDeque;

use ages_tellings::feed_read::{
    parse_header, parse_record, EventView, FeedReadError, HeaderView, RenderStateView,
};

// Parsing ONE event line: this crate does not (and must not) depend on `serde_json` directly — the
// `feed_read` view layer owns the deserialize. There is no public single-event-line parser, so we parse
// a lone event line by re-using `parse_record` over a 2-line mini-record (the retained header line +
// the event line) and taking its single event. This stays on the PUBLIC `feed_read` API, inherits its
// schema gate + forward-compat (`Unknown`) handling, and is O(1) per line (two lines parsed). The header
// line is retained verbatim for exactly this re-fold (and is the D-2 leading line).

/// The default bound on the mirror's recent-events ring (the log / beat-driven panes are bounded — D-3).
/// Large enough to comfortably span several keyframes of beats so the H-3 since-keyframe replay is
/// complete in practice, small enough that a continuous run stays O(1) in memory.
pub const DEFAULT_EVENT_RING_CAPACITY: usize = 1024;

/// The terminal status the mirror notes — the FEED's terminal beat, read-only (H-4). The mirror never
/// aborts the run; it only REPORTS the terminal event the byte stream carried.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MirrorTerminal {
    /// No terminal beat seen yet — the run (or the drain) is still live.
    Running,
    /// A clean `RunEnd` beat was seen (T-4) — the run ended cleanly; exit code is clean (H-4).
    Ended,
    /// A `RunAborted` beat was seen (H-4) — the run faulted. `cause` is the abort-cause tag string read
    /// VERBATIM from the beat (e.g. `"ConservationResidual"` / `"AdmissibilityExhausted"` /
    /// `"PanicUnwind"`); the consumer surfaces the persistent "run aborted: ‹cause›" banner and exits
    /// non-zero. A truncated stream with NO terminal beat stays [`MirrorTerminal::Running`] — the
    /// consumer falls back to the D-4(d) "end of stream (partial record)" floor.
    Aborted {
        /// The abort cause tag, read verbatim from the `RunAborted` beat (H-4).
        cause: String,
    },
}

/// One parsed feed line the mirror retained, tagged with its 1-based stream position so the H-3
/// since-keyframe replay can be computed (the cursor is a feed-order position, not wall-clock).
#[derive(Clone, Debug, PartialEq)]
pub struct MirrorEvent {
    /// The 1-based feed-order index of this event (the header is position 0; the first event is 1).
    pub seq: u64,
    /// The parsed event view (a forward-compatible `EventView::Unknown` for an unrecognized type — the
    /// D-4(a) ignore-and-log path; the mirror retains it so the count/log stay faithful).
    pub event: EventView,
}

/// The UI-side mirrored live state — a bounded, read-only fold over the feed byte stream (G-1/D-3).
///
/// Construct with [`MirrorState::new`] (it ingests the header line first — D-2), then feed each
/// subsequent NDJSON line via [`MirrorState::ingest_line`]. The pane read-accessors expose the latest
/// snapshot, the keyframe/epoch/status, the recent events, and the H-3 resync prefix. The mirror NEVER
/// mutates a `WorldState`; folding the same bytes always yields the same state (deterministic — D-3).
#[derive(Clone, Debug)]
pub struct MirrorState {
    /// The leading header (D-2) — always retained; the identity axes the panes read for the badge.
    header: HeaderView,
    /// The RAW header line, retained verbatim so each lone event line can be parsed via `parse_record`
    /// over a 2-line mini-record (the public-API single-line parse — see the module note).
    header_line: String,
    /// The latest committed render snapshot, adopted at the most recent keyframe (`None` before any
    /// keyframe — the D-4(e) header-only / awaiting-first-keyframe state).
    latest_snapshot: Option<RenderStateView>,
    /// The macro-tick of the latest adopted keyframe (`0` before any keyframe — C-17).
    keyframe_macro_tick: u64,
    /// The committed epoch class string of the latest keyframe, read VERBATIM (C-17 — never a renderer
    /// classification). Empty before any keyframe.
    keyframe_epoch: String,
    /// The feed-order position of the latest adopted keyframe (`0` before any keyframe). The H-3
    /// resync prefix replays the retained events with `seq > keyframe_seq`.
    keyframe_seq: u64,
    /// The number of keyframes adopted so far (the "k / N" anchor count — feed order, K-12).
    keyframe_count: u64,
    /// The most recent VERBATIM beat archetype label id surfaced (`None` if no beat yet).
    latest_beat_label: Option<u16>,
    /// The terminal status — the feed's terminal beat (H-4), read-only.
    terminal: MirrorTerminal,
    /// The next feed-order sequence number to assign (the header consumed position 0).
    next_seq: u64,
    /// The bounded ring of the most recent retained events, in feed order (oldest first — D-3).
    events: VecDeque<MirrorEvent>,
    /// The ring bound (the maximum number of recent events retained).
    capacity: usize,
    /// How many recognized events slid out the FRONT of the ring (a TAIL indicator, mirroring
    /// `feed_read::FeedWindow::dropped`).
    ring_dropped: u64,
    /// How many lines the mirror skipped-and-logged as malformed (D-4(d) corrupt-line path) — a bounded
    /// counter so the consumer can surface "N corrupt lines skipped" without retaining them.
    malformed_skipped: u64,
}

impl MirrorState {
    /// Build a mirror from the leading HEADER line (D-2) with the default event-ring bound.
    ///
    /// # Errors
    ///
    /// Returns the [`FeedReadError`] from [`parse_header`] if `header_line` is not a parseable,
    /// version-matching header (the split gate — a feed-schema mismatch is refused here, before any
    /// event is folded; the consumer degrades-with-banner per D-4(f)).
    pub fn new(header_line: &str) -> Result<Self, FeedReadError> {
        Self::with_capacity(header_line, DEFAULT_EVENT_RING_CAPACITY)
    }

    /// Build a mirror from the leading HEADER line with an explicit event-ring bound (`>= 1`; a `0` bound
    /// is clamped to `1` so the ring is never degenerate).
    ///
    /// # Errors
    ///
    /// Returns the [`FeedReadError`] from [`parse_header`] (see [`MirrorState::new`]).
    pub fn with_capacity(header_line: &str, capacity: usize) -> Result<Self, FeedReadError> {
        let header = parse_header(header_line)?;
        Ok(Self {
            header,
            header_line: header_line.to_string(),
            latest_snapshot: None,
            keyframe_macro_tick: 0,
            keyframe_epoch: String::new(),
            keyframe_seq: 0,
            keyframe_count: 0,
            latest_beat_label: None,
            terminal: MirrorTerminal::Running,
            next_seq: 1,
            events: VecDeque::new(),
            capacity: capacity.max(1),
            ring_dropped: 0,
            malformed_skipped: 0,
        })
    }

    /// Fold ONE subsequent NDJSON event line into the mirror (the header is consumed by the constructor).
    ///
    /// Robustness (D-4): a blank line is ignored; a malformed line is SKIPPED-AND-COUNTED (the D-4(d)
    /// corrupt-line path — never a crash, the fold continues); an unrecognized event `type` folds as
    /// [`EventView::Unknown`] (the D-4(a) ignore-and-log path — it is retained so the count/log stay
    /// faithful, but adopts no snapshot). A keyframe adopts the latest snapshot / epoch / macro-tick
    /// (C-17, read verbatim); a beat updates the latest label; a `RunEnd` / `RunAborted` sets the
    /// terminal status (H-4). Returns `true` if the line parsed into an event, `false` if it was blank
    /// or skipped-as-malformed.
    pub fn ingest_line(&mut self, line: &str) -> bool {
        if line.trim().is_empty() {
            return false;
        }
        // Parse the lone event line via the PUBLIC `feed_read` API: a 2-line mini-record (the retained
        // header line + this event line). `parse_record` applies the same schema gate + forward-compat
        // `Unknown` handling, so an unknown future type folds (D-4(a)) rather than erroring. We take the
        // single parsed event; any parse failure is the D-4(d) corrupt-line path (skip + count).
        let mini = format!("{}\n{}", self.header_line, line);
        match parse_record(&mini) {
            Ok(record) => match record.events.into_iter().next() {
                Some(event) => {
                    self.fold_event(event);
                    true
                }
                // A blank/comment-only second line yields no event — treat as ignored (not malformed).
                None => false,
            },
            Err(_e) => {
                // D-4(d): a corrupt interior line is skipped-and-logged (counted), never a crash.
                self.malformed_skipped = self.malformed_skipped.saturating_add(1);
                false
            }
        }
    }

    /// Fold a whole record (header + events) at once — the convenience entry for a record already in
    /// memory (e.g. a synthetic test feed, or a one-shot ingest). Folds each event via the same path as
    /// [`MirrorState::ingest_line`].
    ///
    /// # Errors
    ///
    /// Returns the [`FeedReadError`] from [`parse_record`] (empty / no-header / schema-mismatch /
    /// malformed-line). On success the mirror reflects every event in the record.
    pub fn from_record(ndjson: &str) -> Result<Self, FeedReadError> {
        let record = parse_record(ndjson)?;
        // Re-build the header line to seed the mirror, then fold the parsed events. The header line is
        // the first non-blank line of the record (parse_record already validated it).
        let header_line = ndjson
            .lines()
            .find(|l| !l.trim().is_empty())
            .ok_or(FeedReadError::Empty)?;
        let mut mirror = Self::new(header_line)?;
        for event in record.events {
            mirror.fold_event(event);
        }
        Ok(mirror)
    }

    /// The pure fold of ONE parsed event into the bounded state (shared by the line and record paths).
    fn fold_event(&mut self, event: EventView) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);

        match &event {
            EventView::Keyframe {
                macro_tick,
                epoch,
                render_state,
            } => {
                // Adopt the latest committed snapshot / epoch / macro-tick (C-17, read VERBATIM). This is
                // a read-only mirror of the committed render projection — no WorldState is touched (G-1).
                self.latest_snapshot = Some(render_state.clone());
                self.keyframe_macro_tick = *macro_tick;
                self.keyframe_epoch.clear();
                self.keyframe_epoch.push_str(epoch);
                self.keyframe_seq = seq;
                self.keyframe_count = self.keyframe_count.saturating_add(1);
                // A keyframe opens a fresh beat window for the H-3 since-keyframe log.
                self.latest_beat_label = None;
            }
            EventView::Beat { archetype_label } => {
                self.latest_beat_label = Some(*archetype_label);
            }
            EventView::RunEnd => {
                self.terminal = MirrorTerminal::Ended;
            }
            EventView::RunAborted { cause } => {
                self.terminal = MirrorTerminal::Aborted {
                    cause: cause.clone(),
                };
            }
            // D-4(a): forward-compatible unknown types + the other recognized-but-snapshot-less events
            // (PromotionDeferred / Diagnostic) are retained for the log but adopt no snapshot.
            EventView::PromotionDeferred { .. }
            | EventView::Diagnostic { .. }
            | EventView::Unknown => {}
        }

        self.push_event(MirrorEvent { seq, event });
    }

    /// Push an event into the bounded ring, dropping the oldest (and counting it) when full (D-3).
    fn push_event(&mut self, event: MirrorEvent) {
        if self.events.len() >= self.capacity {
            // The front (oldest) slides out — a bounded ring, mirroring `feed_read::FeedWindow`.
            if self.events.pop_front().is_some() {
                self.ring_dropped = self.ring_dropped.saturating_add(1);
            }
        }
        self.events.push_back(event);
    }

    // ---- read accessors the panes use -------------------------------------------------------------

    /// The leading header (D-2) — the identity axes the panes read (seed, cells, fingerprints).
    #[must_use]
    pub fn header(&self) -> &HeaderView {
        &self.header
    }

    /// The latest committed render snapshot, adopted at the most recent keyframe — the map / panes draw
    /// from this. `None` before any keyframe (the D-4(e) header-only / awaiting-first-keyframe state).
    #[must_use]
    pub fn latest_snapshot(&self) -> Option<&RenderStateView> {
        self.latest_snapshot.as_ref()
    }

    /// The macro-tick of the latest adopted keyframe (`0` before any keyframe — C-17).
    #[must_use]
    pub fn keyframe_macro_tick(&self) -> u64 {
        self.keyframe_macro_tick
    }

    /// The committed epoch class string of the latest keyframe, read VERBATIM (C-17). Empty before any
    /// keyframe.
    #[must_use]
    pub fn keyframe_epoch(&self) -> &str {
        &self.keyframe_epoch
    }

    /// The number of keyframes adopted so far (the anchor count — feed order, K-12).
    #[must_use]
    pub fn keyframe_count(&self) -> u64 {
        self.keyframe_count
    }

    /// The most recent VERBATIM beat archetype label id (`None` if no beat since the last keyframe).
    #[must_use]
    pub fn latest_beat_label(&self) -> Option<u16> {
        self.latest_beat_label
    }

    /// The terminal status — the feed's terminal beat (H-4), read-only. The consumer keys the exit code
    /// and the abort banner on this.
    #[must_use]
    pub fn terminal(&self) -> &MirrorTerminal {
        &self.terminal
    }

    /// `true` once a terminal beat (`RunEnd` or `RunAborted`) has been seen — the clock stops here (H-4).
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        !matches!(self.terminal, MirrorTerminal::Running)
    }

    /// The retained recent events, in feed order (oldest → newest) — the log / beat-driven panes.
    pub fn recent_events(&self) -> impl Iterator<Item = &MirrorEvent> {
        self.events.iter()
    }

    /// How many recognized events slid out the FRONT of the bounded ring (`> 0` ⇒ the log is a TAIL of
    /// the event history, not the whole stream — mirrors `feed_read::FeedWindow::dropped`).
    #[must_use]
    pub fn ring_dropped(&self) -> u64 {
        self.ring_dropped
    }

    /// How many malformed lines the mirror skipped-and-counted (D-4(d)) — the consumer surfaces this as
    /// a bounded "N corrupt lines skipped" notice without retaining the lines.
    #[must_use]
    pub fn malformed_skipped(&self) -> u64 {
        self.malformed_skipped
    }

    /// The H-3 RESYNC PREFIX for a freshly-attached subscriber: `header + latest keyframe + the events
    /// FROM that keyframe forward to the live cursor`.
    ///
    /// Returns the header, the latest adopted keyframe event (if any — `None` is the D-4(e) header-only
    /// state, in which the subscriber renders the header placeholder), and the events the mirror retains
    /// with `seq > keyframe_seq` (the since-keyframe beats — collapse beats, stance changes — that fell
    /// between the latest keyframe and the live cursor). Replaying the GAP forward (not the keyframe
    /// alone) is what keeps the beat-driven panes consistent across attach paths (H-3); a late drain thus
    /// reconstructs a complete state, never a mid-event fragment.
    ///
    /// This prefix is a UI-CHANNEL SUBSCRIBER AFFORDANCE only — it is synthesized from the mirror's
    /// retained state, NOT part of the `--out` byte stream, and OUTSIDE the H-2 byte-identity scope.
    #[must_use]
    pub fn resync_prefix(&self) -> ResyncPrefix<'_> {
        // The latest keyframe is the retained event at `keyframe_seq` (if any keyframe has been adopted
        // AND it has not yet slid out the front of the bounded ring).
        let keyframe = if self.keyframe_count == 0 {
            None
        } else {
            self.events.iter().find(|e| e.seq == self.keyframe_seq)
        };
        // The since-keyframe events: everything retained AFTER the keyframe's feed position. The
        // `seq > keyframe_seq` filter is exact within the BOUNDED ring — the H-3 "never miss a beat
        // since the keyframe" guarantee holds up to the ring capacity; if more than `capacity` beats
        // fell since the keyframe, `since` is the retained tail (the oldest were evicted), which is the
        // correct bounded-memory (D-3) trade, not a complete-since-keyframe replay.
        let since: Vec<&MirrorEvent> = self
            .events
            .iter()
            .filter(|e| e.seq > self.keyframe_seq)
            .collect();
        ResyncPrefix {
            header: &self.header,
            snapshot: self.latest_snapshot.as_ref(),
            keyframe,
            keyframe_macro_tick: self.keyframe_macro_tick,
            keyframe_epoch: &self.keyframe_epoch,
            since_keyframe: since,
        }
    }
}

/// The H-3 resync prefix a freshly-attached subscriber reconstructs from: header + latest keyframe +
/// the events since that keyframe forward to the live cursor (a borrow into the [`MirrorState`]).
///
/// Modelled so a late subscriber starts from a COMPLETE reconstructable state — never a mid-event
/// fragment — and never misses the beats that fell between the latest keyframe and the next live event
/// (H-3). A UI-channel affordance ONLY; outside the H-2 byte-identity scope.
#[derive(Clone, Debug)]
pub struct ResyncPrefix<'a> {
    /// The leading header (D-2).
    pub header: &'a HeaderView,
    /// The latest committed render snapshot (`None` ⇒ the D-4(e) header-only placeholder state).
    pub snapshot: Option<&'a RenderStateView>,
    /// The latest adopted keyframe event, if it is still retained in the bounded ring (`None` when no
    /// keyframe has been adopted yet, or it has slid out — the `snapshot` still carries its render
    /// state, so a pane renders the map regardless).
    pub keyframe: Option<&'a MirrorEvent>,
    /// The macro-tick of the latest keyframe (C-17).
    pub keyframe_macro_tick: u64,
    /// The committed epoch class string of the latest keyframe, read VERBATIM (C-17).
    pub keyframe_epoch: &'a str,
    /// The events FROM the latest keyframe forward to the live cursor (the since-keyframe beats), in
    /// feed order — replayed so beat-driven panes stay consistent across attach paths (H-3).
    pub since_keyframe: Vec<&'a MirrorEvent>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_tellings::feed_read::supported_feed_schema_version;

    /// A minimal hand-constructed header line whose `feed_schema_version` matches this build (so the
    /// split gate accepts it). Every identity axis is present (D-2) with neutral values.
    fn header_line() -> String {
        let v = supported_feed_schema_version();
        format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":4,"planet_radius":1.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
        )
    }

    /// A minimal keyframe line with an empty render-state body (every SoA vec empty, n_civ/n_cells 0).
    /// `epoch` is read verbatim. This is a valid v2 keyframe payload shape (RenderStateView).
    fn keyframe_line(macro_tick: u64, epoch: &str) -> String {
        format!(
            r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"{epoch}","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"Quiescent","climate_mode":"Quiescent","dynamo_state":"Off","n_civ":0,"n_cells":0,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[],"albedo":[],"pressure":[],"sea_level":[],"continental_area":[],"radiation_dose":[],"mineral_stocks":[],"nutrient":[],"gpp":[],"population":[],"carrying_capacity":[],"influence_peak":[],"mortality":[]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
        )
    }

    fn beat_line(label: u16) -> String {
        format!(r#"{{"type":"Beat","archetype_label":{label}}}"#)
    }

    #[test]
    fn header_only_feed_has_no_snapshot_and_runs() {
        // D-4(e): a valid header with zero events — no snapshot, status Running, empty resync prefix.
        let mirror = MirrorState::new(&header_line()).expect("header parses");
        assert!(mirror.latest_snapshot().is_none());
        assert_eq!(mirror.keyframe_count(), 0);
        assert_eq!(*mirror.terminal(), MirrorTerminal::Running);
        let prefix = mirror.resync_prefix();
        assert!(prefix.snapshot.is_none());
        assert!(prefix.keyframe.is_none());
        assert!(prefix.since_keyframe.is_empty());
    }

    #[test]
    fn schema_mismatch_header_is_refused() {
        // The split gate (D-054/D-4(f)) refuses a header whose feed_schema_version this build does not
        // support — before any event is folded.
        let bad = header_line().replace(
            &format!(
                "\"feed_schema_version\":{}",
                supported_feed_schema_version()
            ),
            "\"feed_schema_version\":65535",
        );
        let err = MirrorState::new(&bad).unwrap_err();
        assert!(matches!(err, FeedReadError::FeedSchemaMismatch { .. }));
    }

    #[test]
    fn keyframe_adopts_snapshot_epoch_and_macro_tick_verbatim() {
        let mut mirror = MirrorState::new(&header_line()).expect("header");
        assert!(mirror.ingest_line(&keyframe_line(42, "Biospheric")));
        assert_eq!(mirror.keyframe_count(), 1);
        assert_eq!(mirror.keyframe_macro_tick(), 42);
        // C-17: the epoch class is read VERBATIM from the keyframe, not reclassified.
        assert_eq!(mirror.keyframe_epoch(), "Biospheric");
        assert!(mirror.latest_snapshot().is_some());
    }

    #[test]
    fn beats_update_latest_label_and_blank_lines_are_ignored() {
        let mut mirror = MirrorState::new(&header_line()).expect("header");
        assert!(!mirror.ingest_line("   ")); // blank ignored
        assert!(mirror.ingest_line(&beat_line(9)));
        assert_eq!(mirror.latest_beat_label(), Some(9));
        // A keyframe opens a fresh beat window (latest label resets to None).
        mirror.ingest_line(&keyframe_line(1, "Civilizational"));
        assert_eq!(mirror.latest_beat_label(), None);
    }

    #[test]
    fn malformed_line_is_skipped_and_counted_never_panics() {
        // D-4(d): a corrupt interior line is dropped + counted; the fold continues.
        let mut mirror = MirrorState::new(&header_line()).expect("header");
        assert!(!mirror.ingest_line("{not valid json"));
        assert_eq!(mirror.malformed_skipped(), 1);
        // The mirror still folds the next good line.
        assert!(mirror.ingest_line(&beat_line(3)));
        assert_eq!(mirror.latest_beat_label(), Some(3));
    }

    #[test]
    fn unknown_event_type_is_retained_forward_compatibly() {
        // D-4(a): an unknown future type folds as Unknown (no crash) and is retained for the log.
        let mut mirror = MirrorState::new(&header_line()).expect("header");
        assert!(mirror.ingest_line(r#"{"type":"FutureKindFromANewerSim","whatever":1}"#));
        let last = mirror.recent_events().last().expect("one event retained");
        assert_eq!(last.event, EventView::Unknown);
    }

    #[test]
    fn terminal_runend_and_runaborted_are_recorded() {
        let mut ended = MirrorState::new(&header_line()).expect("header");
        ended.ingest_line(r#"{"type":"RunEnd"}"#);
        assert_eq!(*ended.terminal(), MirrorTerminal::Ended);
        assert!(ended.is_terminal());

        let mut aborted = MirrorState::new(&header_line()).expect("header");
        aborted.ingest_line(r#"{"type":"RunAborted","cause":"ConservationResidual"}"#);
        // H-4: the cause tag is read verbatim for the persistent abort banner.
        assert_eq!(
            *aborted.terminal(),
            MirrorTerminal::Aborted {
                cause: "ConservationResidual".to_string()
            }
        );
    }

    #[test]
    fn resync_prefix_replays_events_since_latest_keyframe() {
        // H-3: a freshly-attached subscriber gets header + LATEST keyframe + the beats since it.
        let mut mirror = MirrorState::new(&header_line()).expect("header");
        mirror.ingest_line(&keyframe_line(1, "Biospheric")); // keyframe A (older)
        mirror.ingest_line(&beat_line(1)); // since A
        mirror.ingest_line(&keyframe_line(2, "Civilizational")); // keyframe B (latest)
        mirror.ingest_line(&beat_line(7)); // since B — a collapse/stance beat
        mirror.ingest_line(&beat_line(8)); // since B

        let prefix = mirror.resync_prefix();
        // The latest keyframe is B (macro_tick 2, epoch verbatim).
        assert_eq!(prefix.keyframe_macro_tick, 2);
        assert_eq!(prefix.keyframe_epoch, "Civilizational");
        assert!(prefix.keyframe.is_some());
        assert!(prefix.snapshot.is_some());
        // The since-keyframe replay is EXACTLY the two beats after B — NOT the beat after A (that
        // belongs to the prior window) — so beat-driven panes stay consistent (H-3).
        assert_eq!(prefix.since_keyframe.len(), 2);
        for e in &prefix.since_keyframe {
            assert!(
                matches!(e.event, EventView::Beat { .. }),
                "since-keyframe events are the post-keyframe beats"
            );
        }
    }

    #[test]
    fn bounded_ring_drops_oldest_and_counts_tail() {
        // The ring is bounded: with capacity 2, the third event evicts the first (D-3) and counts it.
        let mut mirror = MirrorState::with_capacity(&header_line(), 2).expect("header");
        mirror.ingest_line(&beat_line(1));
        mirror.ingest_line(&beat_line(2));
        mirror.ingest_line(&beat_line(3));
        assert_eq!(mirror.recent_events().count(), 2);
        assert_eq!(mirror.ring_dropped(), 1);
    }

    #[test]
    fn from_record_folds_a_whole_synthetic_feed() {
        let feed = format!(
            "{}\n{}\n{}\n{}\n",
            header_line(),
            keyframe_line(5, "Biospheric"),
            beat_line(2),
            r#"{"type":"RunEnd"}"#
        );
        let mirror = MirrorState::from_record(&feed).expect("record folds");
        assert_eq!(mirror.keyframe_count(), 1);
        assert_eq!(mirror.keyframe_macro_tick(), 5);
        assert_eq!(*mirror.terminal(), MirrorTerminal::Ended);
    }
}
