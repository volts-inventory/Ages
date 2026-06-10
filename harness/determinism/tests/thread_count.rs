//! AC-P0-05 harness arm: **thread-count invariance** of the canonical reduction, plus full-record
//! byte-stability.
//!
//! BACKLOG P0-HARNESS-THREADCOUNT. This integration test raises the primitive-level
//! partition-invariance proof (the `ages-numerics::reduce` unit tests) to the **thread** level: it
//! spawns REAL `std::thread`s at K = 1, 2, 4, 8, and the header-recorded partition count, has each
//! worker sum its contiguous chunk with [`canonical_subtree_sum`], combines the per-worker partials
//! with [`canonical_combine`], and asserts the result is **bit-identical** (`to_bits()`) to the
//! single-threaded [`canonical_sum`] for EVERY K. Because the canonical reduction reconstructs the
//! fixed `N_cells`-keyed pairwise-tree shape under the partition count, the global sum does NOT
//! depend on how the work is split across threads — that is AC-P0-05's thread-count invariance.
//!
//! # Why this is NON-VACUOUS (the load-bearing contrast)
//!
//! A "the parallel sum equals the serial sum" assertion is worthless if it would pass for ANY
//! parallel sum. To prove the canonical/`canonical_combine` path is doing real partition-invariance
//! work, this module ALSO runs a **naive non-canonical parallel sum**: each of K real threads does a
//! plain left-fold `+` over its chunk, and the driver adds the partials with a plain left-fold in
//! deterministic PIECE order. For the catastrophic-absorption witness used by the contrast, that
//! naive parallel sum does NOT match the single-threaded `canonical_sum` bit-for-bit (and differs
//! ACROSS K) — exactly the regression the canonical path avoids. The same data is fed to BOTH paths,
//! so the side-by-side A/B is the discriminator: the canonical assertions would FAIL on a naive
//! reduction, hence they are real, not tautologies. (The naive result is a pure function of
//! `(data, K)` — no scheduler dependence — so the contrast's pass/fail is deterministic.)
//!
//! # Honest scope (DECISIONS D-001)
//!
//! P0 proves (a) the reduction's **partition / thread-count invariance** under real threads, and
//! (b) the full **record's byte-stability** across repeated runs. The P0 engine kernel itself runs
//! on ONE FP-owning thread (see `ages-cli::run`), so the record face below is byte-stability, not a
//! multi-threaded engine execution. A fully multi-threaded ENGINE run is P1+ and is deliberately NOT
//! claimed here.

// Test code: these float comparisons are EXACT bit-reproducibility checks (the whole point), so the
// float_cmp lint is allowed, matching the precedent in the numerics/engine crate test modules and
// the sibling `tests/rng_independence.rs` arm.
#![allow(clippy::float_cmp)]
// Index-to-float / index-to-int casts in the adversarial-data builders are exact for the small `n`
// used here (well under 2^52 / i64::MAX); these mirror the allows in the `ages-numerics` reduce
// test module that this arm raises to the thread level.
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_wrap)]

use std::sync::Arc;
use std::thread;

use ages_cli::{run_to_bytes, DEFAULT_STEPS};
use ages_constants::ConstantsTable;
use ages_numerics::{
    canonical_combine, canonical_partitions, canonical_subtree_sum, canonical_sum,
};

/// A SMALL cell count for the record-level face (perf, not a determinism change): byte-stability
/// (AC-P0-05's record face) holds at ANY fixed cell count, so we use a handful of cells to keep the
/// arm in the SECONDS range. `DEFAULT_STEPS` is unchanged.
const SMALL_CELLS: u32 = 16;

/// A non-trivial, ADVERSARIAL element vector of length `n`: varied magnitudes spanning many orders
/// of magnitude WITH cancellation (large positives paired with near-equal large negatives), so the
/// f64 sum is genuinely order/partition-sensitive — NOT all-equal, which would make every reduction
/// path trivially agree and render the contrast vacuous.
fn adversarial_arms(n: usize) -> Vec<f64> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        // A deterministic mix: a smooth ramp, plus an alternating large +/- cancellation pair every
        // few elements, plus tiny terms that are below the ULP of the large terms (absorption bait).
        let ramp = (i as f64) * 1.000_000_3 - 3.5;
        let big = if i % 4 == 0 {
            1.0e16
        } else if i % 4 == 1 {
            -1.0e16
        } else {
            0.0
        };
        let tiny = ((i % 7) as f64) * 1e-9;
        v.push(ramp + big + tiny);
    }
    v
}

