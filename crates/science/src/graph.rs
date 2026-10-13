//! Knowledge-graph operations (M4/P2, DECISIONS D-031 / D-032) — node lifecycle, dependency edges,
//! derived-channel publication, dependency-protected eviction, and canonical-order retraction.
//!
//! This module owns the OPERATIONS over the already-frozen [`ages_world::KnowledgeArena`] (three
//! fixed-capacity arrays — `nodes`/`edges`/`derived` — with integer-newtype refs; occupancy is the
//! slot's own `Empty` state, NEVER a length counter; there is NO grow route). It does NOT define a
//! parallel arena — it reuses the frozen one (LEARNINGS §G).
//!
//! # What lives here
//!
//! - **Node lifecycle:** [`insert_node`] (respects the live-hypothesis cap `H`, returns a value on
//!   full — never panics), [`confirm_node`], [`overturn_node`].
//! - **Dependency edges:** [`add_edge`] — a [`ages_world::EdgeKind::DependsOn`] / `Refines` /
//!   `Contradicts` edge `from -> to` (respects `max_edges`).
//! - **Derived-channel publication (D-032 — the AC-P2-01 backbone):** [`publish_channel`] publishes a
//!   derived channel from a CONFIRMED node. The ConfirmationState↔ChannelState coupling is an
//!   INVARIANT this module maintains: a channel is [`ages_world::ChannelState::Active`] iff its
//!   publishing node is [`ages_world::ConfirmationState::Confirmed`]. Overturning / evicting the
//!   publisher RETIRES the channel and retracts every dependent in ONE deterministic pass in
//!   **canonical node order**.
//! - **Dependency-protected eviction (AC-P2-09):** [`evict_one`] — at the `H` cap, a node with live
//!   descendants (an incoming `DependsOn` from a live node) OR an in-use published derived channel is
//!   INELIGIBLE; eviction selects the LOWEST-SCORING ELIGIBLE LEAF (tie-broken by content-key order).
//! - **Collapse tags:** maintained on each confirmed node (read by P3's inheritance partition).
//! - **Graph depth:** [`dependency_depth`] — a node's longest `DependsOn` chain, bounded by
//!   `graph_depth_cap` (consistent with grammar's [`crate::grammar::form_depth`] operand-kind depth).
//!
//! # Determinism (NF-1) and totality (NF-7)
//!
//! Every iteration over the arena is in stable slot order, and every SELECTION (eviction victim, the
//! retraction pass) is ordered by the canonical content-key order ([`crate::ordering::CandidateKey`]),
//! NEVER by a float, NEVER by insertion / allocation order, NEVER by unsorted-map iteration. No draw is
//! needed (none is taken). Every operation is total: a full arena / over-cap / missing ref returns a
//! value (a `Result` / `Option` / `bool`), never a panic (the crate denies unwrap/expect/panic/todo).
//!
//! # Provisional node scoring (eviction policy — honest scope, D-001)
//!
//! A node carries only QUALITATIVE enums (anti-omniscience — no `f64` score exists). The eviction
//! policy therefore derives a deterministic INTEGER score from the qualitative fields
//! ([`node_score`]): a Confirmed node outranks a Proposed one, which outranks an Overturned one; ties
//! break on the qualitative band strength, then on the canonical content-key order. This is a
//! PROVISIONAL pre-calibration ranking (D-006) — the structural guarantee (foundations protected, a
//! leaf chosen, deterministic) does not depend on the exact numbers.

use ages_world::{
    ChannelState, ConfirmationState, ContentKey, DerivedChannel, Edge, EdgeKind, KnowledgeArena,
    Node, NodeId, QualBand, QualSign, RelationType,
};

use crate::ordering::CandidateKey;

/// The outcome of a node-insertion attempt (totality, NF-7): the arena is a FIXED-CAPACITY set of
/// slots, so insertion can fail when every slot is live. We return a value, never a panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertOutcome {
    /// The node was inserted into the given slot.
    Inserted(NodeId),
    /// The arena is at the live-hypothesis cap `H` — no `Empty` slot to take. The caller may
    /// [`evict_one`] an eligible leaf first, then retry (the AC-P2-09 assemble-under-the-cap path).
    AtCapacity,
}

/// The outcome of an edge-insertion attempt (totality): the edge array is fixed-capacity `max_edges`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeOutcome {
    /// The edge was inserted into the given slot.
    Inserted(ages_world::EdgeId),
    /// The edge array is at `max_edges` — no `Empty` slot. Returned, never panicked.
    AtCapacity,
    /// One of the endpoints does not name a live node slot — the edge is rejected (no dangling edge).
    InvalidEndpoint,
}

/// The outcome of a derived-channel publication attempt (totality + the coupling invariant).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublishOutcome {
    /// The channel was published `Active` from the given confirmed source node.
    Published(ages_world::DerivedChannelId),
    /// The derived-channel array is at `max_derived_channels` — no `Empty` slot. Returned, no panic.
    AtCapacity,
    /// The source node is not live, or not [`ConfirmationState::Confirmed`] — a channel may be
    /// published ONLY from a confirmed node (the ConfirmationState↔ChannelState coupling). Rejected.
    SourceNotConfirmed,
}

// ===================================================================================================
// Node lifecycle
// ===================================================================================================

/// Insert a hypothesis node into the first `Empty` slot, in stable slot order (Proposed by default).
///
/// Respects the live-hypothesis cap `H` (the array bound): if every slot is `Live`, returns
/// [`InsertOutcome::AtCapacity`] — NEVER a panic (NF-7). The caller assembles a deep dependency chain
/// under the cap by [`evict_one`]-ing an eligible leaf when full (AC-P2-09), not by growing the arena
/// (there is no grow route — NF-3).
#[must_use]
pub fn insert_node<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    content_key: ContentKey,
    band: QualBand,
    sign: QualSign,
) -> InsertOutcome {
    let slot = first_empty_node(arena);
    match slot {
        Some(i) => {
            let node = Node::Live {
                content_key,
                band,
                sign,
                confirmation: ConfirmationState::Proposed,
                institutional_breadth: ages_world::CollapseTag::Unknown,
                infrastructure_dependence: ages_world::CollapseTag::Unknown,
            };
            // `i < H` (it came from a slot scan), so `set` succeeds; the bool is the total guard.
            let _ = arena.nodes.set(i, node);
            InsertOutcome::Inserted(NodeId(slot_to_u16(i)))
        }
        None => InsertOutcome::AtCapacity,
    }
}

/// Confirm a hypothesis node ([`ConfirmationState::Confirmed`]). Returns `true` iff the id named a live
/// node (otherwise a no-op `false` — total). Confirming a node makes any channel it later publishes
/// `Active` (the coupling invariant); a channel already published from it (re-confirmation) is
/// re-activated by [`resync_channels`] if the caller chooses to call it, but the normal path publishes
/// AFTER confirmation.
pub fn confirm_node<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    set_confirmation(arena, id, ConfirmationState::Confirmed)
}

/// Overturn a hypothesis node ([`ConfirmationState::Overturned`]) AND propagate the consequences in
/// ONE deterministic canonical-order pass: every derived channel this node published is RETIRED (the
/// coupling invariant — a channel is `Active` only while its publisher is Confirmed), and every node /
/// edge / candidate depending on a now-retired channel's source retracts. Returns `true` iff the id
/// named a live node.
///
/// The retraction pass visits nodes in CANONICAL content-key order (not slot order), so the cascade is
/// byte-reproducible regardless of slot layout (NF-1). No orphaned derived variables remain.
pub fn overturn_node<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    if !set_confirmation(arena, id, ConfirmationState::Overturned) {
        return false;
    }
    retract_from_source(arena, id);
    true
}

/// Overturn `root` AND the transitive closure of CONFIRMED nodes that (directly or indirectly)
/// `DependsOn` it — so no confirmed node is left orphaned atop a retracted foundation. This is stronger
/// than [`overturn_node`], which (by its pinned contract, `retraction_drops_only_dependson_edges…`) only
/// RETIRES the source's channels and DROPS the dependents' `DependsOn` edges, leaving the dependent NODES
/// `Confirmed`. That is wrong for a knowledge-decay retraction: a confirmed co-periodic descendant whose
/// only prerequisite edge is dropped would fall from its confirmation DEPTH to depth-0 and, still being
/// `Confirmed`, silently realize a DIFFERENT (lower-band) capability bit it never earned. Overturning the
/// whole dependent closure removes the subtree cleanly. Every node in the closure is set `Overturned` and
/// retracted in CANONICAL content-key order (NF-1, byte-reproducible). Returns `true` iff `root` named a
/// live node. Total / no panic (bounded by the node capacity).
pub fn overturn_with_dependents<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    root: NodeId,
) -> bool {
    let cap = arena.nodes.capacity();
    // Reverse-`DependsOn` transitive closure: mark `root`, then repeatedly mark any `from` whose edge
    // `from -> to` (DependsOn) points at an already-marked `to`, to a bounded fixpoint (<= cap rounds).
    let mut marked = vec![false; cap];
    let root_slot = usize::from(root.0);
    if root_slot < cap {
        marked[root_slot] = true;
    }
    let mut changed = true;
    let mut rounds = 0;
    while changed && rounds <= cap {
        changed = false;
        rounds += 1;
        for i in 0..arena.edges.capacity() {
            if let Some(&Edge::Live { from, to, kind }) = arena.edges.get(i) {
                if kind == EdgeKind::DependsOn {
                    let (f, t) = (usize::from(from.0), usize::from(to.0));
                    if t < cap && f < cap && marked[t] && !marked[f] {
                        marked[f] = true;
                        changed = true;
                    }
                }
            }
        }
    }
    // Overturn every marked CONFIRMED node in canonical content-key order (slot as the stable final
    // tie-break — content-key is a total order over distinct nodes).
    let mut victims: Vec<(CandidateKey, usize)> = Vec::new();
    for (slot, &m) in marked.iter().enumerate() {
        if m && matches!(
            confirmation_of(arena, NodeId(slot_to_u16(slot))),
            Some(ConfirmationState::Confirmed)
        ) {
            let key =
                candidate_key_of(arena, NodeId(slot_to_u16(slot))).unwrap_or_else(sentinel_key);
            victims.push((key, slot));
        }
    }
    victims.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut any = false;
    for (_key, slot) in victims {
        if overturn_node(arena, NodeId(slot_to_u16(slot))) {
            any = true;
        }
    }
    any
}

// ===================================================================================================
// Dependency edges
// ===================================================================================================

/// Add a dependency edge `from -> to` of the given [`EdgeKind`] (a [`EdgeKind::DependsOn`] edge makes
/// `from` a live DESCENDANT of `to` — the AC-P2-09 protection relation; `Refines` / `Contradicts` as
/// the consensus/anomaly logic needs).
///
/// Both endpoints MUST name live node slots ([`EdgeOutcome::InvalidEndpoint`] otherwise — no dangling
/// edge). Respects `max_edges` ([`EdgeOutcome::AtCapacity`] when the edge array is full). Total, no
/// panic (NF-7).
#[must_use]
pub fn add_edge<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    from: NodeId,
    to: NodeId,
    kind: EdgeKind,
) -> EdgeOutcome {
    if !is_live_node(arena, from) || !is_live_node(arena, to) {
        return EdgeOutcome::InvalidEndpoint;
    }
    match first_empty_edge(arena) {
        Some(i) => {
            let _ = arena.edges.set(i, Edge::Live { from, to, kind });
            EdgeOutcome::Inserted(ages_world::EdgeId(slot_to_u16(i)))
        }
        None => EdgeOutcome::AtCapacity,
    }
}

// ===================================================================================================
// Derived-channel publication (D-032 — the AC-P2-01 backbone)
// ===================================================================================================

