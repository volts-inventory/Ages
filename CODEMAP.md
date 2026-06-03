# CODEMAP — Ages

A map of the workspace as of **Milestone 1 (P0 — the determinism/conservation substrate) COMPLETE**.
Ages is a deterministic, qualitative, terminal-only, no-LLM planetary-scale simulation across deep
time. P0 builds the foundation every engine sits on: per-build bit-determinism, type-enforced
conservation, and multi-rate scheduling. P1–P5 (the 12 engines, calibration, the TUI) are not yet
built (see `build/DECISIONS.md` D-001, honest-scope).

## Dependency DAG (acyclic — ARCHITECTURE §7)

```
constants ─┬─► numerics ─┐
           ├─► grid      ├─► conserve ─► world ─┬─► schedule ─► engine ─► engines
           └─────────────┘                      ├─► record
                                                 └─► (engine,record,classifier) ─► edge ─► cli
classifier ◄─ record/world          (cli also uses: schedule, constants, engines, classifier)
```
Rule: `world` cannot depend on `schedule` (cycle) — it carries a world-local `CommittedEpochClass`
mirror, and the canonical `From<EpochClass>` bridge lives in `schedule` as an exhaustive no-wildcard
match (a compile-time sync guard).

## Crates (`crates/`)

| Crate | Role | Key public surface |
|-------|------|--------------------|
| **constants** | The single versioned, fingerprinted constants table the header hashes (D-007). | `ConstantsTable::provisional()`, `constants_content_fingerprint()` (FNV-1a over canonical bytes), `GrowthCaps`, `N_EPOCHS`, `partition_count`, `step_floor`. |
| **numerics** | Determinism kernel: coordinate RNG, canonical reduction, closed-form accumulator, FP env. | `DrawAddr`/`draw_u64`/`draw_unit` (coordinate-addressed, stateless RNG); `canonical_sum`/`canonical_combine`/`canonical_partitions`/`canonical_subtree_sum`/`canonical_sum_int` (fixed-shape pairwise tree, partition-invariant); `accumulate` (expm1, not Euler); `epsilon_tolerance`; `enter_kernel_fp_env()` (per-thread MXCSR). |
| **grid** | Equal-area zonal-banded cell grid + neighbor topology. | `Grid::new/n_cells/area/neighbors`; `MAX_CELLS` (64M topological). |
| **conserve** | Type-enforced conservation: the ONLY way to move a conserved quantity. | `Stock`/`StockInt` (private fields; `genesis()` production ctor); **`transfer`/`transfer_int`** (sole paired-debit/credit mutator); `assert_closure`/`assert_closure_int` (read-only, ε_tol, never clamps); `admissible`/`Admissibility`/`Flux`/`depletion_plan`; `Invariant`/`ArmId`. |
| **world** | SoA `WorldState` + bounded arenas + the run `Header`; `Event`/`StepError`. | `Header` (`reproduce_key` = draw-schema+constants-fp+build-fp; `render_key` = feed version); `WorldState` (PRIVATE `nutrient`/`lineage_population` reservoir arrays — D-011 — mutated only via `Reservoirs::transfer_cells`/`transfer_population` through the scoped `with_reservoirs`); `FixedCap` arenas; `Event`/`Keyframe`/`CommittedEpochClass`/`BeatKind`; `StepError`. |
| **schedule** | Pure scheduler: epoch classifier (hysteresis), step-size policy, intra-macro-step nesting. | `EpochClass` (5); `classify`/`classify_aggregates`/`committed_aggregates`; `plan_step`/`plan_step_with_boundary`/`Schedule`; `MacroStepPlan`/`SubStepPlan`/`RateTier`; `From<EpochClass> for CommittedEpochClass` (no-wildcard guard). |
| **engine** | The pure `step()` kernel host + the frozen `Engine` trait (ARCHITECTURE §3.7). | `Engine` (`const ID:u8`, `const RATE`, `advance`); `step`/`step_with`/`EngineSet`/`register`/`EngineSetError`; `Reservoirs` (re-export); `RateClass`; runs the macro-step nesting + post-transition closure check. |
| **engines** | The P0 placeholder engine (one paired flux/step). | `PlaceholderEngine` (`new`/`from_header`); `engine_set`/`engine_set_from_header`. |
| **record** | Event/keyframe emission policy (sparse — NF-4). | `EmissionContext::emit_transition` (keyframe-at-cadence then beats/…), `emit_run_end`/`emit_run_aborted`; `keyframe_due`/`KEYFRAME_CADENCE`; `CommittedTransition`/`StepSignals`; `abort_cause_of`. |
| **classifier** | Pure record → outcome-class reader (record-only view). | `OutcomeClass` (Dead/Frozen/Boiled/Microbial); `classify_record`/`classify_keyframe`. Life axis complete; thermal split P1-deferred. |
| **edge** | The ONLY I/O crate: NDJSON writer + FP-owning kernel thread + panic net. | `FeedWriter` (header leads, events in emit order); `run_to_writer` (spawns the FP thread, `catch_unwind` → `RunAborted(PanicUnwind)`, bounded-channel backpressure); `EventSink`/`EmitClosed`; projection DTOs. serde confined here (D-003). |
| **cli** | The `ages` binary (integrator). | `ages run --seed [--cells] [--out]` / `reproduce <record>` / `render <record>`; lib: `run_to_bytes`, `reproduce_record`, `render_record`, `run_cli`. `--cells` capped at `MAX_CELLS=131_072` (NF-7). |

