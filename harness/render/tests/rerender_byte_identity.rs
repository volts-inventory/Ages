//! AC-P4-01 + NF-4 — re-render byte-identity (and keyframe sparsity) over a REAL CLI record.
//!
//! Drives the REAL `ages_cli` library IN-PROCESS (no subprocess): a record is produced via
//! [`ages_cli::run_to_bytes`], written to a unique temp file, and RE-RENDERED via
//! [`ages_cli::render::execute_telling`] for each telling. The acceptance angle is byte-identity across
//! two re-render passes (AC-P4-01); each acceptance assertion is PAIRED with a NON-VACUITY control so a
//! trivially-constant or empty render cannot pass vacuously (the harness standard, LEARNINGS §E,
//! mirroring `tests/split_gate.rs`). NF-4 is the keyframe-sparsity check on the grown v2 payload.
//!
//! Domain jargon (AC-P4-*, NF-4, feed_schema_version, keyframe, telling, …) floods `doc_markdown` in
//! this doc-heavy harness test; a file-scoped allow is cleaner than backticking every prose token
//! (LEARNINGS §D — each integration-test file is its own crate root, allow after the `//!` doc, before
//! any `use`).
#![allow(clippy::doc_markdown)]
// Harness test code legitimately uses unwrap/expect/panic for fixture setup + assertion (LEARNINGS §D).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use ages_cli::render::execute_telling;
use ages_cli::{run_to_bytes, Telling, DEFAULT_STEPS};

/// A small cell count keeps the in-process run in the SECONDS range; determinism / sparsity (AC-P4-01 /
/// NF-4) hold at any fixed cell count, and `DEFAULT_STEPS` is unchanged so the keyframe cadence has its
/// full step span (the same rationale as `crates/cli/src/run.rs`'s `TEST_CELLS`).
const TEST_CELLS: u32 = 16;