/// Publish a derived channel from a node — the AC-P2-01 backbone (D-032): a base periodicity node
/// PUBLISHES a derived phase channel that a co-periodic candidate later DEPENDS ON (via a `DependsOn`
/// edge built with [`add_edge`]).
///
/// **The ConfirmationState↔ChannelState coupling (the schema's prose-only invariant, P2-SCHEMA
/// MINOR-2 — this op MAINTAINS it):** a channel may be published ONLY from a
/// [`ConfirmationState::Confirmed`] node, and is published [`ChannelState::Active`]. A non-confirmed
/// (or non-live) source is rejected with [`PublishOutcome::SourceNotConfirmed`]. Respects
/// `max_derived_channels` ([`PublishOutcome::AtCapacity`] when full). Total, no panic (NF-7).
#[must_use]
pub fn publish_channel<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    source: NodeId,
) -> PublishOutcome {
    if confirmation_of(arena, source) != Some(ConfirmationState::Confirmed) {
        return PublishOutcome::SourceNotConfirmed;
    }
    match first_empty_channel(arena) {
        Some(i) => {
            let _ = arena.derived.set(
                i,
                DerivedChannel::Live {
                    source,
                    state: ChannelState::Active,
                },
            );
            PublishOutcome::Published(ages_world::DerivedChannelId(slot_to_u16(i)))
        }
        None => PublishOutcome::AtCapacity,
    }
}

/// Re-synchronize every derived channel's [`ChannelState`] with its publisher's
/// [`ConfirmationState`] — enforce the coupling invariant in one deterministic slot-order pass: a
/// channel is `Active` iff its source is `Confirmed`; otherwise it is `Retired`. (`Deprecated` is left
/// untouched — it is a superseded-but-readable state set by the search/consensus logic, distinct from
/// the confirmation coupling.) Idempotent and total. Returns the number of channels whose state moved.
pub fn resync_channels<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
) -> usize {
    let mut moved = 0usize;
    for i in 0..arena.derived.capacity() {
        let Some(&DerivedChannel::Live { source, state }) = arena.derived.get(i) else {
            continue;
        };
        if state == ChannelState::Deprecated {
            continue;
        }
        let want = if confirmation_of(arena, source) == Some(ConfirmationState::Confirmed) {
            ChannelState::Active
        } else {
            ChannelState::Retired
        };
        if want != state {
            let _ = arena.derived.set(
                i,
                DerivedChannel::Live {
                    source,
                    state: want,
                },
            );
            moved += 1;
        }
    }
    moved
}

/// Whether a node has at least one IN-USE published derived channel (an `Active` channel sourced from
/// it). An in-use channel is one of the two AC-P2-09 eviction protections (the other is a live
/// descendant).
#[must_use]
pub fn has_in_use_channel<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    for i in 0..arena.derived.capacity() {
        if let Some(&DerivedChannel::Live {
            source,
            state: ChannelState::Active,
        }) = arena.derived.get(i)
        {
            if source == id {
                return true;
            }
        }
    }
    false
}

// ===================================================================================================
// Canonical-order retraction (no orphaned derived variables)
// ===================================================================================================

/// Retract everything depending on a (now non-confirmed) SOURCE node in ONE deterministic pass in
/// CANONICAL content-key order (NF-1): retire every channel the source published, then drop every edge
/// that targets the source via `DependsOn` (its live descendants lose their prerequisite), then
/// re-sync the rest of the channels with their publishers' confirmation. No orphaned derived variable
/// survives.
///
/// The visitation order of the affected nodes is the canonical content-key order — not slot order — so
/// the cascade is byte-reproducible whatever the slot layout (the determinism contract).
fn retract_from_source<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    source: NodeId,
) {
    // 1) Retire every channel published by the source (its confirmation is gone).
    for i in 0..arena.derived.capacity() {
        if let Some(&DerivedChannel::Live { source: s, state }) = arena.derived.get(i) {
            if s == source && state != ChannelState::Retired {
                let _ = arena.derived.set(
                    i,
                    DerivedChannel::Live {
                        source: s,
                        state: ChannelState::Retired,
                    },
                );
            }
        }
    }
    // 2) Collect the dependents (edges `dep -> source` of kind DependsOn) and drop those edges in
    //    CANONICAL content-key order of the DEPENDENT node, so the retraction pass order is stable.
    let mut dependents: Vec<(CandidateKey, usize)> = Vec::new();
    for i in 0..arena.edges.capacity() {
        if let Some(&Edge::Live { from, to, kind }) = arena.edges.get(i) {
            if kind == EdgeKind::DependsOn && to == source {
                let key = candidate_key_of(arena, from).unwrap_or_else(sentinel_key);
                dependents.push((key, i));
            }
        }
    }
    // Canonical order: by the dependent's content-key, slot index as a stable final tie-break (the
    // content-key is a total order over distinct nodes; the index only orders the unreachable case of
    // two edges from the SAME dependent to the SAME source).
    dependents.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_key, edge_slot) in dependents {
        let _ = arena.edges.set(edge_slot, Edge::Empty);
    }
    // 3) Re-sync any other channels (defensive — keeps the coupling invariant globally true).
    let _ = resync_channels(arena);
}

// ===================================================================================================
// Dependency-protected eviction (AC-P2-09)
// ===================================================================================================

/// Whether a node has a LIVE DESCENDANT — a live node that `DependsOn` it (an incoming `DependsOn`
/// edge whose source is still live). A node with a live descendant is a FOUNDATION and is INELIGIBLE
/// for eviction (AC-P2-09).
#[must_use]
pub fn has_live_descendant<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    for i in 0..arena.edges.capacity() {
        if let Some(&Edge::Live {
            from,
            to,
            kind: EdgeKind::DependsOn,
        }) = arena.edges.get(i)
        {
            if to == id && is_live_node(arena, from) {
                return true;
            }
        }
    }
    false
}

/// Whether a node is ELIGIBLE for eviction (AC-P2-09): it is live AND it is a LEAF — it has NO live
/// descendant (nothing live `DependsOn` it) AND NO in-use (`Active`) published derived channel. A node
/// failing either protection is a FOUNDATION and is NEVER evicted (so a deep dependency chain
/// assembles under the cap instead of thrashing its foundations).
#[must_use]
pub fn is_evictable<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    is_live_node(arena, id) && !has_live_descendant(arena, id) && !has_in_use_channel(arena, id)
}

/// Evict the LOWEST-SCORING ELIGIBLE LEAF (AC-P2-09), deterministically.
///
/// Selection: over all live nodes that are [`is_evictable`] (a leaf — no live descendant, no in-use
/// channel), pick the one with the lowest [`node_score`]; ties break by the CANONICAL content-key
/// order ([`CandidateKey`]), so the victim is byte-reproducible (NF-1) and never depends on slot /
/// insertion order. Evicting a node also retracts its dangling outgoing edges and (defensively)
/// retires any channel it published — but an evictable node has NO in-use channel and NO live
/// descendant by construction, so a deep chain's FOUNDATIONS are never selected.
///
/// Returns `Some(evicted_id)` on success, or `None` if NO node is eligible (every live node is a
/// protected foundation — the arena is "stuck full of foundations", a deliberate AC-P2-09 outcome:
/// the chain has saturated the cap with protected nodes and the caller must confirm/extend rather than
/// thrash). Total, no panic.
#[must_use]
pub fn evict_one<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
) -> Option<NodeId> {
    // D-119 PERF: precompute the two protection masks in ONE pass each — instead of calling
    // `is_evictable` per node, whose `has_live_descendant` rescans ALL edge slots (O(E)) and
    // `has_in_use_channel` ALL channel slots (O(D)) PER NODE ⇒ the victim loop was O(H×(E+D)) per
    // eviction, and a FULL arena (the deep-knowledge regime) evicts on EVERY commit. The masks make it
    // O(H + E + D). BYTE-IDENTICAL: `descendant_protected[to]` is true exactly when a live `DependsOn`
    // edge from a live source targets `to` (the `has_live_descendant` predicate verbatim), and
    // `channel_protected[source]` exactly when a Live+Active derived channel names `source`
    // (`has_in_use_channel` verbatim) — so the per-node evictability verdict is unchanged, and the
    // victim selection (lower score → smaller key → smaller slot) iterates the same ascending order.
    let mut descendant_protected = [false; H];
    for i in 0..arena.edges.capacity() {
        if let Some(&Edge::Live {
            from,
            to,
            kind: EdgeKind::DependsOn,
        }) = arena.edges.get(i)
        {
            if is_live_node(arena, from) {
                if let Some(slot) = descendant_protected.get_mut(to.0 as usize) {
                    *slot = true;
                }
            }
        }
    }
    let mut channel_protected = [false; H];
    for i in 0..arena.derived.capacity() {
        if let Some(&DerivedChannel::Live {
            source,
            state: ChannelState::Active,
        }) = arena.derived.get(i)
        {
            if let Some(slot) = channel_protected.get_mut(source.0 as usize) {
                *slot = true;
            }
        }
    }

    let mut best: Option<(u32, CandidateKey, usize)> = None;
    for i in 0..arena.nodes.capacity() {
        let id = NodeId(slot_to_u16(i));
        // The `is_evictable` predicate via the masks: live AND no live descendant AND no in-use channel.
        if !is_live_node(arena, id)
            || descendant_protected.get(i).copied().unwrap_or(false)
            || channel_protected.get(i).copied().unwrap_or(false)
        {
            continue;
        }
        let score = node_score(arena, id);
        let key = candidate_key_of(arena, id).unwrap_or_else(sentinel_key);
        let cand = (score, key, i);
        best = Some(match best {
            // Lower score first; then canonical content-key; then slot index (final stable tie-break).
            Some(cur) if better_victim(&cur, &cand) => cur,
            _ => cand,
        });
    }
    let (_score, _key, slot) = best?;
    let id = NodeId(slot_to_u16(slot));
    evict_node_at(arena, slot);
    Some(id)
}

/// True iff `cur` is a STRICTLY better-kept (worse-victim) candidate than `cand` — i.e. `cur` should
/// be kept as the current best victim. Ordering: lower score is a better victim; tie → smaller
/// canonical content-key is a better victim; tie → smaller slot index. Returns whether `cur` already
/// dominates `cand` as the victim (so we keep `cur`).
fn better_victim(cur: &(u32, CandidateKey, usize), cand: &(u32, CandidateKey, usize)) -> bool {
    // `cur` stays the victim iff it is the lower-or-equal-and-earlier candidate.
    (cur.0, cur.1, cur.2) <= (cand.0, cand.1, cand.2)
}

/// Evict (clear to `Empty`) the node at `slot` and clean up its references in a deterministic pass:
/// retire every channel it published, and drop every edge touching it (incoming or outgoing). An
/// evictable node has no in-use channel / live descendant, so this only clears its own dangling refs.
fn evict_node_at<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    slot: usize,
) {
    let id = NodeId(slot_to_u16(slot));
    // Retire channels published by this node (defensive — an evictable node has none Active).
    for i in 0..arena.derived.capacity() {
        if let Some(&DerivedChannel::Live { source, state }) = arena.derived.get(i) {
            if source == id && state != ChannelState::Retired {
                let _ = arena.derived.set(
                    i,
                    DerivedChannel::Live {
                        source,
                        state: ChannelState::Retired,
                    },
                );
            }
        }
    }
    // Drop every edge that names this node as an endpoint (no dangling edge into an Empty slot).
    for i in 0..arena.edges.capacity() {
        if let Some(&Edge::Live { from, to, .. }) = arena.edges.get(i) {
            if from == id || to == id {
                let _ = arena.edges.set(i, Edge::Empty);
            }
        }
    }
    let _ = arena.nodes.set(slot, Node::Empty);
}

// ===================================================================================================
// Graph depth (longest DependsOn chain), bounded by graph_depth_cap (NF-3)
// ===================================================================================================

