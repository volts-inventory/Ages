//! Engine 9 (conceptual) / REGISTER `const ID = 10` — the **Civilizations** engine (Fast tier), M5/P3,
//! BACKLOG `P3-CIV`, M5-PLAN §2, DECISIONS D-039. **STUB** (P3-SCHEMA pre-declaration only — the real
//! engine lands in Wave 2; this doc-only module is a valid compiling empty module so each Wave-2 engine
//! task edits ONLY its own file, LEARNINGS §D).
//!
//! Surplus-triggered influence flux; institutions / cohesion / complexity; trade-vs-war + realized
//! conservative cross-civ trade flux (paired `transfer_arm`, global sum closes); collapse (incl.
//! resource-exhaustion) + succession; figures-cast promotion (`PromotionDeferred` on a full cast).
//! Emits social-mortality NAMED TERMS through the per-cell `social_mortality` carrier into Life's
//! SINGLE `mortality` field + the conserved `transfer_population` sink (AC-P3-01 — NO private death
//! ledger). OWNS the influence / trade / social-mortality / displacement conserved moves (the FROZEN
//! single-writer arm-ownership map, `WorldState` doc / M5-PLAN §2). The multi-civ resolution is
//! invariant to nothing but the stable civ index + stable cell order (canonical order, NEVER
//! registration order — AC-P3-02). Writes the per-civ `civ_state` `SoA` + the figures cast.
