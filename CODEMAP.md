# CODEMAP — Ages

A map of the workspace as of **Milestone 2 (P1 — the lower-half engines 1–6 + the seven-arm
multi-rate harness) COMPLETE**. Ages is a deterministic, qualitative, terminal-only, no-LLM
planetary-scale simulation across deep time. P0 built the foundation (per-build bit-determinism,
type-enforced conservation, multi-rate scheduling); P1 adds the real lower-half physics —
Star/Interior/Climate/Geology(deep+surface)/Life — running under the scheduler with end-to-end
conservation closure across the multi-rate run, positivity-admissibility step-shrink, regime range
smoke (tectonic fork / runaway / snowball), and endogenous microbial boom-bust. The upper-half
engines (7–12), calibration/census (P5), and the TUI feed/render enrichment (P4) are not yet built
(see `build/DECISIONS.md` D-001, honest-scope; AC-P1-06 feasibility ledger deferred to M3, classifier
thermal split + render-state enrichment deferred to P4 per D-024).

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
| **world** | SoA `WorldState` + bounded arenas + the run `Header`; per-invariant reservoir registry; `Event`/`StepError`. | `Header` (`reproduce_key` = draw-schema+constants-fp+build-fp; `render_key` = feed version); `WorldState` (PRIVATE per-invariant reservoir arrays incl. `nutrient`/`lineage_population` and the conserved-arm registry — D-011/D-015 — mutated only via `Reservoirs` through the scoped `with_reservoirs`: `transfer_cells`/`transfer_population`/`transfer_arm`/`accrue_deferred`/`commit_deferred`, the last persisting a verbatim-`f64` deferred ledger D-019); read-only views `conserved_arm_magnitudes`/`conserved_arm_value`; committed classifier fields `activity`/`catastrophe_open`/`tectonic_mode`/`climate_mode`/`heat_flux`/`dynamo_state` (D-016); `FixedCap` arenas; `Event`/`Keyframe`/`CommittedEpochClass`/`BeatKind`; `StepError`. `seed_lineage_population` is `#[cfg(testonly)]` (D-010). |
| **schedule** | Pure scheduler: epoch classifier (hysteresis), step-size policy, intra-macro-step nesting, flux/boundary admissibility. | `EpochClass` (5); `classify`/`classify_aggregates`/`committed_aggregates`; `plan_step`/`plan_step_with_boundary`/`plan_step_with_boundaries`/`plan_step_with_fluxes`/`canonical_boundary_order`/`Schedule`; `MacroStepPlan`/`SubStepPlan`/`RateTier`/`BoundaryRequest`; `From<EpochClass> for CommittedEpochClass` (no-wildcard guard). |
| **engine** | The pure `step()` kernel host + the frozen `Engine` trait (ARCHITECTURE §3.7). | `Engine` (`const ID:u8`, `const RATE`, `advance(&self, ctx: &StepCtx, …)` D-014, `propose_fluxes` D-021 default-empty); `StepCtx`/`RunCtx` (`from_header`/`step_ctx`, no absolute-t); `step`/`step_with`/`EngineSet`/`register`/`proposed_fluxes`/`EngineSetError`; `Reservoirs` (re-export); `RateClass` (Slow/Intermediate/Fast); runs the tiered macro-step nesting (Slow once at macro-start, then per fine sub-step Intermediate→Fast ascending ID) + per-invariant post-transition closure check. |
| **engines** | The real lower-half engine set (IDs 1–6) + the P0 placeholder. | `StarEngine`(1,Slow) · `InteriorEngine`(2,Slow) · `ClimateEngine`(3,Intermediate) · `GeologyDeepEngine`(4,Slow-commit) · `GeologySurfaceEngine`(5,Intermediate, sole biological-flux writer D-020) · `LifeEngine`(6,Fast, Population-only); `full_life_set()` assembles all six in canonical ID order. `PlaceholderEngine` + `engine_set`/`engine_set_from_header` retained (test helper). |
| **record** | Event/keyframe emission policy (sparse — NF-4). | `EmissionContext::emit_transition` (keyframe-at-cadence then beats/…), `emit_run_end`/`emit_run_aborted`; `keyframe_due`/`KEYFRAME_CADENCE`; `CommittedTransition`/`StepSignals`; `abort_cause_of`. |
| **classifier** | Pure record → outcome-class reader (record-only view). | `OutcomeClass` (Dead/Frozen/Boiled/Microbial); `classify_record`/`classify_keyframe`. Life axis complete; thermal split (Frozen/Boiled) deferred to P4 per D-024 (needs feed render-state to carry `climate_mode`). |
| **edge** | The ONLY I/O crate: NDJSON writer + FP-owning kernel thread + panic net. | `FeedWriter` (header leads, events in emit order); `run_to_writer` (spawns the FP thread, `catch_unwind` → `RunAborted(PanicUnwind)`, bounded-channel backpressure); `EventSink`/`EmitClosed`; projection DTOs. serde confined here (D-003). |
| **cli** | The `ages` binary (integrator). | `ages run --seed [--cells] [--out]` / `reproduce <record>` / `render <record>`; lib: `run_to_bytes`, `reproduce_record`, `render_record`, `run_cli`. `run` now drives the real `full_life_set()` (NIT-2); emits `RenderState::default()` until P4 feed enrichment (D-024). `--cells` capped at `MAX_CELLS=131_072` (NF-7). |

