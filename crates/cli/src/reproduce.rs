//! The `reproduce` subcommand: prove a run reproduces from its recorded header ALONE.
//!
//! Reads the LEADING header line of an existing NDJSON record, reconstructs the run inputs from it,
//! gates on [`Header::reproduce_key`] (the recorded reproduce identity must equal the reconstructed
//! header's — a mismatch is REFUSED as a value, never a panic), re-runs, and writes a byte-identical
//! record (AC-P0-01).
//!
//! Per D-003 the header line is read with a tiny std-only scalar-field reader (no `serde` in the
//! CLI's runtime dep surface) — the header projection is a flat object of scalar fields, so a small
//! key→value scan suffices. The fields we read are exactly the run inputs (`seed`, `n_cells`, and the
//! header-encoded run length `n_steps` — M75-TICK-BUDGET, optional for back-compat) plus the three
//! reproduce-key axes the gate compares.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use ages_constants::ConstantsProfile;
use ages_edge::FeedWriter;
use ages_world::Header;

use crate::args::MAX_CELLS;
use crate::run::{
    header_for, run_segment_to_writer, run_to_writer_for, ResumePoint, DEFAULT_STEPS,
};

/// A `reproduce` failure — every variant is a returned VALUE (NF-7).
#[derive(Debug)]
pub enum ReproduceError {
    /// Failed to read the record file.
    Read {
        /// The record path that could not be read.
        path: String,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// The record had no leading header line.
    NoHeader,
    /// A required scalar field was absent from / unparseable in the header line.
    MalformedHeader {
        /// The missing/unparseable field name.
        field: &'static str,
    },
    /// The reconstructed header's `reproduce_key` does not match the recorded one — REFUSED (NF-6).
    ReproduceKeyMismatch {
        /// The reproduce identity recorded in the file's header.
        recorded: (u16, u64, u64),
        /// The reproduce identity the reconstruction produced.
        reconstructed: (u16, u64, u64),
    },
    /// The record's recorded `n_cells` exceeds [`MAX_CELLS`] — REFUSED as a VALUE *before* any
    /// `WorldState` is allocated. The `reproduce_key` does NOT cover `n_cells` (it derives from the
    /// draw-schema / constants-content / build-platform), so a self-consistent record can carry an
    /// arbitrarily large `n_cells`; without this guard `reproduce` would eagerly allocate it and
    /// abort the process (the same OOM-abort the `run` path's `--cells` cap closes — NF-7).
    CellsOutOfRange {
        /// The oversized `n_cells` read from the record header.
        n_cells: u32,
        /// The maximum admissible cell count ([`MAX_CELLS`]).
        max: u32,
    },
    /// Writing the reproduced record failed.
    Write(io::Error),
}

impl fmt::Display for ReproduceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReproduceError::Read { path, source } => {
                write!(f, "cannot read record `{path}`: {source}")
            }
            ReproduceError::NoHeader => write!(f, "record has no leading header line"),
            ReproduceError::MalformedHeader { field } => {
                write!(f, "header line missing/invalid field `{field}`")
            }
            ReproduceError::ReproduceKeyMismatch {
                recorded,
                reconstructed,
            } => write!(
                f,
                "reproduce refused: recorded reproduce_key {recorded:?} != reconstructed {reconstructed:?}"
            ),
            ReproduceError::CellsOutOfRange { n_cells, max } => write!(
                f,
                "reproduce refused: record n_cells {n_cells} exceeds the maximum {max}"
            ),
            ReproduceError::Write(e) => write!(f, "writing reproduced record failed: {e}"),
        }
    }
}

impl std::error::Error for ReproduceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ReproduceError::Read { source, .. } => Some(source),
            ReproduceError::Write(e) => Some(e),
            _ => None,
        }
    }
}

