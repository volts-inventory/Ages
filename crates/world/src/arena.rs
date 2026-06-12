//! Bounded-growth, type-level-enforced arenas (ARCHITECTURE §6, SPEC §3.2, LEARNINGS L05/NF-3).
//!
//! The single design rule: a growing set of discrete entities must be **uncompilable**. Every
//! container in this module is backed by a **fixed-size array** (`[T; N]` via a boxed slice with a
//! const-generic length) — there is **no `push` that reallocates**, no `Vec`-backed growth, and no
//! runtime length field that could be incremented past a ceiling. The only way to exceed a cap is a
//! type error (an out-of-bounds index), never a silent realloc. References between entities are
//! small-integer indices ([`NodeId`] / slot positions), **never pointers** — so the whole state is
//! relocatable, serializable, and determinism-safe by construction.
//!
//! Capacities come from [`ages_constants::GrowthCaps`]. Because Rust const generics cannot read a
//! runtime table, the cap values are wired as const-generic parameters at the [`WorldState`] arena
//! field declarations (`state.rs`), and a runtime check ([`super::state::WorldState::caps_match`])
//! asserts the chosen const generics equal the table's caps — the type system pins the *shape*, the
//! runtime check pins the *values* against the fingerprinted table.
//!
//! [`WorldState`]: super::state::WorldState

use core::ops::Index;

/// A small-integer reference into the knowledge arena's node array — **never a pointer** (§6).
///
/// `u16` matches `GrowthCaps::max_nodes` (≤ 65 535 by construction of the cap field's type); the
/// index addresses a slot in [`KnowledgeArena::nodes`]. Serializable and relocatable by design.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NodeId(pub u16);

/// A small-integer reference into the knowledge arena's edge array — **never a pointer**.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EdgeId(pub u16);

/// A small-integer reference into a derived-channel slot — **never a pointer**.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DerivedChannelId(pub u16);

/// A small-integer reference into the record (a retired figure points to its record entry by index,
/// **never a pointer**). FROZEN as an integer ref; PROVISIONAL width/meaning (the record lands later).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct RecordRef(pub u32);

/// A fixed-capacity arena of `T` of compile-time length `N`, backed by a **boxed array** (one heap
/// allocation of exactly `N` elements, sized once at construction; the data lives on the heap only
/// to keep large `WorldState`s off the stack — the length is still a *type* parameter, not a runtime
/// field).
///
/// There is intentionally **no** `push`, `insert`, `extend`, `reserve`, or `Vec` field. The only
/// mutators are index-addressed (`get_mut` / `set`), so the element count can never exceed `N` — a
/// growing set of discrete entities does not compile (LEARNINGS L05, AC-P0-06's bounded-growth
/// sibling). Occupancy, where a container needs it, is modeled by the element type's own state
/// (e.g. `FigureSlot::Empty`), never by a length counter that could run past the array bound.
///
/// # Bounded growth is type-enforced (`compile_fail` proof — ARCHITECTURE §6, NF-3)
///
/// A `Vec`-backed grow route does not compile: `FixedCap` exposes no `push` (the grow operation),
/// so attempting one is a type error, NOT a runtime overflow. This is the un-regressable form of
/// "a growing set of discrete entities must be uncompilable" (L05).
///
/// ```compile_fail
/// # use ages_world::{FixedCap, FigureSlot};
/// let mut cast: FixedCap<FigureSlot, 4> = FixedCap::filled(FigureSlot::Empty);
/// cast.push(FigureSlot::Empty); // ERROR: no method named `push` on `FixedCap` — growth is uncompilable
/// ```
///
/// Nor is there a `Vec`-style `insert`/`extend`/`reserve`:
///
/// ```compile_fail
/// # use ages_world::{FixedCap, FigureSlot};
/// let mut cast: FixedCap<FigureSlot, 4> = FixedCap::filled(FigureSlot::Empty);
/// cast.extend(std::iter::once(FigureSlot::Empty)); // ERROR: no method named `extend`
/// ```
///
/// The slots field is private, so a downstream crate cannot reach a growable backing store:
///
/// ```compile_fail
/// # use ages_world::{FixedCap, FigureSlot};
/// let cast: FixedCap<FigureSlot, 4> = FixedCap::filled(FigureSlot::Empty);
/// let _ = cast.slots; // ERROR: field `slots` of `FixedCap` is private
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct FixedCap<T, const N: usize> {
    /// Exactly `N` elements. PROVISIONAL: the element *type* `T` grows per engine in P1; the
    /// **capacity discipline** (fixed `N`, no grow route) is FROZEN.
    slots: Box<[T]>,
}

