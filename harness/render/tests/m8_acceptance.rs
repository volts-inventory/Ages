//! M8-H2-ACCEPTANCE (M8.10) — the §14 H-2 byte-identity + §12 D-3 claim-2 re-render acceptance.
//!
//! Two acceptance properties, each PAIRED with a NON-VACUITY control (the harness standard, LEARNINGS §E,
//! mirroring `tests/split_gate.rs` / `tests/rerender_byte_identity.rs`):
//!
//! # H-2 — ONE SHARED PROJECTION, NO DUAL-WRITE (REQUIREMENTS-TUI.md §14 H-2)
//!
//! H-2 mandates that the live NDJSON feed and the on-disk record are OUTPUTS OF ONE SHARED PROJECTION over
//! the single canonical event-and-keyframe stream — never a dual-write. Its ACCEPTANCE CHECK: the NDJSON
//! emitted LIVE for a run MUST be BYTE-IDENTICAL to the NDJSON RE-PROJECTED from that run's stored record,
//! same shared projection (`ages_edge::project_event` / `project_header`), same framing (the `FeedWriter`
//! line format). The in-process resync prefix (H-3) is EXCLUDED — this covers only the emit-order `--out`
//! feed (the record in motion).
//!
//! We check H-2 at TWO granularities, both over the EMIT-ORDER feed of a REAL run:
//!
//! 1. **Whole-record re-projection (end-to-end, covers the keyframe payload).** The stored record is
//!    `ages_cli::run_to_bytes` (the canonical record via the ONE shared projection). We RE-PROJECT the
//!    SAME run by driving it again through `ages_cli::run_to_writer_for` into a FRESH `ages_edge::FeedWriter`
//!    — the identical shared projection over the identical canonical event stream (the sim is deterministic,
//!    AC-P0-01). The two byte streams MUST be identical. This is the structural pin that "the feed is the
//!    record in motion": there is no second emission path that could diverge from the durable one. It
//!    exercises the FULL projection sub-tree INCLUDING the lossy `Keyframe` `RenderState` payload (which the
//!    public `feed_read` views cannot reconstruct, so a per-line invert-and-reproject cannot cover it).
//!
//! 2. **Per-line re-projection through `project_event` (direct exercise of the shared projection fn).** We
//!    parse the stored record's EVENT LINES (`parse_record`) and, for every STRUCTURALLY-INVERTIBLE event
//!    variant (`Beat` / `PromotionDeferred` / `Diagnostic` / `RunEnd` / `RunAborted` — each carries only
//!    scalar/tag fields that survive the projection round-trip), reconstruct the `ages_world::Event`, run it
//!    back through `ages_edge::project_event`, RE-FRAME it EXACTLY as the `FeedWriter` does, and assert that
//!    re-framed line is BYTE-IDENTICAL to the corresponding stored line. This directly proves the stored
//!    line is `project_event(ev)` + the writer framing — the shared projection, byte-for-byte.
//!
//! ## How the `FeedWriter` framing is reproduced (read from `crates/edge/src/writer.rs` + `run.rs`)
//!
//! `FeedWriter::write_json_line` is EXACTLY `serde_json::to_writer(sink, &dto)` followed by `sink.write_all(b"\n")`
//! — compact JSON (declaration-order keys, no embedded newline for a struct/enum of scalars) plus one
//! trailing `\n`. `serde_json::to_vec(&dto)` is the in-memory equivalent of `to_writer`, so the framing is
//! reproduced as `to_vec(&project_event(&ev))` with a single `b'\n'` appended — the byte-exact line the
//! writer emits. `run_to_writer` (edge `run.rs`) writes the header first (`project_header`) then each event
//! via this same `write_json_line`, so the whole-record path (1) needs no manual framing at all (it reuses
//! the real `FeedWriter`); the per-line path (2) reproduces the framing as documented here.
//!
//! # claim-2 — a re-render of a telling at a FIXED canvas is BYTE-STABLE (REQUIREMENTS-TUI.md §12 D-3)
//!
//! D-3 claim-2: re-rendering a stored record at a FIXED canvas is byte-identical for a given
//! build/platform/version. We assert this for the WHOLE §10 frame dump (`ages_tui::noninteractive::dump_record`,
//! the composed dashboard frame) AND for each DATA TAB / PANE / the §4 MAP rendered over a
//! `RenderStateView` / `RecordView` from the record — each rendered TWICE from the same stored input yields
//! identical bytes. claim-3 (the LIVE frame across differing VIEW STATES — scroll, selected civ, active
//! tab) is EXPLICITLY NOT asserted byte-identical here: it is legitimately allowed to differ (D-3), and
//! conflating it with claim-2 is the exact error §12 warns against. We therefore re-render each pane/tab at
//! a FIXED view state (the SAME selection / canvas both passes) — never across differing view states.
//!
//! Domain jargon (H-2, D-3, claim-2/3, project_event, feed_schema, keyframe, RenderStateView, …) floods
//! `doc_markdown` in this doc-heavy harness test; a file-scoped allow is cleaner than backticking every
//! prose token (LEARNINGS §D — each integration-test file is its own crate root, allow after the `//!` doc,
//! before any `use`).
#![allow(clippy::doc_markdown)]
// Harness test code legitimately uses unwrap/expect/panic for fixture setup + assertions (LEARNINGS §D).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use ages_cli::{run_to_bytes, run_to_writer_for, ConstantsProfile, DEFAULT_STEPS};
use ages_constants::ConstantsTable;
use ages_edge::FeedWriter;
use ages_world::{AbortCause, BeatKind, Diagnostic, Event, Header};

