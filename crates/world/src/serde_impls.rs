//! M8-CHECKPOINT-SERDE (D-124) — manual, length-VALIDATING `serde` impls for the bounded-array
//! primitives whose derive would lose the fixed-length invariant on deserialize.
//!
//! This whole module is compiled ONLY behind the `checkpoint` feature (`#![cfg(feature =
//! "checkpoint")]`), so the default kernel build carries NO serde and stays BYTE-IDENTICAL (D-124).
//!
//! # Why these types need a hand-written impl (not a derive)
//!
//! [`FixedCap<T, N>`](crate::FixedCap) is the bounded-growth primitive (ARCHITECTURE §6): a
//! `Box<[T]>` of EXACTLY `N` elements with a PRIVATE `slots` field and NO grow route. A naive serde
//! derive over the `Box<[T]>` would round-trip the bytes BUT would happily reconstruct a `FixedCap`
//! of the WRONG length from a malformed sidecar (e.g. a truncated array) — silently violating the
//! "always exactly `N`" type invariant every other method relies on. The manual `Deserialize` here
//! serializes the slots as a plain sequence and VALIDATES `len == N` on the way back in, returning a
//! serde error (NEVER a panic — NF-7 / `#![deny(clippy::panic)]`) when the length is wrong. The
//! [`TraitVec<B>`](crate::TraitVec) fixed `[f64; B]` basis vector gets the same length-validated
//! treatment for symmetry and future-proofing (serde 1.0.228 derives const-generic arrays natively,
//! but a hand impl keeps the malformed-input error path explicit and uniform with `FixedCap`).
//!
//! `CellArena<T, N>` is a type ALIAS for `FixedCap<T, N>`, so it is covered by the `FixedCap` impl.
//! `KnowledgeArena` is three `FixedCap` fields, so its derived impl composes these validating impls.
//!
//! # Totality (NF-7)
//!
//! Every `deserialize` path returns `Err(..)` on malformed input — there is no `unwrap`/`expect`/
//! `panic`/index-out-of-bounds. Serialize is infallible over the in-memory value.

use crate::{FixedCap, TraitVec};
use serde::de::{Error as DeError, SeqAccess, Visitor};
use serde::ser::SerializeTuple;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::marker::PhantomData;

// ---------------------------------------------------------------------------------------------------
// FixedCap<T, N> — serialize the exactly-`N` slots as a sequence; validate the length on deserialize.
// ---------------------------------------------------------------------------------------------------

impl<T, const N: usize> Serialize for FixedCap<T, N>
where
    T: Serialize + Clone,
{
    /// Serialize the `N` slots in stable index order as a fixed-length tuple/sequence. Length is the
    /// type-level constant `N`, so no separate length field is encoded.
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(N)?;
        for slot in self {
            tup.serialize_element(slot)?;
        }
        tup.end()
    }
}

/// Visitor that collects exactly `N` elements of `T` into a `Vec`, erroring on any other count.
struct FixedCapVisitor<T, const N: usize> {
    marker: PhantomData<fn() -> T>,
}

impl<'de, T, const N: usize> Visitor<'de> for FixedCapVisitor<T, N>
where
    T: Deserialize<'de>,
{
    type Value = Vec<T>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(formatter, "a sequence of exactly {N} FixedCap slots")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut out: Vec<T> = Vec::with_capacity(N);
        // Pull EXACTLY N elements; a short sequence yields `None` early → length error below.
        while let Some(elem) = seq.next_element::<T>()? {
            // Guard against an over-long sequence: stop once we would exceed N and report the error
            // rather than allocating unboundedly.
            if out.len() == N {
                return Err(DeError::invalid_length(out.len().saturating_add(1), &self));
            }
            out.push(elem);
        }
        if out.len() != N {
            return Err(DeError::invalid_length(out.len(), &self));
        }
        Ok(out)
    }
}

impl<'de, T, const N: usize> Deserialize<'de> for FixedCap<T, N>
where
    T: Deserialize<'de> + Clone,
{
    /// Deserialize exactly `N` slots, validating the length (NF-7: an out-of-length sidecar yields a
    /// serde error, never a panic). Reconstructs the boxed-slice backing store via the crate-internal
    /// [`FixedCap::from_slots_checked`] constructor so the fixed-length invariant holds.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let visitor = FixedCapVisitor::<T, N> {
            marker: PhantomData,
        };
        let slots = deserializer.deserialize_tuple(N, visitor)?;
        FixedCap::from_slots_checked(slots).map_err(DeError::custom)
    }
}

// ---------------------------------------------------------------------------------------------------
// TraitVec<B> — the fixed `[f64; B]` versioned-basis vector; length-validated on deserialize.
// ---------------------------------------------------------------------------------------------------