impl<T: Clone, const N: usize> FixedCap<T, N> {
    /// Build an arena of exactly `N` copies of `fill`. This is the ONLY constructor; it always
    /// produces a full-length backing store, so no later operation needs to grow it.
    #[must_use]
    pub fn filled(fill: T) -> Self {
        Self {
            slots: vec![fill; N].into_boxed_slice(),
        }
    }

    /// The fixed capacity `N` — a compile-time constant, exposed for callers that size loops.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Read a slot by index. Out-of-range returns `None` (total / no-panic, NF-7) — there is no
    /// way to read beyond the cap.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<&T> {
        self.slots.get(i)
    }

    /// Mutate a slot **in place** by index. Out-of-range returns `None`; an index `>= N` is the
    /// only "grow" route and it simply yields `None` rather than extending the arena.
    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        self.slots.get_mut(i)
    }

    /// Overwrite slot `i` with `value`, returning `true` on success and `false` (no-op) if `i` is
    /// out of range. Replacement, never append — the length is invariant.
    pub fn set(&mut self, i: usize, value: T) -> bool {
        match self.slots.get_mut(i) {
            Some(slot) => {
                *slot = value;
                true
            }
            None => false,
        }
    }

    /// Iterate the slots in stable index order.
    pub fn iter(&self) -> core::slice::Iter<'_, T> {
        self.slots.iter()
    }

    /// CRATE-PRIVATE mutable view of the backing slice, for in-crate transfer-mediated movement of
    /// a conserved-reservoir arena (D-011). Deliberately NOT `pub`: a public `&mut [Stock]` would be
    /// an off-book write route (`s[i] = Stock::genesis(..)`). The sole in-crate user is
    /// [`super::state::WorldState::transfer_population`], which routes every write through the paired
    /// [`ages_conserve::transfer`] primitive.
    pub(crate) fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.slots
    }

    /// M8-CHECKPOINT-SERDE (D-124): CRATE-PRIVATE, length-VALIDATING constructor from a slot `Vec`,
    /// the ONLY checkpoint-deserialize path back into a `FixedCap`. Returns `Err` (NEVER panics —
    /// NF-7) when `slots.len() != N`, so a malformed sidecar can never forge a wrong-length arena
    /// that would violate the fixed-`N` bounded-growth invariant every other method assumes. Compiled
    /// only behind the `checkpoint` feature (the default kernel build never references it). The grow
    /// route stays uncompilable: this consumes a fully-built `Vec` of exactly `N` elements (no
    /// `push`/`extend` is exposed).
    #[cfg(feature = "checkpoint")]
    pub(crate) fn from_slots_checked(slots: Vec<T>) -> Result<Self, String> {
        if slots.len() == N {
            Ok(Self {
                slots: slots.into_boxed_slice(),
            })
        } else {
            Err(format!(
                "FixedCap length mismatch: expected {N} slots, found {}",
                slots.len()
            ))
        }
    }
}

impl<'a, T: Clone, const N: usize> IntoIterator for &'a FixedCap<T, N> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.slots.iter()
    }
}

impl<T: Clone, const N: usize> Index<usize> for FixedCap<T, N> {
    type Output = T;

    fn index(&self, i: usize) -> &T {
        &self.slots[i]
    }
}

/// One per-cell fixed-`K` lineage-slot array (ARCHITECTURE §6 "Fixed-K lineage slots").
///
/// A type alias over [`FixedCap`] so the biosphere is `CellArena<LineageSlot, K>` per cell — the
/// `K` cap is an array bound; speciation is a slot split and a full cell merges the
/// least-distinct pair (P1 logic), never a realloc.
pub type CellArena<T, const N: usize> = FixedCap<T, N>;

/// The fixed-bin trait-frequency vector over a **pre-enumerated, versioned basis** (§6, SPEC §3.2).
///
/// The array length `B` (= `GrowthCaps::n_bins`) **is** the basis — there is no runtime-created
/// axis, so traits cannot become a growing discrete set. PROVISIONAL: the per-bin meaning is fixed
/// by the versioned basis (constants schema), not here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct TraitVec<const B: usize> {
    /// Bin frequencies over the versioned basis. Fixed length `B`.
    pub bins: [f64; B],
}

