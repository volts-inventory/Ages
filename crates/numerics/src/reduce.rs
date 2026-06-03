//! Canonical reductions (ARCHITECTURE §3.3, LEARNINGS L02/L03, AC-P0-05).
//!
//! Two reduction paths are provided:
//!
//! - [`canonical_sum`] — the f64 **fixed-shape pairwise (binary-tree) sum** whose tree shape
//!   is a pure function of the element count `N` (`= arms.len()`). This is NOT a
//!   Kahan-sequential sum (which is order-dependent and therefore not partition-invariant).
//! - [`canonical_sum_int`] — an **exact integer/fixed-point** arm reduction (D-008). Integer
//!   addition is associative, so the order is irrelevant and the result is exact regardless of
//!   how the input is partitioned across threads.
//!
//! ## Why the tree shape is pinned to `N` (and how a partitioned caller reconstructs it)
//!
//! The f64 sum is **not associative**: `(a + b) + c` need not equal `a + (b + c)`. To make a
//! global sum byte-identical regardless of how the elements are split across threads, the
//! *reduction order* must be a deterministic function of the input length alone, never of the
//! partition boundaries.
//!
//! [`canonical_sum`] defines that order as a balanced binary tree over the index range
//! `[0, N)`: split the range at its midpoint `mid = lo + (N_range / 2)`, recurse on
//! `[lo, mid)` and `[mid, hi)`, and add the two sub-results. The split point is a pure function
//! of the range bounds, so the tree shape depends only on `N`.
//!
//! A partitioned (parallel) caller reconstructs the SAME tree by construction: it must choose
//! its partition boundaries to fall on nodes of this canonical tree. Concretely:
//!
//! - Each worker is handed a contiguous index sub-range `[lo, hi)` and calls
//!   [`canonical_subtree_sum`]`(arms, lo, hi)`, which sums exactly the canonical subtree rooted
//!   at that range — byte-identical to the same range's contribution inside a whole-block
//!   [`canonical_sum`].
//! - The driver then combines the per-worker partial sums with [`canonical_combine`], passing the
//!   same boundary vector. The combine reduces the partials by re-applying the SAME index-range
//!   midpoint bisection the single-block tree uses, located via the boundary positions (the piece
//!   COUNT alone is insufficient — see [`canonical_combine`]).
//! - As long as the partition boundaries are themselves nodes of the canonical tree (they are,
//!   when chosen by recursive midpoint bisection — see [`canonical_partitions`]), the combined
//!   result is bit-for-bit identical to the single-block sum at 1, 2, …, N partitions. This is
//!   what AC-P0-05 (thread-count invariance) requires, under the **header-recorded**
//!   `partition_count`, not the detected CPU count.
//!
//! For conserved reservoirs an exact integer accumulator ([`canonical_sum_int`]) is preferred:
//! it is unconditionally partition-invariant and closes to exact equality (`ε_tol == 0`).

/// The f64 canonical reduction: a fixed-shape pairwise (binary-tree) sum.
///
/// The tree shape is a pure function of `arms.len()` (the element count `N`). It is byte-identical
/// regardless of how a parallel caller partitions the input, provided the caller reconstructs the
/// tree via [`canonical_subtree_sum`] + [`canonical_combine`] on canonical partition boundaries
/// (see the module docs). `n_cells` is accepted to match the FROZEN signature
/// (`canonical_sum(arms: &[f64], n_cells: usize) -> f64`) and to document that callers pass the
/// element count; the tree shape derives from `arms.len()`, which the caller guarantees equals the
/// per-cell element count for a per-cell reservoir sum.
///
/// Empty input sums to `0.0`. A single element returns itself unchanged (no spurious `+ 0.0`).
#[must_use]
pub fn canonical_sum(arms: &[f64], n_cells: usize) -> f64 {
    // `n_cells` is part of the FROZEN contract; the binding documents intent and is a no-op for
    // the shape, which is fixed by `arms.len()`. We deliberately do not branch on it.
    let _ = n_cells;
    canonical_subtree_sum(arms, 0, arms.len())
}