/// The CANONICAL parallel reduction over `arms` split into `parts` pieces, executed on REAL threads.
///
/// Each worker sums its canonical subtree (`canonical_subtree_sum`) over its contiguous chunk; the
/// driver combines the partials with `canonical_combine` on the SAME canonical boundary vector. The
/// `arms` are shared read-only via `Arc` so each worker owns a `Send + 'static` handle (no `unsafe`,
/// no scoped threads). Returns the combined sum; partials are kept in BOUNDARY order (indexed by
/// piece), so the result is independent of thread completion order.
fn canonical_parallel_sum(arms: &Arc<Vec<f64>>, parts: usize) -> f64 {
    let bounds = canonical_partitions(arms.len(), parts);
    let mut handles = Vec::with_capacity(bounds.len() - 1);
    for w in bounds.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let arms = Arc::clone(arms);
        handles.push(thread::spawn(move || canonical_subtree_sum(&arms, lo, hi)));
    }
    // Collect partials in PIECE order (not completion order) and assert every join is total — a
    // join error (a worker panic) is surfaced as a VALUE/assert, never an ignored panic (gate 5).
    let partials: Vec<f64> = handles
        .into_iter()
        .enumerate()
        .map(|(i, h)| {
            h.join()
                .unwrap_or_else(|_| panic!("canonical worker {i} panicked"))
        })
        .collect();
    canonical_combine(&partials, &bounds)
}

/// The NAIVE non-canonical parallel reduction (the COUNTEREXAMPLE): each of `parts` real threads
/// does a plain LEFT-FOLD `+` over its contiguous chunk, and the driver adds the partials with a
/// plain LEFT-FOLD `+` in PIECE (spawn/handle) order. This lacks the fixed pairwise-tree shape, so
/// for cancellation-heavy data it does NOT reconstruct the single-threaded `canonical_sum`, and its
/// result changes with the partition (chunk) boundaries — i.e. it is NOT thread-count invariant. NOT
/// used by the kernel — present only to prove the canonical path is doing real work.
///
/// DETERMINISM NOTE: the partials are combined in deterministic PIECE order (`handles.into_iter()`
/// yields the spawn order), NOT thread-completion order, so this function's RESULT is a pure function
/// of `(arms, parts)` — there is no reliance on the scheduler for the value. The pass/fail of the
/// contrast that uses it is therefore deterministic; the non-invariance comes from the per-chunk
/// grouping changing with `parts`, not from any scheduling race.
fn naive_parallel_sum(arms: &Arc<Vec<f64>>, parts: usize) -> f64 {
    let bounds = canonical_partitions(arms.len(), parts);
    let mut handles = Vec::with_capacity(bounds.len() - 1);
    for w in bounds.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let arms = Arc::clone(arms);
        handles.push(thread::spawn(move || {
            arms[lo..hi].iter().fold(0.0_f64, |acc, &x| acc + x)
        }));
    }
    // Add partials with a plain left-fold in PIECE (spawn/handle) order — a deterministic function of
    // `(arms, parts)`. A worker panic is surfaced as an assert, never an ignored panic (gate 5).
    let mut acc = 0.0_f64;
    for (i, h) in handles.into_iter().enumerate() {
        acc += h
            .join()
            .unwrap_or_else(|_| panic!("naive worker {i} panicked"));
    }
    acc
}

/// The thread counts K exercised by the headline assertion: 1, 2, 4, 8, and the header-recorded
/// partition count (NOT the detected CPU count — AC-P0-05 is keyed to the header), plus N (one piece
/// per element, the finest split). `n` is the element count.
fn thread_counts(n: usize) -> Vec<usize> {
    let header_pc = ConstantsTable::provisional().partition_count as usize;
    let mut ks = vec![1, 2, 4, 8, header_pc, n];
    ks.retain(|&k| k >= 1);
    ks.sort_unstable();
    ks.dedup();
    ks
}

// =====================================================================================
// Assertion 1 (HEADLINE) — canonical parallel reduction on REAL threads is bit-identical to the
// single-threaded canonical_sum at EVERY thread count K.
// =====================================================================================

#[test]
fn canonical_parallel_reduction_is_thread_count_invariant() {
    // A non-power-of-two N so the partition boundaries are genuinely non-trivial (the historic
    // combine bug, masked at powers of two, would surface here if it ever regressed).
    let n = 1009usize;
    let arms = Arc::new(adversarial_arms(n));

    // The reference: the single-threaded fixed-shape pairwise tree.
    let serial = canonical_sum(&arms, n);

    for k in thread_counts(n) {
        let parallel = canonical_parallel_sum(&arms, k);
        assert_eq!(
            parallel.to_bits(),
            serial.to_bits(),
            "canonical reduction at K={k} threads diverged from the single-threaded sum (N={n})"
        );
    }
}

