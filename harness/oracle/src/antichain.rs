//! `antichain` — the **road-incomparability antichain ensemble GRADER** (M5/P3 Wave 3,
//! BACKLOG `P3-ANTICHAIN-ORACLE`, grading **AC-P3-04** + the AC-P3-03 different-road property).
//!
//! Pure, total functions over realized-capability SETS represented as fixed-width **bitsets** (a
//! `&[u64]` word slice — the same shape as [`ages_world::TechCapabilitySet`]'s `bits`, but the grader
//! is deliberately decoupled from that type so it grades a PROPERTY over abstract sets, never a
//! particular carrier). The test harness lowers each world's realized-rung set into a [`CapSet`] and
//! grades the ensemble against the antichain property.
//!
//! # The AC-P3-04 antichain property (SPEC AC-P3-04 / OQ-3)
//!
//! A discovered ensemble of terminal-capability sets clears the **road-incomparability antichain**
//! property iff:
//!
//! 1. **Pairwise NO-DOMINANCE / NON-SUBSET** — for every UNORDERED pair of DISTINCT sets `(a, b)`,
//!    neither is a subset of the other (`!(a ⊆ b) && !(b ⊆ a)`): they are INCOMPARABLE roads, neither
//!    a "more advanced" version of the other (no single road dominates). Identical sets are NOT a
//!    violation by themselves (a duplicate road is the same road), but they DO collapse a cluster — so
//!    the cluster bar (below) is what rejects an all-identical degenerate ensemble.
//! 2. **≥ `k_floor` incomparable CLUSTERS** — partition the DISTINCT sets so two sets share a cluster
//!    iff they are COMPARABLE (one ⊆ the other), then count the clusters. The ensemble must realize at
//!    least `k_floor` pairwise-incomparable clusters, with `k_floor` read **SYMBOLICALLY** from the
//!    provisional census constant (`ConstantsTable::provisional().caps.k_floor`, OQ-3 — NEVER a
//!    hardcoded number).
//!
//! Read symbolically: the grader takes `k_floor` as an ARGUMENT (the test supplies the provisional
//! constant); it never embeds a literal floor.
//!
//! # Determinism + totality (NF-1 / NF-7)
//!
//! Every function is a pure function of its inputs — no RNG, no clock, no `HashMap` iteration (the
//! cluster scan is over indices in ascending order). Subset/incomparability over fixed-width words is
//! exact (`a & !b == 0` per word, byte-exact — no float). A ragged pair (different word lengths) is
//! handled by treating the missing high words as zero (a shorter set's high bits are clear). Total: no
//! panic, no unwrap — every index access is a `.get(..)`.
// Domain jargon (AC-P3-*, OQ-3, NF-*, ⊆, k_floor, antichain) reads better unbackticked in this
// doc-heavy grader module (LEARNINGS §D).
#![allow(clippy::doc_markdown)]
#![forbid(unsafe_code)]

/// A realized-capability SET as a fixed-width bitset of `u64` words (the shape of a
/// [`ages_world::TechCapabilitySet`]'s `bits`, decoupled so the grader is carrier-agnostic). Bit `b`
/// is the rung index `b` (`word = b / 64`, `bit = b % 64`). Cheap to clone (a small `Vec<u64>`); the
/// realized ladders are tiny (one or two words).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CapSet {
    /// The capability words. Trailing zero words are semantically irrelevant (a shorter set's high
    /// bits read clear), so a ragged comparison is well-defined.
    words: Vec<u64>,
}

impl CapSet {
    /// Build a [`CapSet`] from a slice of words (e.g. a `TechCapabilitySet`'s `bits`). Copies the
    /// words verbatim; trailing zero words are harmless.
    #[must_use]
    pub fn from_words(words: &[u64]) -> Self {
        Self {
            words: words.to_vec(),
        }
    }

