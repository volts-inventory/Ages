# STATUS — snapshot (overwritten each checkpoint)

- **Milestone:** M0 (intake/setup) **DONE** → **M1 = P0 determinism substrate OPEN** (build loop starting)
- **Phase model:** P0 substrate → P1 lower-half → P1.5 feasibility → P2 minds+science → P3 social →
  P4 tellings → P5 calibration
- **M0 artifacts:** SPEC.md (52 ACs) · ARCHITECTURE.md (frozen P0 contracts + quality bars) ·
  EXPERTS.md (18) · BACKLOG.json (M1=18 tasks) · DECISIONS D-001..D-008 · LEARNINGS L01..L08
- **Workspace:** 16 crates scaffolded; gates GREEN (build / clippy -D warnings / fmt --check /
  cargo deny); `.cargo/config.toml` FP rustflags wired.
- **M1 task counts:** pending 18 · in_progress 0 · done 0 · quarantined 0
- **Next wave:** Wave 0 = `P0-CONST` → Wave 1 = `P0-NUM-RNG ∥ P0-GRID` → … (10 waves; critical path
  CONST→RNG→REDUCE→CONSERVE→WORLD→ENGINE-HOST→PLACEHOLDER→EDGE→CLI→GOLDEN/THREADCOUNT)
- **Last commit:** M0 close — workspace scaffold + tooling green + planning artifacts
- **Toolchain:** Rust 1.94.1; cargo-deny/llvm-cov/mutants installed; coverage+mutation reachable
- **Exit status:** NOT MET — M1 build beginning. Honest scope per DECISIONS D-001.
