//! `narrator::replay` — REPLAY narration (C-15 / N-3): re-render prose from a STORED record / NDJSON feed.
//!
//! [`narrate_replay`] reads a stored record/NDJSON file, parses it through the ONE canonical view layer
//! ([`ages_tellings::feed_read::parse_record`] → [`ages_tellings::feed_read::RecordView`]), and re-renders
//! prose via the ONE canonical renderer ([`ages_tellings::prose::render_prose`]) — SKIPPING the sim
//! entirely (re-render, never re-run, so there is no FP-chaos; N-3 / N-8 determinism). It first surfaces
//! the leading HEADER (C-15: seed / run constants / version-build-platform fingerprints / keyframe index)
//! as a banner, then writes the prose telling.
//!
//! Total error handling (D-4): a missing / unreadable / malformed file is a RETURNED [`NarratorError`]
//! VALUE — never a panic. The schema gate (the split gate, D-054) is inherited from `parse_record`: a
//! feed-schema mismatch is refused as a [`NarratorError::Parse`] wrapping the
//! [`ages_tellings::feed_read::FeedReadError::FeedSchemaMismatch`] value.
#![allow(clippy::doc_markdown)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

use ages_tellings::feed_read::{parse_record, FeedReadError, HeaderView, RecordView};
use ages_tellings::prose::render_prose;

/// A narrator failure — a returned VALUE (D-4 / NF-7), never a panic / unwrap / expect.
#[derive(Debug)]
pub enum NarratorError {
    /// The replay file could not be read (missing / permission / I/O). `path` is the file the narrator
    /// tried to read; `msg` is the rendered `io::Error` (carries no borrow — a returned value).
    ReadFile {
        /// The replay file path the read targeted.
        path: String,
        /// The rendered underlying I/O error.
        msg: String,
    },
    /// The record failed to parse / version-gate (the feed-read view layer's error — empty / no-header /
    /// schema-mismatch / malformed-line). Surfaced as a banner / returned value (C-15 / D-4).
    Parse(FeedReadError),
    /// Writing the prose / banner to the output sink failed. `msg` is the rendered `io::Error`.
    Write {
        /// The rendered underlying I/O error.
        msg: String,
    },
}

impl fmt::Display for NarratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NarratorError::ReadFile { path, msg } => {
                write!(f, "could not read replay record {path}: {msg}")
            }
            NarratorError::Parse(e) => write!(f, "could not re-render replay record: {e}"),
            NarratorError::Write { msg } => write!(f, "could not write narration: {msg}"),
        }
    }
}

impl std::error::Error for NarratorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            NarratorError::Parse(e) => Some(e),
            NarratorError::ReadFile { .. } | NarratorError::Write { .. } => None,
        }
    }
}

/// Re-render the prose telling of a STORED record / NDJSON feed at `path`, writing it to `out` (C-15 / N-3).
///
/// The sim is SKIPPED entirely: the record is read from disk, parsed via
/// [`ages_tellings::feed_read::parse_record`], and re-rendered via [`ages_tellings::prose::render_prose`]
/// — a pure re-render of STORED values (no kernel re-run, so no FP-chaos; N-8 determinism). The leading
/// header (C-15) is surfaced as a banner BEFORE the prose, then the prose telling follows.
///
/// # Errors
///
/// Returns [`NarratorError::ReadFile`] if the file is missing / unreadable (D-4 — never a panic),
/// [`NarratorError::Parse`] if the record is empty / header-less / schema-mismatched / malformed (the
/// split gate, inherited from `parse_record`), or [`NarratorError::Write`] if writing to `out` fails.
pub fn narrate_replay<W: Write>(path: &Path, out: &mut W) -> Result<(), NarratorError> {
    // Read the whole record (C-15: replay re-renders a FINITE stored record — the whole-record path, not
    // the bounded streaming window). A missing / unreadable file is a returned error, never a panic.
    let text = std::fs::read_to_string(path).map_err(|e| NarratorError::ReadFile {
        path: path.display().to_string(),
        msg: e.to_string(),
    })?;
    render_replay_text(&text, out)
}

/// Re-render the prose telling from already-loaded record TEXT (the in-memory replay path — the file read
/// is split out so callers/tests can re-render a record string directly). Surfaces the C-15 header banner,
/// then the [`render_prose`] telling.
///
/// # Errors
///
/// Returns [`NarratorError::Parse`] if the text fails to parse / version-gate, or [`NarratorError::Write`]
/// if writing to `out` fails.
pub fn render_replay_text<W: Write>(text: &str, out: &mut W) -> Result<(), NarratorError> {
    let record = parse_record(text).map_err(NarratorError::Parse)?;
    // (1) Surface the leading header (C-15: seed / constants / version+build+platform / keyframe index).
    let banner = header_banner(&record);
    out.write_all(banner.as_bytes())
        .map_err(|e| NarratorError::Write { msg: e.to_string() })?;
    // (2) The prose telling — the ONE canonical renderer (N-10), re-rendered from the stored record.
    let prose = render_prose(&record);
    out.write_all(prose.as_bytes())
        .map_err(|e| NarratorError::Write { msg: e.to_string() })?;
    Ok(())
}