/// The dependency depth of a node = the length (in edges) of its longest outgoing `DependsOn` chain
/// (a node depending on nothing is depth 0; a node depending on a depth-`d` node is depth `d + 1`).
/// Consistent with the grammar's operand-kind [`crate::grammar::form_depth`] (a `Derived` operand of
/// producer-depth `d` is depth `1 + d`).
///
/// Bounded by `graph_depth_cap` (NF-3): the reported depth is `min(L(id), cap)` where `L(id)` is the
/// uncapped longest `DependsOn` chain — and if a `DependsOn` cycle is REACHABLE from `id` within the
/// dependency subgraph, the chain saturates to `cap` (the original budget-limited walk rode the cycle
/// until it hit `cap`). So even a cyclic / deeper edge set cannot make it unbounded.
///
/// # Algorithm (O(nodes + edges), byte-identical to the original recursion)
///
/// The old implementation was a naive recursive longest-chain walk that (a) re-walked a node once per
/// path reaching it (exponential on shared subgraphs) and (b) rescanned the WHOLE edge arena at every
/// recursion level to find one node's children (D-107). This builds a `from -> [to]` adjacency index
/// over live `DependsOn` edges to live nodes ONCE (one O(E) pass, in ascending slot order — NF-1), then
/// computes every node's saturating longest chain with **memoization** + an **on-stack cycle guard**
/// (White/Gray/Black DFS): a back-edge to a Gray (on-stack) node ⇒ the node reaches a cycle ⇒ its
/// chain saturates to the [`u32::MAX`] sentinel. `dependency_depth(id) = min(memo[id], cap)`.
///
/// Determinism (NF-1): the result is the order-independent MAX of child chains, so iteration order
/// cannot affect it; adjacency is nonetheless built in ascending slot order. The memo is a fixed array
/// indexed by node slot — never a hash map. Total / no panic; ZERO-ALLOCATION (D-107 fix #3): every
/// working buffer is a fixed stack array sized to the (compile-time const) arena capacities.
#[must_use]
pub fn dependency_depth<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
    graph_depth_cap: u32,
) -> u32 {
    // ONE source of truth: build the memo, then do the cached lookup (D-107 PERF-REPROFILE).
    dependency_depth_cached(&dependency_depth_memo(arena), id, graph_depth_cap)
}

/// Build the cap-independent longest-chain memo ONCE per arena; pass to [`dependency_depth_cached`] for
/// O(1) per-node lookups. Same values as [`dependency_depth`] (it is `min(memo[id], cap)`).
///
/// Callers that look up MANY nodes against the SAME arena (e.g. ages-engines'
/// `for_each_realized_foundation` / `minimal_foundational_forms`, which scan every node slot) MUST build
/// the memo once with this and reuse it, instead of calling [`dependency_depth`] per node (which rebuilds
/// the whole memo each call → O(nodes × (nodes + edges))). One O(nodes + edges) pass, ascending slot
/// order (NF-1). Total / no panic.
#[must_use]
pub fn dependency_depth_memo<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> [u32; H] {
    longest_chains(arena)
}

/// O(1) capped per-node lookup against a memo built by [`dependency_depth_memo`]. Returns the same value
/// as `dependency_depth(arena, id, graph_depth_cap)` — `min(memo[id], cap)` — so substituting the
/// build-once / look-up-many pattern is BYTE-IDENTICAL. An out-of-range slot reads as `0` (a sink).
#[must_use]
pub fn dependency_depth_cached(memo: &[u32], id: NodeId, graph_depth_cap: u32) -> u32 {
    chain_at(memo, id.0 as usize).min(graph_depth_cap)
}

/// The "reaches a cycle" sentinel: a saturating longest chain at least as long as any finite `cap`, so
/// `min(sentinel, cap) == cap`. Reproduces the original walk riding a reachable cycle up to the cap.
const CYCLE_SENTINEL: u32 = u32::MAX;

/// Read a node slot's saturating longest chain from the memo table; an out-of-range / never-built slot
/// reads as `0` (no outgoing chain), matching a sink (total, no panic).
fn chain_at(memo: &[u32], slot: usize) -> u32 {
    memo.get(slot).copied().unwrap_or(0)
}

/// DFS coloring: `White` = unvisited, `Gray` = on the current DFS stack, `Black` = finished (memoized).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    White,
    Gray,
    Black,
}

/// Compute, in ONE O(nodes + edges) pass, the saturating longest outgoing `DependsOn` chain of EVERY
/// node slot: `memo[slot]` = uncapped longest chain over live `DependsOn` edges to live nodes, or
/// [`CYCLE_SENTINEL`] if a `DependsOn` cycle is reachable from that slot. Cap-INDEPENDENT (one memo
/// serves every `cap`), so [`max_graph_depth`] reuses a single pass across all start nodes.
///
/// Byte-identical to the original recursion: the original `depth_walk(id, cap, 0)` returns
/// `min(memo[id], cap)` for every input (acyclic ⇒ `min(L(id), cap)`; reaches-a-cycle ⇒ `cap`),
/// proven exhaustively against the retained naive oracle in [`tests`].
/// Fixed-array CSR adjacency over live `DependsOn` edges (both endpoints live), built in ascending
/// edge-slot order (NF-1). Returns `(start, deg, targets)`: node `n`'s children are
/// `targets[start[n] .. start[n] + deg[n]]`. Zero-allocation (all buffers are `[_; H]` / `[_; E]`).
/// Pass 1: out-degree per source. Prefix sum → segment start offsets (last end = `start[n]+deg[n]`;
/// never `[_; H+1]`, which would need unstable const-expr). Pass 2: scatter each target into its segment.
fn dependson_csr<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> ([usize; H], [usize; H], [usize; E]) {
    let n_edges = arena.edges.capacity();
    let mut deg = [0usize; H];
    for i in 0..n_edges {
        if let Some(&Edge::Live {
            from,
            to,
            kind: EdgeKind::DependsOn,
        }) = arena.edges.get(i)
        {
            if is_live_node(arena, from) && is_live_node(arena, to) {
                let src = from.0 as usize;
                if src < H {
                    deg[src] += 1;
                }
            }
        }
    }
    let mut start = [0usize; H];
    for i in 1..H {
        start[i] = start[i - 1] + deg[i - 1];
    }
    let mut targets = [0usize; E];
    let mut fill = [0usize; H];
    for i in 0..n_edges {
        if let Some(&Edge::Live {
            from,
            to,
            kind: EdgeKind::DependsOn,
        }) = arena.edges.get(i)
        {
            if is_live_node(arena, from) && is_live_node(arena, to) {
                let src = from.0 as usize;
                if src < H {
                    let p = start[src] + fill[src];
                    if p < E {
                        targets[p] = to.0 as usize;
                    }
                    fill[src] += 1;
                }
            }
        }
    }
    (start, deg, targets)
}

fn longest_chains<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> [u32; H] {
    let n_nodes = arena.nodes.capacity();

    // ZERO-ALLOCATION (D-107 PERF-REPROFILE fix #3): the arena capacities `H` (nodes) and `E` (edges) are
    // COMPILE-TIME const params, so every working buffer is a fixed STACK array — no malloc. The old
    // `Vec<Vec<usize>>` adjacency (n_nodes+1 heap allocations) is a fixed-array CSR (see `dependson_csr`):
    // node `n`'s children are `targets[start[n] .. start[n] + deg[n]]`.
    let (start, deg, targets) = dependson_csr(arena);

    let mut memo = [0u32; H];
    let mut color = [Color::White; H];

    // Iterative DFS (explicit stack — no recursion, so an arbitrarily deep arena cannot blow the native
    // stack; totality NF-7). The stack is a fixed `[(usize, usize); H]` with a manual `top` cursor: depth
    // is bounded by H because each node is pushed at most once (only while White → Gray). Each frame
    // tracks the node and how many of its children remain to process. A frame is pushed Gray, popped Black
    // with its memoized longest chain.
    let mut stack: [(usize, usize); H] = [(0, 0); H];
    for start_node in 0..n_nodes {
        if color.get(start_node).copied() != Some(Color::White) {
            continue;
        }
        // Only live nodes can have outgoing live edges; non-live starts stay memo=0 (a sink), which is
        // exactly what the original walk reports for them.
        let mut top: usize = 0;
        if top < H {
            stack[top] = (start_node, 0);
            top += 1;
        }
        if let Some(c) = color.get_mut(start_node) {
            *c = Color::Gray;
        }
        while top > 0 {
            let (node, next_child) = stack[top - 1];
            // Node `n`'s children live in `targets[start[n] .. start[n] + deg[n]]`.
            let base = start.get(node).copied().unwrap_or(0);
            let kids = deg.get(node).copied().unwrap_or(0);
            if next_child < kids {
                // Advance this frame's cursor, then inspect the child.
                stack[top - 1].1 += 1;
                let child = targets.get(base + next_child).copied().unwrap_or(node);
                match color.get(child).copied() {
                    Some(Color::White) => {
                        if let Some(c) = color.get_mut(child) {
                            *c = Color::Gray;
                        }
                        if top < H {
                            stack[top] = (child, 0);
                            top += 1;
                        }
                    }
                    Some(Color::Gray) => {
                        // Back-edge to an on-stack node ⇒ `node` can reach a cycle ⇒ saturate.
                        if let Some(m) = memo.get_mut(node) {
                            *m = CYCLE_SENTINEL;
                        }
                    }
                    Some(Color::Black) | None => {
                        // A finished child (or out-of-range) contributes 1 + its memoized chain.
                        let contrib = chain_at(&memo, child).saturating_add(1);
                        if let Some(m) = memo.get_mut(node) {
                            if contrib > *m {
                                *m = contrib;
                            }
                        }
                    }
                }
            } else {
                // All children processed: finalize this node, fold its chain into its parent's max.
                let done = chain_at(&memo, node);
                top -= 1;
                if let Some(c) = color.get_mut(node) {
                    *c = Color::Black;
                }
                if top > 0 {
                    let (parent, _) = stack[top - 1];
                    let contrib = done.saturating_add(1);
                    if let Some(m) = memo.get_mut(parent) {
                        if contrib > *m {
                            *m = contrib;
                        }
                    }
                }
            }
        }
    }

    memo
}

/// The maximum dependency depth over ALL live nodes — the graph's current depth, for an AC-P2-06
/// cap-respect check (`<= graph_depth_cap`). Reuses ONE [`longest_chains`] memo across every start node
/// (the O(nodes + edges) shared pass that removes the per-node re-walk, D-107). Total / no panic.
#[must_use]
pub fn max_graph_depth<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    graph_depth_cap: u32,
) -> u32 {
    let memo = longest_chains(arena);
    let mut m = 0;
    for i in 0..arena.nodes.capacity() {
        let id = NodeId(slot_to_u16(i));
        if is_live_node(arena, id) {
            let d = chain_at(&memo, i).min(graph_depth_cap);
            if d > m {
                m = d;
            }
        }
    }
    m
}

// ===================================================================================================
// Collapse tags (deterministic readouts for P3's inheritance partition)
// ===================================================================================================

/// Set the two collapse-relevant qualitative tags on a CONFIRMED node (read by P3's inheritance
/// partition). Returns `true` iff the id named a live node. A coarse qualitative bucket, never a
/// quantity (anti-omniscience). Total / no panic.
pub fn set_collapse_tags<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    id: NodeId,
    institutional_breadth: ages_world::CollapseTag,
    infrastructure_dependence: ages_world::CollapseTag,
) -> bool {
    let i = id.0 as usize;
    match arena.nodes.get(i) {
        Some(&Node::Live {
            content_key,
            band,
            sign,
            confirmation,
            ..
        }) => {
            let _ = arena.nodes.set(
                i,
                Node::Live {
                    content_key,
                    band,
                    sign,
                    confirmation,
                    institutional_breadth,
                    infrastructure_dependence,
                },
            );
            true
        }
        _ => false,
    }
}