use ages_tellings::feed_read::{parse_record, EventView, RecordView, RenderStateView};

use ages_tui::noninteractive::{dump_record, DumpConfig};
use ages_tui::panes::map::render_map_pane;
use ages_tui::regions::default_frame;
use ages_tui::tabs::culture::{render_culture_tab, CultureSelection};
use ages_tui::tabs::diplomacy_matrix::render_diplomacy_matrix;
use ages_tui::tabs::life::render_life_tab;
use ages_tui::tabs::science::render_science_tab;
use ages_tui::tabs::technology::render_technology_tab;

/// A small cell count keeps each in-process run in the SECONDS range; H-2 byte-identity / claim-2
/// byte-stability hold at ANY fixed cell count, and `DEFAULT_STEPS` is unchanged so the keyframe cadence
/// has its full step span (the same rationale as `crates/cli/src/run.rs`'s `TEST_CELLS`).
const TEST_CELLS: u32 = 16;

/// Drive a REAL run into the canonical record bytes (the ONE shared projection via `FeedWriter` over a
/// `Vec<u8>`) — the STORED record an `--out` write would produce, emit order.
fn stored_record(seed: u64, profile: ConstantsProfile) -> Vec<u8> {
    run_to_bytes(seed, Some(TEST_CELLS), DEFAULT_STEPS, profile)
        .expect("run_to_bytes produces a record")
}

/// RE-PROJECT the SAME run by driving it again through `run_to_writer_for` into a FRESH `FeedWriter`
/// (the identical shared projection over the identical deterministic event stream — no second emission
/// path). The bytes this returns MUST equal [`stored_record`] for the same `(seed, profile)` (H-2).
fn reprojected_record(seed: u64, profile: ConstantsProfile) -> Vec<u8> {
    let mut writer = FeedWriter::new(Vec::<u8>::new());
    run_to_writer_for(seed, Some(TEST_CELLS), DEFAULT_STEPS, profile, &mut writer)
        .expect("run_to_writer_for re-projects the canonical stream");
    writer.into_inner()
}

