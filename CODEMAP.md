# CODEMAP — Ages

A map of the workspace as of **Milestone 3 (P1.5 — the constraint-vs-DoF feasibility ledger + the
deterministic build-time solver) COMPLETE**. Ages is a deterministic, qualitative, terminal-only,
no-LLM planetary-scale simulation across deep time. P0 built the foundation (per-build bit-determinism,
type-enforced conservation, multi-rate scheduling); P1 added the real lower-half physics
(Star/Interior/Climate/Geology(deep+surface)/Life) running under the scheduler with end-to-end
conservation closure; P1.5 (M3) adds the feasibility track — a PRODUCED, inspectable
degree-of-freedom-vs-constraint ledger over the 71-DoF P1 seed plus crude P2/P3 stub stand-ins, a
reduced-grid driver that runs the REAL engine set at build time, and a deterministic coordinate-descent
solver that answers the buildability question with a structural `Feasible | DidNotConverge |
EmptyRegion` verdict (AC-P1-06 / AC-P15-01 / AC-P15-02). The upper-half engines (7–12), calibration/
census (P5), and the TUI feed/render enrichment (P4) are not yet built (see `build/DECISIONS.md` D-001,
honest-scope; classifier thermal split + render-state enrichment deferred to P4 per D-024; the P5
calibration/census track reuses this same ledger + solver per D-026).

## Dependency DAG (acyclic — ARCHITECTURE §7)

```
constants ─┬─► numerics ─┐
           ├─► grid      ├─► conserve ─► world ─┬─► schedule ─► engine ─► engines ─► feasibility (LEAF)
           └─────────────┘                      ├─► record
                                                 └─► (engine,record,classifier) ─► edge ─► cli
classifier ◄─ record/world          (cli also uses: schedule, constants, engines, classifier)
```
Rule: `world` cannot depend on `schedule` (cycle) — it carries a world-local `CommittedEpochClass`
mirror, and the canonical `From<EpochClass>` bridge lives in `schedule` as an exhaustive no-wildcard
match (a compile-time sync guard). `ages-feasibility` (M3) is a pure LEAF consumer (D-026): it depends
DOWN on constants/numerics/world/schedule/engine/engines and **nothing depends on it**, so it cannot
perturb the DAG. It does NOT depend on `cli`/`edge`/`record`/`classifier` — it drives the kernel
directly via `engine::step_with`.

## Crates (`crates/`)

