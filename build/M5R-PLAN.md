# M5R-PLAN — P3 fidelity residuals (D-047, D-048#4, D-049) — branch claude/p3-fidelity-residuals

See D-050 (directive) + D-051 (OQ rulings). Both substantive residuals are LOWER-risk than feared.

## D-049 — drop Life's redundant inert self-damp (in flight)
In-engine cleanup (life.rs): remove the inert `band_down` edge-damp (self-damping lives in Belief, L59); replace the tautological test. Tripwire: determinism/conservation goldens MUST stay byte-identical (proves the damp was inert) — else STOP.

## D-047 — Technology capability from bound CHANNELS (ENGINE-ONLY, no schema change)
**Finding:** `Node::Live.content_key = {sense: SenseId(u16), phenomenon: PhenomenonId(u16), relation: RelationType}` (arena.rs) already carries channel identity; current `capability_bit(form,depth)`/`form_arm(form)` ignore sense/phenomenon.
**Do:** re-key `capability_bit` + `form_arm` off `(sense, phenomenon, form, depth_band)` via module-scope integer reduction (OQ-1(a) — no fingerprint move). Two civs confirming relations on DIFFERENT channels → DIFFERENT capability bits/arms even at same form+depth (strengthens AC-P3-03 from form-keyed to channel-content-keyed). Public `capability_bit_of` signature gains channel → update the `harness/oracle` p3_antichain ensemble to vary `(sense,phenomenon)` + re-key (lockstep).
**Invariants:** back-action unchanged (paired transfer_arm, D-040); `conserved_arm_magnitudes()` byte-identical (D-044); NF-1 (integer over u16 ids, no HashMap/transcendental); AC-P3-04 teeth (grammar-symmetry tooth3 untouched; tooth4 minimal-foundational also records channel). Files: technology.rs + harness/oracle/tests/p3_antichain.rs.

## D-048#4 — Influence flux on the REAL 2-D grid (StepCtx grid-neighbor exposure)
**Reuse:** `ages-grid::Grid::neighbors(cell) -> &[u32]` (frozen, canonical role order, pure fn of n_cells).
**Interface (OQ-2):** ages-engine deps on ages-grid; `StepCtx<'g>` carries `grid: &'g Grid`; Engine method sigs UNCHANGED (grid inside the existing &StepCtx). Host builds Grid once from `header.grid`, lends `&grid` through `RunCtx::step_ctx`/`step_with`/`fire_tier`/`EngineSlot` + every cli/harness ctx-builder (the lifetime ripple; only civilizations.rs USES it).
**Rewrite:** `gradient_flux`/`advance_influence_field` flux over `grid.neighbors(c)` (ascending cell, then stable neighbor order) + the existing home trade-route link, PRESERVING: D-044 total-preservation (debit==credit per move, headroom-bounded, no new arm, byte-identical conserved arms); AC-P3-02 R2 (canonical order over real neighbors, read-old/write-new, no HashMap/draw); no-uphill/half-gradient-cap/sequential-buffer retained.
**Determinism (OQ-3/OQ-4):** no stored golden to re-bless (only in-test expected-value updates: chain→grid frontier assertions + a grid-vs-chain non-vacuity discriminator). L64 carve = doc-only (equivariance class unchanged); re-verify AC-P3-02 permutation + co-located tests pass. Files: crates/engine/src/lib.rs + crates/engines/src/civilizations.rs (+ ages-engine Cargo + ctx-builder call sites).

## Order: D-049 → D-047 → D-048#4 (SERIAL, shared ages-engines crate). Then full re-gate (cargo test --workspace + mutation on changed fns) + FOCUSED re-audit of F-M5-2 + F-M5-3/AC-P3-02.