/// Sum the canonical subtree covering the index range `[lo, hi)` of `arms`.
///
/// This is the building block of [`canonical_sum`] and the entry point a parallel worker calls on
/// its assigned contiguous sub-range. The result is byte-identical to the contribution of that same
/// range inside a whole-block [`canonical_sum`], because the recursion uses the identical midpoint
/// split rule.
///
/// Out-of-range or inverted bounds are clamped to an empty range (returns `0.0`) — no panic.
#[must_use]
pub fn canonical_subtree_sum(arms: &[f64], lo: usize, hi: usize) -> f64 {
    let hi = hi.min(arms.len());
    if lo >= hi {
        return 0.0;
    }
    let len = hi - lo;
    if len == 1 {
        return arms[lo];
    }
    // Midpoint split: a pure function of the range length, so the tree shape depends only on `N`.
    let mid = lo + len / 2;
    let left = canonical_subtree_sum(arms, lo, mid);
    let right = canonical_subtree_sum(arms, mid, hi);
    left + right
}

/// Compute the canonical partition boundaries for `n` elements split into `parts` contiguous
/// pieces, by recursive midpoint bisection of `[0, n)`.
///
/// Every boundary returned is a node of the canonical tree, so a parallel caller that sums each
/// piece with [`canonical_subtree_sum`] and combines with [`canonical_combine`] reconstructs the
/// single-block tree byte-identically. `parts` is clamped to `[1, n]` (a degenerate request yields
/// the whole range as one piece, or one piece per element).
///
/// Returns a monotonic non-decreasing boundary vector `[0, b1, b2, …, n]`. The realized piece count
/// is `bounds.len() - 1`, which is `<= parts` (NOT necessarily exactly `parts`): the recursive
/// bisection stops subdividing a span once `hi - lo <= 1`, so a request for more pieces than the
/// range can be split into yields FEWER pieces. For example `canonical_partitions(13, 12)` returns 9
/// pieces (`[0,1,3,4,6,7,9,10,11,13]`), not 12. [`canonical_combine`]'s precondition is stated in
/// terms of the ACTUAL returned bounds (`bounds.len() - 1 == partials.len()`), not the requested
/// `parts`.
#[must_use]
pub fn canonical_partitions(n: usize, parts: usize) -> Vec<usize> {
    let parts = parts.clamp(1, n.max(1));
    let mut bounds = Vec::with_capacity(parts + 1);
    bisect(0, n, parts, &mut bounds);
    bounds.push(n);
    bounds
}

/// Recursively bisect `[lo, hi)` into `parts` contiguous pieces, pushing each piece's LOW boundary.
/// The split mirrors [`canonical_subtree_sum`]: left half gets `ceil(parts/2)` pieces over
/// `[lo, mid)`, right half the rest over `[mid, hi)`, with `mid = lo + (hi - lo) / 2`.
fn bisect(lo: usize, hi: usize, parts: usize, bounds: &mut Vec<usize>) {
    if parts <= 1 || hi - lo <= 1 {
        bounds.push(lo);
        return;
    }
    let mid = lo + (hi - lo) / 2;
    let left_parts = parts.div_ceil(2);
    bisect(lo, mid, left_parts, bounds);
    bisect(mid, hi, parts - left_parts, bounds);
}

