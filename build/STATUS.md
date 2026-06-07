# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M5 = P3 (Belief / Civilizations / Technology / Knowledge).** Pause D-034 LIFTED on user
  go-ahead (D-038); standing D-025 run-to-completion resumed. M0 done · M1 (P0) PR#4 · M2 (P1) PR#5 · M3 (P1.5)
  PR#6 · M4 (P2) PR#7 merged (`997b9eb`). Now building M5.
- **M5 task graph (D-039, 11 tasks):** `P3-SCHEMA` → `P3-CIV-LIFE-MORTALITY` → `P3-LIFE-AMEND` →
  {`P3-BELIEF` ∥ `P3-TECH`, `P3-CIV`, `P3-KNOWLEDGE`} → {`P3-ANTICHAIN-ORACLE`, `P3-DETERMINISM-HARNESS` ∥
  `P3-CONSERVE-HARNESS`} → `P3-INTEGRATION`. Engines register-ids 9/10/11/12 (D-033; Record reserved 13).
  AC-P3-01..05. Plan in build/M5-PLAN.md.
- **M5 progress: 7/11 done. ALL FOUR P3 ENGINES COMPLETE** — Wave 0 SCHEMA ✓ · Wave 1 CIV-LIFE-MORTALITY+LIFE-AMEND ✓ (AC-P3-01) · Wave 2 BELIEF(9)+TECH(11) ✓ · Wave 2b CIV(10)+KNOWLEDGE(12) ✓. All critic rounds CLEAN. Key decisions: D-040 (single-writer-per-PROCESS, shared legs OK) + D-041 (AC-P3-02 = R2 exclusion-clause; succession made content-deterministic; co-located trade is per-cell permutation-INVARIANT). lib.rs exports for belief/tech/knowledge WIRED (dead_code seams removed); engines 246/0, workspace builds. L45-L51 compounded.

- **NEXT-ACTION:** open **M5 Wave 3 (verification harness arms)** — dispatch IN PARALLEL (disjoint files across harness crates): `P3-ANTICHAIN-ORACLE` (owns harness/oracle/{src/antichain.rs,tests/p3_antichain.rs} — AC-P3-03/04 road-incomparability antichain, ≥k clusters, k≥k_floor symbolic per OQ-3, built against planted sets first for non-vacuity), `P3-DETERMINISM-HARNESS` (owns harness/determinism/tests/p3_multi_civ.rs — AC-P3-02 multi-civ determinism end-to-end), `P3-CONSERVE-HARNESS` (owns harness/conservation/tests/p3_closure.rs — AC-P3-01 + all P3-engine conserved closure under a full set). Each builds an EngineSet from the now-exported engine_set() fns. Then **Wave 4 `P3-INTEGRATION`** (owns harness/determinism/tests/p3_engine_set.rs, harness/conservation/tests/p3_integration_closure.rs, crates/engines/src/lib.rs — the live engines-1..12 smoke + final full-set registration). Then M5 milestone-completion gates (CODEMAP, full suite, mutation scoped to ages-engines P3, runtime smoke, LEARNINGS dedup, AUDIT loop).

- **SPEED POLICY (D, user 2026-06-04):** per-wave tests = changed crate(s); FULL workspace at milestone. ONE round of
  parallel fresh critics scaled to risk (2 logic/contract, 1 scaffold/doc); inline-resolve MINOR/NIT + re-gate = CLEAN;
  fresh re-review round ONLY on round-1 BLOCKER/MAJOR. One in_progress commit per WAVE. Trust in-turn green gates.
- **Build signing:** unsigned commits (empty ssh signing key in container; commit.gpgsign=false). Author/committer
  correct; GitHub confers "Verified" at merge. Not fixable locally — do NOT re-diagnose.
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired. cargo-deny / llvm-cov / cargo-mutants installed
  (milestone gates reachable; re-verify before gating).
- **Deferred to P5:** F-M3-1/2 (band tightenings), F-M4-1 (engine-7 live derived-channel reinjection), D-036
  (CLI default-set advance / full-chain wiring), OQ-3 (`N_foundations`/`k_floor` census calibration).
- **Decisions thru D-039 · Learnings thru L45 (append-only).**
- **Phase model:** P0(M1✓) → P1(M2✓) → P1.5(M3✓) → P2(M4✓) → **P3(M5 ← HERE)** → P4(M6) → P5(M7).
