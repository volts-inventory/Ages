//! M8-H2-ACCEPTANCE (M8.10) — the §1 G-4 / §14 D-4(a-f) FEED-CONTRACT ROBUSTNESS acceptance.
//!
//! REQUIREMENTS-TUI.md D-4 mandates that the TUI renderers treat the feed as append-only and possibly
//! partial / forward-versioned, and NEVER crash or hang on a malformed or unexpected record — each case
//! renders BEST-EFFORT plus a bounded NOTICE. This integration test feeds the TUI renderers (the §10
//! whole-frame dump `noninteractive::dump_record`, the mirror fold `MirrorState`, the §4 map / data-tab
//! panes over a snapshot, and the log notice surface) each malformed input and asserts:
//!   1. NO PANIC — the call RETURNS (the renderers are pure / total — D-4 / NF-7, so a returned value IS
//!      the no-crash AND no-hang proof: a total fn that returns cannot have hung). We use NO threads /
//!      timeouts: a hang is not plausible for a pure non-looping fn, so a returned value is sufficient.
//!   2. a NOTICE / PLACEHOLDER is present (best-effort + bounded notice — never blank / broken).
//!   3. the output is BOUNDED (the notice count / frame size is finite — no unbounded growth).
//!
//! The six D-4 cases:
//!   (a) a malformed / garbage NDJSON line MID-record — SKIPPED-AND-COUNTED, a "N corrupt lines skipped"
//!       notice; the fold continues (D-4(d) corrupt-interior-line path).
//!   (b) an UNKNOWN event `"type"` — folded as `EventView::Unknown` (forward-compat, D-4(a)); ignored for
//!       snapshot adoption, the stream still renders.
//!   (c) a feed-schema-version MISMATCH — the split gate REFUSES it as a `FeedReadError::FeedSchemaMismatch`
//!       VALUE (the degrade-with-banner discipline, D-4(f)) — a returned error, never a panic.
//!   (d) a TRUNCATED record (no `RunEnd` / `RunAborted`) — the §10 dump emits the last frame PLUS the
//!       "end of stream (partial record)" notice and the non-zero truncation exit floor (D-4(d) / H-4).
//!   (e) a HEADER-ONLY record (valid header, zero events) — the all-placeholder render + the "empty record"
//!       notice (D-4(e)); the map renders its all-unknown placeholder, never a default Earth.
//!   (f) a PARTIAL / EMPTY record (no header / no lines) — refused as `FeedReadError::Empty` / `NoHeader`
//!       VALUE, never a panic.
//!
//! Domain jargon (D-4, G-4, RenderStateView, feed_schema, keyframe, NDJSON, …) floods `doc_markdown`; a
//! file-scoped allow is cleaner than backticking every prose token (LEARNINGS §D — each integration-test
//! file is its own crate root, allow after the `//!` doc, before any `use`).
#![allow(clippy::doc_markdown)]
// Integration-test code legitimately uses unwrap/expect/panic for fixture setup + assertions (LEARNINGS §D).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use ages_tellings::feed_read::{
    parse_record, supported_feed_schema_version, EventView, FeedReadError, RenderStateView,
};

use ages_tui::lifecycle::EXIT_PARTIAL_RECORD;
use ages_tui::mirror::{MirrorState, MirrorTerminal};
use ages_tui::noninteractive::{dump_record, DumpConfig, DumpError};
use ages_tui::panes::log::log_lines;
use ages_tui::panes::map::render_map_pane;
use ages_tui::regions::default_frame;
use ages_tui::tabs::science::render_science_tab;

/// A minimal VALID header line for THIS build (the split gate accepts it — its `feed_schema_version`
/// matches `supported_feed_schema_version()`). Mirrors the fixture in `crates/tui/src/noninteractive.rs`.
fn header_line() -> String {
    let v = supported_feed_schema_version();
    format!(
        r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":{v}}}"#
    )
}

/// A header line whose `feed_schema_version` is a value THIS build does NOT recognize (D-4(f) mismatch).
/// `65535` is reserved-far-future so it never collides with the supported version.
fn mismatched_header_line() -> String {
    r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":65535}"#
        .to_string()
}

/// A minimal keyframe line at `macro_tick` with an empty (genesis) render-state body — the same shape the
/// `noninteractive` / `mirror` fixtures use, so the panes have a snapshot to draw a best-effort frame from.
fn keyframe_line(macro_tick: u64) -> String {
    format!(
        r#"{{"type":"Keyframe","macro_tick":{macro_tick},"epoch":"biospheric_active","render_state":{{"global":{{"activity":0.0,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":0,"n_cells":2,"atmosphere":{{"atmospheric_volatile":0.0,"free_oxygen":0.0,"atmospheric_co2":0.0,"mean_pressure":0.0}},"planet_card":{{"modeled":false,"moon_count":0,"axial_obliquity_deg":0.0,"day_length":0.0,"orbital_period":0.0}}}},"map":{{"surface_temp":[288.0,300.0],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]}},"biosphere":[],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}}}"#
    )
}