    /// Build a [`CapSet`] from explicit rung-bit indices (the planted-set constructor the non-vacuity
    /// tests use). An out-of-range-for-`u64`-array bit grows the word vector as needed; this is a TEST
    /// / construction convenience, total (no panic).
    #[must_use]
    pub fn from_bits(bits: &[usize]) -> Self {
        let max_word = bits.iter().map(|b| b / 64).max().unwrap_or(0);
        let mut words = vec![0u64; max_word + 1];
        for &b in bits {
            let w = b / 64;
            if let Some(slot) = words.get_mut(w) {
                *slot |= 1u64 << (b % 64);
            }
        }
        Self { words }
    }

    /// True iff this set is EMPTY (no rung realized) — every word is zero.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    /// The number of realized rungs (popcount over the words) — a diagnostic / non-vacuity readout.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.words.iter().map(|w| w.count_ones()).sum()
    }

    /// True iff rung `bit` is realized (set) in this set. Out-of-range (a high word that does not
    /// exist) reads clear (total — the zero-extended high-word rule). The exact-bit readout the
    /// AC-P3-03 no-catch-up assertion keys on.
    #[must_use]
    pub fn has(&self, bit: usize) -> bool {
        (self.word(bit / 64) >> (bit % 64)) & 1 == 1
    }

    /// True iff ANY of the given rung `bits` is realized — the "did this road ever realize a rung the
    /// foundation-rich road owns?" readout (AC-P3-03 no-catch-up). Total.
    #[must_use]
    pub fn has_any(&self, bits: &[usize]) -> bool {
        bits.iter().any(|&b| self.has(b))
    }

    /// The `i`-th word, treating an out-of-range (high) word as zero — the ragged-length rule (a
    /// shorter set's high bits are clear). Total.
    fn word(&self, i: usize) -> u64 {
        self.words.get(i).copied().unwrap_or(0)
    }
}

/// True iff `a ⊆ b` (every realized rung of `a` is realized in `b`) — exact over the bitset words:
/// `a & !b == 0` per word (no bit of `a` lies outside `b`). Ragged lengths are handled by the
/// zero-extended [`CapSet::word`]. Total / pure (NF-1 / NF-7). Note `a ⊆ a` is true (reflexive) and
/// `EMPTY ⊆ x` for all `x`.
#[must_use]
pub fn is_subset(a: &CapSet, b: &CapSet) -> bool {
    let n = a.words.len().max(b.words.len());
    (0..n).all(|i| a.word(i) & !b.word(i) == 0)
}

/// True iff `a` DOMINATES `b`: `b ⊆ a` AND `a != b` (`a` realizes every rung of `b` and strictly
/// more) — the "more advanced road" relation. A strict superset. Total / pure.
#[must_use]
pub fn dominates(a: &CapSet, b: &CapSet) -> bool {
    is_subset(b, a) && a != b
}

/// True iff `a` and `b` are INCOMPARABLE — the road-incomparability core: NEITHER is a subset of the
/// other (`!(a ⊆ b) && !(b ⊆ a)`). Incomparable sets are pairwise non-dominant AND non-subset by
/// construction. NOTE: two IDENTICAL sets are COMPARABLE (each is a subset of the other), so they are
/// NOT incomparable — a duplicate road is the same road, handled by the cluster bar. Total / pure.
#[must_use]
pub fn incomparable(a: &CapSet, b: &CapSet) -> bool {
    !is_subset(a, b) && !is_subset(b, a)
}

/// The de-duplicated DISTINCT sets of an ensemble, in first-seen order (deterministic — a linear scan,
/// no `HashMap`). Duplicate roads collapse to one representative (a duplicate is the same road). Total.
#[must_use]
fn distinct(sets: &[CapSet]) -> Vec<CapSet> {
    let mut out: Vec<CapSet> = Vec::new();
    for s in sets {
        if !out.iter().any(|o| o == s) {
            out.push(s.clone());
        }
    }
    out
}

