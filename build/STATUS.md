# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M5 = P3 (Belief / Civilizations / Technology / Knowledge).** Pause D-034 LIFTED on user
  go-ahead (D-038); standing D-025 run-to-completion resumed. M0 done · M1 (P0) PR#4 · M2 (P1) PR#5 · M3 (P1.5)
  PR#6 · M4 (P2) PR#7 merged (`997b9eb`). Now building M5.
- **M5 task graph (D-039, 11 tasks):** `P3-SCHEMA` → `P3-CIV-LIFE-MORTALITY` → `P3-LIFE-AMEND` →
  {`P3-BELIEF` ∥ `P3-TECH`, `P3-CIV`, `P3-KNOWLEDGE`} → {`P3-ANTICHAIN-ORACLE`, `P3-DETERMINISM-HARNESS` ∥
  `P3-CONSERVE-HARNESS`} → `P3-INTEGRATION`. Engines register-ids 9/10/11/12 (D-033; Record reserved 13).
  AC-P3-01..05. Plan in build/M5-PLAN.md.
- **M5 progress: 3/11 done. Wave 0 `P3-SCHEMA` ✓ · Wave 1 `P3-CIV-LIFE-MORTALITY` ✓ + `P3-LIFE-AMEND` ✓ →
  AC-P3-01 DELIVERED end-to-end** (Civ writes per-cell `social_mortality` carrier → Life folds it into its ONE
  mortality field + `transfer_population` → Population closes to ε_tol; private death ledger structurally impossible;
  Civ proposes the social flux for admissibility, Life moves it, no double-count; Life id6 reads `prev` before Civ
  id10 writes → deterministic one-Fast-firing lag). All waves CLEAN (1b had a round-1 MAJOR test-gap → fixed
  tests-only + fresh re-review CLEAN). L45-L48 compounded. Gates: build/clippy/fmt green · engines 174/0 · world 56/0.
- **NEXT-ACTION:** open **M5 Wave 2 = the four engines.** Dispatch **`P3-BELIEF` ∥ `P3-TECH` IN PARALLEL** (disjoint
  files `belief.rs` / `technology.rs`; register ids 9 / 11). They must NOT edit `crates/engines/src/lib.rs` (collision
  hazard — module already declared by P3-SCHEMA so in-file tests run; orchestrator serializes the pub-use exports /
  P3-INTEGRATION wires final registration). Then serial `P3-CIV` (extends `civilizations.rs` with influence/trade/
  collapse/succession — AC-P3-02 multi-civ determinism; the mortality contract is already landed) and serial
  `P3-KNOWLEDGE` (after P3-BELIEF; inheritance/myth — AC-P3-05 myth→worldview). Engines interact via WorldState arenas,
  NOT direct imports, so the parallel pair is truly file-disjoint. Then Wave 3 (oracle+harness) → Wave 4 (integration).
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