/// Write `bytes` to a unique temp file (process-id + tag, like `crates/cli/src/render.rs`'s tests) and
/// return the path. The caller best-effort removes it.
fn write_temp_record(bytes: &[u8], tag: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ages_rerender_byte_{}_{tag}.ndjson",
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

const TELLINGS: [Telling; 3] = [Telling::History, Telling::Prose, Telling::Live];

// =====================================================================================================
// AC-P4-01 — two re-render passes of a stored record are BYTE-IDENTICAL per telling (+ non-vacuity).
// =====================================================================================================

#[test]
fn two_rerender_passes_are_byte_identical_per_telling() {
    // AC-P4-01: re-render a stored record TWICE per telling → the two passes are byte-identical (the
    // read path is a deterministic pure pass, never a kernel re-run). Non-vacuity is enforced below:
    // each rendered output is asserted NON-EMPTY and SUBSTANTIAL, so byte-identity is not vacuously
    // true on an empty/trivial string.
    let bytes = run_to_bytes(
        0xA11C_E5EE_D000_0001,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run_to_bytes produces a record");
    let path = write_temp_record(&bytes, "two_pass");
    let path_str = path.to_string_lossy().to_string();

    for telling in TELLINGS {
        let pass_a = rerender(&path_str, telling);
        let pass_b = rerender(&path_str, telling);

        // Non-vacuity control: the render is non-empty AND substantial (a banner + at least a few
        // lines), so a constant/empty render cannot make byte-identity vacuously hold.
        assert!(
            pass_a.len() > 64,
            "telling {telling:?} must produce SUBSTANTIAL output (got {} bytes) — \
             byte-identity must not pass vacuously on a trivial string",
            pass_a.len()
        );
        let text = String::from_utf8(pass_a.clone()).expect("render is utf-8");
        assert!(
            text.lines().count() >= 3,
            "telling {telling:?} must render multiple lines, got {} lines",
            text.lines().count()
        );

        // AC-P4-01 acceptance: the two passes are byte-identical.
        assert_eq!(
            pass_a, pass_b,
            "telling {telling:?} must re-render BYTE-IDENTICALLY across two passes"
        );
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn different_seeds_render_different_history_tellings() {
    // NON-VACUITY for the byte-identity claim at the RECORD level: two DIFFERENT seeds produce
    // DIFFERENT history tellings, so the byte-identity above is a property of the re-render path, not a
    // constant the renderer would emit regardless of input. (Mirrors split_gate.rs's paired
    // would-differ control.)
    let bytes_a = run_to_bytes(
        0x0000_0000_0000_0011,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .unwrap();
    let bytes_b = run_to_bytes(
        0xFFFF_FFFF_FFFF_FF22,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .unwrap();
    assert_ne!(
        bytes_a, bytes_b,
        "different seeds produce different records"
    );

    let path_a = write_temp_record(&bytes_a, "seedA");
    let path_b = write_temp_record(&bytes_b, "seedB");
    let render_a = rerender(&path_a.to_string_lossy(), Telling::History);
    let render_b = rerender(&path_b.to_string_lossy(), Telling::History);
    let _ = std::fs::remove_file(&path_a);
    let _ = std::fs::remove_file(&path_b);

    assert_ne!(
        render_a, render_b,
        "different seeds must render DIFFERENT history tellings (byte-identity is not a constant)"
    );
}

// =====================================================================================================
// AC-P4-01 (real-record split-gate angle) — a FRESHLY produced record re-renders (render key matches).
// =====================================================================================================

#[test]
fn a_freshly_produced_record_re_renders_under_every_telling() {
    // AC-P4-01 over a REAL record: a record produced by THIS build re-renders under every telling — its
    // feed_schema_version (the render key) matches the build, so the split version gate ADMITS it. (The
    // synthetic draw-bumped-still-re-renders case is already proven in split_gate.rs; this is the
    // real-record confirmation that a same-build record passes the gate end-to-end through the CLI.)
    let bytes = run_to_bytes(
        0xBEEF_CAFE_0000_0007,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .unwrap();
    let path = write_temp_record(&bytes, "fresh");
    let path_str = path.to_string_lossy().to_string();
    for telling in TELLINGS {
        let mut out = Vec::<u8>::new();
        let res = execute_telling(&path_str, telling, &mut out);
        assert!(
            res.is_ok(),
            "a freshly produced record must re-render under {telling:?} (render key matches the build), \
             got {res:?}"
        );
        assert!(!out.is_empty(), "telling {telling:?} produced empty output");
    }
    let _ = std::fs::remove_file(&path);
}

// =====================================================================================================
// NF-4 — keyframe sparsity preserved on the grown v2 payload.
// =====================================================================================================

#[test]
fn keyframes_are_sparse_relative_to_macro_steps() {
    // NF-4: keyframes are SPARSE — emitted at a cadence, not one per macro-step. Parse a real record's
    // lines and count the keyframe lines; assert that count is FAR below DEFAULT_STEPS (< half). This
    // proves the grown v2 keyframe payload (the full RenderState snapshot) did NOT regress sparsity.
    let bytes = run_to_bytes(
        0x5151_5151_0000_00AA,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .unwrap();
    let text = std::str::from_utf8(&bytes).expect("record is utf-8");

    let keyframe_lines = text
        .lines()
        .filter(|l| l.contains("\"type\":\"Keyframe\""))
        .count() as u64;

    // Non-vacuity: the run DID emit keyframes (so "< DEFAULT_STEPS/2" is not vacuously true on zero).
    assert!(
        keyframe_lines >= 1,
        "the run must emit at least one keyframe anchor (non-vacuity for the sparsity bound)"
    );
    // NF-4 acceptance: keyframe count is much smaller than the macro-step count.
    assert!(
        keyframe_lines < DEFAULT_STEPS / 2,
        "keyframes must be SPARSE: {keyframe_lines} keyframes for {DEFAULT_STEPS} macro-steps \
         (NF-4 — the grown v2 payload must not regress sparsity)"
    );
}
