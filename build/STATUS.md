# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M5 = P3 (Belief / Civilizations / Technology / Knowledge).** Pause D-034 LIFTED on user
  go-ahead (D-038); standing D-025 run-to-completion resumed. M0 done · M1 (P0) PR#4 · M2 (P1) PR#5 · M3 (P1.5)
  PR#6 · M4 (P2) PR#7 merged (`997b9eb`). Now building M5.
- **M5 task graph (D-039, 11 tasks):** `P3-SCHEMA` → `P3-CIV-LIFE-MORTALITY` → `P3-LIFE-AMEND` →
  {`P3-BELIEF` ∥ `P3-TECH`, `P3-CIV`, `P3-KNOWLEDGE`} → {`P3-ANTICHAIN-ORACLE`, `P3-DETERMINISM-HARNESS` ∥
  `P3-CONSERVE-HARNESS`} → `P3-INTEGRATION`. Engines register-ids 9/10/11/12 (D-033; Record reserved 13).
  AC-P3-01..05. Plan in build/M5-PLAN.md.
- **M5 progress: 1/11 done.** **Wave 0 `P3-SCHEMA` = DONE** (shared substrate: per-(cell,civ) belief/tech/
  inheritance SoA + per-civ civ_state + per-cell `social_mortality` AC-P3-01 carrier; constants schema v2→3,
  byte-len 238→262; FigureState growth; engine stubs 9-12; ZERO new conserved arm — private death ledger
  structurally unavailable). Round 1: 2 fresh critics → 0 BLOCKER/MAJOR/MINOR, 1 NIT (doc prose) inline-fixed →
  CLEAN. Gates: build/clippy/fmt green · `cargo test --workspace` 815/0. L45 compounded.
- **NEXT-ACTION:** open **M5 Wave 1 = `P3-CIV-LIFE-MORTALITY`** (serial; owns `crates/engines/src/civilizations.rs`;
  lands the AC-P3-01 social-mortality NAMED-TERM contract — Civ routes social deaths into the per-cell
  `social_mortality` carrier, NO private ledger; influence/trade ride existing `transfer_arm`). On its CLEAN round,
  dispatch `P3-LIFE-AMEND` (serial; owns ONLY `crates/engines/src/life.rs`; Life READS + integrates the named terms
  through its single mortality field; AC-P1-01 stays green). Then Wave 2 engines.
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