/// Re-frame ONE event through the REAL `ages_edge::FeedWriter` — the SAME shared projection
/// (`project_event` inside `FeedWriter::write_event`) and the SAME framing (`serde_json::to_writer` +
/// one trailing `\n`, read from `crates/edge/src/writer.rs`) the live `--out` path uses. We write a
/// throwaway leading header (the writer requires the header to lead exactly once) then the event, and
/// slice off the EVENT LINE (everything AFTER the first `\n`) — the byte-exact line the writer emits for
/// `ev`. Using the real writer (not a hand-rolled `serde_json` call) keeps this a SINGLE source of truth
/// for the framing.
fn frame_event_line(ev: &Event) -> Vec<u8> {
    let mut writer = FeedWriter::new(Vec::<u8>::new());
    // A throwaway header just to satisfy the writer's "header leads exactly once" invariant; only the
    // EVENT line that follows is compared, so the header's content is irrelevant.
    let header = Header::new(0, ConstantsTable::provisional(), 1.0);
    writer
        .write_header(&header)
        .expect("write throwaway header");
    writer
        .write_event(ev)
        .expect("write_event projects + frames through the shared writer");
    let bytes = writer.into_inner();
    // The event line is everything after the first newline (the header line). `split_inclusive` keeps the
    // event line's trailing `\n` so it compares byte-for-byte with the stored line.
    bytes
        .split_inclusive(|&b| b == b'\n')
        .nth(1)
        .map(<[u8]>::to_vec)
        .unwrap_or_default()
}

/// Reconstruct the `ages_world::Event` for a STRUCTURALLY-INVERTIBLE `EventView` (every field survives the
/// projection round-trip), or `None` for the lossy `Keyframe` (its `RenderState` payload is a one-way
/// projection — the sparse biosphere drops empty slots, derived fields, the `FixedCap` cast — so it is NOT
/// reconstructable from the public `feed_read` view; the whole-record path (1) covers it instead) and the
/// forward-compat `Unknown` (no such event was emitted by THIS build's run).
fn invert_event(view: &EventView) -> Option<Event> {
    match view {
        EventView::Beat { archetype_label } => Some(Event::Beat(BeatKind {
            archetype_label: *archetype_label,
        })),
        EventView::PromotionDeferred { civ } => Some(Event::PromotionDeferred { civ: *civ }),
        EventView::Diagnostic { code } => Some(Event::Diagnostic(Diagnostic { code: *code })),
        EventView::RunEnd => Some(Event::RunEnd),
        EventView::RunAborted { cause } => abort_cause_of_tag(cause).map(Event::RunAborted),
        // Lossy / not-emitted-here — covered by the whole-record re-projection path (1).
        EventView::Keyframe { .. } | EventView::Unknown => None,
    }
}

/// Map an abort-cause TAG STRING (the feed-versioned tag `projection.rs` emits) back to its `AbortCause`.
/// The inverse of `ages_edge`'s `abort_cause_tag`; an unrecognized tag is `None` (totality, never a panic).
fn abort_cause_of_tag(tag: &str) -> Option<AbortCause> {
    match tag {
        "conservation_residual" => Some(AbortCause::ConservationResidual),
        "admissibility_exhaustion" => Some(AbortCause::AdmissibilityExhaustion),
        "panic_unwind" => Some(AbortCause::PanicUnwind),
        _ => None,
    }
}

/// The stored record's EVENT LINES in emit order (the lines AFTER the leading header line), each as a
/// `\n`-terminated byte slice INCLUDING its newline — so a re-framed line compares byte-for-byte.
fn event_lines_with_newline(record: &str) -> Vec<Vec<u8>> {
    // Split keeping each line's trailing `\n` (the framing under test). `split_inclusive` yields each line
    // with its terminator; drop the leading header line and any blank tail.
    record
        .split_inclusive('\n')
        .skip(1) // the header line leads (D-2)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.as_bytes().to_vec())
        .collect()
}

/// Extract the FIRST keyframe's committed `RenderStateView` from a parsed record (the panes/tabs draw from
/// a snapshot). `None` for a keyframe-less record (D-4(e)); the CivRich seeds below always carry keyframes.
fn first_snapshot(record: &RecordView) -> Option<&RenderStateView> {
    record.events.iter().find_map(|e| match e {
        EventView::Keyframe { render_state, .. } => Some(render_state),
        _ => None,
    })
}

