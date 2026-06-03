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

## D-006 — Open questions OQ-1..OQ-6, OQ-8 resolved (orchestrator)
Resolving the SPEC §8 open questions:
- **OQ-1 (CLI surface):** the canonical CLI follows REQUIREMENTS-TUI.md's C-* requirements
  (`ages run --seed --out`, reproduce from header, watch/live + replay/re-render via the documented
  flags). `ages render` in SPEC §7 is shorthand for the documented re-render/replay path; exact
  subcommand names finalized at the CLI task (P4-adjacent), not now.
- **OQ-2/OQ-5/OQ-8 (relation grammar, foundation module APIs, science primitives):** DEFER to spec —
  these are deliberately conceptual. SPEC/ARCH grade only the observable behaviors; concrete
  signatures are fixed at implementation and locked by the oracle harness (P2).
- **OQ-3/OQ-4/OQ-6 (`N_foundations`, census fractions/floors, λ/ε_depletion/step-floor/H/K/caps):**
  DEFER to a single **versioned constants table** module that the header fingerprints
  (constants-content hash). Provisional values are pinned in P0/P1 and frozen at P5 calibration.
  SPEC grades band/floor *membership* and the antichain property, never specific numbers.

## D-007 — Constants live in one versioned, fingerprinted table (orchestrator)
**R:** All run-determining numeric constants live in a single `constants` module serialized into the
header; the **constants-content fingerprint** is a hash over its canonical serialization (build-plan
§2.3). Changing a value perturbs trajectories but NOT the draw-schema or build identity (LEARNINGS
L06). This makes "header is the complete & only run-determining input" auditable.

## D-008 — Conserved-reservoir representation (orchestrator; Architect to finalize per-reservoir)
**Q (OQ-7):** integer/fixed-point (exact closure) vs f64 pairwise-tree for conserved reservoirs?
**R:** Build-plan §1.1 is the governing decision: **durable state is f64**, determinism scoped
per-build/platform/version, and full fixed-point durable state is **explicitly NOT adopted now**
(a documented future option). Therefore P0 adopts **f64 durable state + the canonical fixed-shape
`N_cells`-keyed pairwise-tree reduction** with the non-degenerate `ε_tol` closure assertion (§4.2).
The conservation layer is walled behind newtypes + the single `transfer` primitive so a later
fixed-point migration is **localized to the numerics layer** (§1.1), and §4.2/§5.2's integer/fixed-point
recommendation stands as that documented exactness upgrade. The **Architect** may adopt an exact
integer/fixed-point accumulator for a *specific* reservoir where it is cleanly representable (closure
then an equality), recording it in ARCHITECTURE.md interface contracts. Not irreversible → no panel.

## D-009 — Critic-loop efficiency rule for MINOR/NIT-only rounds (orchestrator)
**Q:** Must every round, even one whose fresh critic returns only MINOR/NIT findings on already-
gate-green code, spin a full fresh re-review round after the trivial fix?
**R:** No. When a fresh critic's round contains **no BLOCKER/MAJOR** findings, the orchestrator
resolves the MINOR/NIT items **inline** (trivial mechanical edits to the already-reviewed code +
state files — not new feature logic), **re-runs the deterministic objective gates** (build, clippy
-D warnings, fmt, tests+coverage) as the safety net, and records the findings+resolutions in
REVIEW.md. The round is then CLEAN. A **fresh re-review round with new critics is REQUIRED** whenever
a round contains a BLOCKER/MAJOR finding or a non-trivial/logic-bearing fix (those go to a fresh
fixer/Debugger and a new critic round, per the Critic Loop). This preserves fresh-eyes review where
it matters (substantive defects) without ceremony on polish, keeping the 18-task P0 loop tractable.
Rationale: the objective gates (100%-covered determinism/conservation tests) are a strong automated
backstop for trivial edits; fresh-eyes value is in catching the *pattern/substantive* defect, which
the first critic already did.

## D-010 — AC-P0-06 scope: MUTATION not CONSTRUCTION; genesis ctor is legitimate (orchestrator)
**Q:** P0-WORLD must build the initial `WorldState` (genesis reservoir values from the seed/header),
but P0-CONSERVE gated ALL `Stock` constructors behind the `testonly` feature, so `ages-world` enabled
`ages-conserve/testonly` to seed genesis stocks → the off-book constructor is now transitively in the
**production CLI binary**, re-opening the AC-P0-06 hole P0-CONSERVE closed.
**R:** AC-P0-06's real invariant (build-plan §1.1) is "**`transfer` is the only `pub` MUTATOR of a
committed stock; no off-book quantity change MID-RUN**." **Genesis construction** — world-init at t=0,
setting the header/seed-prior-determined initial reservoir values that become the conservation
BASELINE (the "before" of the first per-transition closure check) — is **legitimate and required**,
and is NOT an off-book mutation. P0-CONSERVE's critic over-extended "no off-book creation" to forbid
ALL construction, which is impossible (the world cannot be bootstrapped). **Resolution:** `ages-conserve`
exposes a PRODUCTION genesis constructor (`Stock::genesis(value)` / `StockInt::genesis`), used only at
world-init; **no production crate enables the `testonly` feature**. The compile_fail/trybuild AC-P0-06
proofs (no MUTATION route: no setter / `+=` / `DerefMut` / pub field) remain valid and sufficient — they
already prove the mutation invariant, which is the one that matters. Fix spans `ages-conserve` (add
genesis ctor) + `ages-world` (use it; drop the `testonly` dep). Not irreversible → no panel; this is a
spec-scope clarification grounded in build-plan §1.1's "only pub MUTATOR" wording.