/// The run inputs + recorded reproduce identity read back from a record's header line.
#[derive(Clone, PartialEq, Eq, Debug)]
struct RecordedHeader {
    seed: u64,
    n_cells: u32,
    /// The recorded run length (M75-TICK-BUDGET). `Some(n)` when the header line carries the
    /// header-encoded `n_steps` field (any new record); `None` for an OLD record predating the field,
    /// in which case the caller's fallback (192 — [`DEFAULT_STEPS`]) is used so the legacy record still
    /// reproduces byte-identical. `n_steps` is NOT a `reproduce_key` axis (the gate does not cover it),
    /// so it is read as a plain header scalar exactly like `n_cells`.
    n_steps: Option<u64>,
    /// The recorded constants PROFILE selector tag (M75-RECALIBRATE, D-103). `Some(tag)` when the header
    /// line carries the header-encoded `constants_profile` field (any new record); `None` for an OLD
    /// record predating the field, in which case the `Default` profile (`provisional()`) is used — so a
    /// legacy default-profile record still reproduces byte-identical. NOT a `reproduce_key` axis (the
    /// table values it selects are already fingerprinted by `constants_content_fp`); it is the SELECTOR
    /// the reproduce path uses to pick the constructor, then the fingerprint gate validates the choice.
    constants_profile: Option<u16>,
    /// The recorded `(draw_schema_version, constants_content_fp, build_platform_fp)` triple.
    reproduce_key: (u16, u64, u64),
}

/// Reproduce the record at `path` into `writer` (the generic-sink core — testable into a `Vec<u8>`).
///
/// Reads the header, reconstructs the run from it, gates on the `reproduce_key`, and re-runs. On a
/// `reproduce_key` mismatch it returns [`ReproduceError::ReproduceKeyMismatch`] WITHOUT writing
/// anything (the refusal is a value).
///
/// # Errors
///
/// Returns a [`ReproduceError`] for an I/O failure, a missing/malformed header line, or a
/// `reproduce_key` mismatch (refusal).
pub fn reproduce_to_writer<W: Write>(
    path: &str,
    n_steps_fallback: u64,
    writer: &mut FeedWriter<W>,
) -> Result<(), ReproduceError> {
    let resolved = resolve_record(path, n_steps_fallback)?;
    // The key matches ⇒ re-run from the reconstructed header. Same inputs ⇒ byte-identical record.
    run_to_writer_for(
        resolved.seed,
        Some(resolved.n_cells),
        resolved.n_steps,
        resolved.profile,
        writer,
    )
    .map_err(ReproduceError::Write)
}

/// The reproduce inputs recovered + gated from a record's header: the run identity and the
/// reconstructed [`Header`] (already reproduce-key-validated against the record).
struct ResolvedRecord {
    seed: u64,
    n_cells: u32,
    n_steps: u64,
    profile: ConstantsProfile,
    header: Header,
}

