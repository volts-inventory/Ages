//! The `render` subcommand — the three-telling dispatch (D-055 / D-067), plus the preserved P0
//! classify-only census path.
//!
//! # Two coexisting surfaces
//!
//! 1. **The telling dispatch (P4, D-067 / L83):** `ages render <record> --telling {history|live|prose}`
//!    reads the record, parses it ONCE via [`ages_tellings::feed_read::parse_record`] (which applies
//!    the split version gate — a `feed_schema_version` mismatch is a returned value, NF-6/NF-7), and
//!    dispatches into `ages-tellings`. ALL THREE tellings render DIRECTLY off the parsed
//!    [`ages_tellings::feed_read::RecordView`] — `history` via `render_history`, `prose` via
//!    `render_prose`, and `live` via `live::render_live_from_record`. The live telling renders the
//!    stored view FAITHFULLY (including the conserved-arm-derived atmosphere O2/CO2/volatile and per-civ
//!    population the kernel can only reconstruct lossily); there is NO `WorldState` round-trip on the
//!    re-render path (the lossy seam removed in L83). It NEVER re-runs the kernel.
//!
//! 2. **The census path (P0, preserved):** [`classify_at`] / [`outcome_label`] / [`render_record`] +
//!    the std-only keyframe scanners + [`reconstruct_keyframe`] are UNCHANGED — the outcome-census
//!    harness calls [`classify_at`] directly (D-067), so this surface stays public and behaves
//!    identically. The census path's [`reconstruct_keyframe`] still maps the epoch tag via
//!    [`epoch_from_tag`] (kept for that path).
//!
//! Both surfaces are RE-RENDER ONLY (they read the stored record, never re-run the kernel — D-006/D-067)
//! and TOTAL (every failure is a returned [`RenderError`] value, NF-7).
//!
//! The doc text names crate identifiers / domain jargon (RenderState, n_cells, the per-engine field
//! names, O2/CO2); a module-scoped `doc_markdown` allow is cleaner than backticking every token
//! (LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use std::fmt;
use std::fs;
use std::io::{self, Write};

use ages_classifier::{classify_record, OutcomeClass};
use ages_constants::ConstantsTable;
use ages_tellings::feed_read::{parse_record, FeedReadError};
use ages_tellings::highlight::render_highlights_in;
use ages_tellings::history::render_history_in;
use ages_tellings::live::{render_live_from_record_in, LivePacing};
use ages_tellings::maps::{render_maps, render_world_map, MapViewport};
use ages_tellings::prose::render_prose_in;
use ages_tellings::TechLineage;
use ages_world::{CommittedEpochClass, Event, Keyframe, RenderState};

use crate::args::Telling;

/// A `render` failure — a returned VALUE (NF-7).
#[derive(Debug)]
pub enum RenderError {
    /// Failed to read the record file.
    Read {
        /// The record path that could not be read.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// Writing the rendered summary line failed.
    Write(io::Error),
    /// The tellings record reader refused / failed to parse the record (NF-7): an empty / malformed
    /// record, a missing header, OR a `feed_schema_version` (render-key) mismatch — all returned as a
    /// value, never a panic (D-067 / D-064(e)).
    Feed {
        /// The record path that could not be parsed.
        path: String,
        /// The underlying feed-read error (carries the version mismatch / malformed-line detail).
        source: FeedReadError,
    },
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Read { path, source } => {
                write!(f, "cannot read record `{path}`: {source}")
            }
            RenderError::Write(e) => write!(f, "writing render summary failed: {e}"),
            RenderError::Feed { path, source } => {
                write!(f, "cannot render record `{path}`: {source}")
            }
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenderError::Read { source, .. } => Some(source),
            RenderError::Write(e) => Some(e),
            RenderError::Feed { source, .. } => Some(source),
        }
    }
}

/// The stable one-line label for an [`OutcomeClass`] (the P0 render summary).
#[must_use]
pub fn outcome_label(class: OutcomeClass) -> &'static str {
    match class {
        OutcomeClass::Dead => "dead",
        OutcomeClass::Frozen => "frozen",
        OutcomeClass::Boiled => "boiled",
        OutcomeClass::Microbial => "microbial",
    }
}