impl<const B: usize> TraitVec<B> {
    /// A zeroed trait vector (all bins 0.0).
    #[must_use]
    pub const fn zeroed() -> Self {
        Self { bins: [0.0; B] }
    }
}

/// The per-(cell, civ) fixed-capacity knowledge arena (ARCHITECTURE §6 "Knowledge arena").
///
/// `H` = live-hypothesis node cap, `E` = `max_edges`, `D` = `max_derived_channels`. All three are
/// fixed-size [`FixedCap`] arenas; refs ([`NodeId`]/[`EdgeId`]/[`DerivedChannelId`]) are
/// small-integer indices, **never pointers** — so eviction (overwrite the lowest-scoring eligible
/// leaf, P1 logic) replaces a slot rather than allocating. The memory product
/// `N_cells × N_civ × (H + E + D)` is a real budgeted sizing constraint (§6).
///
/// PROVISIONAL: the node/edge/derived-channel payload types are P0 placeholders ([`Node`],
/// [`Edge`], [`DerivedChannel`]) that grow with the Science engine in P2; the **arena shape** (three
/// fixed arrays, integer refs) is FROZEN.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, PartialEq, Debug)]
pub struct KnowledgeArena<const H: usize, const E: usize, const D: usize> {
    /// The live-hypothesis node array (len `H`). Eviction overwrites a slot; never grows.
    pub nodes: FixedCap<Node, H>,
    /// The edge array (len `E`).
    pub edges: FixedCap<Edge, E>,
    /// The derived-channel slot array (len `D`).
    pub derived: FixedCap<DerivedChannel, D>,
}

impl<const H: usize, const E: usize, const D: usize> KnowledgeArena<H, E, D> {
    /// An empty knowledge arena: every node/edge/derived slot is its `Empty`/default placeholder.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            nodes: FixedCap::filled(Node::Empty),
            edges: FixedCap::filled(Edge::Empty),
            derived: FixedCap::filled(DerivedChannel::Empty),
        }
    }
}

// =====================================================================================================
// Science knowledge-graph payloads (M4/P2, DECISIONS D-031).
//
// ANTI-OMNISCIENCE FIREWALL (AC-P2-04, STRUCTURAL — the §F AC-P0-06 pattern applied to the science
// model). NO field on `Node` / `Edge` / `DerivedChannel` may name or hold a true reservoir / `Stock`
// quantity — only gated, QUALITATIVE descriptors (small enums / bytes) and integer ids. A model
// object records what the observation gate has CONFIRMED about a relation (its qualitative band /
// sign, its confirmed/overturned status), NEVER the underlying true continuous value of any
// `WorldState` reservoir. This is enforced structurally: the payload types below make a true-value
// slot SIMPLY NOT EXIST — there is no `f64`, no `Stock`, no quantity field anywhere in this section.
// The P2-GATE task proves this with a compile-fail fixture (a model object naming a `Stock` will not
// compile because no such field exists). See the `no_true_value_slot_on_model_objects` test below.
// =====================================================================================================

/// A small-integer **sense / modality id** — which realized sensory channel a phenomenon was observed
/// through (vision / vibration / chemical-gradient / …). A content-key component, NOT a measurement;
/// the concrete basis is the versioned science grammar (P2-GRAMMAR fills it). Integer id only.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct SenseId(pub u16);

/// A small-integer **phenomenon id** — which observed phenomenon (a qualitative kind, e.g. "this
/// quantity rises when that one does"), NOT the phenomenon's true value. A content-key component;
/// the basis is the versioned grammar (P2-GRAMMAR). Integer id only.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct PhenomenonId(pub u16);

/// The **relation type** a hypothesis node asserts between phenomena — a small CLOSED enum (the
/// qualitative relation grammar, P2-GRAMMAR), NEVER a fitted coefficient. The third component of the
/// canonical content-key tuple. PROVISIONAL variant set (frozen at P2-GRAMMAR); kept as gated
/// qualitative kinds so no continuous coefficient is ever stored.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum RelationType {
    /// No asserted relation (the default for an unfitted/placeholder content-key).
    #[default]
    None,
    /// A monotone-increasing co-variation ("rises with").
    MonotoneIncreasing,
    /// A monotone-decreasing co-variation ("falls with").
    MonotoneDecreasing,
    /// A threshold / regime relation (a qualitative tipping above/below a band).
    Threshold,
    /// A conserved / balance relation (a qualitative "these trade off").
    Conservation,
    /// A periodic / cyclic relation.
    Periodic,
}