/// The number of pairwise-INCOMPARABLE CLUSTERS in an ensemble: partition the DISTINCT sets so two
/// sets share a cluster iff they are COMPARABLE (one ⊆ the other — same road, different depth), then
/// count the resulting groups. Comparability is the union-find merge relation; the count is the number
/// of connected components under "comparable".
///
/// Determinism (NF-1): the union-find scans pairs in ascending `(i, j)` index order; the component
/// count is a pure function of the distinct-set membership. Total / no panic.
#[must_use]
pub fn incomparable_cluster_count(sets: &[CapSet]) -> usize {
    let distinct = distinct(sets);
    let n = distinct.len();
    if n == 0 {
        return 0;
    }
    // Union-find over the distinct sets; MERGE i and j iff they are COMPARABLE (one ⊆ the other).
    let mut parent: Vec<usize> = (0..n).collect();
    for i in 0..n {
        for j in (i + 1)..n {
            let comparable = {
                let (a, b) = (&distinct[i], &distinct[j]);
                is_subset(a, b) || is_subset(b, a)
            };
            if comparable {
                let ri = uf_find(&mut parent, i);
                let rj = uf_find(&mut parent, j);
                if ri != rj {
                    // Merge toward the smaller root index (deterministic, order-free).
                    let (lo, hi) = if ri < rj { (ri, rj) } else { (rj, ri) };
                    if let Some(slot) = parent.get_mut(hi) {
                        *slot = lo;
                    }
                }
            }
        }
    }
    // Count distinct roots.
    let mut roots: Vec<usize> = (0..n).map(|i| uf_find(&mut parent, i)).collect();
    roots.sort_unstable();
    roots.dedup();
    roots.len()
}

/// Union-find root of `x` with deterministic path-halving (point `x` at its grandparent each hop).
/// Total: an out-of-range index is its own root (never panics). Hoisted to module scope (clippy
/// `items_after_statements` — LEARNINGS §D).
fn uf_find(parent: &mut [usize], mut x: usize) -> usize {
    while parent.get(x).copied().unwrap_or(x) != x {
        let p = parent.get(x).copied().unwrap_or(x);
        let gp = parent.get(p).copied().unwrap_or(p);
        if let Some(slot) = parent.get_mut(x) {
            *slot = gp;
        }
        x = gp;
    }
    x
}

/// The detailed verdict of grading an ensemble against the AC-P3-04 antichain property — a value, so
/// the test (and a critic) can read WHICH sub-property held / failed (LEARNINGS §E: a report, not a
/// bare bool). All fields are diagnostics over the SAME ensemble + `k_floor`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AntichainReport {
    /// The number of DISTINCT sets in the ensemble (duplicates collapsed).
    pub distinct_sets: usize,
    /// True iff EVERY unordered pair of DISTINCT sets is incomparable (pairwise non-dominance /
    /// non-subset). This is the pure-antichain core.
    pub pairwise_incomparable: bool,
    /// The number of pairwise-incomparable CLUSTERS (comparable sets share a cluster).
    pub cluster_count: usize,
    /// The symbolic `k_floor` the ensemble was graded against (echoed for the report — NEVER a
    /// hardcoded literal; the caller passes the provisional census constant).
    pub k_floor: u32,
    /// True iff `cluster_count >= k_floor` — the ≥ k clusters bar.
    pub clears_cluster_floor: bool,
}

impl AntichainReport {
    /// True iff the ensemble clears the FULL AC-P3-04 antichain property: pairwise non-dominance /
    /// non-subset AND ≥ `k_floor` incomparable clusters.
    #[must_use]
    pub fn is_antichain(&self) -> bool {
        self.pairwise_incomparable && self.clears_cluster_floor
    }
}