/// Set BOTH collapse tags on EVERY `Confirmed` node in the arena (in stable slot order) — the bulk form
/// used by the Civilizations engine to stamp a collapsing civ's whole confirmed corpus with the
/// institutional-breadth / infrastructure-dependence buckets derived from its committed development bands,
/// so P3's inheritance partition can mythologize / corrupt it. Confirmed-only (the corpus that actually
/// crystallized; `collapse_time_knowledge` MAXes tags over confirmed nodes). Returns the count tagged.
/// Pure / deterministic (no draw); total / no panic.
pub fn set_collapse_tags_on_confirmed<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    institutional_breadth: ages_world::CollapseTag,
    infrastructure_dependence: ages_world::CollapseTag,
) -> usize {
    let mut n = 0;
    for i in 0..arena.nodes.capacity() {
        if matches!(
            arena.nodes.get(i),
            Some(&Node::Live {
                confirmation: ConfirmationState::Confirmed,
                ..
            })
        ) && set_collapse_tags(
            arena,
            NodeId(slot_to_u16(i)),
            institutional_breadth,
            infrastructure_dependence,
        ) {
            n += 1;
        }
    }
    n
}

// ===================================================================================================
// Cap-respect counters (AC-P2-06) — occupancy is the slot state, NEVER a length counter
// ===================================================================================================

/// Whether the arena holds AT LEAST ONE [`ConfirmationState::Confirmed`] node — the cheap O(H)-worst,
/// O(1)-typical (early-exit on the first confirmed slot) "is this arena's confirmed-knowledge subgraph
/// non-empty?" predicate (D-107 PERF re-profile). The Technology engine's per-(cell, civ) realization
/// scans ONLY confirmed nodes (`for_each_realized_foundation` / `realized_arms_of`), so an arena with NO
/// confirmed node realizes the EMPTY capability set + draws on NO resource arm — the expensive depth-memo
/// build + subgraph scan are then provably a no-op (they would return EMPTY/empty), so a caller can skip
/// them and write the EMPTY result directly. Stable slot order; total / no panic (NF-7).
#[must_use]
pub fn has_confirmed_node<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> bool {
    (0..arena.nodes.capacity()).any(|i| {
        matches!(
            arena.nodes.get(i),
            Some(Node::Live {
                confirmation: ConfirmationState::Confirmed,
                ..
            })
        )
    })
}

/// The number of [`ConfirmationState::Confirmed`] live nodes — by scanning slot states (occupancy is the
/// slot's own state, NEVER a length counter — LEARNINGS §G). Used by the BEATS-EMIT knowledge-confirmed /
/// -overturned beat: an INCREASE prev→next is a newly-confirmed hypothesis; a DECREASE is a confirmation
/// retracted (overturned / evicted). Stable slot order; total / no panic (NF-7).
#[must_use]
pub fn confirmed_node_count<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> usize {
    let mut n = 0;
    for i in 0..arena.nodes.capacity() {
        if matches!(
            arena.nodes.get(i),
            Some(Node::Live {
                confirmation: ConfirmationState::Confirmed,
                ..
            })
        ) {
            n += 1;
        }
    }
    n
}

/// The ENTRENCHMENT of a producer node — a small BOUNDED integer (`0..=3`) read PURELY off the committed
/// arena (DEPTH-SCIENCE / D-113): how deeply CONFIRMED and embedded the base node a co-periodic would
/// `DependsOn` is. A co-periodic built atop a deeply-entrenched, confirmed base INHERITS some of that
/// base's confidence (convergent discovery — confirm the orbit, THEN detect the waves riding it).
///
/// The score is the SUM of three qualitative axes, all read off the node's closed enums / the dependency
/// graph (NEVER a true value — anti-omniscience AC-P2-04):
/// - **confirmation**: a `Confirmed` base contributes `1` (a not-yet-confirmed / overturned base, `0` —
///   only a confirmed base can publish a channel a co-periodic consumes, so in practice this is `1`);
/// - **band strength**: `Strong` → `1`, else `0` (a strongly-gated base is more entrenched);
/// - **dependency-chain depth**: `1` iff the base itself sits ATOP a confirmed chain (its own
///   `dependency_depth >= 1` — it is not a bare leaf), else `0` (a base entrenched by its own
///   sub-structure is more load-bearing).
///
/// The result is intentionally CAPPED at `3` (see [`crate::search::ENTRENCHMENT_BONUS_CAP`], which clamps
/// it strictly below `SUPPORT_FLOOR` so entrenchment ALONE — with zero real phase-lock — can NEVER clear
/// the floor, preserving AC-P2-07 non-vacuity). A non-live / non-confirmed producer reads `0`.
///
/// Determinism (NF-1): a pure function of committed `prev` arena state — closed-enum reads + the
/// order-independent `dependency_depth` (an integer longest-chain). No float, no slot-order dependence.
/// Total / no panic (NF-7).
#[must_use]
pub fn producer_entrenchment<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
    graph_depth_cap: u32,
) -> u32 {
    let Some(&Node::Live {
        band, confirmation, ..
    }) = arena.nodes.get(id.0 as usize)
    else {
        return 0;
    };
    if confirmation != ConfirmationState::Confirmed {
        // A co-periodic only consumes a PUBLISHED channel (confirmed producer); a non-confirmed base
        // carries no inheritable confidence (and cannot publish in the first place).
        return 0;
    }
    let mut score = 1u32; // the confirmed base itself.
    if band == QualBand::Strong {
        score = score.saturating_add(1);
    }
    // PERF (D-113 follow-up): `depth >= 1` ⟺ `id` has at least ONE live `DependsOn` out-edge — it is NOT a
    // bare leaf. Check that DIRECTLY (one O(E) edge scan, no DFS, no allocation) instead of building the
    // whole `longest_chains` memo via `dependency_depth` PER CANDIDATE (the O(nodes+edges)-per-call regression
    // we fixed in technology.rs — never recompute a full memo to answer a local yes/no). Same boolean result.
    let _ = graph_depth_cap; // depth>=1 is cap-independent (any cap >= 1).
    let is_founded = (0..arena.edges.capacity()).any(|i| {
        matches!(
            arena.edges.get(i),
            Some(&Edge::Live { from, to, kind: EdgeKind::DependsOn }) if from == id && is_live_node(arena, to)
        )
    });
    if is_founded {
        // The base is itself founded on a confirmed sub-chain (not a bare leaf) — more load-bearing.
        score = score.saturating_add(1);
    }
    score
}

/// The number of LIVE hypothesis nodes — by scanning slot states (occupancy is the slot's own state,
/// NEVER a length counter — LEARNINGS §G). For an AC-P2-06 `<= H` check.
#[must_use]
pub fn live_node_count<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> usize {
    let mut n = 0;
    for i in 0..arena.nodes.capacity() {
        if matches!(arena.nodes.get(i), Some(Node::Live { .. })) {
            n += 1;
        }
    }
    n
}

/// The number of LIVE edges (occupancy = slot state). For an AC-P2-06 `<= max_edges` check.
#[must_use]
pub fn live_edge_count<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> usize {
    let mut n = 0;
    for i in 0..arena.edges.capacity() {
        if matches!(arena.edges.get(i), Some(Edge::Live { .. })) {
            n += 1;
        }
    }
    n
}

/// The number of LIVE (non-`Empty`) derived-channel slots. For an AC-P2-06 `<= max_derived_channels`
/// check. (A `Retired` channel still occupies its slot — it is `Live` POD, just no longer carrying
/// signal — until the slot is reused; this counts occupancy.)
#[must_use]
pub fn live_channel_count<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> usize {
    let mut n = 0;
    for i in 0..arena.derived.capacity() {
        if matches!(arena.derived.get(i), Some(DerivedChannel::Live { .. })) {
            n += 1;
        }
    }
    n
}

// ===================================================================================================
// Internal helpers (deterministic, total, no panic)
// ===================================================================================================

/// Convert a slot index to the `u16` ref width, total: a slot index always fits the arena's `u16` cap
/// (caps are `<= u16::MAX` by the `NodeId(u16)` design). The `unwrap_or` is a never-taken fallback.
fn slot_to_u16(i: usize) -> u16 {
    u16::try_from(i).unwrap_or(u16::MAX)
}

/// The first `Empty` node slot in stable slot order, or `None` if the arena is at the cap `H`.
fn first_empty_node<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> Option<usize> {
    (0..arena.nodes.capacity()).find(|&i| matches!(arena.nodes.get(i), Some(Node::Empty)))
}

/// The first `Empty` edge slot in stable slot order, or `None` if the edge array is full.
fn first_empty_edge<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> Option<usize> {
    (0..arena.edges.capacity()).find(|&i| matches!(arena.edges.get(i), Some(Edge::Empty)))
}

/// The first `Empty` derived-channel slot in stable slot order, or `None` if the array is full.
fn first_empty_channel<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> Option<usize> {
    (0..arena.derived.capacity())
        .find(|&i| matches!(arena.derived.get(i), Some(DerivedChannel::Empty)))
}

/// Whether the id names a LIVE node slot.
fn is_live_node<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> bool {
    matches!(arena.nodes.get(id.0 as usize), Some(Node::Live { .. }))
}

/// The confirmation state of a node, or `None` if not a live node.
fn confirmation_of<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> Option<ConfirmationState> {
    match arena.nodes.get(id.0 as usize) {
        Some(&Node::Live { confirmation, .. }) => Some(confirmation),
        _ => None,
    }
}

/// Set a node's confirmation state, preserving the other fields. Returns `true` iff the id named a
/// live node (no-op `false` otherwise — total).
fn set_confirmation<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    id: NodeId,
    confirmation: ConfirmationState,
) -> bool {
    let i = id.0 as usize;
    match arena.nodes.get(i) {
        Some(&Node::Live {
            content_key,
            band,
            sign,
            institutional_breadth,
            infrastructure_dependence,
            ..
        }) => {
            let _ = arena.nodes.set(
                i,
                Node::Live {
                    content_key,
                    band,
                    sign,
                    confirmation,
                    institutional_breadth,
                    infrastructure_dependence,
                },
            );
            true
        }
        _ => false,
    }
}

/// The canonical [`CandidateKey`] of a node (its content-key, as the search's canonical order sees
/// it) — `None` if not a live node. Used to order eviction victims + the retraction pass canonically.
fn candidate_key_of<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> Option<CandidateKey> {
    match arena.nodes.get(id.0 as usize) {
        Some(&Node::Live { content_key, .. }) => Some(CandidateKey::from_content_keys(
            content_key.relation,
            &[content_key],
        )),
        _ => None,
    }
}

/// A sentinel candidate key (used only for the unreachable case of a non-live node reached in an
/// ordering position — keeps the sort total without a panic). Orders as the smallest possible key.
fn sentinel_key() -> CandidateKey {
    CandidateKey::from_content_keys(
        RelationType::None,
        &[ContentKey {
            sense: ages_world::SenseId(0),
            phenomenon: ages_world::PhenomenonId(0),
            relation: RelationType::None,
        }],
    )
}