| Crate | Role | Key public surface |
|-------|------|--------------------|
| **constants** | The single versioned, fingerprinted constants table the header hashes (D-007). | `ConstantsTable::provisional()`, `constants_content_fingerprint()` (FNV-1a over canonical bytes), `GrowthCaps`, `N_EPOCHS`, `partition_count`, `step_floor`; fields `gate_bands`/`prior_spread`/`lambda`/`epsilon_depletion`/`step_floor`/`n_sub`/`hysteresis_widths`/`caps`/`n_cells_default` (the §5.0 substrate levers the feasibility solver perturbs). |
| **numerics** | Determinism kernel: coordinate RNG, canonical reduction, closed-form accumulator, FP env. | `DrawAddr`/`draw_u64`/`draw_unit` (coordinate-addressed, stateless RNG); `canonical_sum`/`canonical_combine`/`canonical_partitions`/`canonical_subtree_sum`/`canonical_sum_int` (fixed-shape pairwise tree, partition-invariant); `accumulate` (expm1, not Euler); `epsilon_tolerance`; `enter_kernel_fp_env()` (per-thread MXCSR). |
| **grid** | Equal-area zonal-banded cell grid + neighbor topology. | `Grid::new/n_cells/area/neighbors`; `MAX_CELLS` (64M topological). |
| **conserve** | Type-enforced conservation: the ONLY way to move a conserved quantity. | `Stock`/`StockInt` (private fields; `genesis()` production ctor); **`transfer`/`transfer_int`** (sole paired-debit/credit mutator); `assert_closure`/`assert_closure_int` (read-only, ε_tol, never clamps); `admissible`/`Admissibility`/`Flux`/`depletion_plan`; `Invariant`/`ArmId`. |
| **world** | SoA `WorldState` + bounded arenas + the run `Header`; per-invariant reservoir registry; `Event`/`StepError`. | `Header` (`Header::new`; `reproduce_key` = draw-schema+constants-fp+build-fp; `render_key` = feed version); `WorldState` (`with_dims`/`from_header`; PRIVATE per-invariant reservoir arrays incl. `nutrient`/`lineage_population` and the conserved-arm registry — D-011/D-015 — mutated only via `Reservoirs` through scoped `with_reservoirs`: `transfer_cells`/`transfer_population`/`transfer_arm`/`accrue_deferred`/`commit_deferred`, the last persisting a verbatim-`f64` deferred ledger D-019); read-only views `conserved_arm_magnitudes`/`conserved_arm_value`/`energy_arms`/`carbon_arms`/`redox_arms`/`nutrient`/`lineage_population`; committed classifier fields `activity`/`catastrophe_open`/`tectonic_mode`/`climate_mode`/`heat_flux`/`dynamo_state`/`surface_temp`/`radiation_dose` (D-016); `FixedCap` arenas; `Event`/`Keyframe`/`CommittedEpochClass`/`BeatKind`; `SpeciesId`/`TectonicMode`/`ClimateMode`; `StepError`. `seed_lineage_population` is `#[cfg(testonly)]` (D-010 — the AC-P0-06 genesis-seed firewall). |
| **schedule** | Pure scheduler: epoch classifier (hysteresis), step-size policy, intra-macro-step nesting, flux/boundary admissibility. | `EpochClass` (5); `classify`/`classify_aggregates`/`committed_aggregates`; `plan_step`/`plan_step_with_boundary`/`plan_step_with_boundaries`/`plan_step_with_fluxes`/`canonical_boundary_order`/`Schedule`; `MacroStepPlan`/`SubStepPlan`/`RateTier`/`BoundaryRequest`; `From<EpochClass> for CommittedEpochClass` (no-wildcard guard). |
| **engine** | The pure `step()` kernel host + the frozen `Engine` trait (ARCHITECTURE §3.7). | `Engine` (`const ID:u8`, `const RATE`, `advance(&self, ctx: &StepCtx, …)` D-014, `propose_fluxes` D-021 default-empty); `StepCtx`/`RunCtx` (`from_header`/`step_ctx`, no absolute-t); `step`/`step_with`/`EngineSet`/`register`/`proposed_fluxes`/`EngineSetError`; `Reservoirs` (re-export); `RateClass` (Slow/Intermediate/Fast); runs the tiered macro-step nesting (Slow once at macro-start, then per fine sub-step Intermediate→Fast ascending ID) + per-invariant post-transition closure check. |
| **engines** | The real lower-half engine set (IDs 1–6) + the P0 placeholder. | `StarEngine`(1,Slow) · `InteriorEngine`(2,Slow) · `ClimateEngine`(3,Intermediate) · `GeologyDeepEngine`(4,Slow-commit) · `GeologySurfaceEngine`(5,Intermediate, sole biological-flux writer D-020) · `LifeEngine`(6,Fast, Population-only); `full_life_set()` assembles all six in canonical ID order. `PlaceholderEngine` + `engine_set`/`engine_set_from_header` retained (test helper). |
| **record** | Event/keyframe emission policy (sparse — NF-4). | `EmissionContext::emit_transition` (keyframe-at-cadence then beats/…), `emit_run_end`/`emit_run_aborted`; `keyframe_due`/`KEYFRAME_CADENCE`; `CommittedTransition`/`StepSignals`; `abort_cause_of`. |
| **classifier** | Pure record → outcome-class reader (record-only view). | `OutcomeClass` (Dead/Frozen/Boiled/Microbial); `classify_record`/`classify_keyframe`. Life axis complete; thermal split (Frozen/Boiled) deferred to P4 per D-024 (needs feed render-state to carry `climate_mode`). |
| **edge** | The ONLY I/O crate: NDJSON writer + FP-owning kernel thread + panic net. | `FeedWriter` (header leads, events in emit order); `run_to_writer` (spawns the FP thread, `catch_unwind` → `RunAborted(PanicUnwind)`, bounded-channel backpressure); `EventSink`/`EmitClosed`; projection DTOs. serde confined here (D-003). |
| **cli** | The `ages` binary (integrator). | `ages run --seed [--cells] [--out]` / `reproduce <record>` / `render <record>`; lib: `run_to_bytes`, `reproduce_record`, `render_record`, `run_cli`. `run` drives the real `full_life_set()` (NIT-2); emits `RenderState::default()` until P4 feed enrichment (D-024). `--cells` capped at `MAX_CELLS=131_072` (NF-7). |
| **feasibility** (M3) | `ages-feasibility` — the P1.5 constraint-vs-DoF feasibility ledger + the deterministic build-time solver (D-026). A REUSABLE lib (not a harness — P5 calibration consumes the same ledger + solver), a pure LEAF consumer of the kernel + engine set. Four modules below. | `ledger` · `stubs` · `driver` · `solver` (see Feasibility modules). |

