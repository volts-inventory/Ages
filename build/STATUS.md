# STATUS — snapshot (overwritten each checkpoint)

- **Milestone:** **M3 = P1.5 feasibility track — OPENING (planning).** M0 done · M1 (P0 substrate)
  done & merged (PR #4) · M2 (P1 lower-half) done & merged (PR #5, HEAD de5a6ff). **D-023 pause LIFTED
  by user go-ahead (D-025); run-to-completion resumed, per-milestone PR+merge cadence.**
- **Phase model:** P0 substrate (M1 ✓) → P1 lower-half (M2 ✓) → **P1.5 feasibility (M3 ← HERE)** →
  P2 minds+science (M4) → P3 social (M5) → P4 tellings (M6) → P5 calibration (M7).
- **Resume verification (this session, reconciled against code — not just status files):**
  `origin/main...HEAD` = 0/0 (tree == merged P1); `cargo build --workspace` clean; `cargo test
  --workspace` = **517 pass / 0 fail**; clippy `-D warnings` clean; `fmt --check` clean.
- **M3 scope (P1.5):** reduced grid + real P1 engines + crude P2/P3 stubs + abstract late-gate
  stand-ins; produce the constraint-vs-DoF feasibility ledger (**AC-P1-06**) and PROVE the feasible
  region is non-empty on the full constraint vector. Consumes the per-engine DoF/constraint metadata
  seeded by P1-FEASIBILITY-SEED. Currently a single `M3-PLACEHOLDER` (deferred) to be DECOMPOSED.
- **Task counts:** done 30 / 35 (M1 18, M2 12); deferred 5 (M3-M7 placeholders). M3 about to be
  decomposed into a real dependency-ordered task graph.
- **Decisions/Learnings:** D-001..D-027 · L01..L28 (append-only). **Build signing:** this container has an
  empty (0-byte) ssh signing key + no private key → commits are unsigned (sig:N); set commit.gpgsign=false.
  Author/committer ARE correct (Claude <noreply@anthropic.com>); GitHub confers "Verified" at merge (server-signed),
  as it did for P1. Not fixable locally — do NOT re-diagnose each session.
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired; coverage+mutation reachable. cargo-deny 0.19.8 /
  llvm-cov 0.8.7 / mutants 27.1.0 INSTALLED (M3 gates reachable).
- **M3 task graph (decomposed, D-026):** `P15-CRATE-SCAFFOLD` → `P15-LEDGER-CORE` → `P15-STUBS`
  → `P15-DRIVER` → `P15-SOLVER` → `P15-HARNESS`. New crates `crates/feasibility` (`ages-feasibility`
  lib) + `harness/feasibility` (tests). Verdict enum `Feasible | DidNotConverge | EmptyRegion`
  makes AC-P15-02 structural. LiveDof (ConstantsTable levers) vs FrozenDof (engine consts, P5 hand-off).
- **Milestone tooling:** cargo-deny / llvm-cov / mutants installing in a detached background chain
  (fresh container had none); needed only at M3 milestone-completion. Re-verify before gating.
- **Wave A `P15-CRATE-SCAFFOLD` = DONE** (critic CLEAN; L25/L26). **Wave B `P15-LEDGER-CORE` = DONE**
  (data model + 71-DoF seed + 18 constraints; round 1: 1 MAJOR + 5 MINOR + 3 NIT across 2 fresh critics,
  fixer resolved all incl. +Phosphorus +Population arm-balance, greenhouse-`r` deferred D-027; round 2 CLEAN;
  coverage 99.76% on ledger.rs, 551 tests). M3 tasks done 2/6.
- **Wave C `P15-STUBS ∥ P15-DRIVER` = DONE** (parallel; round 1: EX-SCHED MAJOR-1 → D-028 actuation strategy
  [only run-epoch n_sub + stub k_* actuatable; engines hardcode consts]; driver-fix wave + round-2 CLEAN). M3
  tasks done **4/6**. 580 tests, coverage 99.5%+.
- **SPEED POLICY (user request, 2026-06-04):** faster-without-losing-coverage — (1) per-wave tests = changed
  crate(s) only, FULL workspace suite at milestone boundary; (2) ONE round of parallel fresh critics per wave,
  inline-resolve MINOR/NIT + re-run objective gates = CLEAN, fresh re-review round ONLY on a round-1 BLOCKER/MAJOR;
  (3) critic count scaled to risk (2 for logic/contract, 1 for scaffold/doc); (4) one in_progress commit per WAVE
  not per task; (5) trust in-turn gate results, don't re-run a just-green gate. Fresh-eyes + objective gates +
  milestone mutation/audit UNCHANGED.
- **Wave D `P15-SOLVER` = DONE** (clean round; + in-loop D-029 arm-balance→closure reframe; AC-P15-01 Feasible on
  full 23-constraint vector, AC-P15-02 empty/converge proven, adversarial critic CLEAN). M3 tasks done **5/6**.
- **Exit status:** M3 Wave D done, clean round. **NEXT-ACTION:** dispatch FINAL M3 task `P15-HARNESS` (owns
  harness/feasibility/{src,tests}; seed biosphere via testonly dev-dep; end-to-end AC-P15-01 Feasible-with-margin +
  AC-P15-02 synthetic empty/converge + AC-P1-06 ledger-produced + determinism re-run). Then M3 MILESTONE GATES:
  regenerate CODEMAP, FULL workspace suite, mutation (scoped to feasibility), runtime smoke, LEARNINGS dedup
  (L01-L33 long), fresh-eyes AUDIT loop, PR+merge. SUPERSEDED-NEXT was: dispatch Wave D = `P15-SOLVER`
  (build full constraint vector p1_seed⧺stubs=23; realize candidates by BRANCHING on actuation
  [LiveTableField→perturb table; LiveStubParam→write stub_params]; deterministic coordinate-descent over the
  ACTIVE lever set {run-epoch n_sub + 5 stub k_*}; `Verdict::{Feasible|DidNotConverge|EmptyRegion}`; AC-P15-01/02)
  — then `P15-HARNESS` (seed biosphere via testonly dev-dep; AC-P15-01 Feasible-with-margin + AC-P15-02 synthetic
  empty/non-converge), then M3 milestone gates (mutation + smoke + audit) + LEARNINGS dedup + PR/merge. Then
  `P15-HARNESS`, then M3 milestone-completion (mutation/smoke/audit) + PR+merge.