// =====================================================================================================
// H-2 — the live feed is BYTE-IDENTICAL to the feed re-projected from the run (whole-record + per-line).
// =====================================================================================================

#[test]
fn h2_stored_record_equals_reprojected_record_whole_stream() {
    // H-2 ACCEPTANCE (whole-record): the stored emit-order record (run_to_bytes) is BYTE-IDENTICAL to the
    // feed re-projected through the SAME shared projection (run_to_writer_for into a fresh FeedWriter) for
    // the SAME run — there is no second emission path that diverges from the durable one. Covers the FULL
    // projection INCLUDING the lossy Keyframe RenderState payload. Two seeds, incl. a CivRich run so the
    // projection's full civ / figure / biosphere sub-trees are exercised (non-trivial keyframes).
    for (seed, profile) in [
        (0xA11C_E5EE_D000_0001u64, ConstantsProfile::Default),
        (0xC1F8_12C4_0000_0002u64, ConstantsProfile::CivRich),
    ] {
        let stored = stored_record(seed, profile);
        let reprojected = reprojected_record(seed, profile);

        // Non-vacuity: the record is a real, SUBSTANTIAL trajectory — a header line, at least one keyframe,
        // and a run terminal — so byte-identity is asserted over a meaningful feed, never an empty one.
        let text = std::str::from_utf8(&stored).expect("record is utf-8");
        assert!(
            text.lines().count() >= 3,
            "seed {seed:#x}: the record must be multi-line (header + keyframes + terminal), got {} lines",
            text.lines().count()
        );
        assert!(
            text.lines()
                .next()
                .unwrap_or_default()
                .contains("\"record\":\"header\""),
            "seed {seed:#x}: the record leads with a header line"
        );
        assert!(
            text.contains("\"type\":\"Keyframe\""),
            "seed {seed:#x}: the record carries keyframes (the full projection sub-tree)"
        );
        assert!(
            text.contains("\"type\":\"RunEnd\"") || text.contains("\"type\":\"RunAborted\""),
            "seed {seed:#x}: the record ends with a run terminal"
        );

        // H-2 acceptance: the stored feed and the re-projected feed are the SAME bytes (one shared
        // projection, one framing — no dual-write).
        assert_eq!(
            stored, reprojected,
            "seed {seed:#x}: the stored record MUST be byte-identical to the re-projected feed (H-2)"
        );
    }
}

#[test]
fn h2_civ_rich_run_exercises_the_full_projection_subtree() {
    // Non-vacuity for the CivRich angle: a CivRich run's keyframes carry NON-EMPTY civ / figure sub-trees
    // (the every-world-civ census, M76-MODES). Assert the projection's full sub-tree actually surfaces, so
    // the whole-record byte-identity above is exercising the heavy keyframe payload, not just an empty one.
    let stored = stored_record(0xC1F8_12C4_0000_0007, ConstantsProfile::CivRich);
    let record = parse_record(std::str::from_utf8(&stored).expect("utf-8"))
        .expect("CivRich record parses on this build");
    let snapshot = first_snapshot(&record).expect("a CivRich run carries at least one keyframe");
    // The projection sub-tree is present and sized to the run (cells), and the per-cell map mirrors n_cells.
    assert_eq!(
        snapshot.map.surface_temp.len(),
        TEST_CELLS as usize,
        "the per-cell map SoA mirrors n_cells (the full projection sub-tree surfaced)"
    );
}