/// Combine per-partition partial sums into the canonical global sum.
///
/// `partials[i]` must be [`canonical_subtree_sum`]`(arms, bounds[i], bounds[i+1])`, and `bounds`
/// must be exactly the slice RETURNED by [`canonical_partitions`] (NOT keyed to the requested
/// `parts`, which may exceed the realized piece count — see [`canonical_partitions`]): its length is
/// `partials.len() + 1` (one more than the actual number of pieces), monotonic non-decreasing, with
/// `bounds[0] == 0` and `bounds[partials.len()] == n`. The combine
/// reduces the partials using the **same index-range midpoint bisection** that [`canonical_sum`]
/// uses over `[0, n)`, so the resulting parenthesization matches the single-block tree exactly and
/// the combined value equals it byte-for-byte.
///
/// ## Why the boundary vector is required (and why the piece COUNT is insufficient)
///
/// The single-block tree splits a range `[lo, hi)` at the INDEX midpoint `lo + (hi - lo) / 2`. A
/// combine that instead recursed on the piece COUNT (splitting the partials slice by `ceil(n/2)`
/// pieces) only matches the index midpoint when `parts` is a power of two (or the boundaries happen
/// to bisect the index range evenly). For a general `parts` the two split the partials at DIFFERENT
/// places and diverge by 1 ULP — e.g. the minimal witness `N = 13, parts = 12`
/// (`bounds = [0,1,3,4,6,7,9,10,11,13]`, 9 pieces): the piece-count combine groups
/// `((((p0+p1)+p2)+(p3+p4)) + ((p5+p6)+(p7+p8)))`, but the index-midpoint tree over those same
/// pieces is `(((p0+p1)+(p2+p3)) + ((p4+p5)+((p6+p7)+p8)))`. Powers of two masked this bug; the
/// fix is to mirror the index midpoint, which needs the boundary positions, not just the count.
/// Every such index midpoint is itself a boundary node (because [`canonical_partitions`] places its
/// boundaries on tree-split points), so the recursion always finds a clean partition point. Empty
/// input combines to `0.0`.
#[must_use]
pub fn canonical_combine(partials: &[f64], bounds: &[usize]) -> f64 {
    // `bounds` carries `parts + 1` entries; the piece span is `bounds.len() - 1`. Defend against a
    // malformed pairing (NF-7, no panic): if `bounds` does not describe exactly `partials.len()`
    // pieces, fall back to summing the partials over the bounds we have.
    if bounds.len() < 2 || bounds.len() - 1 != partials.len() {
        return combine(
            partials,
            &fallback_bounds(partials.len()),
            0,
            partials.len(),
        );
    }
    combine(partials, bounds, 0, partials.len())
}

/// Reduce `partials[plo..phi]` by splitting at the INDEX-range midpoint of the covered range
/// `[bounds[plo], bounds[phi])`, mirroring [`canonical_subtree_sum`]'s bisection exactly so the
/// combine tree's parenthesization is identical to the single-block [`canonical_sum`] tree.
///
/// An empty piece span (`phi <= plo`) sums to `0.0` — this guards the degenerate
/// `canonical_combine(&[], &[0])` call (zero partials), without which the recursion would never
/// reach a singleton and would self-recurse forever (NF-7: no stack overflow / abort).
///
/// `mid` is always a boundary node for a well-formed [`canonical_partitions`] output (the boundaries
/// are placed on the tree-split points), and for such input the located split index `s` already
/// satisfies `plo < s < phi`. If — impossibly, for valid input — `mid` is not present in
/// `bounds[plo..=phi]`, OR (for MALFORMED non-monotonic `bounds` that slip past the length guard in
/// [`canonical_combine`]) the located `s` does not strictly lie inside `(plo, phi)`, we fall back to
/// splitting off the first piece (`s = plo + 1`). That fallback still makes strict progress (left =
/// one piece, right = a strictly shorter span — `combine` only recurses when `phi - plo >= 2`, so
/// `plo < plo + 1 < phi`), keeping the function total and panic-free (NF-7: no stack overflow /
/// abort) without ever indexing out of range. The `plo < s < phi` progress filter on the `find`
/// result is the load-bearing guard against non-monotonic `bounds`: without it, `find` could succeed
/// at `s == plo`, yielding a right child identical to the parent and self-recursing forever.
fn combine(partials: &[f64], bounds: &[usize], plo: usize, phi: usize) -> f64 {
    if phi <= plo {
        return 0.0;
    }
    if phi - plo == 1 {
        return partials[plo];
    }
    // Same midpoint rule as `canonical_subtree_sum`'s bisect over the index range it covers.
    // `saturating_sub` keeps `mid` total for MALFORMED non-monotonic `bounds` where
    // `bounds[phi] < bounds[plo]` (a plain `-` would panic on overflow in a checked build — itself
    // an NF-7 violation). For a valid (monotonic) `canonical_partitions` output `bounds[phi] >=
    // bounds[plo]` always holds, so the saturation never triggers and this is byte-identical to the
    // plain subtraction — the partition-invariance proof is unaffected. A saturated `mid` (which can
    // only equal `bounds[plo]` for descending input) is in turn rejected by the `plo < s < phi`
    // progress filter below, so it cannot cause a non-progressing split.
    let mid = bounds[plo] + (bounds[phi].saturating_sub(bounds[plo])) / 2;
    // `mid` is guaranteed to be a boundary; the defensive `unwrap_or` can never be load-bearing for
    // valid `canonical_partitions` output, and keeps the path total (no panic) if it ever were not.
    //
    // PROGRESS FILTER (NF-7 totality): `find` returns the FIRST `k` with `bounds[k] == mid`. For a
    // valid (monotonic) `canonical_partitions` output that `k` always satisfies `plo < k < phi`, so
    // both children are strictly shorter spans and the recursion terminates. For MALFORMED,
    // non-monotonic `bounds` whose length still matches `partials.len()` (so it bypasses the
    // `canonical_combine` length guard), `mid` can coincide with `bounds[plo]` or `bounds[phi]`,
    // making `find` succeed at `k == plo` (or `k == phi`) → a child span equal to the parent →
    // unbounded self-recursion (stack overflow / SIGABRT). The `.filter(plo < k < phi)` rejects any
    // non-progressing split point and falls through to `plo + 1`. Since `combine` only reaches this
    // code when `phi - plo >= 2`, `plo + 1` always satisfies `plo < plo + 1 < phi`, so the fallback
    // is provably progressing. On valid input `plo < s < phi` already holds, so the filter is a
    // strict no-op there and the partition-invariance / byte-identity proof is unaffected.
    let s = (plo..=phi)
        .find(|&k| bounds[k] == mid)
        .filter(|&k| k > plo && k < phi)
        .unwrap_or(plo + 1);
    combine(partials, bounds, plo, s) + combine(partials, bounds, s, phi)
}

