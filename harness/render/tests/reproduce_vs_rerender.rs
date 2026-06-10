//! AC-P4-02 — reproduce-from-header bit-identity + identical tellings (reproduce vs re-render).
//!
//! Drives the REAL `ages_cli` library IN-PROCESS (no subprocess): a record is produced via
//! [`ages_cli::run_to_bytes`], written to a unique temp file, and REPRODUCED FROM ITS HEADER ALONE via
//! [`ages_cli::reproduce_record`] (gated on `Header::reproduce_key`). The reproduce step MUST pass
//! [`ages_cli::DEFAULT_STEPS`] — the original run used it and the header carries no step count, so the
//! harness passes the same constant the CLI's `reproduce::execute` uses.
//!
//! Two acceptance angles, each PAIRED with a NON-VACUITY control (the harness standard, LEARNINGS §E,
//! mirroring `tests/split_gate.rs`):
//! * the reproduced record is BYTE-FOR-BYTE identical to the original (the AC-P0-01 / AC-P4-02
//!   reproduce-from-header bit-identity cross-check) — non-vacuity: the original is a real SUBSTANTIAL
//!   record (multi-line, header + keyframes + a terminal);
//! * re-rendering BOTH the original and the reproduced record (each written to its own temp file) for
//!   each telling yields BYTE-IDENTICAL tellings (the "both produce identical tellings" half of
//!   AC-P4-02).
//!
//! Domain jargon (AC-P4-*, reproduce_key, feed-schema, keyframe, telling, …) floods `doc_markdown`;
//! a file-scoped allow is cleaner than backticking every prose token (LEARNINGS §D — each
//! integration-test file is its own crate root, allow after the `//!` doc, before any `use`).
#![allow(clippy::doc_markdown)]
// Harness test code legitimately uses unwrap/expect/panic for fixture setup + assertions (LEARNINGS §D).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use ages_cli::render::execute_telling;
use ages_cli::{reproduce_record, run_to_bytes, Telling, DEFAULT_STEPS};

/// A small cell count keeps the in-process run+reproduce in the SECONDS range; bit-identity (AC-P4-02)
/// holds at any fixed cell count (same rationale as `crates/cli/src/run.rs`'s `TEST_CELLS`).
const TEST_CELLS: u32 = 16;

const TELLINGS: [Telling; 3] = [Telling::History, Telling::Prose, Telling::Live];

/// Write `bytes` to a unique temp file (process-id + tag, like `crates/cli/src/render.rs`'s tests).
fn write_temp_record(bytes: &[u8], tag: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ages_repro_vs_rerender_{}_{tag}.ndjson",
        std::process::id()
    ));
    std::fs::write(&path, bytes).expect("write temp record");
    path
}

/// Re-render `path` under `telling` into a fresh `Vec<u8>`.
fn rerender(path: &str, telling: Telling) -> Vec<u8> {
    let mut out = Vec::<u8>::new();
    execute_telling(path, telling, &mut out).expect("execute_telling re-renders a real record");
    out
}

#[test]
fn reproduce_from_header_is_byte_identical_to_the_original() {
    // AC-P4-02 / AC-P0-01: re-running from the recorded header ALONE yields a record BYTE-FOR-BYTE
    // identical to the stored one. The reproduce step uses DEFAULT_STEPS (the original run used it; the
    // header carries no step count, so the harness passes the same constant as reproduce::execute).
    let seed = 0x1357_9BDF_2468_ACE0;
    let orig = run_to_bytes(
        seed,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("original record");

    // Non-vacuity: the original is a real, SUBSTANTIAL record — a header, at least one keyframe, and a
    // run terminal — so bit-identity is asserted over a meaningful trajectory, not an empty/trivial one.
    let text = std::str::from_utf8(&orig).expect("record is utf-8");
    assert!(
        text.lines().count() >= 3,
        "the original must be multi-line, got {} lines",
        text.lines().count()
    );
    assert!(
        text.lines()
            .next()
            .unwrap_or_default()
            .contains("\"record\":\"header\""),
        "the original leads with a header line"
    );
    assert!(
        text.contains("\"type\":\"Keyframe\""),
        "the original carries keyframes"
    );
    assert!(
        text.contains("\"type\":\"RunEnd\"") || text.contains("\"type\":\"RunAborted\""),
        "the original ends with a run terminal"
    );

    let path = write_temp_record(&orig, "bitident");
    let repro = reproduce_record(&path.to_string_lossy(), DEFAULT_STEPS)
        .expect("reproduce from the recorded header alone");
    let _ = std::fs::remove_file(&path);

    assert_eq!(
        orig, repro,
        "reproduce-from-header must be BYTE-FOR-BYTE identical to the original (AC-P4-02)"
    );
}

#[test]
fn original_and_reproduced_produce_identical_tellings() {
    // AC-P4-02 "both produce identical tellings": re-render BOTH the original and the reproduced record
    // (each to its own temp file) for each telling, and assert the tellings are BYTE-IDENTICAL. Done
    // across a couple of seeds. Non-vacuity: each telling is asserted non-empty AND substantial, so the
    // equality is not vacuously true on an empty render.
    for (i, seed) in [0xDEAD_BEEF_0000_0042u64, 0x0123_4567_89AB_CDEF]
        .into_iter()
        .enumerate()
    {
        let orig = run_to_bytes(
            seed,
            Some(TEST_CELLS),
            DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("original record");
        let orig_path = write_temp_record(&orig, &format!("orig_{i}"));

        let repro = reproduce_record(&orig_path.to_string_lossy(), DEFAULT_STEPS)
            .expect("reproduce from header");
        // Bit-identity is also asserted here (the precondition for identical tellings).
        assert_eq!(orig, repro, "seed {seed:#x}: reproduce is bit-identical");
        let repro_path = write_temp_record(&repro, &format!("repro_{i}"));

        for telling in TELLINGS {
            let from_orig = rerender(&orig_path.to_string_lossy(), telling);
            let from_repro = rerender(&repro_path.to_string_lossy(), telling);

            // Non-vacuity control: each telling is substantial (not empty/trivial), so the equality is
            // a real cross-check, not a vacuous one.
            assert!(
                from_orig.len() > 64,
                "seed {seed:#x} telling {telling:?}: rendered output must be substantial, got {} bytes",
                from_orig.len()
            );

            assert_eq!(
                from_orig, from_repro,
                "seed {seed:#x} telling {telling:?}: original and reproduced records must render \
                 BYTE-IDENTICAL tellings (AC-P4-02)"
            );
        }

        let _ = std::fs::remove_file(&orig_path);
        let _ = std::fs::remove_file(&repro_path);
    }
}
