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
- **Exit status:** M3 Wave B done (clean round). **NEXT-ACTION:** dispatch Wave C = `P15-STUBS` ∥ `P15-DRIVER`
  IN PARALLEL (disjoint files stubs.rs / driver.rs; both consume the now-frozen accepted ledger.rs). NOTE: STUBS
  may make an ADDITIVE extension to `Actuation` in ledger.rs for stub k_* levers (a ConstantsTable field can't
  represent a stub param) — permitted, DRIVER doesn't touch ledger.rs so no collision. Then `P15-SOLVER`, then
  `P15-HARNESS`, then M3 milestone-completion (mutation/smoke/audit) + PR+merge.
