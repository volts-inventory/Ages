//! Content-key total ordering (M4/P2, DECISIONS D-031) — the AC-P2-11 / AC-P2-08 contract.
//!
//! The canonical TOTAL ORDER over science search CANDIDATES — the determinism backbone (NF-1):
//! candidate generation, eviction, and the rotation cursor are all expressed as positions in THIS
//! order, NEVER as array indices (so relocating a node slot cannot perturb the trajectory).
//!
//! # The order (AC-P2-11 cross-impl parity contract; AC-P2-08 score tie-break)
//!
//! A CANDIDATE is a relation-type plus a bounded tuple of channel content-keys. Its canonical key is
//! the **lexicographic tuple**:
//!
//! 1. **the channel keys** — each channel's `(sense-id, phenomenon-id)` pair, compared
//!    field-by-field lexicographically; for an **ORDERED** relation-type the operand positions are
//!    PRESERVED, for a **SYMMETRIC** relation-type the per-channel keys are first SORTED so operand
//!    relabeling is invariant (the ordered/symmetric convention is keyed to relation-type by the
//!    grammar — [`crate::grammar::is_symmetric`]);
//! 2. **then the relation-type-id** — the [`ages_world::RelationType`] DISCRIMINANT order, which
//!    `ages-world` froze (the variant declaration order = the relation-type-id order; pinned by
//!    [`relation_type_id`] + the `relation_type_id_is_discriminant_order` test).
//!
//! Arity-1 is the degenerate `(sense-id, phenomenon-id)` then relation-type-id. This order depends
//! ONLY on content-key ids + relation-type-id — NEVER on allocation / admission / insertion order,
//! NEVER on a float score, NEVER unsorted-map iteration. It is a deterministic TOTAL order
//! (antisymmetric + transitive + total — tested below).
//!
//! # Frozen-`ContentKey` note (P2-SCHEMA critic MINOR-1)
//!
//! `ages_world::ContentKey` derives `Eq`/`Hash` but NOT `Ord`, and it is FROZEN (we may not derive
//! `Ord` on it). So the ordering here is defined over the `(sense, phenomenon, relation)` COMPONENT
//! tuple — field-order lexicographic IS the AC-P2-11 contract — via [`channel_key`] /
//! [`relation_type_id`], not a derived `Ord` on the frozen type.

use core::cmp::Ordering;

use ages_constants::ConstantsTable;
use ages_world::{ContentKey, PhenomenonId, RelationType, SenseId};

/// A single channel's content key for ordering: the `(sense-id, phenomenon-id)` pair, as plain
/// `u16`s in the FROZEN field order (`sense` is the major key, `phenomenon` the minor). This is the
/// per-operand sort/compare key; a candidate orders by the lexicographic tuple of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelKey {
    /// The sense / modality id (major component).
    pub sense: u16,
    /// The phenomenon id (minor component).
    pub phenomenon: u16,
}

impl ChannelKey {
    /// Build a channel key from a sense / phenomenon id pair.
    #[must_use]
    pub fn new(sense: SenseId, phenomenon: PhenomenonId) -> Self {
        Self {
            sense: sense.0,
            phenomenon: phenomenon.0,
        }
    }
}

/// The `(sense-id, phenomenon-id)` ordering key of a [`ContentKey`]'s channel components — the
/// per-channel operand key (the relation-type is ordered SEPARATELY, as the final tuple component).
#[must_use]
pub fn channel_key(content: ContentKey) -> ChannelKey {
    ChannelKey::new(content.sense, content.phenomenon)
}

/// The canonical **relation-type-id** of a [`RelationType`] — its DISCRIMINANT (variant declaration)
/// order, which `ages-world` froze. This is the relation-type basis of the canonical content-key
/// total order (the FINAL tuple component) and the order the grammar table is authored in.
///
/// Pinned explicitly (NOT `as u16` on the enum) so a future reorder of the frozen enum is caught by
/// the `relation_type_id_is_discriminant_order` test rather than silently re-keying the order. The
/// values MUST equal the variant declaration positions.
#[must_use]
pub fn relation_type_id(relation: RelationType) -> u16 {
    match relation {
        RelationType::None => 0,
        RelationType::MonotoneIncreasing => 1,
        RelationType::MonotoneDecreasing => 2,
        RelationType::Threshold => 3,
        RelationType::Conservation => 4,
        RelationType::Periodic => 5,
    }
}

