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

## D-020 — Biological-vs-abiotic flux ownership across Geology-surface (Engine 4/ID 5) and Life (Engine 5/ID 6); Life's register ID — decision-agent (pre-P1-LIFE)
**Q:** ARCHITECTURE §4.2 double-lists the BIOLOGICAL Carbon/Redox/Phosphorus coupling on BOTH the ACCEPTED
Geology-surface engine (Intermediate, register ID 5) AND the not-yet-built Life engine (Fast). Geology-surface
ALREADY moves — accepted, tested, closing — the biological Carbon loop (`ATM_CO2↔BIOMASS` photosynthesis,
`BIOMASS→ATM_CO2` respiration, `BIOMASS→BURIED_ORGANIC` burial), the biogenic Redox-O2 production
(`REDUCED_GAS→ATM_O2`) + the burial reducing shadow (`REDUCED_CRUST→BURIED_ORGANIC`), and the surface
Phosphorus `available↔buried` move. §4.2 ALSO says "Engine 5 Life MOVES … Carbon (biomass↔organic), Redox
(biogenic O2), Phosphorus (nutrient uptake)" + the Population reservoir. Naïvely building Life as-written would
either DOUBLE-COUNT the biological loop (photosynthesis applied twice — physically wrong) or create a SECOND
WRITER on the biomass/redox/phosphorus cells (violates D-018 single-writer-per-arm). Each conserved biological
flux must be applied EXACTLY ONCE. Separately: Life's draft `const ID = 5` COLLIDES with the accepted
Geology-surface register ID 5 (the dual-tier Geology consumed register slot 5 — D-018), which
`EngineSet::register` rejects.

**R (Option B — surface KEEPS the biological loop; Life moves ONLY Population + produces the demographic
DRIVERS; NO surface re-open):**

1. **Flux ownership (single-writer-per-cell — D-018 preserved). Ownership table:**

   | Flux (conserved) | Cells | Owning engine | Tier |
   |---|---|---|---|
   | Photosynthesis Carbon drawdown | `Carbon: ATM_CO2 → BIOMASS` | **Geology-surface** (ID 5) | Intermediate |
   | Respiration return | `Carbon: BIOMASS → ATM_CO2` | **Geology-surface** (ID 5) | Intermediate |
   | Organic burial | `Carbon: BIOMASS → BURIED_ORGANIC` | **Geology-surface** (ID 5) | Intermediate |
   | Silicate-weathering drawdown (abiotic) | `Carbon: ATM_CO2 → BURIED_ORGANIC` | **Geology-surface** (ID 5) | Intermediate |
   | Cross-tier subduction accrual (abiotic) | `Carbon: CRUST → MANTLE_CARBONATE` (accrued; deep commits) | **Geology-surface** accrues / **Geology-deep** (ID 4) commits | Inter / Slow |
   | Biogenic O2 production | `Redox: REDUCED_GAS → ATM_O2` | **Geology-surface** (ID 5) | Intermediate |
   | Burial reducing shadow | `Redox: REDUCED_CRUST → BURIED_ORGANIC` | **Geology-surface** (ID 5) | Intermediate |
   | Reduced-crust depletion terminal | `Redox: REDUCED_CRUST → ESCAPE` | **Geology-surface** (ID 5) | Intermediate |
   | Phosphorus available↔buried | `Phosphorus: cell 0 ↔ cell 1` | **Geology-surface** (ID 5) | Intermediate |
   | Cohort growth/death (sole death sink) | `Population: lineage_population` (per cell/slot, via `transfer_population`) | **Life** (ID 6) | Fast |

   Geology-surface stays the SOLE MOVER of Carbon (all surface cells), Redox, and Phosphorus — UNCHANGED.
   Life is the SOLE MOVER of Population — the sole death sink (D-018). The biological coupling is therefore
   applied EXACTLY ONCE (by surface), and NO cell has two writers.

2. **Life writes DRIVERS, not conserved fluxes.** Life WRITES its owned NON-conserved `SoA`/arena fields:
   `gpp` (gross primary productivity driver), `mortality` (the ONE mortality field), per-slot demographic
   state in `biosphere`, and contributes `activity` (boom-bust drives it up). It MOVES ONLY the **Population**
   reservoir via `WorldState::transfer_population`. It does NOT call `transfer_arm` on Carbon/Redox/Phosphorus.

3. **The coupling is operator-split with a one-sub-step lag.** Geology-surface (Intermediate) fires BEFORE
   Life (Fast) within each fine sub-step (host firing order, §3.6: Slow once at macro-start, then per sub-step
   Intermediate then Fast in ascending ID). So in a given sub-step surface reads the PREVIOUS sub-step's
   committed Life demographic state, and Life reads the CURRENT sub-step's committed surface state. The
   biological Carbon/Redox/Phosphorus loop in surface is gated by `climate_mode` today; the precise committed
   fields Life writes for surface to read as the biological forcing are **`gpp`** (primary-productivity scalar)
   and the per-slot demographic state (standing biomass proxy) in `biosphere`, plus `activity`. Surface MAY
   read these as a productivity modulation of its photosynthesis/burial amounts (a follow-up refinement; today
   surface gates on `climate_mode` only, which remains correct and conservation-closing). This is a deliberate
   **one-sub-step operator-split coupling lag** (Lie-Trotter, first-order ~Δt within the coupling-CFL ceiling —
   consistent with AC-MR-0c); it is NOT a determinism or conservation hazard because every conserved move is
   still a single paired `transfer`/`transfer_population` owned by one engine.

4. **Life's register `const ID = 6`** (NOT 5). Register IDs 1..5 are taken: 1 Star, 2 Interior, 3 Climate,
   4 Geology-deep, 5 Geology-surface. ID 6 is the next unused in the 1..=12 budget; `EngineSet::register`
   enforces uniqueness. **Conceptual-vs-register numbering note:** ARCHITECTURE §4.2 narrates Life as the
   "Engine 5" CONCEPT, but the dual-tier Geology family (D-018 / OQ-P1-B) consumed an EXTRA register slot
   (deep=4 Slow, surface=5 Intermediate as two distinct `Engine` impls), so the conceptual "engine 5 = Life"
   takes **register slot 6**. The conceptual engine number is narrative; the register `const ID` is 6.

**Surface is NOT re-opened.** P1-LIFE makes ZERO edits to `crates/engines/src/geology_surface.rs` and ZERO
edits to its tests. The accepted surface `move_carbon`/`move_redox`/`move_phosphorus` calls + the
`carbon_loop_actually_moves_quantity` / `biological_loop_suppressed_in_snowball` /
`ac_p1_01_carbon_redox_phosphorus_close_per_transition` / `phosphorus_move_is_within_array_never_terminal`
tests STAND AS-IS. The only `crates/world/src` touch P1-LIFE owns is adding Life's owned NON-conserved SoA
fields (`gpp`, `mortality`) genesis-defaulted in `with_dims` (D-016 pattern — keeps accepted byte-identity
tests unchanged); the Population reservoir (`lineage_population` + `transfer_population`) already exists.

**Rationale (why B over A):**
- **Correctness / no double-count:** the biological loop is applied exactly once (by surface). Option A
  (move biology→Life, surface relinquishes) would also be correct but requires DELETING accepted, tested,
  closing surface moves + rewriting four accepted surface tests — a forced re-open of an ACCEPTED engine, with
  real regression risk to the signed-Redox pairing and the AC-MR-0d cross-rate that are already proven.
- **Single-writer / determinism (D-018):** B keeps every conserved cell with exactly one writer and adds no
  new writer; the operator-split lag is deterministic (each engine reads only committed state).
- **Honest scope (D-001):** B is the minimal change — Life builds NEW (Population + drivers), touches no
  accepted code. A spends effort re-litigating shipped work.
- **AC coverage is fully met by Life-on-Population-alone:** AC-P1-04 (boom-bust) is a NON-MONOTONIC shape on
  the **Population** reservoir — the host-pathogen/maturation-lag oscillator drives Population, not the Carbon
  biomass cell. AC-MR-00/0a (closed-form `accumulate`, NOT Euler) is the cohort integration of the **Population**
  cohort under λ (growth/decay) — `accumulate` operates on the Population stock; it does not require Life to
  move Carbon. AC-P1-02b (integrated-mortality shrink) is the `Flux` Life reports on its **Population**
  mortality. AC-P1-01 (closure) holds because Population closes per transition via paired `transfer_population`
  AND Carbon/Redox/Phosphorus continue to close in surface. So NONE of Life's ACs require Life to own the
  biological Carbon/Redox/Phosphorus fluxes.

**Deviation recorded (the one §4.2 literal-text deviation):** §4.2's Engine-5-Life line "MOVES … paired
uptake/release coupling Carbon (biomass↔organic), Redox (biogenic O2), Phosphorus (nutrient uptake)" is
SUPERSEDED by this decision: Life does NOT move Carbon/Redox/Phosphorus; those biological fluxes remain
Geology-surface's (the SOLE mover). §4.2 is corrected to match (see ARCHITECTURE §4.2 note). Life MOVES ONLY
Population + produces the demographic drivers surface consumes. AC-P1-02c remains surface's (reduced-crust →
redox-escape). This deviation is a SINGLE-WRITER + no-double-count resolution, not a scope cut.

## D-021 — Engine→scheduler proposed-flux out-channel is a substrate gap; build it as P1-FLUX-CHANNEL (from P1-LIFE critic)
**Q:** AC-P1-02 (the admissibility step-shrink family) requires engines' proposed fluxes (Climate's stiff
greenhouse term — AC-P1-02a; Life's integrated mortality — AC-P1-02b) to drive `ages_schedule::plan_step`'s
rΔt / WouldGoNegative step-shrink. The P1-LIFE critic found the WIRE DOES NOT EXIST: the frozen
`Engine::advance` has no Flux out-channel, `mortality_flux`/the stiff term are built but DISCARDED (`let _`),
and `plan_step`'s `proposed_fluxes` returns an empty Vec — so no engine flux reaches the scheduler anywhere
in the workspace. Climate + Life PRODUCE their terms but the "forces the step-shrink" half of AC-P1-02a/b is
unrealized. (Net safety holds: Population non-negativity is enforced by Life's pre-clamp; Geology's AC-P1-02c
depletion-terminal IS realized via depletion_plan at the step-floor.)
**R:** This is a SUBSTRATE gap, not an engine defect. (1) Life is ACCEPTED for what it genuinely delivers
(AC-P1-01/04/05 + AC-MR-00/0a); its AC-P1-02b prose/test were DOWN-SCOPED to honest "readiness" (the shrink
wire is deferred; non-negativity via pre-clamp is the real guarantee). AC-P1-02 removed from P1-LIFE's claimed
ACs. (2) Add a dedicated **P1-FLUX-CHANNEL** task (D-021): an ADDITIVE, deterministic engine→scheduler
proposed-flux out-channel (engines declare proposed Fluxes as a pure fn of committed state; the host feeds
them to `plan_step`), wiring Climate's stiff term + Life's `mortality_flux` (the readiness helpers already
built) so AC-P1-02a/b are genuinely realized + harness-verified. Single-owner change to crates/engine +
crates/schedule + the engines' propose_fluxes; preserves the frozen step()/Engine semantics + determinism.
Discovered by front-loaded fresh-eyes review BEFORE the harness wave (which depends on the shrink existing).

## D-022 — Catastrophe thresholds too aggressive; tune for quiescent-span reachability (P1-QUIESCENCE-TUNE; from P1-LIFE critic ITEM 2)
**Q:** The full lower-half engine set tips `catastrophe_open` on EVERY seed in a multi-step run (20000-seed scan)
— Climate runaway/snowball, Geology-deep LIP, Interior episodic flip each fire too readily under PROVISIONAL P1
thresholds. So no quiescent, catastrophe-free span is reachable with the full set, blocking AC-P1-01 (coarse==fine
on quiescent spans; conservation across quiescent spans) and the full-set AC-P1-04 (boom-bust on a quiescent world).
**R:** Add **P1-QUIESCENCE-TUNE**: tune the provisional catastrophe thresholds (Climate/Interior/Geology-deep) so a
meaningful fraction of seeds yield a long quiescent catastrophe-free span over a multi-macro-step run, while
catastrophes STILL occur on other seeds (AC-P1-03 range-smoke stays reachable). PROVISIONAL pre-calibration
structural values (D-006; final at P5) — the goal is REACHABILITY of BOTH regimes, not calibrated rates.
Threshold-only changes (preserve conservation/determinism/single-writer/D-011). Prereq for the harness wave's
quiescent-span ACs. Discovered by front-loaded fresh-eyes review before the harness depended on it.

## D-023 — PAUSE after P1 PR+merge (user directive, 2026-06-04)
**R (user-directed):** Run the remaining P1 work to completion — finish P1-QUIESCENCE-TUNE + the harness wave
(P1-MR-HARNESS, P1-RANGE-CONSERVE, P1-FEASIBILITY-SEED) + the P1 milestone-completion gates (mutation/coverage,
runtime smoke, wire the real engine set into the CLI, audit loop) — then per D-013 open the P1 PR
(claude/expert-agents-code-review-wyT5F → main) and MERGE it. **Then PAUSE**: do NOT auto-start P2. Report the
P1 EXIT summary and stop, awaiting further instruction. (Overrides the "run continuously into P1+" standing
directive at the P1 boundary; P2+ resumes only on a new go-ahead.)

## D-024 — Classifier thermal split (frozen/boiled) deferred to the feed/render phase (P4) — pre-harness-wave
**Q:** P1-RANGE-CONSERVE was to "integrate the classifier's deferred thermal split now that Climate writes
climate_mode." But the classifier is a RECORD-ONLY view (D-001) and the record's `Keyframe.render_state` is
still empty (`reserved: ()`) — Climate writes `climate_mode` to `WorldState`, NOT to the emitted record. So a
thermal split CANNOT be done record-only without first enriching the feed render-state.
**R:** DEFER the thermal split. Carrying `climate_mode`/temperature in `Keyframe.render_state` is a FEED-payload
enrichment (touches `ages-world` RenderState + `ages-record` emission + `ages-edge` projection + a
`feed_schema_version`/render_key bump — NF-6) and is fundamentally what the RENDERER consumes — a P4 (TUI/feed)
concern, not the P1 physics-harness wave. The classifier keeps its P0 life-axis (dead/microbial); frozen/boiled
lands when the feed render-state is built (P4 or a dedicated feed task). P1-RANGE-CONSERVE drops the classifier
clause + the crates/classifier scope, verifying AC-P1-01..05 over the full engine-1..5 run only. Honest scope (D-001).

