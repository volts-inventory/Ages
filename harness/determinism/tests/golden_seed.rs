//! AC-P0-01 harness arm: **golden-seed byte-identity** — THE substrate determinism gate.
//!
//! BACKLOG P0-HARNESS-GOLDEN. This integration test is the binary-level proof of AC-P0-01:
//! "a fixed seed produces **byte-identical state and record** across two runs of the same build"
//! (SPEC §7.2 P0 sub-smoke: "Run twice on the same build ⇒ byte-identical record"). It exercises the
//! FULL run path — `cli → edge → engine → engines` — by driving a seed through the integrator's
//! public [`ages_cli::run_to_bytes`] into an in-memory NDJSON record and comparing the resulting
//! `Vec<u8>` byte-for-byte. (The CLI's own `run.rs` unit tests cover the in-process path; this arm is
//! the SEPARATE-CRATE harness realization that the orchestrator's determinism gate runs.)
//!
//! # Why this is NON-VACUOUS (the load-bearing structure)
//!
//! A "two runs are equal" assertion is worthless if the record is trivial or constant — `[] == []`
//! passes vacuously, and so would `const RECORD == const RECORD`. Three things make the byte-identity
//! claim load-bearing here:
//!
//! 1. **The record is REAL and non-trivial** ([`assert_real_record`]): the bytes are scanned to
//!    confirm a genuine sub-smoke — a leading `header` line, ≥1 `Keyframe`, many event lines, and a
//!    `RunEnd`/`RunAborted` terminal. So "equal" is comparing substantial records, not empty buffers.
//! 2. **The record DEPENDS on the seed** ([`different_seeds_produce_different_records`]): distinct
//!    seeds yield DISTINCT bytes. A constant/stubbed record would pass the repeat-equality test (1)
//!    but FAIL this discriminator — this is what defeats a vacuous pass and makes AC-P0-01 real.
//! 3. **The record DEPENDS on the cell count** (same discriminator test): distinct `--cells` yield
//!    distinct bytes, so the harness proves the run actually consumes its inputs.
//!
//! # Honest scope (DECISIONS D-001, D-008)
//!
//! This is the P0 **single-build** determinism gate: byte-identity across two runs of the SAME build.
//! Per D-008 / Build-plan §1.1, durable state is f64 and determinism is scoped **per-build /
//! per-platform / per-version** — cross-platform and cross-toolchain byte-identity is explicitly NOT
//! claimed here (it is a documented future option, not a P0 guarantee). The `reproduce_key` axes
//! (draw-schema / constants-content / build-platform fingerprints) wall that scope; the
//! reproduce-from-header arm below exercises the same-build half of it.
//!
//! # Speed
//!
//! Determinism holds at ANY fixed cell count, so the arm uses SMALL counts (8–64 cells) — the
//! production `n_cells_default` (`10_242`) allocates ~16 KiB/cell and makes each run take ~seconds.
//! `DEFAULT_STEPS` is left at its true value (keyframe-sparsity- and reproduce-critical), so the
//! record keeps its full structure while the suite stays in the SECONDS range.

use std::collections::BTreeSet;

use ages_cli::{reproduce_record, run_to_bytes, DEFAULT_STEPS};

/// Small cell counts for the suite (perf only — NOT a determinism caveat; AC-P0-01 holds at any
/// fixed count). Each is `< production n_cells_default` to keep every run fast.
const TEST_CELLS: &[u32] = &[8, 16, 64];

/// A spread of seeds spanning the `u64` range, including the boundaries (`0`, `u64::MAX`) and a
/// couple of arbitrary interior values. Two runs at EACH must be byte-identical (AC-P0-01).
const TEST_SEEDS: &[u64] = &[0, 1, 42, 0xDEAD_BEEF, 0x0123_4567_89AB_CDEF, u64::MAX];

/// Split a record into its non-empty NDJSON lines (UTF-8, newline-framed). Std-only — no serde — so
/// the arm has no runtime-dep coupling beyond the CLI it is gating.
fn lines(bytes: &[u8]) -> Vec<&str> {
    std::str::from_utf8(bytes)
        .expect("record is valid UTF-8")
        .lines()
        .filter(|l| !l.is_empty())
        .collect()
}

/// Assert the bytes are a GENUINE sub-smoke record, not a trivial/empty buffer — this is what makes
/// the byte-identity comparisons load-bearing (they compare real, substantial records).
///
/// Scans (as text, no serde) for: non-empty + newline-terminated, a leading `"record":"header"`
/// line, ≥1 `"type":"Keyframe"`, MANY event lines, and a `RunEnd`/`RunAborted` terminal LAST.
fn assert_real_record(bytes: &[u8], ctx: &str) {
    assert!(!bytes.is_empty(), "{ctx}: record must be non-empty");
    assert_eq!(
        bytes.last(),
        Some(&b'\n'),
        "{ctx}: record must be newline-terminated"
    );

    let ls = lines(bytes);
    // Header + many beats + a terminal ⇒ a substantial record. The P0 sub-smoke at DEFAULT_STEPS
    // emits well over a dozen lines; require a generous floor so "equal" is never `[]==[]`.
    assert!(
        ls.len() > 10,
        "{ctx}: record must have many lines (got {}), not a trivial buffer",
        ls.len()
    );

    assert!(
        ls[0].contains("\"record\":\"header\""),
        "{ctx}: first line must be the header, got {:?}",
        ls[0]
    );

    let keyframes = ls
        .iter()
        .filter(|l| l.contains("\"type\":\"Keyframe\""))
        .count();
    assert!(
        keyframes >= 1,
        "{ctx}: record must contain at least one Keyframe (got {keyframes})"
    );

    let terminal = *ls.last().expect("non-empty record has a last line");
    assert!(
        terminal.contains("\"type\":\"RunEnd\"") || terminal.contains("\"type\":\"RunAborted\""),
        "{ctx}: record must end with a run-terminal, got {terminal:?}"
    );
}