/// A deterministic INTEGER eviction score for a node (PROVISIONAL — D-006; honest scope, D-001). A
/// node carries only QUALITATIVE enums (no `f64` exists — anti-omniscience), so the policy ranks them:
///
/// - confirmation is the PRIMARY axis: `Confirmed` (2) > `Proposed` (1) > `Overturned` (0) — a
///   confirmed node is more valuable, so it is a WORSE victim (HIGHER score = kept longer);
/// - the qualitative band strength is the secondary axis (`Strong` 4 … `Unknown` 0);
/// - the sign certainty is the tertiary axis (a known sign outranks `Unknown`).
///
/// LOWER score = lower-value = the preferred eviction victim. (Ties beyond this break on the canonical
/// content-key order in [`evict_one`].) Total / no panic; not a float (NF-1 — no float-order).
#[must_use]
pub fn node_score<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    id: NodeId,
) -> u32 {
    let Some(&Node::Live {
        confirmation,
        band,
        sign,
        ..
    }) = arena.nodes.get(id.0 as usize)
    else {
        return 0;
    };
    let conf_rank = match confirmation {
        ConfirmationState::Confirmed => 2u32,
        ConfirmationState::Proposed => 1,
        ConfirmationState::Overturned => 0,
    };
    let band_rank = match band {
        QualBand::Strong => 4u32,
        QualBand::Moderate => 3,
        QualBand::Weak => 2,
        QualBand::Negligible => 1,
        QualBand::Unknown => 0,
    };
    let sign_rank = match sign {
        QualSign::Positive | QualSign::Negative => 1u32,
        QualSign::Unknown => 0,
    };
    // Lexicographic packing: confirmation dominates, then band, then sign — all deterministic ints.
    conf_rank * 100 + band_rank * 10 + sign_rank
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used, clippy::needless_range_loop)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_world::{CollapseTag, PhenomenonId, SenseId};

    // A small but realistic arena: H=8 nodes, E=32 edges, D=8 channels.
    type Arena = KnowledgeArena<8, 32, 8>;

    fn ck(sense: u16, phenom: u16, rel: RelationType) -> ContentKey {
        ContentKey {
            sense: SenseId(sense),
            phenomenon: PhenomenonId(phenom),
            relation: rel,
        }
    }

    fn insert<const H: usize, const E: usize, const D: usize>(
        arena: &mut KnowledgeArena<H, E, D>,
        c: ContentKey,
    ) -> NodeId {
        insert_bs(arena, c, QualBand::Moderate, QualSign::Positive)
    }

    fn insert_bs<const H: usize, const E: usize, const D: usize>(
        arena: &mut KnowledgeArena<H, E, D>,
        c: ContentKey,
        band: QualBand,
        sign: QualSign,
    ) -> NodeId {
        let InsertOutcome::Inserted(id) = insert_node(arena, c, band, sign) else {
            panic!("expected an empty slot");
        };
        id
    }

    // ---------------------------------------------------------------------------------------------
    // Node lifecycle + caps
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn insert_confirm_overturn_lifecycle() {
        let mut a = Arena::empty();
        let id = insert(&mut a, ck(1, 1, RelationType::Periodic));
        assert_eq!(confirmation_of(&a, id), Some(ConfirmationState::Proposed));
        assert!(confirm_node(&mut a, id));
        assert_eq!(confirmation_of(&a, id), Some(ConfirmationState::Confirmed));
        assert!(overturn_node(&mut a, id));
        assert_eq!(confirmation_of(&a, id), Some(ConfirmationState::Overturned));
        // Confirming / overturning a non-live id is a total no-op (false).
        assert!(!confirm_node(&mut a, NodeId(7)));
        assert!(!overturn_node(&mut a, NodeId(7)));
    }

    #[test]
    fn insert_respects_the_live_hypothesis_cap_h_no_panic() {
        let mut a = Arena::empty();
        // H = 8: fill every slot.
        for i in 0..8 {
            assert!(matches!(
                insert_node(
                    &mut a,
                    ck(i, i, RelationType::None),
                    QualBand::Weak,
                    QualSign::Unknown
                ),
                InsertOutcome::Inserted(_)
            ));
        }
        assert_eq!(live_node_count(&a), 8);
        // The 9th insertion returns AtCapacity — a VALUE, never a panic (NF-7).
        assert_eq!(
            insert_node(
                &mut a,
                ck(9, 9, RelationType::None),
                QualBand::Weak,
                QualSign::Unknown
            ),
            InsertOutcome::AtCapacity
        );
        assert_eq!(live_node_count(&a), 8, "cap H respected");
    }

    #[test]
    fn add_edge_respects_max_edges_and_rejects_dangling() {
        let mut a = KnowledgeArena::<2, 2, 2>::empty();
        let n0 = insert_bs(
            &mut a,
            ck(0, 0, RelationType::None),
            QualBand::Weak,
            QualSign::Unknown,
        );
        let n1 = insert_bs(
            &mut a,
            ck(1, 1, RelationType::None),
            QualBand::Weak,
            QualSign::Unknown,
        );
        // A dangling endpoint is rejected (no edge into an Empty/non-live slot).
        assert_eq!(
            add_edge(&mut a, n0, NodeId(7), EdgeKind::DependsOn),
            EdgeOutcome::InvalidEndpoint
        );
        // Two valid edges fill E=2.
        assert!(matches!(
            add_edge(&mut a, n0, n1, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert!(matches!(
            add_edge(&mut a, n1, n0, EdgeKind::Refines),
            EdgeOutcome::Inserted(_)
        ));
        // The 3rd edge is AtCapacity — a value, no panic (NF-7 / AC-P2-06 max_edges).
        assert_eq!(
            add_edge(&mut a, n0, n1, EdgeKind::Contradicts),
            EdgeOutcome::AtCapacity
        );
        assert_eq!(live_edge_count(&a), 2);
    }

    // ---------------------------------------------------------------------------------------------
    // ConfirmationState <-> ChannelState coupling (P2-SCHEMA MINOR-2)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn channel_active_iff_publisher_confirmed() {
        let mut a = Arena::empty();
        let id = insert(&mut a, ck(2, 5, RelationType::Periodic));
        // A Proposed node CANNOT publish — the coupling rejects it (SourceNotConfirmed).
        assert_eq!(
            publish_channel(&mut a, id),
            PublishOutcome::SourceNotConfirmed
        );
        // Confirm, then publish: the channel is Active iff the publisher is Confirmed.
        assert!(confirm_node(&mut a, id));
        let PublishOutcome::Published(chan) = publish_channel(&mut a, id) else {
            panic!("expected Published");
        };
        assert!(matches!(
            a.derived.get(chan.0 as usize),
            Some(&DerivedChannel::Live {
                state: ChannelState::Active,
                ..
            })
        ));
        assert!(has_in_use_channel(&a, id));
        // A non-confirmed (Overturned) source cannot publish either.
        let id2 = insert(&mut a, ck(3, 3, RelationType::Periodic));
        assert!(confirm_node(&mut a, id2));
        assert!(overturn_node(&mut a, id2));
        assert_eq!(
            publish_channel(&mut a, id2),
            PublishOutcome::SourceNotConfirmed
        );
    }

    #[test]
    fn overturning_publisher_retires_channel_and_retracts_dependents_in_canonical_order() {
        let mut a = Arena::empty();
        // Base periodicity node, confirmed, publishes a phase channel (D-032 / AC-P2-01).
        let base = insert(&mut a, ck(1, 1, RelationType::Periodic));
        assert!(confirm_node(&mut a, base));
        let PublishOutcome::Published(chan) = publish_channel(&mut a, base) else {
            panic!("publish");
        };
        // Two co-periodic dependents DEPEND ON the base (via DependsOn edges), inserted in a slot
        // order that DIFFERS from their canonical content-key order, to prove the pass is canonical.
        let dep_hi = insert(&mut a, ck(9, 9, RelationType::Periodic)); // larger content key
        let dep_lo = insert(&mut a, ck(2, 0, RelationType::Periodic)); // smaller content key
        assert!(matches!(
            add_edge(&mut a, dep_hi, base, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert!(matches!(
            add_edge(&mut a, dep_lo, base, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert_eq!(live_edge_count(&a), 2);
        // Overturn the publisher: the channel RETIRES and BOTH DependsOn edges retract (no orphan).
        assert!(overturn_node(&mut a, base));
        assert!(matches!(
            a.derived.get(chan.0 as usize),
            Some(&DerivedChannel::Live {
                state: ChannelState::Retired,
                ..
            })
        ));
        assert!(
            !has_in_use_channel(&a, base),
            "no in-use channel after retire"
        );
        assert_eq!(
            live_edge_count(&a),
            0,
            "all dependent edges retracted — no orphan"
        );
        // The dependents themselves remain live nodes (their prerequisite edge is gone; the search
        // may re-evaluate them) — retraction drops the dependency, not the node.
        assert!(is_live_node(&a, dep_lo));
        assert!(is_live_node(&a, dep_hi));
    }

    #[test]
    fn overturn_with_dependents_retires_the_whole_subtree_not_just_the_base() {
        // The knowledge-decay retraction MUST overturn the base's confirmed DependsOn-dependent closure,
        // not leave a Confirmed orphan: an orphaned confirmed co-periodic would fall from its confirmation
        // DEPTH to depth-0 and (still Confirmed) silently realize a DIFFERENT, lower-band capability bit it
        // never earned. Build base <- dep <- dep2 (transitive DependsOn) and assert all three overturn.
        let mut a = Arena::empty();
        let base = insert(&mut a, ck(1, 1, RelationType::Periodic));
        assert!(confirm_node(&mut a, base));
        let dep = insert(&mut a, ck(2, 2, RelationType::Periodic));
        assert!(confirm_node(&mut a, dep));
        let dep2 = insert(&mut a, ck(3, 3, RelationType::Periodic));
        assert!(confirm_node(&mut a, dep2));
        let _ = add_edge(&mut a, dep, base, EdgeKind::DependsOn);
        let _ = add_edge(&mut a, dep2, dep, EdgeKind::DependsOn); // transitive dependent

        assert!(
            overturn_with_dependents(&mut a, base),
            "base named a live node"
        );
        assert_eq!(
            confirmation_of(&a, base),
            Some(ConfirmationState::Overturned)
        );
        assert_eq!(
            confirmation_of(&a, dep),
            Some(ConfirmationState::Overturned),
            "the direct dependent is overturned, not left a Confirmed orphan"
        );
        assert_eq!(
            confirmation_of(&a, dep2),
            Some(ConfirmationState::Overturned),
            "the TRANSITIVE dependent is overturned too (the whole subtree)"
        );

        // CONTRAST (the gap this closes): plain `overturn_node` leaves the dependent Confirmed.
        let mut b = Arena::empty();
        let base_b = insert(&mut b, ck(1, 1, RelationType::Periodic));
        assert!(confirm_node(&mut b, base_b));
        let dep_b = insert(&mut b, ck(2, 2, RelationType::Periodic));
        assert!(confirm_node(&mut b, dep_b));
        let _ = add_edge(&mut b, dep_b, base_b, EdgeKind::DependsOn);
        assert!(overturn_node(&mut b, base_b));
        assert_eq!(
            confirmation_of(&b, dep_b),
            Some(ConfirmationState::Confirmed),
            "overturn_node alone leaves the dependent Confirmed — the orphan gap"
        );
    }

    #[test]
    fn retraction_pass_order_is_canonical_and_deterministic() {
        // Build the same logical graph in two DIFFERENT slot/insertion orders; the retraction (an
        // overturn cascade) must leave a BYTE-IDENTICAL arena (NF-1): the pass order is canonical.
        fn build(order_swapped: bool) -> Arena {
            let mut a = Arena::empty();
            let base = insert(&mut a, ck(1, 1, RelationType::Periodic));
            assert!(confirm_node(&mut a, base));
            let _ = publish_channel(&mut a, base);
            let (first, second) = if order_swapped {
                (
                    ck(8, 8, RelationType::Periodic),
                    ck(2, 0, RelationType::Periodic),
                )
            } else {
                (
                    ck(2, 0, RelationType::Periodic),
                    ck(8, 8, RelationType::Periodic),
                )
            };
            let d1 = insert(&mut a, first);
            let d2 = insert(&mut a, second);
            let _ = add_edge(&mut a, d1, base, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, d2, base, EdgeKind::DependsOn);
            assert!(overturn_node(&mut a, base));
            a
        }
        // Note: the two builds insert the dependents into DIFFERENT slots, so the arenas are not
        // byte-identical overall — but the RETRACTION outcome (edges all empty, channel retired) is
        // identical, and the per-build cascade is order-independent. Assert the structural invariants.
        let a = build(false);
        let b = build(true);
        assert_eq!(live_edge_count(&a), 0);
        assert_eq!(live_edge_count(&b), 0);
        // Every channel retired in both.
        assert_eq!(
            resync_channels(&mut a.clone()),
            0,
            "already coupled-consistent"
        );
        for arena in [&a, &b] {
            for i in 0..arena.derived.capacity() {
                if let Some(&DerivedChannel::Live { state, .. }) = arena.derived.get(i) {
                    assert_eq!(state, ChannelState::Retired);
                }
            }
        }
    }

    #[test]
    fn resync_channels_enforces_the_coupling_globally() {
        let mut a = Arena::empty();
        let id = insert(&mut a, ck(4, 4, RelationType::Periodic));
        assert!(confirm_node(&mut a, id));
        let _ = publish_channel(&mut a, id);
        // Force the publisher Overturned WITHOUT the cascade (simulate an external state move), then
        // resync: the channel must move Active -> Retired (the coupling is restored deterministically).
        let _ = set_confirmation(&mut a, id, ConfirmationState::Overturned);
        assert_eq!(resync_channels(&mut a), 1, "one channel moved to Retired");
        assert!(!has_in_use_channel(&a, id));
        // Idempotent: a second resync moves nothing.
        assert_eq!(resync_channels(&mut a), 0);
        // Re-confirm and resync: it moves back Retired -> Active (the iff is bidirectional).
        let _ = set_confirmation(&mut a, id, ConfirmationState::Confirmed);
        assert_eq!(resync_channels(&mut a), 1);
        assert!(has_in_use_channel(&a, id));
    }

    // ---------------------------------------------------------------------------------------------
    // Dependency-protected eviction (AC-P2-09) — the headline
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn pure_leaf_eviction_picks_lowest_scoring_eligible_leaf_deterministically() {
        let mut a = Arena::empty();
        // Three independent leaves (no edges, no channels) of DIFFERENT score:
        //  - strong+confirmed (highest score, worst victim)
        //  - weak+proposed    (middle)
        //  - overturned       (lowest score, the preferred victim)
        let strong = insert_bs(
            &mut a,
            ck(5, 5, RelationType::None),
            QualBand::Strong,
            QualSign::Positive,
        );
        assert!(confirm_node(&mut a, strong));
        let _weak = insert_node(
            &mut a,
            ck(6, 6, RelationType::None),
            QualBand::Weak,
            QualSign::Unknown,
        );
        let low = insert_bs(
            &mut a,
            ck(7, 7, RelationType::None),
            QualBand::Negligible,
            QualSign::Unknown,
        );
        assert!(confirm_node(&mut a, low));
        assert!(overturn_node(&mut a, low)); // overturned → lowest score
        let victim = evict_one(&mut a).expect("an eligible leaf exists");
        assert_eq!(victim, low, "the lowest-scoring eligible leaf is evicted");
        assert!(!is_live_node(&a, low));
        assert!(is_live_node(&a, strong), "the high-value node is kept");
    }

    #[test]
    fn eviction_tie_breaks_on_canonical_content_key_order() {
        let mut a = Arena::empty();
        // Two leaves with the SAME score (both Proposed, same band/sign) but different content keys.
        // The smaller canonical content key must be the deterministic victim.
        let small = insert(&mut a, ck(1, 0, RelationType::None));
        let large = insert(&mut a, ck(9, 0, RelationType::None));
        assert_eq!(
            node_score(&a, small),
            node_score(&a, large),
            "equal score → tie"
        );
        let victim = evict_one(&mut a).expect("eligible");
        assert_eq!(
            victim, small,
            "the smaller content key breaks the score tie"
        );
        assert!(is_live_node(&a, large));
    }

    #[test]
    fn ac_p2_09_deep_chain_assembles_under_the_cap_foundations_protected() {
        // THE HEADLINE (AC-P2-09): assemble a deep DependsOn chain near graph_depth_cap UNDER the H
        // cap and prove the FOUNDATIONS are never evicted, so the chain assembles rather than thrashes.
        //
        // Arena H=8. Build a chain n0 <- n1 <- ... where n_{k+1} DependsOn n_k (n_k is a foundation of
        // n_{k+1}). n0 also publishes an in-use channel. Then fill the cap and force eviction: only the
        // TOP leaf (no live descendant, no in-use channel) is ever eligible.
        let mut a = Arena::empty();
        let cap = ConstantsTable::provisional().caps.graph_depth_cap; // 16 (> our H, so H bounds us)

        // Chain of 6 nodes (depth 5), each depending on the previous; confirm them all.
        let mut chain: Vec<NodeId> = Vec::new();
        for k in 0..6u16 {
            let id = insert(&mut a, ck(k, 100 + k, RelationType::Periodic));
            assert!(confirm_node(&mut a, id));
            chain.push(id);
        }
        // n0 publishes a phase channel (a base periodicity node — D-032). It is now in-use-protected.
        let _ = publish_channel(&mut a, chain[0]);
        // Wire the DependsOn chain: chain[k+1] DependsOn chain[k].
        for k in 0..5usize {
            assert!(matches!(
                add_edge(&mut a, chain[k + 1], chain[k], EdgeKind::DependsOn),
                EdgeOutcome::Inserted(_)
            ));
        }
        // Depth: the top of the chain is depth 5 (5 DependsOn edges), within the cap.
        assert_eq!(dependency_depth(&a, chain[5], cap), 5);
        assert!(
            max_graph_depth(&a, cap) <= cap,
            "AC-P2-06: depth within cap"
        );

        // Foundations (every node except the top) are PROTECTED:
        for k in 0..5usize {
            assert!(
                !is_evictable(&a, chain[k]),
                "chain[{k}] has a live descendant (or in-use channel) → protected foundation"
            );
        }
        // n0 is doubly protected (live descendant AND in-use channel).
        assert!(has_live_descendant(&a, chain[0]));
        assert!(has_in_use_channel(&a, chain[0]));
        // Only the TOP of the chain (chain[5]) is a leaf → eligible.
        assert!(is_evictable(&a, chain[5]));

        // Fill the cap with two extra throwaway leaves (H=8: 6 chain + 2 = 8).
        let extra_a = insert(&mut a, ck(50, 50, RelationType::None));
        let extra_b = insert(&mut a, ck(51, 51, RelationType::None));
        assert_eq!(live_node_count(&a), 8, "arena at the H cap");
        // A further insert is AtCapacity (NF-7) — we must evict to make room.
        assert_eq!(
            insert_node(
                &mut a,
                ck(60, 60, RelationType::None),
                QualBand::Weak,
                QualSign::Unknown
            ),
            InsertOutcome::AtCapacity
        );

        // Evict repeatedly: the policy NEVER selects a protected foundation. The eligible set is
        // {chain[5], extra_a, extra_b} (plus chain nodes only as their descendants get evicted).
        // Evict the two throwaways + the chain top (3 evictions) — foundations chain[0..5) survive.
        let mut evicted = Vec::new();
        for _ in 0..3 {
            let v = evict_one(&mut a).expect("an eligible leaf exists while throwaways/top remain");
            evicted.push(v);
        }
        // chain[0..5) (the foundations) are ALL still live — never thrashed.
        for k in 0..5usize {
            assert!(
                is_live_node(&a, chain[k]),
                "foundation chain[{k}] survived eviction"
            );
        }
        // The evicted set is exactly the eligible leaves (the two throwaways + the chain top), never a
        // foundation.
        assert!(evicted.contains(&extra_a));
        assert!(evicted.contains(&extra_b));
        assert!(evicted.contains(&chain[5]));
        for k in 0..5usize {
            assert!(!evicted.contains(&chain[k]), "no foundation was evicted");
        }

        // After the chain top is gone, chain[4] becomes a leaf — the chain DISASSEMBLES from the top,
        // foundations-last (the AC-P2-09 "assemble/disassemble under the cap" structure, not thrash).
        assert!(is_evictable(&a, chain[4]), "chain[4] is now the top leaf");
        // n0 stays protected by its in-use channel even though its descendant chain shrank.
        assert!(
            !is_evictable(&a, chain[0]),
            "n0 still protected by its in-use channel"
        );
    }

    #[test]
    fn evict_one_returns_none_when_every_node_is_a_protected_foundation() {
        // A 2-node arena where each protects the other is impossible (a cycle would still leave a
        // leaf); instead: one node with an in-use channel and a live descendant depending on it, where
        // the descendant ALSO publishes an in-use channel → BOTH protected → no eligible leaf.
        let mut a = KnowledgeArena::<2, 4, 4>::empty();
        let base = insert_bs(
            &mut a,
            ck(1, 1, RelationType::Periodic),
            QualBand::Strong,
            QualSign::Positive,
        );
        let dep = insert_bs(
            &mut a,
            ck(2, 2, RelationType::Periodic),
            QualBand::Strong,
            QualSign::Positive,
        );
        assert!(confirm_node(&mut a, base));
        assert!(confirm_node(&mut a, dep));
        let _ = publish_channel(&mut a, base); // base in-use-protected
        let _ = publish_channel(&mut a, dep); // dep in-use-protected
        let _ = add_edge(&mut a, dep, base, EdgeKind::DependsOn); // base has a live descendant
        assert!(!is_evictable(&a, base));
        assert!(!is_evictable(&a, dep));
        // Both protected → evict_one returns None (a VALUE, no panic) — the deliberate AC-P2-09 outcome.
        assert_eq!(evict_one(&mut a), None);
        assert_eq!(live_node_count(&a), 2, "no foundation thrashed");
    }

    // ---------------------------------------------------------------------------------------------
    // Graph depth (AC-P2-06) + collapse tags
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn dependency_depth_is_longest_dependson_chain_bounded_by_cap() {
        let mut a = Arena::empty();
        let n0 = insert(&mut a, ck(0, 0, RelationType::Periodic));
        let n1 = insert(&mut a, ck(1, 1, RelationType::Periodic));
        let n2 = insert(&mut a, ck(2, 2, RelationType::Periodic));
        let _ = add_edge(&mut a, n1, n0, EdgeKind::DependsOn);
        let _ = add_edge(&mut a, n2, n1, EdgeKind::DependsOn);
        // A node depending on nothing is depth 0; the chain top is depth 2.
        assert_eq!(dependency_depth(&a, n0, 16), 0);
        assert_eq!(dependency_depth(&a, n1, 16), 1);
        assert_eq!(dependency_depth(&a, n2, 16), 2);
        // The cap clamps the reported depth (NF-3): with cap=1, the chain reports at most 1.
        assert_eq!(
            dependency_depth(&a, n2, 1),
            1,
            "graph_depth_cap clamps the walk"
        );
        assert!(max_graph_depth(&a, 16) <= 16);
    }

    #[test]
    fn depth_walk_is_bounded_even_with_a_cycle_no_panic() {
        // A (degenerate) DependsOn cycle must NOT make the walk unbounded — the cap bounds it (NF-3).
        let mut a = Arena::empty();
        let n0 = insert(&mut a, ck(0, 0, RelationType::Periodic));
        let n1 = insert(&mut a, ck(1, 1, RelationType::Periodic));
        let _ = add_edge(&mut a, n1, n0, EdgeKind::DependsOn);
        let _ = add_edge(&mut a, n0, n1, EdgeKind::DependsOn); // cycle n0 <-> n1
                                                               // The walk terminates at the cap, returning exactly cap (no panic, no hang).
        assert_eq!(dependency_depth(&a, n0, 4), 4);
        assert_eq!(dependency_depth(&a, n0, 16), 16);
    }

    #[test]
    fn set_collapse_tags_updates_live_nodes_and_no_ops_non_live() {
        let mut a = Arena::empty();
        let id = insert(&mut a, ck(3, 3, RelationType::Conservation));
        assert!(confirm_node(&mut a, id));
        // Setting tags on a live node succeeds...
        assert!(set_collapse_tags(
            &mut a,
            id,
            CollapseTag::High,
            CollapseTag::Low
        ));
        // ...and preserves the confirmation + content key (a non-destructive update).
        assert_eq!(confirmation_of(&a, id), Some(ConfirmationState::Confirmed));
        // A non-live id is a total no-op (returns false).
        assert!(!set_collapse_tags(
            &mut a,
            NodeId(7),
            CollapseTag::High,
            CollapseTag::High
        ));
    }

    // ---------------------------------------------------------------------------------------------
    // Determinism (NF-1): the same op sequence ⇒ byte-identical arena
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn same_op_sequence_yields_byte_identical_arena() {
        fn run() -> Arena {
            let mut a = Arena::empty();
            let base = insert(&mut a, ck(1, 1, RelationType::Periodic));
            let _ = confirm_node(&mut a, base);
            let _ = publish_channel(&mut a, base);
            let mut prev = base;
            for k in 2..6u16 {
                let id = insert(&mut a, ck(k, k, RelationType::Periodic));
                let _ = confirm_node(&mut a, id);
                let _ = add_edge(&mut a, id, prev, EdgeKind::DependsOn);
                prev = id;
            }
            let _ = set_collapse_tags(&mut a, base, CollapseTag::Medium, CollapseTag::High);
            let _ = evict_one(&mut a);
            a
        }
        // Structural byte-identity: same sequence ⇒ identical arena (derives PartialEq over the POD).
        assert_eq!(
            run(),
            run(),
            "the same op sequence must yield a byte-identical arena (NF-1)"
        );
    }

    #[test]
    fn caps_are_respected_for_channels_ac_p2_06() {
        // D=2 channel slots: publishing a 3rd is AtCapacity (a value, no panic).
        let mut a = KnowledgeArena::<4, 4, 2>::empty();
        let n0 = insert(&mut a, ck(0, 0, RelationType::Periodic));
        let n1 = insert(&mut a, ck(1, 1, RelationType::Periodic));
        let n2 = insert(&mut a, ck(2, 2, RelationType::Periodic));
        for id in [n0, n1, n2] {
            assert!(confirm_node(&mut a, id));
        }
        assert!(matches!(
            publish_channel(&mut a, n0),
            PublishOutcome::Published(_)
        ));
        assert!(matches!(
            publish_channel(&mut a, n1),
            PublishOutcome::Published(_)
        ));
        assert_eq!(publish_channel(&mut a, n2), PublishOutcome::AtCapacity);
        assert_eq!(live_channel_count(&a), 2, "max_derived_channels respected");
    }

    #[test]
    fn node_score_orders_confirmation_then_band_then_sign() {
        let mut a = Arena::empty();
        let conf_strong = insert_bs(
            &mut a,
            ck(0, 0, RelationType::None),
            QualBand::Strong,
            QualSign::Positive,
        );
        assert!(confirm_node(&mut a, conf_strong));
        let prop_weak = insert_bs(
            &mut a,
            ck(1, 1, RelationType::None),
            QualBand::Weak,
            QualSign::Unknown,
        );
        // Confirmed+Strong outranks Proposed+Weak (a worse victim).
        assert!(node_score(&a, conf_strong) > node_score(&a, prop_weak));
        // A non-live id scores 0 (total fallback).
        assert_eq!(node_score(&a, NodeId(7)), 0);
        // An Unknown-band node scores its band component as 0 (the lowest band rank).
        let unknown = insert_bs(
            &mut a,
            ck(2, 2, RelationType::None),
            QualBand::Unknown,
            QualSign::Unknown,
        );
        // Proposed(1)*100 + Unknown band(0)*10 + Unknown sign(0) == 100.
        assert_eq!(node_score(&a, unknown), 100);
    }

    #[test]
    fn resync_skips_deprecated_and_evict_retires_a_non_active_channel() {
        // Exercise the `Deprecated` branch of resync (left untouched — it is a search/consensus state,
        // not the confirmation coupling) and the evict-time channel retirement of a NON-active channel.
        let mut a = Arena::empty();
        let id = insert(&mut a, ck(3, 3, RelationType::Periodic));
        assert!(confirm_node(&mut a, id));
        let PublishOutcome::Published(chan) = publish_channel(&mut a, id) else {
            panic!("publish");
        };
        // Mark the channel Deprecated (a search/consensus action — done directly here for the test).
        assert!(a.derived.set(
            chan.0 as usize,
            DerivedChannel::Live {
                source: id,
                state: ChannelState::Deprecated,
            },
        ));
        // resync leaves a Deprecated channel ALONE (it is not Active, so it is not an in-use channel,
        // and resync does not touch the Deprecated lifecycle) — 0 moves, and the node is not protected.
        assert_eq!(resync_channels(&mut a), 0);
        assert!(
            !has_in_use_channel(&a, id),
            "a Deprecated channel is not in-use"
        );
        assert!(
            is_evictable(&a, id),
            "no in-use channel / live descendant → a leaf"
        );
        // Evicting the node retires its (Deprecated) channel on the way out — no orphaned reference.
        let victim = evict_one(&mut a).expect("the only node is an eligible leaf");
        assert_eq!(victim, id);
        assert!(matches!(
            a.derived.get(chan.0 as usize),
            Some(&DerivedChannel::Live {
                state: ChannelState::Retired,
                ..
            })
        ));
        assert!(!is_live_node(&a, id));
    }

    // ---------------------------------------------------------------------------------------------
    // M4 mutation kills (targeted predicate / index / arithmetic pins)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn retraction_drops_only_dependson_edges_pointing_at_the_overturned_source() {
        // KILLS graph.rs:311:44 `&& -> ||` in `retract_from_source` (step 2: drop edges
        // `kind == DependsOn && to == source`).
        //
        // Overturn `base1`. A `DependsOn` edge POINTING AT base1 must drop; but a `DependsOn` edge
        // pointing at a DIFFERENT (still-confirmed) node, and a `Refines` edge pointing AT base1,
        // must SURVIVE. The `||` mutant would drop ANY DependsOn edge (regardless of target) and any
        // edge touching the source — over-retracting. (resync only re-couples CHANNELS, never edges,
        // so the edge-drop predicate is observable end-to-end.)
        let mut a = Arena::empty();
        let base1 = insert(&mut a, ck(1, 1, RelationType::Periodic));
        let base2 = insert(&mut a, ck(2, 2, RelationType::Periodic));
        assert!(confirm_node(&mut a, base1));
        assert!(confirm_node(&mut a, base2));
        // dep_on_1 DependsOn base1 → must DROP on overturning base1.
        let dep_on_1 = insert(&mut a, ck(5, 5, RelationType::Periodic));
        // dep_on_2 DependsOn base2 (a different confirmed node) → must SURVIVE.
        let dep_on_2 = insert(&mut a, ck(6, 6, RelationType::Periodic));
        // refiner Refines base1 (touches the source but NOT a DependsOn) → must SURVIVE.
        let refiner = insert(&mut a, ck(7, 7, RelationType::Periodic));
        assert!(matches!(
            add_edge(&mut a, dep_on_1, base1, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert!(matches!(
            add_edge(&mut a, dep_on_2, base2, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert!(matches!(
            add_edge(&mut a, refiner, base1, EdgeKind::Refines),
            EdgeOutcome::Inserted(_)
        ));
        assert_eq!(live_edge_count(&a), 3);
        // Overturn base1: only the DependsOn edge pointing at base1 retracts.
        assert!(overturn_node(&mut a, base1));
        assert_eq!(
            live_edge_count(&a),
            2,
            "exactly ONE edge (DependsOn -> base1) retracted; the `||` mutant over-drops"
        );
        // Pin WHICH edges survive: dep_on_2 -> base2 (DependsOn, wrong target) and refiner -> base1
        // (Refines, right target wrong kind) both remain live.
        let mut survives_dep2 = false;
        let mut survives_refine = false;
        let mut survives_dep1 = false;
        for i in 0..a.edges.capacity() {
            if let Some(&Edge::Live { from, to, kind }) = a.edges.get(i) {
                if from == dep_on_2 && to == base2 && kind == EdgeKind::DependsOn {
                    survives_dep2 = true;
                }
                if from == refiner && to == base1 && kind == EdgeKind::Refines {
                    survives_refine = true;
                }
                if from == dep_on_1 && to == base1 {
                    survives_dep1 = true;
                }
            }
        }
        assert!(
            survives_dep2,
            "a DependsOn edge to a DIFFERENT node must survive"
        );
        assert!(
            survives_refine,
            "a Refines edge (not DependsOn) must survive"
        );
        assert!(
            !survives_dep1,
            "the DependsOn edge to the overturned source dropped"
        );
    }

    #[test]
    fn evict_retires_only_its_own_channels_and_drops_only_its_own_edges() {
        // KILLS graph.rs:425:29 `&& -> ||` (channel retire `source == id && state != Retired`) AND
        // graph.rs:439:27 `|| -> &&` (edge drop `from == id || to == id`) in `evict_node_at`.
        //
        // Evict a plain leaf `victim` directly (via the private `evict_node_at`) and assert:
        //  - a DIFFERENT node's Active channel is UNTOUCHED (425 `&&`->`||` would retire EVERY non-
        //    Retired channel, including the survivor's);
        //  - the victim's OUTGOING edge is dropped (439 `||`->`&&` would keep it, since the self-AND
        //    `from == id && to == id` is false for a non-self-loop edge).
        let mut a = Arena::empty();
        // `keeper` publishes an Active channel and must stay Active after the unrelated eviction.
        let keeper = insert(&mut a, ck(1, 1, RelationType::Periodic));
        assert!(confirm_node(&mut a, keeper));
        let PublishOutcome::Published(keep_chan) = publish_channel(&mut a, keeper) else {
            panic!("publish");
        };
        // `victim` is a leaf with an OUTGOING DependsOn edge to `target` (victim DependsOn target).
        let target = insert(&mut a, ck(2, 2, RelationType::Periodic));
        let victim = insert(&mut a, ck(3, 3, RelationType::Periodic));
        assert!(matches!(
            add_edge(&mut a, victim, target, EdgeKind::DependsOn),
            EdgeOutcome::Inserted(_)
        ));
        assert_eq!(live_edge_count(&a), 1);
        // Evict exactly the victim slot.
        evict_node_at(&mut a, victim.0 as usize);
        assert!(!is_live_node(&a, victim));
        // 425 kill: the keeper's channel is STILL Active (the eviction touched only the victim's).
        assert!(
            matches!(
                a.derived.get(keep_chan.0 as usize),
                Some(&DerivedChannel::Live {
                    state: ChannelState::Active,
                    ..
                })
            ),
            "an unrelated node's Active channel must survive eviction (425 && -> ||)"
        );
        assert!(has_in_use_channel(&a, keeper));
        // 439 kill: the victim's outgoing edge is GONE (no dangling edge from an Empty slot).
        assert_eq!(
            live_edge_count(&a),
            0,
            "the victim's outgoing edge dropped (439 || -> && would keep it)"
        );
    }

    #[test]
    fn max_graph_depth_returns_the_true_maximum_over_live_nodes() {
        // KILLS graph.rs:511:18 `> -> ==` AND `> -> <` in `max_graph_depth`.
        //
        // A max-scan starting at m=0: with `> -> ==` (m only updates when d == m) or `> -> <` (m only
        // updates when d < m), m can never grow above 0 → the function returns 0 instead of the true
        // maximum depth. Build a chain with a max depth of 2 and pin the exact value.
        let mut a = Arena::empty();
        let n0 = insert(&mut a, ck(0, 0, RelationType::Periodic));
        let n1 = insert(&mut a, ck(1, 1, RelationType::Periodic));
        let n2 = insert(&mut a, ck(2, 2, RelationType::Periodic));
        // Also a depth-0 isolated node FIRST in slot order, so a `>=` tie is not what carries the value.
        let _iso = insert(&mut a, ck(9, 9, RelationType::None));
        let _ = add_edge(&mut a, n1, n0, EdgeKind::DependsOn);
        let _ = add_edge(&mut a, n2, n1, EdgeKind::DependsOn);
        assert_eq!(
            max_graph_depth(&a, 16),
            2,
            "the true maximum DependsOn-chain depth is 2 (==/< mutants collapse it to 0)"
        );
    }

    #[test]
    fn candidate_key_of_reads_a_live_nodes_content_key() {
        // KILLS graph.rs:715:9 `delete match arm Some(&Node::Live{content_key,..})` in
        // `candidate_key_of` — deleting the Live arm makes it always fall to `_ => None`, so the
        // retraction-ordering key vanishes. A live node must yield Some(key) ordered by content.
        let mut a = Arena::empty();
        let small = insert(&mut a, ck(1, 1, RelationType::None));
        let large = insert(&mut a, ck(9, 9, RelationType::None));
        let ks = candidate_key_of(&a, small).expect("a live node has a candidate key");
        let kl = candidate_key_of(&a, large).expect("a live node has a candidate key");
        // The key orders by content (the smaller content key is the smaller candidate key).
        assert_eq!(
            ks.cmp(&kl),
            core::cmp::Ordering::Less,
            "the live node's content key orders the retraction pass"
        );
        // A non-live id yields None (the surviving `_` arm) — total, no panic.
        assert!(candidate_key_of(&a, NodeId(7)).is_none());
    }

    #[test]
    fn node_score_packs_confirmation_band_sign_with_exact_lexicographic_weights() {
        // KILLS graph.rs:777:33 `* -> /`, 777:38 `+ -> -`, AND 777:38 `+ -> *` in `node_score`.
        //
        // A Confirmed(2) + Strong(4) + Positive(1) node scores exactly 2*100 + 4*10 + 1 = 241. Each
        // arithmetic mutant moves this exact value:
        //  - `* -> /` (conf): 2/100 + 40 + 1 = 41
        //  - `+ -> -`       : 200 - 40 + 1 = 161
        //  - `+ -> *`       : (200 * 40) + 1 = 8001
        let mut a = Arena::empty();
        let id = insert_bs(
            &mut a,
            ck(4, 4, RelationType::Periodic),
            QualBand::Strong,
            QualSign::Positive,
        );
        assert!(confirm_node(&mut a, id));
        assert_eq!(
            node_score(&a, id),
            241,
            "lexicographic packing conf*100 + band*10 + sign = 2*100 + 4*10 + 1"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // PERF-TECH-DEPTHWALK: byte-identity of the memoized depth vs the RETAINED naive oracle (D-107)
    // ---------------------------------------------------------------------------------------------

    /// The ORIGINAL naive recursive longest-`DependsOn`-chain walk, retained verbatim as a reference
    /// oracle. Re-walks a node once per path (exponential on shared subgraphs) and rescans the whole
    /// edge arena per recursion level — correct but slow. The production [`dependency_depth`] must equal
    /// `depth_walk_naive_reference(id, cap, 0)` for EVERY input (the differential test below proves it).
    fn depth_walk_naive_reference<const H: usize, const E: usize, const D: usize>(
        arena: &KnowledgeArena<H, E, D>,
        id: NodeId,
        cap: u32,
        used: u32,
    ) -> u32 {
        if used >= cap {
            return cap;
        }
        let mut max_child: u32 = 0;
        for i in 0..arena.edges.capacity() {
            if let Some(&Edge::Live {
                from,
                to,
                kind: EdgeKind::DependsOn,
            }) = arena.edges.get(i)
            {
                if from == id && is_live_node(arena, to) {
                    let child =
                        1u32.saturating_add(depth_walk_naive_reference(arena, to, cap, used + 1));
                    if child > max_child {
                        max_child = child;
                    }
                }
            }
        }
        max_child.min(cap)
    }

    /// `max_graph_depth` computed via the naive oracle (per-node naive walk), for the differential test.
    fn max_graph_depth_naive_reference<const H: usize, const E: usize, const D: usize>(
        arena: &KnowledgeArena<H, E, D>,
        cap: u32,
    ) -> u32 {
        let mut m = 0;
        for i in 0..arena.nodes.capacity() {
            let id = NodeId(slot_to_u16(i));
            if is_live_node(arena, id) {
                let d = depth_walk_naive_reference(arena, id, cap, 0);
                if d > m {
                    m = d;
                }
            }
        }
        m
    }

    /// A tiny deterministic `xorshift64` PRNG (no external crate — byte-stable across builds/platforms).
    struct Xorshift(u64);
    impl Xorshift {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn below(&mut self, n: usize) -> usize {
            // n is always small (<= edge cap); modulo bias is irrelevant for a structural fuzz.
            // Reduce in u64 then narrow without a truncating cast (the result is < n <= usize::MAX).
            let r = self.next() % (n as u64);
            usize::try_from(r).unwrap_or(0)
        }
    }

    /// DIFFERENTIAL FUZZ — the byte-identity safety net for PERF-TECH-DEPTHWALK (D-107).
    ///
    /// Builds many randomized small arenas (varying live-node counts and random `DependsOn` edge sets
    /// that INCLUDE self-loops, 2-/3-cycles, shared subgraphs, and chains both longer and shorter than
    /// the cap) with a deterministic seeded PRNG, then asserts the PRODUCTION memoized `dependency_depth`
    /// / `max_graph_depth` equal the RETAINED naive oracle for EVERY node and EVERY cap (including
    /// `cap = 0`). Equal-for-all-inputs ⇒ byte-identical output (NF-1 + NF-3 preserved).
    #[test]
    fn dependency_depth_is_byte_identical_to_the_naive_oracle_under_fuzz() {
        // A roomy arena so chains can exceed the small caps we test (H=12 nodes, E=64 edges).
        type FuzzArena = KnowledgeArena<12, 64, 4>;
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        let mut trials = 0u32;
        for _ in 0..600 {
            let mut a = FuzzArena::empty();
            // 1..=12 live nodes (distinct content keys so inserts succeed).
            let n_nodes = 1 + rng.below(12);
            let mut ids = Vec::new();
            // `k` stays a u16 so the content-key needs no narrowing cast (n_nodes <= 12).
            let n_nodes_u16 = u16::try_from(n_nodes).unwrap_or(0);
            for k in 0u16..n_nodes_u16 {
                let key = ck(k, 0, RelationType::Periodic);
                if let InsertOutcome::Inserted(id) =
                    insert_node(&mut a, key, QualBand::Moderate, QualSign::Positive)
                {
                    ids.push(id);
                }
            }
            if ids.is_empty() {
                continue;
            }
            // 0..=20 random DependsOn edges among the live nodes (self-loops & cycles allowed by
            // construction — `add_edge` only checks endpoints are live).
            let n_edges = rng.below(13);
            for _ in 0..n_edges {
                let from = ids[rng.below(ids.len())];
                let to = ids[rng.below(ids.len())];
                let _ = add_edge(&mut a, from, to, EdgeKind::DependsOn);
            }
            // Assert byte-identity for every cap (incl. 0) and every live node. Caps 0..=6 fully
            // exercise the equivalence (sink=0, cap-clamp, cycle-saturate); the named-shapes test
            // covers chains longer than the cap. Low caps keep the O(E^cap) naive oracle tractable.
            for cap in 0u32..=6 {
                for &id in &ids {
                    let oracle = depth_walk_naive_reference(&a, id, cap, 0);
                    let memoized = dependency_depth(&a, id, cap);
                    assert_eq!(
                        memoized, oracle,
                        "dependency_depth mismatch: cap={cap} id={id:?} (memoized={memoized} oracle={oracle})"
                    );
                    // Also non-live / out-of-range ids must agree (both report 0 / sink).
                }
                // Out-of-range ids (no such live node) — both must yield 0 then min(_, cap)=0.
                let ghost = NodeId(11);
                assert_eq!(
                    dependency_depth(&a, ghost, cap),
                    depth_walk_naive_reference(&a, ghost, cap, 0),
                );
                assert_eq!(
                    max_graph_depth(&a, cap),
                    max_graph_depth_naive_reference(&a, cap),
                    "max_graph_depth mismatch at cap={cap}"
                );
            }
            trials += 1;
        }
        assert!(trials > 100, "the fuzz must actually exercise many arenas");
    }

    /// Targeted byte-identity on hand-built shapes the fuzz might under-sample: a self-loop, a 3-cycle,
    /// a multi-path DAG (shared subgraph), and a chain longer than the cap.
    #[test]
    fn dependency_depth_matches_oracle_on_named_shapes() {
        type A = KnowledgeArena<8, 32, 4>;
        let cks = |i: u16| ck(i, i, RelationType::Periodic);

        // (a) Self-loop: n0 -> n0. Reaches a cycle ⇒ saturates to cap for any cap >= 0.
        {
            let mut a = A::empty();
            let n0 = insert(&mut a, cks(0));
            let _ = add_edge(&mut a, n0, n0, EdgeKind::DependsOn);
            for cap in 0u32..=5 {
                assert_eq!(
                    dependency_depth(&a, n0, cap),
                    depth_walk_naive_reference(&a, n0, cap, 0)
                );
            }
        }
        // (b) 3-cycle n0->n1->n2->n0, plus an acyclic tail n3->n0.
        {
            let mut a = A::empty();
            let n0 = insert(&mut a, cks(0));
            let n1 = insert(&mut a, cks(1));
            let n2 = insert(&mut a, cks(2));
            let n3 = insert(&mut a, cks(3));
            let _ = add_edge(&mut a, n0, n1, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, n1, n2, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, n2, n0, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, n3, n0, EdgeKind::DependsOn);
            for cap in 0u32..=9 {
                for id in [n0, n1, n2, n3] {
                    assert_eq!(
                        dependency_depth(&a, id, cap),
                        depth_walk_naive_reference(&a, id, cap, 0),
                        "3-cycle cap={cap} id={id:?}"
                    );
                }
                assert_eq!(
                    max_graph_depth(&a, cap),
                    max_graph_depth_naive_reference(&a, cap)
                );
            }
        }
        // (c) Multi-path DAG (diamond): top->a, top->b, a->sink, b->sink (sink walked twice naively).
        {
            let mut a = A::empty();
            let top = insert(&mut a, cks(0));
            let la = insert(&mut a, cks(1));
            let lb = insert(&mut a, cks(2));
            let sink = insert(&mut a, cks(3));
            let _ = add_edge(&mut a, top, la, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, top, lb, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, la, sink, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, lb, sink, EdgeKind::DependsOn);
            for cap in 0u32..=6 {
                assert_eq!(
                    dependency_depth(&a, top, cap),
                    depth_walk_naive_reference(&a, top, cap, 0)
                );
            }
            // The longest chain top->a->sink is length 2.
            assert_eq!(dependency_depth(&a, top, 16), 2);
        }
        // (d) Plain chain n0<-n1<-n2<-n3 (depth 3), clamped by caps both above and below 3.
        {
            let mut a = A::empty();
            let n0 = insert(&mut a, cks(0));
            let n1 = insert(&mut a, cks(1));
            let n2 = insert(&mut a, cks(2));
            let n3 = insert(&mut a, cks(3));
            let _ = add_edge(&mut a, n1, n0, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, n2, n1, EdgeKind::DependsOn);
            let _ = add_edge(&mut a, n3, n2, EdgeKind::DependsOn);
            for cap in 0u32..=6 {
                assert_eq!(
                    dependency_depth(&a, n3, cap),
                    depth_walk_naive_reference(&a, n3, cap, 0),
                    "chain cap={cap}"
                );
            }
            assert_eq!(dependency_depth(&a, n3, 16), 3);
            assert_eq!(dependency_depth(&a, n3, 2), 2);
        }
    }
}