## Harnesses (`harness/`) — the blocking determinism/conservation gates

| Harness | AC | Proves |
|---------|----|--------|
| **determinism/tests/golden_seed.rs** | AC-P0-01 | same seed → byte-identical record (run twice + reproduce-from-header); different-seeds discriminator. |
| **determinism/tests/rng_independence.rs** | AC-P0-04 | coordinate-RNG perturbation independence (vs a stateful-PRNG counterexample). |
| **determinism/tests/thread_count.rs** | AC-P0-05 | reduction is thread-count invariant on real threads (`canonical_combine`) vs a naive-sum counterexample; record byte-stability. |
| **conservation** | AC-P0-02 | placeholder paired flux closes (+ integer exact); unpaired-mutation-fails control; admissibility-shrink seed. |
| **conservation/tests/full_run_acceptance.rs** | AC-P1-01..04 | full real `full_life_set` run: conservation closes across the lower-half multi-rate run (coarse==fine on conserved sums, NF-2); positivity-admissibility shrink (climate stiff-term 02a, integrated-mortality 02b); depletion-terminal routing preserving the signed sum (02c); floor-conflict canonical ordering (02d); regime range smoke (snowball/tectonic-Episodic/runaway); endogenous boom-bust. Each arm has a non-vacuity discriminator. |
| **multirate** (seed) + **multirate/tests/mr_harness.rs** | AC-P0-03 · AC-MR-00/0a/0b/0c/0d/0e/0f/01 | reproducible schedule + anti-chatter hysteresis; closed-form sub-step invariance (Euler discriminator); λ→0 cancellation; adversarial admissibility audit (real classifier); coupled Lie-Trotter first-order; **geology cross-rate commit bit-identical (`to_bits`) to the fine accumulator (AC-MR-0d)**; thread-count invariance on real threads; cycle-average (synthetic; full-Life attractor deferred to P5); coarse==fine quiescent / refuse-coarse active. |
| **determinism/tests/full_set_golden.rs** | AC-P1-05 | full real set 12-macro-step golden: same seed → byte-identical `to_bits()` record; different-seed discriminator (harness-local serializer; CLI feed projection lands in P4). |
| **oracle** | (P2 seed) | oracle-harness skeleton. |

## State & process ledgers (`build/`)
- **SPEC.md** — 52 testable acceptance criteria + the P0 sub-smoke + data models.
- **ARCHITECTURE.md** — frozen P0 + P1 (§4) interface contracts + quality bars.
- **P1-PLAN.md** — P1 wave/task graph, engine→ID→tier→reservoir→AC table, substrate amendments, risk register + honest-scope deferrals, and §5 DoF/constraint feasibility-ledger seed (input to AC-P1-06 / M3).
- **BACKLOG.json** — task graph (M1 = 18/18 done; M2/P1 = 12/12 done; M3–M7 placeholders).
- **DECISIONS.md** — D-001..D-024 (append-only).
- **LEARNINGS.md** — L01..L24 (append-only).
- **REVIEW.md / STATUS.md / PROGRESS.md** — critic findings + status ledgers.

## Quality gates (DECISIONS D-004/D-005; enforced in `.github/workflows/ci.yml`)
`cargo fmt --check` · `cargo clippy --workspace --all-targets -D warnings` · `cargo test --workspace`
· `cargo deny check` · `cargo llvm-cov` (≥90% kernel line coverage) · `cargo mutants` (≥80% on the
conservation/determinism core). Toolchain pinned to 1.94.1 (`rust-toolchain.toml`); FP-determinism
rustflags in `.cargo/config.toml`. Every crate: `#![forbid(unsafe_code)]` (except the one scoped MXCSR
block in `numerics::fpenv`) + `#![deny(clippy::unwrap_used, expect_used, panic, todo)]`.