/// Classify the record at `path` and return its [`OutcomeClass`] (the testable core).
///
/// Reads the record, reconstructs the committed `Keyframe`s from its keyframe lines, and runs the
/// classifier. A record with no keyframes classifies as the lifeless default (the classifier's own
/// `None` branch). Total / no-panic (NF-7).
///
/// # Errors
///
/// Returns a [`RenderError::Read`] if the record file cannot be read.
pub fn classify_at(path: &str) -> Result<OutcomeClass, RenderError> {
    let text = fs::read_to_string(path).map_err(|source| RenderError::Read {
        path: path.to_string(),
        source,
    })?;
    let events = reconstruct_keyframe_events(&text);
    // D-083 Fix B / L104: the production telling wire grades the Frozen/Boiled split against the LIVE
    // `census.freezing_mean`/`boiling_mean` `ConstantsTable` edges — the SAME table the census harness
    // reads — so the two agree BY CONSTRUCTION. The canonical frozen table is `provisional()` (the
    // single compile-frozen table the run path also uses, cli/src/run.rs); at its 0.6/2.2 this is
    // byte-identical to the pre-threading classify.
    let table = ConstantsTable::provisional();
    Ok(classify_record(
        &events,
        table.census.freezing_mean,
        table.census.boiling_mean,
    ))
}

/// Render the record at `path` to `out` as a one-line summary (the testable core).
///
/// # Errors
///
/// Returns a [`RenderError`] if the record cannot be read or the summary cannot be written.
pub fn render_record<O: Write>(path: &str, out: &mut O) -> Result<(), RenderError> {
    let class = classify_at(path)?;
    writeln!(out, "outcome: {}", outcome_label(class)).map_err(RenderError::Write)
}

/// Execute the `render` subcommand: classify the record and print its summary line.
///
/// The legacy P0 entry (kept for any caller that wants the census summary line directly); the binary
/// dispatches through [`execute_telling`] (D-067). Total / no-panic (NF-7).
///
/// # Errors
///
/// Returns a [`RenderError`] (see [`render_record`]).
pub fn execute<O: Write>(record: &str, out: &mut O) -> Result<(), RenderError> {
    render_record(record, out)
}

/// Execute `ages render <record> --telling {history|live|prose}` — the D-067 telling dispatch.
///
/// Reads the record file, parses it ONCE via [`parse_record`] (applying the split version gate), and
/// dispatches into `ages-tellings`:
/// - [`Telling::History`] → `render_history` + the §4 `render_world_map` (R-2: the SAME renderer the
///   live TUI pane blits, so the report keyframe map is byte-identical to the pane) + the DISTINCT M6/P4
///   `render_maps` territory / intensity view (default viewport),
/// - [`Telling::Prose`] → `render_prose` + `render_highlights`,
/// - [`Telling::Live`] → `live::render_live_from_record` (default pacing) — rendered DIRECTLY from the
///   parsed view, so the stored atmosphere / per-civ population surface faithfully (no lossy kernel
///   round-trip; L83).
///
/// Re-render only (reads the STORED record, never re-runs the kernel — D-067). Total / no-panic
/// (NF-7): every failure is a returned [`RenderError`] value.
///
/// # Errors
///
/// Returns [`RenderError::Read`] if the record file cannot be read, [`RenderError::Feed`] if the
/// tellings reader refuses it (empty / malformed / missing-header / `feed_schema_version` mismatch),
/// or [`RenderError::Write`] if the rendered output cannot be written.
pub fn execute_telling<O: Write>(
    record: &str,
    telling: Telling,
    out: &mut O,
) -> Result<(), RenderError> {
    execute_telling_in(record, telling, TechLineage::Terran, out)
}