/// Read a record's leading header line, recover the run inputs, and GATE on the `reproduce_key` — the
/// shared prefix of every reproduce path (whole-record or to-tick-N). Returns the reconstructed,
/// already-validated [`Header`] so callers re-run/resume from it without re-deriving.
///
/// # Errors
///
/// Returns a [`ReproduceError`] for an I/O failure, a missing/malformed header line, an oversized
/// `n_cells`, or a `reproduce_key` mismatch (refusal).
fn resolve_record(path: &str, n_steps_fallback: u64) -> Result<ResolvedRecord, ReproduceError> {
    let text = fs::read_to_string(path).map_err(|source| ReproduceError::Read {
        path: path.to_string(),
        source,
    })?;
    let header_line = text.lines().next().ok_or(ReproduceError::NoHeader)?;
    let recorded = parse_header_line(header_line)?;
    // M75-TICK-BUDGET: the RECORDED run length is authoritative — a record reproduces at its OWN
    // header-encoded `n_steps`, so a 1000-step record reproduces bit-for-bit (not at the caller's
    // default). An OLD record predating the field carries no `n_steps`; fall back to the caller's value
    // (192 — `DEFAULT_STEPS`) so the legacy record stays byte-identical.
    let n_steps = recorded.n_steps.unwrap_or(n_steps_fallback);

    // M75-RECALIBRATE (D-103): recover the constants PROFILE the record was built from. An OLD record
    // predating the field carries no tag ⇒ the `Default` profile (`provisional()`), keeping a legacy
    // default-profile record byte-identical. A `--civ-rich` record carries tag 1 ⇒ `CivRich`. The
    // `constants_content_fp` gate below validates the choice (a wrong selection would mismatch).
    let profile = recorded
        .constants_profile
        .map_or(ConstantsProfile::Default, ConstantsProfile::from_tag);

    // Cap `n_cells` BEFORE constructing any `WorldState` (NF-7). The reproduce_key does not cover
    // `n_cells`, so a self-consistent record can carry an arbitrarily large count; reject an oversized
    // one as a VALUE here rather than letting `with_dims` eagerly allocate it and abort the process —
    // the same bound the `run` path's `--cells` flag enforces.
    if recorded.n_cells > MAX_CELLS {
        return Err(ReproduceError::CellsOutOfRange {
            n_cells: recorded.n_cells,
            max: MAX_CELLS,
        });
    }

    // Reconstruct the header from the recorded run inputs ALONE (seed + cell-count override + the
    // header-encoded run length). `n_steps` is NOT a `reproduce_key` axis, so it does not affect the
    // gate below; it is threaded so the reconstructed header line matches the original at any length.
    let header: Header = header_for(recorded.seed, Some(recorded.n_cells), n_steps, profile);

    // GATE on the `reproduce_key`: the reconstruction must carry the SAME reproduce identity the record
    // recorded, else a draw-schema / constants-content / build-platform drift would silently produce
    // a different trajectory. A mismatch is refused as a value (NF-6 / NF-7).
    if header.reproduce_key() != recorded.reproduce_key {
        return Err(ReproduceError::ReproduceKeyMismatch {
            recorded: recorded.reproduce_key,
            reconstructed: header.reproduce_key(),
        });
    }

    Ok(ResolvedRecord {
        seed: recorded.seed,
        n_cells: recorded.n_cells,
        n_steps,
        profile,
        header,
    })
}

/// Reproduce a record's history UP TO `target_tick` into `writer` — the checkpoint-model reproduce
/// (CONT-REPRODUCE). The emitted event lines for ticks `[0, target_tick)` are BYTE-IDENTICAL to the
/// original record's same-tick prefix (NF-1); the run then closes with `RunEnd` at `target_tick` (an
/// earlier terminal than the full record, since this is a prefix).
///
/// When `checkpoint` is `Some` (and its tick `≤ target_tick`), the run RESUMES from that committed
/// `(world, epoch)` and recomputes only the segment `[checkpoint.tick, target_tick)` — the
/// per-segment acceleration. When `None`, it reproduces from genesis to `target_tick`. Either way the
/// header line + the recomputed ticks match the original record (the `reproduce_key` gate holds first).
///
/// # Errors
///
/// Returns a [`ReproduceError`] for an I/O failure, a missing/malformed header line, an oversized
/// `n_cells`, a `reproduce_key` mismatch (refusal), or a feed-write failure.
pub fn reproduce_to_tick_to_writer<W: Write>(
    path: &str,
    n_steps_fallback: u64,
    target_tick: u64,
    checkpoint: Option<ResumePoint>,
    writer: &mut FeedWriter<W>,
) -> Result<(), ReproduceError> {
    let resolved = resolve_record(path, n_steps_fallback)?;
    // Only resume from a checkpoint that lies AT or BEFORE the target (a later checkpoint cannot
    // reproduce an earlier tick); otherwise fall back to a genesis prefix run. The header carries the
    // ORIGINAL `n_steps`, so the reproduced prefix's header line matches the record byte-for-byte; the
    // cap bounds the loop at `target_tick`.
    let resume = checkpoint.filter(|cp| cp.tick <= target_tick);
    let stop = Arc::new(AtomicBool::new(false));
    run_segment_to_writer(&resolved.header, resume, Some(target_tick), stop, writer)
        .map_err(ReproduceError::Write)
}

