# DECISIONS — append-only

Each entry: ID, date, decider (orchestrator | decision-agent | panel), question, resolution,
rationale. Panel entries record proposer/critic/judge.

## D-001 — Build sequencing & honest scope (orchestrator)
**Q:** The design docs specify a P0→P5 staff-level system (12 engines, calibration over large seed
ensembles, the science engine the docs themselves flag as "borderline-fatal"). How is "build the
entire application" pursued in a one-shot autonomous run?
**R:** Execute the orchestration **for real, foundation-first (compounding)**, milestone = phase.
Deliver each phase complete-working-tested-verified through the full plan→build→critic→audit
machinery, committing at every checkpoint. **Milestone 1 = P0 (determinism substrate)** — the
foundation every engine sits on and where the spec's hardest invariants (bit-determinism,
conservation closure, multi-rate scheduling) live. Proceed into P1+ as far as genuinely
verifiable. Report **honest status per milestone** (what is done-and-verified vs remaining); never
declare EXIT for phases not actually built and passing their gates.
**Rationale:** Truthful reporting + compounding. P0 is dependency-light and fully achievable; it
de-risks everything above it.

## D-002 — Language / runtime: Rust (orchestrator; doc-mandated)
**R:** Rust (edition 2021, pinned toolchain 1.94.1). **Not a discretionary choice** — build-plan
§1.1 selects it explicitly from the spec's hard constraints (per-build FP determinism, no-GC,
type-enforceable conservation, coordinate RNG). Honored as-is; no panel needed.

## D-003 — Dependency posture: minimal, std-first for the kernel (orchestrator)
**R:** The P0/P1 kernel (numerics/RNG, grid, conservation, scheduler, record value) is built on
**std only** — the coordinate RNG is a hand-rolled counter/hash (better determinism control than any
crate), conservation/grid/scheduler are pure arithmetic, the record is a plain typed value. External
crates are admitted only with clear justification and only at the layer that needs them
(e.g. NDJSON serialization at the edge, a TUI crate at P4). Dev-deps for testing (proptest) are
admissible. Rationale: the spec wants a self-contained binary with pinned math; fewer deps = smaller
FP-determinism + security surface and a cleaner `cargo-deny` ledger.

## D-004 — Quality-gate tooling (orchestrator)
**R:** lint/static = `cargo clippy -- -D warnings` + `cargo fmt --check` (pre-installed). Security
/license/advisory = `cargo deny` (install in bootstrap). Coverage = `cargo llvm-cov` (install;
fallback = raw `-C instrument-coverage` + `llvm-profdata`/`llvm-cov`, both present). Mutation =
`cargo mutants` (install). If a tool genuinely cannot be installed, substitute the best available
mechanism and record the substitution here rather than dropping the gate.

## D-005 — Quality bars (orchestrator; ratified in ARCHITECTURE.md)
**R (initial, may be tightened by the Architect):** line coverage ≥ 90% on kernel crates;
mutation score ≥ 80% on changed code per milestone; `clippy -D warnings` clean; `cargo deny` clean;
zero conservation/determinism test failures. The determinism & conservation harnesses are
**blocking** gates, not advisory.