/// Fold a whole record into a mirror via `ingest_line` (the per-line robustness path), returning the
/// mirror. This NEVER panics on a malformed line — a corrupt line is skipped-and-counted (D-4). The header
/// (first non-blank line) seeds the mirror; on a header-schema mismatch this returns the error VALUE.
fn fold_lines(record: &str) -> Result<MirrorState, FeedReadError> {
    let header = record
        .lines()
        .find(|l| !l.trim().is_empty())
        .ok_or(FeedReadError::Empty)?;
    let mut mirror = MirrorState::new(header)?;
    // Fold every subsequent line (skip the header). A malformed line is skipped-and-counted INSIDE
    // ingest_line — the loop simply continues; no panic, no hang (a finite line set).
    for line in record.lines().skip_while(|l| l.trim().is_empty()).skip(1) {
        mirror.ingest_line(line);
    }
    Ok(mirror)
}

/// The §10 log surface for a mirror, at a fixed small log canvas — the bounded NOTICE surface (D-4).
fn log_for(mirror: &MirrorState) -> Vec<String> {
    log_lines(mirror, 16, 40)
}

/// Render the §4 map + a data tab over a snapshot at a fixed canvas — proves the panes render best-effort
/// (a returned `Vec`, never a panic) for the supplied (possibly placeholder) snapshot.
fn render_panes(record: &str, snapshot: Option<&RenderStateView>) {
    let regions = default_frame();
    // The map renders over the WHOLE parsed record (it reconstructs the base map from the header). A parse
    // failure is a returned value; on success the map renders rows (best-effort).
    if let Ok(rec) = parse_record(record) {
        let map = render_map_pane(&rec, regions.map);
        // BOUNDED: the map has at most the region's row count (a finite blit), never unbounded.
        assert!(
            map.len() <= usize::from(regions.map.height) + 1,
            "the map render is bounded to the region (no unbounded growth)"
        );
    }
    // A data tab over the snapshot (or an empty placeholder snapshot): a returned (list, detail), never a
    // panic — D-4 totality. With no civs the tab renders its V-6 placeholder.
    if let Some(snap) = snapshot {
        let (list, detail) = render_science_tab(snap, 0, 40);
        assert!(
            !list.is_empty() && !detail.is_empty(),
            "the data tab renders a best-effort frame (placeholder or content), never blank"
        );
    }
}

// =====================================================================================================
// D-4(a) — a malformed / garbage NDJSON line MID-record is skipped-and-counted (a bounded notice).
// =====================================================================================================

#[test]
fn d4a_malformed_interior_line_is_skipped_and_counted_never_crashes() {
    // D-4(a)/(d): a garbage line in the MIDDLE of a record is skipped-and-counted; the fold continues and
    // the surrounding valid keyframes still adopt. The log surfaces the bounded "N corrupt lines skipped"
    // notice. No panic (the call returns) and no hang (a finite line set, pure fold).
    let record = format!(
        "{}\n{}\n{}\n{}\n{}\n",
        header_line(),
        keyframe_line(0),
        "this is not json at all — a garbage interior line {{{",
        keyframe_line(6),
        r#"{"type":"RunEnd"}"#,
    );

    // The mirror fold: the garbage line is counted, the valid keyframes still fold (returned, no panic).
    let mirror = fold_lines(&record).expect("valid header seeds the mirror");
    assert_eq!(
        mirror.malformed_skipped(),
        1,
        "exactly one interior garbage line is skipped-and-counted (D-4(d))"
    );
    assert_eq!(
        mirror.keyframe_count(),
        2,
        "the two valid keyframes around the garbage line still folded (best-effort continues)"
    );
    assert_eq!(
        mirror.terminal(),
        &MirrorTerminal::Ended,
        "the clean RunEnd still folded"
    );

    // The bounded NOTICE: the log surfaces the corrupt-line count.
    let log = log_for(&mirror);
    assert!(
        log.iter().any(|l| l.contains("corrupt lines skipped")),
        "the log surfaces the bounded corrupt-line notice (D-4(d)), got {log:?}"
    );

    // The §10 whole-frame dump over the SAME record returns a frame (no panic, no hang) — best-effort.
    let mut out = Vec::new();
    let outcome =
        dump_record(&record, DumpConfig::default(), &mut out).expect("dump returns a frame");
    assert!(
        !out.is_empty(),
        "the dump renders a best-effort frame past the garbage line"
    );
    assert_eq!(outcome.terminal, MirrorTerminal::Ended);

    render_panes(&record, mirror.latest_snapshot());
}

