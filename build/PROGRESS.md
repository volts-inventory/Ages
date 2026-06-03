# PROGRESS — append-only narrative log

## M0 — Intake & setup
- Read all four design docs in full: `README.md`, `REQUIREMENTS.md`, `REQUIREMENTS-TUI.md`,
  `docs/architecture-build-plan.md`, `docs/engine-diagram.md`. The build-plan is itself a
  staff-level architecture doc (P0→P5, 12 engines, 4 foundation modules, full verification regime).
- Verified toolchain: Rust 1.94.1 + cargo (fetch works) + clippy + rustfmt; llvm-tools installed;
  coverage reachable; deny/llvm-cov/mutants installable. Environment is build-capable.
- Stack decision: Rust (doc-mandated, D-002). Sequencing/scope: foundation-first, milestone=phase,
  honest per-milestone reporting (D-001). Seeded `build/` ledgers (LEARNINGS, DECISIONS, STATUS).
- Next: author SPEC.md (testable acceptance criteria + smoke-test core path), then ARCHITECTURE.md
  (interface contracts + quality bars), EXPERTS.md, BACKLOG.json; then BOOTSTRAP the Rust workspace;
  then build M1=P0 through the critic loop.

## M1 / Wave 0 — P0-CONST done
- `ages-constants`: versioned table + deterministic FNV-1a content fingerprint + 7 bounded-growth caps; provisional values (D-006). Gates: build/clippy-Dwarn/fmt/15 tests/100%% cov/deny all green. Critic (fresh): CLEAN, 2 MINOR+1 NIT resolved inline (D-009). Accepted.
- Wave 1 opened: P0-NUM-RNG ∥ P0-GRID (disjoint crates, parallel).