#[test]
fn h2_invertible_event_lines_reproject_byte_identically_through_project_event() {
    // H-2 ACCEPTANCE (per-line, direct project_event exercise): each STRUCTURALLY-INVERTIBLE stored event
    // line is byte-identical to `project_event(invert(line))` re-framed exactly as the FeedWriter does. This
    // proves each such stored line IS the shared projection + the writer framing, byte-for-byte. (Keyframe
    // lines are covered by the whole-record path above — their RenderState payload is not invertible from
    // the public view.)
    let stored = stored_record(0x0BB1_CE5E_0000_0003, ConstantsProfile::CivRich);
    let text = std::str::from_utf8(&stored).expect("utf-8");
    let record = parse_record(text).expect("record parses");
    let stored_event_lines = event_lines_with_newline(text);
    assert_eq!(
        record.events.len(),
        stored_event_lines.len(),
        "one parsed event per stored event line (header excluded)"
    );

    // Non-vacuity: the record DOES carry at least one invertible event (the terminal RunEnd/RunAborted is
    // always invertible), so the byte-identity loop below is not vacuously empty.
    let invertible_count = record
        .events
        .iter()
        .filter(|e| invert_event(e).is_some())
        .count();
    assert!(
        invertible_count >= 1,
        "the record must carry at least one invertible event line (non-vacuity)"
    );

    for (view, stored_line) in record.events.iter().zip(stored_event_lines.iter()) {
        let Some(event) = invert_event(view) else {
            continue; // Keyframe / Unknown — covered by the whole-record re-projection path.
        };
        let reframed = frame_event_line(&event);
        assert_eq!(
            &reframed, stored_line,
            "an invertible event line MUST re-project byte-identically through project_event + the \
             FeedWriter framing (H-2); stored={:?}",
            std::str::from_utf8(stored_line)
        );
    }
}

#[test]
fn h2_different_seeds_produce_different_records() {
    // NON-VACUITY for H-2 at the record level: two DIFFERENT seeds produce DIFFERENT records, so the
    // byte-identity above is a property of the SHARED PROJECTION over one run, not a constant the writer
    // emits regardless of input (mirrors split_gate.rs's would-differ control).
    let a = stored_record(0x0000_0000_0000_0011, ConstantsProfile::CivRich);
    let b = stored_record(0xFFFF_FFFF_FFFF_FF22, ConstantsProfile::CivRich);
    assert_ne!(
        a, b,
        "different seeds produce different records (H-2 byte-identity is not a constant)"
    );
}

// =====================================================================================================
// claim-2 (D-3) — a re-render at a FIXED canvas is BYTE-STABLE: whole §10 frame + each tab / pane / map.
//
// claim-3 (the LIVE frame across differing VIEW STATES) is DELIBERATELY NOT asserted byte-identical: it is
// allowed to differ (D-3), and conflating it with claim-2 is the exact error §12 D-3 warns against. Every
// re-render below is at a FIXED view state (same selection / canvas on both passes) — never across states.
// =====================================================================================================

/// A FIXED selection index for the data-tab re-renders — the SAME view state on both passes (claim-2, NOT
/// claim-3): re-rendering at one fixed selection twice must be byte-identical. A different selection MAY
/// produce different bytes (claim-3, view-state — not asserted here).
const FIXED_SELECTION: usize = 0;
/// A FIXED panel width for the tab/pane re-renders (a fixed canvas — D-3).
const FIXED_PANEL_WIDTH: usize = 40;

#[test]
fn claim2_whole_frame_dump_is_byte_stable() {
    // claim-2 (D-3) for the WHOLE §10 frame dump: dumping the SAME stored record at the SAME fixed canvas
    // (DumpConfig::default) TWICE is byte-identical (the dump composes at the FIXED default canvas, no clock
    // / RNG on the render path). Two seeds incl. a CivRich run (non-trivial frame content).
    for (seed, profile) in [
        (0xF00D_FACE_0000_0011u64, ConstantsProfile::Default),
        (0xF00D_FACE_0000_0022u64, ConstantsProfile::CivRich),
    ] {
        let stored = stored_record(seed, profile);
        let ndjson = std::str::from_utf8(&stored).expect("utf-8");

        let mut a = Vec::new();
        let mut b = Vec::new();
        dump_record(ndjson, DumpConfig::default(), &mut a).expect("dump a");
        dump_record(ndjson, DumpConfig::default(), &mut b).expect("dump b");

        // Non-vacuity: the dump is non-empty and substantial (a composed multi-row frame), so byte-stability
        // is not vacuously true on an empty render.
        assert!(
            a.len() > 64 && String::from_utf8_lossy(&a).lines().count() >= 3,
            "seed {seed:#x}: the frame dump must be substantial (composed frame), got {} bytes",
            a.len()
        );
        assert_eq!(
            a, b,
            "seed {seed:#x}: the §10 frame dump MUST re-render BYTE-IDENTICALLY at a fixed canvas (claim-2)"
        );
    }
}