// =====================================================================================================
// D-4(b) — an UNKNOWN / future event `"type"` is ignored-and-logged (forward-compat), never an abort.
// =====================================================================================================

#[test]
fn d4b_unknown_event_type_folds_as_unknown_never_crashes() {
    // D-4(a): a future event type this build does not recognize folds as EventView::Unknown — it is NOT a
    // parse error (so it is NOT counted as a corrupt line), adopts no snapshot, and the stream renders
    // best-effort. The surrounding keyframes still adopt. No panic.
    let record = format!(
        "{}\n{}\n{}\n{}\n",
        header_line(),
        keyframe_line(0),
        r#"{"type":"SomeFutureBeatTypeFromANewerSim","payload":42,"nested":{"a":1}}"#,
        r#"{"type":"RunEnd"}"#,
    );

    // The unknown line parses as Unknown (a forward-compat VALUE), NOT a malformed skip.
    let rec =
        parse_record(&record).expect("unknown types parse as Unknown, never an error (D-4(a))");
    assert!(
        rec.events.iter().any(|e| matches!(e, EventView::Unknown)),
        "the unknown event type folds as EventView::Unknown (forward-compat)"
    );

    let mirror = fold_lines(&record).expect("header seeds");
    assert_eq!(
        mirror.malformed_skipped(),
        0,
        "an UNKNOWN type is NOT a corrupt line — it is forward-compat, not skipped-as-malformed"
    );
    assert_eq!(
        mirror.keyframe_count(),
        1,
        "the valid keyframe still folded around the unknown event"
    );

    // The whole-frame dump renders best-effort past the unknown event (no panic, no hang).
    let mut out = Vec::new();
    dump_record(&record, DumpConfig::default(), &mut out)
        .expect("dump renders past the unknown event");
    assert!(!out.is_empty());

    render_panes(&record, mirror.latest_snapshot());
}

// =====================================================================================================
// D-4(c)/(f) — a feed-schema-version MISMATCH is refused as a VALUE (degrade-with-banner), never a panic.
// =====================================================================================================

#[test]
fn d4f_schema_mismatch_is_a_returned_value_not_a_panic() {
    // D-4(f): a header whose feed_schema_version this build does not recognize is REFUSED by the split gate
    // as a FeedReadError::FeedSchemaMismatch VALUE — the degrade discipline (the consumer shows the
    // best-effort banner and never silently asserts a faithful re-render). A returned error IS the
    // no-crash / no-hang proof.
    let record = format!(
        "{}\n{}\n{}\n",
        mismatched_header_line(),
        keyframe_line(0),
        r#"{"type":"RunEnd"}"#,
    );

    // The mirror constructor (the split gate) refuses the mismatched header as a value.
    let folded = fold_lines(&record);
    assert!(
        matches!(folded, Err(FeedReadError::FeedSchemaMismatch { .. })),
        "a schema mismatch is a returned FeedSchemaMismatch value (D-4(f)), got {folded:?}"
    );

    // The whole-frame dump surfaces the SAME refusal as a DumpError::Feed value — never a panic.
    let mut out = Vec::new();
    let dumped = dump_record(&record, DumpConfig::default(), &mut out);
    assert!(
        matches!(
            dumped,
            Err(DumpError::Feed(FeedReadError::FeedSchemaMismatch { .. }))
        ),
        "the dump surfaces the schema mismatch as a value (D-4(f)), got {dumped:?}"
    );

    // parse_record (the shared split gate) likewise refuses with the same value, before any event payload.
    assert!(matches!(
        parse_record(&record),
        Err(FeedReadError::FeedSchemaMismatch { .. })
    ));
}

// =====================================================================================================
// D-4(d) — a TRUNCATED record (no terminal beat) renders the partial-record notice + the truncation floor.
// =====================================================================================================

#[test]
fn d4d_truncated_record_renders_partial_notice_and_floor_exit() {
    // D-4(d) / H-4: a record with NO terminal beat (truncated) leaves the mirror Running; the §10 dump
    // emits the last frame PLUS the "end of stream (partial record)" notice and the non-zero truncation
    // exit floor. No panic, no hang.
    let record = format!(
        "{}\n{}\n{}\n",
        header_line(),
        keyframe_line(0),
        keyframe_line(6),
    );

    let mut out = Vec::new();
    let outcome =
        dump_record(&record, DumpConfig::default(), &mut out).expect("dump returns a frame");
    assert_eq!(
        outcome.terminal,
        MirrorTerminal::Running,
        "no terminal beat ⇒ Running (truncated)"
    );
    assert_eq!(
        outcome.exit_code(),
        EXIT_PARTIAL_RECORD,
        "a truncated record exits with the non-zero truncation floor (D-4(d))"
    );
    let text = String::from_utf8(out).expect("utf-8");
    assert!(
        text.contains("end of stream (partial record)"),
        "the truncation floor notice is present (D-4(d)), got:\n{text}"
    );

    // The mirror is left Running (the consumer keeps the last good frame — H-4).
    let mirror = fold_lines(&record).expect("header seeds");
    assert_eq!(mirror.terminal(), &MirrorTerminal::Running);
    assert!(
        mirror.latest_snapshot().is_some(),
        "the last good snapshot is retained"
    );
    render_panes(&record, mirror.latest_snapshot());
}