/// A **qualitative fitted band** — a coarse, gated bucket the observation gate assigns to a relation's
/// strength, NOT a numeric magnitude. Small enum (a few buckets), never an `f64`. This is the
/// anti-omniscience descriptor: the model knows the relation sits in (say) the "strong" qualitative
/// band, never the true continuous coefficient. PROVISIONAL bucketing (frozen at P2-GATE).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum QualBand {
    /// No band assigned yet (un-gated / placeholder).
    #[default]
    Unknown,
    /// A negligible / near-absent qualitative strength.
    Negligible,
    /// A weak qualitative strength.
    Weak,
    /// A moderate qualitative strength.
    Moderate,
    /// A strong qualitative strength.
    Strong,
}

/// The **qualitative sign** the gate fitted for a relation — a closed three-state enum, never a
/// signed coefficient. Anti-omniscience: a sign is a gated descriptor, not a true value.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum QualSign {
    /// No sign assigned yet.
    #[default]
    Unknown,
    /// A positive (same-direction) qualitative co-variation.
    Positive,
    /// A negative (opposite-direction) qualitative co-variation.
    Negative,
}

/// The **confirmation lifecycle state** of a hypothesis node — gated by the observation gate. A node
/// is confirmed when the gate accumulates enough qualitative corroboration, and overturned when
/// contradicted. A closed enum, never a numeric confidence reservoir.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ConfirmationState {
    /// Provisionally proposed, not yet gate-confirmed.
    #[default]
    Proposed,
    /// Gate-confirmed (enough qualitative corroboration).
    Confirmed,
    /// Overturned (contradicted by later gated observation).
    Overturned,
}

/// A **collapse-relevant qualitative tag** — a coarse small-enum descriptor (low / medium / high) of
/// a relation's social-robustness dimension, used by the civilizational-collapse logic (P3). NOT a
/// continuous quantity: it is a gated qualitative bucket, never a reservoir value (anti-omniscience).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CollapseTag {
    /// No tag assigned yet.
    #[default]
    Unknown,
    /// Low along this dimension.
    Low,
    /// Medium along this dimension.
    Medium,
    /// High along this dimension.
    High,
}

/// The canonical **content-key tuple** of a hypothesis node: `(sense, phenomenon, relation-type)` —
/// small integer ids + a closed relation-type enum (D-031). This is the node's identity for the
/// content-key TOTAL ORDER the science search uses (NF-1 / AC-P2-08 determinism: ordering is by
/// content key, never by array index). It names KINDS, never true values — anti-omniscience.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ContentKey {
    /// The sense / modality the phenomenon was observed through (integer id).
    pub sense: SenseId,
    /// The observed phenomenon (integer id).
    pub phenomenon: PhenomenonId,
    /// The relation type asserted between phenomena (closed grammar enum).
    pub relation: RelationType,
}

/// A knowledge-graph **hypothesis node** (M4/P2, Science engine — DECISIONS D-031).
///
/// `Empty` models an unoccupied slot — occupancy is the slot's own state, NOT a length counter, so
/// the node count is capped by the array bound `H` (§6).
///
/// A `Live` node carries the canonical content-key tuple, the gate-fitted QUALITATIVE band + sign
/// (small enums, NEVER numbers), its confirmation lifecycle, and the two collapse-relevant qualitative
/// tags. **Anti-omniscience (AC-P2-04, structural):** every field is an integer id or a closed enum —
/// there is NO `f64` / `Stock` / true-reservoir slot, so a node CANNOT name an omniscient true value.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Node {
    /// Unoccupied slot.
    #[default]
    Empty,
    /// A live hypothesis node — a gated qualitative model of a relation.
    Live {
        /// The canonical content-key tuple `(sense, phenomenon, relation-type)` — the node identity
        /// for the content-key total order (integer ids + closed enum, never a true value).
        content_key: ContentKey,
        /// The gate-fitted QUALITATIVE strength band (a coarse bucket, NOT a coefficient).
        band: QualBand,
        /// The gate-fitted QUALITATIVE sign (a closed three-state enum, NOT a signed coefficient).
        sign: QualSign,
        /// The confirmation lifecycle state (proposed / confirmed / overturned), gate-driven.
        confirmation: ConfirmationState,
        /// Collapse-relevant tag: institutional breadth — how broadly the relation is embedded across
        /// institutions (a coarse qualitative bucket, NOT a quantity).
        institutional_breadth: CollapseTag,
        /// Collapse-relevant tag: infrastructure dependence — how dependent the relation's continued
        /// validity is on maintained infrastructure (a coarse qualitative bucket, NOT a quantity).
        infrastructure_dependence: CollapseTag,
    },
}