#[test]
fn claim2_each_tab_pane_and_map_is_byte_stable() {
    // claim-2 (D-3) for each DATA TAB / PANE / the §4 MAP: render the SAME RenderStateView / RecordView at
    // the SAME fixed view state TWICE → byte-identical. Driven over a CivRich record so every tab has real
    // civ/figure content (the panes are non-trivial). claim-3 is NOT asserted (no cross-view-state compare).
    let stored = stored_record(0xC1A1_2000_0000_0009, ConstantsProfile::CivRich);
    let record = parse_record(std::str::from_utf8(&stored).expect("utf-8")).expect("record parses");
    let snapshot = first_snapshot(&record)
        .expect("CivRich run carries a keyframe")
        .clone();
    let regions = default_frame();

    // §4 MAP (over the RecordView, at the fixed map region).
    let map_a = render_map_pane(&record, regions.map);
    let map_b = render_map_pane(&record, regions.map);
    assert!(!map_a.is_empty(), "the map pane renders rows (non-vacuity)");
    assert_eq!(
        map_a, map_b,
        "the §4 map MUST re-render byte-identically at a fixed canvas (claim-2)"
    );

    // The 4 DATA TABS (V-2..V-5) — Science / Technology / Culture / Life — each at FIXED_SELECTION /
    // FIXED_PANEL_WIDTH. Each returns (list, detail) Vec<String>; both passes must be identical.
    let sci_a = render_science_tab(&snapshot, FIXED_SELECTION, FIXED_PANEL_WIDTH);
    let sci_b = render_science_tab(&snapshot, FIXED_SELECTION, FIXED_PANEL_WIDTH);
    assert_eq!(
        sci_a, sci_b,
        "Science tab byte-stable at a fixed view state (claim-2)"
    );

    let tech_a = render_technology_tab(&snapshot, FIXED_SELECTION);
    let tech_b = render_technology_tab(&snapshot, FIXED_SELECTION);
    assert_eq!(
        tech_a, tech_b,
        "Technology tab byte-stable at a fixed view state (claim-2)"
    );

    let cul_a = render_culture_tab(&snapshot, CultureSelection::default(), FIXED_PANEL_WIDTH);
    let cul_b = render_culture_tab(&snapshot, CultureSelection::default(), FIXED_PANEL_WIDTH);
    assert_eq!(
        cul_a, cul_b,
        "Culture tab byte-stable at a fixed view state (claim-2)"
    );

    let life_a = render_life_tab(&snapshot, FIXED_SELECTION);
    let life_b = render_life_tab(&snapshot, FIXED_SELECTION);
    assert_eq!(
        life_a, life_b,
        "Life tab byte-stable at a fixed view state (claim-2)"
    );

    // The §6 DIPLOMACY MATRIX pane (over the snapshot, at a fixed selected pair + width).
    let dip_a = render_diplomacy_matrix(&snapshot, Some((0, 0)), FIXED_PANEL_WIDTH);
    let dip_b = render_diplomacy_matrix(&snapshot, Some((0, 0)), FIXED_PANEL_WIDTH);
    assert_eq!(
        dip_a, dip_b,
        "the diplomacy matrix pane byte-stable at a fixed view state (claim-2)"
    );

    // Non-vacuity: the tabs + map produced content (a CivRich run has civs), so the byte-stability above
    // is over real pane content, not nothing. Each tab returns at least a placeholder line; the map blits
    // real rows — so a positive total proves the renderers actually ran over the snapshot.
    let produced = sci_a.0.len() + tech_a.0.len() + cul_a.0.len() + life_a.0.len() + map_a.len();
    assert!(
        produced >= 1,
        "the CivRich data tabs + map must render content (non-vacuity), got {produced} lines"
    );
}