### Feasibility modules (`crates/feasibility/src/` — M3)

| Module | Role | Key public surface |
|--------|------|--------------------|
| **ledger.rs** | The reusable, deterministic constraint-vs-DoF bookkeeping (P15-LEDGER-CORE). The honesty split (D-026/D-001): only genuine `ConstantsTable` fields are solver-actuatable; engine module-scope consts are encoded but frozen. | `Dof`(`id`/`owner`/`provisional_value`/`search_bounds`/`actuation`) · `Owner`(7: Substrate/Star/Interior/Climate/GeologyDeep/GeologySurface/Life) · `Actuation`{`LiveTableField(TableField)`\|`LiveStubParam{index}`\|`SourceConst`} (`is_live`/`table_field`/`stub_param_index`) · `TableField`/`CapField` (`read`/`perturbed` — the pure constants perturbation the solver applies) · `Band`{`Center{center,half_width,sense}`\|`Floor{min}`}/`BandSense`{TwoSided/AtLeast/AtMost} (`contains`/`is_satisfied` MEMBERSHIP, `violation_magnitude` DESCENT OBJECTIVE, `signed_residual` DIAGNOSTIC-only) · `ScalarSource` (named pure readers: mode fractions, tectonic occupancy, `Activity`, `CatastropheRate`, the 9 `*ArmSum` closure readers, `MinLineagePopulation`, `BoomBustAmplitude`, `QuiescentSpan`, + 5 stub readers — `evaluate`/`arm_magnitude`/`invariant`) · `ScalarInput`(`state` + `population_trace`/`activity_trace`/`stub_params`/`conservation_residual` carriers; `from_state`) · `Constraint`(`deciding_scalar`+`band`; `scalar`/`residual`/`violation_magnitude`/`is_satisfied`) · `Ledger`{`dofs`,`constraints`} (`p1_seed`/`live_dofs`/`dump` — AC-P1-06 inspectable artifact). Seeds: `p1_seed_dofs` (the 71-DoF P1 §5 seed = 8 substrate + 12 Star + 9 Interior + 17 Climate + 5 Geology-deep + 10 Geology-surface + 10 Life; the 8 substrate rows the ONLY `LiveTableField` levers) and `p1_seed_constraints` (reachability/catastrophe/boom-bust/depletion + the 9 conserved-arm-balance CLOSURE constraints per D-029 — `center 0 ± CONSERVATION_CLOSURE_TOL`, graded against the driver's signed per-invariant closure residual, NOT Σ\|arms\| magnitude which is deferred to P5). |
| **stubs.rs** | The 5 crude P2/P3 + abstract late-gate STUB stand-ins — explicitly NOT real engines (D-001); each contributes ONE live `k_*` lever + ONE constraint on its own band/coordinate (P15-STUBS). The sigmoid/cluster-count MATH lives here (the `ScalarSource` enum variants live in `ledger`). | `StubParam`{Mind=0/Science=1/Intelligence=2/Road=3/Straddle=4} (`index`) · `stub_param_count`()=5 · reader fns `mind_reachability`/`science_discovery`/`intelligence_rarity`/`road_antichain_clusters`/`per_path_parity_straddle` (pure functions of a committed reduced-grid aggregate × the lever `input.stub_params[index]`) · `stub_dofs` (5 `LiveStubParam` levers, `STUB:k_*` ids) · `stub_constraints` (5 — sigmoid floors, rarity/cluster floors, the two-sided parity straddle). |
| **driver.rs** | The deterministic reduced-grid runner (P15-DRIVER): builds a real `Header` from a candidate `ConstantsTable`+seed, drives the REAL `full_life_set` through `engine::step_with` on a SMALL grid (`REDUCED_N_CELLS=8`) for `MACRO_TICK_BUDGET=48` macro ticks, RE-CLASSIFYING the epoch each tick via the production `classify` (D-028 item 2(a)). Pure fn of `(constants, seed)` — inherits NF-1 from the kernel. | `run_reduced(constants,seed)` (genesis-zero wrapper) · `run_reduced_from_state(initial,constants,seed)` (the injection entry point the harness seeds a biosphere through) · `reduced_header(constants,seed)` (shared header, grid clamped to `REDUCED_N_CELLS`, full table still fingerprinted) · `ReducedOutcome`{`state`,`population_trace`(LIVE-cohort boom-bust observable),`activity_trace`,`conservation_residual`(signed per-invariant net `final−initial`, D-029)} · `DriverError`{`EngineSet`\|`Step`} (failures-as-values, NF-7). |
| **solver.rs** | The deterministic build-time coordinate-descent solver (P15-SOLVER): searches a fixed non-random lattice over the ACTIVE live levers and reports a structural verdict. Determines the active set by an EMPIRICAL liveness probe (the 7 inert substrate levers drop out automatically; only run-epoch `n_sub` + the 5 stub `k_*` move the residual vector — D-028 item 1) and CACHES the expensive engine run keyed by the perturbed-table fingerprint (re-runs engines only on a `LiveTableField` change; reuses the cached `ReducedOutcome` when only `LiveStubParam`s change). | `Verdict`{`Feasible(Assignment)`\|`DidNotConverge{iterations}`\|`EmptyRegion{offending_constraint,attainable,band}`} (the empty-vs-converge distinction is the ENUM, AC-P15-02 / AC-P5-06) · `Assignment`{`table_fields`,`stub_params`} (re-realizable by an independent evaluator) · `full_ledger`() (`p1_seed_dofs ⧺ stub_dofs` + `p1_seed_constraints ⧺ stub_constraints`) · `solve(ledger,initial,seed)` (caller supplies the — possibly `testonly`-seeded — initial `WorldState`; the library never seeds). Versioned consts `LATTICE_RESOLUTION=5`, `ITERATION_BUDGET=16`. |

## Harnesses (`harness/`) — the blocking determinism/conservation/feasibility gates

| Harness | AC | Proves |
|---------|----|--------|
| **determinism/tests/golden_seed.rs** | AC-P0-01 | same seed → byte-identical record (run twice + reproduce-from-header); different-seeds discriminator. |
| **determinism/tests/rng_independence.rs** | AC-P0-04 | coordinate-RNG perturbation independence (vs a stateful-PRNG counterexample). |
| **determinism/tests/thread_count.rs** | AC-P0-05 | reduction is thread-count invariant on real threads (`canonical_combine`) vs a naive-sum counterexample; record byte-stability. |
| **conservation** | AC-P0-02 | placeholder paired flux closes (+ integer exact); unpaired-mutation-fails control; admissibility-shrink seed. |
| **conservation/tests/full_run_acceptance.rs** | AC-P1-01..04 | full real `full_life_set` run: conservation closes across the lower-half multi-rate run (coarse==fine on conserved sums, NF-2); positivity-admissibility shrink (climate stiff-term 02a, integrated-mortality 02b); depletion-terminal routing preserving the signed sum (02c); floor-conflict canonical ordering (02d); regime range smoke (snowball/tectonic-Episodic/runaway); endogenous boom-bust. Each arm has a non-vacuity discriminator. |
| **multirate** (seed) + **multirate/tests/mr_harness.rs** | AC-P0-03 · AC-MR-00/0a/0b/0c/0d/0e/0f/01 | reproducible schedule + anti-chatter hysteresis; closed-form sub-step invariance (Euler discriminator); λ→0 cancellation; adversarial admissibility audit (real classifier); coupled Lie-Trotter first-order; **geology cross-rate commit bit-identical (`to_bits`) to the fine accumulator (AC-MR-0d)**; thread-count invariance on real threads; cycle-average (synthetic; full-Life attractor deferred to P5); coarse==fine quiescent / refuse-coarse active. |
| **determinism/tests/full_set_golden.rs** | AC-P1-05 | full real set 12-macro-step golden: same seed → byte-identical `to_bits()` record; different-seed discriminator (harness-local serializer; CLI feed projection lands in P4). |
| **feasibility/tests/ac_p1_06.rs** (M3) | AC-P1-06 | the constraint-vs-DoF feasibility LEDGER is PRODUCED + inspectable: `full_ledger()` builds; DoF set is exactly 71 P1 seed + 5 stub levers; every constraint carries a deciding scalar + band; `Ledger::dump()` renders a non-empty human-readable string. |
| **feasibility/tests/ac_p15_01.rs** (M3) | AC-P15-01 | the FULL constraint vector's feasible region is NON-EMPTY on a SEEDED biosphere, NON-VACUOUSLY: `solve(&full_ledger(), &seeded, seed)` → `Feasible(a)`, then an INDEPENDENT evaluator re-realizes `a` (perturbed table + stub params), re-runs the engine via `run_reduced_from_state`, and re-checks every `Constraint::is_satisfied` without trusting the solver's verdict (margin where the lever is actuatable). |
| **feasibility/tests/ac_p15_02.rs** (M3) | AC-P15-02 | distinguishes feasible-region-EMPTY (a design fault) from DID-NOT-converge (a search limit) via synthetic public-API `Ledger`s: an out-of-attainable-interval band → `EmptyRegion{…}` (widening to cover flips it to `Feasible`); two jointly-impossible-but-individually-attainable bands on one lever → `DidNotConverge` (a single wide band reaches `Feasible`). |
| **feasibility/tests/determinism.rs** (M3) | AC-P0-01 analogue + §7 smoke | `solve` twice on field-identical inputs ⇒ field-equal `Verdict`+`Assignment`; `run_reduced`/`run_reduced_from_state` complete and are byte-identical across two runs (the driver inherits NF-1 from the kernel). `tests/common/mod.rs` supplies the `testonly`-seeded `seeded_biosphere` / `genesis_state` fixtures. |
| **oracle** | (P2 seed) | oracle-harness skeleton (reserved for M4 P2 known-law worlds). |

## State & process ledgers (`build/`)
- **SPEC.md** — testable acceptance criteria (incl. AC-P1-06 / AC-P15-01/02) + the P0 sub-smoke + data models.
- **ARCHITECTURE.md** — frozen P0 + P1 (§4) interface contracts + quality bars + module boundaries (§2 directory layout).
- **P1-PLAN.md** — P1 wave/task graph, engine→ID→tier→reservoir→AC table, substrate amendments, risk register + honest-scope deferrals, and §5 DoF/constraint feasibility-ledger seed (the hand-transcribed input `ages-feasibility::ledger` consumes for M3).
- **BACKLOG.json** — task graph (M1 = 18/18 done; M2/P1 = 12/12 done; M3/P1.5 feasibility track done; M4–M7 placeholders).
- **DECISIONS.md** — D-001..D-029 (append-only); M3 decisions: **D-026** (feasibility crate layout — a reusable lib LEAF, not a harness), **D-027** (greenhouse-`r`/scheduler-shrink axes deliberately NOT ledger constraints), **D-028** (actuation reality: engines read constants only via the `Schedule`, so only run-epoch `n_sub` + stub `k_*` are actuatable; per-tick epoch re-classification; biosphere injection entry point), **D-029** (arm-balance = conservation CLOSURE residual, not Σ\|arms\| magnitude; absolute-magnitude bands deferred to P5).
- **LEARNINGS.md** — L01..L34 (append-only).
- **REVIEW.md / STATUS.md / PROGRESS.md** — critic findings + status ledgers.

## Quality gates (DECISIONS D-004/D-005; enforced in `.github/workflows/ci.yml`)
`cargo fmt --check` · `cargo clippy --workspace --all-targets -D warnings` · `cargo test --workspace`
· `cargo deny check` · `cargo llvm-cov` (≥90% kernel line coverage) · `cargo mutants` (≥80% on the
conservation/determinism core). Toolchain pinned to 1.94.1 (`rust-toolchain.toml`); FP-determinism
rustflags in `.cargo/config.toml`. Every crate: `#![forbid(unsafe_code)]` (except the one scoped MXCSR
block in `numerics::fpenv`) + `#![deny(clippy::unwrap_used, expect_used, panic, todo)]` (including the
new `ages-feasibility` lib). The `ages-world/testonly` seeder stays a DEV-dependency of the feasibility
harness only — the production `ages-cli` tree never gains `testonly` (the AC-P0-06 firewall, verified by
`cargo tree -p ages-cli -e features | grep -c testonly == 0`, L18/L32).