// =====================================================================================================
// D-4(e) — a HEADER-ONLY record renders the all-placeholder frame + the "empty record" notice.
// =====================================================================================================

#[test]
fn d4e_header_only_record_renders_all_placeholder_and_empty_notice() {
    // D-4(e): a valid header with ZERO subsequent events renders the startup placeholder frame (never a
    // blank / broken screen). No keyframe ⇒ no snapshot adopted; the log surfaces the "empty record"
    // notice; the map renders its all-unknown placeholder (a bounded, non-empty blit), never a default
    // Earth. No panic.
    let record = format!("{}\n", header_line());

    let mirror = fold_lines(&record).expect("a valid header alone seeds the mirror");
    assert_eq!(
        mirror.keyframe_count(),
        0,
        "header-only ⇒ no keyframe adopted"
    );
    assert!(
        mirror.latest_snapshot().is_none(),
        "no snapshot before any keyframe (D-4(e))"
    );

    // The bounded NOTICE: the log surfaces the "empty record" placeholder notice.
    let log = log_for(&mirror);
    assert!(
        log.iter().any(|l| l.contains("empty record")),
        "the header-only log surfaces the 'empty record' notice (D-4(e)), got {log:?}"
    );

    // The §4 map over the header-only record renders the all-unknown placeholder — a bounded, NON-EMPTY
    // blit (never blank / broken). The whole-frame dump renders the placeholder frame (no panic).
    let rec = parse_record(&record).expect("a header-only record parses");
    let regions = default_frame();
    let map = render_map_pane(&rec, regions.map);
    assert!(
        !map.is_empty(),
        "the header-only map renders the all-unknown placeholder, never blank"
    );
    assert!(
        map.len() <= usize::from(regions.map.height) + 1,
        "the placeholder map is bounded to the region (no unbounded growth)"
    );

    let mut out = Vec::new();
    let outcome =
        dump_record(&record, DumpConfig::default(), &mut out).expect("dump renders a frame");
    assert!(
        !out.is_empty(),
        "the header-only dump renders a placeholder frame, never blank"
    );
    // Header-only ⇒ no terminal beat ⇒ the truncation floor (Running) — the dump still renders, no panic.
    assert_eq!(outcome.terminal, MirrorTerminal::Running);
}

// =====================================================================================================
// D-4(f) — a PARTIAL / EMPTY record (no lines / no header) is refused as a VALUE, never a panic.
// =====================================================================================================

#[test]
fn d4_partial_empty_record_is_a_returned_value_not_a_panic() {
    // D-4: an EMPTY input (zero lines) and a HEADERLESS input (a first line that is not a header) are each
    // refused as a returned VALUE (Empty / NoHeader), never a panic / hang. The dump surfaces the same.
    // Empty record: no lines at all.
    let empty = "";
    assert!(matches!(parse_record(empty), Err(FeedReadError::Empty)));
    let mut out = Vec::new();
    assert!(matches!(
        dump_record(empty, DumpConfig::default(), &mut out),
        Err(DumpError::Feed(FeedReadError::Empty))
    ));
    assert!(
        out.is_empty(),
        "an empty record produces no frame (a value, not a partial blit)"
    );

    // Headerless record: a first line that is an EVENT, not a header — refused as NoHeader.
    let headerless = format!("{}\n", r#"{"type":"RunEnd"}"#);
    assert!(matches!(
        parse_record(&headerless),
        Err(FeedReadError::NoHeader)
    ));
    let mut out2 = Vec::new();
    assert!(matches!(
        dump_record(&headerless, DumpConfig::default(), &mut out2),
        Err(DumpError::Feed(FeedReadError::NoHeader))
    ));

    // A whitespace-only "partial" record (blank lines only) is Empty — a value, never a panic.
    let blank = "\n  \n\n";
    assert!(matches!(parse_record(blank), Err(FeedReadError::Empty)));
    let mut out3 = Vec::new();
    assert!(matches!(
        dump_record(blank, DumpConfig::default(), &mut out3),
        Err(DumpError::Feed(FeedReadError::Empty))
    ));
}