// =====================================================================================
// Assertion 1b — invariance across thread counts (every K agrees with every other K), the direct
// "1, 2, N threads yield the identical result" face.
// =====================================================================================

#[test]
fn canonical_parallel_reduction_agrees_across_thread_counts() {
    let n = 777usize;
    let arms = Arc::new(adversarial_arms(n));

    let ks = thread_counts(n);
    let first = canonical_parallel_sum(&arms, ks[0]);
    for &k in &ks[1..] {
        let got = canonical_parallel_sum(&arms, k);
        assert_eq!(
            got.to_bits(),
            first.to_bits(),
            "canonical reduction at K={k} differs from K={} (must be thread-count invariant)",
            ks[0]
        );
    }
}

// =====================================================================================
// Assertion 2 — NON-VACUOUSNESS BY CONTRAST: the NAIVE parallel sum does NOT match the
// single-threaded canonical_sum bit-for-bit, AND differs across K. This is the load-bearing
// discriminator: it proves the canonical path's invariance is real, not a tautology that any
// parallel sum would satisfy.
// =====================================================================================

#[test]
fn naive_parallel_sum_is_not_thread_count_invariant_contrast() {
    // The load-bearing A/B contrast is pinned to a MINIMAL, fully-analyzable absorption witness so
    // BOTH halves are TRUE BY CONSTRUCTION — no data-dependent "hope the adversarial vector diverges"
    // and no reliance on thread scheduling (the naive sum combines partials in deterministic PIECE
    // order; see `naive_parallel_sum`'s doc).
    //
    // witness = [1.0, 1e16, -1e16, 1.0]. The `1.0` terms are below the ULP of `1e16` (ULP there ≈ 2),
    // so a running sum that ever holds ±1e16 ABSORBS an adjacent `1.0` and loses it. The three
    // reduction shapes therefore land on three DIFFERENT, hand-checkable values:
    //
    //   canonical serial pairwise tree over [0,4), split at mid=2 into [0,2)+[2,4):
    //       left  = 1.0 + 1e16  = 1e16   (the 1.0 absorbed),
    //       right = -1e16 + 1.0 = -1e16  (the 1.0 absorbed),
    //       total = 1e16 + (-1e16) = 0.0.
    //
    //   naive K=1 (one chunk = whole-array left fold): (((1 + 1e16) - 1e16) + 1)
    //       = ((1e16 - 1e16) + 1) = 0.0 + 1.0 = 1.0.   -> differs from serial (0.0).
    //
    //   naive K=2 (chunks [0,2) and [2,4), left fold each, partials added in piece order):
    //       chunk0 = 1 + 1e16  = 1e16,  chunk1 = -1e16 + 1 = -1e16,
    //       total  = 1e16 + (-1e16) = 0.0.             -> differs from naive K=1 (1.0).
    //
    // So (a) the naive sum diverges from the canonical serial sum at K=1, and (b) the naive sum is
    // itself NOT thread-count invariant (K=1 -> 1.0 vs K=2 -> 0.0). Both are exact integer-valued
    // results, provable without any tolerance, partition luck, or scheduler order.
    let arms = Arc::new(vec![1.0_f64, 1.0e16, -1.0e16, 1.0]);
    let n = arms.len();
    let serial = canonical_sum(&arms, n);

    // (a) The naive K=1 whole-array left fold (= 1.0) differs bit-for-bit from the canonical serial
    //     sum (= 0.0): the discriminator that a non-canonical reduction gets the global sum wrong.
    let naive_k1 = naive_parallel_sum(&arms, 1);
    assert_ne!(
        naive_k1.to_bits(),
        serial.to_bits(),
        "naive K=1 left fold ({naive_k1}) must differ from the canonical serial sum ({serial}) on \
         the absorption witness — else the A/B contrast is vacuous"
    );

    // (b) The naive parallel sum is NOT thread-count invariant: K=2 (= 0.0) differs from K=1 (= 1.0),
    //     proving the canonical path's cross-K invariance is doing real work a naive reduction cannot.
    let naive_k2 = naive_parallel_sum(&arms, 2);
    assert_ne!(
        naive_k2.to_bits(),
        naive_k1.to_bits(),
        "naive parallel sum must change across thread counts (K=2={naive_k2} vs K=1={naive_k1})"
    );

    // (c) Meanwhile the CANONICAL path is invariant on the SAME data (the A/B side-by-side): every K
    //     reproduces the serial sum bit-for-bit. This is the assertion that would FAIL on the naive
    //     path above — it is the real value of the arm.
    for k in thread_counts(n) {
        assert_eq!(
            canonical_parallel_sum(&arms, k).to_bits(),
            serial.to_bits(),
            "canonical path must be invariant on the SAME data the naive path breaks on (K={k})"
        );
    }
}