/// Synthesize a boundary vector for `parts` pieces over the index range `[0, parts)` so the
/// defensive fallback in [`canonical_combine`] (malformed `bounds`) still combines deterministically
/// in the canonical tree shape. One index per piece reproduces the single-block midpoint recursion.
fn fallback_bounds(parts: usize) -> Vec<usize> {
    (0..=parts).collect()
}

/// Exact integer/fixed-point arm reduction (D-008).
///
/// Integer addition is associative and exact, so the sum is independent of partition shape and of
/// element order. Conserved reservoirs that adopt a fixed-point representation use this path; the
/// closure assertion then degenerates to equality (`ε_tol == 0`).
///
/// ## The `i128` accumulator cannot overflow for any realizable `&[i64]` (proof)
///
/// Each term satisfies `|i128::from(a)| <= i64::MAX < 2^63`. After summing `len` terms the partial
/// magnitude is at most `len * (2^63 - 1) < len * 2^63`. Overflowing `i128` requires the magnitude
/// to reach `2^127`, i.e. `len > 2^127 / 2^63 = 2^64`. A `&[i64]` slice cannot have more than
/// `usize::MAX <= 2^64 - 1` elements (and each occupies 8 bytes, so the real bound is far smaller),
/// so `len > 2^64` is impossible — the accumulator NEVER overflows for any slice the type system can
/// produce. The `saturating_add` is therefore strictly UNREACHABLE defensive code, present only to
/// keep the function total without an arithmetic panic (NF-7: prefer a total path over an abort);
/// the contract's preference for loud failure over silent clamping is satisfied because the clamp
/// branch is provably dead. (Were a hypothetical wider input ever possible, this would saturate at
/// `i128::MIN/MAX` rather than wrap — overflow-checks are on, so a plain `+` would panic instead.)
#[must_use]
pub fn canonical_sum_int(arms: &[i64]) -> i128 {
    let mut acc: i128 = 0;
    for &a in arms {
        // UNREACHABLE saturation (see the proof above): for any `&[i64]`, `len <= 2^64` keeps
        // `|acc| < 2^64 * 2^63 = 2^127`, well inside `i128`. Kept only to stay total (NF-7).
        acc = acc.saturating_add(i128::from(a));
    }
    acc
}

