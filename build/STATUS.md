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
- **Decisions/Learnings:** D-001..D-025 · L01..L24 (append-only).
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired; coverage+mutation reachable.
- **M3 task graph (decomposed, D-026):** `P15-CRATE-SCAFFOLD` → `P15-LEDGER-CORE` → `P15-STUBS`
  → `P15-DRIVER` → `P15-SOLVER` → `P15-HARNESS`. New crates `crates/feasibility` (`ages-feasibility`
  lib) + `harness/feasibility` (tests). Verdict enum `Feasible | DidNotConverge | EmptyRegion`
  makes AC-P15-02 structural. LiveDof (ConstantsTable levers) vs FrozenDof (engine consts, P5 hand-off).
- **Milestone tooling:** cargo-deny / llvm-cov / mutants installing in a detached background chain
  (fresh container had none); needed only at M3 milestone-completion. Re-verify before gating.
- **Wave A `P15-CRATE-SCAFFOLD` = DONE** (critic CLEAN; 2 MINORs fixed: rustfmt mod-reorder L26 +
  missing per-crate clippy header L25). Both crates scaffolded, workspace wired, 518 tests green.
- **Exit status:** M3 Wave A done. **NEXT-ACTION:** dispatch Wave B = `P15-LEDGER-CORE` (DoF/Constraint/
  Band/ScalarSource data model + hand-transcribed P1-PLAN §5 71-DoF seed; owns crates/feasibility/src/ledger.rs;
  AC-P1-06), run CRITIC LOOP, then `P15-STUBS`.