/// Reproduce a record's history up to `target_tick` entirely into an in-memory `Vec<u8>` from GENESIS
/// (no checkpoint) — the test/determinism handle for the to-tick-N reproduce.
///
/// # Errors
///
/// Returns a [`ReproduceError`] (see [`reproduce_to_tick_to_writer`]).
pub fn reproduce_to_tick(path: &str, target_tick: u64) -> Result<Vec<u8>, ReproduceError> {
    let mut writer = FeedWriter::new(Vec::<u8>::new());
    reproduce_to_tick_to_writer(path, DEFAULT_STEPS, target_tick, None, &mut writer)?;
    Ok(writer.into_inner())
}

/// Reproduce a record entirely into an in-memory `Vec<u8>` (the test/determinism handle).
///
/// # Errors
///
/// Returns a [`ReproduceError`] (see [`reproduce_to_writer`]).
pub fn reproduce_record(path: &str, n_steps: u64) -> Result<Vec<u8>, ReproduceError> {
    let mut writer = FeedWriter::new(Vec::<u8>::new());
    reproduce_to_writer(path, n_steps, &mut writer)?;
    Ok(writer.into_inner())
}

/// Execute the `reproduce` subcommand at the default step count, writing the record to `out`.
///
/// # Errors
///
/// Returns a [`ReproduceError`] (see [`reproduce_to_writer`]).
pub fn execute<O: Write>(record: &str, out: &mut O) -> Result<(), ReproduceError> {
    let mut writer = FeedWriter::new(out);
    reproduce_to_writer(record, DEFAULT_STEPS, &mut writer)
}

/// Parse the flat header line into its run inputs + reproduce identity (std-only — D-003).
///
/// The header projection (`ages_edge::project_header`) is a flat JSON object of scalar fields with no
/// nesting, so a per-key value scan is sufficient and avoids a runtime `serde` dependency.
fn parse_header_line(line: &str) -> Result<RecordedHeader, ReproduceError> {
    let seed = scan_u64(line, "seed").ok_or(ReproduceError::MalformedHeader { field: "seed" })?;
    let n_cells = scan_u64(line, "n_cells")
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(ReproduceError::MalformedHeader { field: "n_cells" })?;
    // M75-TICK-BUDGET: the header-encoded run length. OPTIONAL on read — `None` for an OLD record
    // predating the field (the caller's 192 fallback applies, keeping the legacy record byte-identical);
    // `Some(n)` for any new record (authoritative, so a non-default-length record reproduces exactly).
    let n_steps = scan_u64(line, "n_steps");
    // M75-RECALIBRATE (D-103): the header-encoded constants PROFILE selector. OPTIONAL on read — `None`
    // for an OLD record predating the field (the `Default` profile applies, keeping a legacy
    // default-profile record byte-identical); `Some(tag)` for any new record (authoritative — a
    // `--civ-rich` record carries tag 1 and reproduces from `civ_rich()`).
    let constants_profile = scan_u64(line, "constants_profile").and_then(|v| u16::try_from(v).ok());
    let draw_schema_version = scan_u64(line, "draw_schema_version")
        .and_then(|v| u16::try_from(v).ok())
        .ok_or(ReproduceError::MalformedHeader {
            field: "draw_schema_version",
        })?;
    let constants_content_fp =
        scan_u64(line, "constants_content_fp").ok_or(ReproduceError::MalformedHeader {
            field: "constants_content_fp",
        })?;
    let build_platform_fp =
        scan_u64(line, "build_platform_fp").ok_or(ReproduceError::MalformedHeader {
            field: "build_platform_fp",
        })?;
    Ok(RecordedHeader {
        seed,
        n_cells,
        n_steps,
        constants_profile,
        reproduce_key: (draw_schema_version, constants_content_fp, build_platform_fp),
    })
}

