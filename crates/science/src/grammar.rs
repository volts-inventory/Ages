//! Relation grammar (M4/P2, DECISIONS D-031) — PRE-DECLARED doc-only stub (P2-SCHEMA).
//!
//! Owns the qualitative relation grammar: the closed set of relation TYPES (a content-key component,
//! [`ages_world::RelationType`]), the legal arities (bounded by `ages_constants::GrowthCaps::arity_cap`),
//! and the construction of well-formed [`ages_world::ContentKey`] tuples `(sense, phenomenon,
//! relation-type)`. It names KINDS, never true values (anti-omniscience). The grammar logic lands in
//! the P2-GRAMMAR task (Wave 1); this scaffold carries NO logic.