## D-025 — LIFT the D-023 pause; resume run-to-completion, deliver per-milestone via PR+merge (user go-ahead, 2026-06-04)
**Q:** D-023 paused the build after the P1 merge "awaiting further instruction; P2+ resumes only on a new go-ahead."
A fresh session re-invoked the orchestrator. Reconciliation confirmed the recorded P1 EXIT state is genuinely real:
`origin/main...HEAD` = 0/0 (HEAD byte-identical to origin/main at de5a6ff, the merged PR #5), `cargo build`
clean, `cargo test --workspace` = 517 pass / 0 fail, clippy `-D warnings` clean, `fmt --check` clean. Nothing is
outstanding to PR/merge in the current tree. Asked the user how to proceed at the D-023 boundary.
**R (user-directed, "PR and merge"):** The only coherent reading — since the current tree is already merged into
main — is FORWARD: resume the build, produce the next increment, and DELIVER it via PR+merge, matching the
established phase cadence (P0→PR #4, P1→PR #5). This is the "new go-ahead" D-023 required. Therefore: LIFT D-023,
restore the standing run-to-completion mandate, and resume the BUILD LOOP at M3 (P1.5 feasibility track). Each
milestone is delivered as its own PR (head `claude/autonomous-delivery-orchestrator-U40UT` → base `main`) which
the orchestrator merges once that milestone's EXIT/audit gates pass — giving the user a natural merged-PR
checkpoint per phase to redirect if desired. No further mid-build pauses unless a true HALT condition (real
credentials, irreducible business choice, contradictory hard requirements, all-work-blocked) is hit.

## D-026 — M3 (P1.5) crate layout: new `crates/feasibility` lib + `harness/feasibility` test crate (planner, 2026-06-04)
**Q:** Where does the P1.5 feasibility ledger + solver live? The `M3-PLACEHOLDER` parked on `harness/oracle/src`,
but `harness/oracle` is RESERVED for P2 known-law worlds (EX-EPI, M4) and `M4-PLACEHOLDER` also claims it —
leaving M3 there is a cross-milestone collision and a concern-mismatch.
**R:** Create a new library crate **`crates/feasibility` (`ages-feasibility`)** holding the reusable ledger
data model (DoF/Constraint/Band/ScalarSource), the deterministic build-time solver, and the `Verdict` enum;
plus a thin **`harness/feasibility` (`ages-harness-feasibility`, publish=false)** integration-test crate for the
AC-P15-01/02 + AC-P1-06 + determinism gates. Rationale: (1) the ledger+solver is reusable LIBRARY code that
P5/M7 consumes directly (AC-P5-06 converge-vs-empty == AC-P15-02; AC-P5-03 per-path parity reuses band
membership) — a harness-only home forces P5 to re-implement it; (2) matches the established lib-vs-tests split
(`ages-numerics` lib ↔ `harness/multirate` tests) and lets the lib carry the §5 ≥90% coverage / ≥80% mutation
bar while the harness crate is publish=false tests; (3) `ages-feasibility` is a leaf consumer (depends DOWN on
constants/world/schedule/engine/engines/numerics; nothing depends on it) so it cannot perturb the kernel DAG;
(4) moves M3 entirely OFF `harness/oracle`, leaving it clean for M4. Cross-cutting `Cargo.toml`
`[workspace.members]` edit is confined to the single-owner Wave-A scaffold task. **Key honesty finding (drives
the data model):** the P1-PLAN §5 "71 DoF" are mostly engine MODULE-SCOPE `const`s (not `ConstantsTable`
fields) and thus NOT build-time-varyable without recompiling engine source — so the ledger splits `LiveDof`
(genuine `ConstantsTable` levers the solver actuates) from `FrozenDof`/`SourceConst` (encoded full + append-only
for the P5 hand-off, fixed this milestone). The empty-vs-converge distinction (AC-P15-02) is a STRUCTURAL
3-variant `Verdict` enum (`Feasible | DidNotConverge | EmptyRegion`), not a numeric heuristic — empty = a single
constraint's attainable interval over the whole lattice never intersects its band (a design fault, fix by adding
a lever). M3 task graph: P15-CRATE-SCAFFOLD → P15-LEDGER-CORE → P15-STUBS → P15-DRIVER → P15-SOLVER → P15-HARNESS.

## D-027 — Greenhouse growth-rate `r` + scheduler rΔt/CFL axes are NOT real-P1 feasibility constraints (deferred; orchestrator, 2026-06-04)
**Q:** Two fresh Wave-B critics flagged that §5.7 lists the STIFF greenhouse growth rate `r` (AC-P1-02a) and the
scheduler step-floor/rΔt/coupling-CFL axes as census-relevant deciding scalars, but the P15-LEDGER-CORE seed has
no constraint grading them. Add a constraint, or defer?
**R:** DEFER (not a real-P1 feasibility-ledger constraint). The ledger's `ScalarSource` reads COMMITTED
`WorldState` aggregates; `greenhouse_growth_rate` (`climate.rs:556`) and the proposed-flux rates are surfaced via
`propose_fluxes` (the scheduler admissibility channel, D-021), NOT committed to `WorldState`, so there is no
committed-state aggregate to read. More fundamentally these are scheduler-SHRINK READINESS axes (rΔt-ceiling,
integrated-mortality, coupling-CFL) already exercised by the accepted P1 multi-rate harness (AC-P1-02a/b, AC-MR-0c)
— a feasibility ledger over census deciding scalars (modes, activity, arm-balance closures, boom-bust, depletion)
is the wrong instrument for them. If P5 calibration later needs `r` graded, P15-DRIVER can expose a committed
flux-rate aggregate; for P1.5 the gap is intentional and documented in ledger.rs. **In-scope additions ordered
instead:** Phosphorus arm-balance + Population conserved-arm closure (both HAVE committed readers —
`WorldState::nutrient()`/`Invariant::Phosphorus` and the Population arms — so omitting them was a genuine gap, now fixed).

## D-028 — P1.5 feasibility-probe ACTUATION STRATEGY: actuatable levers = run-epoch n_sub + stub k_*, biosphere seeded in the harness; the 7 inert substrate levers are honestly un-actuated at P1.5 (judge=orchestrator on two fresh critics, 2026-06-04)
**Q (consequential):** Two fresh Wave-C critics converged on a structural reality (EX-SCHED MAJOR-1, EX-CAL
MINOR-1): the P1 engines HARDCODE their provisional physics consts and do NOT read `ConstantsTable`; the table
reaches a `run_reduced` engine run ONLY through the scheduler (`plan_step` consumes `n_sub[epoch]` and `step_floor`).
So of the 8 genuine `ConstantsTable` LiveDof levers, 7 are inert through the driver (read by nothing), `step_floor`
never binds on the empty-flux genesis world, and the one live lever — `n_sub` — only at the epoch the run actually
visits; meanwhile the genesis biosphere is zero (flattening boom-bust + the science/intel stubs). As wired the
solver sweeping `p1_seed_dofs()` sees a BIT-FLAT outcome → AC-P15-01 ("feasible region non-empty on the full
constraint vector") cannot be demonstrated as a moved-trajectory result. How should P1.5 honestly demonstrate it?
**R (judge):** This inert-lever reality is NOT a probe defect — it is exactly the design observation P1.5 exists to
surface (SPEC §P1.5: prove the constraint-vs-DoF feasible region is non-empty BEFORE P5 commits; an EmptyRegion is a
design fault fixed by adding a lever, AC-P15-02/AC-P5-06). Resolution, honest per D-001/D-026:
  1. **Actuatable lever set for the P1.5 probe = { the run-epoch `n_sub` (one genuine scheduler-mediated P1 lever),
     the 5 stub `k_*` levers (which directly drive the crude late-gate scalars — the POINT of P1.5: prove the FULL
     late-gate constraint vector is jointly feasible) }.** The other 7 `ConstantsTable` substrate levers are held at
     their provisional values and DOCUMENTED as "encoded in the 71-DoF seed for the P5 hand-off but UN-ACTUATED at
     P1.5 — the P1 engines do not yet read the table; wiring the table into engine physics is a P5 calibration task."
     The 71-DoF seed stays UNCHANGED (it is the honest P5 hand-off; the EX-CONS audit verified it).
  2. **Driver fixes (this wave):** (a) make the run epoch-faithful — re-classify the epoch each tick from the
     committed aggregates (the production CLI path) and/or align the live `n_sub` index with the `p1_seed` swept DoF —
     so perturbing the seed's `n_sub` DoF genuinely moves `run_reduced`'s committed trajectory; (b) add a pre-seeded
     -`WorldState` injection entry point so the HARNESS seeds a genesis biosphere (via `ages-world` `testonly`,
     dev-dep ONLY — library stays production-clean, AC-P0-06 intact) making boom-bust + science/intel non-degenerate;
     (c) fix `QuiescentSpan` semantics to "quiescent = activity below a small band" (robust on the monotone activity
     axis) rather than `<=0`; (d) tighten the overstated `step_floor`/liveness docs.
  3. **SOLVER:** build the full constraint vector (p1_seed ⧺ stubs = 23 constraints); realize a candidate by
     BRANCHING on `actuation` (`LiveTableField`→`perturbed` table; `LiveStubParam`→write `stub_params[index]`); sweep
     the ACTIVE lever set; report `Feasible | DidNotConverge | EmptyRegion`. A P1 census axis violated at the
     hardcoded operating point with no actuating lever correctly yields `EmptyRegion` — the valuable P1.5 signal.
  4. **HARNESS:** seed the biosphere (testonly dev-dep); demonstrate AC-P15-01 `Feasible` with MARGIN on the
     actuatable axes; AC-P15-02 via synthetic ledgers (empty-region + did-not-converge).
This keeps P1.5 honest, achievable, and faithful to SPEC §P1.5 / AC-P15-01/02. NOT irreversible (P5 may wire the
table into engines and revisit). Recorded against both critics' findings serving as the adversarial panel.

## D-029 — Arm-balance constraints grade conservation CLOSURE (residual≈0), not Σ|arms| magnitude; absolute-magnitude bands deferred to P5 (orchestrator on the P15-SOLVER honest finding, 2026-06-04)
**Q (milestone-defining):** P15-SOLVER, run on the seeded FULL ledger, returns `Verdict::EmptyRegion` — the 9
conserved arm-balance constraints read `abs_sum(arms)` = Σ|arms| (an absolute magnitude that GROWS with reservoir
content/throughput: population Σ|arms|≈8001 for the seeded cohort, carbon/deep-volatile≈2.8) but grade it against
`Band::center(0.0, ARM_BALANCE_HALF_WIDTH)` ≈ 0±1 — i.e. they demand "near-zero total quantity", which any
populated/living world violates, and no lever can move a CONSERVED magnitude. So AC-P15-01 (feasible region
non-empty on the FULL vector) is NOT met. The solver did its job (found the fault, AC-P15-02). Fix the band, fix
the scalar, or defer?
**R:** Reframe the arm-balance constraints to their CORRECT census-relevant meaning: **conservation CLOSURE**. A
conserved "balance" is about whether the invariant's conserved total is PRESERVED across the reduced-grid run
(residual = signed-sum(final) − signed-sum(initial) ≈ 0, the NF-2 property), NOT whether the absolute magnitude is
near zero. Σ|arms| is throughput/inventory, which has no a-priori band without P5 outcome-census calibration.
Therefore: (1) the 9 arm-balance ScalarSources read the per-invariant conservation RESIDUAL (the driver exposes it
in `ReducedOutcome`: signed-sum final vs initial per invariant; ≈0 for any completed run since step_with asserts
closure per transition or aborts); band `0 ± ε` (closure tolerance, provisional). These become honestly
satisfied-by-construction for completed runs — NOT a tautology: the probe genuinely verifies the seeded reduced-grid
run CLOSES conservation across deep time, and a non-closing run (DriverError) would fail them. (2) The absolute Σ|arms|
MAGNITUDE bands (what the inventory SHOULD be) are a P5 calibration concern (D-006/D-027-style deferral), documented,
NOT graded at P1.5. (3) This removes the spurious magnitude-vs-zero EmptyRegion so AC-P15-01 is genuinely
demonstrable on the FULL vector; the probe RETAINS its fault-finding power — AC-P15-02's synthetic empty/converge
cases still pass, and a genuinely-unreachable census/reachability/stub constraint still yields EmptyRegion. This is
the intended P1.5 loop (probe finds fault → fix the design → region non-empty), not gaming: a fresh critic
adversarially checks the reframe is honest. If, after the fix, the solver reports EmptyRegion on a DIFFERENT
(reachability/stub) axis, that is a separate real signal to adjudicate (band adjust or documented add-a-lever).
Touches ledger.rs (readers + constraints + ScalarInput residual field), driver.rs (ReducedOutcome residual), and the
solver.rs full-ledger AC-P15-01 test (EmptyRegion→Feasible) — one focused fixer owns all three for this coupled concern.

## D-030 — M3 (P1.5) audit GO; soft real-P1 band tightenings deferred to P5 (independent auditor + orchestrator, 2026-06-05)
**Q:** The fresh independent Auditor (build/AUDIT.md, briefed only on the original design docs + code) returned
GO for M3/P1.5 but recorded two non-blocking findings: F-M3-1 (several real-P1 constraints — lip_catastrophe_rate,
reachability AtLeast-edge-0, boom_bust Floor(0.0) — are soft/un-failable at P1.5) and F-M3-2 (boom-bust amplitude
graded Floor(0.0), any oscillation passes). Block the milestone, or defer?
**R:** DEFER to P5 (M7). Both are CORRECT at P1.5 per D-006 (P1.5 grades band MEMBERSHIP, not calibrated numbers;
the constraint-vs-DoF feasible-region demonstration only needs the bands to be membership-meaningful, which they
are) and the docs themselves assign calibrated band tightening + windowed averaged rates to the FULL P5
outcome-census fit (build-plan §5). The structural AC-P1-04 non-monotonicity is already verified by the P1 life
harness. Recorded as P5 backlog tasks P5-BAND-TIGHTEN-F-M3-1 + P5-BOOMBUST-DEPTH-F-M3-2 (status deferred, M7) so
they are not lost. The auditor's GO stands — M3 EXIT conditions met, milestone CLOSES.

## D-031 — M4 (P2) layout: new pure-logic `crates/science` validated isolation-first against `harness/oracle`, then a thin engine-7 adapter (planner, 2026-06-05)
**Q:** Where does the borderline-fatal science data-model engine (relation grammar + observation gate + bounded
generate-and-select search + knowledge graph) live, and how is it de-risked?
**R:** A new pure-logic LEAF crate **`crates/science` (`ages-science`)** holds the entire science ALGORITHM
(grammar/ordering, observation gate+channels, knowledge-graph ops, bounded search, consensus/anomaly). It depends
DOWN only on ages-numerics/ages-constants/ages-world (reusing the already-scaffolded `KnowledgeArena`/`FixedCap`
bounded-capacity types); depends on NO engine (preserves the §7 DAG). Consumed by TWO clients with no code-path
divergence: (1) **`harness/oracle`** (the reserved stub) drives it STANDALONE against synthetic known-law worlds —
the build-plan §5.1 "prototype/validate in isolation before wiring" mandate; (2) a thin **engine-7 adapter**
(`crates/engines/src/science.rs`, ID 7, Fast) wires it live into the kernel. The hard, uncertain logic is built +
exhaustively validated in `ages-science`+`harness/oracle` BEFORE the adapter wires it live (adapter = plumbing risk
only). Anti-omniscience (AC-P2-04) is a STATIC, compile-fail-checkable firewall (the §F AC-P0-06 pattern): the
observation gate is the sole observations-writer and NO model object (Node/Edge/DerivedChannel/summary) has a slot
that can name a true reservoir/Stock value. Determinism (NF-1/AC-P2-08/11): content-key total order everywhere,
coordinate-addressed candidate generation, rotation cursor as a content-key position not an array index. Bounded
growth (NF-3): every search dimension capped at the type level (array bounds), so combinatorial blowup is
uncompilable. Task graph: P2-SCHEMA (single-owner cross-cutting: constants caps + world field-registry + arena
payloads + pre-declared science modules) → [P2-GRAMMAR ∥ P2-ENGINE6] → [P2-GATE ∥ P2-KGRAPH] → P2-SEARCH →
P2-ORACLE-HARNESS → P2-ENGINE7-ADAPTER → P2-INTEGRATION. The golden-seed baseline is the Rust kernel only; the
oracle asserts recovery/ordering/symmetry PROPERTIES, never bit-parity against any external prototype.

## D-032 — AC-P2-01 dependency lives at the GRAPH/SEARCH level (derived-channel publication); the grammar keys form-depth on OPERAND KIND, not the relation-type discriminant (orchestrator on the P2-GRAMMAR critic, 2026-06-05)
**Q:** The frozen `RelationType` enum has a single `Periodic` variant (no distinct CoPeriodic), so P2-GRAMMAR
modeled the AC-P2-01 "a wave composes only after a periodicity node publishes a phase channel" dependency as a
discriminant-keyed self-edge `Requires(Periodic)` — which makes `form_depth(Periodic)≡1`, leaves the depth-0
bootstrapping periodicity node unreachable, and is either circular or self-satisfying (defeating the AC). Add an
enum variant (frozen-schema re-edit), or model the dependency elsewhere?
**R:** Do NOT re-edit the frozen enum. AC-P2-01's "not before dependencies exist" is fundamentally a GRAPH/SEARCH-level
relationship, not a form-level one: a base periodicity node (a `Periodic` form over a RAW observed channel) PUBLISHES a
derived PHASE channel; a co-periodic/wave form CONSUMES that derived channel and so cannot be GENERATED until the
channel exists. Therefore: (1) the GRAMMAR's form-depth/dependency is keyed on the candidate's OPERAND KIND
(raw-observed vs derived/published channel), NOT the bare relation-type discriminant — a form whose operands are all
RAW is depth 0 with no form-prereq (the base periodicity node is genuinely reachable at depth 0); a form consuming a
DERIVED channel produced by a depth-d form is depth d+1. The same `Periodic` discriminant can be depth-0 (over a raw
channel) or appear in a depth-1 phase-lock (consuming a derived phase channel) — disambiguated by operand kind, which
is within the frozen schema. (2) The RUNTIME enforcement of "a DISTINCT prior confirmed periodicity node/derived phase
channel exists before a co-periodic candidate is generated" is P2-SEARCH's candidate-generation gate + P2-KGRAPH's
derived-channel-publication + arena `DependsOn` edges (forward-note to those briefs). (3) The AC-P2-12 lattice-symmetry
assertion then operates over the real operand-kind depth structure and gains genuine teeth. The grammar stays
content-free FORM (D-001). P2-ORACLE-HARNESS tests AC-P2-01 by asserting a wave/co-periodic form is structurally
unreachable until a periodicity node has published its phase channel.

## D-033 — Register-id vs conceptual engine-number offset for P2 engines (orchestrator, 2026-06-05)
**Q:** The docs' canonical 12-engine numbering is 1 Star … 5 Life, 6 Senses/Minds, 7 Science … But the CODE's
register-ids diverge (D-020 §4): Geology split into deep(4)+surface(5), so conceptual "engine 5 = Life" took
register `const ID = 6`. So register-ids 1..=6 are already consumed by Star/Interior/Climate/Geo-deep/Geo-surface/Life.
What register-ids do the P2 engines take?
**R:** Follow the established register-vs-conceptual offset. **Senses/Minds (conceptual engine 6) → register `const ID = 7`**
(the next unused; P2-ENGINE6 correctly chose this per the life.rs/D-020 pattern). **Science (conceptual engine 7) →
register `const ID = 8`** (NOT 7 — the planner's task brief used the conceptual number; the adapter MUST use 8).
`EngineSet::register` enforces ID uniqueness and would reject a collision, but the engine_id is also a DrawAddr field
(determinism), so the canonical assignment must be stable now. Update the P2-ENGINE7-ADAPTER brief to `const ID = 8`.
Conceptual→register map going forward: Belief 8→9, Civ 9→10, Tech 10→11, Knowledge 11→12, Record 12→13 (within the
u8 budget; the "1..=12" in docs is conceptual). Record/Edge numbering finalized when those engines land.

## D-034 — PAUSE at the P2→P3 (M4→M5) boundary (user directive, 2026-06-05)
**R (user-directed):** Run the remaining M4 (P2) work to completion — finish P2-SEARCH + P2-ORACLE-HARNESS +
P2-ENGINE7-ADAPTER + P2-INTEGRATION + the M4 milestone-completion gates (mutation/coverage, runtime smoke, CODEMAP,
LEARNINGS dedup, fresh-eyes audit) — then per the D-025 cadence open the M4 PR (head
claude/autonomous-delivery-orchestrator-U40UT → base main) and MERGE it. **Then PAUSE**: do NOT auto-start M5 (P3 —
Belief/Civilizations/Technology/Knowledge). The user is switching to a NEW SESSION; report the P2 EXIT summary and
stop, awaiting a new go-ahead before opening P3. (Overrides the D-025 "run-to-completion, no mid-build pauses" standing
directive AT the P2→P3 boundary; P3+ resumes only on a new go-ahead in the next session.) A resuming session: STARTUP,
reconcile, and if M4 is merged + this pause is unlifted, HALT at the P3 boundary and await instruction.

## D-035 — P2-SEARCH must COMPOSE a wave end-to-end (fix the depth-0 pin); re-drive the oracle harness via step() (orchestrator on the P2-ORACLE-HARNESS finding, 2026-06-05)
**Q:** The oracle harness (Wave 4) surfaced — and a fresh critic confirmed as a MAJOR — that the greedy `step`/
`commit_best` NEVER commits a depth>0 form: (a) the search re-commits already-confirmed hypotheses each step (insert_node
doesn't dedupe on content key; commit_best doesn't exclude confirmed) so it never progresses past depth-0; (b) the
co-periodic is a strictly-worse copy of the base (same `score_unary` − 1 occam) so it can't win on merit. So AC-P2-01's
POSITIVE direction ("composes a wave") and AC-P2-09's "chain assembles" are demonstrated only via hand-built graph ops,
not as a SEARCH capability — the science engine cannot build layered knowledge. Fix, or accept the graph-ops demo?
**R:** FIX P2-SEARCH (re-opened) — a science DATA-MODEL engine that can only ever detect depth-0 periodicities and never
compose anything atop them does NOT meet AC-P2-01/AC-P2-09/AC-P2-06(graph-depth). Two coupled fixes in search.rs:
  (a) **PROGRESS (mandatory):** the search must not endlessly re-commit an already-confirmed hypothesis — make
      insert/commit IDEMPOTENT on an existing confirmed content key (or exclude confirmed content keys from the
      frontier/selection), so the search ADVANCES to newly-reachable deeper forms once a base is confirmed+published.
  (b) **GENUINE co-periodic scoring:** the co-periodic/wave's support must reflect its JOINT/derived explanatory power
      (the phase-lock evidence between the published derived phase channel and its consumer — read from the post-gate
      JointSummary, anti-omniscience preserved), NOT a −1 copy of the base's single-channel score, so a genuine wave is a
      MEANINGFUL hypothesis that can clear (base − occam) and commit. If (b) needs an additive grammar/gate change, the
      fixer reports it (the accepted grammar/gate may take an additive extension — not a frozen-schema break).
  Then RE-DRIVE the oracle harness AC-P2-01 + AC-P2-09 END-TO-END through `step` (step 1 confirms+publishes the base;
  step 2 feeds the derived channel and asserts `step` COMMITS the co-periodic + wires the DependsOn — a chain assembles
  via SEARCH, not graph ops), and fix the harness disclosure (H1 — honest END-TO-END framing) + the AC-P2-02 substrate-vs-
  search note (H2). Keep ALL existing guarantees (determinism, anti-omniscience, caps incl. the enforced depth cap,
  anti-stall, wrong-under-sparse). This is the borderline-fatal defect the isolation-first oracle strategy exists to
  catch BEFORE wiring engine 7 live — fix it now, before P2-ENGINE7-ADAPTER.

## D-036 — M4 delivers engines 6/7 validated in isolation + integration; advancing the production CLI default engine-set to 1..=7 (+golden re-baseline) is DEFERRED to full-chain assembly (orchestrator, 2026-06-05)
**Q:** `ages run` (crates/cli/src/run.rs) drives `full_life_set()` (the P1 six engines, register-ids 1..=6). M4 wired
engines 6 (Senses/Minds, id 7) + 7 (Science, id 8) as `Engine` impls + a `science_engine_set`, validated them in
ISOLATION (ages-science + the known-law oracle harness, D-031) and in INTEGRATION (the 8-engine live smoke: determinism +
conservation closure + caps + engine-7 recovery), but did NOT add 6/7 to `full_life_set` (P1 golden-byte tests pin the
6-engine record). Does "P2 complete" require the production `ages run` to drive engines 6/7 now?
**R:** NO — defer the production CLI default-set advancement. Per the docs' isolation-first phasing (build-plan §5.1:
prototype/validate P2 in isolation; the full engine CHAIN assembles as later phases land), M4's acceptance is the AC-P2
family (all proven) + the live integration smoke (the 8-engine set demonstrably runs deterministically, conserves, and
respects caps). Advancing `ages run`'s default set to engines 1..=7 requires RE-BASELINING the golden record (the
constants/draw/feed-schema-pinned byte-identity), which is a deliberate full-chain-assembly step better done when the
engine set is more complete (P3+/a dedicated integration milestone) than re-baselined twice at a pause boundary. The
CAPABILITY is proven live (INTEGRATION); only the CLI default-set choice is deferred. Recorded as backlog
`CLI-ENGINE-SET-ADVANCE` (deferred). The M4 fresh-eyes AUDITOR adjudicates whether this is honest scope for "P2 delivered"
vs a gap; if the auditor rules it a gap, advance the set + re-baseline before the M4 PR.

## D-037 — M4 (P2) audit GO; F-M4-1 (live derived-channel reinjection) + D-036 CLI advance deferred to full-chain wiring (independent auditor + orchestrator, 2026-06-05)
**Q:** The fresh independent Auditor (build/AUDIT.md M4 section, briefed only on the original design docs + code)
returned GO for M4/P2 with two non-blocking findings: D-036 (the production `ages run` drives full_life_set, the P1 six,
not engines 6/7) and F-M4-1 (the LIVE engine-7 adapter `science.rs` builds only raw depth-0 ObservedChannels and never
re-injects a published phase channel as a derived ObservedChannel, so the LIVE engine never composes a wave — even
though the SEARCH provably can, validated end-to-end in the oracle harness). Block, or defer?
**R:** DEFER both (audit ruled honest scope, not gaps). P2's acceptance per the docs (build-plan §5.1) is: the science
engine built + its RECOVERY behavior VALIDATED IN ISOLATION against known-law oracle worlds (done — incl. the
end-to-end wave-composition via `step`), + integration-proven (the 8-engine live smoke: determinism + conservation
closure + caps). The LIVE feedback loop (the adapter reading back the knowledge arena's published derived channels and
re-feeding them as `ObservedChannel.derived_source` next tick so the live engine climbs depth) and the CLI default-set
advance (+golden re-baseline) are FULL-CHAIN WIRING completions, naturally co-scheduled at a later integration boundary
(P3+/dedicated milestone) to avoid re-baselining the golden twice. The capability is proven; only the live wiring of the
feedback loop is incomplete and HONESTLY labelled in science.rs. Recorded as backlog: CLI-ENGINE-SET-ADVANCE (D-036) +
ENGINE7-DERIVED-CHANNEL-REINJECTION (F-M4-1). The auditor's GO stands — M4 EXIT met, milestone CLOSES.

## D-038 — Pause lifted; OPEN M5 (P3 — Belief/Civilizations/Technology/Knowledge) (user go-ahead, 2026-06-05)
**Q:** D-034 set a hard pause at the P2→P3 boundary requiring an explicit new go-ahead (distinct from a bare
session-resume) before opening P3. On resume this session, STARTUP reconciled the state against code: working tree
clean, HEAD == origin/main == the merged PR #7 (`997b9eb`), M4/P2 complete with independent-audit GO (D-037). Is the
pause lifted?
**R (user-directed):** The user was asked via AskUserQuestion and answered **"Yes — proceed into P3"**. The D-034
pause is LIFTED. Resume the standing D-025 run-to-completion directive: open M5 (P3), dispatch a fresh Planner to
decompose the `M5` placeholder (engines 8 Belief / 9 Civilizations / 10 Technology / 11 Knowledge; social-death terms
into Life's single mortality field — no private death ledger; multi-civ determinism; capability = subgraph×manipulator×
resources; road-incomparability antichain; inheritance/myth partition — AC-P3-01..05) into a real dependency-ordered
BACKLOG task graph, then run the BUILD LOOP to the M5 EXIT + audit. P5 still carries the deferred F-M3-1/2 band
tightenings, F-M4-1 (live derived-channel reinjection) and D-036 (CLI default-set advance / full-chain wiring).

## D-039 — M5/P3 plan accepted; resolve planner OQ-P3-A/B/C (orchestrator, 2026-06-05)
**Q:** The fresh Planner decomposed M5 into 11 dependency-ordered tasks (P3-SCHEMA → CIV-LIFE-MORTALITY → LIFE-AMEND →
{BELIEF∥TECH, CIV, KNOWLEDGE} → {ANTICHAIN-ORACLE, DETERMINISM-HARNESS∥CONSERVE-HARNESS} → INTEGRATION) and flagged three
open questions. Resolve before dispatch.
**R:**
- **OQ-P3-B (register-ID budget) — ALREADY RESOLVED by D-033; no panel.** D-033 froze the conceptual→register map:
  Belief 8→9, Civ 9→10, Tech 10→11, Knowledge 11→12, **Record 12→13**. The docs' "1..=12" is the CONCEPTUAL numbering;
  the register `const ID` is a `u8` (budget 1..=255, not capped at 12), and `EngineSet::register` enforces uniqueness.
  So Knowledge takes register-ID **12** and there is NO collision — Record (an §7-DAG downstream record/edge projection)
  is reserved register-ID **13** if/when it ever registers as a host Engine (a P4 concern, not P3). The Planner's
  9/10/11/12 assignment is correct and is FROZEN for M5. The "no slot for a 13th engine" worry was a misreading of the
  budget; closed.
- **OQ-P3-A — keep SPLIT** (default accepted). P3-CIV-LIFE-MORTALITY lands the world-side SoA `social_mortality` named
  carrier + the AC-P3-01 no-private-ledger contract + admissibility wiring; P3-LIFE-AMEND edits ONLY `life.rs` to read +
  integrate those named terms through Life's single mortality field. Cleaner ownership of `life.rs`; both serial.
- **OQ-P3-C — accept proposed arena keying** (default accepted, consistent with SPEC §3.2 + the knowledge-graph sizing
  `N_cells×N_civ×…`): civ institutions/cohesion = **per-civ** (stable civ index); belief worldview / tech capability =
  **per-(cell,civ)** sized `n_cells*n_civ` (like `knowledge`). P3-SCHEMA owns the exact arena declarations; NF-3 int-
  indexed fixed-capacity bounds, schema version bump 2→3.
Plan ACCEPTED. Proceed to BUILD LOOP Wave 0 = P3-SCHEMA.

## D-040 — Arm-ownership map REFRAME: single-writer-per-PROCESS, shared reservoir legs allowed (orchestrator on EX-CONS P3-TECH MAJOR, 2026-06-05)
**Q:** P3-SCHEMA froze an arm-ownership map (L45 + the WorldState doc comment) stating "no arm has two writers" and each engine is the SOLE WRITER of its conserved legs. The fresh EX-CONS critic on P3-TECH found this is LITERALLY FALSE at the reservoir-leg granularity: Tech's back-action legs (Carbon biomass↔atm-CO2, Redox reduced-gas→atm-O2, Volatile atmosphere↔escape) are ALSO written by Geology-surface (photosynthesis/respiration) and Climate (thermal escape) — distinct physical processes co-firing in the integrated set. Is this a conservation defect or a claim error?
**R:** CLAIM ERROR, not a conservation defect. Each engine's move is an INDEPENDENTLY PAIRED `transfer_arm` that closes; the host runs `assert_closure` PER INVARIANT and fails on any residual, so N engines may legitimately move the SAME reservoir leg as N distinct paired fluxes — conservation closes regardless. The original "single-writer per arm leg / no arm has two writers" rule (L45/L18 analogue) is REPLACED by the accurate rule:
  **SINGLE-WRITER-PER-PROCESS.** Each engine is the sole accountant of its OWN physical process (Tech = anthropogenic draw-down/emissions/land-use; Geology-surface = biological photosynthesis/respiration; Climate = thermal escape; Civ = influence/trade/social-mortality; Life = endogenous mortality). A conserved reservoir LEG MAY be shared across engines as distinct independently-paired fluxes; what must never happen is a SINGLE physical flux being counted twice (one process, two writers). Positivity remains the scheduler's concern via `propose_fluxes` shrink — each process proposes its own outflow.
This RELAXES the constraint for the upcoming CIV/KNOWLEDGE engines (they need only pair their own fluxes, not own legs exclusively). The P3-TECH docstrings, the "sole-writer" test name, L45, and the P3-SCHEMA WorldState arm-ownership-map doc comment are corrected to this framing (doc-only; no code-behavior change). Recorded so P3-INTEGRATION + the auditor read the accurate map.

## D-041 — AC-P3-02 scope ruling: R2 (determinism + nondeterminism-EXCLUSION), NOT R1 strict index-permutation-equivariance (DECISION AGENT, 2026-06-05)
**Q:** A fresh EX-POL critic found P3-CIV (`civilizations.rs` `resolve_civ_layer`) satisfies literal-SPEC determinism but not the M5-PLAN's stronger gloss ("a civ-index permutation must yield the byte-identical canonical-order result") in two cases: (A) succession flips on a draw addressed by `DrawAddr{cell=home_cell(civ),civ}`, so a civ-index permutation can flip Succeeded↔Collapsing; (B) `home_cell=civ%n_cells` with `n_civ>n_cells` co-locates civs, so the sequential index-order trade scan splits a shared cell's Phosphorus order-dependently. Both critics confirm full determinism (same world+seed ⇒ byte-identical) and conservation closure; the dispute is the STRENGTH of the AC-P3-02 invariant, and the implementer's permutation test STEERS AROUND both (only Rising civs, only `n_civ==n_cells`).
**R:** **RULING — R2 binds, with one synthesis carve.** The SPEC clause "invariant to nothing BUT the stable civ index and stable cell order" is an EXCLUSION, not an equivariance demand: it permits dependence on the stable index/cell order and forbids dependence on everything else (HashMap/registration/address/iteration/thread order, FP reassociation — exactly NF-1's nondeterminism set). The M5-PLAN "byte-identical under index permutation" gloss is strictly stronger than, and self-contradictory with, the SPEC's own index carve-out (permuting the index changes the one axis the SPEC says you may depend on); where the plan over-tightens past the SPEC it yields (cf. D-040). So index-addressed succession and index-order trade tie-breaks are not the prohibited thing. BUT the critic's core objection — the test dodges the hard cases and claims more than it proves — is SUSTAINED and must be cured by making both carve-outs explicit and tested. **Synthesis:** (A) succession MUST be made a deterministic function of committed CONTENT (drop the `CIV_SUCCESSION` draw → reserve the tag `#[allow(dead_code)]`, gate the `phase` write on the in-scope band/resource state, as L51 already does for influence/trade-war/collapse) because a civ's semantic fate must travel with its relabel — cheap, makes (A) content-equivariant; (B) the co-located index-order Phosphorus split is RETAINED as a SPEC-compliant index-keyed tie-break (the accepted Tech-style intra-step path, D-040 single-writer-per-process; conservation closes), but its docstring/L51 overclaim MUST be narrowed to the R2 contract + an explicit C1 note that the co-located split is index-keyed and NOT equivariant under a co-located-civ permutation, by design. **Fix mandate (fixer owns `civilizations.rs` + the L51 doc):** (A) replace draw-gated succession with a committed-content predicate, reserve `CIV_SUCCESSION`; tighten `collapse_..._then_succession` to a single fixed seed; extend the permutation test to a Collapsing→Succeeded civ asserting `phase` travels with σ. (B) no behavior change; narrow the header overclaim + L51; add `ac_p3_02_colocated_civs_split_is_index_keyed_and_deterministic` (`n_civ>n_cells`, ≥2 co-located exporters) asserting byte-identical determinism across identical runs AND that permuting co-located indices DOES change the split (carve-out proven, not dodged); recomment the existing equivariance test to scope it to `n_civ≤n_cells`/distinct-home-cells. All changes conservation-neutral; DrawAddr coordinate layout preserved (NF-1). Binding for P3-CIV + the milestone auditor.

## D-042 — Myth re-entry must be DURABLE: Belief's worldview target reads the inherited unease/myth (orchestrator on EX-ANTH P3-INTEGRATION MAJOR, 2026-06-05)
**Q:** The fresh EX-ANTH integration critic found AC-P3-05's "myth re-enters the SUCCESSOR worldview" is NOT genuinely met end-to-end: Knowledge (id 12) raises the CURRENT `belief.worldview[0]`, but Belief (id 9) blends `worldview` toward a hardcoded entertainment-floor `target` (independent of the inherited myth/unease) by `MAX_WORLDVIEW_STEP=1`/firing, so the deposited myth ERODES within one macro-step (gone by tick 2 under the production n_sub=4 schedule). The P3-INTEGRATION test only observed it at n_sub=1/tick-1 — the single point before erosion. Engine gap or test artifact?
**R:** GENUINE ENGINE GAP — fix in the engines, resolved autonomously (clear + SPEC-faithful, no business ambiguity). The myth must DURABLY shift what the successor inherits. The `inheritance` SoA descriptor (unease/mythologize) IS durable (persists in WorldState, written by Knowledge at the collapse boundary as a deterministic fn of collapse-time state). FIX: **Belief's `worldview_target` (the floor Belief blends TOWARD) reads `prev.inheritance[idx]`** and, for a (cell,civ) carrying inherited myth/unease, RAISES the target floor by a bounded amount derived from the unease/mythologize rank — so the successor worldview SETTLES at the myth-raised floor and PERSISTS, rather than decaying back to the entertainment floor. Belief (id 9) fires before Knowledge (id 12) → it reads `prev.inheritance` (the established prev-read lag, deterministic). This is faithful to the SPEC engine roles (engine 8 Belief = "worldview prior + entertainment floor"; engine 11 Knowledge = "cross-age inherited unease" + "myth re-enters the successor worldview"). Constraints preserved: bounded ≤ WORLDVIEW_LEVEL_MAX (NF-3), rational/deterministic (NF-1), Belief still moves NO conserved quantity (non-Lamarckian — worldview is non-conserved SoA). The P3-INTEGRATION AC-P3-05 test must then assert the myth PERSISTS into the successor worldview under the PRODUCTION n_sub schedule (read worldview a few macro-ticks AFTER the boundary, strictly above the no-collapse control floor) — NOT the n_sub=1/tick-1 workaround. Re-opens belief.rs (accepted engine) → fix + fresh engine re-review + integration re-review.

## D-043 — DEEPEN P3 to full design fidelity before closing M5 (user directive on the audit NO-GO, 2026-06-05)
**Q:** The fresh independent Auditor returned NO-GO (build/AUDIT.md M5): all 5 ACs (AC-P3-01..05) + the hard NF guarantees are genuinely DELIVERED + verified, but the P3 engines are THINNER than the full REQUIREMENTS.md design in real ways — F-M5-1 (belief→demography disposition INERT — proposed but nothing consumes it), F-M5-2 (Technology = authored 4-rung ladder gated by node COUNT, not discovered-subgraph SHAPE), F-M5-3 (no spatial influence flux — civs pinned to civ%n_cells), F-M5-4 (trade moves resources not knowledge), F-M5-5 (collapse emits none of the named severity/survivor/dominant-pressure scalars the record+inheritance read), F-M5-6 (no knowledge→survival feedback), F-M5-7 (dogmatism dynamics + per-pair standing-relations stubbed), F-M5-8 (dedicated harness arms run civ-free worlds). These are P3 ENGINE mechanics, not P5 calibration; the P0–P5 "prototype" phasing was the BUILD's construction strategy, not the doc's.
**R (user-directed, AskUserQuestion "Deepen P3 fully now"):** Treat ALL auditor findings F-M5-1..8 as BLOCKING M5. Deepen all four P3 engines (Belief/Civilizations/Technology/Knowledge) to full design fidelity across new dependency-ordered waves, run the BUILD LOOP (implement→fresh critics→fix→accept) on each, then re-run the M5 milestone-completion gates + the AUDIT LOOP until a fresh Auditor returns GO. A fresh PLANNER decomposes the findings into an M5-DEEPEN task graph grounded in REQUIREMENTS.md (the source of truth for each mechanic) + the existing engine code + interface contracts. M5 does NOT close until the deepened engines pass + a clean audit. (The 5 ACs already pass; the deepening makes the engines faithfully deliver the full P3 mechanics, not just the AC bar.)

## D-044 — Per-civ INFLUENCE is a NON-conserved area-normalized transported FIELD, NOT a registered conservation Invariant (DECISION AGENT on OQ-DEEPEN-A / F-M5-3, 2026-06-06)
**Q:** For the M5-DEEPEN spatial-influence mechanic (F-M5-3), is per-civ influence a CONSERVED quantity (new `Invariant` + private per-civ reservoir + paired closing flux, extending the FROZEN nine-arm `conserved_arm_magnitudes()` map, breaking D-040/§C "P3 adds no new conserved arm") OR a NON-conserved area-normalized transported FIELD (per-(cell,civ) bounded intensity, total-preserving gradient redistribution)? REQUIREMENTS L121 groups influence with water/sediment/nutrient fluxes; L124 with knowledge/belief/control as area-normalized stocks; L2246-2249 "area-normalized influence/control stock" + "conservative cell-to-cell influence flux" + "cell-count-independent exactly as heat and sediment."
**R:** **R-AREA-NORMALIZED binds. Influence is a NON-conserved transported FIELD, NOT a registered Invariant.** (1) L124 (conservation-STATUS) governs and places influence with knowledge/belief/control (area-normalized stocks); L121 is only transport-MECHANISM and its members split on conservation status (heat/sediment transported, NOT the invariant; Energy/mass are). (2) L2246-2249 analogizes influence to HEAT/SEDIMENT — transported conservatively but NOT the registered global Invariant; "conservative flux" = transport-conservative (no spurious source/sink), not global-sum closure. (3) PRECEDENT (verified): `Invariant` enum (conserve/reservoir.rs:21-43) has NO Influence/Knowledge/Belief/Control; `conserved_arm_magnitudes()` (state.rs:1072-1107) + its frozen pin test (state.rs:2654) list exactly nine arms; state.rs:569-570 "Belief and Knowledge move NO conserved quantity"; state.rs:410-412 `influence_level` is "NEVER the conserved influence flux itself." Influence's L124 siblings are non-conserved transported SoA — decisive. (4) Under D-040 single-writer-per-PROCESS, Civ pairs only its own fluxes (influence PROCESS rides EXISTING resource arms), never a conserved leg. **`conserved_arm_magnitudes()` stays BYTE-IDENTICAL; NO new Invariant; the frozen nine-arm map UPHELD.** **Representation:** per-(cell,civ) BOUNDED influence-intensity field (promote `influence_level:u8` into a per-cell non-conserved SoA, sibling to belief/inheritance/knowledge; [0,MAX]; genesis-zero; NOT a Stock/arm). **Flux:** TOTAL-PRESERVING gradient redistribution between grid-adjacent cells + trade-route links (L2262), per civ, debit/credit one bound binding (transport-conservative); per-civ total changes only via the explicit DRIVER (prev-step committed surplus behind front, scarcity-checked ahead, mind-type/mobility-conditioned). **Determinism (D-041 R2):** stable civ-index + stable cell order, prev reads. **Does NOT touch** Invariant / conserved_arm_magnitudes() / host registry / constants arm count. Binding for P3D-SCHEMA + P3D-CIV-DEEPEN + the auditor.

## D-045 — F-M5-6 knowledge→survival: the THREE named terms SUFFICE for M5-DEEPEN; biosphere local-extinction/domestication is a SEPARATE non-gating task (DECISION AGENT on OQ-DEEPEN-B, 2026-06-06)
**Q:** Does F-M5-6 require only the three NAMED terms (carrying-capacity lift / disease-term reduction / hazard blunting, REQUIREMENTS L2492-2504), or must the land-use→trait-frequency-biosphere local-extinction/domestication mechanic (L2484-2490) also land now?
**R:** **SUFFICIENT-AS-SCOPED.** F-M5-6 is satisfied by the three terms L2492-2504 names — each prev-step-lagged, each reshaping Life's existing carrying-capacity ceiling / named mortality terms with Population the single conserved sink (no off-book; flux stays conserved). The land-use→trait-frequency-biosphere extinction/domestication mechanic (L2484-2490) is the DISTINCT land-use arm of the Technology consumer back-action, with a different owner + conservation route (moves conserved population through Life's mortality field), decomposed separately by the audit. It is a separate life.rs-co-editing wave tracked independently and does NOT gate F-M5-6. Binding for P3D-LIFE-DEMOGRAPHY-AMEND + the auditor.

## D-046 — M5-DEEPEN Wave 1 runs SERIAL (one engine at a time), not parallel (orchestrator, 2026-06-06)
**Q:** Wave 1 (Tech/Belief/Civ engine deepenings) was dispatched as 3 PARALLEL agents on disjoint files (technology.rs / belief.rs / civilizations.rs). Two failures surfaced: (a) all three hard-blocked on a P3D-SCHEMA gap — the new types/consts were defined in the PRIVATE `mod state` but never re-exported from `crates/world/src/lib.rs`, so unnameable downstream; (b) the three agents SHARE the container working tree, so each one's half-written file broke the SIBLINGS' `cargo build -p ages-engines` gate (they edit disjoint files but compile the same crate). The harness exposes no SendMessage in this session, so STOPPED agents cannot be resumed with context.
**R:** (1) Completed P3D-SCHEMA by re-exporting the 12 symbols from the crate root (commit 170c836) — schema/substrate tasks are "done" only when new public types are REACHABLE by consumers, not merely `pub` in a private module. (2) Run the three engine deepenings SERIALLY in the main tree: finish belief (clean baseline, tech partial stashed) → critic → commit; pop tech partial → finish → critic → commit; civ from scratch → critic → commit. Serial preserves the substantial partial work already on disk (tech was ~complete, belief ~half) which fresh worktree-parallel agents (off HEAD) would discard. Since agents can't be resumed (no SendMessage), each engine is completed by a FRESH agent that READS the partial file + the documented design and finishes it. Future same-crate multi-task waves: either serialize, or dispatch with `isolation:"worktree"` so gates don't cross-contaminate — never bare-parallel in the shared tree.

## D-047 — F-M5-2 Q1 (capability from bound CHANNELS) is a DOCUMENTED RESIDUAL for the milestone re-audit, not a blocking Wave-1 task (orchestrator on the P3D-TECH-SUBGRAPH re-critic, 2026-06-06)
**Q:** The tech re-critic ACCEPTED P3D-TECH-SUBGRAPH (B1 conservation, B2 oracle, Q2 teeth all genuinely closed) but flagged Q1: `form_arm`/`capability_bit` remain hand-authored `RelationType→arm`/`form→bit` tables (a wider form×depth menu), not capability derived from WHICH observed CHANNELS the confirmed relation binds (REQUIREMENTS L2414-2417). Deriving the arm from bound channels needs per-node channel identity on the knowledge-graph node = a science-graph SCHEMA change. Block M5 on Q1 now, or defer?
**R:** DEFER as a DOCUMENTED RESIDUAL. The core F-M5-2 complaint (capability gated by node COUNT / an authored RUNGS ladder) is RESOLVED — capability now emerges from the subgraph SHAPE (relation FORM × banded dependency DEPTH, read via a real graph walk), structurally-different subgraphs realize different roads, and the AC-P3-04 witness grades the real SHAPE bits with mechanized teeth. Q1 (channel-binding) is a DEEPER fidelity layer requiring a science-graph schema change (per-node channel identity) beyond the engine-only P3D-TECH-SUBGRAPH scope. It is NOT opened as a blocking M5 task; it is recorded in M5-DEEPEN-PLAN's residuals + L60 + flagged in P3D-REAUDIT-PREP. The FRESH milestone re-auditor (reading REQUIREMENTS) rules whether the SHAPE-from-(form×depth) realization is sufficient fidelity for F-M5-2 closure; if the auditor (or the user) deems it insufficient, a follow-up schema task (P3D-TECH-CHANNELS: per-node channel identity → channel-derived capability) lands before M5 closes. This puts the fidelity judgment at the re-audit (the right place) rather than pre-judging it.

## D-048 — Two P3D-CIV-DEEPEN fidelity residuals DEFERRED to the milestone auditor (need schema/interface changes); survivor-fraction fixed inline (orchestrator on the civ critic, 2026-06-06)
**Q:** The civ critic ACCEPTED P3D-CIV-DEEPEN (all hard blockers clear, 978 workspace tests green) but flagged three fidelity notes for F-M5-3/F-M5-5: (#1) `N_PRESSURES=4` < the 5 stress axes, so if all 5 pressures are simultaneously active the least-dominant is dropped from the ranked vector; (#2) survivor-fraction was derived from the severity band, not the literal post/pre population ratio REQUIREMENTS L2340-2342 specifies; (#4) influence adjacency is a 1-D stable-cell-index chain, not real GRID gradients ("frontiers are gradients across the grid"), because `StepCtx` exposes no `Grid`/neighbor accessor.
**R:** Apply the principle (consistent with D-047): FIX fidelity gaps achievable WITHIN the task's file scope; DEFER those needing a schema/interface change to the fresh milestone auditor (who reads REQUIREMENTS and rules whether a follow-up task must land before M5 closes). **#2 survivor-fraction is fixed INLINE now** (the conserved Life-reservoir pre/post population is reachable in civilizations.rs's collapse path — no schema change; a focused follow-up changes ONLY the non-conserved scalar's derivation to the literal ratio, conserved trigger byte-stable). **#1 (`N_PRESSURES` 4→5) is DEFERRED** — widening the ranked-vector width is a P3D-SCHEMA constants+state change (schema v4→v5); the vector already captures the DOMINANT pressures (only the single least-dominant drops in the all-5-active edge case), so it is defensibly "the ranked dominant-pressure vector" as-is — the auditor rules if full 5-width is required (then a schema task lands). **#4 (grid adjacency) is DEFERRED** — genuine grid-neighbor flux needs exposing `Grid`/neighbors in `StepCtx` (a cross-cutting engine-interface change beyond an engine-only task), analogous to D-047's tech-Q1; recorded as candidate `CIV-INFLUENCE-GRID-ADJACENCY`. Both #1 and #4 are flagged in P3D-REAUDIT-PREP for the fresh auditor; the realized influence mechanic IS a genuine total-preserving conservative surplus-driven cell-to-cell flux (the load-bearing physics), thin only in spatial TOPOLOGY (1-D proxy for 2-D).

## D-049 — Three P3D-LIFE-DEMOGRAPHY-AMEND non-blocking critic notes recorded for the milestone re-audit (orchestrator, 2026-06-06)
**Q:** The Life critic ACCEPTED (all hard blockers clear, 292 engine tests + whole-workspace green) but flagged three non-blocking notes: (#1) the implementer said "11 new tests" but added 9 (accounting only); (#2) Life's extra F-M5-1 self-damp (`band_down` at `standing>=lifted_capacity`) is structurally INERT in its own trigger regime (births≈0 at saturation), so `fm5_1_self_damps_...` falls back to a tautological multiplier-table assert (a mutation-survivor); (#3) the PEAK-across-civs driver fold + the `[1.0,1.4]`/`≤0.45` bounds are PROVISIONAL (D-006).
**R:** Record, defer to the fresh milestone auditor — none blocks F-M5-1/F-M5-6 (the REQUIREMENT is met). On #2 the critic's reasoning is sound + verified: the spec locates the belief→demography self-damping in the BELIEF worldview-drift layer (REQUIREMENTS L2206-2211), and per L59 Belief ALREADY self-damps the disposition band Life reads — so F-M5-1's self-damping is genuinely satisfied at the Belief layer; Life's edge-damp is a redundant belt-and-suspenders stabilizer (harmless, inert). The auditor decides whether to (a) move Life's damp to onset-of-surplus-erosion so it bites + strengthen the test, or (b) drop it as redundant (rely on Belief's, which has a real test) — a cleanup, not a fidelity gap. #3 peak-vs-population-weighted fold is design-defensible (Life integrates one per-cell cohort; bounds satisfy NF-3) — auditor eyeball. #1 is noise. All flagged in P3D-REAUDIT-PREP.

## D-050 — Address P3 fidelity residuals D-047 / D-048#4 / D-049 on a dedicated branch BEFORE M6/M7 (user-directed, 2026-06-07)
**Q:** M5 merged to main with three documented non-blocking residuals. The user directed addressing D-048#4 (influence on the real grid), D-047 (capability from bound channels), and D-049 (drop Life's redundant inert self-damp) before starting M6/M7, on a new branch.
**R:** Branch `claude/p3-fidelity-residuals` off the post-merge main (8492265). Rationale for "before M6/M7": D-047 + D-048#4 modify the P3 SUBSTRATE (science-graph node identity / `StepCtx` interface), so changing them before M6/M7 build atop P3 is cheaper than retrofitting. D-048#1 (pressure-vector width 4→5) is EXPLICITLY EXCLUDED (corner-case, ~zero payoff). Approach: D-049 is a small in-engine cleanup (direct build-loop); D-047 + D-048#4 touch frozen substrate (determinism fingerprints / cross-cutting Engine interface + the AC-P3-02 determinism carve) → a PLANNER scopes them first (interface contracts + conservation/determinism treatment + fingerprint impact), then build-loop each (implement→fresh critic→gate), then a full re-gate + FOCUSED re-audit of the affected findings (F-M5-2 for D-047, F-M5-3 for D-048#4) to confirm no AC/NF regression. Lands as its own PR.

## D-051 — M5R residuals plan rulings (OQ-1..4 on RESID-PLAN, orchestrator, 2026-06-07)
**Context:** the planner found both residuals are LOWER-risk than feared: D-047 is ENGINE-ONLY (the graph node `content_key` ALREADY carries channel identity `{sense, phenomenon, relation}`; current code reads only `.relation` — no schema change, no fingerprint move); D-048#4 reuses the existing frozen `ages-grid` `Grid::neighbors(cell)` (canonical order), threaded via `StepCtx` (NOT the engine method signatures). Rulings:
- **OQ-1 (D-047 channel→arm reduction):** **(a) module-scope PROVISIONAL logic** (D-006/D-028) — derive the bound `ResourceArm` + capability bit from `(sense, phenomenon, form, depth_band)` via integer reduction in technology.rs; NOT a `ConstantsTable` field ⇒ NO constants-content fingerprint move, NO atomic 5-part edit, NO schema bump. `conserved_arm_magnitudes()` stays byte-identical (still the four existing arms, paired transfer_arm, D-040/D-044).
- **OQ-2 (D-048#4 StepCtx shape):** add the grid to **`StepCtx<'g>` carrying a borrowed `&'g Grid`** (ages-engine takes a new dep on the std-only leaf `ages-grid` — no cycle); the `Engine::advance`/`propose_fluxes` METHOD signatures are UNCHANGED (grid arrives inside the existing `&StepCtx`). Accept the `StepCtx` lifetime ripple across `RunCtx::step_ctx`/`step_with`/`fire_tier`/`EngineSlot` + every ctx-builder call site (cli + harnesses) — the host builds the Grid once from `header.grid` and lends `&grid`. Only civilizations.rs USES it; all other engines compile untouched.
- **OQ-3 (golden re-bless):** CONFIRMED no committed/CI determinism BASELINE outside `harness/` (only the self-referential same-seed byte-identity tests `full_set_golden.rs`/`golden_seed.rs`; no `.golden`/`.snap`/`.ndjson` fixtures). D-048#4 needs NO fixture re-bless — only in-test EXPECTED-value updates (chain→grid frontier assertions) + any technology.rs unit tests pinning old form-keyed capability bits (D-047).
- **OQ-4 (AC-P3-02 equivariance):** the L64 cell-keyed carve narrowing is **DOC-ONLY** — real-grid adjacency does NOT change the equivariance class (influence is per-civ, total-preserving, read-old from `prev`; `home_cell = civ%n_cells` unchanged; no same-step cross-civ field coupling). No new equivariance obligation. The D-048#4 implementer MUST re-verify the existing AC-P3-02 permutation + co-located tests still pass + document the carve referencing grid neighbors.
**Dependency order:** D-049 (in flight) → D-047 (engine-only, technology.rs + harness/oracle re-key) → D-048#4 (cross-cutting StepCtx; do last over a settled tree). SERIAL (shared ages-engines crate). Then full re-gate + FOCUSED re-audit of F-M5-2 (D-047) + F-M5-3/AC-P3-02 (D-048#4).

## D-052 — CHANNEL_BUCKETS=2 (parity-only channel resolution) is an ACCEPTABLE noted-residual, capped by the frozen 32-bit basis (M5R re-audit, 2026-06-07)
**Q:** D-047 keys capability on channel content but at `CHANNEL_BUCKETS=2` (channels distinguished only by `parity(sense^phenomenon)`). Acceptable, or insufficient (effectively still form-keyed)?
**R:** ACCEPTABLE (re-auditor GO). It PROVABLY splits roads by channel (same form+depth, different channel → different bit AND arm — tested), so it is NOT effectively form-keyed. The parity coarseness is a HARD consequence of the frozen `TECH_CAPABILITY_BASIS=32` (`capability_bit = (form_id*DEPTH_BANDS+depth_band)*CHANNEL_BUCKETS + bucket`; a 3rd bucket overflows the basis — bit 32 already hits the boundary). Finer channel resolution requires WIDENING the basis = a constants/schema change (moves the fingerprint) — a legitimately-deferred future task (`TECH-CHANNEL-RESOLUTION`), tracked, NOT blocking. The engine-only D-047 delivers channel-keyed capability faithfully at the resolution the frozen basis affords.

## D-053 — Remove GitHub Actions CI entirely; local `cargo` gates are the sole verification (user-directed, 2026-06-07)
**Q:** PR #9's CI failed at the INFRASTRUCTURE level — every run (incl. an empty no-op commit, runs #168–#173) "completed: failure" in ~4s with NO logs, i.e. jobs never executed (checkout+build+test is minutes). Diagnosis: GitHub Actions provisioning failure on the private repo — exhausted Actions minutes / a billing or spending cap (the 71-commit M5 build + nightly mutation cron burned the quota; PR #8 passed hours earlier). The CODE is clean: every gate passes locally on the pinned 1.94.1 toolchain (fmt, clippy -D warnings, build/test --locked under RUSTFLAGS=-D warnings, conserve-testonly, `cargo deny check` exit 0) + the independent M5R re-audit is GO. Integration is read-limited (can't re-run: 403; can't read logs: 404).
**R (user directive "Remove all existing GitHub ci actions and tests. I don't pay for it so I don't want to use it"):** DELETE `.github/workflows/ci.yml` (the only workflow) — no more GitHub Actions CI (the paid, now-failing-at-provisioning infra). **Scope: only the GitHub-HOSTED CI is removed.** The repo's LOCAL `cargo test`/`clippy`/`fmt`/`deny`/`mutants` suite is KEPT INTACT — "tests" in the directive = the CI-run jobs (the workflow), NOT the local test suite, which costs nothing, is the project's correctness/determinism/conservation/audit backbone, and remains the verification mechanism (run locally + by the build's implement→critic→audit loop, as it already is). With CI gone, PR #9's only blocker (the infra-red CI gate) is removed → merge proceeds on the local-gates-green + re-audit-GO evidence. Going forward: verification is the autonomous build's own local gate-running + fresh-critic/audit loop; no GitHub Actions.

## D-054 — EXCLUDE feed_schema_version from the constants-content fingerprint (fresh decision panel, 2026-06-07)
**Q (M6/P4 Wave-1 gate):** `crates/constants/src/lib.rs:326` folds `feed_schema_version` into `canonical_bytes()`, the buffer `constants_content_fingerprint()` hashes. So `constants_content_fp` (→ `reproduce_key`, header.rs:228-234) transitively carries the feed-layout axis: a feed-only bump (1→2) MOVES `reproduce_key` — exactly the NF-6 defect header.rs:224-226 swears it avoids, and the opposite of REQUIREMENTS.md:2628-2630's "fourth identity axis DISTINCT from the constants-content fingerprint." Fix (exclude it) or keep status quo? The M6 Planner recommended deferring ("out of P4 scope; it moves the fingerprint").
**R (panel proposer→critic→judge: FIX):** EXCLUDE `feed_schema_version` from `canonical_bytes()` — delete the line-326 append; keep `draw_schema_version` (325, pins kernel draws) and `constants_schema_version` (327, versions run-determining constant LAYOUT → genuinely affects identity). Feed version is the projection-layer interloper (it never affects kernel arithmetic — the feed is read-only, never writes back; REQUIREMENTS.md:2620). The Planner's defer objection is OVERRULED: P4 re-baselines the golden ONCE for the feed bump + engine-set advance regardless, so the fix rides the in-flight re-baseline at the cost of ONE extra fingerprint delta — strictly cheaper now than a second standalone re-baseline later. The in-tree test `header.rs:311-333` is the smoking gun: it only "proves" the split by mutating `h.feed_schema_version` on an already-built header (line 321), bypassing `Header::new` (which reads feed from the table, line 211) — a configuration the production path can never reach.
**Obligations (folded into P4-FEED-SCHEMA — one atomic byte-layout edit in the file it already owns):**
- (a) Remove the line-326 `feed_schema_version.to_be_bytes()` append. **BUMP `CURRENT_SCHEMA_VERSION` 4→5** (lib.rs:240) — removing a field from `canonical_bytes()` is a byte-layout change the doc at lib.rs:313-318 mandates a `constants_schema_version` bump for. Update the length-assert (lib.rs:616-656): 278→**276** bytes (one u16 removed), and the `3*u16`→`2*u16` schema-versions narrative.
- (b) Owner: **P4-FEED-SCHEMA** (already edits constants/lib.rs, bumps feed_schema_version 1→2, re-baselines the golden). Do NOT spin a separate task (that forces a second re-baseline).
- (c) New ACs: **AC-D054-01** — two headers built through `Header::new` from constants tables differing ONLY in feed_schema_version (1 vs 2): assert `render_key` differs AND `reproduce_key` IDENTICAL AND `constants_content_fp` IDENTICAL (the test header.rs:311-333 could not write). **AC-D054-02** — a record written at feed v1 reproduces against a build at feed v2 otherwise identical (reproduce gate admits). **AC-D054-03** — a new-feed record render-gates on render_key/feed_schema_version only.
- (d) Tests to update: `lib.rs:582-607 schema_versions_are_distinct_axes` (remove the feed perturbation arm; keep draw + constants_schema_version arms; rewrite the doc — content fp folds draw + constants_schema_version ONLY); `lib.rs:616-656` length-assert (278→276); `lib.rs:707-768 decode_canonical` + round-trip (remove the feed read at line 711; supply feed from a fixed default when reconstructing — the decoder is #[cfg(test)]-only, no production impact); `header.rs:311-333` (replace the direct-field-mutation workaround with construction through Header::new from a feed-bumped table — this becomes AC-D054-01's home; delete the false caveat at 314-316). Extend the canonical-bytes contract doc (lib.rs:313-318) to note feed_schema_version is deliberately NOT serialized here (projection-layer axis carried separately on the header), citing D-054.
**Gate note:** unblocks M6 Wave 1. Post-fix verify `cargo test -p ages-constants` + `cargo test -p ages-world header::` green and the golden harness re-baselined exactly once.

## D-055 — CLI render verb surface (orchestrator default, ambiguity #2, 2026-06-07)
**Q (OQ-1):** `ages render <record>` vs `--replay-narration`/`--cli viewport`/`--narration` for the P4 telling entry point?
**R:** Adopt `ages render <record> --telling {history|live|prose}` (default `history`) as the canonical verb, treating the doc flags as aliases. Minimal new arg surface; keeps the existing P0 `render` subcommand name + its `classify_at` census path. Owned by P4-CLI-WIRE.

## D-056 — Planet-card scope: render only modeled scalars; placeholder + defer the rest (orchestrator default, ambiguity #3, 2026-06-07)
**Q:** Several planet-card scalars (moon count, orbital period, obliquity) may not yet be header/WorldState fields. Invent them in the renderer?
**R:** NO — REQUIREMENTS.md:2651 forbids the renderer authoring new kernel facts. For P4 render ONLY planet-card scalars already present in the header/committed state (dynamo_state, tectonic/climate mode, atmospheric constituents from volatile arms/pressure); emit a stable "not-modeled" placeholder for any scalar not yet a kernel field, and file a deferred follow-up (`PLANET-CARD-SCALARS`, M7-adjacent) if the auditor requires full fidelity. Owned by P4-HISTORY-MAPS (planet-card framing).

## D-057 — Live-view test stream = the same in-memory Vec<Event> (orchestrator default, ambiguity #4, 2026-06-07)
**Q:** Where does the live view get its stream in tests (feed-in-motion vs on-disk record), and is interactive terminal I/O an acceptance criterion?
**R:** The live view consumes the SAME `Vec<Event>` the writer serializes (in-memory), proving the one-shared-projection invariant STRUCTURALLY (the feed is the record in motion — REQUIREMENTS.md:2615-2619). A real interactive terminal driver is a thin wrapper NOT gated by an AC (no AC requires interactive terminal I/O — only that the projection is identical and read-only). Owned by P4-LIVE-VIEW.

## D-058 — Mutation/coverage bars for the template-heavy tellings crate (orchestrator default, ambiguity #5, 2026-06-07)
**Q:** Rendering code is template/string-heavy (LEARNINGS §E acceptable-uncovered + equivalent-mutation classes apply); hold the standard bars?
**R:** Hold the standard ≥90% line / ≥80% mutation bars on the LOGIC fns (feed_read parsing, labels mapping, gate decisions, highlight selection) but JUSTIFY template-string-formatting survivors in a new `build/MUTATION-P4.md` rather than contorting tests, consistent with §E. The split-gate + verbatim-label + determinism logic must be genuinely mutation-covered; pure prose-assembly formatting is the documented acceptable-survivor class.

## D-059 — Four per-civ render scalars (population, surplus reserve, life expectancy, founding year) are genuinely UNMODELED → D-056-class deferral + follow-up schema task (orchestrator, P4-FEED-SCHEMA critic-B finding, 2026-06-07)
**Q:** REQUIREMENTS L2674/L2715 list seven per-civ group scalars for the feed/keyframe: cohesion, surplus reserve, life expectancy, founding year, population, claimed-cell count, tool count. The domain critic confirmed: cohesion (band) is in CivState ✓; claimed-cell count is derivable from committed `influence` ✓ (fixed now); tool count is derivable from committed `tech_capability` popcount ✓ (fixed now); but **population (per-civ), surplus reserve, life expectancy, founding year have NO committed WorldState source** — per-civ population is not committed (lineage_population is per-(cell,slot), not civ-attributed); surplus reserve is computed INSIDE the Belief engine (per_capita_surplus_band) but never committed to WorldState; life expectancy is not modeled (mortality is per-cell death magnitude); no per-civ founding-tick field exists. Invent them in the renderer (forbidden, §C/L2651), or defer?
**R:** DEFER as a D-056-class honest gap — the renderer mirrors only committed state; these four are NOT committed, so the renderer does NOT fabricate them (no placeholder inside CivRender either; their ABSENCE is the honest signal). This is a KERNEL (P3 civ-engine) modeling gap, not a P4 rendering gap. Open a follow-up **CIV-RENDER-SCALARS** task (a WorldState schema change: commit per-civ founding-tick, a surplus-reserve band, a per-civ population aggregate, and a life-expectancy band from the civ engine) for the M6 milestone AUDITOR to rule on — the auditor (reading REQUIREMENTS) decides whether these must be committed before M6 closes or are acceptably deferred to a P3-amendment. The three derivable scalars (claimed-cell count, tool count, plus the capability state itself) ARE fixed now in P4-FEED-SCHEMA (BLOCKER-1/2 + MAJOR-1). Rationale for not blocking: P4's job is faithfully PROJECTING committed state; it cannot project state the kernel never commits, and widening the civ engine's committed per-civ scalar set is out of a projection task's scope.

## D-060 — PR + merge at each remaining milestone boundary; PAUSE before the next milestone (user-directed, 2026-06-07)
**Q:** The user directed: "Pause and pr and merge before m7." How to sequence milestone completion vs. the next milestone from here on?
**R:** At the completion of EACH remaining milestone (M6 now, then M7, then M8), after the milestone's audit loop returns a clean pass: open a PR for the work, merge it, and PAUSE before opening the next milestone. This restores the phase-boundary PR+merge+pause discipline used earlier (D-023 after P1, D-034 after P2). Concretely: M6/P4 → PR+merge → pause → M7/P5 → PR+merge → pause → M8/TUI → PR+merge. The standing D-025 run-to-completion is thus scoped to WITHIN a milestone; the boundary is a deliberate checkpoint. (No GitHub CI on the PR — D-053; the merge proceeds on local-gates-green + the independent milestone audit GO.)

## D-061 — The full interactive TUI is a DEDICATED milestone M8, sequenced AFTER M7/P5 (user decision, 2026-06-07)
**Q:** REQUIREMENTS-TUI.md (87 KB) is a first-class spec. M6/P4 currently builds the live-view as a pure deterministic RENDERER (D-057), not the full interactive terminal application (live dashboard, panels, keybindings, seek/scrub, raw-mode event loop). Build the full TUI inside M6, or as its own milestone, and when?
**R (user chose "Full TUI as its own milestone"; orchestrator recommends + user-confirmed M8 ordering):** The full interactive TUI is its OWN dedicated milestone **M8**, sequenced AFTER M7/P5 (NOT folded into M6, NOT before M7). Rationale: (1) M7/P5 (outcome-census calibration + standing acceptance) is the design's defined TERMINAL simulation phase and stays next; (2) the TUI is a read-only presentation layer over the record, off the simulation critical path, best built on a COMPLETE + CALIBRATED system; (3) M6 still ships the live-view RENDERER (deterministic frames + verbatim labels + decoupled pacing per D-057), so M8 builds on a working live projection, not from cold. Updated phase ladder: P0(M1) → P1(M2) → P1.5(M3) → P2(M4) → P3(M5) → P4(M6←here) → P5(M7) → TUI(M8). M8 will be decomposed (a fresh Planner pass over REQUIREMENTS-TUI.md) when it opens, after M7 PR+merge+pause (D-060). The TUI MUST honor the pure-view invariant (read-only over the record/feed, no write-back), the no-LLM/no-network rule, and verbatim archetype labels (N-9a) — the same structural disciplines as the other tellings.

## D-062 — Render-feed completeness in M6: MODEL the 4 per-civ scalars now (1 additive v2 pass); DEFER the 4 planet-card scalars (fresh decision agent, user-prompted "fix before moving on", 2026-06-07)
**Q:** Several render-feed scalars REQUIREMENTS enumerates are deferred because the kernel doesn't commit them (D-059 per-civ ×4; D-056 planet-card ×4). M6 is mid-build on feed_schema_version=2 with NO v2 record shipped yet, so a field added NOW = one additive v2 pass, but added AFTER M6 merges = a 2nd version bump (v2→v3) + re-opening event.rs/projection.rs/tellings + golden re-baseline + duplicate critic/audit. Per field: model-in-M6 or keep-deferred?
**R (proposer→critic→judge):** PRINCIPLED SPLIT, not a compromise.
- **MODEL-IN-M6 (4 per-civ scalars)** — REQUIREMENTS L2673-2676 + L2715 name cohesion/surplus-reserve/life-expectancy/founding-year/population/claimed-cell-count/tool-count as a FLAT MANDATORY list (twice; no "such as" hedge); L2728 INDEPENDENTLY names surplus reserve as keyframe-CARRIED. All four are within the SAME P3 civ engine the M6 feed already touches (in-crate, NOT cross-phase), and the v2→v3 second-bump cost dominates:
  - **population** = MODEL (DERIVABLE, zero kernel change): Σ lineage_population() over the civ's claimed cells, in the existing project_civ loop (same pattern as claimed_cell_count).
  - **surplus reserve** = MODEL (new committed per-civ BAND, D-006): the strongest-worded field (named twice + "IS carried by the keyframe"); civ-engine already has SURPLUS_THRESHOLD/ResourceStatus.
  - **founding year** = MODEL (new committed founding-tick u32 set on Dormant→Rising; a year is a number, not a band).
  - **life expectancy** = MODEL (new committed per-civ BAND, D-006, aggregated over committed per-cell mortality on claimed cells).
- **DEFER (4 planet-card scalars: moon count, obliquity/axial-tilt, rotation/day-length, orbital-period)** — REQUIREMENTS L2657-2661 scopes these as ONCE-PER-RUN STATIC FRAMING (not per-frame/keyframe state), so a post-M6 add does NOT carry the per-frame keyframe-layout bump pressure; they require a disproportionate P1 CROSS-PHASE reach-back into Star/Interior + Header (moon count + obliquity not modeled at all; day-length/orbital-period not committed as scalars — only spin/orbital arms + per-cell phase); already deferred under D-056 with the PlanetCardPlaceholders{modeled:false} NOT-MODELED placeholder standing. Keep on the D-056 PLANET-CARD-SCALARS (M7-adjacent) follow-up; do NOT open a P1 reach-back inside M6.
**ACTION:** ACTIVATE CIV-RENDER-SCALARS (re-scoped to the 4 per-civ fields) as an M6 task sequenced AFTER P4-EDGE-PROJ/P4-EMIT-WIRE and BEFORE P4-ENGINE-SET-ADVANCE (so the golden re-baseline + Wave-3 tellings see the COMPLETE payload) — one additive change at feed_schema_version=2, NO second bump. Watch the §C WorldState-encapsulation audit + the §E with_dims positional-literal break when adding CivState fields.

## D-063 — Founding-year is set-once per civ SLOT; succession-as-new-civ identity deferred to the auditor; acceptable PROVISIONAL render abstractions recorded (orchestrator, CIV-RENDER-SCALARS critic-B, 2026-06-07)
**Q:** CIV-RENDER-SCALARS set founding_tick once at Dormant→Rising and a comment justified it as "a succeeded civ KEEPS the original founding (succession = continuation)." The fidelity critic flagged this as BACKWARDS vs REQUIREMENTS (L2334-2335 "a succession is a surplus-gated RE-founding"; L2266 "Babylon rose where Sumer had been" — a successor's founding year is NOT the predecessor's). It is currently INERT (the `Succeeded` phase is terminal, never re-entered, so founding_tick is written exactly once per civ SLOT). Behavioral bug or comment-only?
**R:** COMMENT-ONLY fix (behavior is correct). RULE: each civ SLOT founds ONCE at its own Dormant→Rising committed tick. A REQUIREMENTS-style succession (a new civilization rising where an old one fell) is faithfully realized as a DIFFERENT civ slot's own Dormant→Rising — which correctly stamps its OWN founding tick — NOT the same slot inheriting the predecessor's. The misleading "inheritance/continuation" justification is corrected (fixer). WHETHER the P3-CIV engine genuinely spawns a successor civ slot (the Babylon-where-Sumer-was identity) vs. leaving `Succeeded` as a dead terminal is a P3-CIV MODELING question flagged for the M6 milestone AUDITOR (and possibly a P3-amendment) — out of scope for this render task; the render correctly stamps whatever the engine commits.
**Acceptable PROVISIONAL render abstractions (recorded for the auditor, NOT defects):** (1) surplus_reserve reads the HOME-fold cell (civ%n_cells) resource status — a per-civ proxy, not a claimed-cell aggregate — and is an INSTANTANEOUS status read, not the leaky-accumulator "reserve" L2728 literally implies (acceptable qualitative band, D-006). (2) per-civ population sums the WHOLE-cell biosphere population over claimed cells (territory-population ≈ biosphere population — over-attributes non-civ biomass), the best derivable proxy since the kernel commits no per-civ cohort (D-059/D-062). Both are doc-noted in the code for the auditor; tightening either would need a P3-CIV commit of finer per-civ state (the CIV-RENDER-SCALARS / future-schema track).

## D-064 — Tellings record reader (P4-FEED-READ) uses serde_json + tellings-local Deserialize view structs (Option B); scaffold "no serde" was an over-statement (fresh decision panel, 2026-06-07)
**Q:** How should `crates/tellings/src/feed_read.rs` deserialize the now-deeply-nested render-feed NDJSON (header + keyframe RenderState with global/atmosphere/per-cell-map/biosphere[K-slot]/civs[]/standing_relations/knowledge[]/figures[] sub-objects)? (A) std-only hand-rolled parser (D-003); (B) serde_json IN tellings with its own Deserialize view structs; (C) the edge owns a bidirectional wire format (DTOs derive Serialize+Deserialize, tellings → ages-edge).
**R (proposer→critic→judge: Option B).** **C REJECTED:** `cargo tree -p ages-edge` is the ENTIRE kernel (ages-engine → conserve/schedule/grid/numerics + ages-record + the catch_unwind/FP-thread run path); `tellings → ages-edge` would drag the kernel into the pure-view LEAF, directly violating the frozen tellings invariant ("depends on NO engine/scheduler/kernel crate; never re-runs the sim — re-render only") — a real §7-DAG/layering breach, not a doc nit. C's "single source of truth" payoff is also illusory: the RenderState element types (CellBiosphereRender/CivRender/…) are NOT re-exported from the ages_world root, so the read side needs tellings-local view structs regardless. **A REJECTED:** a correct, no-panic, byte-faithful hand parser for the deep tree (arrays of objects, K-slot arrays, civs[]/knowledge[]/figures[], escaping) is hundreds of lines of fragile edge-case-prone code — a real AC-P4-01 correctness/maintenance hazard for zero AC-mandated benefit (the flat-line CLI scanners can't handle it). **B chosen:** keeps the clean leaf layering (tellings depends DOWN only on ages-world + ages-constants + serde/serde_json — NO engine/edge/network/LLM/classifier), robust deterministic deserialize-into-typed-struct (order-independent, NO serde_json::Map on the read path → AC-P4-01 byte-identity safe; re-render reads stored values, never re-runs the kernel → no FP-chaos).
**Directives for P4-FEED-READ:** (a) add `serde`+`serde_json` to crates/tellings/Cargo.toml; add NO edge/engine/kernel/network/LLM/classifier dep; (b) feed_read defines tellings-local `#[derive(Deserialize)]` view structs (HeaderView, EventView `#[serde(tag="type")]`, the RenderStateView sub-tree) whose tag strings + field order MATCH projection.rs exactly (the feed-versioned wire contract); (c) **CORRECT the scaffold firewall doc** in crates/tellings/Cargo.toml + lib.rs + feed_read.rs from "no serde" → "no LLM / no network / no subgraph-classifier" (the real AC-P4-03/04 absence; the cargo-tree acceptance asserts no network/LLM/ages-classifier/ages-engine/ages-edge — serde/serde_json/itoa/ryu/memchr permitted); (d) version-gate on `feed_schema_version` at header-parse time vs ages-constants `CURRENT_SCHEMA_VERSION`, refusing a mismatch as a returned `FeedReadError::FeedSchemaMismatch` VALUE (NF-7), never deserializing the keyframe payload on mismatch — the split gate (D-054, gate ONLY on the render key); (e) do NOT add Deserialize to the edge DTOs; leave the CLI reproduce.rs/render.rs flat-line scanners untouched (D-003 still applies to the thin CLI runtime). Hold the D-058 mutation/coverage bars on parse+gate logic.

## D-065 — Real label-namespace collision at 0x7E00 (interior tectonic vs technology capability-rung) surfaced by P4-LABELS (orchestrator, 2026-06-07)
**Q:** P4-LABELS (which freezes the canonical P4 label table) found `crates/engines/src/interior.rs:108 TECTONIC_BEAT_BASE = 0x7E00` (the Stagnant-mode tip, offset 0) COLLIDES with `crates/engines/src/technology.rs:142 CAPABILITY_RUNG_BEAT_LABEL = 0x7E00`. Both engines are in production `full_p3_set`, so the two distinct beat KINDS can co-occur and the renderer cannot disambiguate from the id alone — a genuine fidelity defect in the ENGINE label namespace. (The brief's claimed Life/geology 0x7D00 collision was NOT real — abiogenesis is a single id 0x11FE.)
**R:** The RENDERER (labels.rs) handles it honestly NOW (a "contested" string naming BOTH owners — not silently merged). The ENGINE-side fix (re-assign one colliding const to a distinct band so the frozen P4 label namespace is unambiguous) is a small P3-engine const change + a relative-golden re-verify; since P4 is FREEZING the label table, fixing it before M6 closes is compounding-optimal (an ambiguous id in a frozen table is a latent defect). PENDING the P4-LABELS critic confirming the collision is real + can co-occur; then open a small `LABEL-NAMESPACE-COLLISION-FIX` task (re-assign technology CAPABILITY_RUNG or interior tectonic base to a free band + update the labels.rs table entry + re-verify golden self-consistency), sequenced before P4-INTEGRATION. If the critic finds they CANNOT actually co-occur in a single run, downgrade to a doc-note for the auditor.

## D-066 — MUTATION-P4.md is a milestone-completion deliverable, not a per-task artifact (orchestrator, M6 Wave-3 PROSE-critic MINOR, 2026-06-07)
**Q:** The P4-PROSE critic flagged that build/MUTATION-P4.md (mandated by D-058 to justify template-string mutation survivors) does not exist — a wave blocker?
**R:** DISMISS as not-a-wave-blocker. Per M6-PLAN.md "Milestone completion", mutation testing is scoped to the code changed in the milestone and runs at MILESTONE CLOSE (after all waves clean), not per-task. MUTATION-P4.md is authored THEN, aggregating the acceptable-survivor justifications each task recorded (PROSE's phrase-table/format-string survivors per L80; HISTORY-MAPS/LIVE-VIEW likewise). The obligation is tracked and discharged in the M6 milestone gates, consistent with how MUTATION-M3/M4/M5-DEEPEN were produced at their milestone boundaries. The per-task SELECTION/gate/label LOGIC is already mutation-relevant test-covered (verified by the critics).

## D-067 — CLI render dispatch: tellings render from feed_read::RecordView; the live telling reconstructs Vec<Event> via a CLI-local adapter (orchestrator, M6 Wave 4 CLI-WIRE, 2026-06-07)
**Q:** `ages render <record> --telling {history|live|prose}` (D-055) must dispatch into ages-tellings WITHOUT re-running (re-render only, AC-P4-01). history/prose take `&feed_read::RecordView`, but the live telling's frozen API is `render_live(events: &[ages_world::Event], pacing)` (D-057/D-061). How does the CLI feed the live view from a STORED record without reopening the done live.rs or re-running the kernel?
**R:** All three tellings render off the on-disk re-render path: the CLI reads the file, calls `ages_tellings::feed_read::parse_record` ONCE (this applies the split version gate — a feed_schema_version mismatch returns a value, NF-6/NF-7), then:
- history → `history::render_history(&rv)` (+ `maps::render_maps(&rv, MapViewport::default())`),
- prose → `prose::render_prose(&rv)` (+ `highlight::render_highlights(&rv)`),
- live → reconstruct `Vec<ages_world::Event>` from `&rv` via a CLI-LOCAL pure adapter in render.rs (`view_to_events`), mapping EventView→Event and RenderStateView→RenderState field-for-field (the view mirrors RenderState field-for-field; enum tags parsed from the verbatim strings via the inverse of edge's tag fns; FigureView Vec→FixedCap<FigureSlot>), then `live::render_live(&events, LivePacing::default())`.
The adapter keeps the live telling on its frozen `&[Event]` API (no reopening live.rs), keeps the (re-render-only) reconstruction in the CLI layer, and is pure/deterministic (no kernel re-run). It MUST be drift-guarded by a round-trip test (seed a WorldState → RenderState → Event → edge-serialize → feed_read parse → view_to_events → assert the reconstructed RenderState equals the original committed RenderState). classify_at/outcome_label stay public (the census harness calls the FUNCTION directly, not the CLI verb) — unbroken. Default `ages render <record>` with no --telling = the history telling (documented in USAGE).

## D-068 — SUPERSEDES the live-telling half of D-067: the live telling re-renders DIRECTLY from RenderStateView (orchestrator, M6 Wave 4 CLI-WIRE critic MAJOR, 2026-06-07)
**Q:** D-067 routed `ages render --telling live` through `view_to_events`→`render_state_from_view` (reconstruct ages_world::RenderState via WorldState::with_dims+from_committed). A fresh critic confirmed this is LOSSY: conserved-arm-derived fields (atmosphere O2/CO2/volatile, nutrient, per-cell+per-civ population, biosphere biomass) have no public WorldState writer and reconstruct to genesis-zero, which live::render_frame VISIBLY PRINTS — so the live telling disagreed with history/maps/prose on the SAME record (AC-P4-02 violation). Keep the lossy seam (accept genesis-zero) or fix?
**R:** FIX, superseding D-067's live path. The live telling now renders DIRECTLY from the parsed `feed_read::RecordView` via `live::render_live_from_record(&RecordView, LivePacing)` — exactly like history/maps/prose — with NO ages_world::Event round-trip, so every stored field (incl. the previously-dropped atmosphere/population) is rendered FAITHFULLY. The lossy `view_to_events`/`render_state_from_view`/all `*_from_tag` inverters + the masking drift-guard test are DELETED. The frozen `render_live(&[ages_world::Event], LivePacing)` API is KEPT for the D-057 in-memory streaming case (the live dashboard / M8) and the one-shared-projection cross-check. Regression locked by `from_record_renders_atmosphere_and_population_faithfully` + `from_record_agrees_with_history_on_the_same_view` (tellings) + `live_telling_renders_atmosphere_faithfully_not_genesis_zero` (cli end-to-end). PRINCIPLE (L83): a re-render telling must render directly from the stored view, never round-trip through a kernel type whose fields are re-derived from conserved arms with no external writer.


## D-069 — Corpus size M, rarity-floor N, family-wise α, reduced census grid (decision panel, 2026-06-08)
**Q:** What corpus size M, per-extreme rarity floor N, family-wise α, K rarity-check count, and grid choice make the AC-P5-02 census test computationally tractable as a standing `cargo test` while keeping M ≫ N with ~20-30 expected count per check AFTER α-correction?
**Measured cost (load-bearing):** one full production-grid `ages run` (n_cells_default=10,242, DEFAULT_STEPS=192) = ~9-11 min (555.7s & 640.1s), ~490 MB NDJSON → full-grid corpus intractable. Reduced-grid (192 steps): 16 cells 1.2s; 64 cells 1.55s; 162 cells 3.84s; 320 cells 12.3s; 642 cells 33.5s (super-linear above ~162 from O(n_civ²)/adjacency).
**R (proposer→critic→judge):** Adopt the AC-P15 reduced-grid precedent (run.rs:233-238 already runs 16 cells for the unit suite) — census preserves the FULL gate chain, NF-1, DEFAULT_STEPS=192. **Census grid = 64 cells (~1.55s/run); always-on smoke corpus M_smoke=256 (~7 min); opt-in deep corpus M_deep=4,096 (~1.75h) behind `#[ignore]` + a `census-deep` feature gate.** Per-extreme floors "≥ once per N seeds": common tips N≈64; rarest (intelligence/civilizational, diffuse mind) N up to ~512. K ≈ 16 floored checks. α=0.05 family-wise, Bonferroni → α/K≈0.0031/check. Math: M_deep=4,096 with realized rate chosen for ~25 expected counts after correction; exact one-sided lower binomial bound at α/K=0.0031 still clears the 1/512 floor with margin. M_smoke=256 sizes the COMMON-class bands (AC-P5-01) + non-vacuity spread, NOT the rarest floor. **Critic:** 64 cells ≠ production 10,242; rare extremes may be suppressed/distorted → census passes on a grid no user runs. **Judge:** accept reduced grid (only tractable option, same kind as AC-P15 / run.rs:238) BUT (a) freeze the grid as a versioned census constant in T6 (reproducible/auditable), (b) evaluate T2's non-vacuity spread AT the census grid so a collapsed distribution fails loudly, (c) gate rarest floors behind M_deep, M_smoke always-on; if a rare extreme is unreachable at 64, escalate to 162 cells (~3.8s/run; M_deep~4.4h) before abandoning a floor. RATIFIED: grid=64, M_smoke=256, M_deep=4096, N∈{64..512}, K≈16, α=0.05→α/K≈0.0031, ~25 expected/check after correction.
**ACTION:** T2 reads grid + M_smoke + M_deep + enumerated seed list from versioned source; T4 implements the exact one-sided binomial lower bound at α/K=0.0031 over the deep corpus; T6 freezes census_grid_cells=64, corpus_size_smoke=256, corpus_size_deep=4096, family_wise_alpha=0.05, per-extreme floor-N array. Deep census `#[ignore]`/`census-deep`-feature; smoke census always-on.

## D-070 — Named-extreme list + per-outcome-class target bands (decision panel, 2026-06-08)
**Q:** Enumerate the exact outcome classes + named extremes P5 grades, with concrete target bands + rarity floors, each tied to a committed record value.
**R (proposer→critic→judge):** Grounded in REQUIREMENTS L14-18 + the committed record API. **Outcome classes (AC-P5-01 two-sided bands, corpus fractions; PLACEHOLDER centers, T6-frozen):** Dead 0.55±0.15; Frozen 0.12±0.08; Boiled 0.12±0.08; Microbial(life-bearing, no mind) 0.18±0.10 (bulk = death/simple, REQUIREMENTS L14). Read via: Dead/Frozen/Boiled = `RenderState.map.surface_temp` aggregate (lifeless branch); Microbial = `CommittedEpochClass` Biospheric*. **Named extremes (AC-P5-02 one-sided floors), each → committed value:** (1) INTELLIGENCE/civilizational — `RenderState.n_civ>0` AND `CivRender.capability` popcount ≥ tool-count threshold / `KnowledgeSummaryRender` confirmed-node count >0; floor ≥1/512. (2) Runaway greenhouse (Boiled) — surface_temp aggregate > boiling; ≥1/64. (3) Snowball (Frozen) — surface_temp < freezing; ≥1/64. (4-6) Tectonic-fork — `WorldState.tectonic_mode`/`GlobalRender.tectonic_mode` ∈ {Mobile,Stagnant,Episodic}; each ≥1/64 (Episodic ≥1/256). (7-9) Mind-type parity (AC-P5-03) — `WorldState.mind_type` ∈ {Solitary,Hive,Diffuse}; each own coordinate, ≥1/512. (10-12) Foundation parity — AC-P3-04 antichain k_clusters ≥ k_floor over `CivRender.capability` unions via the existing antichain grader (harness/oracle/src/antichain.rs). (13+) Chemistry parity — **HONESTY CORRECTION:** NO committed discrete solvent-identity enum exists; graded via committed PROXIES `WorldState.metabolic_tempo` ∈ {Slow,Moderate,Fast} + biosphere trait-distribution corners (`CellBiosphereRender` trait bins), each own coordinate, ≥1/256. **Critic:** SPEC says "each chemistry independently clears its band" but the record has no solvent/biochemistry enum (solvent is per-cell reservoirs, not a label) → grading on an absent field is an over-claim or forces a Climate/Life commit P5 doesn't budget. **Judge:** map chemistry parity to committed proxies (metabolic_tempo + biosphere trait corners) and record explicitly that "chemistry" is graded via these proxies, not a solvent label, until a future task commits a solvent field. All other extremes tie to real committed enums/aggregates verified in source. Centers/widths PLACEHOLDER (T2 fit + T6 freeze); the LIST + committed-value bindings ratified now (T1/T3 prerequisite).
**ACTION:** T1 emits these labels from the cited committed fields (surface_temp aggregate → Frozen/Boiled/Dead; n_civ+capability+knowledge → Intelligence). T3 creates one band/class + one rarity-floor/extreme + per-coordinate parity (mind_type/tectonic_mode/metabolic_tempo) + the antichain tooth. T6 freezes centers/widths/floor-N. "chemistry = committed-proxy" honesty note recorded for the auditor.

## D-071 — Scope of what the P5 fit actually tunes (decision panel, 2026-06-08)
**Q:** Given 63/71 ledger DoFs are inert SourceConst (AUDIT M3 Area 1; D-028), what does the honest P5 fit tune, and what happens when a band is unreachable?
**R (proposer→critic→judge):** Ratify M7-PLAN §1 G2 / OD-3: the honest fit tunes (a) the calibration-table BANDS (gate_bands, census target-band centers/widths, rarity-floor N, thermal thresholds), (b) the LIVE substrate levers (the 8 `LiveTableField` rows the solver actuates per D-028, principally n_sub + stub k_* levers), (c) the SYMBOLIC census constants (k_floor, n_foundations, M/N/α, census grid). It VERIFIES the realized census lands inside those bands; it does NOT re-tune the 63 SourceConst engine consts (engines hardcode physics, don't read ConstantsTable — D-028). **Critic:** if the fit only tunes bands + a few levers, "fitting the census" ≈ "drawing bands around what fixed engines already produce" → an auditor could read T2/T6 as a tautology. **Judge:** this is the honest framing P5 must STATE, not a defect, PROVIDED bands are non-vacuous and floors genuinely binding (the AUDIT-M3 standard): a band must be tight enough that a degenerate/funnelled census FAILS (F-M3-1/F-M3-2 tightening, T7/T8); rarity floors are one-sided lower bounds a suppressed extreme fails. Anti-tautology guards = AC-P5-03 per-path parity + AC-P5-04 straddle + the T2 non-vacuity spread. Record (per D-001 never-over-claim) that P5 calibrates BANDS+LEVERS+SYMBOLIC-CONSTANTS and verifies membership, not a full engine-const refit. **Unreachable band:** harness reports AC-P5-06 `Verdict::EmptyRegion` (existing solver.rs:131 enum re-used over the real chain) — a DESIGN FAULT, resolved by promoting one engine SourceConst → `LiveTableField` (D-029-style lever-promotion loop) and re-running, NOT by widening the band. EmptyRegion is the valuable signal; widening-to-pass is forbidden.
**ACTION:** This DECISIONS entry states the scope so the M7 auditor reads T2/T6 correctly. T6 calibrates only band/lever/symbolic constants. T11 wires the AC-P5-06 EmptyRegion arm over the real-chain census; an unreachable band triggers the lever-promotion loop, never a band relax.

## D-072 — Schema bump vs value-only freeze for the constants table (decision panel, 2026-06-08)
**Q:** Does T6 append new ConstantsTable fields (bump CURRENT_SCHEMA_VERSION 5→6, redo canonical_bytes length-assert/version-pin/decode-mirror) or reuse existing fields (value-only)? Confirm the split-version-gate invariant.
**R (proposer→critic→judge):** T1/T2/T4 need NEW fields with no existing home — thermal freezing/boiling thresholds (T1); per-extreme rarity-floor-N array + per-class target-band centers/widths (T2/T3); census_grid_cells + corpus_size_smoke/deep + family_wise_alpha (T2/T4). gate_bands[N_GATE_BANDS=4] is a fixed-length basis for the existing gate sensitivities and cannot absorb census target bands without overloading meaning. → APPEND + BUMP 5→6 (M4/M5/D-044/D-054 append precedent, clearest audit trail). **Critic:** a schema bump is heavier/riskier — re-do canonical_bytes length-assert (pins 276 bytes, lib.rs:691), version-pin test (lib.rs:581 ==5), decode_canonical mirror (lib.rs:749), full-workspace `--all-targets` ripple (§G); if fields could fold into existing slots, value-only is cheaper. **Judge:** the new census constants are genuinely NEW semantic fields with no honest existing home — overloading gate_bands/caps would be the over-claim. APPEND + bump 5→6 correct. **T6 mechanical checklist (§G/D-054):** bump CURRENT_SCHEMA_VERSION 5→6; extend canonical_bytes in frozen field-order (append-only, never reorder); update length-assert literal (276 → 276 + new bytes); update version-pin (==5 → ==6); update decode_canonical mirror; extend the history block with the 5→6 entry. **Split-version-gate invariant CONFIRMED:** `draw_schema_version` + `feed_schema_version` UNCHANGED (NF-6) — constants/reproduce-axis move ONLY; only `constants_content_fp`/`reproduce_key` moves (as D-044/D-054).
**ACTION:** T6 bumps 5→6, appends census fields, updates canonical_bytes + length-assert + version-pin(==6) + decode_canonical + history. T1/T2/T4 declare field needs to T6 (placeholders until freeze). T6 AC keeps "draw_schema_version + feed_schema_version UNCHANGED".

## D-073 — Frozen/Boiled wiring (T1) needs no Climate-engine commit (decision panel, 2026-06-08)
**Q:** Does the classifier derive the thermal aggregate from committed per-cell surface_temp (self-contained), or need a new committed per-world aggregate field?
**R (proposer→critic→judge):** Derive inside the classifier from the already-committed `RenderState.map.surface_temp: Vec<f64>` (event.rs:196-197, per-cell mirror of `WorldState::surface_temp`) — T1 self-contained, no Climate/feed-schema change. NOTE the classifier module doc (classifier/src/lib.rs:37-46) is STALE — claims RenderState is empty (`reserved: ()`), but surface_temp is now committed (M6/P4 PerCellMapRender); the P1-DEFERRED `classify_lifeless_thermal` (lib.rs:104-108) can now read it. **Critic:** a per-world aggregate (mean/area-weighted/extremum) computed in the classifier puts the aggregation rule in the reader, not the kernel — two readers could disagree; arguably a committed kernel fact. **Judge:** derive in the classifier (no engine commit) because (a) the classifier is the kernel-side committed-value READER by design (sole dep ages-record), (b) a deterministic pure reduction over committed f64 preserves NF-1, (c) localized single-fn edit, no feed_schema_version bump (NF-6). GUARD: ONE documented deterministic rule — an area/cell-weighted mean of `map.surface_temp`, thresholds = T6-frozen ConstantsTable fields (D-072), defined once in classify_lifeless_thermal. Escalate to a committed per-world aggregate ONLY if the M7 auditor wants it a committed kernel fact. T1 must also FIX the stale module doc.
**ACTION:** T1 reads `RenderState.map.surface_temp`, computes a documented deterministic cell-weighted mean, returns Frozen/Boiled/Dead against T6-frozen thresholds — no Climate change, no feed_schema_version bump; corrects the stale "reserved: ()" doc; declares thermal thresholds to T6 (D-072 5→6 bump).

## D-074 — Census life-onset is gated by MISSING PRODUCTION ABIOGENESIS, not census grid size (decision+investigation + orchestrator-verified, 2026-06-08)
**Q:** What (census_grid_cells, CENSUS_STEPS) makes the outcome distribution non-degenerate (life onsets, intelligence reachable) so AC-P5-01 Microbial + AC-P5-02 intelligence floor are not an empty region — traded against per-run cost?
**Measured (investigation, real full_p3_set sweep, frozen seeds, release):** life-onset = **0% at EVERY config** — grid {64,162,320,642}@192 steps AND steps {192,384,768}@162 cells. Final class = 100% Dead everywhere. Transient snowball ~30-40% (recovers). Per-run cost 1.0s(64)→19.3s(642); 768 steps@162 = 10.6s. Neither more cells nor more deep-time produces ANY life. The D-069/L92 "small grids don't nucleate life, full grid does" premise is FALSIFIED.
**Orchestrator-verified independently:** `ages run --seed 12345 --cells 64` → record carries `n_civ:0` throughout, no biospheric/life/intelligence signal (sterile). REQUIREMENTS L1373-1402 specifies life SHOULD emerge via an abiogenesis soft hazard integrated over alive-time (so sterility is a design GAP). Life engine: the abiogenesis beat fires only on a cohort growing across ABIOGENESIS_THRESHOLD, but the SEED_SLOT reservoir it draws from is filled ONLY via `seed_lineage_population` (`#[cfg(testonly)]`); genesis `with_dims` sets it zero. `n_civ` has no production growth mutator. CONFIRMED: production `ages run` cannot develop life or civilizations at any grid/step budget.
**R (proposer→critic→judge):** ROOT CAUSE is a missing production EMERGENCE LADDER, not the census grid. Do NOT escalate the census grid (no grid clears the floor; 642c/768steps still 0%). KEEP census_grid_cells=64 / CENSUS_STEPS=192 (per-run ~1s). The fix is the D-071/D-029 LEVER-PROMOTION path: wire the production soft-hazard emergence transitions REQUIREMENTS mandates (abiogenesis: genesis primordial SEED_SLOT reservoir + the abiogenesis hazard draw that instantiates life; then complexity / focal-lineage / mind / civ-emergence hazards) so production worlds nucleate the full Dead→Microbial→…→Intelligence range at a calibrated rate. Promote genesis_seed_population (+ abiogenesis rate/threshold) from SourceConst to a LiveTableField lever, draw-modulated, applied by production `from_header`/Life. The AC-P5-02 expected-count math only becomes meaningful AFTER the rate is non-zero.
**SCOPE FLAG (orchestrator → user decision):** this effectively re-opens the P1/P3 life+civ engines (marked done; validated only via testonly fixtures) inside M7, a substantial corrective. Surfaced to the user for the scope/approach call before committing the effort. Until resolved: T6 must NOT freeze census_grid_cells "as the fix" (grid stays 64; freezing is BLOCKED on the abiogenesis lever existing). T3/T4/T5 treat Microbial/intelligence floors as DEFERRED-with-EmptyRegion (AC-P5-06); the thermal (Frozen/Boiled), tectonic, and transient-climate coordinates remain reachable + gradable now.
**ACTION:** corrects D-069's escalation premise (false: production never produces life). Corrects LEARNINGS L92. New task family (the emergence-ladder wiring) pending the user's scope decision.

## D-075 — Emergence-ladder plan ratification: OD-1..OD-8 resolved (orchestrator, 2026-06-08)
**Q:** Resolve the 8 open decisions in build/M7-EMERGENCE-PLAN.md so the emergence-ladder build can proceed.
**R:** RATIFY the planner's defaults, with one refinement (OD-5):
- **OD-1 (complexity reservoir):** non-conserved committed complexity ORDER PARAMETER per slot/cell (no extra reservoir slot; K + conservation ledger unchanged). Adopt a COMPLEX_SLOT only if R3 focal-split needs a distinct stock.
- **OD-2 (mind owner):** the mind engine owns R4 (sets mind_type); keep Life focused on Population. The exact file (science.rs vs senses_minds.rs) is pinned at M7E-MIND dispatch (W-E2) after confirming which engine writes mind_type — not needed for W-E0.
- **OD-3 (census readouts vs feed):** DERIVE census readouts from existing committed fields (mind_type/n_civ/capability/biomass/epoch-class — the D-073 derive-in-reader pattern). feed_schema_version stays UNCHANGED. Only forced to bump if a complexity/focal marker is genuinely underivable — avoid.
- **OD-4 (civ home-cell):** add an EXPLICIT per-civ home-cell field (no index gaps / no civ_ceiling waste); emerge_civilization records it; home_cell reads it. Owned by M7E-GENESIS (state.rs).
- **OD-5 (constants bump ordering) — REFINED, AMENDS D-072:** M7E-SCHEMA does the SINGLE constants_schema_version bump 5->6 appending ALL remaining M7 ConstantsTable fields in one shot — BOTH the emergence levers AND the census constants (thermal thresholds, target-band centers/widths, rarity floor-N array, census_grid_cells=64, family_wise_alpha, corpus sizes) — at PROVISIONAL values. Consequently **M7-CONSTANTS-FREEZE (T6) becomes a VALUE-ONLY freeze** (set the calibrated numbers; constants_content_fp moves via canonical_bytes; NO further schema bump). This supersedes D-072's "T6 bumps 5->6": ONE schema bump for all of M7, T6 freezes values.
- **OD-6 (calibration feasibility — WHOLE-GAME RISK):** the alive-window budget (REQUIREMENTS L607-631) may close too fast for any emergence-rate lever to clear the Intelligence floor. M7E-INTEGRATION MUST report the realized alive-window vs summed gate-crossing time (the census logs alive-time + per-gate crossing tick). PRE-AUTHORIZED escalation: if the Intelligence floor is unreachable by emergence-rate levers alone, promote a PERSISTENCE-side lever (alive-window: a Life/Geology/Climate depletion/re-injection const) via the D-071/D-029 loop — do NOT widen the band. Surface to the orchestrator early; convene a decision panel if the persistence promotion is non-obvious.
- **OD-7 (re-opening accepted engines):** every hazard is ADDITIVE BEHIND ITS LEVER — a zero/neutral lever value MUST reproduce pre-M7 byte-identical behavior (the D-016/F-M5 genesis-identity pattern). Each task's AC includes the byte-identity-at-neutral check, so accepted P1/P3 testonly-validated tests stay green at the neutral operating point.
- **OD-8 (n_civ-growth determinism):** emerge_civilization APPENDS the new civ at the highest index (stable indices, never reorder); the per-(cell,civ) SoA re-pack is a deterministic (cell,civ)->value preserve. Pinned by a determinism test. Owned by M7E-GENESIS.
**ACTION:** integrate the 8 emergence tasks into BACKLOG (M7); amend M7-CONSTANTS-FREEZE to value-only-freeze (D-075 OD-5); build W-E0 (M7E-SCHEMA -> M7E-GENESIS) then W-E1..W-E5; then the census MAJOR-fix + re-review + W2/W3/W4 calibration on the now-non-degenerate census.

## D-076 — Mid-milestone CHECKPOINT PR+merge to main (user-directed, 2026-06-08)
**Q:** The user hit a session limit mid-M7 and directed "continue to a good point, update tracking docs, and PR and merge" before resuming in another session. D-060 normally PR+merges only at milestone boundaries — is a mid-M7 merge OK?
**R:** YES, as a deliberate RESUMABLE CHECKPOINT (not the M7-completion merge). Justification: (1) the tree is at a clean rung boundary (emergence ladder W-E0 + W-E1 done + all critic-clean; M7-CENSUS-HARNESS open MAJORs are tracked + gated, not broken); (2) the FULL workspace is green (`cargo test --workspace` 1273/0, clippy --all-targets -D warnings clean, fmt clean), so main stays buildable + green; (3) the build is designed to resume from STATUS.md NEXT-ACTION, which now carries a complete mid-M7 handoff. M7 is NOT complete — the M7-completion PR+merge+pause (D-060) still happens later after the full milestone closes (ladder finish + census fix + P5 calibration + audit). The dev branch `claude/autonomous-delivery-orchestrator-xBiEt` stays the working branch; the next session continues M7 from it (== main after this merge).
**ACTION:** open a PR from the dev branch to main describing the partial-M7 state + the resume pointer; merge it; next session resumes the emergence ladder at M7E-COMPLEXITY per STATUS.

## D-077 — M7E-COMPLEXITY critic-contradiction adjudication + deferred drain-validation (orchestrator, 2026-06-08)
**Context:** M7E-COMPLEXITY (R2 complexity + R3 focal slot-split) round-1 review produced a DIRECT CONTRADICTION between two fresh critics on the focal-split over-debit: Critic A (code+EX-BIO) claimed "over-debit unreachable — the split runs before mortality, so `next` LIVE ≥ standing at the split call site"; Critic B (EX-CONS) claimed the focal split debits `next.LIVE_SLOT` first, then the later endogenous death move debits `step.deaths` (clamped to the FULL prev standing, not the post-split LIVE) → per-cell LIVE_SLOT can go NEGATIVE.
**R (orchestrator cross-check vs the actual code — trust the code, not self-reports):** B is CORRECT, A is OVERRULED. `crates/conserve/src/transfer.rs:69` `from.debit(amount)` is UNCONDITIONAL (the f64 transfer does NOT guard over-debit; the caller must pre-clamp). The endogenous death move (life.rs ~714) used `step.deaths` pre-clamped to full prev `standing`, while the focal split (life.rs ~650) already reduced `next.LIVE`. So in a high-mortality focal-bearing firing (standing 100 → split −20 → 80; deaths 90 ⇒ −10) the slot underflows; global Population still closes (paired), so the host closure check + the global-only conservation test MASK it. A only analyzed the split transfer in isolation, never the stale-basis death debit that follows. LESSON: a fresh-critic disagreement on a conservation invariant is resolved by the orchestrator reading the primitive (here `transfer`'s over-debit contract) + the engine step order, NOT by majority vote.
**Fixes applied (fresh fixer, root-cause):** (1) re-clamp the endogenous death debit to the current post-split `next.LIVE_SLOT` (mirrors integrate_social_mortality_term; regression `focal_split_plus_high_mortality_keeps_every_live_slot_non_negative` FAILS-before `-20` / PASSES-after). (2) R3's memoryless per-sub-step Bernoulli was NOT sub-step invariant (Life fires per fine sub-step ⇒ incidence scaled with n_sub) — replaced with a leaky `focal_hazard` accumulator (closed-form `accumulate`, drain reuses `complexity_drain`), symmetric with R2; 1×/4×/16× invariance + finite-ceiling tests added. Re-review (2 fresh critics) = CLEAN; 2 LOW resolved inline as doc/calibration notes.
**ACTION (deferred-tracked, cross-task):** add an `ages-constants` `validate()` that forbids a zero erosion DRAIN (`abiogenesis_drain` / `complexity_drain` / and the reused focal drain) — a `drain==0` makes every leaky accumulator's ceiling unbounded (`a0 + r̄·t`), eventually crossing any unit draw. PRE-EXISTING (shares the already-accepted abiogenesis accumulator), not an M7E-COMPLEXITY regression; fold into the M7-CONSTANTS-FREEZE / M7E-LEVERS calibration pass.

---
## D-078 — M7E-MIND R4 vs incumbent instantaneous route: same-tick precedence (orchestrator, M7 W-E2)
**Context:** senses_minds.rs runs TWO mind routes per tick: the pre-existing instantaneous `mind_type()` soft hazard (hazard = MIND_HAZARD_SCALE·gpp·elapsed, draw-gated, on gpp>=MIND_COMPLEXITY_FLOOR) and the new R4 per-type leaky-accumulator hazard (on the complex-focal R2 order-parameter cohort, behind the 1e-6 mind_rate_* levers). Both critics flagged: when prev.mind_type==None and BOTH fire on the same cell same tick, R4's persistence guard (which tested prev_mind, the PREV-tick value) let R4 OVERRIDE the incumbent's same-tick type X with R4's type Y — an asymmetric latent surprise (prev-None overridable, prev-non-None not).
**Question:** should R4 override the incumbent's same-tick classification, or only fill cells the incumbent left None?
**Resolution (defensible default — reversible code semantics, both critics rated MINOR, not a halt-worthy irreducible business choice):** R4 only fills None. The R4 set is gated on the INCOMING post-incumbent `prior` being None (not just prev-tick prev_mind). Rationale: (1) matches the BACKLOG AC verbatim ("transitions None->{Solitary,Hive,Diffuse}"); (2) makes R4 strictly ADDITIVE — the incumbent route is genuinely "untouched" (OD-7 in spirit), removing the asymmetry; (3) does NOT starve R4 — the incumbent is itself draw-gated so the majority of complex-focal cells remain None after it, leaving R4 a real (thin) population to act on; (4) co-fire is rare×rare so the realized behavioral delta is negligible, but the invariant is now clean and self-consistent. Pinned by a new precedence test.
**Note (tracked, NOT this task):** whether the COMBINED two-route incidence keeps intelligence rare in the WIRED production path (L1713) is a pre-existing property of the incumbent hazard scale, NOT introduced by M7E-MIND; it is empirically owned + measured by M7E-INTEGRATION (W-E5, OD-6 alive-window vs gate-crossing). Flagged there.

---
## D-079 — M7E-CIV-EMERGENCE surplus-proxy calibration debt (tracked; T6 / M7-CONSTANTS-FREEZE)
Both domain critics flagged (as MINOR, sanctioned) that R5's emergence drive uses (a) a STOCK-above-threshold surplus signal `max(0, nutrient − SURPLUS_THRESHOLD)` rather than a FLOW (energy/biomass throughput per time), and (b) the SINGLE home cell's resource rather than an influence-territory-weighted aggregate. Both are deliberate provisional simplifications: they match the existing civ physics' `Surplus` resource-status convention, and at emergence time no per-civ influence territory exists yet (the influence field is per-civ, the founding cell is pre-civ). Maintenance floor + surplus scale are both pinned to SURPLUS_THRESHOLD (50.0) as provisional (D-006). **Tracked debt for T6 calibration / M7-CONSTANTS-FREEZE:** revisit whether a flow proxy or a neighborhood/territory aggregate materially changes the realized Intelligence-floor incidence; distinct maintenance-floor vs surplus-scale values may be wanted. Not blocking R5 (the unit demonstrates the inversion; production rarity is rate-bound). Also fold here: the D-077 zero-drain `validate()` guard now must cover `civ_surplus_accumulator_drain` (a 0 drain unbounds the civ accumulator ceiling).

---
## D-080 — R4 mind-onset shipped as a HARD STEP, not a smooth band; `mind_band_center` RESERVED/inert (decision panel, M7 W-E4)
M7-EMERGENCE-PLAN.md:298 listed `mind_band_center` as the R4 "smooth, no-cliff" onset DoF mirroring R1's `abiogenesis_band_center` (the smooth-band property, L1377-1378). M7E-MIND instead SIMPLIFIED the R4 onset to a hard step on the reused R3 order parameter (senses_minds.rs:757: `focal && complexity >= isolation_criterion`), never consuming `mind_band_center`. A fresh decision panel (proposer/critic/judge) ruled **DESCOPE (keep the hard step)**, confidence ~0.85: the L1722-1726 anti-tautology / loose-end rarity guarantee is delivered by the binding per-type RATE (~1e-6), PROVEN at the maximally-OPEN gate by `r4_rarity_floor_holds_at_the_loose_gate_end_anti_tautology` — the band shape is NOT load-bearing for that requirement (softening an already-open gate changes nothing). Wiring would re-open critic-clean determinism-sensitive code AND require a new WorldState mirror (no orphan-removal benefit) = gold-plating; M7E-MIND already MEETS its stated ACs. **CALIBRATION DEBT (deferred T6 / a future M7E-MIND-BAND task):** the complexity ONSET is non-continuously-perturbable by P5 (only the rates + the shared isolation_criterion are tunable; no R4-dedicated smooth onset knob). `mind_band_center` stays RESERVED — addressable in EmergenceField for totality, NOT a live DoF (no from_header mirror, read by no engine), pinned inert by `mind_band_center_is_inert_and_deliberately_unregistered`. Promotion later requires: a WorldState mirror + from_header/with_dims wiring + the band math in apply_mind_hazard + the 17th DoF registration. Field doc + L100 corrected to stop claiming a smoothing the engine doesn't do. **Risk:** if a P5/T6 census pass can't hit the AC-P5 mind-class bands via rates alone, re-open the wiring (a deferred-cost bet, not a correctness bet).

## D-081 — feasibility actuation-boundary split: M7E-LEVERS registers DoFs (from_header-actuatable); M7E-INTEGRATION wires solve-path/census actuation (M7 W-E4 critic A)
Critic A established that the M7E-LEVERS emergence DoFs are actuatable at the `from_header`/genesis-state boundary (proven), but NOT through the `solver::solve` path: `solve` runs every candidate via `run_reduced_from_state(self.initial.clone(), ...)` from a FIXED `initial`, and the committed lever mirrors (abiogenesis_drain/complexity_drain/civ_surplus_accumulator_drain and the rate mirrors) are written ONLY by `from_header`, never re-mirrored from a candidate's perturbed table — so under `solve` the deciding scalars are constant and the active-lever probe drops every emergence DoF. **Decision (boundary split, NOT a defect to fully fix in LEVERS):** M7E-LEVERS' scope is the DoF registration + from_header-actuation + the drain-floor constraints + an HONEST EmptyRegion MECHANISM test; the **solve-path lattice actuation (rebuild `initial` from each candidate's perturbed table so the emergence levers genuinely move the realized census) AND the real census-band Microbial/Intelligence-floor EmptyRegion is M7E-INTEGRATION (W-E5) scope.** M7E-INTEGRATION's acceptance is EXTENDED to require: (i) per-candidate re-mirror so perturbing an emergence rate moves the realized census trajectory (the genuine non-inertness, AC contra D-028); (ii) an EmptyRegion over the REAL emergence-lever lattice for an unreachable D-070 Microbial/Intelligence band (D-071, never an auto-widen). In-code prose corrected from "solver-actuatable" to "from_header-actuatable; solve-path actuation deferred to M7E-INTEGRATION".

---
## D-082 — OD-6 persistence bottleneck: BUILD a Life-persistence lever NOW (M7E-PERSISTENCE), do NOT defer (decision panel, M7 W-E5)
M7E-INTEGRATION measured (and two fresh critics independently CONFIRMED REAL, not artifact) that the full Dead->Microbial->complex->mind->Intelligence range is NOT reachable by the emergence-rate levers: the Life cohort boom-busts within ~1-3 of 192 macro-ticks (integrate_cohort, life.rs:904-984 — a host-pathogen + maturation-lag oscillator on HARDCODED consts), and the emergence levers gate ONSET only (never enter integrate_cohort), so they provably cannot lengthen the alive-window. Microbial (life at tick 191) + Intelligence/n_civ>0 (sustained surplus over many ticks) are structurally persistence-bound.
**Q1 — BUILD-NOW vs DEFER:** a fresh panel (proposer/critic/judge) ruled **BUILD-NOW**, confidence 0.85. Decisive: **AC-P5-02 (SPEC.md:221) requires a one-sided lower confidence bound CLEARING the Intelligence floor — a REALIZED-count criterion; a Verdict::EmptyRegion records UNREACHABILITY = the opposite, so the D-074 deferred-with-EmptyRegion arm is structurally INCAPABLE of satisfying AC-P5-02** (closing M7 via it = AC-P5-02 UNMET, contradicting EXIT "every acceptance criterion met"). The D-074 deferral was conditioned on "until the ladder + lever calibration land" — both landed and calibration provably can't reach the floor, so the STATUS pre-authorization (D-071/D-029) fires HERE. The one-shot mandate's premise IS the Dead->Intelligence ladder; structurally-unreachable Intelligence is not "complete". LOW-RISK: integrate_cohort ALREADY multiplies disease_term by (1-disease_reduction) (F-M5-6 civ survival_lift, life.rs:948-949) — but that is chicken-and-egg for the pre-civ window (no civ ⇒ no lift ⇒ no persistence ⇒ no civ); the persistence lever is the SAME arithmetic shape sourced from a GENESIS lever.
**Q2 — DESIGN (M7E-PERSISTENCE):** add `persistence_damping: f64` to EmergenceLevers (constants append: struct + to_bytes + from_bytes + byte-accounting + fingerprint tests; constants_schema_version layout bump, NO draw bump); mirror to a committed WorldState scalar via from_header; NEUTRAL DEFAULT 0.0 in with_dims (OD-7 byte-identity); extend the neutral_header helper to zero it (L96 trap). Engine: at life.rs:949 multiply `disease_term *= (1.0 - persistence_damping)` (clamp [0,1)), threaded through CohortState exactly like survival_lift — damps MORTALITY AMPLITUDE (not pathogen dynamics) so the boom-bust RING shape is preserved (P5-BOOMBUST-DEPTH + AC-P1-04 still hold), only the bust's survival floor lifts so a FRACTION of worlds persist long enough to reach the terminal rungs (RARE, L1713). No new draw (seed-deterministic); mortality stays the existing pre-clamped paired transfer (conserved). Register as a bounded [0,1) feasibility DoF (NOT a drain — damping 0 is the valid neutral, NO zero-drain floor). **SEQUENCING: M7E-PERSISTENCE runs BEFORE census-fix + P5 calibration** (the realized census distribution is a function of the alive-window this lever sets). Biggest risk = CALIBRATION COUPLING (joint tune with boom-bust-depth + rates): mitigate by feeding the production value as a solver DoF + gating it on BOTH ac_p1_04_non_monotonic AND the Intelligence-floor census passing simultaneously. At-risk tests: ac_p1_04 boom-bust non-monotonic (life.rs:2014), disease_term-form test (life.rs:3506, update to include the new factor + assert inert at default), OD-7 neutral oracles, constants size/fingerprint tests (deliberately update), full-workspace gate (state/constants change).

---
## D-083 — M7-CONSTANTS-FREEZE non-convergence: BUILD 2 structural fixes (senescence lever + thermal threading), then re-calibrate (decision panel, M7)
The bounded VALUE-ONLY calibration could NOT satisfy AC-P5-01/02 (best-achieved N=64: Dead=1.00, Frozen=Boiled=Microbial=0.00, Intelligence=0.00; reachable rungs fire: LifeOnset=0.484, MindDiffuse=0.984). Two STRUCTURAL gaps (a fresh panel confirmed both as REAL + the recommended fixes as feasible):
**GAP 1 — alive-window ceiling.** mortality = senescence + disease_term (life.rs:994). D-082 persistence_damping damps ONLY disease_term; the UNTOUCHED senescence floor (~0.02, SENESCENCE_RATE·(0.9+0.2·draw)·(1-hazard_blunt), life.rs:975-976) busts the cohort by ~tick 60, so the alive-window caps ~50-60/192 even at damping->1.0 ⇒ Microbial-FINAL + Intelligence structurally 0/N. (D-082's disease lever was necessary but insufficient — L106 humility: a unit-proven direction-of-effect is not a magnitude guarantee on the real chain.)
**GAP 2 — thermal-split dead-field.** classify_keyframe/thermal_extreme read MODULE consts FREEZING_MEAN=0.6/BOILING_MEAN=2.2 (classifier:124/131), NOT the census.freezing_mean/boiling_mean ConstantsTable fields (constants:310/314 — exist + in canonical_bytes but DEAD) ⇒ Frozen/Boiled bands + Runaway/Snowball floors untunable VALUE-ONLY.
**PANEL VERDICT (conf 0.80): PATH A — BUILD both within M7, then re-run M7-CONSTANTS-FREEZE.** EXIT requires a REALIZED AC-P5-02 floor (an EmptyRegion/0-census can't satisfy it — D-082 logic); both fixes are sound (senescence = the D-082 mechanism on the 2nd mortality term; thermal = activating an EXISTING dead field); a census that can never reach Intelligence is not "complete". FEASIBILITY: senescence damps a term that does NOT feed the pathogen oscillator ⇒ ring un-flattenable at any value<1 (safer than D-082; AC-P1-04/depth impose no upper bound); the realized surface_temp distribution is NON-DEGENERATE (climate.rs equilibrium_temp varies via insolation/albedo/greenhouse/FORCING_SWING, spans 0.6..2.2) so moving the thresholds carves 12%/12% tails; the two fixes act on DISJOINT populations (life->Microbial FIRST, thermal split only on lifeless) so they compose. No horizon/grid issue.
**SEQUENCING:** Fix B (M7-THERMAL-THREADING) FIRST — pure signature plumbing, NO schema bump (fields already in the table at v7), byte-identical at 0.6/2.2; thread the two f64s (NOT &ConstantsTable — classifier deps only ages-record) into thermal_extreme/classify_lifeless_thermal/classify_keyframe; census harness + production render both pass table.census.freezing_mean/boiling_mean (shared-verdict L104 — agree by construction). Fix A (M7E-SENESCENCE-LEVER) SECOND — add senescence_persistence to EmergenceLevers (mirror D-082 persistence_damping EXACTLY: constants append + canonical_bytes + WorldState from_header mirror + with_dims 0.0 neutral + neutral_header zeroing L96 + CohortState threading at both build sites + clamp [0,1)); `senescence *= (1 - senescence_persistence)` at life.rs:975-976; constants_schema_version 7->8 (NO draw bump); bounded [0,1) feasibility DoF (NOT a drain, EMERGENCE_DOF_COUNT 17->18); conservation = the existing pre-clamped paired transfer; rarity preserved (onset still draw-gates). Then re-run M7-CONSTANTS-FREEZE with the FULL control basis (persistence_damping + senescence_persistence for the life axis; census.freezing_mean/boiling_mean for the thermal axis).
**★ MANDATORY TRIPWIRE (anti-scope-creep, anti-L106):** after Fix A, MEASURE the alive-window ceiling AND the realized Intelligence count on the REAL 64-cell census chain (run_corpus_with_constants — NOT an isolated-cohort unit test). IF senescence (swept to clamp) STILL caps the window below tick 191, OR the window reaches 191 but Intelligence stays 0/N (a 3rd binding constraint — e.g. an onset-rate or civ-surplus-accumulator cap), THEN STOP and ESCALATE TO THE USER (do NOT authorize a 3rd/4th structural knob; band-WIDENING is the user's/P5-BAND-TIGHTEN's authority, not the calibrator's). This is the closure tripwire: 2 fixes complete the 2 census axes; a 3rd gap means the design is diverging.

---
## D-084 — D-083 TRIPWIRE FAILED: a 3rd structural cap (~66/192) — ESCALATE TO USER (do NOT add a 3rd lever)
After M7E-SENESCENCE-LEVER (Fix A) + M7-THERMAL-THREADING (Fix B) landed (both critic-clean), the orchestrator ran the MANDATORY D-083 tripwire — measured the REAL 64-cell census (run_corpus_with_constants, 64 seeds) with BOTH mortality levers swept to the clamp ceiling (persistence_damping = senescence_persistence = 0.999999):
- max_alive = **66/192** (mean 8.9), vs 51 at the 0.9 provisional — the clamp lifts the window only 51->66, NOWHERE near 191.
- Quadrupling abiogenesis_rate (5e-3 -> 2e-2) did NOT move the ceiling (still 66) — onset is NOT the binding constraint; the alive-WINDOW is.
- Dead-final = 1.000; Microbial-final = 0; Intelligence-gate = 0; Frozen/Boiled = 0. (The rungs fire MID-run: LifeOnset 0.48-0.61, MindDiffuse 0.97-0.98 — life reaches mind-emergence then BUSTS by ~tick 66, before civ/Intelligence can emerge and before the final keyframe.)
**DIAGNOSIS:** mortality = senescence + disease_term is now BOTH damped to ~0, yet the cohort still collapses by ~tick 66. So a THIRD, NON-MORTALITY mechanism caps the alive-window (the conserved predator-prey/SEIR ring's carrying-capacity / SEED-reservoir / growth dynamics — not mortality). The D-083 closure argument ("the 2 mortality levers fully control the window") is FALSIFIED on the real chain — the 3rd gap the tripwire was built to catch. Per D-083: STOP and ESCALATE TO USER; do NOT authorize a 3rd structural lever; band-widening / horizon / acceptance-criteria changes are the user's authority.
**ESCALATED to the user (2026-06-08 #3).** M7-CONSTANTS-FREEZE remains BLOCKED on this decision: the AC-P5-01 Microbial band + AC-P5-02 Intelligence floor are UNREACHABLE while the alive-window caps at ~66/192. Options put to the user: (A) investigate + build a 3rd window mechanism (carrying-capacity/reservoir/growth — risk: continued divergence); (B) adjust acceptance — widen the bands and/or extend the census horizon (192 ticks may be too short for the conserved Life demographics to sustain a biosphere to the final keyframe) and/or classify on sustained/peak life rather than final-keyframe; (C) accept the limitation + close M7 with Microbial-final/Intelligence documented unreachable-at-this-fidelity (relaxes the strict AC-P5-02 EXIT).

### D-084 RESOLUTION (user, 2026-06-08 #3): INVESTIGATE + BUILD THE FIX.
The user chose option A: diagnose the ~66-tick window cap (the non-mortality mechanism — carrying-capacity / SEED-reservoir / growth) and BUILD a steady-state-biosphere mechanism so a RARE fraction of worlds SUSTAIN life to tick 191, making Microbial-final + Intelligence genuinely reachable (the design-faithful path — real biospheres reach steady states, not universal extinction). Discipline: a fresh investigate+design panel roots-causes the cap + specs the fix (OD-7 neutral byte-identity, conservation, determinism, boom-bust/AC-P1-04 preserved, RARE per L1713); then a fresh implementer builds it; then the orchestrator re-runs the D-083 tripwire (real census). New task: **M7E-BIOSPHERE-PERSISTENCE** (or as the panel scopes it). M7-CONSTANTS-FREEZE re-run follows once the tripwire passes. NOTE: this is the 3rd structural gap — the panel must give an honest scope-creep/magnitude read + a hard tripwire (if THIS fix also fails on the real chain, re-escalate to the user).

---
## D-085 — ROOT CAUSE of the ~66-tick cap = SEED reservoir exhaustion; FIX = a conserved DEATH->SEED recycle lever (investigate+design panel, D-084 resolution)
**ROOT CAUSE (panel probe, unambiguous):** the alive-window EQUALS the SEED-exhaustion tick (alive_until ≈ seed_empty_at across a 1000x reservoir sweep). SEED is a FINITE, NEVER-REPLENISHED reservoir; Population flows SEED->LIVE->DEATH monotonically (DEATH is a permanent one-way sink). At genesis charge 1.0/cell the ENTIRE reservoir recruits into LIVE in ~1 tick, then `births = matured.min(SEED=0) = 0` FOREVER, and the permanent DEATH drain ratchets LIVE below the alive threshold with no recovery. NOT capacity (gpp·CAPACITY_SCALE ≈ 8.18/cell ≫ 0.25 threshold, 32x headroom) and NOT mortality (damping only slows the one-way drain, can't replenish SEED — exactly why D-082+D-083 moved the cap only 51->66). REVERSIBLE existence proof: at res=1000/cell SEED never empties and the cohort SUSTAINS a supra-threshold oscillating biosphere to tick 192 (final 3.71/cell, ring intact). The D-082/D-083 levers were on the WRONG side of the ledger (drain, not recruitment).
**FIX (D-085, the design-faithful path the user authorized):** add `seed_recycle_fraction ∈ [0,1)` (genesis lever, neutral default 0.0). Each LifeEngine::advance firing, AFTER the LIVE->DEATH death transfer (life.rs:807), recycle `seed_recycle_fraction · THIS-FIRING-endogenous-deaths` back DEATH->SEED via the existing paired `transfer_population(DEATH_SLOT->SEED_SLOT)` — biological decomposition/nutrient-remineralization closing the loop, so SEED is no longer a one-shot charge. Source = PER-FIRING deaths (NOT cumulative DEATH stock — that over-replenishes + flattens the bust). At 0.0 the recycle is 0 (move_population no-ops on amount<=0) => OD-7 byte-identical. Conservation NF-2 (paired DEATH->SEED, debit==credit, no off-book population). Determinism NF-1 (no new draw — multiplies a committed quantity). Boom-bust preserved (doesn't touch the pathogen oscillator; refills only the reservoir births draw from; at the active value the cohort oscillates around the supra-threshold capacity attractor for the favorable RARE tail). RARE/L1713: modest fraction so only high-productivity worlds sustain; the value is the M7-CONSTANTS-FREEZE solver's job (add to the life-axis DoF basis). Owned: constants (field; schema 8->9, len 576->584; canonical_bytes/from_bytes/byte-accounting/fingerprint tests), state.rs (WorldState mirror + from_header + with_dims 0.0 + neutral_header zeroing L96), life.rs (the recycle paired move + clamp_seed_recycle_fraction [0,1-EPS] + tests). Register as a bounded [0,1) feasibility DoF (NOT a drain). **★ HARD TRIPWIRE (re-build): after it lands, re-run the real census; if max-alive STILL < ~150 OR Microbial-final stays 0 at seed_recycle_fraction ~0.1-0.5 -> RE-ESCALATE TO USER (no 4th mechanism). Secondary: seed_empty_at for the favorable tail must exceed ~150.** Panel confidence: HIGH on root cause, MEDIUM-HIGH on reaching 191 on the real chain (favorable-tail magnitude is empirical -> solver + tripwire). This is plausibly the LAST structural gap (it attacks the actual binding recruitment side; downstream civ/Intelligence are emergence-rate levers, already built, not a 4th structural gap).

---
## D-086 — D-085 TRIPWIRE FAILED: seed-recycle does NOT close the gap; RE-ESCALATE (the design is diverging)
The orchestrator ran the D-085 real-census tripwire (64-cell, 64-seed, full 12-engine chain) sweeping seed_recycle_fraction with the mortality levers at provisional 0.9:
- seed_recycle 0.2/0.35/0.5/0.7 -> max_alive 54/55/58/64 (mean ~8.5), Dead-final=1.000, Microbial-final=0, Intelligence=0 at EVERY point. LifeOnset 0.48, MindDiffuse 0.97, Snowball-gate 0.44 (unchanged across the sweep).
- BOTH D-085 fail conditions met: max-alive STILL caps ~64 (<150) AND Microbial-final stays 0, even PAST the 0.1-0.5 range. seed_recycle lifts the window only marginally (~+10 ticks for a 3.5x lever) -> SEED-reservoir exhaustion is NOT the dominant real-chain constraint (the isolated-cohort probe that diagnosed it did not capture the full chain — the L106 trap, a 3RD time).
**PATTERN (the divergence the tripwire was built to catch):** THREE structural alive-window levers now built + critic-clean (D-082 disease-damping, D-083 senescence-damping, D-085 seed-recycle) — each UNIT-proven, each FAILING the real 64-cell census. The binding constraint keeps moving. LEADING HYPOTHESIS (unconfirmed): the real cap is CLIMATE/HABITABILITY, not Life-demographics — 44% of worlds cross the Snowball gate; LifeOnset fires but the biosphere dies when the world tips frozen/hot and gpp·CAPACITY_SCALE (carrying capacity) collapses, which NO Life-internal lever (mortality/recruitment) addresses. The panel's capacity=8.18/cell "32x headroom" held only at the probe's FIXED temp/dose; real worlds vary + tip.
**RE-ESCALATED to user (2026-06-09).** Per D-085 (no 4th mechanism without user authority). The census AC-P5-01 Microbial band + AC-P5-02 Intelligence floor remain UNREACHABLE (final-class). The 'build the fix' path (D-084) has now failed once; the design appears to be diverging. M7-CONSTANTS-FREEZE stays BLOCKED. Options put to the user: (A) keep investigating + fix the (likely climate/habitability) cap — risk: continued divergence, possibly a 5th; (B) REINTERPRET acceptance — score outcome-REACHED (the gates DO fire: LifeOnset 48%, MindDiffuse 97%) rather than final-keyframe class (a SPEC interpretation change); (C) ACCEPT + defer — close M7 with final-class Microbial/Intelligence documented unreachable-at-this-fidelity (relaxes the strict AC-P5-02 EXIT), ship the rest of M7; (D) PAUSE here at this clean checkpoint.

### D-086 RESOLUTION (user, 2026-06-09): KEEP INVESTIGATING — but DIAGNOSE ON THE REAL CHAIN FIRST.
The user (correctly) rejected the 'reinterpret acceptance' rec: a universe sim where life onsets on ~48% of worlds yet goes 100% extinct is NOT working correctly — that is a CORRECTNESS bug, not an acceptance-framing problem, and reinterpreting would paper over it. The prior 3 fixes (D-082/D-083/D-085) "diverged" because each was a GUESS validated only on an ISOLATED-COHORT unit probe (the L106 trap, 3x) — NOT because the problem is unsolvable. METHODOLOGICAL CORRECTION: diagnose the ~64-tick biosphere collapse DIRECTLY ON THE REAL 64-cell census chain (instrument the full 12-engine run, trace WHAT kills the biosphere on real worlds — climate tip / carrying-capacity (gpp·CAPACITY_SCALE) collapse / resource depletion / other), CONFIRM the single true binding constraint on the real chain, THEN build ONE correct fix validated on the real census (not a unit probe). NO more unit-probe-validated guesses. Then re-run the freeze. This is the design-faithful path: make life actually PERSIST on a fraction of worlds so the Dead->Microbial->...->Intelligence distribution is real.

---
## D-087 — REAL-CHAIN DIAGNOSIS: the biosphere collapse is SEED-EXHAUSTION (NOT climate); fix = a STANDING-DEATH detrital leak
A fresh diagnostician INSTRUMENTED the real 64-cell 12-engine census (120 seeds, per-tick trajectory of biomass/gpp/capacity/surface_temp/climate_mode/SEED/DEATH/resource) — DECISIVE, homogeneous result (identical signature on all 120):
- **gpp/capacity NEVER collapse** (gpp 0.10-0.18, capacity ~3.5-5.1/cell ≫ the 0.25 alive threshold) — capacity is NOT binding.
- **climate stays Temperate through the entire alive window** — the leading CLIMATE hypothesis is FALSIFIED (snowball/runaway flickers occur at tick 0 or AFTER the cohort is already dying; they do not precede any collapse). Temp stays ~1.2-1.8 (habitable).
- **mortality is NOT binding** (damped; slow geometric decay tail, not a spike).
- **★ THE BINDING CONSTRAINT = SEED EXHAUSTION (recruitment side):** SEED drains 64 -> ~0 within ~3-7 ticks of onset; then `births = matured.min(reservoir=0) = 0` FOREVER (life.rs:1120); the cohort decays geometrically to extinction while the ENTIRE genesis Population charge ratchets permanently into the DEATH sink (~63/cell). The collapse tick is locked to SEED hitting 0. SAME on all 120 seeds; 0/120 reach tick 191; NO sustaining tail.
- **WHY D-085 (per-firing recycle @0.2) FAILED the real census:** it is the RIGHT side of the ledger but grossly UNDER-DOSED — it returns only 20% of each firing's death FLUX, while the bulk of the population is sequestered in the standing DEATH STOCK, which the per-firing recycle never touches. Raising the per-firing fraction alone is insufficient (the D-086 tripwire proved 0.2->0.7 moves max-alive only 54->64).
**FIX (D-087, real-chain-grounded):** add a DETRITAL DECOMPOSITION leak — recycle a fraction of the STANDING DEATH STOCK back to SEED each firing (DEATH->SEED, the dead detrital pool remineralizing over time), so the sequestered population re-enters the recruitable reservoir and the population LOOP closes (DEATH->SEED->LIVE->DEATH cycling around a supra-threshold attractor). Conserved paired move (same discipline as D-085). Neutral default 0.0 (OD-7 byte-identical). Boom-bust PRESERVED: it does NOT touch the pathogen/maturation oscillator (the bust still fires) — it only refills the reservoir so the cohort doesn't go fully extinct. ★ RARE-preservation is the KEY calibration risk + must be VALIDATED ON THE REAL CENSUS (D-086): the leak fraction must let only a fraction sustain (Microbial-final ~0.18, NOT 0% and NOT 100%) — tuned jointly with abiogenesis_rate. **This time the fix is VALIDATED ON THE REAL 64-CELL CENSUS, not a unit probe.** Mechanism: a new lever (e.g. `detritus_decomposition_fraction`) recycling `f · standing_DEATH_stock`, OR generalize seed_recycle; schema 9->10 if a new field. NOTE: contra the leading hypothesis the fix is in the LIFE recruitment ledger, NOT the climate engine.

---
## D-088 — the detrital leak (D-087) closes the DEATH sink but a SECOND terminal sink (FOCAL_SLOT) re-caps the window; holistic population-ledger audit needed
M7E-DETRITAL-LEAK (D-087) is BUILT + correct + conserved + gate-green, and the real-chain slot-trace confirms it CLOSES the DEATH sink (DEATH no longer accumulates; POP_TOTAL conserves; LIVE booms to 51). BUT the real-census validation (D-086 discipline) shows max-alive STILL caps ~66 / Microbial-final 0 at EVERY leak fraction (0.0->0.8). DECISIVE per-tick slot trace (census seed 0, leak 0.4): by tick 32 FOCAL_SLOT=48.6/64, by tick 80 FOCAL=64.0/64 — the ENTIRE population migrates into FOCAL_SLOT, the M7E-COMPLEXITY R3 focal-split daughter, which is a DELIBERATELY parked, demographically-INERT slot (life.rs:165-169 — "does not reproduce/die/disperse, no extra dynamics yet, OD-1") that the focal-split (LIVE->FOCAL, focal_split_rate) drains into permanently. So there are (at least) TWO terminal Population sinks: DEATH (closed by D-087) and FOCAL (open). The biosphere can't sustain while population leaks into ANY permanent sink. This is NOT divergence — the real-chain slot-trace method is precisely identifying each sink. **NEXT (a fresh audit+design panel):** (1) AUDIT all Life Population slots (LIVE/SEED/FOCAL/DEATH/any lineage slots) for terminal sinks — confirm FOCAL is the LAST open sink (no others lurk); (2) DESIGN the FOCAL closure — the design-faithful option is to make the focal daughter a LIVING lineage (it grows/dies/breeds + counts as biomass — the "later rung" the OD-1 comment deferred), OR a FOCAL->LIVE/SEED return, OR gate focal_split_rate so FOCAL is not a whole-population sink at the calibrated rates. Conserved, OD-7-neutral, validated ON THE REAL CENSUS. The detrital leak (D-087) is KEPT (it correctly closes DEATH — half the loop). M7E-DETRITAL-LEAK stays in_progress pending the FOCAL closure (the two together close the population loop). If the audit finds the Life population model has many sinks / the fix is a large M7E-COMPLEXITY rework, re-escalate to the user.

---
## D-089 — POPULATION-SINK AUDIT (conservation-bounded, exhaustive): FOCAL is the LAST sink; FIX = focal split fires ONCE per cohort (M7E-COMPLEXITY R3 bug)
A fresh audit+design panel did an EXHAUSTIVE real-chain population-ledger audit + slot-trace. RESULT:
- The Life Population uses exactly 4 of K=64 slots: LIVE(0, the ONLY biomass-counted slot), SEED(1, genesis-charged source, all 64.0), FOCAL(2, terminal sink, not biomass, inert), DEATH(63, closed by D-087). Slots 3..62 are EMPIRICALLY ≡0 every tick. TOTAL ≡ 64.000 every tick (no off-book/hidden sink).
- **FOCAL is the LAST open sink** — EXISTENCE PROOF: with focal_split_rate=0 (FOCAL closed, nothing else changed) LIVE holds a STEADY ~26/64 from tick 16 through 119 (rides to 191) — a sustained supra-threshold biosphere. So closing FOCAL closes the population loop (DEATH already closed by D-087; SEED is a source).
- **ROOT DEFECT (an M7E-COMPLEXITY R3 BUG):** the focal split (LIVE->FOCAL, life.rs:~1740) has NO `!prev_focal` guard — once focal=true and the hazard stays above the draw it RE-FIRES EVERY TICK, draining ~20% of LIVE REPEATEDLY until the whole cohort sequesters in FOCAL. It was DESIGNED as a one-time speciation event but realizes as a continuous population PUMP. (The real-chain trace: FOCAL 0->48/64@t32->64/64@t80.)
**FIX (D-089, chosen option c — minimal + design-faithful):** make the focal split fire AT MOST ONCE per cohort — gate the LIVE->FOCAL transfer on `!prev_focal` (reuse the existing `focal_lineage` marker as the once-only latch). After the single 20% branch, FOCAL holds a small parked daughter and 80% of LIVE remains to cycle DEATH->SEED->LIVE and sustain. NO new lever, NO schema bump (a predicate tightening on the existing focal_split_rate/focal_lineage). OD-7 byte-identical at focal_split_rate==0 (the R3 path early-returns; unchanged). Conservation NF-2 (still the single paired LIVE->FOCAL move). ★ DETERMINISM NF-1 CARE: issue the LIFE_FOCAL draw BEFORE the `!prev_focal` gate (draw unconditionally inside `isolated && focal_split_rate>0`, gate only the COMMIT) so already-split cohorts still consume their draw and the seed->draw stream is preserved (the existing determinism/byte-identity tests stay green). Boom-bust untouched. MODIFIES M7E-COMPLEXITY R3 semantics ("branches each firing" -> "branches once per cohort") — a deliberate scoped correction of an unintended over-firing. At-risk: the M7E-COMPLEXITY R3 focal tests (any asserting FOCAL accrues on REPEATED firings — update to once-only). NOT at risk: biomass-classification tests (FOCAL stays excluded from biomass — option (a)'s risk avoided).
**SCOPE: CONVERGING** (conservation-bounded audit -> no hidden sinks; FOCAL is the last; existence proof direct). ★ RARENESS RISK: the once-only gate may make Microbial-final ~100% (all onsetting worlds sustain) — rareness must come from the CALIBRATION basis (abiogenesis onset fraction + the survival tail), NOT the focal split; that is the M7-CONSTANTS-FREEZE solver's job, validated on the real census. **HARD re-build tripwire:** orchestrator re-runs the real census; PASS = max-alive ~150-191 (loop closed) + Microbial-final present (rareness then tuned by the freeze); FAIL (max-alive still <150) = re-escalate to USER (no 6th mechanism).

---
## D-090 — POPULATION LOOP CLOSED (D-089); the remaining cap is the CATASTROPHE/epoch-classification layer (NOT Life)
M7E-FOCAL-ONCE (D-089) closed the last population sink: real-chain proof — FOCAL frozen at 4.8/64 (no ratchet), LIVE steady ~25/64 to tick 191 on 64/64 worlds, POP conserves. ★ THE POPULATION MODEL NOW SUSTAINS LIFE (the user's core correctness concern — solved). BUT the census still reads Dead=1.0/Microbial-final=0/max-alive~66, and the slot+epoch trace shows WHY (a NEW layer, not a population sink):
- `catastrophe_open == true` on 64/64 worlds by ~tick 32, STAYING OPEN through tick 191 (a persistent, universal open catastrophe).
- `EpochClass::CatastropheActive` DOMINATES the epoch classification: `if catastrophe_open { return CatastropheActive }` regardless of biomass/civ (classify.rs:155; the `open_catastrophe_dominates_every_other_axis` test).
- The census `committed_epoch_has_life(CatastropheActive) == false` (census lib.rs:854) — so a world with sustained LIVE biomass (~25/64) but a latched-open catastrophe is counted NOT-alive (alive_ticks stops) AND likely final-classified Dead.
**So the biosphere SUSTAINS but is MISCLASSIFIED as Dead** because (a) the catastrophe latches open permanently on ALL worlds and never recovers, and/or (b) the life-signal is read from the SCHEDULER EPOCH (CatastropheActive) rather than the actual LIVE biomass. Two candidate fixes (DIAGNOSE on the real chain which is correct): (A) the CATASTROPHE ENGINE — why does catastrophe_open latch open universally + never recover? catastrophes should be EPISODIC/rare; a permanent-on-all-worlds catastrophe is a bug/mis-calibration. (B) the CLASSIFICATION — a world with living LIVE biomass IS life-bearing regardless of an open catastrophe; the census/outcome classifier should read biomass directly, not gate "has life" on the catastrophe-dominated epoch. **NEXT:** a fresh diagnostic traces the catastrophe open/close logic on the real chain to determine which layer is the bug + the correct fix; then build + real-census-validate (max-alive ~191 + Microbial-final present). This is plausibly the LAST constraint (life sustains; once correctly classified, the census distribution becomes real).

---
## D-091 — ROOT CAUSE of the misclassification: catastrophe_open is a ONE-WAY STUCK FLAG (latch bug); fix = make it EPISODIC
A fresh diagnostician (real-chain trace + COUNTERFACTUAL) proved: `catastrophe_open` has an OPEN edge (3 engines set it true: climate.rs:297 Runaway/Snowball tip, geology_deep.rs:241 LIP/impact, interior.rs:219 flip-to-Episodic) but NO production path EVER sets it false — it is cloned prev->next each macro-step (engine/lib.rs:504/510), so the FIRST tip LATCHES the world catastrophe-active PERMANENTLY (real trace: opens by ~t6-54, never closes, 138-186 of 192 ticks open on all 3 seeds). The world's LIVE biomass is sustained ~25/64 the whole time (life-bearing) but classified Dead because EpochClass::CatastropheActive dominates (classify.rs:155) and committed_epoch_has_life(CatastropheActive)==false. This is a PRE-DOCUMENTED bug (build/REVIEW.md:696-702 ITEM 2 — "catastrophe tips on EVERY seed -> no quiescent catastrophe-free world reachable", deferred) and contradicts the design intent (a catastrophe is "a stiff tipping crossing IN PROGRESS", classify.rs:48-49; D-022 narrowed the interior episodic band to make quiescent windows reachable). ★ COUNTERFACTUAL PROOF: forcing catastrophe_open=false at the final tick -> the sustained ~25/64 worlds classify BiosphericQuiescent -> epoch_has_life=true -> classify_keyframe returns OutcomeClass::Microbial. So fixing the latch makes the census report Microbial-final > 0 (the biomass->Microbial path already works; it is only SHADOWED by the latched flag).
**FIX LAYER (A) — the CATASTROPHE ENGINES (NOT classify/census/schedule, which are correct given their contract):** make `catastrophe_open` EPISODIC — reflect the CURRENT catastrophic state, recomputed each step, so it auto-CLEARS when the world recovers. climate/interior catastrophe = the world is CURRENTLY in the extreme mode (climate_mode Runaway/Snowball; tectonic_mode Episodic) — read the current committed mode each step, not just the on-CHANGE flip; geology LIP/impact = the impact tick (instantaneous; + optionally a short committed window). The 3 writers + the clone-propagation must be coordinated to AVOID order-dependent clobbering (the design choice a fresh panel locks: a once-per-step reset+OR in the harness, OR a read-side derivation of catastrophe_open in committed_aggregates from the modes, OR a committed catastrophe duration/TTL). RIPPLE (wide — handle carefully): the scheduler CatastropheActive tier + n_sub/determinism, AC-P1-01 quiescent spans (now REACHABLE — the intended behavior, satisfies REVIEW ITEM 2), the catastrophe-gated census gates. Conserved (no Population change). ★★ VALIDATE ON THE REAL 64-cell CENSUS: Microbial-final > 0 + max-alive ~191 for the sustained worlds (the counterfactual predicts it). This is plausibly the LAST constraint (life sustains + correct classification = a real census distribution). NEXT: a focused design panel locks the mechanism + the at-risk-test list, then build + real-census-validate.

---
## D-092 — episodic-catastrophe MECHANISM (design panel): derive catastrophe_open from current modes + a 1-tick geology impact TTL
A fresh design panel chose HYBRID (b)+(c-lite), HIGH confidence:
- **DERIVE `catastrophe_open` read-side in `committed_aggregates` (classify.rs:120)** = `matches!(climate_mode, Runaway|Snowball) || tectonic_mode==Episodic || catastrophe_impact_ttl>0`. Derived-not-stored ⇒ CANNOT latch; reads CURRENT persistent mode ⇒ a still-Runaway world stays open, auto-closes the step it recovers (the core correctness property).
- **state.rs:** REMOVE the stored `catastrophe_open: bool`; ADD `catastrophe_impact_ttl: u8` (genesis 0); ADD a `WorldState::catastrophe_open(&self) -> bool` accessor computing the derivation — the SINGLE source of truth for `committed_aggregates` AND the ~27 non-classifier readers (render/tellings×5/record-emit/edge/feasibility/multirate/cli). NOT a constants/feed schema change (WorldState is built from_header each run; the accessor preserves the projection's bool interface).
- **geology_deep.rs (Slow tier, once/macro-tick):** on LIP fire set `catastrophe_impact_ttl = 1` (the instantaneous impact's brief catastrophe window); decrement `ttl = prev.ttl.saturating_sub(1)` BEFORE the LIP gate (so a fresh LIP re-arms over the decrement). N=1 = a single stiff macro-tick (faithful "crossing in progress"); N is the single calibration lever for afterglow if ever wanted.
- **climate.rs / interior.rs:** DELETE the `next.catastrophe_open = true` lines (the committed climate_mode/tectonic_mode are now the source of truth; keep the activity bump + Beat).
PROPERTIES (confirmed): determinism NF-1 (no new draw — reads committed state + the existing LIP draw); persistent-mode correctness; OD-7/genesis-quiescent preserved (Temperate+Stagnant+ttl=0 ⇒ derived false); conservation untouched. AT-RISK (deliberate updates): the climate/interior/geology catastrophe tests (assert via the accessor / current mode, not the removed bool); the state genesis-default test; the ~27 reader call-sites (compiler-forced field->accessor, mechanical); ★ the ladder_integration.rs "OD-6 RE-ASSESS: final Microbial became reachable" guard WILL FIRE — re-assess as a deliberate finding (Microbial-final is now reachable — the WHOLE POINT). STAY-GREEN: classify hysteresis (open still dominates WHILE open), plan.rs n_sub map, AC-P1-01/04 quiescent spans. SCOPE: self-contained (a derivation swap + 1 u8 + 3 deleted lines + the accessor sweep); the intended new behavior (catastrophe CLOSES -> quiescent spans reachable, satisfying REVIEW ITEM 2 / D-022) is desired. RISK: the ~27-file accessor sweep (mechanical, compiler-driven) + the geology decrement-before-rearm ordering. ★★ REAL-CENSUS TRIPWIRE: Microbial-final > 0 + max-alive ~191 (the counterfactual D-091 predicts it). Owned: state.rs, classify.rs, climate.rs, interior.rs, geology_deep.rs + the reader call-sites.

---
## D-093 — M7-CONSTANTS-FREEZE re-run: the census MECHANISM works but calibration reveals 3 STRUCTURAL gaps (the inverse problem + a civ-proxy bug)
With the extinction saga resolved (D-092: Microbial-final 63/64, life sustains), the calibration re-run swept the levers and found AC-P5-01/02 are STILL not hittable VALUE-ONLY — 3 coupled STRUCTURAL gaps (best-achieved kept; no value changed; full workspace 1368/0):
1. **★ CIV-EMERGENCE (Intelligence ≡ 0) — STRUCTURAL, the Intelligence tripwire fired:** the census is BYTE-IDENTICAL across civ_emergence_rate 1e-4 -> 4.0 (40000x). Per-cell probe root cause: the R5 source `r̄ = rate · surplus_gain · density · mind_gate`, `surplus_gain = s/(s+SCALE)`, `s = max(0, home_resource − 50.0)`, and `home_resource` reads per-cell Phosphorus `nutrient()` which is IDENTICALLY ~0 (genesis-zero, never rises), vs the hardcoded MAINTENANCE_FLOOR=SURPLUS_THRESHOLD=50.0 -> surplus_gain ≡ 0 -> r̄ ≡ 0 -> NO civ at any rate. This is the D-079 surplus-proxy debt (stock-vs-flow / wrong/empty resource). FIX: re-wire the civ surplus proxy to a POPULATED resource (e.g. the realized gpp/biomass surplus the cohort actually has) OR promote SURPLUS_THRESHOLD/MAINTENANCE_FLOOR into the sanctioned knob set (civilizations.rs + the surplus source). 
2/3. **★ NO SUSTAIN-SIDE EXTINCTION (Microbial ~0.97 un-dial-downable to 0.18; Frozen/Boiled=0 — no lifeless worlds to carve):** post-D-092 ~97% of onsetting worlds SUSTAIN life to the final keyframe — we closed the population sinks so thoroughly that NOTHING dies now (the inverse of the original bug). Lowering abiogenesis_rate/genesis_charge only thins MindDiffuse, not Microbial/LifeOnset (still ~1.0/0.97). The thermal threshold IS live (moves the Snowball GATE) but the Frozen/Boiled CLASSES draw from LIFELESS final-keyframe worlds, of which there are now ~0. ROOT (shared #2/#3): the life axis needs a SUSTAIN-SIDE differential-survival mechanism so a TUNABLE majority (~80%) of biospheres reach a LIFELESS end before the final keyframe — realistically, biosphere survival should COUPLE TO WORLD HABITABILITY (climate tip / low productivity / resource exhaustion kill the biosphere on UNFAVORABLE worlds; favorable worlds sustain -> Microbial). Currently the population loop closes UNCONDITIONALLY (any onsetting world sustains regardless of conditions) — that universality is the bug. This unblocks Microbial-dial-down + Frozen/Boiled-carving JOINTLY (the dying worlds become the lifeless thermal pool).
**SCOPE:** the population+classification MECHANISM is complete + critic-clean (life persists + classifies — the user's core concern, solved). What remains is a SECOND structural phase: (a) the civ-emergence surplus-proxy bug (D-079, tractable), and (b) habitability-coupled differential biosphere survival (a design decision — how should biospheres die: climate-coupled / productivity-coupled / resource-exhaustion). Both are "make the sim realistic" work. ESCALATING to the user given the scale + the modeling decision (how biospheres should die). Do NOT widen the AC-P5 feasibility bands (P5-BAND-TIGHTEN's call).

### D-093 RESOLUTION (user, 2026-06-09): KEEP BUILDING — both structural fixes (habitability-coupled differential survival + the civ surplus-proxy).
The user chose the full design-faithful path: (1) fix the civ-emergence surplus proxy (it reads an always-empty nutrient -> Intelligence can never fire); (2) add habitability-coupled DIFFERENTIAL SURVIVAL so unfavorable worlds lose their biosphere (-> the Dead/Frozen/Boiled bands) while favorable worlds sustain (-> ~18% Microbial) and a rare fraction reach civilization. Both panel-designed + REAL-CENSUS-validated (same rigor as the population saga). This is the second structural phase toward a real Dead->Microbial->Intelligence census distribution. NEXT: a design panel specs both mechanisms holistically (they are coupled — the surviving productive biospheres are the civ candidates + the civ surplus should read the realized biosphere productivity), assesses AC-P5 joint feasibility, then build + calibrate + validate on the real census.

---
## D-094 — 2nd-phase design (panel): differential survival couples to TEMPERATURE (not gpp); civ proxy reads gpp. JOINT FEASIBILITY = CONVERGING
A fresh design panel audited the real chain + designed both D-093 fixes. KEY AUDIT FINDING: gpp is NEARLY HOMOGENEOUS (gpp_mean p10=0.198/p90=0.205, ~3.5% spread) -> a gpp-coupling CANNOT carve an 18% survival tail (would be a re-escalation). BUT final TEMPERATURE has a genuine selectable tail (temp_mean_final 1.31-1.90, ~45% range; abiogenesis optimum 1.4; worlds drift WARM, mean 1.7). So differential survival couples to TEMPERATURE.
**GAP B SPEC — habitability-coupled differential survival (build FIRST):** in integrate_cohort scale the carrying-capacity relaxation TARGET by a habitability factor = the EXISTING abiogenesis_temp_viability(temp) Lorentzian (peak 1.4, ->0 above boiling), behind a new lever `habitability_survival_floor` (EmergenceLevers; neutral default 0.0 -> factor ≡ 1.0 byte-identical OD-7; provisional carries the production value). On too-warm worlds (temp->1.9, factor->~0.4) capacity_effective falls below the alive threshold -> the cohort relaxes to extinction via the EXISTING paired LIVE->DEATH transfer (conserved; no new route). Tunes the surviving fraction continuously 1.0 -> ~0.18; the dying ~80% become the LIFELESS pool the thermal split carves Frozen 0.12/Boiled 0.12/Dead 0.55 from. Boom-bust preserved on SURVIVORS (factor≈1, oscillator untouched). Deterministic (no draw). Schema 10->11. Owned: life.rs + state.rs + constants/lib.rs. Register as a bounded feasibility DoF.
**GAP A SPEC — civ surplus proxy reads gpp (build SECOND):** re-wire `civilizations.rs home_resource_at` (the EMERGENCE-keyed cell read at :737) from the empty `prev.nutrient()` to the POPULATED `prev.gpp[cell]` (~0.2 on sustained worlds); rescale CIV_EMERGENCE_MAINTENANCE_FLOOR 50.0 -> a gpp-scale threshold (~0.18-0.19, near the TOP of the gpp spread so only the most productive cells clear -> natural rarity amplifier) + promote MAINTENANCE_FLOOR/SURPLUS_SCALE to sanctioned levers (schema 11->12). Keep civ_emergence_rate + the mind gate the binding scarcity (L1713 rare). n_civ non-conserved (D-040, no population move). NOTE: only the EMERGENCE read moves to gpp; the civ-addressed home_resource (:953, collapse/trade) STAYS on nutrient() (no-funnel distinctness). Owned: civilizations.rs + the mirror/schema.
**JOINT FEASIBILITY: CONVERGING** (orthogonal axes — temp selects survival on the WIDE axis, gpp keys civ on the NARROW axis where tightness = a rarity feature; no conflict). GAP B -> Microbial-dial + the lifeless Frozen/Boiled pool; GAP A -> the Intelligence floor. SEQUENCING: GAP B first (unblocks 3 of 4 classes), GAP A second. ★ TRIPWIRES (real 64-cell census): GAP B — sweep habitability_survival_floor, confirm alive_final moves OFF 0.97 toward a TUNABLE ~0.18 + the lifeless residue gains thermally-extreme worlds (Frozen/Boiled > 0); FAIL-flat = re-escalation. GAP A — sweep civ_emergence_rate on the post-GAP-B census, confirm Intelligence moves OFF flat-0 + is rate-monotone. Confidence Medium-High; biggest risk = the temp spread may COMPRESS under the survival-coupling feedback (surviving-set temp narrows) -> the GAP B tunability tripwire is the decisive gate.

---
## D-095 — GAP B (capacity-temp differential survival) FAILS decisively; the real gap is WORLD-ENSEMBLE habitability diversity (not a Life lever)
The M7E-HABITABILITY-SURVIVAL agent CRASHED mid-task; orchestrator took over + ran the tripwire the agent never reached. RESULT — the panel's GAP B mechanism (scale carrying-capacity by a temp-viability factor) is a DEAD END, proven by an isolation test:
- Sweeping habitability_survival_floor 0->1 (even with a viability^40 steepness amp): Microbial FLAT at 63/64. 
- ★ ISOLATION TEST (decisive): forcing the factor to a FLAT 0.01 (capacity x0.01, ~100x cut, capacity_effective ~0.06 << any alive threshold) STILL leaves Microbial 63/64. So **survival is NOT capacity-gated** — the biosphere is sustained by the RECRUITMENT LOOP (the D-087 detritus leak DEATH->SEED->LIVE; births = matured.min(SEED) are CAPACITY-INDEPENDENT). Scaling capacity cannot extinct a biosphere.
- COMPOUNDING: life SELF-SELECTS temp-favorable cells (capacity = gpp·CAPACITY_SCALE, gpp = productivity(temp,...)), so the life-bearing cells are already near-optimum -> ANY per-cell-temperature coupling cannot discriminate the survivors.
- ★ ROOT (the real gap): the WORLD ENSEMBLE is too UNIFORMLY HABITABLE — final temps 1.31-1.90 ALL sit inside the viable Lorentzian (which only sterilizes near snowball 0.6 / boiling 2.2); Frozen/Boiled-final = 0 because NO world is permanently thermally extreme. The AC-P5 bands (Dead 0.55 / Frozen 0.12 / Boiled 0.12 / Microbial 0.18) describe a THERMALLY DIVERSE ensemble (some worlds permanently frozen/boiled/lifeless, most temperate -> Microbial, a rare productive tail -> Intelligence), but the current world-GENERATION/climate produces a uniformly-temperate ensemble. The gap is in WORLD-ENSEMBLE DIVERSITY (genesis/climate), NOT a Life-engine survival lever.
GAP B REVERTED (back to the working D-092 state, schema v10 — life persists + classifies, Microbial 63/64). The correct path to the AC-P5 distribution is to make a FRACTION of worlds genuinely uninhabitable (permanent frozen/boiled via world-generation thermal diversity / a non-recovering climate tip) so they end lifeless (Dead/Frozen/Boiled) while temperate worlds sustain (Microbial) — a deeper change touching genesis/climate, not Life. RE-ESCALATING to the user: this changes WHERE the work is (world-generation diversity) + is a bigger scope than the panel's Life-lever, after a very long effort with the CORE correctness (life persists + classifies) already banked.

### D-095 RESOLUTION (user, 2026-06-09): BUILD WORLD-ENSEMBLE DIVERSITY — the design-faithful completion.
The user chose the design-faithful path: make world-generation/climate produce a realistic THERMAL SPREAD so a fraction of worlds are genuinely uninhabitable (permanently frozen/boiled/lifeless -> Dead/Frozen/Boiled) while temperate worlds sustain (Microbial) and a rare productive tail reaches civilization (Intelligence, via the GAP A civ-proxy fix). This touches GENESIS/CLIMATE (a new layer beyond the Life engine), bigger scope + more uncertain, but is the path to a real AC-P5 census distribution. NEXT: a design panel audits WHY the world ensemble is uniformly temperate (genesis initial conditions vs climate convergence) + designs the thermal-diversity mechanism (genesis condition spread / a permanent climate tip on a fraction / a genesis habitability score), conserved + deterministic + OD-7 + calibratable to the AC-P5 bands. GAP A (civ surplus proxy -> gpp, D-094) is independent + already designed — build it alongside.

---
## D-096 — world-ensemble thermal diversity (design panel, HIGH confidence): a per-world genesis LUMINOSITY SPREAD
AUDIT (real-chain): the ensemble is uniformly temperate because star.rs `main_sequence_luminosity(age)` is a PURE function of age — NO per-world (seed-addressed) luminosity term. The only per-world variation is the ±5% per-cell INSOLATION_JITTER, which AVERAGES OUT over 64 cells (measured final-insolation spread ~1.8%). Climate (RELAX_FRACTION=1.0) is a strong attractor with NO bistability. So there is no thermal driver to make worlds differ -> all temperate (1.31-1.90) -> Microbial 0.97, Frozen/Boiled 0.
**DESIGN (mechanism a — the SOURCE fix):** add a PER-WORLD seed-addressed baseline-luminosity multiplier `world_lum`, drawn ONCE per world at a TICK-INVARIANT cell-0 coordinate (a persistent stellar property — pin macro_tick/sub_step to 0 in the DrawAddr so a cold world stays cold all 192 ticks), applied as `luminosity * world_lum` in star.rs before the existing per-cell jitter. `world_lum` maps a unit draw to [1-SPREAD, 1+SPREAD]. Lever `luminosity_spread` (new constants field, appended, schema bump). NEW draw purpose_tag STAR_WORLD_LUMINOSITY (draw-schema bump — versioned, not a silent reorder). 
- SPREAD=0 -> world_lum ≡ 1.0 -> `luminosity*1.0` byte-identical + the new draw is NOT consumed (gate behind spread>0, the abiogenesis_rate>0 inert-at-neutral pattern) -> OD-7 / P0-P4 byte-identical.
- SPREAD>0 widens the final-temp distribution: cold tail (< census.freezing_mean 0.6) -> Frozen, hot tail (> boiling_mean 2.2) -> Boiled, viable middle that nucleates+sustains -> Microbial, marginal-lifeless shoulder -> Dead.
CONSERVATION: untouched (insolation is a non-conserved SoA f64, not a Stock). DETERMINISM NF-1: seed-addressed draw at a distinct pinned coordinate; perturbs NO existing engine's stream. ★ The classifier thermal split (classifier/lib.rs classify_lifeless_thermal: mean temp ≤ freezing_mean -> Frozen, ≥ boiling_mean -> Boiled, else Dead) + the Life abiogenesis_temp_viability hard-sterile cutoff [-1.0,3.8] ALREADY carve the bands — a frozen/boiled world never nucleates -> lifeless -> the split classifies it. NO classifier/Life change needed. 
OD-7 BLAST RADIUS: gated neutral-default -> P0-P4 byte-identical (opt-in for the M7 census). The deliberate tripwires (ladder_integration "0 Frozen/0 Boiled / Microbial ~0.97" guards) fire once SPREAD>0 calibrated -> re-assess as deliberate findings. Schema bumps (draw + constants) versioned.
FEASIBILITY: CONVERGING (HIGH conf) — 2 levers (SPREAD + freezing/boiling edges) for the 4 bands; strong monotone temp<->insolation map (INSOLATION_GAIN=6, T^4 equilibrium); life self-removes from extremes; acts at the SOURCE (upstream of the recruitment loop — the loop's universality is irrelevant: a world that never nucleates has no loop). NOT a re-escalation. RISK: the draw MUST be tick-invariant (else thermal-walk back to the mean collapses the spread); + the lever-plumbing into the Star engine (mechanical, mirrors the emergence-lever path).
SEQUENCING: build M7-WORLD-LUMINOSITY-SPREAD first (the diversity source), then GAP A (civ-proxy -> gpp, independent), then re-run M7-CONSTANTS-FREEZE (calibrate SPREAD + thermal edges + civ_emergence_rate). ★ TRIPWIRE: sweep luminosity_spread on the real 64-cell census -> Frozen/Boiled move OFF 0 + Microbial dials from 0.97 toward 0.18.

---
## D-097 — luminosity spread is the necessary DRIVER but the climate ATTRACTOR compresses the temp range; need bistable feedbacks
M7-WORLD-LUMINOSITY-SPREAD (D-096) is BUILT + correct + OD-7-neutral + gates-green, and the per-world spread genuinely reaches climate (Snowball-gate rises 14->19 with spread; Dead moves off 0). BUT the D-096 tripwire FIRED: Frozen/Boiled STAY 0 at every spread, Microbial barely dials (64->62). ROOT (implementer real-chain diagnosis): the climate attractor OVER-REGULATES the final-class tails — GREENHOUSE_FORCING_GAIN=40·greenhouse(~1,~1)≈+0.475 floors the cold-final cell-mean at ~0.94 (> census.freezing_mean 0.6) even with full ice-albedo; INSOLATION_GAIN=6 caps the hot tail at ~1.76 (< boiling_mean 2.2); Runaway never tips. The temp<->insolation map is compressed into ~[0.94, 1.76], never reaching the [0.6, 2.2] lethal edges, so NO world is ever lifeless -> no Frozen/Boiled, Microbial stuck high. A luminosity spread ALONE cannot carve the bands.
**NEXT (the climate piece):** add BISTABLE CLIMATE FEEDBACKS that AMPLIFY deviations from the temperate baseline into PERMANENT extremes — ice-albedo (a world colder than baseline -> more ice -> higher albedo -> colder -> latches snowball, temp < 0.6 -> lifeless -> Frozen) + runaway-greenhouse (hotter than baseline -> more vapor/CO2 -> more forcing -> hotter -> latches runaway, temp > 2.2 -> lifeless -> Boiled). ★ NATURALLY OD-7-GATED: the feedback amplifies DEVIATIONS from the baseline, so at luminosity_spread=0 (every world at the identical baseline) the deviation is 0 -> the feedback is 0 -> byte-identical (P0-P4 safe). The luminosity spread (D-096) is the DRIVER that creates the deviations the bistability latches. DELICATE: the feedback needs a THRESHOLD (true bistability) so the temperate MAJORITY stays temperate (only the spread-driven tails latch) — must NOT destabilize temperate worlds (P1-P4) or blow up; conserved; deterministic. This is candidate (b) the D-096 panel initially deferred — now shown NECESSARY. Owned: crates/engines/src/climate.rs (+ constants for the feedback lever/threshold + the existing census.freezing_mean/boiling_mean edges in the calibration). A focused design panel specs the feedback form + the temperate-stability guard, then build + real-census tripwire (Frozen AND Boiled off 0). M7-WORLD-LUMINOSITY-SPREAD stays in_progress (the driver; pairs with the climate piece).

---
## D-098 (user, post-M7) — NEW MILESTONE M7.5: CIVILIZATION RICHNESS (support 100+ flourishing civs) — plan now, EXECUTE in a fresh session
M7/P5 is COMPLETE + MERGED (PR #16). The user opened a new direction: today the sim produces ~2 RARE, STILLBORN civs (0 tools, dormant/collapsing) — civ-emergence was calibrated only to the AC-P5-02 rarity FLOOR. M7.5 makes civilizations ABUNDANT + LIVING + TECH-DEVELOPING: support 100+ civs that activate, persist, and build tools. PLANNED this session (build/M7.5-PLAN.md + the M75-* BACKLOG tasks), to be BUILT in a new session (the post-M7 session was already enormous + the container restarted 7x).
DONE this session (prerequisite): the standing-relations O(n_civ^3)->O(n_civ^2) byte-identical hoist (committed). DIG findings: (1) the civ-run bottleneck is EVENT VOLUME — a 2-civ world is 65MB/36s, dominated by the DENSE per-cell lineage keyframe census ([LineageRender;K=64] x n_cells, ~97% empty, traits[32] each) -> M75-SPARSE-BIOSPHERE (a feed-schema-2->3 change; the figures render already does the sparse pattern). (2) CIV_CEILING=64 < 100 -> M75-CIV-CEILING (raise it). (3) the 0-tools mystery is a likely GAP-A-style UNFED PREREQUISITE — Technology realizes capability only where a confirmed-knowledge subgraph coincides, and that subgraph is probably never populated for the short-lived civ -> M75-TECH-PREREQ. (4) emerged civs are stillborn (dormant/no runway) -> M75-CIV-PERSISTENCE. (5) Grid::neighbors/home_cell exist but standing_relations is all-pairs -> M75-LOCALITY (unused prerequisite + true O(n) if the ceiling grows). ★ M75-RECALIBRATE: abundant civs RE-OPEN M7's rare-Intelligence AC-P5 calibration + the M6 feed schema -> DECIDE abundant-default (re-calibrate) vs opt-in civ-rich config (preserve AC-P5). NOT started — handed off to a new session.

---
## D-099 (user, post-M7) — NEW MILESTONE M7.6: CONTINUOUS / OPEN-ENDED SIMULATION (ticks run continuously, not stopped at 192)
The user chose to make the sim OPEN-ENDED (not a fixed 192-tick budget) — "let's add it". PLANNED (build/M7.6-PLAN.md + the CONT-* BACKLOG tasks), EXECUTE in a fresh session; it is the FOUNDATION for the M8 LIVE/interactive TUI. M7.5's M75-TICK-BUDGET (configurable, header-encoded FIXED length) is the stepping-stone; M7.6 is the real open-ended sim. The 192 is currently load-bearing for: reproduce-from-header (needs known length), the AC-P5 snapshot acceptance, bounded record memory, and the un-exercised long-run physics. M7.6 redesigns each: CONT-LOOP (run-until-stop kernel), CONT-STREAMING (bounded-memory streaming/windowing — depends on M75-SPARSE-BIOSPHERE for small keyframes), CONT-REPRODUCE (checkpoint-based reproduce-to-tick-N, NF-1 per segment), CONT-ACCEPTANCE (snapshot-at-N or distribution-over-time; keep the 192-snapshot as the regression baseline), CONT-PHYSICS (long-run end-states: stellar evolution past main sequence, climate steady-states, civ turnover). ARCHITECTURAL milestone (kernel loop + determinism contract + acceptance + I/O + every engine's long-run behavior). Sequence: M7.5 perf/capacity -> CONT-LOOP+STREAMING -> CONT-REPRODUCE+ACCEPTANCE -> CONT-PHYSICS -> M8 (live TUI). NOT started.

### D-099 AMENDMENT (user): CONTINUOUS SIM is FOLDED INTO M7.5 (not a separate M7.6).
"Why not part of 7.5" — correct: continuous/open-ended ticks are the RUNWAY that makes civilizations actually flourish ("civs exist for a normal amount of ticks"), so they belong to the SAME goal as civ richness, not a separate milestone. The CONT-* tasks are re-tagged M7.5; build/M7.6-PLAN.md is folded into build/M7.5-PLAN.md (Part 2). M75-TICK-BUDGET (configurable fixed length) is the stepping-stone within the same milestone. Sequence within M7.5: perf/capacity (sparse-biosphere + civ-ceiling) -> civ flourish (persistence + tech-prereq) -> continuous sim (CONT-LOOP/STREAMING/REPRODUCE/ACCEPTANCE/PHYSICS) -> recalibrate -> feeds M8 (live TUI).

### D-098 ADDENDUM (user): fold ORBITAL/ROTATION TIME into M7.5 (M75-ORBITAL-TIME).
The per-world orbital_period (year) + day_length (rotation) are ALREADY committed but unused for expressing time; orbital_phase advances at ORBITAL_RATE/dt so orbits-elapsed is derivable. M75-ORBITAL-TIME surfaces this (another built-but-unused prerequisite) so deep-time + civ lifespans read in the planet's NATURAL cycles (orbits/years + rotations/days, per-world). Additive derivation/display (no physics recalibration; physical-unit calibration is a separate Level-2). It is the natural time unit for the continuous sim (CONT-*) + the M8 TUI clock.

## D-100 (M7.5, orchestrator) — CIV_CEILING raised 64 -> 128 (not 256)
M75-CIV-CEILING requires raising the global civ hard cap to support 100+ civs (was 64 < 100). Chose **128**
over 256: 128 cleanly exceeds the "100+" target with headroom (28 free), keeps the O(n_civ^2) standing-
relations fallback matrix bounded at 16384 (vs 65536 at 256) until M75-ON-CIV-HOTLOOPS makes it O(n), and
matches the M7.5-PLAN primary recommendation. All per-civ state is heap Vec sized by REALIZED n_civ (not
CIV_CEILING), so the cap is purely an upper-bound guard — no allocation/stack cost at the default low
emergence rate. `caps.civ_ceiling` is in canonical_bytes -> raising it MOVES constants_content_fp /
reproduce_key (EXPECTED value-only content-fp move, NF-6 style; field is u32 already-present so NO
canonical_bytes length change and NO constants_schema_version layout bump). Reversible one-line bump if
RECALIBRATE / CONT-PHYSICS later want more epochal turnover headroom.

## D-101 (M7.5, orchestrator) — PERSISTENCE/TECH-PREREQ fixes land behind NEUTRAL-DEFAULT levers (AC-P5 preserved; default flip deferred to M75-RECALIBRATE)
The diagnosis (agent a77e7e74, real 12-engine census) pinned THREE GAP-A mis-scaled prerequisites:
- A1 civ_density_secondary_threshold=0.4 (constants/src/lib.rs:840) vs realized LIVE_SLOT standing ~0.1
  -> density_cofactor ≡ 0 -> hazard ≡ 0 -> NO civ emerges.
- A2 collapse proxy home_resource/resource_status reads the empty nutrient() (civilizations.rs:983,1262,
  the EXHAUSTION_FLOOR/DEFICIT_THRESHOLD consts at :203,206) — D-094 GAP-A only rewired the EMERGENCE read
  to gpp (civilizations.rs:770-773), NOT the collapse read -> resource_status ≡ Exhausted -> civs collapse
  at founding+2 (~2-3 tick lifespan).
- B RESOURCE_FLOOR=1.0 (technology.rs:196,734) vs census source arms ≈0 -> resource leg fails ALL nodes
  despite 1344 confirmed-knowledge nodes (the confirmed-knowledge-subgraph hypothesis is REFUTED). Manipulator
  floor (technology.rs:310-321, gpp boom-bust lag) is a secondary timing issue.

DECISION: implement M75-CIV-PERSISTENCE + M75-TECH-PREREQ as the codebase's established "additive behind a
lever, neutral => byte-identical" pattern (NF-1/NF-2, the M7 hazard discipline). Each fix is a re-scalable
value or a gated source-rewire whose NEUTRAL/default setting reproduces TODAY's behavior BYTE-IDENTICAL —
so the M7 AC-P5 census + all determinism/conservation goldens stay green through these waves. A civ-rich
constants profile (elevated lever set) activates flourishing civs, validated by a NEW dedicated civ-richness
acceptance probe (small civ_rate <=0.005 + early stop — the O(n_civ^2) saturation caveat, L115; NOT in the
standing suite). The default-vs-opt-in flip (does civ-rich become the shipped default, re-deriving AC-P5?)
is the TERMINAL M75-RECALIBRATE decision per M7.5-PLAN — NOT decided here. Rationale: keeps the build green
throughout, follows precedent (not a novel architectural choice), and localizes the calibration re-open to
the one task that owns it. Sequence: PERSISTENCE (A1 then A2) -> verify civs live a real span -> TECH-PREREQ
(resource + manipulator floors) -> verify tools>0 -> later RECALIBRATE flips/calibrates the default.

## D-102 (M7.5, orchestrator) — M75-ON-CIV-HOTLOOPS: PROFILE rejects the named civ-loop optimizations; real blocker is WorldState::clone
The PROFILE-FIRST gate (agent a4d960e0, release, worst-case saturated n_cells=64 × n_civ=128) measured the per-
tick cost. The PLAN's named civ hot loops are NEGLIGIBLE: advance_standing_relations ~470µs (0.3%), influence
arena scan ~550µs (0.3%), life_expectancy arena scans ~310µs (0.2%) — the whole CivilizationsEngine::advance is
~0.5% of a 175ms tick. Converting any to O(n)/O(claimed) — even byte-identically — is a <1% win = the gold-
plating M75-ON-CIV-HOTLOOPS forbids. So NO civ-loop code change (working tree byte-identical to HEAD; standing-
relations active-set rewrite DEFERRED — it can't pay back 0.47ms against a 175ms tick). L122.
★ REAL COST: WorldState::clone ~42ms = ~99.5% of the tick (×4 clones/(sub)step ≈ 168ms). It scales n_cells×
n_civ: [64c,1civ]=0.26ms vs [64c,128civ]=42ms (~160×). Root cause: WorldState::knowledge is a Vec<KnowledgeArena
<H=256,MAX_EDGES=4096,MAX_DERIVED=128>> of length n_cells*n_civ (state.rs:1838); each arena's FixedCap fields are
Box<[T]> (heap) -> 8192 arenas × 3 box allocs = ~24.6K heap allocs + multi-MB memcpy per clone. Raising
CIV_CEILING 64->128 (D-100) DOUBLED this per-tick clone cost -> it is the actual "scale to 128 + continuous"
blocker (a continuous 128-civ run is ~6 ticks/s; the census ensemble is minutes/run).
RESOLUTION: M75-ON-CIV-HOTLOOPS is CLOSED as measurement-satisfied (its scaling INTENT redirected by evidence).
Open NEW task M75-CLONE-COW: make WorldState::clone cheap by Arc-sharing UNCHANGED per-(cell,civ) knowledge
arenas (Arc<KnowledgeArena> + make_mut clone-on-write at the science mutation sites) — BYTE-IDENTICAL output
(same data, only allocation sharing changes), gated by the determinism harness. This is the real enabler for the
RECALIBRATE civ_rich census + the CONT-* continuous sim. Sequence it before the CONT-* perf-dependent tasks.

## D-102 ADDENDUM (user-confirmed 2026-06-10) — KEEP the profile-driven decision; do NOT build the literal O(n) civ-loop rewrite
The user was asked whether M75-ON-CIV-HOTLOOPS should honor its "O(n) REQUIRED, not optional" wording literally
or keep D-102 (civ loops stay O(n^2) at 0.8% of tick; CLONE-COW solved the real 99.5% clone cost). USER CHOSE:
KEEP D-102. No neighbor-gated O(n) standing-relations / O(claimed) influence-arena rewrite now. Revisit ONLY if
a future config pushes n_civ far past 128 (where the O(n^2) standing term would re-dominate). The deferred O(n)
rewrite remains tracked here + L122 as deferred-with-evidence, not discarded.

## D-103 (M7.5, user-confirmed 2026-06-10) — RECALIBRATE direction: rarity stays calibrated; flourish-once-emerged graduates to default; --civ-rich is the opt-in abundant mode
The user asked "isn't Ages a civ simulator over tech ages? what makes sense" — resolved against the SPEC.
SPEC §1: Ages is "a deterministic, qualitative, SINGLE-WORLD planetary simulation across deep time"; civs +
technology are 2 of 12 domains; the NON-NEGOTIABLE property is "most worlds die or stay simple, and the
spectacular extremes each occur at an honest, calibrated rate." So abundant-civs-by-default would VIOLATE the
spec (Option B rejected — by the design doc, not preference). The reframe: M7.5's real win is not "more civs"
but RICHNESS-ONCE-EMERGED — when the RARE intelligence emerges it now FLOURISHES through tech ages (persists,
builds tools, distinct) instead of a stillborn flicker. RARITY (emergence rate across worlds) = the spec's
calibrated property, PRESERVED. RICHNESS (what happens once emerged) = M7.5's fix.
USER CONFIRMED refined Option A:
1. Emergence RATE stays LOW (rarity preserved; civ_density_secondary_threshold / civ_emergence_rate NOT
   lowered at default — these control abundance).
2. The flourish-ONCE-EMERGED levers (civ_collapse_resource_gpp_scale persistence; tech_resource_floor tech)
   GRADUATE toward the default so a rare emerged civ develops — GATED on empirically re-verifying the AC-P5
   census bands (AC-P5-01 four common-class bands + AC-P5-02 Intelligence rarity floor) STILL HOLD with
   flourishing on. If a band shifts: re-tune within bounded effort, else KEEP that lever gated (fall back to
   opt-in for it) and document. Fallback floor = flourish stays behind --civ-rich (always available).
3. --civ-rich stays the OPT-IN abundant mode (high rate + density threshold 0.05 + seams 0.5) for
   exploration/demos + the continuous sim. The stochastic seams stay opt-in (variety matters at many civs).

## D-104 (PIVOT, user 2026-06-10) — ★ VISION INVERSION: every seed = a guaranteed-habitable, civilization-spawning world. SUPERSEDES D-103 + the AC-P5 rarity thesis.
The user: "I made a big mistake. I want every seed to generate a habitable world that spawns civs." Confirmed via
two scoping questions: (1) REPLACE the believable census — rewrite the SPEC vision (every-world-civ becomes THE
default + thesis; AC-P5 retired/demoted to an optional 'realistic' mode); (2) HARD GUARANTEE for ALL seeds —
literally every seed is habitable + civ-spawning by construction (no dead/frozen/boiled dead-ends), explicitly
accepting that this flattens world thermal diversity and partly FORCES the climate/thermal outcome.

This INVERTS the SPEC §1 non-negotiable ("most worlds die or stay simple, extremes at an honest calibrated rate")
and RETIRES the AC-P5 census acceptance as the default. Ages becomes a CIVILIZATION SANDBOX (the user's original
"civ simulator over tech ages" model — the SPEC-citing pushback in D-103 is OVERRIDDEN by the product owner).
D-103 (preserve rarity, flourish-graduates-gated) is SUPERSEDED.

NEW THESIS (replaces SPEC §1 non-negotiable): "Every seed expands into a HABITABLE world that ORIGINATES LIFE and
DEVELOPS CIVILIZATION. The full outcome RANGE is reachable in the world's CHARACTER and the civilizations'
trajectories (geography, timing, rise/fall, tech paths) — NOT in whether life/intelligence appears (they always
do). Reproducibility (seed,constants,build), determinism (NF-1), and conservation (NF-2) are unchanged."

WHAT IS PRESERVED (M7.5 mechanism — the foundation this pivot needs): civ persistence/tech/ceiling-128/clone-40x/
seams/tick-budget/orbital-time ALL stand. The flourish-once-emerged levers GRADUATED to default (RECALIBRATE WIP)
stay correct. WHAT CHANGES: the RARITY calibration — habitability + the emergence ladder are now FORCED to fire on
every seed (not gated rare). The --civ-rich profile-selector infra (RECALIBRATE WIP) is REUSED as the OPT-IN
'--realistic'/'--census' mode for the demoted old believable-census behavior.

M75-RECALIBRATE is SUPERSEDED-BY-PIVOT (its flourish-graduation + profile-selector code folds into M7.6). New
milestone M7.6 — EVERY-WORLD CIVILIZATION (the pivot). Plan: build/M7.6-PIVOT-PLAN.md. EXECUTE on the M4.

## D-105 — every-world-civ profile implementation strategy (orchestrator, 2026-06-10; constrained by D-104 + M7.6-PIVOT-PLAN)
CONTEXT: The profile selector already exists at HEAD: `ConstantsProfile { Default(tag0)=provisional(), CivRich(tag1)=civ_rich() }`, header-encoded (world/header.rs:139, edge/projection.rs:75), reproduce-aware (cli/reproduce.rs:154), `--civ-rich` CLI flag. D-097: at `climate_feedback_gain=0` the bistable latch is a no-op and the natural climate attractor compresses every world to temp ~[0.94,1.76] — strictly inside the viable band (sterilizes only near census freezing_mean 0.35 / boiling_mean 2.10). So habitability is achievable purely by lever VALUES in a profile table, with no new draw and no world-gen rewrite.
DECISION:
1. **Do NOT modify `provisional()` or `ConstantsProfile::Default` (tag 0).** It remains the `--realistic` census table — this preserves ALL P0–P4 goldens byte-identically (run-twice relative goldens stay green; no constants_content_fp churn on the realistic path).
2. The **every-world-civ table is the `CivRich`/`civ_rich()` profile** (tag 1), repurposed and extended cumulatively by the three guarantee tasks: M76-HABITABILITY (climate_feedback_gain→0, bound luminosity_spread for habitable-but-varied), M76-ABIOGENESIS (abiogenesis forcing), M76-CIV (civ_emergence_rate/civ_density already moved; verify/strengthen). The flourish levers (collapse_gpp 100, tech_resource_floor 0.05) are already in provisional() and inherited.
3. **Prefer existing-lever tuning over new fields** — avoid a constants schema bump where possible (a new appended field changes canonical_bytes/fp for provisional() too and would re-baseline realistic goldens). Add a new lever ONLY if a corpus shows habitability cannot be guaranteed by tuning existing levers; if added, bump CURRENT_SCHEMA_VERSION + re-baseline + flag it.
4. **M76-MODES** later flips the CLI DEFAULT to select the every-world-civ profile and adds `--realistic` to select Default/provisional (folding the old `--civ-rich` into the default's inverse); enum variants may be renamed for clarity (EveryWorldCiv/Realistic) while keeping tag VALUES stable so existing headers/reproduce keep working.
RATIONALE: lowest blast radius, reuses existing profile/header/reproduce machinery, keeps the realistic mode and its goldens untouched, achieves the HARD GUARANTEE via deterministic lever forcing (NF-1/NF-2 intact per D-104).

## D-106 — AMENDS D-104/D-105: "any seed -> a UNIQUE habitable world" (user clarification, 2026-06-10)
USER (verbatim): "I don't want every world habitable I just want only habitable worlds to be generated" then "I just want any seed to generate a unique habitable world."
INTERPRETATION (reconciled): the user is NOT asking for rejection-sampling (1:1 seed->world stays — "ANY seed" works, no skipping). The user is REJECTING the FLATTENING in D-104's "accept flatter thermal diversity" risk line and in the first implementer pass (`climate_feedback_gain = 0.0`, which DISABLES the climate physics and makes worlds thermally similar/forced). The requirement is TWO things at once: (1) every seed lands HABITABLE, AND (2) every world is UNIQUE/distinct — habitability must NOT cost diversity, and must not be achieved by faking/disabling the physics.
MECHANISM (supersedes D-105 step-2's gain=0 approach) = **constrain genesis luminosity to the habitable window, keep the physics ON**:
- In `civ_rich()` set `luminosity_spread = 0.10` so each world's per-world `world_lum` ∈ [0.90, 1.10) (the bistable latch's temperate BASIN — feedback is exactly 0 for 0.9 ≤ w ≤ 1.1, climate.rs thresholds COLD=0.9/HOT=1.1). Every world's luminosity VARIES across that window -> genuinely different climates (unique), but none reaches the lethal edge.
- KEEP `climate_feedback_gain = 0.95` (the provisional default) — do NOT disable the latch. The physics is REAL, just dormant because no world is pushed past a threshold. (Addresses the user's "don't fake it / don't flatten" intent.)
- Per D-097's own measurements: even at world_lum=0.90 the attractor floors committed temp ~0.94 (>> freezing 0.35); at 1.10 it caps ~1.76 (<< boiling 2.10). So the whole [0.90,1.10) window is GUARANTEED habitable, with a real temp spread across it.
- Uniqueness also rides on the existing diversity axes (per-cell geography jitter, orbit/tilt, civ_stochastic_seam_strength=0.5, emergence timing, civ trajectory) — luminosity is one of several, so worlds are richly distinct.
ACCEPTANCE IMPACT: AC-CIV-01 (every seed habitable) unchanged. **AC-CIV-04 (uniqueness/range) is promoted to a HARD guarantee, not "accept flatter diversity."** The M7.6 plan risk line "Accept flatter thermal diversity" is REJECTED by the user. The acceptance test must assert BOTH zero non-habitable AND meaningful per-seed distinctness.
1:1 seed->world preserved (no rejection sampling) — determinism/reproduce unchanged.

## D-107 — RUNTIME-PERFORMANCE CAMPAIGN (user, 2026-06-10: "fix it regardless and we will move to other fixes for runtime as well")
TRIGGER: under the pivot every world is civ-rich, so per-civ cost is now paid on EVERY seed (and CONT-* continuous sim will run thousands of ticks) — runtime is now load-bearing. User opened a runtime-perf work-stream.
MEASUREMENT (release, 8-world corpus): provisional (civ-light) = 1.73s (~0.22s/world); civ_rich (civ-heavy) = >31s/world (~100-150x). Live `sample` of the civ_rich process: ~50% of ALL runtime in `ages_science::graph::depth_walk`, via `TechnologyEngine::advance -> realized_arms_of -> depth_walk` (~43%) + `ScienceEngine::advance -> depth_walk` (~8%). NOT standing_relations (already a degenerate near-free loop — my initial O(n^2) hypothesis was WRONG; measurement corrected it). NOT biosphere keyframes.
ROOT CAUSE: `depth_walk` (crates/science/src/graph.rs:471) is a NAIVE recursive longest-DependsOn-chain with (a) NO memoization (a node reachable by k paths is re-walked k times) and (b) a full linear scan of the entire edge arena (`for i in 0..arena.edges.capacity()`) at EVERY recursion level to find one node's children. So one `dependency_depth` is O(E x depth x branching); `max_graph_depth` calls it per node; `realized_arms_of` runs it per (cell,civ) every step. n_cells x n_civ(~100) x steps x O(E x depth) = the blow-up.
FIX #1 (PERF-TECH-DEPTHWALK): make depth computation O(nodes+edges): build a `from -> [to]` DependsOn adjacency index once per arena, and MEMOIZE each node's longest-chain (DFS with on-stack cycle guard so the cap/NF-3 bound is preserved). dependency_depth(id) = min(memo[id], cap). MUST be BYTE-IDENTICAL (same depths, same caps, same cycle handling) — guarded by the existing depth_walk unit tests + same_seed_is_byte_identical + the determinism goldens. Then RE-PROFILE for the next hot spot (campaign continues).
SEQUENCING: do PERF-TECH-DEPTHWALK BEFORE finishing the M76 census verifications — it makes every census run (habitability/abiogenesis/civ/acceptance + the milestone gate) cheap, unblocking fast iteration. M76-HABITABILITY mechanism (D-106) is code-complete + fmt/build/clippy green; its corpus PASS is pending-on-perf (the run was too slow to complete; not a logic failure).
DETERMINISM NOTE: perf fixes are byte-identical refactors (skip redundant work / cache pure results), never behavior changes — NF-1/NF-2 hold; any fix that would change outputs is out of scope for the campaign.

## D-108 — M7.6 SCOPE EXPANSION: fold in runtime campaign + audit findings (user, 2026-06-10: "all of them")
The user reviewed the full pending-work inventory + the new build/DEAD-CODE-AND-PROPAGATION-AUDIT.md and chose to fold EVERYTHING into M7.6. M7.6 is no longer just the every-world-civ guarantee; it is the "make the every-seed-unique-habitable-world thesis real, fast, complete, and legible" milestone. Scope now:
1. GUARANTEE CHAIN: M76-HABITABILITY (D-106, code-complete) -> M76-ABIOGENESIS -> M76-CIV -> M76-ACCEPTANCE -> M76-MODES.
2. RUNTIME CAMPAIGN (D-107): PERF-TECH-DEPTHWALK (verifying) -> PERF-REPROFILE (iterate next hot spots, byte-identical) until civ_rich runs fast. Re-tagged to M7.6.
3. CONT-* (continuous open-ended sim): LOOP/STREAMING/REPRODUCE/PHYSICS/ACCEPTANCE. Re-tagged M7.5->M7.6 (the pivot plan already sequences them after the guarantee).
4. AUDIT FINDINGS (DEAD-CODE-AND-PROPAGATION-AUDIT.md): CLEANUP-DEAD-PUB (A+B, delete dead pub + TRADE_DECISION_BASE), PROJ-KNOWLEDGE-GRAPH (E, surface the unused knowledge-graph topology; pre-M8; feed_schema bump), BEATS-EMIT (G, emit the missing contact/peace/oxygenation/catastrophe/knowledge beats). Audit C -> owned by M76-MODES; audit F (dogmatism/capability/knowledge-summary panels) + the data-in-record half of G (map layers) -> M8 checklist; audit D/H -> keep/optional.
SEQUENCING: finish PERF-TECH-DEPTHWALK first (unblocks fast census verification for the whole guarantee chain), then guarantee chain, then PROJ-KNOWLEDGE-GRAPH/BEATS-EMIT/CLEANUP (CLEANUP is parallel-safe-ish but touches many crates, serialize at a quiet point), then CONT-*, then milestone close + AUDIT.

## D-109 — ROOT-CAUSE of the "0-tools mystery" (tool_count=0; AC-CIV-03 "develops"): a TWO-LAYER gap (diagnostic, 2026-06-10)
SYMPTOM: civ_rich runs spawn abundant civs (n_civ up to 128, persist up to 137 ticks, max_confirmed=18 confirmed knowledge nodes) but max_tool_count=0 on EVERY seed — no civ develops ANY technology.
METHOD: surgical gate-isolation diagnostics in technology.rs for_each_realized_foundation (the 3-way coincidence at line 795: `manipulator >= form_manipulator_floor(form) && resource(arm) >= resource_floor`), run on civ_rich N=2, REVERTED after.
FINDINGS (two distinct layers, BOTH must be fixed):
1. RESOURCE GATE FAILS EVERYWHERE: with the manipulator gate forced-pass and resource real (>=0.05), n_civ was UNCHANGED (128) and tools=0 -> NO realization fired -> the four source arms (Carbon-biomass / Redox-reduced-gas / Volatile-atmosphere / Phosphorus-nutrient, ~<0.05) do NOT clear even the civ_rich-lowered tech_resource_floor=0.05. (Manipulator gate DOES pass for some cells — diag 1 fired with manipulator real.)
2. CLAIMED-CELL PROJECTION MISMATCH: with the resource gate forced-pass (manipulator real), realization DID fire (n_civ changed 128->20 via resource drain) BUT tool_count STAYED 0. Reason: the projection (world/event.rs:792-824) builds civ.tool_count = popcount(bitwise-OR of tech_capability[cell*n_civ+civ] over cells the civ CLAIMS, where claimed = influence[idx] > 0). So realized capability in cells the civ does NOT claim (influence==0) never reaches tool_count. The realized cells and the civ's influence cells don't coincide.
=> AC-CIV-03 ("develops", tool_count>0) is NOT a lever bump. Fix needs BOTH: (a) make the form-bound resource arms clear the floor (lower tech_resource_floor below the realized arm band, OR raise the arm balances, OR re-bind), AND (b) ensure realization coincides with claimed cells (or count capability over the civ's actual presence, not just influence>0). This is the core M76-CIV-GUARANTEE design work. NOTE max_confirmed=18 means knowledge confirms fine; manipulator passes for some; the blockers are resource-floor + claimed-cell coincidence.

## D-110 — "develops" (tool_count=0) is TWO FUNDAMENTAL P3-MODEL GAPS, not lever/resource tuning (diagnostic, 2026-06-10)
RULED OUT: resource floor. Lowering tech_resource_floor to 1e-3 in civ_rich still gave tool_count=0 on ALL 8 seeds -> resource is NOT the blocker, and the user's "resource-rich worlds" idea would not help either.
DEFINITIVE MEASUREMENT (instrumented world/event.rs from_committed projection, civ_rich N=1, AGES_TECH_DEBUG, 1684 civ-keyframe records, REVERTED after): EVERY record shows `claimed=0 AND realized_anywhere=0`. Two independent fundamental gaps:
1. realized_anywhere=0 — Technology NEVER realizes ANY capability in ANY cell for ANY civ. The 3-way coincidence (technology.rs:795) never fires a `visit` -> tech_capability stays EMPTY everywhere. Most likely cause: `capability_bit(content_key, depth)` returns None for all confirmed nodes (the max_confirmed=18 nodes are all DEPTH-0 base/seed nodes, which map outside the capability basis — depth-0 is "universal scaffolding," excluded). i.e. civs confirm only depth-0 knowledge; they never grow a depth>=1 derived subgraph (the science depth-growth needs a real cross-field phase relation + a confirmed predecessor, which short-lived civs may never accumulate). So NO capability bit is ever keyed.
2. claimed=0 — emerged civs have ZERO influence/territory in EVERY cell. They exist as counted entities (n_civ>0) + confirm knowledge (max_confirmed=18) so the census tier reads "Intelligence/civ-bearing," but they occupy NO cells (influence==0 everywhere). The Civilizations engine emerges civs without giving them a spatial influence footprint.
=> AC-CIV-03 ("develops", tool_count>0) requires REAL P3-MODEL design work on BOTH: (a) civs must establish influence/territory (claimed cells), and (b) Technology must realize capability — which needs the knowledge subgraph to reach DEPTH>=1 (or capability_bit to credit depth-0), so civs grow real derived knowledge. Neither is a constants lever. This is the core unsolved piece of the every-world-civ thesis. Candidate fixes need a design pass (and likely a panel per the consequential-design protocol). M76-CIV-GUARANTEE stays in_progress.

## D-110 (addendum) — culture/religion WORK; the develops gaps are exactly TERRITORY + TECH (user-requested culture/religion check, 2026-06-10)
Comprehensive civ-development diagnostic (instrumented from_committed, civ_rich N=1, AGES_CIV_DEBUG, 1684 records, REVERTED):
- CULTURE/RELIGION = HEALTHY (read at the civ HOME cell, not gated on claimed cells): worldview vectors are rich + VARIED ([1,2,2,2,1,1,1,1,..] vs [2,2,2,2,..]); dogmatism varies (mostly High, some Low/Moderate/None); religion EMERGES with variety (~1/3 of civ-states religion=1, ~2/3 religion=0). The Belief engine (Engine 8) works. (Note: the audit's unrendered dogmatism_accumulator is a TELLING/projection gap, not an engine gap — the data is real.)
- POPULATION also reads 0 — because it, like tool_count, is summed over CLAIMED cells (influence>0). So the claimed=0 (no-territory) bug CASCADES to population=0 in the projection too.
=> "develops" (AC-CIV-03) narrows to exactly TWO P3 fixes: (1) civ INFLUENCE/TERRITORY (claimed=0 — civs occupy no cells; fixing it also restores projected population), (2) TECH realization (realized_anywhere=0 — no capability bit ever keyed; likely confirmed knowledge never reaches depth>=1). Culture/religion need NO fix (confirmed working). Both remaining fixes are real P3-model work, well-scoped now.

## D-111 — tech "develops" blocker is DEFINITIVELY the resource arms reading 0.0 (gate-truth measurement, 2026-06-10)
Instrumented the realization gate (technology.rs:795 for_each_realized_foundation) to print per-confirmed-node gate truth; civ_rich N=1, AGES_GATE_DEBUG, 6.8M gate records, REVERTED. RESULT (resolves the D-109/D-110 ambiguity + the two investigations' disagreement):
- bit=Some on EVERY confirmed node -> capability_bit credits depth-0 nodes fine. DEPTH IS A RED HERRING (the depth>=1 hypothesis is FALSE).
- manipulator: manip~0.59 >= floor 0.40 -> PASSES (5.1M pass / 3.8M fail). NOT the blocker.
- resource: res=0.0000 EXACTLY, floor 0.05 -> FAILS on ALL (8.9M). The form-bound source arms (Carbon-biomass/Redox/Volatile/Phosphorus) read LITERALLY ZERO at the realization cells. This is why lowering tech_resource_floor to 1e-3 did NOT help (0.0 < 1e-3 too) — the resource is ABSENT, not merely sparse.
=> The user's "resource-rich worlds" intuition is CORRECT: tech needs the source arms to be NON-ZERO. The fix is to make those arms have balance (the resource present where civs realize), NOT to lower the floor (a fudge that can't beat 0.0 anyway). NEXT: root-cause WHY the source arms are 0.0 at the cells with confirmed knowledge — likely a PROPAGATION gap (biomass/nutrient/volatile produced by Life/Geology but never credited to the per-cell arm `source_balance_via_arms` reads), OR the realization reads a global/source arm that the biosphere never fills. This is the remaining M76-CIV tech leg. (Territory leg fix — civ_collapse_resource_gpp_scale 100->500 in civ_rich — is applied + uncommitted, pending verification; independent of this.)

## D-112 — tech mechanism WORKS but RICH tech (many tools) has TWO structural ceilings (2026-06-10)
Genesis resource endowment (genesis_resource_charge, civ_rich) CLOSES the D-111 blocker: civs now realize tools (tool_count>0 observed up to 3). Verified the mechanism. But "way more tools" (a civ climbing a real tech tree) is capped by TWO structural limits, NOT the charge value:
1. RESOURCE<->CLIMATE TENSION: the resource arms the realization gate reads are climate-coupled. Endowing the atmosphere arms (atm-CO2/volatile) enough for many tools -> runaway greenhouse crashes habitability+life (charge=100: LifeOnset 1.0->0.25, lifespan ~140->1). Endowing BIOMASS directly (organic, non-greenhouse) preserves life PERFECTLY (charge=0.5: Dead=0, LifeOnset=1.0, lifespan 172-182) but biomass DRAINS (respiration/burial) so few tools realize (0-1). No single charge gives BOTH abundant tools AND life with the current arm coupling.
2. DEPTH CEILING (the bigger limit): the capability basis is 32 bits = form x DEPTH-BAND(0/1/2) x channel-bucket (technology.rs:231 capability_bit). Civs only ever CONFIRM DEPTH-0 knowledge, so only depth-band-0 bits (~1/3 of the tree) can EVER unlock, regardless of resources. Civs never grow a depth>=1 DERIVED-knowledge subgraph (the science engine's depth-1 confirmation needs a real cross-field phase relation it rarely satisfies, or civs are too short-lived) -> the deep 2/3 of the tech tree is unreachable.
SHIPPED FOUNDATION (charge=0.5, biomass-direct): preserves ALL prior wins (habitable, life, territory, culture/religion) + the tech-realization MECHANISM is in place + conservation/schema/byte-identity green. AC-CIV-03 "develops" is MECHANISM-COMPLETE but RICHNESS-LIMITED.
RICH-TECH (the remaining M76-CIV work for a real developing civilization): (a) a sustained, non-climate-disrupting multi-arm resource supply (decouple the tech arms from the greenhouse, or a continuous biomass/nutrient source), AND (b) the DEPTH-GROWTH mechanism — make the science engine confirm depth>=1 derived knowledge reliably so civs climb the deep tech tree. This is a real science+geochem design effort (next focused M76-CIV iteration), not a lever tune.

## D-113 — ENGINE DEPTH AUDIT (user: "check other engines working to intended depth in the docs", 2026-06-10)
4-agent parallel audit (build/ENGINE-DEPTH-AUDIT.md). WORKING to depth: Geology, Senses&Minds, Belief, Civilizations, Record/NDJSON. DEPTH GAPS opened as M7.6 tasks: DEPTH-SCIENCE (depth-1 confirm = P1, the tech-tree root via score_coperiodic reweight), DEPTH-LIFE-TROPHIC + DEPTH-LIFE-TRAITS (trophic webs frozen at producer; traits frozen), DEPTH-STAR-MILANKOVITCH (no orbital pacemaker), DEPTH-INTERIOR (dynamo global-scalar; differentiation absent), DEPTH-CLIMATE (sea-level not conserved; no tide-lock/rebound/ozone), DEPTH-FIGURE-ARCS, + existing PROJ-KNOWLEDGE-GRAPH/BEATS-EMIT. Priority P1 Science -> P2 Life -> P3 physical engines -> P4 narrative/projection. The user wants ALL done this session.

## D-114 — RICH-TECH root cause = phase-discrimination WINDOW MISALIGNMENT; fix = Hybrid 1A+2 (user-chosen, 2026-06-11)
Resumed M76-CIV with charge=0.5. MEASURED (civ_tuning_sweep, new probe decoding the capability bitset by (form,band,channel)): at genesis_resource_charge=5.0, N=4 ALL seeds habitable+life+tools>0 (AC-CIV-03 MET), forms=5/5 realized, but bands="0--" — ONLY depth-band-0 ever realizes; bands 1 & 2 are 100% dark. So tools cap ~9 (band-0 ceiling = 5forms×1band×2chan=10), not the ~30 full ceiling. The cap is NOT resource (charge fixed it) nor manipulator (all 5 forms realize) — it is DEPTH.
ROOT CAUSE (validated analytically, not just D-112's "civs confirm only depth-0"): depth-1 co-periodics confirm ONLY on a genuine insolation↔temperature PHASE-LOCK (science.rs cross_field; anti-vacuity D-035, the L241 fix). The lock requires |primary_pos − secondary_pos| ≤ PHASE_TRACK_MARGIN=0.166. But the two gate windows are scaled for DIFFERENT ranges: VISION_WINDOW=(0.1,8.0) vs THERMO_WINDOW=(0.0,2.0). A temperate world (insolation≈1.0 [INSOLATION_BASE], temp≈1.0) lands primary at relpos (1−0.1)/7.9=0.11 but secondary at 1.0/2.0=0.50 → gap 0.39 ≫ 0.166 → the lock can NEVER fire → band-1 dark → band-2 also dark (only depth-0 Periodic publishes a derived operand, search.rs:772, so nothing feeds depth-2). A calibration bug masquerading as "civs don't go deep."
USER DECISION (asked, hybrid recommended + chosen): build HYBRID 1A+2, SKIP 1B (do NOT relax the anti-vacuity threshold):
- FIX 2 (principled, the prerequisite): align the phase-discrimination primary window to the civ_rich operating range so insolation & temp land at MATCHING relative positions → the lock recognizes the REAL "warm tracks bright" relationship (NOT widening the margin = NOT 1B). New civ_rich-gated lever (provisional neutral = current 8.0 hi → byte-identical OD-7).
- FIX 1A (structural, unlocks band 2): let a confirmed Periodic node at depth≥1 ALSO publish a derived channel (today only depth-0 publishes), so depth-1→depth-2 chains. publish_channel is already depth-agnostic; reinject computes source depth + cap-guards at graph_depth_cap=16. New civ_rich-gated flag (provisional false = depth-0-only → byte-identical OD-7).
Both levers OD-7-neutral in provisional ⇒ provisional/Default census stays byte-identical; schema bump 20→21. Plus keep genesis_resource_charge raised 0.5→5.0 (resource leg: tools 4→9, habitable, life preserved on N=4). VERIFY: civ_tuning_sweep bands climb to "01-"/"012", union→toward 20-30, Dead=0, life=1.0; full science AC-P2 tests green; conservation+determinism+OD-7 goldens green.

## D-115 — RECONCILIATION: two PRE-EXISTING test failures from prior-session work (not gated then), fixed (2026-06-11)
STARTUP/D-114 gate run surfaced TWO tests failing on HEAD that prior commits claimed green (they ran SUBSETS, not the full oracle/determinism harnesses). Confirmed pre-existing (provisional byte-identical — census OD-7 goldens pass — and reproduced on clean HEAD via git stash). Both fixed as reconciliation (trust the code over stale golden expectations):
1. `harness/determinism/tests/p3_multi_civ.rs` `assert_conserved_arm_surface`: the frozen canonical-invariant list had 9 entries; the differentiation commit (d78cf8d) added `Invariant::Silicate` to `conserved_arm_magnitudes()` (10) but never updated this pin. FIX: inserted `Invariant::Silicate` before `Population` (matching the actual registered order). The code is correct (Silicate IS a conserved invariant, D-113); the test golden was stale.
2. `harness/oracle/tests/p3_antichain.rs` `real_ensemble_..._antichain_property`: broke at c6e91e2 (DEPTH-SCIENCE depth-1 entrenchment-bonus), whose commit msg lists "Science 114 + engines/world 539 + determinism green" but did NOT gate the oracle harness. Fresh-agent root-cause (read-only) VERDICT = legitimate-enrichment, fix the TEST: the depth-1 "convergent discovery" feature (by design) makes the LIVE engine confirm depth-1 co-periodics it previously couldn't, so each road's realized-bit UNION absorbs emergent depth-1 Periodic bits asymmetrically ⇒ the 4 roads are no longer STRICTLY all-pairwise-incomparable (cluster_count 3 not 4). The SUBSTANTIVE AC-P3-04 bar (the grader's own spec, antichain.rs:10-27 = ≥ k_floor incomparable CLUSTERS) STILL CLEARS (3 ≥ 2), and the "genuinely different roads" thesis is still guarded by `ac_p3_03_different_road_not_a_late_copy` (each road lacks the other's exclusive planted FORM bits). The strict 4-way incomparability was only ever true because the pre-c6e91e2 engine FAILED to reach depth-1 (a latent shallowness, NOT a property). FIX: relaxed the strict `pairwise_incomparable` / `is_antichain()` / `cluster_count == 4` assertions to the documented cluster-floor (`clears_cluster_floor` + `cluster_count >= k_floor`), kept distinct_sets==4 + planted-bit + non-vacuity. TEST-ONLY (no engine/constants touch → OD-7 + determinism unaffected). RE-VERIFY: full oracle suite green + check sibling tests (ac_p3_03, tooth4) still pass.

## D-116 — RICH-TECH realization: deepen BINARY forms + unclip the capability basis (user-chosen, 2026-06-11)
After D-114 made depth-1 knowledge CONFIRM (conf 26→170 on seed 0, phase-lock firing at win_hi=1.3 via the committed-mirror fix — the science engine had been hardcoding ConstantsTable::provisional(), so the D-114 levers never reached it; fixed by mirroring phase_primary_window_hi + deep_chain_publish into WorldState and overriding the reconstructed-provisional in science.rs advance), tools STILL capped at ~9 (bands="0--"). ROOT CAUSE of the realization ceiling (fully confirmed): the capability_bit basis + form structure:
- bit = (form_id*3 + band)*2 + channel; RelationType::Periodic = form_id 5; TECH_CAPABILITY_BASIS = 32.
- Periodic@band1 = bits 32/33, Periodic@band2 = 34/35 — ALL ≥ 32 ⇒ capability_bit returns None ⇒ deep Periodic knowledge realizes NO tool (CLIP).
- Only PERIODIC deepens: binary co-variation forms (Monotone/Threshold/Conservation) are generated "over RAW observables only" (search.rs ~422, deliberate) ⇒ they never leave band 0. So the ONLY deep nodes are Periodic co-periodics, whose bits are clipped. ⇒ realizable ceiling today ≈ 10 (binary@band0 8 + Periodic@band0 2) = the observed ~9.
USER DECISION (asked; chose the biggest): push toward ~24-30 tools = BOTH:
1. UNCLIP the basis: TECH_CAPABILITY_BASIS 32→64 (bitset width [u64; div_ceil(64)] stays [u64;1] ⇒ NO record/feed schema change). Unblocks Periodic@band1/2 (bits 32-35). OD-7: provisional never produces a deep Periodic (window 8.0 ⇒ no phase-lock; deep_chain_publish 0.0) ⇒ never hits bits ≥32 ⇒ provisional capability output byte-identical (verify via census OD-7).
2. DEEPEN BINARY forms: when the civ_rich deep_chain_publish flag is set, ALSO generate binary candidates that consume a DERIVED operand (adding the DependsOn edge on confirm) so Monotone/Threshold/Conservation reach band1/2 (their deep bits ≤ 29, already in-basis). civ_rich-gated ⇒ provisional binary forms stay raw-only ⇒ byte-identical OD-7.
Both civ_rich-gated. VERIFY: civ_tuning_sweep bands climb to "012", union/tools toward 20-30, Dead=0, life=1.0; full science AC-P2 + oracle + census OD-7 + determinism + conservation green. (Note: this revises the earlier optimistic "~30 ceiling" — the honest structure is binary@band0 + the newly-deepened binary + deep Periodic.)

## D-117 — BAND-2 abandoned (arena bump tested + reverted); ACCEPT band-1 as the RICH-TECH result (2026-06-11)
User chose "go big" — raise the knowledge-arena H 256→1024 to unblock band-2 (the hypothesis: conf saturating at H=256 evicted depth-1 producers before depth-2 could chain). TESTED (civ_tuning_sweep N=4, H=1024): conf grew 256→698-790 (saturation genuinely relieved) BUT realized tools/union/bands were BYTE-IDENTICAL to H=256 (union 8/8/14/5, bands 01-/01-/01-/0--) — ZERO additional tools — at a cost of 1.36 GB peak RSS + ~82 min for 4 seeds (vs ~22 at H=256). CONCLUSION: the band-2 hypothesis (arena saturation) was WRONG — band-2 is blocked by the depth-2 CHAIN not realizing (a depth-1 Periodic co-periodic must confirm AND publish AND a depth-2 consumer confirm), independent of arena room. REVERTED H + h_live_hypotheses to 256 (exact match to the committed c4a181f; no memory/runtime regression). DECISION (orchestrator judgment, low-ROI): do NOT pursue the depth-2 chain — its marginal value is only the deep-Periodic bits (~2-4 tools; the D-116 binary-deepening reaches depth-1 only), at high cost (deep multi-hour engine dig, uncertain payoff) and the civ_rich runtime is already ~2x slower from the band-1 depth (a milestone-census concern). ACCEPT the committed band-1 result as the RICH-TECH deliverable: union 9→14, bands "01-", knowledge conf 26→256, every seed habitable+life+developing-civ (AC-CIV-03 MET). NOTE for the milestone gate: civ_rich is now gate-class slow (~5.5 min/seed) — keep acceptance corpora SMALL (N=4-8) per wave, full N=64 only at the milestone gate. NEXT: M76-CIV-GUARANTEE → done; proceed to M76-ACCEPTANCE.

## D-118 — BAND-2 second attempt (publish-any-form) FAILED + reverted; the blocker is depth-2 NOT CONFIRMING (2026-06-11)
User asked how to fix band-2. Hypothesis: commit_best confirms ONE form-agnostic best/step + only Periodic publishes ⇒ the D-116 binary depth-1 winners are chain DEAD-ENDS, crowding out the depth-1 Periodic that would seed depth-2. FIX TRIED: when deep_publish, let ANY confirmed node publish (not just Periodic). Added a `gdepth` (end-state max_graph_depth) diagnostic to civ_tuning_detail to disambiguate "depth-2 doesn't confirm" vs "confirms but doesn't realize". RESULT (1 seed): tools 8→3, union 8→4, forms 5/5→3/5, **gdepth=1**, conf saturated 256, 26 min. So: (a) it REGRESSED (flooding the 128-slot derived-channel pool with non-Periodic junk crowded out good candidates), and (b) **gdepth STAYED 1** — depth-2 NEVER CONFIRMS even when everything publishes. CONCLUSION (decisive): the band-2 blocker is NEITHER arena capacity (D-117) NOR the publish step — the depth-2 co-periodic FORMS but cannot clear the consensus/phase-lock floor (the issue is in `score_coperiodic` / the reinjected depth-1-operand scoring, the anti-vacuity-sensitive core). REVERTED the publish change (engine code byte-identical to cb0a5f6; kept a one-line note + the gdepth probe diagnostic as tooling). DECISION (reaffirms D-117): do NOT pursue band-2 — TWO genuine fixes failed (~25 min each), the cause is deep in the scoring core (L241-synthesis risk to touch), and the payoff is ~2-4 deep-Periodic tools. LAND at the committed band-1 (union 14, AC-CIV-03 met). Proceed to M76-ACCEPTANCE.

## D-120 — BAND-2 root cause = resource TIMING; the physically-correct fix is "burn the fossil reserve" (2026-06-11)
User asked "do we need more resources? how do Earth/humans achieve apex tech?". DIAGNOSED (civ_tuning probe, new gdepth/g2@/bio>floor fields): the 10 unreachable tools are the BAND-2 (depth-2) tier — Periodic/Conservation/Threshold/Monotone± @ depth-2 × 2 channels (bits 10/11,16/17,22/23,28/29,34/35; capability_bit space is 5 forms × 3 bands × 2 channels = 30, band saturates at 2 so this is the apex tier, no tier above). They DON'T fail to confirm (gdepth reaches 3) — they fail to REALIZE: depth-2 knowledge first confirms ~tick 25, but the realization gate's Carbon resource (CARBON_ARM_BIOMASS, the STANDING stock) drains below tech_resource_floor by tick 5. The windows miss by 20 ticks.
PHYSICAL INSIGHT (the answer to the user): it's NOT "more resources". Earth/humans build apex tech by tapping (a) the RENEWABLE flux (GPP — photosynthesis fixes new carbon daily, star-powered) and (b) the ACCUMULATED reserve — CARBON_ARM_BURIED_ORGANIC, which burial integrates over deep time = COAL/OIL/GAS. By tick 25 the buried reserve is large even though instantaneous biomass is gone. The model's gate reads the wrong quantity (draining stock, not the accumulating reserve).
ATTEMPT (reverted): made source_balance(Carbon) = biomass + buried_organic. RESULT: biomass went NEGATIVE (-1.649), end=Frozen, run aborted ~tick 20. ROOT: the realization BACK-ACTION sizes its draw as BACK_ACTION_FRACTION × source_balance but DEBITS only the biomass arm (back_action_arm_id = CARBON_ARM_BIOMASS). Inflating the READ inflated the draw beyond biomass's balance → negative → conservation break. So the read and the back-action are COUPLED; the gate read is NOT independently changeable.
CONCLUSION: band-2 done right = an INDUSTRIAL-COMBUSTION mechanism — the tool back-action consumes the BURIED-ORGANIC reserve and emits atm-CO2 (a paired transfer buried_organic → atm_co2 = literally burning fossil fuels), which (faithfully!) brings the emissions→greenhouse coupling (the real fossil-fuel climate dilemma — unmanaged it crashes habitability, as the negative-biomass abort hinted). That is a FEATURE (industrial-era tech + emissions), not a lever. A simpler conservation-safe variant (clamp the back-action draw to the biomass balance so the buried reserve GATES but isn't consumed) might unlock band-2 without the greenhouse — slightly unphysical, untested. Recorded as the band-2 path; NOT pursued now (feature-sized, vs the banked perf win + band-1 + the rest of M7.6). Probe diagnostics (gdepth/g2@/bio>floor, ages-science dep) kept as tooling.