/// Scan a `"key":<digits>` integer field out of a flat JSON object line (std-only).
///
/// Finds the quoted `"<key>"`, tolerates OPTIONAL whitespace around the `:` (so a spec-legal
/// `"seed" : 5` scans, not just the edge's own no-whitespace form), then reads the contiguous decimal
/// digits. Returns `None` if the key is absent, the colon is missing, or no digits follow (e.g. a
/// non-integer value). Total / no-panic. Matches only the exact quoted key, so `"n_cells"` does not
/// collide with a longer key containing it (the scan anchors on the closing quote).
fn scan_u64(line: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    // A colon must separate the key from its value (after any whitespace).
    let after_colon = rest.strip_prefix(':')?;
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::run::run_to_bytes;

    /// Write a fresh record to a temp file and return its path.
    fn write_record(seed: u64, cells: Option<u32>, steps: u64, tag: &str) -> String {
        let bytes = run_to_bytes(seed, cells, steps, ConstantsProfile::Default).unwrap();
        let path =
            std::env::temp_dir().join(format!("ages_repro_{}_{tag}.ndjson", std::process::id()));
        std::fs::write(&path, &bytes).unwrap();
        path.to_string_lossy().to_string()
    }

    #[test]
    fn reproduce_is_byte_identical_to_original() {
        // AC-P0-01: reproduce from the header alone yields the IDENTICAL bytes.
        let original = run_to_bytes(
            0x1357_9bdf_2468_ace0,
            Some(16),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        let path = write_record(0x1357_9bdf_2468_ace0, Some(16), DEFAULT_STEPS, "ident");
        let reproduced = reproduce_record(&path, DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(original, reproduced, "reproduce == original bytes");
    }

    #[test]
    fn reproduce_to_tick_matches_the_records_prefix() {
        // CONT-REPRODUCE / NF-1: reproducing a record up to tick N' (< the record's length) yields event
        // lines BYTE-IDENTICAL to the original record's same-tick prefix — the to-tick contract. The
        // to-tick record closes with its own (earlier) RunEnd, so we compare the EVENT lines between the
        // header and each record's terminal.
        const STEPS: u64 = 24;
        const TARGET: u64 = 9;
        let original = run_to_bytes(0x70_C1, Some(16), STEPS, ConstantsProfile::Default).unwrap();
        let path = write_record(0x70_C1, Some(16), STEPS, "totick");
        let prefix = reproduce_to_tick(&path, TARGET).unwrap();
        let _ = std::fs::remove_file(&path);

        let orig_text = String::from_utf8(original).unwrap();
        let pref_text = String::from_utf8(prefix).unwrap();
        let orig_lines: Vec<&str> = orig_text.lines().collect();
        let pref_lines: Vec<&str> = pref_text.lines().collect();
        // Same header.
        assert_eq!(
            pref_lines[0], orig_lines[0],
            "the header line matches the original"
        );
        // Each record's last line is its RunEnd terminal; the to-tick terminal is earlier.
        assert!(
            pref_lines.last().unwrap().contains("RunEnd"),
            "to-tick closes with RunEnd"
        );
        assert!(
            pref_lines.len() < orig_lines.len(),
            "a strict prefix has fewer lines than the full record"
        );
        // The event lines (between header and terminal) of the to-tick record are a byte-PREFIX of the
        // full record's event lines.
        let orig_events = &orig_lines[1..orig_lines.len() - 1];
        let pref_events = &pref_lines[1..pref_lines.len() - 1];
        assert_eq!(
            pref_events,
            &orig_events[..pref_events.len()],
            "to-tick event lines == the record's prefix, byte-for-byte (NF-1)"
        );
    }

    #[test]
    fn reproduce_honours_recorded_cells_override() {
        let original =
            run_to_bytes(42, Some(99), DEFAULT_STEPS, ConstantsProfile::Default).unwrap();
        let path = write_record(42, Some(99), DEFAULT_STEPS, "cells");
        let reproduced = reproduce_record(&path, DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(original, reproduced);
    }

    #[test]
    fn reproduce_at_non_default_length_is_byte_identical_from_recorded_n_steps() {
        // M75-TICK-BUDGET (AC-P0-01 at the NEW lengths): a record written at a NON-default run length
        // reproduces bit-for-bit FROM THE HEADER ALONE — the recorded `n_steps` is authoritative, so
        // even though the caller below passes the 192 default as the FALLBACK, reproduce re-runs at the
        // recorded 50 (not 192). 50 steps is cheap (keeps the suite in seconds) yet clearly != 192.
        const NON_DEFAULT_STEPS: u64 = 50;
        let original = run_to_bytes(
            0x5151_5151,
            Some(16),
            NON_DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        let path = write_record(0x5151_5151, Some(16), NON_DEFAULT_STEPS, "nondefault");
        // Pass the DEFAULT (192) as the fallback to PROVE the recorded length wins: reproduce must use
        // the header's `n_steps=50`, not 192, so the bytes match the 50-step original exactly.
        let reproduced = reproduce_record(&path, DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            original, reproduced,
            "a non-default-length record reproduces byte-identical from its recorded n_steps"
        );
    }

    #[test]
    fn civ_rich_record_reproduces_byte_identical_from_its_header_profile() {
        // M75-RECALIBRATE (D-103, AC-P0-01 at the opt-in profile): a record written from the `CivRich`
        // profile (`ages run --civ-rich`) carries the header-encoded `constants_profile` tag, so reproduce
        // reconstructs `civ_rich()` (NOT the default `provisional()`) and re-runs bit-for-bit. The
        // `constants_content_fp` gate would REFUSE a wrong-profile reconstruction, so a byte-identical
        // reproduce proves the selector was recovered correctly.
        let seed = 0xC1F_B1C4_u64;
        let original = run_to_bytes(seed, Some(16), 24, ConstantsProfile::CivRich).unwrap();
        let path =
            std::env::temp_dir().join(format!("ages_repro_{}_civrich.ndjson", std::process::id()));
        std::fs::write(&path, &original).unwrap();
        let reproduced = reproduce_record(&path.to_string_lossy(), DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            original, reproduced,
            "a --civ-rich record reproduces byte-identical from its recorded constants_profile"
        );
        // The civ-rich profile is a DIFFERENT table ⇒ a different constants_content_fp than the default
        // (so the profile selector is load-bearing — reproduce can't just assume provisional()).
        let default_bytes = run_to_bytes(seed, Some(16), 24, ConstantsProfile::Default).unwrap();
        assert_ne!(
            original, default_bytes,
            "civ_rich and default tables differ ⇒ the header profile selector is necessary"
        );
        // Sanity: it is genuinely the short run, not the 192-step default (different byte length).
        let default_len = run_to_bytes(
            0x5151_5151,
            Some(16),
            DEFAULT_STEPS,
            ConstantsProfile::Default,
        )
        .unwrap();
        assert_ne!(
            reproduced.len(),
            default_len.len(),
            "the 50-step reproduction is NOT the 192-step default run"
        );
    }

    #[test]
    fn non_earth_solvents_record_reproduces_byte_identical_from_its_header_profile() {
        // The NonEarthSolvents opt-in profile (the web "non-Earth solvents" toggle) records its
        // `constants_profile` tag (2) in the header, so reproduce reconstructs `non_earth_solvents()`
        // and re-runs bit-for-bit. The `constants_content_fp` gate would refuse a wrong-profile
        // reconstruction, so a byte-identical reproduce proves the tag round-trips.
        let seed = 0x501F_E7A1_u64;
        let original =
            run_to_bytes(seed, Some(16), 24, ConstantsProfile::NonEarthSolvents).unwrap();
        let path =
            std::env::temp_dir().join(format!("ages_repro_{}_solvent.ndjson", std::process::id()));
        std::fs::write(&path, &original).unwrap();
        let reproduced = reproduce_record(&path.to_string_lossy(), DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            original, reproduced,
            "a non-Earth-solvents record reproduces byte-identical from its recorded constants_profile"
        );
        // The seeded non-water solvent identity makes it a DIFFERENT table than the default ⇒ the
        // profile selector is load-bearing (reproduce can't assume provisional()).
        let default_bytes = run_to_bytes(seed, Some(16), 24, ConstantsProfile::Default).unwrap();
        assert_ne!(
            original, default_bytes,
            "non_earth_solvents and default tables differ ⇒ the header profile selector is necessary"
        );
    }

    #[test]
    fn old_record_without_n_steps_falls_back_to_192() {
        // BACK-COMPAT: an OLD record predating the header-encoded `n_steps` field (M75-TICK-BUDGET)
        // carries no `n_steps`; the reproduce path falls back to the caller's value (DEFAULT_STEPS =
        // 192) so the legacy record stays byte-identical. Simulate by STRIPPING the `n_steps` field
        // from a fresh 192-step record's header line, then reproducing — the result must equal the
        // un-stripped 192-step original (the fallback recovers the original length).
        let original =
            run_to_bytes(0xABCD, Some(16), DEFAULT_STEPS, ConstantsProfile::Default).unwrap();
        let text = std::str::from_utf8(&original).unwrap();
        // Strip the `,"n_steps":192` field the projection now emits, yielding a v1-shaped header line.
        let stripped = text.replacen(&format!(",\"n_steps\":{DEFAULT_STEPS}"), "", 1);
        assert!(
            !stripped.contains("\"n_steps\""),
            "the simulated old record carries no n_steps field"
        );
        let path = std::env::temp_dir().join(format!("ages_oldrec_{}.ndjson", std::process::id()));
        std::fs::write(&path, stripped.as_bytes()).unwrap();
        let reproduced = reproduce_record(&path.to_string_lossy(), DEFAULT_STEPS).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            original, reproduced,
            "an old record without n_steps reproduces at the 192 fallback, byte-identical to the original"
        );
    }

    #[test]
    fn scan_u64_reads_exact_keys() {
        let line = r#"{"record":"header","seed":7,"n_cells":10242,"draw_schema_version":1}"#;
        assert_eq!(scan_u64(line, "seed"), Some(7));
        assert_eq!(scan_u64(line, "n_cells"), Some(10242));
        assert_eq!(scan_u64(line, "draw_schema_version"), Some(1));
        assert_eq!(scan_u64(line, "absent"), None);
    }

    #[test]
    fn scan_u64_tolerates_whitespace_around_colon() {
        // A spec-legal header with padding around the `:` scans correctly (robustness). The edge
        // never emits this form, so the round-trip guarantee is unaffected.
        let line = r#"{"record" : "header" , "seed" : 5 , "n_cells":  10242 }"#;
        assert_eq!(scan_u64(line, "seed"), Some(5));
        assert_eq!(scan_u64(line, "n_cells"), Some(10242));
    }

    #[test]
    fn parse_header_line_extracts_inputs_and_key() {
        let bytes = run_to_bytes(123, Some(50), 2, ConstantsProfile::Default).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let header_line = text.lines().next().unwrap();
        let recorded = parse_header_line(header_line).unwrap();
        assert_eq!(recorded.seed, 123);
        assert_eq!(recorded.n_cells, 50);
        // M75-TICK-BUDGET: the header-encoded run length round-trips (the run wrote 2 steps).
        assert_eq!(recorded.n_steps, Some(2));
        // The recorded reproduce_key equals the live header's reproduce_key for the same inputs.
        let live = header_for(123, Some(50), 2, ConstantsProfile::Default);
        assert_eq!(recorded.reproduce_key, live.reproduce_key());
    }

    #[test]
    fn no_header_line_is_error() {
        let path = std::env::temp_dir().join(format!("ages_empty_{}.ndjson", std::process::id()));
        std::fs::write(&path, b"").unwrap();
        let res = reproduce_record(&path.to_string_lossy(), 1);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(res, Err(ReproduceError::NoHeader)));
    }

    #[test]
    fn malformed_header_is_error_not_panic() {
        let path = std::env::temp_dir().join(format!("ages_bad_{}.ndjson", std::process::id()));
        std::fs::write(&path, b"{\"record\":\"header\"}\n").unwrap();
        let res = reproduce_record(&path.to_string_lossy(), 1);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(res, Err(ReproduceError::MalformedHeader { .. })));
    }

    #[test]
    fn missing_file_is_read_error() {
        let res = reproduce_record("/no/such/record.ndjson", 1);
        assert!(matches!(res, Err(ReproduceError::Read { .. })));
    }

    #[test]
    fn reproduce_key_mismatch_is_refused() {
        // Forge a header line whose reproduce-key axes do not match the build's reconstructed key,
        // proving the gate refuses (NF-6) rather than silently producing a divergent record.
        let path =
            std::env::temp_dir().join(format!("ages_mismatch_{}.ndjson", std::process::id()));
        // Real seed/n_cells but a bogus build_platform_fp ⇒ reconstructed key differs.
        let forged = r#"{"record":"header","header_schema_version":1,"seed":5,"n_cells":10242,"planet_radius":6371000.0,"step_floor":1e-6,"reduction_partition_count":8,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":0,"build_platform_fp":0,"feed_schema_version":1}"#;
        std::fs::write(&path, format!("{forged}\n")).unwrap();
        let res = reproduce_record(&path.to_string_lossy(), 1);
        let _ = std::fs::remove_file(&path);
        match res {
            Err(ReproduceError::ReproduceKeyMismatch {
                recorded,
                reconstructed,
            }) => assert_ne!(recorded, reconstructed),
            other => panic!("expected ReproduceKeyMismatch, got {other:?}"),
        }
    }

    #[test]
    fn oversized_recorded_n_cells_is_refused_before_allocation() {
        // B1 regression (NF-7): the reproduce_key does NOT cover n_cells, so a SELF-CONSISTENT record
        // can carry an arbitrarily large n_cells. Without a cap, reproduce would eagerly allocate it
        // and ABORT the process (OOM). Craft such a record — a real build's header line with n_cells
        // rewritten far above MAX_CELLS — and assert it is REFUSED as a VALUE (CellsOutOfRange) BEFORE
        // any WorldState is built and BEFORE the reproduce_key gate, never an abort.
        let bytes = run_to_bytes(7, Some(16), 2, ConstantsProfile::Default).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let header_line = text.lines().next().unwrap();
        let huge = 4_000_000_000u32; // > MAX_CELLS (131_072), still a valid u32.
        let crafted = header_line.replace("\"n_cells\":16", &format!("\"n_cells\":{huge}"));
        assert!(
            crafted.contains(&format!("\"n_cells\":{huge}")),
            "craft must rewrite n_cells"
        );
        let path =
            std::env::temp_dir().join(format!("ages_oversized_{}.ndjson", std::process::id()));
        std::fs::write(&path, format!("{crafted}\n")).unwrap();
        let res = reproduce_record(&path.to_string_lossy(), 1);
        let _ = std::fs::remove_file(&path);
        assert!(
            matches!(res, Err(ReproduceError::CellsOutOfRange { n_cells, max }) if n_cells == huge && max == MAX_CELLS),
            "oversized n_cells must be refused as CellsOutOfRange, got {res:?}"
        );
    }
}