/// The maximum operand fan-out a [`CandidateKey`] holds — the relation-grammar `arity_cap` ceiling
/// (NF-3). A candidate binds at most this many channel operands; the working tuple is a fixed-length
/// array so combinatorial blow-up in the operand count is uncompilable. Equal to the provisional
/// `arity_cap` (4) in the constants table; [`arity_cap_matches_constants`] pins the agreement.
pub const MAX_OPERANDS: usize = 4;

/// A science search **candidate key** — a relation-type plus its bounded tuple of channel content
/// keys, in the canonical comparison form. The [`Ord`] impl IS the AC-P2-11 / AC-P2-08 total order.
///
/// The channel keys are stored in CANONICAL operand order: for a SYMMETRIC relation-type they are
/// SORTED (so operand relabeling is invariant); for an ORDERED relation-type they are PRESERVED in
/// the caller's operand order (position matters). [`CandidateKey::new`] applies the per-relation-type
/// convention at construction, so the comparison itself is a plain lexicographic tuple compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CandidateKey {
    /// The bound channel keys in CANONICAL operand order (sorted iff the relation-type is symmetric).
    operands: [ChannelKey; MAX_OPERANDS],
    /// The number of bound operands (`<= MAX_OPERANDS`); only `operands[..arity]` are significant.
    arity: u8,
    /// The relation-type-id (FINAL tuple component) — the frozen discriminant order.
    relation_id: u16,
}

impl CandidateKey {
    /// Build a canonical candidate key from a relation-type and the caller's operand channel keys
    /// (in the caller's operand order). The per-relation-type ordered/symmetric convention (from the
    /// grammar) is applied HERE: symmetric relation-types have their operand keys SORTED so a
    /// relabeling of channels yields the SAME canonical key; ordered relation-types keep the caller's
    /// operand order. Excess operands beyond [`MAX_OPERANDS`] are dropped (NF-3 bound; the arity is
    /// clamped) — total, no panic.
    #[must_use]
    pub fn new(relation: RelationType, operands: &[ChannelKey]) -> Self {
        let arity = operands.len().min(MAX_OPERANDS);
        let mut buf = [ChannelKey {
            sense: 0,
            phenomenon: 0,
        }; MAX_OPERANDS];
        for (slot, k) in buf.iter_mut().zip(operands.iter().take(arity)) {
            *slot = *k;
        }
        // Symmetric relation-types: SORT the significant operand keys so operand relabeling is
        // invariant. Ordered relation-types: PRESERVE the caller's operand order (position matters).
        if crate::grammar::is_symmetric(relation) {
            buf[..arity].sort_unstable();
        }
        Self {
            // `arity <= MAX_OPERANDS` (4) by the clamp above, so this always fits in u8; the
            // `unwrap_or` is a total fallback (never taken) keeping the fn panic-free (NF-7).
            operands: buf,
            arity: u8::try_from(arity).unwrap_or(0),
            relation_id: relation_type_id(relation),
        }
    }

    /// Build a candidate key directly from [`ContentKey`]s (the node-identity tuple), using each
    /// content key's `(sense, phenomenon)` as a channel operand and the relation-type from the FIRST
    /// content key. Convenience for callers holding the arena's `ContentKey` node identities. (All
    /// operands share the candidate's relation-type — the relation-type is a property of the
    /// candidate, not of an individual operand channel.)
    #[must_use]
    pub fn from_content_keys(relation: RelationType, content: &[ContentKey]) -> Self {
        let mut buf = [ChannelKey {
            sense: 0,
            phenomenon: 0,
        }; MAX_OPERANDS];
        let arity = content.len().min(MAX_OPERANDS);
        for (slot, c) in buf.iter_mut().zip(content.iter().take(arity)) {
            *slot = channel_key(*c);
        }
        Self::new(relation, &buf[..arity])
    }

    /// The canonical operand channel keys (significant prefix only). The returned slice is in
    /// canonical order (sorted iff the relation-type is symmetric).
    #[must_use]
    pub fn operands(&self) -> &[ChannelKey] {
        &self.operands[..self.arity as usize]
    }

    /// The relation-type-id (final tuple component).
    #[must_use]
    pub fn relation_id(&self) -> u16 {
        self.relation_id
    }

    /// The bound operand count.
    #[must_use]
    pub fn arity(&self) -> u8 {
        self.arity
    }
}