## D-011 — Reservoir-array encapsulation: transfer-only at the WorldState level (orchestrator)
**Q:** The P0-WORLD critic noted `WorldState.nutrient: Vec<Stock>` (and `LineageSlot.population: Stock`)
are `pub` and `Stock: Copy`, so an engine with `&mut WorldState` can move/duplicate quantity off-book
by index-assignment (`ws.nutrient[i] = ws.nutrient[j]`) — bypassing `transfer`. The `Stock` TYPE's API
is intact (AC-P0-06 proven), but build-plan §1.1's SYSTEM guarantee ("an engine that tries to move
quantity by any other route genuinely does not compile") is only *conventional* at the array level.
**R:** This is a real gap in the §1.1 guarantee, but it is the **engine↔WorldState interface's**
responsibility and is best resolved where that interface is defined: **P0-ENGINE-HOST**. Make it a
**BLOCKING acceptance requirement for P0-ENGINE-HOST**: WorldState's conserved-reservoir cell arrays
must be **encapsulated** (not directly index-assignable `pub Vec<Stock>`); engines move quantity ONLY
via a `conserve::transfer`-mediated accessor (e.g. the engine's `advance()` receives reservoir cells
as `&mut Stock` pairs routed through `transfer`, or a `WorldState::transfer_cells(from,to,amount)`
method), so direct off-book cell mutation does NOT compile. The P0-WORLD schema may be amended by the
engine-host task to encapsulate those fields (single-owner crate; the change is additive to the access
API). Not a P0-WORLD blocker (the Header/arenas/Event/StepError schema is clean and accepted); tracked
here so the §1.1 guarantee is completed before any real engine moves quantity.

## D-012 — Scheduler outer/pre-shrink band → P1; exact positivity-landing API → follow-up (orchestrator)
**Q:** P0-SCHED docs overclaimed the SPEC's "outer/pre-shrink band" (a wider early-warning band that
pre-detects an approaching stiff crossing for early Δt shrink) as implemented — only anti-chatter
hysteresis is. Also `plan_step`'s positivity shrink (`WouldGoNegative`) halves rather than landing
exactly on the zero-boundary, because conserve's predicate exposes only `projected`.
**R:** (1) outer/pre-shrink band **DEFERRED to P1** — nothing to pre-detect in P0 (placeholder engine,
no tipping reservoirs), needs real tipping bands + a versioned outer-band-width constants field, and the
frozen `classify -> EpochClass` carries no "approaching" flag. P0 satisfies AC-P0-03 via anti-chatter
hysteresis (verified) + the explicit `boundary_dt` ceiling (known boundary lands on a step edge). Docs
corrected. (2) exact positivity landing = tracked follow-up: surface `current`+`rate` from conserve's
`WouldGoNegative` so plan_step lands `dt=current/|rate|` exactly (currently shrinks safely by halving).
Both P1-class; neither fails a P0 AC.

## D-013 — Phase-boundary PR + merge protocol (user directive, 2026-06-03)
**Q:** When does the branch get integrated to the default branch?
**R (user-directed):** At the END of each PHASE (P0 EXIT, then P1 EXIT, … P5 EXIT), the orchestrator
**creates a PR** from the working branch (`claude/expert-agents-code-review-wyT5F`) to the repo's default
branch **and MERGES it**. This is explicit, durable authorization to open AND merge PRs at phase
boundaries (it overrides the session default of "no PR unless asked"). A phase is EXITed only after its
milestone-completion gates pass (all tasks accepted, mutation/coverage bars met, runtime smoke green,
audit loop clean) — never merge a phase that has not passed its gates (D-001 honest scope). After merge,
continue the next phase on the same (or a fresh per-phase) branch.

## D-014 — `Engine::advance` gains `&StepCtx` (time-addressed draws) — P1 substrate amendment (plan-approved)
**Q:** P0's frozen `advance(&self, prev, next, arms, sched, evs)` passes no tick/sub-step, so the placeholder
HOLDS the seed and pins `macro_tick=0` — real engines can't make distinct time-addressed draws.
**R:** Amend the frozen `Engine::advance` to receive `&StepCtx { seed, draw_schema_version, macro_tick,
sub_step_coord, dt }` (the per-firing coordinate). `Schedule` is unchanged. The host (`step_with`) builds
`StepCtx` per tier-firing from the Header + the macro/sub-step it is driving. **StepCtx does NOT carry an
absolute `t`** (OQ-P1-A resolved): engines derive elapsed time from `macro_tick × dt` locally — a carried
`t += dt` accumulator would be order-sensitive/drifting, a determinism hazard. `StepCtx.sub_step_coord`
references `ages_numerics::SLOW_TIER_SENTINEL` (single source of truth). Single-owner change in
P1-SUBSTRATE-AMEND; ripples to `step`/`step_with`/`EngineSet`/the placeholder + tests (acknowledged, scoped
to that task). Genuinely necessary (plan-critic confirmed) — not a discretionary break of the §3.7 freeze.