/// Build the C-15 replay HEADER banner surfaced before the prose: the leading header's identity axes
/// (seed, cells, run constants, the version / build / platform fingerprints) AND the keyframe index
/// (the count of re-render anchors in the record — C-15 / D-2). Read VERBATIM from the parsed header /
/// record (the narrator authors no fact — N-9 / N-10).
fn header_banner(record: &RecordView) -> String {
    let h: &HeaderView = &record.header;
    // The keyframe index (C-15): the number of committed keyframes (re-render anchors) the record carries.
    let keyframe_count = record.keyframes().len();
    // Writing to a `String` via `fmt::Write` is infallible, so the `Result` is discarded with `let _`
    // (the crate forbids `expect`/`unwrap`); `writeln!` avoids the `format_push_string` lint.
    let mut banner = String::new();
    let _ = writeln!(
        banner,
        "=== replay narration (C-15: re-rendered from a stored record; the sim is not re-run) ==="
    );
    let _ = writeln!(
        banner,
        "  seed {} | n_cells {} | planet_radius {} | step_floor {}",
        h.seed, h.n_cells, h.planet_radius, h.step_floor
    );
    let _ = writeln!(
        banner,
        "  feed_schema_version {} | header_schema_version {} | engine_order_version {}",
        h.feed_schema_version, h.header_schema_version, h.engine_order_version
    );
    let _ = writeln!(
        banner,
        "  draw_schema_version {} | constants_content_fp {} | build_platform_fp {} | reduction_partition_count {}",
        h.draw_schema_version, h.constants_content_fp, h.build_platform_fp, h.reduction_partition_count
    );
    let _ = writeln!(
        banner,
        "  keyframe index: {keyframe_count} committed keyframe(s) (re-render anchors)\n"
    );
    banner
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Generate a REAL stored record to replay. `ages-cli` is a (transitive + direct) dependency of this
    /// crate, so its `run_to_bytes` writes the canonical NDJSON via the edge's ONE shared projection — the
    /// same record the `--out` path would store (so replay re-renders exactly what was stored).
    fn real_record_text() -> String {
        let bytes = ages_cli::run_to_bytes(
            7,
            Some(16),
            ages_cli::DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("a real run produces a record");
        String::from_utf8(bytes).expect("the record is valid utf8")
    }

    #[test]
    fn replay_renders_nonempty_prose_with_the_header_surfaced() {
        // C-15 / N-3: re-rendering a real stored record yields non-empty prose with the header banner
        // surfaced (seed / constants / version / keyframe index) — and the prose body follows.
        let text = real_record_text();
        let mut out: Vec<u8> = Vec::new();
        render_replay_text(&text, &mut out).expect("a real record re-renders");
        let rendered = String::from_utf8(out).expect("prose is utf8");
        assert!(!rendered.is_empty(), "replay produces non-empty prose");
        // The C-15 header is surfaced: the seed + the keyframe-index line + the banner heading.
        assert!(rendered.contains("replay narration (C-15"), "{rendered}");
        assert!(
            rendered.contains("seed 7"),
            "the header seed is surfaced: {rendered}"
        );
        assert!(
            rendered.contains("committed keyframe(s) (re-render anchors)"),
            "the keyframe index is surfaced (C-15): {rendered}"
        );
        // The prose body (the planet movement opening) follows the header.
        assert!(
            rendered.contains("shaped a world of 16 cells"),
            "the prose telling follows the header: {rendered}"
        );
    }

    #[test]
    fn replay_is_deterministic_for_the_same_record() {
        // N-8: a pure re-render of stored values — the same record narrates byte-identically.
        let text = real_record_text();
        let mut a: Vec<u8> = Vec::new();
        let mut b: Vec<u8> = Vec::new();
        render_replay_text(&text, &mut a).expect("a");
        render_replay_text(&text, &mut b).expect("b");
        assert_eq!(a, b, "the same record re-renders byte-identically (N-8)");
    }

    #[test]
    fn missing_file_is_a_returned_error_not_a_panic() {
        // D-4: a missing replay file returns ReadFile, never a panic.
        let mut out: Vec<u8> = Vec::new();
        let err = narrate_replay(
            Path::new("/nonexistent/ages-narrator-replay-missing.ndjson"),
            &mut out,
        )
        .unwrap_err();
        match err {
            NarratorError::ReadFile { path, .. } => {
                assert!(path.contains("ages-narrator-replay-missing.ndjson"));
            }
            other => panic!("expected ReadFile, got {other:?}"),
        }
        assert!(
            out.is_empty(),
            "nothing is written when the file is missing"
        );
    }

    #[test]
    fn malformed_record_is_a_returned_parse_error_not_a_panic() {
        // D-4: a malformed record (no header line) returns Parse, never a panic.
        let mut out: Vec<u8> = Vec::new();
        let err = render_replay_text("{not a header}\n", &mut out).unwrap_err();
        assert!(
            matches!(err, NarratorError::Parse(_)),
            "a malformed record surfaces a returned parse error: {err:?}"
        );
    }

    #[test]
    fn replay_from_a_file_round_trips_through_disk() {
        // The file path (narrate_replay) reads the record from disk and re-renders it — the end-to-end
        // C-15 path. Write a real record to a temp file, replay it, assert the prose surfaces the header.
        let text = real_record_text();
        let mut path = std::env::temp_dir();
        path.push(format!(
            "ages-narrator-replay-{}.ndjson",
            std::process::id()
        ));
        std::fs::write(&path, text.as_bytes()).expect("write temp record");
        let mut out: Vec<u8> = Vec::new();
        let result = narrate_replay(&path, &mut out);
        // Clean up the temp file regardless of the assertion outcome.
        let _ = std::fs::remove_file(&path);
        result.expect("replay from disk re-renders");
        let rendered = String::from_utf8(out).expect("utf8");
        assert!(rendered.contains("seed 7"), "{rendered}");
        assert!(
            rendered.contains("shaped a world of 16 cells"),
            "{rendered}"
        );
    }
}