// =====================================================================================
// Assertion 2b — a MINIMAL, fully-deterministic catastrophic-absorption witness where the naive
// parallel sum provably differs from the canonical sum regardless of thread scheduling. This pins
// the contrast to a value that cannot accidentally agree (no reliance on scheduler nondeterminism).
// =====================================================================================

#[test]
fn naive_parallel_sum_provably_differs_on_absorption_witness() {
    // arms = [1.0, 1e16, -1e16, 1.0]. The canonical pairwise tree over [0,4) splits at mid=2:
    //   (arms[0] + arms[1]) ... no — it splits [0,4) into [0,2) and [2,4):
    //   left  = 1.0 + 1e16 = 1e16 (the 1.0 is absorbed),
    //   right = -1e16 + 1.0 = -1e16 (the 1.0 is absorbed),
    //   total = 1e16 + (-1e16) = 0.0.
    // A naive single left-fold gives ((1 + 1e16) - 1e16) + 1 = 0 + 1 = 1.0. So serial-canonical and
    // naive-left-fold DIFFER bit-for-bit on this witness — independent of any thread scheduling.
    let arms = Arc::new(vec![1.0_f64, 1.0e16, -1.0e16, 1.0]);
    let serial = canonical_sum(&arms, arms.len());

    // The naive whole-array left fold (K=1) is the deterministic witness value.
    let naive_k1 = naive_parallel_sum(&arms, 1);
    assert_ne!(
        serial.to_bits(),
        naive_k1.to_bits(),
        "absorption witness: canonical pairwise tree ({serial}) must differ from the naive left \
         fold ({naive_k1})"
    );

    // And the canonical parallel path reproduces the canonical serial sum at every K on this witness.
    for k in thread_counts(arms.len()) {
        assert_eq!(
            canonical_parallel_sum(&arms, k).to_bits(),
            serial.to_bits(),
            "canonical parallel sum must match the canonical serial sum on the absorption witness \
             at K={k}"
        );
    }
}

// =====================================================================================
// Assertion 3 — FULL-RECORD byte-stability (the record-level face of AC-P0-05): the same seed run
// twice yields a byte-identical record. The P0 engine runs on ONE FP thread (see ages-cli::run), so
// this face is byte-stability across repeated runs (no process thread state leaks into the record);
// the thread-count-invariance PROOF is the reduction arm above.
// =====================================================================================

#[test]
fn full_record_is_byte_stable_across_runs() {
    let seed = 0x00C0_FFEE_1234_5678_u64;
    let a = run_to_bytes(
        seed,
        Some(SMALL_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run a writes");
    let b = run_to_bytes(
        seed,
        Some(SMALL_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("run b writes");
    assert_eq!(
        a, b,
        "the same seed must produce a byte-identical record (record-level face of AC-P0-05)"
    );

    // Cross-check the record is non-trivial (header + at least a terminal), so byte-equality is not
    // vacuously comparing two empty buffers.
    assert!(
        a.len() > 1 && a.last() == Some(&b'\n'),
        "the record is non-empty and newline-terminated (byte-equality is meaningful)"
    );
}

// =====================================================================================
// Assertion 3b — the integer reduction path is unconditionally partition/thread-count invariant
// (exact). This complements the f64 arm: conserved reservoirs use the exact integer accumulator,
// for which thread-count invariance is exact equality, not just tolerance.
// =====================================================================================

#[test]
fn integer_reduction_is_exactly_thread_count_invariant() {
    // The integer sum is associative+exact, so any contiguous partition reproduces it. We model the
    // parallel split here with real threads summing i128 partials per chunk, combined by exact add.
    let n = 2003usize;
    let arms: Arc<Vec<i64>> = Arc::new((0..n).map(|i| (i as i64) * 7 - 5000).collect());
    let serial: i128 = arms.iter().map(|&a| i128::from(a)).sum();

    for k in thread_counts(n) {
        let bounds = canonical_partitions(n, k);
        let mut handles = Vec::with_capacity(bounds.len() - 1);
        for w in bounds.windows(2) {
            let (lo, hi) = (w[0], w[1]);
            let arms = Arc::clone(&arms);
            handles.push(thread::spawn(move || {
                arms[lo..hi].iter().map(|&a| i128::from(a)).sum::<i128>()
            }));
        }
        let parallel: i128 = handles
            .into_iter()
            .enumerate()
            .map(|(i, h)| {
                h.join()
                    .unwrap_or_else(|_| panic!("int worker {i} panicked"))
            })
            .sum();
        assert_eq!(
            parallel, serial,
            "integer reduction at K={k} must EXACTLY equal the serial sum (N={n})"
        );
    }
}