impl<const B: usize> Serialize for TraitVec<B> {
    /// Serialize the `B` bins in order as a fixed-length tuple.
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut tup = serializer.serialize_tuple(B)?;
        for bin in &self.bins {
            tup.serialize_element(bin)?;
        }
        tup.end()
    }
}

/// Visitor collecting exactly `B` `f64` bins.
struct TraitVecVisitor<const B: usize>;

impl<'de, const B: usize> Visitor<'de> for TraitVecVisitor<B> {
    type Value = [f64; B];

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(formatter, "a sequence of exactly {B} trait bins")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut bins = [0.0_f64; B];
        let mut filled = 0_usize;
        while let Some(bin) = seq.next_element::<f64>()? {
            if filled == B {
                return Err(DeError::invalid_length(filled.saturating_add(1), &self));
            }
            bins[filled] = bin;
            filled = filled.saturating_add(1);
        }
        if filled != B {
            return Err(DeError::invalid_length(filled, &self));
        }
        Ok(bins)
    }
}

impl<'de, const B: usize> Deserialize<'de> for TraitVec<B> {
    /// Deserialize exactly `B` bins, validating the length (NF-7: a wrong-length sidecar errors,
    /// never panics).
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let bins = deserializer.deserialize_tuple(B, TraitVecVisitor::<B>)?;
        Ok(Self { bins })
    }
}

#[cfg(test)]
// Test-only: `expect`/`unwrap` are the standard round-trip-test idiom (a serde failure SHOULD abort
// the test with its message). The crate's `#![deny(clippy::expect_used, clippy::unwrap_used)]` kernel
// posture targets production code; this matches the repo test convention (cf. edge/src/writer.rs).
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use crate::{FigureSlot, FixedCap, TraitVec, N_BINS};

    #[test]
    fn fixedcap_round_trips_preserving_filled_slots() {
        let mut cap: FixedCap<u8, 5> = FixedCap::filled(0);
        cap.set(0, 10);
        cap.set(2, 20);
        cap.set(4, 40);
        let json = serde_json::to_string(&cap).expect("serialize FixedCap");
        let back: FixedCap<u8, 5> = serde_json::from_str(&json).expect("deserialize FixedCap");
        assert_eq!(cap, back, "FixedCap round-trips to an equal value");
        assert_eq!(back.capacity(), 5, "length invariant preserved");
        // Filled-slot semantics: every set slot survives the round-trip.
        assert_eq!(back.get(0), Some(&10));
        assert_eq!(back.get(2), Some(&20));
        assert_eq!(back.get(4), Some(&40));
    }

    #[test]
    fn fixedcap_round_trips_a_non_copy_payload() {
        // The figures cast element is an enum; exercise the generic T path with FigureSlot.
        let cap: FixedCap<FigureSlot, 8> = FixedCap::filled(FigureSlot::Empty);
        let json = serde_json::to_string(&cap).expect("serialize");
        let back: FixedCap<FigureSlot, 8> = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(cap, back);
    }

    #[test]
    fn fixedcap_deserialize_rejects_too_short() {
        // A 3-element sequence cannot become a FixedCap<_, 5>: length validation must error, not panic.
        let json = "[1,2,3]";
        let res: Result<FixedCap<u8, 5>, _> = serde_json::from_str(json);
        assert!(res.is_err(), "too-short sidecar must error (NF-7 totality)");
    }

    #[test]
    fn fixedcap_deserialize_rejects_too_long() {
        let json = "[1,2,3,4,5,6,7]";
        let res: Result<FixedCap<u8, 5>, _> = serde_json::from_str(json);
        assert!(res.is_err(), "too-long sidecar must error (NF-7 totality)");
    }

    #[test]
    fn trait_vec_round_trips_preserving_basis() {
        let mut tv = TraitVec::<N_BINS>::zeroed();
        tv.bins[0] = 0.25;
        tv.bins[N_BINS - 1] = 0.75;
        let json = serde_json::to_string(&tv).expect("serialize TraitVec");
        let back: TraitVec<N_BINS> = serde_json::from_str(&json).expect("deserialize TraitVec");
        assert_eq!(tv, back, "TraitVec round-trips to an equal value");
        assert_eq!(back.bins.len(), N_BINS);
    }

    #[test]
    fn trait_vec_deserialize_rejects_wrong_length() {
        let json = "[0.0,1.0,2.0]"; // 3 bins, but N_BINS == 32
        let res: Result<TraitVec<N_BINS>, _> = serde_json::from_str(json);
        assert!(res.is_err(), "wrong-length basis must error, never panic");
    }
}