// =====================================================================================
// Assertion 1 (the headline) — Same seed, twice on the same build ⇒ byte-identical record.
// Swept over several seeds × several cell counts. Each comparison is guarded by
// `assert_real_record`, so no comparison can be a vacuous `[] == []`.
// =====================================================================================

#[test]
fn same_seed_twice_is_byte_identical_record() {
    for &cells in TEST_CELLS {
        for &seed in TEST_SEEDS {
            let ctx = format!("seed={seed:#x} cells={cells}");
            let a = run_to_bytes(
                seed,
                Some(cells),
                DEFAULT_STEPS,
                ages_cli::ConstantsProfile::Default,
            )
            .unwrap_or_else(|e| panic!("{ctx}: run A failed: {e}"));
            let b = run_to_bytes(
                seed,
                Some(cells),
                DEFAULT_STEPS,
                ages_cli::ConstantsProfile::Default,
            )
            .unwrap_or_else(|e| panic!("{ctx}: run B failed: {e}"));

            // NON-VACUOUS GUARD: the record we are comparing is a real, substantial sub-smoke.
            assert_real_record(&a, &ctx);

            // THE HEADLINE (AC-P0-01): two runs of the same build are byte-for-byte equal.
            assert_eq!(
                a, b,
                "{ctx}: two runs of the same build must be byte-identical (AC-P0-01)"
            );
        }
    }
}

// =====================================================================================
// Assertion 2 — The record is a genuine sub-smoke (real structure). Asserted directly here so the
// structural claim has its own named test, independent of the equality sweep above.
// =====================================================================================

#[test]
fn record_is_a_real_sub_smoke_not_empty() {
    let bytes = run_to_bytes(
        42,
        Some(16),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run");
    assert_real_record(&bytes, "structural check");
}

// =====================================================================================
// Assertion 3 (THE DISCRIMINATOR — defeats a vacuous pass) — Different seeds ⇒ different records,
// and different cell counts ⇒ different records. A constant/stubbed record would pass Assertion 1
// but FAIL here, so this is what makes AC-P0-01 non-vacuous: it proves the bytes actually DEPEND on
// the inputs.
// =====================================================================================

#[test]
fn different_seeds_produce_different_records() {
    let cells = Some(16u32);

    // All distinct seeds ⇒ all distinct records. Collect the records into a set keyed by their
    // bytes; if any two seeds collided, the set would be smaller than the seed count.
    let mut distinct: BTreeSet<Vec<u8>> = BTreeSet::new();
    for &seed in TEST_SEEDS {
        let rec = run_to_bytes(
            seed,
            cells,
            DEFAULT_STEPS,
            ages_cli::ConstantsProfile::Default,
        )
        .expect("run");
        assert_real_record(&rec, &format!("seed={seed:#x}"));
        distinct.insert(rec);
    }
    assert_eq!(
        distinct.len(),
        TEST_SEEDS.len(),
        "every distinct seed must yield a distinct record (the bytes DEPEND on the seed)"
    );

    // Pairwise spot-check with an explicit message (clearer failure than a set-size mismatch).
    let r0 =
        run_to_bytes(0, cells, DEFAULT_STEPS, ages_cli::ConstantsProfile::Default).expect("run");
    let r1 =
        run_to_bytes(1, cells, DEFAULT_STEPS, ages_cli::ConstantsProfile::Default).expect("run");
    assert_ne!(
        r0, r1,
        "seed 0 and seed 1 must produce DIFFERENT records (record depends on seed)"
    );
}

#[test]
fn different_cell_counts_produce_different_records() {
    // The cell count is part of the run inputs (it lands in the header's n_cells), so distinct
    // counts must yield distinct records — proving the run consumes the cell count too.
    let seed = 42u64;
    let a = run_to_bytes(
        seed,
        Some(16),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run");
    let b = run_to_bytes(
        seed,
        Some(17),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run");
    assert_real_record(&a, "cells=16");
    assert_real_record(&b, "cells=17");
    assert_ne!(
        a, b,
        "different --cells must produce different records (record depends on n_cells)"
    );
}

// =====================================================================================
// Assertion 4 (optional, valuable) — Reproduce-from-header is byte-identical to the original.
// The recorded HEADER LINE alone carries enough to reconstruct the run; reproducing it must yield
// the identical bytes (the same-build half of the per-build determinism scope).
// =====================================================================================

#[test]
fn reproduce_from_header_is_byte_identical() {
    let seed = 0x0123_4567_89AB_CDEFu64;
    let cells = Some(16u32);

    let original = run_to_bytes(
        seed,
        cells,
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run");
    assert_real_record(&original, "reproduce original");

    // Write the record to a temp file and reproduce from its header alone.
    let path = std::env::temp_dir().join(format!(
        "ages_golden_repro_{}_{seed:x}.ndjson",
        std::process::id()
    ));
    std::fs::write(&path, &original).expect("write temp record");

    let reproduced = reproduce_record(&path.to_string_lossy(), DEFAULT_STEPS)
        .expect("reproduce from header succeeds (same-build reproduce_key matches)");
    let _ = std::fs::remove_file(&path);

    assert_eq!(
        original, reproduced,
        "reproduce-from-header must be byte-identical to the original (AC-P0-01)"
    );
}
