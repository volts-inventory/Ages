//! Bounded generate-and-select search (M4/P2, DECISIONS D-031) — PRE-DECLARED doc-only stub (P2-SCHEMA).
//!
//! Owns the bounded generate-and-select hypothesis search: coordinate-addressed candidate generation
//! (deterministic via `ages-numerics`, NF-1 / AC-P2-11), the per-step working set bounded by
//! `ages_constants::GrowthCaps::candidates_per_step`, and selection / scoring against the gated
//! qualitative evidence. Every search dimension is type-capped so combinatorial blowup is uncompilable
//! (NF-3); the rotation cursor is a content-key position, never an array index. The search logic lands
//! in the P2-SEARCH task (Wave 3); this scaffold carries NO logic.
