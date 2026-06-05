//! Knowledge-graph operations (M4/P2, DECISIONS D-031) — PRE-DECLARED doc-only stub (P2-SCHEMA).
//!
//! Owns the knowledge-graph operations over the bounded [`ages_world::KnowledgeArena`]: inserting /
//! evicting hypothesis nodes, adding dependency [`ages_world::Edge`]s ([`ages_world::EdgeKind`]),
//! the antichain / dependency-DAG layering bounded by `ages_constants::GrowthCaps::graph_depth_cap`,
//! and consensus / anomaly detection over confirmed nodes. Refs are integer ids, never pointers; the
//! depth is type-bounded so an unbounded walk is uncompilable (NF-3). The graph logic lands in the
//! P2-KGRAPH task (Wave 2); this scaffold carries NO logic.