/// Grade an ensemble of terminal-capability sets against the AC-P3-04 road-incomparability antichain
/// property at the SYMBOLIC `k_floor` (the provisional census constant — read symbolically by the
/// caller, OQ-3). Returns a detailed [`AntichainReport`]. Pure / total / deterministic.
///
/// The DISTINCT sets are graded (a duplicate road is the same road): pairwise incomparability is over
/// distinct pairs, and the cluster floor is over the distinct partition. An ensemble with `< 2`
/// distinct sets is trivially pairwise-incomparable (no distinct pair) but will only clear the cluster
/// floor when `k_floor <= 1` — so a single-cluster degenerate fails for the realistic `k_floor >= 2`.
#[must_use]
pub fn grade_antichain(sets: &[CapSet], k_floor: u32) -> AntichainReport {
    let distinct = distinct(sets);
    let n = distinct.len();
    let mut pairwise_incomparable = true;
    for i in 0..n {
        for j in (i + 1)..n {
            if !incomparable(&distinct[i], &distinct[j]) {
                pairwise_incomparable = false;
            }
        }
    }
    let cluster_count = incomparable_cluster_count(sets);
    let clears_cluster_floor = cluster_count >= k_floor as usize;
    AntichainReport {
        distinct_sets: n,
        pairwise_incomparable,
        cluster_count,
        k_floor,
        clears_cluster_floor,
    }
}

/// Grade an ensemble and return the single boolean verdict (the FULL property: pairwise non-dominance
/// / non-subset AND ≥ `k_floor` clusters). A convenience over [`grade_antichain`]. `k_floor` is read
/// SYMBOLICALLY by the caller (the provisional census constant).
#[must_use]
pub fn is_antichain(sets: &[CapSet], k_floor: u32) -> bool {
    grade_antichain(sets, k_floor).is_antichain()
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn subset_and_dominance_are_exact_over_the_bitset() {
        let a = CapSet::from_bits(&[0, 2]); // {0,2}
        let ab = CapSet::from_bits(&[0, 1, 2]); // {0,1,2} ⊇ {0,2}
        assert!(is_subset(&a, &ab), "{{0,2}} ⊆ {{0,1,2}}");
        assert!(!is_subset(&ab, &a), "{{0,1,2}} ⊄ {{0,2}}");
        assert!(dominates(&ab, &a), "{{0,1,2}} dominates {{0,2}}");
        assert!(!dominates(&a, &ab));
        // Reflexive: a ⊆ a, but a does NOT dominate a (equal sets).
        assert!(is_subset(&a, &a));
        assert!(!dominates(&a, &a));
    }

    #[test]
    fn empty_is_a_subset_of_everything() {
        let empty = CapSet::from_bits(&[]);
        let x = CapSet::from_bits(&[1, 3]);
        assert!(empty.is_empty());
        assert!(is_subset(&empty, &x), "EMPTY ⊆ x");
        assert!(!is_subset(&x, &empty), "x ⊄ EMPTY (x non-empty)");
        assert!(
            !incomparable(&empty, &x),
            "EMPTY is comparable to everything"
        );
    }

    #[test]
    fn incomparable_sets_share_a_disjoint_rung() {
        let a = CapSet::from_bits(&[0, 2]); // {0,2}
        let b = CapSet::from_bits(&[1, 3]); // {1,3} — disjoint, neither ⊆ the other
        assert!(incomparable(&a, &b), "{{0,2}} and {{1,3}} are incomparable");
        assert_eq!(a.count(), 2);
        assert_eq!(b.count(), 2);
    }

    #[test]
    fn ragged_word_lengths_compare_high_words_as_zero() {
        // A two-word set whose only set bit is in word 0 equals a one-word set with the same bit.
        let short = CapSet::from_bits(&[5]);
        let long = CapSet {
            words: vec![1u64 << 5, 0],
        };
        assert!(is_subset(&short, &long) && is_subset(&long, &short));
        assert!(!incomparable(&short, &long), "equal sets are comparable");
    }

    #[test]
    fn cluster_count_groups_comparable_sets() {
        // {0,2}, {1,3}, {2} — {2} ⊆ {0,2} (same cluster); {1,3} incomparable to both ⇒ 2 clusters.
        let sets = vec![
            CapSet::from_bits(&[0, 2]),
            CapSet::from_bits(&[1, 3]),
            CapSet::from_bits(&[2]),
        ];
        assert_eq!(incomparable_cluster_count(&sets), 2);
    }
}