/// [`execute_telling`] under a [`TechLineage`] era vocabulary (`ages render --lineage <tag>`).
///
/// [`TechLineage::Terran`] renders byte-identically to [`execute_telling`]; any other lineage themes
/// ONLY the world-era beat strings (a display vocabulary — the record is still re-render only, the
/// label ids are read verbatim, and the kernel is never re-run).
///
/// # Errors
///
/// Identical to [`execute_telling`].
pub fn execute_telling_in<O: Write>(
    record: &str,
    telling: Telling,
    lineage: TechLineage,
    out: &mut O,
) -> Result<(), RenderError> {
    let text = fs::read_to_string(record).map_err(|source| RenderError::Read {
        path: record.to_string(),
        source,
    })?;
    let rv = parse_record(&text).map_err(|source| RenderError::Feed {
        path: record.to_string(),
        source,
    })?;
    let rendered = match telling {
        Telling::History => {
            let mut s = render_history_in(&rv, lineage);
            // The §4 WORLD MAP (R-2): the SAME renderer + viewport the live TUI pane blits
            // (`ages_tellings::maps::render_world_map`), so the report keyframe map is BYTE-IDENTICAL to
            // the live pane base map for the same (record, viewport) — the byte-identity is REAL, by
            // construction (there is one §4 projection, shared). The DISTINCT M6/P4 territory / intensity
            // view (`render_maps`) is kept as a separate section below.
            s.push_str(&render_world_map(&rv, MapViewport::default()));
            s.push_str(&render_maps(&rv, MapViewport::default()));
            s
        }
        Telling::Prose => {
            let mut s = render_prose_in(&rv, lineage);
            s.push_str(&render_highlights_in(&rv, lineage));
            s
        }
        Telling::Live => render_live_from_record_in(&rv, LivePacing::default(), lineage),
    };
    out.write_all(rendered.as_bytes())
        .map_err(RenderError::Write)
}

/// Reconstruct the committed [`Event::Keyframe`]s from a record's text (std-only — D-003).
///
/// Scans each line for a `"type":"Keyframe"` object and rebuilds the committed `Keyframe` from its
/// `macro_tick` + `epoch` tag. Non-keyframe lines (header, beats, terminal) are ignored — the
/// classifier reads only the keyframe stream. The reconstructed `RenderState` is the P0 empty
/// default (the record carries none — `feed_schema_version` 1).
fn reconstruct_keyframe_events(text: &str) -> Vec<Event> {
    text.lines()
        .filter_map(reconstruct_keyframe)
        .map(Event::Keyframe)
        .collect()
}

/// Reconstruct one committed [`Keyframe`] from a keyframe line, or `None` for any other line.
fn reconstruct_keyframe(line: &str) -> Option<Keyframe> {
    if scan_str(line, "type")? != "Keyframe" {
        return None;
    }
    let macro_tick = scan_u64(line, "macro_tick")?;
    let epoch = epoch_from_tag(scan_str(line, "epoch")?)?;
    Some(Keyframe {
        macro_tick,
        epoch,
        render_state: RenderState::default(),
    })
}

/// Map a feed epoch tag string back to its [`CommittedEpochClass`] (the inverse of the edge's
/// `epoch_tag`). Returns `None` for an unrecognized tag (forward-compatible — never a panic).
fn epoch_from_tag(tag: &str) -> Option<CommittedEpochClass> {
    match tag {
        "sterile_quiescent" => Some(CommittedEpochClass::SterileQuiescent),
        "biospheric_quiescent" => Some(CommittedEpochClass::BiosphericQuiescent),
        "biospheric_active" => Some(CommittedEpochClass::BiosphericActive),
        "civilizational" => Some(CommittedEpochClass::Civilizational),
        "catastrophe_active" => Some(CommittedEpochClass::CatastropheActive),
        _ => None,
    }
}

/// Scan a `"key":<digits>` integer field out of a flat JSON object line (std-only). See
/// `reproduce::scan_u64` — duplicated here to keep each subcommand module self-contained. Tolerates
/// OPTIONAL whitespace around the `:` for robustness against spec-legal padded headers.
fn scan_u64(line: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let after_colon = line[start..].trim_start().strip_prefix(':')?;
    let digits: String = after_colon
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u64>().ok()
}

