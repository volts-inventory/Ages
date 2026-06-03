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
//! - The driver then combines the per-worker partial sums with [`canonical_combine`], which
//!   reduces the partials using the SAME balanced-tree shape over the *partition boundaries*.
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
/// Returns `parts + 1` boundaries: `[0, b1, b2, …, n]`.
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
/// `partials[i]` must be [`canonical_subtree_sum`]`(arms, bounds[i], bounds[i+1])` for the
/// `bounds` returned by [`canonical_partitions`]`(n, partials.len())`. The combine reduces the
/// partials with the **same `div_ceil`-left bisection** that [`canonical_partitions`] used to place
/// the boundaries, so the resulting parenthesization matches the single-block [`canonical_sum`]
/// tree exactly and the combined value equals it byte-for-byte.
///
/// Critically this is NOT a fresh balanced tree over the flat partials (`canonical_subtree_sum`
/// splits at the slice midpoint, allocating `floor(len/2)` to the left), because the range tree
/// allocates `ceil(parts/2)` pieces to the left half `[0, n/2)`. Combining at the slice midpoint
/// would re-associate the partials and diverge by 1 ULP at odd `parts` (a real bug found in the
/// initial draft — see LEARNINGS L13). Empty input combines to `0.0`.
#[must_use]
pub fn canonical_combine(partials: &[f64]) -> f64 {
    combine_range(partials, 0, partials.len())
}

/// Reduce `partials[lo..hi]` mirroring [`bisect`]'s `div_ceil(2)` left-piece allocation, so the
/// combine tree's parenthesization is identical to how [`canonical_partitions`] nested the
/// boundaries inside the single-block [`canonical_sum`] tree.
fn combine_range(partials: &[f64], lo: usize, hi: usize) -> f64 {
    let hi = hi.min(partials.len());
    if lo >= hi {
        return 0.0;
    }
    let n = hi - lo;
    if n == 1 {
        return partials[lo];
    }
    // Match `bisect`: the left group takes `ceil(n/2)` pieces, the right group the rest.
    let left = n.div_ceil(2);
    combine_range(partials, lo, lo + left) + combine_range(partials, lo + left, hi)
}

/// Exact integer/fixed-point arm reduction (D-008).
///
/// Integer addition is associative and exact, so the sum is independent of partition shape and of
/// element order. Conserved reservoirs that adopt a fixed-point representation use this path; the
/// closure assertion then degenerates to equality (`ε_tol == 0`). Uses `i128` accumulation so a
/// long arm list of `i64` magnitudes cannot overflow in practice; the result saturates rather than
/// wrapping (overflow-checks are on, but saturation keeps the function total — NF-7).
#[must_use]
pub fn canonical_sum_int(arms: &[i64]) -> i128 {
    let mut acc: i128 = 0;
    for &a in arms {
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
        canonical_combine(&partials)
    }

    #[test]
    fn empty_and_singleton() {
        assert_eq!(canonical_sum(&[], 0).to_bits(), 0.0f64.to_bits());
        assert_eq!(canonical_sum(&[42.5], 1).to_bits(), 42.5f64.to_bits());
    }

    #[test]
    fn partition_shape_invariance_f64() {
        // A length that is not a power of two, so the tree is genuinely unbalanced.
        let n = 1000usize;
        let arms: Vec<f64> = (0..n).map(|i| (i as f64) * 1.000_000_3 + 0.25).collect();
        let whole = canonical_sum(&arms, n);
        for &parts in &[1usize, 2, 3, 4, 5, 7, 8, 13, 64, n] {
            let got = partitioned(&arms, parts);
            assert_eq!(
                got.to_bits(),
                whole.to_bits(),
                "partition count {parts} diverged from single-block"
            );
        }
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
