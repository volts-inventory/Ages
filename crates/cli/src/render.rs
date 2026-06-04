//! The `render` subcommand — a THIN P0 stub (matured in P4).
//!
//! P0 scope: read an existing NDJSON record, reconstruct the committed `Keyframe`s from the record's
//! keyframe lines (std-only scan — D-003, no runtime `serde`), run [`ages_classifier::classify_record`]
//! over them, and print the one-line outcome class. This is the documented re-render PATH (D-006
//! OQ-1): it reads the RECORD, never re-runs the kernel. The real terminal renderer (the TUI / live
//! projection) lands in P4; this stub proves the classifier wiring on a stored record.

use std::fmt;
use std::fs;
use std::io::{self, Write};

use ages_classifier::{classify_record, OutcomeClass};
use ages_world::{CommittedEpochClass, Event, Keyframe, RenderState};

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
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::Read { path, source } => {
                write!(f, "cannot read record `{path}`: {source}")
            }
            RenderError::Write(e) => write!(f, "writing render summary failed: {e}"),
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenderError::Read { source, .. } => Some(source),
            RenderError::Write(e) => Some(e),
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
    Ok(classify_record(&events))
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
/// # Errors
///
/// Returns a [`RenderError`] (see [`render_record`]).
pub fn execute<O: Write>(record: &str, out: &mut O) -> Result<(), RenderError> {
    render_record(record, out)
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
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::run::{run_to_bytes, DEFAULT_STEPS};

    fn write_record(bytes: &[u8], tag: &str) -> String {
        let path =
            std::env::temp_dir().join(format!("ages_render_{}_{tag}.ndjson", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn render_runs_over_a_record_without_panicking() {
        let bytes = run_to_bytes(7, Some(16), DEFAULT_STEPS).unwrap();
        let path = write_record(&bytes, "ok");
        let mut out = Vec::<u8>::new();
        render_record(&path, &mut out).unwrap();
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("outcome: "), "summary line, got {text:?}");
        // The real lower-half set on a NON-SEEDED genesis world stays sterile ⇒ the lifeless default
        // class. `seed_lineage_population` is testonly-gated (D-010) and NOT enabled in the production
        // CLI, so the genesis world carries no starter biosphere; the run's committed keyframes only
        // ever reach `sterile_quiescent` / `catastrophe_active`, neither of which is a committed-life
        // signal (`epoch_has_life` is false for both), so the classifier returns its `Dead` default.
        assert!(
            text.contains("dead"),
            "non-seeded genesis run stays sterile ⇒ dead, got {text:?}"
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
        assert_eq!(classify_record(&events), OutcomeClass::Dead);
    }

    #[test]
    fn biospheric_keyframe_classifies_microbial() {
        // A reconstructed biospheric keyframe drives the classifier's life branch (the classifier
        // wiring is exercised end to end, not just the P0 sterile default).
        let line = r#"{"type":"Keyframe","macro_tick":4,"epoch":"biospheric_quiescent","render_state":{}}"#;
        let kf = reconstruct_keyframe(line).unwrap();
        assert_eq!(
            classify_record(&[Event::Keyframe(kf)]),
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
        assert_eq!(
            classify_record(&reconstruct_keyframe_events("")),
            OutcomeClass::Dead
        );
    }

    #[test]
    fn missing_file_is_read_error() {
        let mut out = Vec::<u8>::new();
        let res = render_record("/no/such/record.ndjson", &mut out);
        assert!(matches!(res, Err(RenderError::Read { .. })));
    }
}