/// Scan a `"key":"<value>"` string field out of a flat JSON object line (std-only). Returns the value
/// between the quotes (the P0 tags contain no escapes), or `None` if the key/quoted value is absent.
/// Tolerates OPTIONAL whitespace around the `:` for robustness against spec-legal padded headers.
fn scan_str<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let after_colon = line[start..].trim_start().strip_prefix(':')?;
    let rest = after_colon.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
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
    use crate::run::{run_to_bytes, DEFAULT_STEPS};
    use ages_constants::ConstantsProfile;

    fn write_record(bytes: &[u8], tag: &str) -> String {
        let path =
            std::env::temp_dir().join(format!("ages_render_{}_{tag}.ndjson", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn render_runs_over_a_record_without_panicking() {
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS, ConstantsProfile::Default).unwrap();
        let path = write_record(&bytes, "ok");
        let mut out = Vec::<u8>::new();
        render_record(&path, &mut out).unwrap();
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("outcome: "), "summary line, got {text:?}");
        // The render must produce a VALID outcome summary over a real production run — that is this
        // test's invariant (render doesn't panic + emits a sensible class). The SPECIFIC class of a
        // single non-seeded genesis world is NOT an invariant: it is calibration-dependent. Pre-M7 it
        // was Dead (sterile defaults); D-091/D-092 (episodic catastrophe) surfaced the sustained
        // biosphere so it read `microbial`; and M7-CONSTANTS-FREEZE re-calibrated the onset/thermal
        // levers (abiogenesis_rate 5e-3 -> 1.2e-6 + the luminosity-spread/bistable-climate diversity)
        // so the realized census is now the AC-P5 distribution (~50% Dead / ~19% Frozen / ~12% Boiled /
        // ~19% Microbial) and ONE world can fall in ANY of those classes. So assert the outcome is one
        // of the four valid final classes (the render-correctness invariant), not a specific one.
        let outcome = text.lines().next().unwrap_or_default();
        assert!(
            ["dead", "frozen", "boiled", "microbial"]
                .iter()
                .any(|c| outcome.contains(c)),
            "non-seeded genesis run final-classifies one of dead/frozen/boiled/microbial, got {text:?}"
        );
    }

    #[test]
    fn scan_str_reads_quoted_value() {
        let line = r#"{"type":"Keyframe","macro_tick":3,"epoch":"sterile_quiescent"}"#;
        assert_eq!(scan_str(line, "type"), Some("Keyframe"));
        assert_eq!(scan_str(line, "epoch"), Some("sterile_quiescent"));
        assert_eq!(scan_u64(line, "macro_tick"), Some(3));
        assert_eq!(scan_str(line, "absent"), None);
    }

    #[test]
    fn scans_tolerate_whitespace_around_colon() {
        // Spec-legal padding around the `:` still scans (robustness); the edge never emits this form.
        let line = r#"{"type" : "Keyframe" , "macro_tick" :  3 , "epoch": "sterile_quiescent"}"#;
        assert_eq!(scan_str(line, "type"), Some("Keyframe"));
        assert_eq!(scan_str(line, "epoch"), Some("sterile_quiescent"));
        assert_eq!(scan_u64(line, "macro_tick"), Some(3));
    }

    #[test]
    fn reconstructs_only_keyframe_lines() {
        let text = concat!(
            r#"{"record":"header","seed":1}"#,
            "\n",
            r#"{"type":"Keyframe","macro_tick":0,"epoch":"sterile_quiescent","render_state":{}}"#,
            "\n",
            r#"{"type":"Beat","archetype_label":2}"#,
            "\n",
            r#"{"type":"RunEnd"}"#,
            "\n",
        );
        let events = reconstruct_keyframe_events(text);
        assert_eq!(events.len(), 1, "only the one keyframe line");
        let t = ConstantsTable::provisional();
        assert_eq!(
            classify_record(&events, t.census.freezing_mean, t.census.boiling_mean),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn biospheric_keyframe_classifies_microbial() {
        // A reconstructed biospheric keyframe drives the classifier's life branch (the classifier
        // wiring is exercised end to end, not just the P0 sterile default).
        let line = r#"{"type":"Keyframe","macro_tick":4,"epoch":"biospheric_quiescent","render_state":{}}"#;
        let kf = reconstruct_keyframe(line).unwrap();
        let t = ConstantsTable::provisional();
        assert_eq!(
            classify_record(
                &[Event::Keyframe(kf)],
                t.census.freezing_mean,
                t.census.boiling_mean
            ),
            OutcomeClass::Microbial
        );
    }

    #[test]
    fn unknown_epoch_tag_is_none_not_panic() {
        let line = r#"{"type":"Keyframe","macro_tick":0,"epoch":"future_tag"}"#;
        assert!(reconstruct_keyframe(line).is_none());
    }

    #[test]
    fn empty_record_classifies_dead() {
        assert_eq!(reconstruct_keyframe_events("").len(), 0);
        let t = ConstantsTable::provisional();
        assert_eq!(
            classify_record(
                &reconstruct_keyframe_events(""),
                t.census.freezing_mean,
                t.census.boiling_mean
            ),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn missing_file_is_read_error() {
        let mut out = Vec::<u8>::new();
        let res = render_record("/no/such/record.ndjson", &mut out);
        assert!(matches!(res, Err(RenderError::Read { .. })));
    }

    // =================================================================================================
    // P4 telling dispatch (D-067).
    // =================================================================================================

    #[test]
    fn each_telling_produces_nonempty_output_over_a_real_record() {
        // Behavioral: render a REAL record (run_to_bytes → temp file) under each telling; each is
        // non-empty. The default (no flag) == history.
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS, ConstantsProfile::Default).unwrap();
        let path = write_record(&bytes, "tellings");
        for telling in [Telling::History, Telling::Live, Telling::Prose] {
            let mut out = Vec::<u8>::new();
            execute_telling(&path, telling, &mut out).unwrap();
            assert!(!out.is_empty(), "telling {telling:?} produced empty output");
        }
        // The default verb (no --telling) is history (D-067): execute_telling with History matches.
        let mut hist = Vec::<u8>::new();
        execute_telling(&path, Telling::History, &mut hist).unwrap();
        let mut live = Vec::<u8>::new();
        execute_telling(&path, Telling::Live, &mut live).unwrap();
        assert_ne!(hist, live, "history and live render differently");
        // The live telling renders frames directly from the parsed view (render_live_from_record).
        assert!(
            String::from_utf8(live).unwrap().contains("live view"),
            "live telling renders the live-view banner"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn history_report_contains_byte_identical_section4_world_map() {
        // R-2 (now REAL): the History report embeds the §4 WORLD MAP via the ONE shared renderer
        // `render_world_map` — the SAME renderer + viewport the live TUI pane blits. Prove the report
        // CONTAINS the exact bytes `render_world_map(record, MapViewport::default())` produces, so the
        // report keyframe map == the live pane base map by construction (the pane composites its civ
        // overlay over this identical base). This is the byte-identity the pane test asserts from the
        // other side.
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS, ConstantsProfile::Default).unwrap();
        let path = write_record(&bytes, "section4");
        let mut out = Vec::<u8>::new();
        execute_telling(&path, Telling::History, &mut out).unwrap();
        let _ = std::fs::remove_file(&path);
        let report = String::from_utf8(out).unwrap();
        // The exact §4 world-map bytes the live pane renders for the same record + viewport.
        let rv = parse_record(&String::from_utf8(bytes).unwrap()).unwrap();
        let world_map = render_world_map(&rv, MapViewport::default());
        assert!(
            report.contains(&world_map),
            "the History report must embed the byte-identical §4 world map the pane renders"
        );
    }

    #[test]
    fn missing_record_for_telling_is_read_error_not_panic() {
        let mut out = Vec::<u8>::new();
        let res = execute_telling("/no/such/record.ndjson", Telling::History, &mut out);
        assert!(matches!(res, Err(RenderError::Read { .. })));
    }

    #[test]
    fn feed_version_mismatch_is_feed_error_not_panic() {
        // NF-7 / D-067: a record at the WRONG feed_schema_version returns RenderError::Feed
        // (FeedSchemaMismatch), never a panic. Build a synthetic header at feed v1 (≠ supported v5).
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":16,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":1}"#;
        let record = format!("{header}\n{{\"type\":\"RunEnd\"}}\n");
        let path = write_record(record.as_bytes(), "mismatch");
        let mut out = Vec::<u8>::new();
        let res = execute_telling(&path, Telling::Live, &mut out);
        let _ = std::fs::remove_file(&path);
        match res {
            Err(RenderError::Feed {
                source:
                    FeedReadError::FeedSchemaMismatch {
                        recorded,
                        supported,
                    },
                ..
            }) => {
                assert_eq!(recorded, 1);
                assert_eq!(
                    supported,
                    ages_tellings::feed_read::supported_feed_schema_version()
                );
            }
            other => panic!("expected RenderError::Feed(FeedSchemaMismatch), got {other:?}"),
        }
    }

    #[test]
    fn empty_record_for_telling_is_feed_error() {
        let path = write_record(b"", "empty");
        let mut out = Vec::<u8>::new();
        let res = execute_telling(&path, Telling::History, &mut out);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(
            res,
            Err(RenderError::Feed {
                source: FeedReadError::Empty,
                ..
            })
        ));
    }

    #[test]
    fn live_telling_renders_atmosphere_faithfully_not_genesis_zero() {
        // REGRESSION (L83): the live telling renders DIRECTLY from the parsed view, so the stored
        // conserved-arm atmosphere does NOT collapse to "0.000000". Build a record whose atmosphere is
        // non-zero by hand (those fields have no public WorldState writer), render via execute_telling
        // (Live), and assert the stored non-zero atmosphere appears AND the all-zero defect signature
        // does NOT.
        let header = format!(
            r#"{{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":{}}}"#,
            ages_tellings::feed_read::supported_feed_schema_version()
        );
        let kf = r#"{"type":"Keyframe","macro_tick":42,"epoch":"civilizational","render_state":{"global":{"activity":0.625,"catastrophe_open":true,"tectonic_mode":"mobile","climate_mode":"snowball","dynamo_state":"on","n_civ":1,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.111,"free_oxygen":0.222,"atmospheric_co2":0.333,"mean_pressure":1.5},"hydrosphere":0.0,"world_era":"civilized","planet_card":{"modeled":true,"moon_count":2,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.5,300.25],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"influence_owner":[-1,0],"mortality":[0.01,0.02]},"biosphere":[],"civs":[{"state":{"institutions":"developed","cohesion":"nascent","complexity":"nascent","influence_level":2,"phase":"mature","surplus_reserve":"surplus","life_expectancy":"high","founding_tick":12},"collapse":{"severity":"severe","survivor_fraction":"few","final_population":"low","pressures":["social_fracture","none"]},"belief":{"worldview":[1,2,3],"dogmatism":"high","cultural_distance":"low","religion":7},"dogmatism_accumulator":5,"capability":[255,0],"claimed_cell_count":2,"tool_count":8,"population":1234.5}],"standing_relations":[0],"knowledge":[],"figures":[]}}"#;
        let record = format!("{header}\n{kf}\n{{\"type\":\"RunEnd\"}}");
        let path = write_record(record.as_bytes(), "faithful_atmos");
        let mut out = Vec::<u8>::new();
        execute_telling(&path, Telling::Live, &mut out).unwrap();
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8(out).unwrap();
        assert!(!text.is_empty(), "live telling produced output");
        assert!(
            text.contains("live view"),
            "routes through render_live_from_record"
        );
        // The stored non-zero atmosphere + per-civ population surface faithfully (NOT genesis-zero).
        assert!(text.contains("O2=0.222000"), "free-oxygen faithful: {text}");
        assert!(text.contains("CO2=0.333000"), "CO2 faithful: {text}");
        assert!(
            text.contains("population=1234.500000"),
            "civ population faithful: {text}"
        );
        assert!(
            !text.contains("atmosphere: O2=0.000000 CO2=0.000000 volatile=0.000000"),
            "atmosphere is no longer the genesis-zero defect signature: {text}"
        );
    }
}
