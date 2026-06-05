//! Engine 10 (conceptual) / REGISTER `const ID = 11` — the **Technology** engine (Fast tier), M5/P3,
//! BACKLOG `P3-TECH`, M5-PLAN §2, DECISIONS D-039. **STUB** (P3-SCHEMA pre-declaration only — the real
//! engine lands in Wave 2; this doc-only module is a valid compiling empty module so each Wave-2 engine
//! task edits ONLY its own file, LEARNINGS §D).
//!
//! Capability = subgraph × manipulator × resources (capability appears ONLY where the three coincide —
//! a world lacking a foundation takes a DIFFERENT road, AC-P3-03/04). Experiments (a small conserved
//! perturbation via paired `transfer_arm`); conservative back-action (draw-down / emissions / land-use
//! on the named resource arms Carbon / Redox / Volatile / Phosphorus — all paired, global sum closes).
//! OWNS the experiment / back-action conserved moves on the resource arms (the FROZEN single-writer
//! arm-ownership map, `WorldState` doc / M5-PLAN §2 — Tech is the SOLE WRITER of its back-action legs).
//! Reads `next.knowledge` (the confirmed subgraph via `ages_science::graph` live-node queries), minds
//! `manipulator_capability`, and the resource arms; writes the per-(cell, civ) `tech_capability` `SoA`.