## D-015 — `Reservoirs` → per-invariant registry; host runs `assert_closure` per invariant (P1)
**Q:** P0 wired the conserved handle + closure check to the single nutrient/Phosphorus arm; AC-P1-01 needs
EVERY invariant to close at all step sizes.
**R:** Generalize `Reservoirs` to a per-invariant registry exposing `transfer_arm(inv, from, to, amount)`
**layered on the REAL `Reservoirs::transfer_cells`** (NOT the stale §3.3 ArmId-handle form — see M1 below);
the host runs `assert_closure` per registered invariant after the committed transition. **D-011 + AC-P0-06
preserved**: reservoir arrays stay PRIVATE with a PRIVATE ctor and paired-`transfer`-only mutation; the
registry is a typed view, not a new off-book route (plan-critic confirmed no re-opening). Cross-tier shared
arms are fine-tier-owned (accrue over N_sub) with the slow tier committing the deferred paired transfer.

## D-016 — committed `activity`/`catastrophe_open`/`tectonic_mode`/`climate_mode` SoA fields (P1)
**R:** Add these committed render-determining fields to `WorldState`; un-stub `committed_aggregates` (P0
hardcodes activity=0.0/catastrophe_open=false). **GENESIS-defaulted in `with_dims`** (activity=0.0,
catastrophe_open=false, modes=baseline) so accepted P0 schedule/classify tests stay byte-identical (AC-P0-03
reproducibility preserved — plan-critic verified). Feeds AC-P1-03/04 + the deferred pre-shrink band (D-012).

## D-017 — `plan_step_with_boundaries` + canonical floor-conflict event ordering (P1, AC-P1-02d)
**R:** Extend the step policy to accept multiple imminent boundaries; at the step-floor the host emits the
declared depletion/boundary actions in a CANONICAL order (by arm kind, then cell, then civ) + a `Diagnostic`,
so a multi-arm floor conflict is deterministic (AC-P1-02d). Builds on the existing `admissible`/`depletion_plan`.

## D-018 — arm-ownership map frozen (single-writer); Geology dual-tier = TWO engine IDs; no new conservation primitive (P1)
**R:** (1) NO new `Invariant` variant or conservation primitive — every P1 arm maps to an existing variant;
`accumulate`/`admissible`/`depletion_plan`/coupling-CFL all exist; P1 only populates SoA arrays + registers
arms. (2) The per-engine arm-ownership map is FROZEN with a **single writer per arm** (AC-P0-06): Star seeds
genesis Energy but **Interior is the sole mover of the radiogenic-Energy arm**; Climate owns Volatile-escape;
Geology owns Carbon/Nitrogen/Redox/Phosphorus loop; Life owns Population (sole death sink). (3) **OQ-P1-B
resolved (CORRECTING the architect's draft "no contract change"):** the dual-tier Geology is **TWO distinct
`Engine` impls with TWO distinct engine IDs** (deep=Slow, surface=Intermediate) — the frozen `Engine` trait
has one `const ID`+`const RATE` and `EngineSet::register` rejects duplicate IDs, so one conceptual engine
cannot fire at two tiers under one impl. We do NOT amend `register` (that re-opens the registration-order
determinism footgun L21/the unique-ID guard); the 1..=12 budget has room. A shared logical geo-number may be
recorded in the keyframe for narrative cohesion only.

## D-019 — Deferred-commit ledger must persist in committed WorldState (cross-firing) — P1 (from P1-STAR critic)
**Q:** Wave-0's deferred-commit mechanism (`accrue_deferred`/`commit_deferred`) stores the accrual in the
SCOPE-LOCAL `Reservoirs`, which is dropped at the end of each tier firing's `with_reservoirs` scope. But the
staging engine (Star, Slow) and the committing engine (Interior, Slow) fire in SEPARATE `with_reservoirs`
scopes, so a staged amount does NOT survive between them — the AC-MR-0d cross-rate seam is not end-to-end.
**R:** The deferred ledger must PERSIST beyond a single `with_reservoirs` scope: move it into committed
`WorldState` (a private, transfer-mediated deferred ledger) so it survives across a macro-step's tier
firings — accrued by the staging engine, committed by the consuming engine with the stored `f64` transferred
VERBATIM (one binding both legs → bit-identical, AC-MR-0d). Resolved in **P1-INTERIOR** (the first consumer),
a single-owner substrate touch (`crates/world` + the `crates/engine` host's per-firing plumbing). P1-STAR is
correct as-is (it STAGES per D-018; the seam not yet being end-to-end is a substrate gap, not a Star defect).
NIT (P1-STAR, non-blocking, deferred): Star reuses the companion `DrawAddr` for both the tidal `draw_unit`
and the beat-label `draw_u64` (deterministic, different extraction fns — harmless); a distinct beat purpose
tag is a future polish.