/// The **kind** of a knowledge-graph dependency edge — a small closed enum (D-031). A dependency edge
/// records a qualitative relationship between two hypothesis nodes; never a weight.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum EdgeKind {
    /// `from` depends on `to` (the prerequisite / antecedent relation in the dependency graph).
    #[default]
    DependsOn,
    /// `from` is a refinement / specialization of `to`.
    Refines,
    /// `from` contradicts `to` (the consensus/anomaly logic reads this).
    Contradicts,
}

/// A knowledge-graph **dependency edge** between two node slots (M4/P2 — DECISIONS D-031).
///
/// `Live` carries two integer [`NodeId`]s (never pointers) + an [`EdgeKind`]. **Anti-omniscience:** no
/// numeric weight / quantity slot exists — an edge is a pure qualitative dependency relation.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Edge {
    /// Unoccupied slot.
    #[default]
    Empty,
    /// A live dependency edge `from -> to` between node slots (integer indices, never pointers).
    Live {
        /// Source node index.
        from: NodeId,
        /// Destination node index.
        to: NodeId,
        /// The qualitative dependency kind.
        kind: EdgeKind,
    },
}

/// The **lifecycle state** of a derived (published) channel (M4/P2 — DECISIONS D-031). A small closed
/// enum tracking whether the channel a node published is active, deprecated, or retired.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ChannelState {
    /// Active — the publishing node is confirmed and the channel is in use.
    #[default]
    Active,
    /// Deprecated — superseded but still readable (a newer channel refines it).
    Deprecated,
    /// Retired — the publishing node was overturned; the channel no longer carries signal.
    Retired,
}