impl PartialOrd for CandidateKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CandidateKey {
    /// The canonical total order (AC-P2-11 / AC-P2-08): lexicographic over the significant operand
    /// channel keys FIRST, then by arity (a shorter operand prefix orders before a longer one that
    /// shares it), then by relation-type-id LAST. Operands are already in canonical (sorted-iff-
    /// symmetric) order, so this is a plain field-order tuple compare — a pure fn of ids only.
    fn cmp(&self, other: &Self) -> Ordering {
        let n = (self.arity as usize).min(other.arity as usize);
        // Lexicographic over the shared operand prefix.
        for i in 0..n {
            match self.operands[i].cmp(&other.operands[i]) {
                Ordering::Equal => {}
                non_eq => return non_eq,
            }
        }
        // A shorter operand tuple orders before a longer one that shares its prefix.
        match self.arity.cmp(&other.arity) {
            Ordering::Equal => {}
            non_eq => return non_eq,
        }
        // Finally the relation-type-id (the frozen discriminant order) — the LAST tuple component.
        self.relation_id.cmp(&other.relation_id)
    }
}

/// The canonical candidate order (AC-P2-11 / AC-P2-08) as a free function over [`CandidateKey`] —
/// equivalent to `a.cmp(b)`, provided for call sites that prefer an explicit comparator.
#[must_use]
pub fn candidate_order(a: &CandidateKey, b: &CandidateKey) -> Ordering {
    a.cmp(b)
}

/// Sort a slice of candidate keys into the canonical total order IN PLACE. Uses an UNSTABLE sort
/// safely: the order is a TOTAL order (equal keys are genuinely indistinguishable content-wise), so
/// no insertion-order tie-break leaks in (NF-1). The SEARCH wave calls this to order its working set.
pub fn sort_candidates(candidates: &mut [CandidateKey]) {
    candidates.sort_unstable_by(candidate_order);
}