#[cfg(test)]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_lossless,
    clippy::float_cmp,
    clippy::unwrap_used
)]
mod tests {
    use super::*;

    /// Reduce `arms` as `parts` partitions and prove byte-identity with the single-block sum.
    fn partitioned(arms: &[f64], parts: usize) -> f64 {
        let bounds = canonical_partitions(arms.len(), parts);
        let partials: Vec<f64> = bounds
            .windows(2)
            .map(|w| canonical_subtree_sum(arms, w[0], w[1]))
            .collect();
        canonical_combine(&partials, &bounds)
    }

    #[test]
    fn empty_and_singleton() {
        assert_eq!(canonical_sum(&[], 0).to_bits(), 0.0f64.to_bits());
        assert_eq!(canonical_sum(&[42.5], 1).to_bits(), 42.5f64.to_bits());
    }

    #[test]
    fn partition_shape_invariance_f64() {
        // Adversarial sweep over MANY non-power-of-two `parts` across several N. The historic bug
        // (combine recursing on the piece COUNT instead of the index midpoint) is invisible at
        // powers of two but diverges by 1 ULP for general `parts > ~N/2` — so this MUST include the
        // minimal witness (N=13, parts=12) and a dense band of odd/non-pow2 counts. On the buggy
        // combine this test FAILS (e.g. N=13,parts=12 differs by 1 ULP); on the index-midpoint
        // combine it passes byte-for-byte.
        for &n in &[13usize, 100, 257, 1000] {
            let arms: Vec<f64> = (0..n).map(|i| (i as f64) * 1.000_000_3 + 0.25).collect();
            let whole = canonical_sum(&arms, n);
            let mut parts_set: Vec<usize> = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 64, n];
            parts_set.retain(|&p| p <= n);
            // The minimal witness must always be present.
            if n >= 12 {
                assert!(
                    parts_set.contains(&12),
                    "witness parts=12 missing for N={n}"
                );
            }
            for parts in parts_set {
                let got = partitioned(&arms, parts);
                assert_eq!(
                    got.to_bits(),
                    whole.to_bits(),
                    "N={n} partition count {parts} diverged from single-block"
                );
            }
        }
    }

    #[test]
    fn partition_invariance_exhaustive_small_n() {
        // ZERO divergence over EVERY `parts in 1..=N` for a couple of small N — this is the
        // strongest form of AC-P0-05 byte-identity and brute-forces the entire combine tree space.
        for &n in &[13usize, 23, 37, 64] {
            let arms: Vec<f64> = (0..n)
                .map(|i| (i as f64) * 0.987_654_3 - 7.5 + ((i % 5) as f64) * 1e-9)
                .collect();
            let whole = canonical_sum(&arms, n);
            for parts in 1..=n {
                assert_eq!(
                    partitioned(&arms, parts).to_bits(),
                    whole.to_bits(),
                    "N={n} parts={parts} diverged (exhaustive sweep)"
                );
            }
        }
    }

    #[test]
    fn combine_malformed_bounds_is_total() {
        // NF-7: a mismatched (partials, bounds) pairing must not panic; it falls back to the
        // canonical tree over the partials themselves. Mirrors `canonical_partitions(parts, parts)`
        // (one piece per element) so the fallback is deterministic.
        let partials = [1.0f64, 2.0, 3.0, 4.0, 5.0];
        // Too-short bounds, empty bounds, and over-long bounds all route to the fallback path.
        let fb = canonical_combine(&partials, &[0, 5]);
        let expect = canonical_sum(&partials, partials.len());
        assert_eq!(fb.to_bits(), expect.to_bits());
        assert_eq!(
            canonical_combine(&partials, &[]).to_bits(),
            expect.to_bits()
        );
        assert_eq!(
            canonical_combine(&partials, &[0, 1, 2, 3, 4, 5, 6, 7]).to_bits(),
            expect.to_bits()
        );
        // Empty partials still combine to 0.0 with any bounds.
        assert_eq!(canonical_combine(&[], &[0]).to_bits(), 0.0f64.to_bits());
    }

    #[test]
    fn combine_length_matching_nonmonotonic_bounds_is_total() {
        // NF-7 totality BLOCKER regression. A MALFORMED, non-monotonic `bounds` whose length still
        // matches `partials.len()` (so `bounds.len() - 1 == partials.len()`) BYPASSES the
        // `canonical_combine` length guard and flows straight into `combine` on the raw bounds.
        // Without the `plo < s < phi` progress filter, the index-midpoint `find` can succeed at
        // `s == plo` (no progress) and the right child `combine(_, _, s, phi)` equals the parent
        // `[plo, phi)` → unbounded self-recursion → stack overflow / SIGABRT. This test FAILS
        // (aborts) on the unfixed code and PASSES (terminates, finite) on the fixed code.
        //
        // Each case must TERMINATE and return a finite f64; the exact value is unspecified for
        // malformed input (the only contract is totality — no panic, no abort, NF-7).

        // Exact reproducer from the blocker report: len-1 == 3 == partials.len();
        // mid hits bounds[0] → s would be plo with no progress; filter forces plo+1.
        let r1 = canonical_combine(&[1.0, 2.0, 3.0], &[3, 7, 4, 5]);
        assert!(
            r1.is_finite(),
            "non-monotonic bounds [3,7,4,5] must terminate finite, got {r1}"
        );

        // Another non-monotonic length-matching vector (3 partials, 4 bounds).
        let r2 = canonical_combine(&[1.0, 2.0, 3.0], &[0, 9, 1, 13]);
        assert!(
            r2.is_finite(),
            "non-monotonic bounds [0,9,1,13] must terminate finite, got {r2}"
        );

        // All-equal bounds: every midpoint equals every boundary, so the unfiltered `find` always
        // lands on `plo` (zero progress) — the worst case for the old code.
        let r3 = canonical_combine(&[1.0, 2.0, 3.0], &[5, 5, 5, 5]);
        assert!(
            r3.is_finite(),
            "constant bounds [5,5,5,5] must terminate finite, got {r3}"
        );

        // A descending vector — also non-monotonic, length-matching.
        let r4 = canonical_combine(&[10.0, 20.0, 30.0, 40.0], &[8, 6, 4, 2, 0]);
        assert!(
            r4.is_finite(),
            "descending bounds must terminate finite, got {r4}"
        );
    }

    #[test]
    fn partition_invariance_at_header_partition_count() {
        // Use the header-recorded partition_count from the constants table, not a CPU count.
        let pc = ages_constants::ConstantsTable::provisional().partition_count as usize;
        let n = 4097usize;
        let arms: Vec<f64> = (0..n).map(|i| ((i % 17) as f64) * 0.333 - 1.5).collect();
        let whole = canonical_sum(&arms, n);
        assert_eq!(partitioned(&arms, pc).to_bits(), whole.to_bits());
    }

    #[test]
    fn associativity_trap_differs_from_left_fold() {
        // Catastrophic-absorption trap. A naive LEFT fold computes `((1 + 1e16) − 1e16)`: the
        // `1.0` is below the ULP of `1e16` (ULP ≈ 2 there), so `1 + 1e16` rounds back to `1e16`
        // and the `1.0` is absorbed and lost ⇒ left fold = 0.0. The canonical pairwise tree splits
        // `[0,3)` at mid=1 as `arms[0] + sum([1e16, −1e16])` = `1.0 + 0.0` = `1.0`, recovering the
        // exact true sum. This proves the reduction is genuinely pairwise, NOT a left fold.
        let arms = vec![1.0f64, 1.0e16, -1.0e16];
        let true_sum = 1.0f64;

        let left_fold = arms.iter().fold(0.0f64, |acc, &x| acc + x);
        let tree = canonical_sum(&arms, arms.len());

        assert_ne!(
            left_fold.to_bits(),
            tree.to_bits(),
            "input is not actually an associativity trap"
        );
        assert_eq!(tree, true_sum, "pairwise tree should recover the true sum");
        assert_eq!(left_fold, 0.0, "left fold absorbs and loses the 1.0");

        // The tree is STILL partition-invariant on this adversarial input at every split count.
        let whole = tree;
        for &parts in &[1usize, 2, 3, arms.len()] {
            assert_eq!(partitioned(&arms, parts).to_bits(), whole.to_bits());
        }

        // A longer absorption ladder: 1e16 FIRST, then 50 ones, then −1e16. The left fold absorbs
        // every one into the running 1e16 (each `1.0` is below the ULP of `1e16`) and loses them
        // all ⇒ 0.0. The pairwise tree adds the ones in balanced sub-trees so most survive: it is
        // dramatically closer to the true sum (50) than the left fold, and remains
        // partition-invariant. (Exact recovery is layout-dependent; the load-bearing claims are
        // "differs from left fold" and "far closer to truth", plus partition invariance.)
        let mut ladder = vec![1.0e16f64];
        ladder.extend(std::iter::repeat_n(1.0, 50));
        ladder.push(-1.0e16);
        let true_ladder = 50.0f64;
        let lad_tree = canonical_sum(&ladder, ladder.len());
        let lad_lf = ladder.iter().fold(0.0f64, |a, &x| a + x);
        assert_eq!(
            lad_lf, 0.0,
            "left fold loses all 50 ones into the 1e16 running sum"
        );
        assert_ne!(
            lad_tree.to_bits(),
            lad_lf.to_bits(),
            "tree must differ from left fold"
        );
        assert!(
            (lad_tree - true_ladder).abs() < (lad_lf - true_ladder).abs(),
            "tree ({lad_tree}) must be closer to the true sum ({true_ladder}) than left fold ({lad_lf})"
        );
        // Partition invariance still holds byte-for-byte on this adversarial input.
        for &parts in &[1usize, 2, 4, 7, ladder.len()] {
            assert_eq!(partitioned(&ladder, parts).to_bits(), lad_tree.to_bits());
        }
    }

    #[test]
    fn integer_path_exact_and_partition_free() {
        let arms: Vec<i64> = (0..1234).map(|i| (i as i64) * 7 - 4000).collect();
        let expected: i128 = arms.iter().map(|&a| i128::from(a)).sum();
        assert_eq!(canonical_sum_int(&arms), expected);
        // Reverse order yields the exact same integer total (order/partition independence).
        let mut rev = arms.clone();
        rev.reverse();
        assert_eq!(canonical_sum_int(&rev), expected);
    }

    #[test]
    fn integer_path_saturates_not_wraps() {
        let arms = [i64::MAX, i64::MAX, i64::MAX];
        let expected = i128::from(i64::MAX) * 3;
        assert_eq!(canonical_sum_int(&arms), expected);
        // Pathological huge list cannot panic; saturation guards the i128 ceiling.
        let big = vec![i64::MAX; 8];
        assert_eq!(canonical_sum_int(&big), i128::from(i64::MAX) * 8);
    }

    #[test]
    fn subtree_bounds_are_total() {
        let arms = [1.0, 2.0, 3.0];
        // Out-of-range / inverted bounds clamp to empty, never panic.
        assert_eq!(
            canonical_subtree_sum(&arms, 5, 10).to_bits(),
            0.0f64.to_bits()
        );
        assert_eq!(
            canonical_subtree_sum(&arms, 2, 1).to_bits(),
            0.0f64.to_bits()
        );
        assert_eq!(canonical_subtree_sum(&arms, 0, 100), 6.0);
    }

    #[test]
    fn canonical_partitions_cover_and_are_ordered() {
        for &(n, parts) in &[(0usize, 1usize), (1, 1), (1, 5), (10, 3), (1000, 8), (7, 7)] {
            let b = canonical_partitions(n, parts);
            assert_eq!(*b.first().unwrap(), 0);
            assert_eq!(*b.last().unwrap(), n);
            // Monotonic non-decreasing boundaries.
            for w in b.windows(2) {
                assert!(w[0] <= w[1]);
            }
        }
    }
}
