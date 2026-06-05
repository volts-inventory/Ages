//! Content-key total ordering (M4/P2, DECISIONS D-031) — PRE-DECLARED doc-only stub (P2-SCHEMA).
//!
//! Owns the TOTAL ORDER over [`ages_world::ContentKey`] tuples that every science operation iterates
//! by — the determinism backbone (NF-1 / AC-P2-08): candidate generation, eviction, and the rotation
//! cursor are all expressed as positions in this content-key order, NEVER as array indices (so a
//! relocation of a node slot does not perturb the trajectory). The ordering logic lands in the
//! P2-GRAMMAR task (Wave 1); this scaffold carries NO logic.