/// Whether [`MAX_OPERANDS`] agrees with the versioned `arity_cap` (NF-3 — the operand-tuple bound is
/// the grammar's arity cap). A total pure check the engine/oracle can assert at lock.
#[must_use]
pub fn arity_cap_matches_constants(table: &ConstantsTable) -> bool {
    table.caps.arity_cap as usize == MAX_OPERANDS
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn ck(s: u16, p: u16) -> ChannelKey {
        ChannelKey {
            sense: s,
            phenomenon: p,
        }
    }

    fn content(s: u16, p: u16, r: RelationType) -> ContentKey {
        ContentKey {
            sense: SenseId(s),
            phenomenon: PhenomenonId(p),
            relation: r,
        }
    }

    #[test]
    fn relation_type_id_is_discriminant_order() {
        // The relation-type-id MUST equal the frozen variant declaration order (the canonical
        // relation-type-id basis). If `ages-world` ever reorders the enum, this test catches it.
        assert_eq!(relation_type_id(RelationType::None), 0);
        assert_eq!(relation_type_id(RelationType::MonotoneIncreasing), 1);
        assert_eq!(relation_type_id(RelationType::MonotoneDecreasing), 2);
        assert_eq!(relation_type_id(RelationType::Threshold), 3);
        assert_eq!(relation_type_id(RelationType::Conservation), 4);
        assert_eq!(relation_type_id(RelationType::Periodic), 5);
        // Strictly increasing across the declaration order.
        let ids = [
            relation_type_id(RelationType::None),
            relation_type_id(RelationType::MonotoneIncreasing),
            relation_type_id(RelationType::MonotoneDecreasing),
            relation_type_id(RelationType::Threshold),
            relation_type_id(RelationType::Conservation),
            relation_type_id(RelationType::Periodic),
        ];
        for w in ids.windows(2) {
            assert!(w[0] < w[1], "relation-type-ids must be strictly increasing");
        }
    }

    #[test]
    fn channel_key_is_sense_major_phenomenon_minor() {
        // sense is the major component, phenomenon the minor (frozen field order).
        assert!(ck(1, 9) < ck(2, 0));
        assert!(ck(1, 0) < ck(1, 1));
        assert_eq!(
            channel_key(content(3, 7, RelationType::Threshold)),
            ck(3, 7)
        );
    }

    #[test]
    fn arity_cap_matches_the_provisional_constants() {
        // MAX_OPERANDS pins to the versioned arity_cap (NF-3).
        let table = ConstantsTable::provisional();
        assert!(arity_cap_matches_constants(&table));
        assert_eq!(MAX_OPERANDS, table.caps.arity_cap as usize);
    }

    #[test]
    fn symmetric_relation_type_is_relabeling_invariant() {
        // Conservation is SYMMETRIC: swapping the two operand channels yields the SAME canonical key.
        let a = CandidateKey::new(RelationType::Conservation, &[ck(5, 1), ck(2, 9)]);
        let b = CandidateKey::new(RelationType::Conservation, &[ck(2, 9), ck(5, 1)]);
        assert_eq!(a, b, "symmetric relation-type must be relabeling-invariant");
        assert_eq!(candidate_order(&a, &b), Ordering::Equal);
        // The stored operands are sorted (canonical): smaller channel key first.
        assert_eq!(a.operands(), &[ck(2, 9), ck(5, 1)]);
    }

    #[test]
    fn partial_ord_and_comparison_operators_agree_with_cmp() {
        // The PartialOrd impl (used by `<` / `sort_by`) must agree with the canonical `cmp`.
        let a = CandidateKey::new(RelationType::None, &[ck(1, 0)]);
        let b = CandidateKey::new(RelationType::None, &[ck(1, 1)]);
        assert!(a < b);
        assert!(b > a);
        assert!(a <= a);
        assert!(a >= a);
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
        assert_eq!(b.partial_cmp(&a), Some(Ordering::Greater));
        assert_eq!(a.partial_cmp(&a), Some(Ordering::Equal));
    }

    #[test]
    fn ordered_relation_type_is_position_sensitive() {
        // Threshold is ORDERED: swapping operands yields a DIFFERENT candidate (position matters).
        let a = CandidateKey::new(RelationType::Threshold, &[ck(5, 1), ck(2, 9)]);
        let b = CandidateKey::new(RelationType::Threshold, &[ck(2, 9), ck(5, 1)]);
        assert_ne!(a, b, "ordered relation-type must be position-sensitive");
        // Operand order preserved (NOT sorted): a keeps (5,1) first.
        assert_eq!(a.operands(), &[ck(5, 1), ck(2, 9)]);
        assert_eq!(b.operands(), &[ck(2, 9), ck(5, 1)]);
        // b's first operand (2,9) is smaller → b orders before a.
        assert_eq!(candidate_order(&b, &a), Ordering::Less);
    }

    #[test]
    fn order_is_channel_keys_then_relation_type_id() {
        // Channel keys dominate; relation-type-id only breaks ties on equal operand tuples.
        let lo_chan = CandidateKey::new(RelationType::Periodic, &[ck(1, 0)]);
        let hi_chan = CandidateKey::new(RelationType::None, &[ck(1, 1)]);
        // (1,0) < (1,1) on the channel key, so lo_chan < hi_chan REGARDLESS of relation-type-id
        // (Periodic id 5 > None id 0) — channel keys dominate.
        assert_eq!(candidate_order(&lo_chan, &hi_chan), Ordering::Less);

        // Equal operand tuple → relation-type-id breaks the tie (None id 0 < Periodic id 5).
        let same_chan_none = CandidateKey::new(RelationType::None, &[ck(4, 4)]);
        let same_chan_periodic = CandidateKey::new(RelationType::Periodic, &[ck(4, 4)]);
        assert_eq!(
            candidate_order(&same_chan_none, &same_chan_periodic),
            Ordering::Less
        );
    }

    #[test]
    fn shorter_operand_prefix_orders_before_a_longer_sharing_it() {
        // Arity-1 (a,) orders before arity-2 (a, b) that shares the prefix.
        let short = CandidateKey::new(RelationType::Threshold, &[ck(2, 2)]);
        let long = CandidateKey::new(RelationType::Threshold, &[ck(2, 2), ck(9, 9)]);
        assert_eq!(candidate_order(&short, &long), Ordering::Less);
        assert_eq!(candidate_order(&long, &short), Ordering::Greater);
    }

    #[test]
    fn equal_candidates_compare_equal_stable() {
        // Stability: identical content-keys ⇒ Equal (no insertion/allocation order leaks in).
        let a = CandidateKey::new(RelationType::MonotoneIncreasing, &[ck(7, 3), ck(1, 2)]);
        let b = CandidateKey::new(RelationType::MonotoneIncreasing, &[ck(7, 3), ck(1, 2)]);
        assert_eq!(candidate_order(&a, &b), Ordering::Equal);
        assert_eq!(a, b);
    }

    #[test]
    fn order_is_a_total_order_antisymmetric_and_transitive() {
        // A hand-built set spanning channel keys, arities, ordered/symmetric, and relation-types.
        let set = vec![
            CandidateKey::new(RelationType::None, &[ck(0, 0)]),
            CandidateKey::new(RelationType::Periodic, &[ck(0, 0)]),
            CandidateKey::new(RelationType::MonotoneIncreasing, &[ck(0, 0), ck(0, 1)]),
            CandidateKey::new(RelationType::Threshold, &[ck(1, 0), ck(0, 5)]),
            CandidateKey::new(RelationType::Conservation, &[ck(5, 0), ck(1, 0)]),
            CandidateKey::new(RelationType::MonotoneDecreasing, &[ck(2, 2)]),
            CandidateKey::new(RelationType::Conservation, &[ck(1, 0), ck(5, 0)]), // == the symmetric one above
        ];
        for a in &set {
            for b in &set {
                let ab = candidate_order(a, b);
                let ba = candidate_order(b, a);
                // Antisymmetry: cmp(a,b) is the reverse of cmp(b,a).
                assert_eq!(ab, ba.reverse(), "antisymmetry violated");
                // Equality is consistent with PartialEq.
                assert_eq!(ab == Ordering::Equal, a == b);
            }
        }
        // Transitivity over all ordered triples.
        for a in &set {
            for b in &set {
                for c in &set {
                    if candidate_order(a, b) != Ordering::Greater
                        && candidate_order(b, c) != Ordering::Greater
                    {
                        assert_ne!(
                            candidate_order(a, c),
                            Ordering::Greater,
                            "transitivity violated"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn sort_candidates_is_deterministic_and_independent_of_input_order() {
        // The same set in two different input orders sorts to the SAME canonical sequence (NF-1 /
        // AC-P2-11): the order depends ONLY on content-key ids + relation-type-id, never insertion.
        let mut a = vec![
            CandidateKey::new(RelationType::Periodic, &[ck(9, 9)]),
            CandidateKey::new(RelationType::None, &[ck(0, 0)]),
            CandidateKey::new(RelationType::Threshold, &[ck(3, 1), ck(0, 0)]),
            CandidateKey::new(RelationType::Conservation, &[ck(4, 0), ck(2, 0)]),
        ];
        let mut b = vec![a[2], a[0], a[3], a[1]];
        sort_candidates(&mut a);
        sort_candidates(&mut b);
        assert_eq!(a, b);
        // And it is genuinely sorted (non-decreasing under the canonical order).
        for w in a.windows(2) {
            assert_ne!(candidate_order(&w[0], &w[1]), Ordering::Greater);
        }
    }

    #[test]
    fn from_content_keys_builds_the_same_key_as_new() {
        // The ContentKey convenience ctor matches the explicit-channel ctor (same channel ids +
        // relation-type), so callers holding arena ContentKeys get the identical canonical key.
        let cks = [
            content(5, 1, RelationType::Conservation),
            content(2, 9, RelationType::Conservation),
        ];
        let via_content = CandidateKey::from_content_keys(RelationType::Conservation, &cks);
        let via_new = CandidateKey::new(RelationType::Conservation, &[ck(5, 1), ck(2, 9)]);
        assert_eq!(via_content, via_new);
    }

    #[test]
    fn operands_beyond_the_cap_are_dropped_no_panic() {
        // Feeding more than MAX_OPERANDS operands clamps the arity (NF-3 bound) and never panics.
        let many = [ck(1, 1), ck(2, 2), ck(3, 3), ck(4, 4), ck(5, 5), ck(6, 6)];
        let k = CandidateKey::new(RelationType::Threshold, &many);
        assert_eq!(k.arity() as usize, MAX_OPERANDS);
        assert_eq!(k.operands().len(), MAX_OPERANDS);
        // Ordered relation-type: the FIRST MAX_OPERANDS operands are kept in order.
        assert_eq!(k.operands(), &[ck(1, 1), ck(2, 2), ck(3, 3), ck(4, 4)]);
        assert_eq!(k.relation_id(), relation_type_id(RelationType::Threshold));
    }

    #[test]
    fn degenerate_arity_one_orders_by_pair_then_relation_id() {
        // Arity-1 candidate: (sense, phenomenon) then relation-type-id, exactly as specified.
        let a = CandidateKey::new(RelationType::Periodic, &[ck(1, 5)]);
        let b = CandidateKey::new(RelationType::Periodic, &[ck(1, 6)]);
        assert_eq!(candidate_order(&a, &b), Ordering::Less); // phenomenon 5 < 6
        let c = CandidateKey::new(RelationType::None, &[ck(1, 5)]); // same pair, smaller relation id
        assert_eq!(candidate_order(&c, &a), Ordering::Less); // None id 0 < Periodic id 5
    }
}