## Harnesses (`harness/`) — the blocking determinism/conservation gates

| Harness | AC | Proves |
|---------|----|--------|
| **determinism/tests/golden_seed.rs** | AC-P0-01 | same seed → byte-identical record (run twice + reproduce-from-header); different-seeds discriminator. |
| **determinism/tests/rng_independence.rs** | AC-P0-04 | coordinate-RNG perturbation independence (vs a stateful-PRNG counterexample). |
| **determinism/tests/thread_count.rs** | AC-P0-05 | reduction is thread-count invariant on real threads (`canonical_combine`) vs a naive-sum counterexample; record byte-stability. |
| **conservation** | AC-P0-02 | placeholder paired flux closes (+ integer exact); unpaired-mutation-fails control; admissibility-shrink seed (AC-P1-02). |
| **multirate** | AC-P0-03 + AC-MR-01 seed | reproducible schedule + anti-chatter hysteresis; coarse==fine quiescent / refuse-coarse active. |
| **oracle** | (P2 seed) | oracle-harness skeleton. |

## State & process ledgers (`build/`)
- **SPEC.md** — 52 testable acceptance criteria + the P0 sub-smoke + data models.
- **ARCHITECTURE.md** — frozen P0 interface contracts + quality bars.
- **BACKLOG.json** — task graph (M1 = 18/18 done; M2–M7 placeholders).
- **DECISIONS.md** — D-001..D-013 (append-only).
- **LEARNINGS.md** — L01..L23 (append-only).
- **REVIEW.md / STATUS.md / PROGRESS.md** — critic findings + status ledgers.

## Quality gates (DECISIONS D-004/D-005; enforced in `.github/workflows/ci.yml`)
`cargo fmt --check` · `cargo clippy --workspace --all-targets -D warnings` · `cargo test --workspace`
· `cargo deny check` · `cargo llvm-cov` (≥90% kernel line coverage) · `cargo mutants` (≥80% on the
conservation/determinism core). Toolchain pinned to 1.94.1 (`rust-toolchain.toml`); FP-determinism
rustflags in `.cargo/config.toml`. Every crate: `#![forbid(unsafe_code)]` (except the one scoped MXCSR
block in `numerics::fpenv`) + `#![deny(clippy::unwrap_used, expect_used, panic, todo)]`.