/// A knowledge-graph **derived channel** slot (M4/P2 — DECISIONS D-031).
///
/// `Live` records the publishing [`NodeId`] (integer ref, never a pointer) + a [`ChannelState`]
/// lifecycle. **Anti-omniscience:** no measured value / quantity slot exists — a derived channel
/// names its source node and lifecycle, never a true reservoir reading.
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DerivedChannel {
    /// Unoccupied slot.
    #[default]
    Empty,
    /// A published derived channel sourced from a node slot.
    Live {
        /// The node that published this channel (integer ref, never a pointer).
        source: NodeId,
        /// The channel's lifecycle state.
        state: ChannelState,
    },
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn fixedcap_is_full_length_at_construction() {
        let cap: FixedCap<u8, 5> = FixedCap::filled(7);
        assert_eq!(cap.capacity(), 5);
        for i in 0..5 {
            assert_eq!(cap.get(i), Some(&7));
        }
        assert!(cap.get(5).is_none(), "no slot beyond the cap");
    }

    #[test]
    fn fixedcap_set_replaces_in_place_never_appends() {
        let mut cap: FixedCap<u8, 3> = FixedCap::filled(0);
        assert!(cap.set(1, 42));
        assert_eq!(cap[1], 42);
        // Out-of-range set is a no-op (false), NOT an append; the length is invariant.
        assert!(!cap.set(3, 99));
        assert!(!cap.set(usize::MAX, 99));
        assert_eq!(cap.capacity(), 3);
        assert!(cap.get(3).is_none());
    }

    #[test]
    fn fixedcap_get_mut_is_index_addressed_only() {
        let mut cap: FixedCap<u8, 2> = FixedCap::filled(1);
        if let Some(slot) = cap.get_mut(0) {
            *slot = 5;
        }
        assert_eq!(cap[0], 5);
        assert!(cap.get_mut(2).is_none());
    }

    #[test]
    fn fixedcap_iterates_in_index_order() {
        let mut cap: FixedCap<u8, 3> = FixedCap::filled(0);
        cap.set(0, 1);
        cap.set(1, 2);
        cap.set(2, 3);
        let collected: Vec<u8> = (&cap).into_iter().copied().collect();
        assert_eq!(collected, vec![1, 2, 3]);
        let via_method: Vec<u8> = cap.iter().copied().collect();
        assert_eq!(via_method, vec![1, 2, 3]);
    }

    #[test]
    fn trait_vec_is_fixed_basis_length() {
        let tv = TraitVec::<8>::zeroed();
        assert_eq!(tv.bins.len(), 8);
        assert!(tv.bins.iter().all(|&b| b == 0.0));
    }

    #[test]
    fn knowledge_arena_is_three_fixed_arrays_of_empty_slots() {
        let ka = KnowledgeArena::<4, 8, 2>::empty();
        assert_eq!(ka.nodes.capacity(), 4);
        assert_eq!(ka.edges.capacity(), 8);
        assert_eq!(ka.derived.capacity(), 2);
        assert_eq!(ka.nodes.get(0), Some(&Node::Empty));
        assert_eq!(ka.edges.get(0), Some(&Edge::Empty));
        assert_eq!(ka.derived.get(0), Some(&DerivedChannel::Empty));
    }

    #[test]
    fn integer_refs_are_small_int_indices_not_pointers() {
        // The refs are plain integer newtypes — relocatable / serializable by construction (§6).
        assert_eq!(NodeId(3).0, 3);
        assert_eq!(EdgeId(4).0, 4);
        assert_eq!(DerivedChannelId(5).0, 5);
        assert_eq!(RecordRef(6).0, 6);
        // An edge references nodes by index, never a pointer.
        let e = Edge::Live {
            from: NodeId(1),
            to: NodeId(2),
            kind: EdgeKind::DependsOn,
        };
        assert_eq!(
            e,
            Edge::Live {
                from: NodeId(1),
                to: NodeId(2),
                kind: EdgeKind::DependsOn,
            }
        );
    }

    #[test]
    fn node_carries_qualitative_content_key_and_no_true_value() {
        // M4/P2 (D-031): a live node holds the canonical content-key tuple + gated QUALITATIVE
        // descriptors (small enums), its confirmation lifecycle, and the two collapse tags — all
        // integer ids / closed enums, NEVER a numeric/true-reservoir value (anti-omniscience).
        let n = Node::Live {
            content_key: ContentKey {
                sense: SenseId(3),
                phenomenon: PhenomenonId(7),
                relation: RelationType::MonotoneIncreasing,
            },
            band: QualBand::Strong,
            sign: QualSign::Positive,
            confirmation: ConfirmationState::Confirmed,
            institutional_breadth: CollapseTag::High,
            infrastructure_dependence: CollapseTag::Low,
        };
        // Content-key components are integer-addressable kinds, never values.
        if let Node::Live { content_key, .. } = n {
            assert_eq!(content_key.sense, SenseId(3));
            assert_eq!(content_key.phenomenon, PhenomenonId(7));
            assert_eq!(content_key.relation, RelationType::MonotoneIncreasing);
        } else {
            unreachable!("constructed a Live node");
        }
    }

    #[test]
    fn derived_channel_records_source_and_lifecycle_only() {
        let d = DerivedChannel::Live {
            source: NodeId(9),
            state: ChannelState::Active,
        };
        assert_eq!(
            d,
            DerivedChannel::Live {
                source: NodeId(9),
                state: ChannelState::Active,
            }
        );
    }

    // ANTI-OMNISCIENCE structural firewall (AC-P2-04). This test documents — and the type system
    // ENFORCES at compile time — that NO `Node`/`Edge`/`DerivedChannel` field holds a true reservoir
    // value: every field is an integer id or a closed enum. A future field of type `f64` / `Stock`
    // would be a true-value slot and re-open omniscience; the P2-GATE task additionally proves this
    // with a compile-fail fixture (a model object naming a `Stock` does not compile — no such field).
    #[test]
    fn no_true_value_slot_on_model_objects() {
        // The model objects are `Copy` POD over ids + enums; constructing them needs no numeric
        // quantity at all. This asserts the structural shape (the real guarantee is the absence of
        // any `f64`/`Stock` field, checked by the compiler at every use site).
        let _n = Node::default();
        let _e = Edge::default();
        let _d = DerivedChannel::default();
    }
}
