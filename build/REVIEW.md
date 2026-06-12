# REVIEW — append-only critic ledger

Each wave's critic findings + resolution (fixed | dismissed-with-rationale). Objective tool-gate
results are recorded in PROGRESS.md; this file is the MODEL-CRITIC ledger.

## M1 / Wave 0 — P0-CONST (`ages-constants`)
Objective gates (orchestrator-verified): build ✓ · clippy -D warnings (exit 0) ✓ · fmt --check
(exit 0) ✓ · 15 unit tests pass ✓ · coverage 100% line/region/fn ✓ · cargo deny ok ✓.
Critic (fresh; EX-RUST/EX-REC/EX-SEC + code review): verdict CLEAN — no BLOCKER/MAJOR. Findings:
- **F1 [MINOR]** `fnv1a_64` was `pub`, widening the cross-cutting crate's API beyond the contract
  (consumers call the `ConstantsTable::constants_content_fingerprint` method). → **FIXED**: made
  module-private `fn fnv1a_64`; tests (same module) still pass; gates re-green.
- **F2 [MINOR]** `CURRENT_SCHEMA_VERSION` doc did not warn that changing `N_EPOCHS`/`N_GATE_BANDS`
  silently changes the `canonical_bytes` layout with no compiler signal. → **FIXED**: expanded the
  doc comment to mandate a version bump on array-length changes.
- **F3 [NIT]** LEARNINGS L09 said "158 bytes"; actual canonical length is 222. → **FIXED** in L09.
Round outcome: **CLEAN** (all findings MINOR/NIT, resolved inline per DECISIONS D-009; deterministic
gates re-verified green). P0-CONST accepted → done.

## M1 / Wave 1 — P0-NUM-RNG (`ages-numerics`)
Objective gates (orchestrator-verified): build ✓ · clippy -D warnings ✓ · fmt ✓ · 23 tests ✓ ·
coverage 99.73% ✓. Critic (fresh, EX-NUM) round 1 — verified determinism/packing/hash-quality sound;
findings:
- **F1 [MAJOR]** `quantile.rs into_half_open`: `hi == +0.0` → predecessor `from_bits(0u64-1)` = **NaN**,
  reachable via `UniformRange{lo:-tiny, hi:0.0}` at clamped u≈1 → returns NaN (breaks total/in-support
  contract NF-7). → **fix dispatched** (fresh Debugger): use sign-aware `next_down()`/NaN-safe
  predecessor clamped to ≥ lo; add regression tests (hi==0.0, hi<0).
- **F2 [MINOR]** same `into_half_open`: for `hi < 0` the nudge steps AWAY from zero (overshoots the
  true largest-below-hi) — latent monotonicity hazard; same root-cause fix.
- **F3 [MINOR]** `rng.rs` doc: `MIX_A/MIX_B` are MurmurHash3 `fmix64` constants, mislabeled
  "SplitMix64". → fix doc (determinism/quality unaffected).
- **F4 [NIT]** `draw_u64` doc says "five lanes"; loop processes four (ceil(31/8)). → fix doc.
Round 1 outcome: **NOT CLEAN** (1 MAJOR) → fresh Debugger fixed root cause via `hi.next_down()`
(NaN-safe, sign-correct, libm-free) + 4 regression tests (hi==+0.0, hi<0, lo==hi, u-near-1 sweeps);
doc relabeled MurmurHash3 fmix64; lane count corrected. Gates re-green: 27 tests, **100% coverage**.
**Round 2 (fresh critic, EX-NUM): NO FINDINGS — CLEAN, fix confirmed.** → **P0-NUM-RNG accepted**.

## M1 / Wave 1 — P0-GRID (`ages-grid`)
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 17 tests ✓ · coverage 99.08% ✓.
Critic (fresh, EX-NUM/EX-RUST) round 1 — verified R²/equal-area/neighbor-determinism sound; findings:
- **F1 [MAJOR]** `build_topology` wrap (n_lon==2, hits at n=4): west `(s+n_lon-1)%n_lon` and east
  `(s+1)%n_lon` resolve to the SAME cell → **duplicate neighbors** (violates no-dup invariant for
  arbitrary N; test_sizes omitted n=4). → **fix dispatched**: only emit east when n_lon≥3; add n=4 to
  test sizes. (Symmetry/in-range/non-isolation hold; downstream determinism unaffected → MAJOR not BLOCKER.)
- **F2 [MINOR]** module doc says "only transcendental is `acos`" but code uses `sqrt` (band sizing
  only, never in area path). → fix doc.
- **F3 [NIT]** area-spread comments/L10 assert ±25% but scheme is near-exact equal-area (ratio≈1.0). 
- **F4 [NIT]** `n_cells > u32::MAX` saturates → ~17GB `Vec::with_capacity` (process abort, not catchable). → cheap upper clamp.
Round 1 outcome: **NOT CLEAN** (1 MAJOR) → fresh Debugger fixed the dup (east-push guarded
n_lon≥3, order unchanged) AND found+fixed a 2nd MAJOR in gating: `push_overlap` was O(N·√N) →
64M clamp hung; rewritten to O(overlap) via a direct candidate window (64M now 7.7s), MAX_CELLS=64M
clamp added; +n=4/5/6 test coverage. Gates re-green: 19 tests, 98.86% cov.
**Round 2 (fresh critic, EX-NUM/EX-RUST): NO FINDINGS — CLEAN.** Verified the perf rewrite is
topology-identical (set + W→E order byte-identical, proven exhaustively over 4.02M band-pair cases),
duplicate fix sound, clamp tractable, determinism preserved. → **P0-GRID accepted**.

### Wave 1 outcome: CLEAN — both P0-NUM-RNG and P0-GRID accepted (each round-2 clean). 3 real MAJORs
caught+fixed by fresh fixers this wave (quantile NaN, grid dup-neighbors, grid O(N√N) hang).

## M1 / Wave 2 — P0-NUM-REDUCE (`ages-numerics`: reduce/accumulate/fpenv)
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 52 tests ✓ · coverage 99.30% ✓.
Critic (fresh, EX-NUM) round 1 — accumulator + MXCSR unsafe verified SOUND; findings:
- **F1 [BLOCKER]** `canonical_combine` is NOT partition-shape-invariant for non-power-of-two `parts`:
  it recurses on piece count (`div_ceil(2)`) instead of the index-range midpoint the monolithic tree
  uses → byte divergence (4774/45150 (N,parts) brute-forced; witness N=13,parts=12 → 1 ULP). Breaks
  AC-P0-05/AC-P0-01 for any non-power-of-2 `reduction_partition_count` (a free header u32). L13's fix
  was incomplete (top-level odd case only); existing test passed by luck. → **fresh Debugger dispatched**
  with the critic's verified fix (mirror index-midpoint via boundary vector; 0 divergence over 80,200).
- **F2 [MINOR]** `canonical_combine(&[f64])` signature can't express the correct combine (needs the
  bounds) → folded into the F1 fix (signature change; only partitioned callers use it, none built yet).
- **F3 [MINOR]** `canonical_sum_int` `saturating_add` could mask an overflow that should fail the run
  (unreachable for i64 arms into i128) → document the provable bound or return Result.
- **F4 [NIT]** `accumulate::abs_subtree` duplicates the monolithic tree-shape logic → optionally share.
Round 1 outcome: **NOT CLEAN** (1 BLOCKER) → fresh Debugger; fresh re-critic to follow. (Note: committed
checkpoint 2e0cb19 is safe at the default partition_count=8 [power of 2] but carries the latent BLOCKER.)
Round 2 (fresh Debugger fixed F1 via index-midpoint+boundary-vector — partition-invariance now PROVEN
bit-identical for all N; also fixed an empty-span infinite-recursion). Fresh round-2 critic:
- F1 partition-invariance: **CONFIRMED FIXED** (analytic proof + 0 to_bits divergence over N=0..500×all parts + random to 200k).
- **F5 [BLOCKER, NEW — introduced by the rewrite]** `canonical_combine` still infinitely recurses
  (stack overflow) on a **length-matching non-monotonic** `bounds` vector: `find` can return `s==plo`
  (no progress) so the right child == parent. Reproducer `canonical_combine(&[1,2,3],&[3,7,4,5])`.
  Masked because `combine_malformed_bounds_is_total` only fed length-MISMATCHED bounds (all routed to
  the well-formed fallback). NF-7 (kernel must be total for ANY input). → **fresh fixer dispatched**:
  add `.filter(|&k| k>plo && k<phi)` progress guard (no-op on valid input, verified) + a length-matching
  malformed-bounds test.
- F6 [MINOR] `canonical_partitions` doc says "parts+1 boundaries" but realized piece count ≤ parts. → doc fix.
Round 2 outcome: **NOT CLEAN** (1 new BLOCKER) → fresh fixer; re-critic to follow.
Round 3 (fresh fixer added the progress-filter AND found+fixed a 2nd totality hole — subtract-overflow
panic on descending bounds, fixed via `saturating_sub`; +malformed-bounds totality test, 55 tests).
**Round 3 critic (fresh, EX-NUM): NO FINDINGS — CLEAN.** Proved `combine` total for ALL inputs
(no OOB / termination bounded by span / no usize-add overflow even at usize::MAX bounds) and both guards
provably no-ops on valid input (partition-invariance bit-identity intact). → **P0-NUM-REDUCE accepted**.

### Wave 2 outcome: CLEAN — P0-NUM-REDUCE accepted after 3 critic rounds. Defects caught+fixed by fresh
critics/fixers on this single determinism-foundation primitive: partition-invariance BLOCKER (1-ULP at
non-pow2 parts), infinite-recursion BLOCKER, subtract-overflow totality hole. canonical_sum is now
proven byte-identical across partitions for all N and total for all inputs.

## M1 / Wave 3 — P0-CONSERVE (`ages-conserve`)
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 32 unit + 5 doctests ✓ · coverage 99.54% ✓.
Critic (fresh, EX-CONS/EX-RUST) round 1 — transfer paired-exactness, assert_closure read-only/ε_tol,
admissibility, and the no-alternate-mutation-route analysis all verified SOUND. Findings:
- **F1 [MAJOR]** `testonly_stock`/`testonly_stock_int` are `#[doc(hidden)] pub fn` (NOT cfg-gated) →
  public off-book Stock creation in the shipped API (verified callable from an external crate);
  undermines AC-P0-06. Trap: naive `#[cfg(test)]` makes the 5 compile_fail doctests VACUOUS (they'd
  fail at unresolved-name, not the private-field reason). → **fresh fixer dispatched**: gate testonly
  behind a non-default `testonly` feature (+test) AND rework the AC-P0-06 proof to be non-vacuous
  without a public backdoor.
- **F2 [MINOR]** `transfer_int` rejects negative `i64` via `ConserveError::NonFiniteAmount` (category
  error — i64 is always finite). → add `NegativeAmount`/`InvalidAmount`.
- **F3 [NIT]** `testonly_stock` doc overclaims "AC-P0-06 intact" (it's an off-book creation route).
Round 1 outcome: **NOT CLEAN** (1 MAJOR) → fresh fixer gated `testonly_*` + the cascaded
`Stock::seed`/`StockInt::seed` behind a non-default `testonly` feature (shipped API now has NO
create/mutate route but `transfer`); reworked AC-P0-06 proof = 6 construction-impossibility
doctests (std-only) + feature-gated trybuild harness (4 mutation-route ui cases, captured `.stderr`
E0616/E0368/E0614/E0599). MINOR `NegativeAmount` + NIT doc done. Gates green: default + `--features
testonly` + `--workspace` + deny.
**Round 2 (fresh critic, EX-CONS/EX-RUST): NO FINDINGS — CLEAN, fix confirmed** (off-book route gone
from shipped API; proof non-vacuous on both paths; no regression; trybuild stderr-drift noted NIT).
→ **P0-CONSERVE accepted.**

### Wave 3 outcome: CLEAN — P0-CONSERVE accepted (2 critic rounds). The single trusted `transfer`
mutator + read-only `assert_closure` + type-enforced "no off-book create/mutate except transfer"
(AC-P0-06) now genuinely hold, proven non-vacuously. **Foundation tier (constants/numerics/grid/
conserve) COMPLETE.**

## M1 / Wave 4 — P0-WORLD (`ages-world`)
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 28 unit + 3 compile_fail doctests ✓ ·
coverage 99.20% ✓ · workspace green ✓. Critic (fresh, EX-RUST/EX-REC): split version gate,
`build_platform_fp` per-build determinism, type-enforced bounded-growth arenas, Event/Keyframe (no
scheduler-state leak), StepError, no-unsafe/no-panic all verified CLEAN. Findings:
- **F1 [MAJOR]** `ages-world` enables `ages-conserve/testonly` → off-book `testonly_stock` ctor is in
  the production CLI binary (cargo-tree-confirmed) — re-opens the AC-P0-06 concern. → **cross-crate
  fix dispatched per D-010**: add production `Stock::genesis`/`StockInt::genesis` to ages-conserve;
  ages-world drops the testonly dep + uses genesis. (Genesis = world-init baseline, legitimate
  construction; transfer stays the only mutator; existing no-mutation proofs remain valid.)
- **F2 [MINOR]** `ages-numerics` is an unused dep in ages-world → remove (D-003 minimal deps).
- **F3 [MINOR/obs]** `CommittedEpochClass` (world-local mirror of `ages_schedule::EpochClass`, needed
  to avoid a DAG cycle) has no mechanical sync guard → add `From<EpochClass> for CommittedEpochClass`
  with an exhaustive (no-wildcard) match IN `ages-schedule` (dep direction allows it). **Routed to the
  P0-SCHED task** (Wave 5).
- **F4 [NIT]** stale `seed_zero_stock` doc → update to reference D-010 (replaced by the genesis fix).
Round 1 outcome: **NOT CLEAN** (1 MAJOR) → fresh fixer (F1/F2/F4; F3 → P0-SCHED); re-critic to follow.
Round 2 (fresh cross-crate fixer applied D-010: `ages-conserve::Stock::genesis`/`StockInt::genesis`
production ctors; `ages-world` dropped the `testonly` feature + unused `ages-numerics` dep, seeds via
`genesis(0.0)`). **Round-2 critic (fresh, EX-CONS/EX-RUST): NO BLOCKING FINDINGS — fix confirmed**
(`cargo tree -p ages-cli | grep testonly` EMPTY; genesis opens no mutation/injection route; AC-P0-06
construction-impossibility doctests + trybuild mutation proofs intact; all gates green). Plus:
- **F5 [MINOR, pre-existing]** `WorldState` reservoir arrays are `pub Vec<Stock>` (Stock: Copy) →
  off-book cell index-assignment is possible at the array level (build-plan §1.1 guarantee only
  conventional there). NOT a D-010 regression, NOT an AC-P0-06 (Stock-type) breach. → **DECISIONS
  D-011: blocking acceptance requirement for P0-ENGINE-HOST** (encapsulate reservoir arrays;
  transfer-mediated access only).
### Wave 4 outcome: CLEAN (no blocking findings) — **P0-WORLD accepted.** D-010 testonly-leak closed;
F3 (epoch-mirror guard) → P0-SCHED; F5 (reservoir encapsulation) → P0-ENGINE-HOST via D-011.

## M1 / Wave 5 — P0-RECORD (`ages-record`)
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 18 tests ✓ · coverage 98.7% ✓.
Critic (fresh, EX-REC): **no BLOCKER/MAJOR** — emission deterministic/byte-stable, keyframes
sub-linear + re-render-only (no scheduler-state leak), archetype label verbatim, split gate keys on
render_key only, Event reused not redefined. Findings:
- **F1 [MINOR]** `Schema(_) → AbortCause::PanicUnwind` mislabels a clean version-rejection as a crash.
  → **DISMISSED for P0 with rationale** (critic: "acceptable to keep for P0; AbortCause is FROZEN with
  no schema variant"). TRACKED follow-up: add `AbortCause::SchemaMismatch` to `ages-world` and repoint
  the mapping when ages-world is next amended (e.g. the D-011 engine-host edit).
- **F2 [NIT]** `keyframe_due` evaluated twice (capacity hint + guard) → **FIXED inline** (hoisted to one
  `let due`).
- **F3 [NIT]** `emit_run_end`/`emit_run_aborted` take unused `&self` → **DISMISSED** (API uniformity per critic).
- **F4 [NIT]** "macro macro-steps" doc typo → **FIXED inline**.
Round outcome: **CLEAN** (no BLOCKER/MAJOR; NITs fixed inline / MINOR dismissed-with-rationale per
D-009; gates re-green) → **P0-RECORD accepted.**

## M1 / Wave 5 — P0-SCHED (`ages-schedule`) [recovered from a stalled agent]
Objective gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 36 tests ✓ · coverage 98.69% ✓ · workspace ✓.
Critic (fresh, EX-SCHED/EX-RUST): LOGIC verified CLEAN — anti-chatter hysteresis (no chatter on the
marginal trace, AC-P0-03 headline), plan_step shrink/landing, the intra-macro-step nesting (§1.3, with
intermediates per-fine-sub-step), the From<EpochClass> exhaustive-NO-wildcard guard (F3), determinism,
no-panic all confirmed. Findings:
- **F1 [MAJOR — doc/scope, NOT logic]** docs claimed the SPEC's "outer/pre-shrink band" (wider early
  stiff-crossing detection) is implemented; only anti-chatter hysteresis is. → **resolved inline**:
  docs corrected to not overclaim; outer band **DEFERRED to P1** (D-012; nothing to pre-detect in P0,
  needs real tipping bands + a constants field; AC-P0-03 met by anti-chatter hysteresis + boundary_dt).
- **F2 [MINOR]** positivity shrink (`WouldGoNegative`) over-shrinks (halves) instead of landing exactly
  on 0 — conserve predicate lacks `current`/`rate`. Safe (never overshoots negative). → doc softened;
  exact-landing API enhancement = tracked follow-up (D-012).
- **F3 [NIT]** redundant `.min(dt)` → **DISMISSED** (removing it risks a clippy `assign_op_pattern`
  rewrite that changes FP order → determinism hazard; harmless defensive code).
- **F4 [NIT]** Civilizational-demotion loses "active" hysteresis memory (inert in P0, activity≡0) → noted for P1.
Round outcome: **CLEAN** (MAJOR was a non-logic-bearing doc/scope correction resolved inline per D-009;
LOGIC critic-verified; gates re-green) → **P0-SCHED accepted.**
### Wave 5 outcome: CLEAN — P0-RECORD + P0-SCHED accepted. Foundation + shared-schema + scheduler/record
substrate done (8/18 P0). Workspace compiles WHOLE.

## M1 / Wave 6 — P0-ENGINE-HOST (`ages-engine` + D-011 `ages-world`) — ROUND 1: REJECT
Objective gates (orchestrator-verified): build ✓ · clippy -D warnings ✓ · fmt ✓ · tests ✓
(engine 11, world 28 + 1 trybuild compile_fail, schedule 36, workspace all pass). Checkpointed green
at `3539abc` (critic-review-in-flight) for durability.
Critic (fresh, adversarial — attacked the detach/attach design + D-011 watertightness):
- **B1 [BLOCKER]** D-011 NOT met. The impl encapsulated `WorldState.nutrient` (private field; old
  `nutrient[i]=nutrient[j]` route now fails to compile — trybuild proven) but **reopened an equivalent
  off-book hole through the PUBLIC `detach_nutrient`/`attach_nutrient`/`NutrientCells` surface**: the
  critic PROVED (compiling, public-API-only) that an engine holding `&mut WorldState next` can
  `next.attach_nutrient(forged.detach_nutrient())` — a per-cell off-book replacement with NO `transfer`
  touching next's cells — and that a sum-neutral redistribution passes the global-sum `assert_closure`
  SILENTLY. Cross-world `y.attach_nutrient(x.detach_nutrient())` also compiles. Encapsulation moved the
  hole from a pub field to a pub method pair. → fresh fixer (logic-bearing, D-009): move `Reservoirs`
  into `ages-world` (private ctor; only `transfer_cells` + reads), add a scoped
  `WorldState::with_reservoirs(|next, arms| ...)` accessor that detaches/reattaches internally so an
  engine can neither name `NutrientCells` nor attach a foreign token; make detach/attach non-public;
  add trybuild regression tests locking the forged-token/cross-world routes out.
- **M1 [MAJOR]** `attach_nutrient` accepts a token whose len ≠ `self.n_cells` → SoA invariant
  (`nutrient().len()==n_cells`) corruptible. → dissolves under the scoped-accessor redesign (same-length
  round-trip by construction); guard + invariant test required.
- **Mi1 [MINOR]** `EngineSet::register` never rejects duplicate IDs or IDs outside the frozen 1..=12;
  duplicates then fire in registration order (determinism footgun). → `register` returns a Result;
  reject dup/out-of-range; document uniqueness+range.
- **Mi2 [MINOR]** the "read committed nutrient via `prev`/`arms`, never `next.nutrient()` mid-advance"
  rule (next.nutrient() is empty while detached) is unwritten. → document on `Engine::advance`.
- **N1 [NIT]** stale doc ref to nonexistent `ReservoirArm::transfer`. → fix reference.
Verified CLEAN by critic (preserve, do not regress): Err-path reattach, byte-identical determinism,
sort-by-ID firing independent of registration order, firing order == `MacroStepPlan::firing_order`,
frozen `step`/`Engine` signatures, closure wiring + `Invariant::Phosphorus` choice, NF-7 purity,
`transfer_in_slice` totality, `NutrientCells` not Clone/Copy.
Round outcome: **REJECT** (B1 blocks acceptance) → fresh fixer dispatched; fresh re-critic to follow.

### Wave 6 P0-ENGINE-HOST — ROUND 2 (re-critic of B1 fix): REJECT (B1-RESIDUAL)
Fix verified: `nutrient` encapsulation now genuinely watertight — `Reservoirs` moved into ages-world
(private fields/ctor, only `transfer_cells` + reads), `WorldState::with_reservoirs` scoped accessor,
detach/attach + `NutrientCells` removed; 4 trybuild fixtures fail for the right codes
(E0616 x2, E0451, E0599 x2). M1 (round-trip len invariant + Err-path reattach), Mi1 (register Result,
sort-by-ID, cfg(test) from_slots), Mi2 (read-rule documented), N1 — ALL confirmed resolved. No
determinism/purity/frozen-contract regression. Gates green (engine 15, world 30 + compile_fail).
- **B1-RESIDUAL [BLOCKER]** D-011 only HALF closed. D-011 (lines 113-115) names TWO conserved reservoirs;
  the fix encapsulated only `nutrient`. `LineageSlot.population: pub Stock` (reached via `pub biosphere`
  + `CellArena::get_mut`/`set`, `Stock: Copy`, pub `Stock::genesis`) is still off-book-writable — critic
  PROVED `slot.population = Stock::genesis(999.0)` (fabricate) and `b.population = a.population`
  (Copy-duplicate) COMPILE, and the kernel closure check reads only `nutrient` so neither is caught.
  Population is a tracked conserved invariant ("sole death sink"). → fresh fixer (round 3): pull the
  conserved population Stock OUT of the freely-Copy LineageSlot into its OWN private encapsulated
  reservoir array (mirror the nutrient pattern), expose movement only via a transfer-mediated route +
  trybuild proof; AUDIT for any third off-book Stock/StockInt reservoir.
- **N-DOC [NIT, pre-existing/out-of-scope]** `cargo doc -p ages-world -D warnings` fails on
  `header.rs::build_platform_fp` → private `BUILD_ID` intra-doc link (Wave-4 P0-WORLD, not the rework).
  Tracked for the milestone-completion audit; the rework's own files add no broken links.
Round outcome: **REJECT** (B1-RESIDUAL) → fresh fixer dispatched; fresh re-critic to follow.

### Wave 6 P0-ENGINE-HOST — ROUND 3 (re-critic of B1-RESIDUAL fix): ACCEPT
Population reservoir pulled out of the freely-Copy `LineageSlot` (now `{traits, trophic}`) into a
PRIVATE `WorldState.lineage_population: Vec<CellArena<Stock,K>>`; movement only via
`WorldState::transfer_population((cell,slot),(cell,slot),amt) -> Result<_, PopTransferError>` (paired
conserve::transfer, total, same-cell + cross-cell split_at_mut, self/OOR guards); crate-private
`FixedCap::as_mut_slice` bridge; read via `lineage_population()`. Critic INDEPENDENTLY:
- attacked every off-book write route → ALL fail to compile for the right code (E0609 field-gone,
  E0616 private array, E0596 read-slice, E0624 private as_mut_slice, E0308 type-mismatch on forged
  arena, E0451 private Reservoirs ctor) — 7 trybuild fixtures (4 nutrient + 3 population) verified;
- re-ran its OWN third-reservoir audit: only nutrient + lineage_population + Reservoirs.cells hold
  Stock and all THREE are private; StockInt unused in world/engine/schedule; figures/knowledge hold
  only ints → NO third off-book reservoir;
- verified transfer_population totality/bit-exactness (both orientations, global Σ→0.0 exact, no panic);
- confirmed NO regression: nutrient encapsulation + Reservoirs/with_reservoirs untouched (engine/lib.rs
  byte-identical, git-confirmed), frozen step/advance signatures, determinism, EngineSet validation;
  `classify.rs::committed_aggregates` read-source swap (population now via lineage_population()) is
  read-only, same canonical_sum shape/order → byte-identical, AC-P0-03 intact (36 schedule tests pass).
Gates green: build, clippy -D warnings, fmt; 238 tests pass.
Findings: NO BLOCKER/MAJOR/MINOR. NITs (both cosmetic): (N1) transfer_population checks cell-range
before from==to self-guard — error-precedence only, both return errors, no double-count → DISMISSED
(reordering guards in the conservation-critical primitive is logic-adjacent, risk>value, per D-009).
(N2) committed_aggregates Vec not pre-sized → attempted inline Vec::with_capacity but it provoked a
clippy redundant-closure churn in the accepted determinism-sensitive crate → DISMISSED, reverted to the
exact critic-reviewed form (byte-identical to db01f1b). Pre-existing out-of-scope N-DOC (header.rs
build_platform_fp → private BUILD_ID doc link) tracked for the milestone-completion audit.
Round outcome: **CLEAN — ACCEPT** (3 fresh-eyes rounds; D-011 fully closed, compile-enforced) →
**P0-ENGINE-HOST accepted.** M1 now 9/18 done.
### Wave 6 (cont.): opening P0-CLASSIFIER ∥ P0-HARNESS-SCHEDULE (parallel-safe, disjoint crates).

## M1 / Wave 6 — P0-CLASSIFIER (`ages-classifier`) [parallel with P0-HARNESS-SCHEDULE]
Crate-scoped gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 13 tests ✓. (Workspace-scoped gates
deferred — P0-HARNESS-SCHEDULE was concurrently writing harness/multirate; critic + orchestrator used
`-p ages-classifier` to avoid racing the in-flight tree.)
Critic (fresh, EX-REC/EX-TEST): pure/total/panic-free; life axis is an EXHAUSTIVE wildcard-free match
over all 5 CommittedEpochClass (new variant ⇒ compile error); record-only separation exercised (tests
build Events directly, no WorldState stepping); thermal split honestly DEFERRED to P1 and isolated in
`classify_lifeless_thermal` (render_state already threaded); edge-record totality covered. Adjudicated
the two judgment calls as DEFENSIBLE: CatastropheActive⇒Dead (no committed biospheric signal on the
record in P0; single-keyframe classification is the contract) and classify_record=last-keyframe
(RunEnd/RunAborted carry no outcome class — the frozen enum has no "aborted" class). Findings:
- **F1 [MINOR]** module doc over-claimed a STRUCTURAL no-numerics guarantee; it is API-structural only
  (numerics transitively links via ages-world, but is not callable). → **FIXED inline** (doc reworded:
  only ages-record dep ⇒ no model/scheduler/kernel/numerics API reachable; link-tree presence noted).
- **F2 [NIT]** `last_keyframe` is last-by-position == last-by-macro_tick only by emit-order monotonicity.
  → **FIXED inline** (doc note: ages-record appends keyframes in monotonic macro_tick order).
Round outcome: **CLEAN** (no BLOCKER/MAJOR; MINOR+NIT doc-only, fixed inline per D-009; crate gates
re-green) → **P0-CLASSIFIER accepted.** M1 now 10/18 done.

## M1 / Wave 6 — P0-HARNESS-SCHEDULE (`harness/multirate`) [parallel with P0-CLASSIFIER]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 14 tests ✓ · workspace green. Committed green at
`44bfd3a` (critic-in-flight) for durability.
Critic (fresh, EX-SCHED/EX-NUM/EX-TEST) ran a VACUOUS-ASSERTION HUNT with fault injection — all headline
ACs proven load-bearing: (anti-chatter) marginal trace strictly inside the real deadband [0.24,0.26]
(gate_bands[0].center=0.25, hysteresis_widths[0]=0.01); a raw >center classifier flips ~23x on the same
trace while the banded one flips 0x; genuine crossing → exactly 2 transitions. (coarse==fine) real
accumulate/epsilon_tolerance used; injected Euler fine-path caught by 13 orders of magnitude; n_cells=2^16
NOT gamed (passes even at n_cells=2; actual quiescent gap exactly 0.0). (reproducibility) dt by to_bits().
(refuse-coarse) real plan_step_with_boundary lands Δt on the boundary, finest n_sub. Honest scope verified:
only AC-P0-03 + the AC-MR-01 SEED claimed; AC-MR-0a..0f and the deferred outer/pre-shrink band (D-012)
explicitly disclaimed. Findings (all test-quality polish, no correctness defect):
- **F1 [MINOR]** reproducibility dt axis is degenerate in P0 (plan_step always returns DT_MACRO_BASE with
  no flux/coupling world fields); n_sub/epoch axes DO vary. → **FIXED inline** (comment added noting the dt
  axis is degenerate until P1 adds the shrink-driving fields).
- **F2 [MINOR]** `quiescent_passes_while_active_refuses` final assert_ne rests on quiescent.agree (belt-
  and-suspenders restatement of the dedicated tests). → **DISMISSED** (intentional integration check).
- **F3 [MINOR]** coarse_vs_fine λ/n_cells are hardcoded literals not read from ConstantsTable. → **DISMISSED**
  (harness inputs are SYNTHETIC; the test is valid for any small quiescent λ — table-reads not required for
  validity, and per L23 not worth churning an accepted crate).
- **F4 [NIT]** refuse-coarse `shrank` assertion is a thin integration check. → **DISMISSED** (calls the real
  policy; low-information but not tautological).
Round outcome: **CLEAN** (no BLOCKER/MAJOR; one MINOR fixed inline + rest dismissed-with-rationale per D-009;
crate gates re-green) → **P0-HARNESS-SCHEDULE accepted.**
### Wave 6 outcome: CLEAN — P0-ENGINE-HOST (3-round D-011 closure) + P0-CLASSIFIER + P0-HARNESS-SCHEDULE
accepted. M1 now 11/18. The pure step kernel, the conservation-watertight engine↔WorldState interface, the
outcome classifier, and the scheduler/multi-rate harness are done. Next: P0-ENGINE-PLACEHOLDER (first real
quantity move through transfer_cells) + remaining harnesses + edge + CLI.

## M1 / Wave 7 — P0-ENGINE-PLACEHOLDER (`ages-engines`) [critical-path spine]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · tests ✓ · 100% line cov. The first real quantity move
through the watertight D-011 transfer_cells/with_reservoirs path.
Critic R1 (fresh, adversarial — probe-verified AC-P0-01 bit-identity + AC-P0-02 bit-exact Σ=0 paired
flux, NF-7 totality on 0/1-cell worlds, the let-_ transfer-error discard swallows nothing real
[NonFiniteAmount unreachable; only IndexOutOfRange<2cells / impossible SelfTransfer], D-011 honored):
- **M1 [MINOR]** the second coordinate draw was computed then DISCARDED (`_secondary_draw`) — inert, so
  it enabled no meaningful AC-P0-04 test through advance's output. → **FIXED (critic option a)**: wire
  the 2nd draw into the emitted Event::Beat archetype_label via `beat_label()` (cast-free to_le_bytes →
  u16, pure/deterministic). Both draws now OBSERVABLE in advance's output. Removed the unused fixed-label
  const; added a perturbation-independence test. Logic-bearing → fresh FOCUSED RE-CRITIC on the delta.
- **N1 [NIT]** FLUX_SCALE=1.0 multiply-by-one → left (documented scale knob).
- **N2 [NIT]** module-doc lead-in claimed it reads prev nutrient (it doesn't; flux is RNG-only). → FIXED inline.
Focused re-critic R2 (fresh, delta-only): M1 genuinely resolved — beat_label pure/total/bit-stable
(no as-cast, no panic), AC-P0-01 byte-identity + AC-P0-02 conservation UNAFFECTED, frozen advance/BeatKind
contract intact, no new lint/dead-code. Finding:
- **M2 [MINOR]** the new test's trailing `assert_eq!(draw_unit(amount_addr), draw_unit(amount_addr))` was
  tautological filler (pure fn on same address). → **FIXED inline** (replaced with load-bearing
  `assert_ne!` that the amount coordinate is DISTINCT from both the original and perturbed dummy address —
  the structural basis of stateless-coordinate-RNG independence; would fail on a coordinate collision).
Round outcome: **CLEAN** (no BLOCKER/MAJOR; M1 logic fix went through a focused re-critic; M2/N2 test/doc
fixes inline per D-009; gates re-green) → **P0-ENGINE-PLACEHOLDER accepted.** M1 now 12/18 done.

## M1 / Wave 7b — P0-HARNESS-RNG-INDEP (`harness/determinism/tests/rng_independence.rs`) [∥ EDGE, CONSERVE]
Crate-scoped gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 7 tests ✓. Integration-test arm (no
src/lib.rs edit) so it never races the golden/threadcount arms.
Critic (fresh, EX-TEST/EX-NUM) ran the vacuous-assertion hunt with INJECTION and empirically DEFEATED
two traps: (1) coordinate-mirror — drifted reconstructed ENGINE_ID 1→2, the `.to_bits()` cross-check
(committed flux == draw_unit(amount_addr)) FAILED → the harness coordinate is tied to the kernel's REAL
committed flux, not a vacuous constant; (2) stateful-leak — injected +1e-12 into amount_with_dummy, the
exact-bits `assert_eq!` FAILED → sub-ULP perturbation is caught. Tree restored byte-exact both times.
Verified: insert/remove (via step_with + cross-check), reorder (amount-only == dummy-then-amount ==
amount-then-dummy), perturb-coordinate (dummy's beat label moves, flux unchanged), and a genuine
stateful-PRNG (LCG) A/B counterexample (coord RNG assert_eq invariant vs LCG assert_ne shifted). All
observation through the public API (committed nutrient + Event::Beat label). Other tasks' files untouched.
- **NIT** reorder/contrast use draw_u64 directly (RNG-address level) not through step_with — fine (the
  kernel makes one draw per address per step; engine-level reorder is covered by the end-to-end test).
Round outcome: **CLEAN — ACCEPT** → **P0-HARNESS-RNG-INDEP accepted.** M1 now 13/18 done.

## M1 / Wave 7b — P0-EDGE (`ages-edge`) [the sole I/O crate]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 18 tests ✓.
Critic (fresh, EX-REC/EX-SEC/EX-NUM) ran throwaway probes (run-twice byte-diff, panicking kernel,
mid-stream failing writer, header-fail) — ALL clean:
- Byte-stream determinism: DTOs are declaration-order structs + an internally-tagged enum (no
  HashMap/Map); ryu float formatting stable per build; run-twice byte-identical; live-sink vs
  on-disk-sink is genuinely ONE projection path (no dual-write).
- Panic/abort net (NF-7): every exit writes a terminal line + best-effort flush — Ok→RunEnd,
  Err→RunAborted(mapped), panic→catch_unwind→PanicUnwind, join-error→Panicked; nothing propagates
  past the edge (probe-confirmed).
- FP-owning thread (AC-P0-05): enter_kernel_fp_env() is the thread's FIRST act, guard held the whole
  run; SPSC sync_channel FIFO → in-order delivery.
- Backpressure/deadlock: failing-writer probe returns BrokenPipe with NO hang (dropping rx unblocks
  the kernel send → EmitClosed value).
- serde boundary (D-003): serde/serde_json ONLY in crates/edge; cargo tree --edges normal for
  world/record/numerics/engine all serde-free.
Findings (no BLOCKER/MAJOR/MINOR):
- **NIT(a)** abort_cause_of duplicated in edge vs ages_record (drift risk) → **DISMISSED**: both are
  3-arm EXHAUSTIVE no-wildcard matches over the frozen StepError set, so adding a variant breaks BOTH
  at COMPILE time — drift is compile-caught, not silent. (record is already an edge dep; reuse is a
  possible future tidy, not required.)
- **NIT(b)** JoinHandle detached (not joined) on a write-error path → **DISMISSED** (harmless; dropping
  rx unblocks the kernel and the caller already receives the io::Error; critic-confirmed no hang).
Round outcome: **CLEAN — ACCEPT** (NITs dismissed-with-rationale per D-009) → **P0-EDGE accepted.**
M1 now 14/18 done.

## M1 / Wave 7b — P0-HARNESS-CONSERVE (`harness/conservation`) [∥ EDGE, RNG-INDEP]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 10 tests ✓ · workspace 314 ✓.
Critic (fresh, EX-CONS/EX-TEST/EX-SCHED) ran the vacuous-assertion hunt with 5 IN-PLACE INJECTIONS,
each reverted — every headline assertion FAILS when its property is broken: (1) made unpaired_mutation
secretly paired → closure-fails test FAILED; (2) shrank off-book bump to 1e-16 (<ε_tol) → bump>tol guard
tripped; (3) +1 off-book on a REAL committed engine arm → placeholder-closes test FAILED (proves it ties
to the real kernel flux, not just synthetic vectors); (4) paired the integer off-by-one → assert_closure_int
is_err FAILED; (5) shifted boundary dt 0.1→0.11 (lands at -1) → admissibility boundary FAILED. AC-P0-02
PROVEN (real step_with on real PlaceholderEngine + boundary re-derivation on committed nutrient arms +
integer exact tol==0); AC-P1-02 honestly SEEDED only (admissibility predicate + plan_step floor; the
synthetic-flux shrink seam is #[cfg(test)]-private to ages-schedule and correctly NOT reached — D-012
half-shrink noted, exact-zero landing NOT claimed).
Findings (no BLOCKER/MAJOR):
- **MINOR(process)** an earlier critic's injection probe (0.05→0.5) was left uncommitted in the working
  tree; HEAD (73cfd56) is correctly 0.05 and green. → orchestrator dropped the stale stash; working tree
  == HEAD; workspace 314 green. (Its failure ironically re-confirmed the shrunk.is_admissible assertion.)
- **NIT1** paired_mutation/_int are pub but test-only consumers today → DISMISSED (documented reusable builders).
- **NIT2** all-zeros genesis ⇒ Σ=0 boundary; discrimination still real (Probe 3) but a non-trivial ledger
  would be marginally stronger → DISMISSED (not load-bearing; assert_closure is global-Σ so per-cell
  non-zero adds nothing to the GLOBAL check; and D-011 means a non-zero ledger needs a transfer anyway).
Round outcome: **CLEAN — ACCEPT** → **P0-HARNESS-CONSERVE accepted.**
### Wave 7b outcome: CLEAN — P0-EDGE + P0-HARNESS-CONSERVE + P0-HARNESS-RNG-INDEP accepted. M1 now 15/18.
The I/O edge (NDJSON + FP-thread + panic-net) and the conservation + RNG-independence harnesses are done.
Next: P0-CLI (integrator), then P0-HARNESS-GOLDEN ∥ P0-HARNESS-THREADCOUNT, then P0 milestone-completion gates.

## M1 / Wave 8 — P0-CLI (`ages-cli`) — ROUND 1: ACCEPT-WITH-MINORS → fix MAJOR before accept
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · cli 39+7 tests ✓ · workspace 360 ✓. Orchestrator
end-to-end sub-smoke at binary level VERIFIED: run x2 byte-identical (AC-P0-01), RunEnd terminal ⇒
conservation closed (AC-P0-02), header-leads + sparse NDJSON 192 beats/3 keyframes (AC-P0-07),
reproduce-from-header byte-identical. Committed green at f4f319f (critic-pending).
Critic (fresh, EX-TUI/EX-REC/EX-SEC) probe-verified determinism (run-twice at default 10,242 + small
cells, seeds {0,1,2,999,MAX}, stdout==file) and the reproduce-key gate (forging ANY of
draw_schema_version/constants_content_fp/build_platform_fp → refused, 0 bytes, exit 1). DEFAULT_STEPS=192
recoverable-from-header design sound (--steps correctly dropped). Findings:
- **MAJOR** `--cells` has NO upper bound → typed-but-malformed value OOM-ABORTS the process (4294967295
  → 34GB alloc fail exit 134; 1e8 → OOM-kill exit 137), violating NF-7 totality ("failures are values,
  never a panic/abort"). → fresh fixer: bound --cells (return ArgError::InvalidValue above a documented
  P0 cap).
- **MINOR** EngineSetError → StepError::Schema(UnsupportedHeaderSchema) mapping is semantically
  misleading (registration error rendered as schema/PanicUnwind). CONFIRMED unreachable for the
  placeholder set (ID=1 in-range+unique). → DEFERRED (tracked follow-up: dedicated cause when the real
  engine set lands; frozen StepError has no clean registration cause at P0).
- **MINOR** scan_u64 requires no whitespace before ':' — tool-produced records always round-trip (edge
  never emits that form), robustness gap only. → fixer to add optional-whitespace tolerance (low-risk).
- **NIT** scan_u64 duplicated in reproduce/render (documented self-containment). Terminal paths
  (EmitClosed/StepError/clean) each correct + single-terminal (critic-verified).
- **PERF (root-caused, not a correctness bug)** ~186s cli tests = step_with's ~3 WorldState clones/step
  × default n_cells_default=10,242 × 192 steps × many full-path tests. WILL bite GOLDEN/THREADCOUNT +
  sub-smoke + cargo mutants. → fixer: CLI tests use SMALL --cells (determinism holds at any count); keep
  the realistic default for production. (step_with clone-trim = P1 perf follow-up; not a P0 correctness item.)
Round outcome: MAJOR present → fresh fixer + focused re-critic (D-009).

## M1 / Wave 8 — P0-CLI: ROUND 2 (MAJOR fix) + ROUND 3 (B1 BLOCKER fix) → ACCEPT
Round 2 (fixer, focused re-critic): --cells capped at MAX_CELLS=131_072 on the run path (OOM-abort →
clean exit 1); CLI tests at TEST_CELLS=16 (274s → ~1.7s); scan_u64 whitespace tolerance. Re-critic
found B1.
- **B1 [BLOCKER]** the cap was enforced ONLY on the run path; `ages reproduce` read n_cells from the
  record header and built a WorldState with NO cap re-check. reproduce_key does NOT cover n_cells, so a
  self-consistent oversized record passed the gate and OOM-aborted (exit 134). The fixer had also
  committed an exploit example (craft_header.rs w/ unwraps). → orchestrator fixed inline (mechanical
  security guard): ReproduceError::CellsOutOfRange returned BEFORE any WorldState build; exploit example
  removed; regression test crafts a self-consistent oversized record → refused cleanly.
Round 3 (fresh focused re-critic of the B1 closure): ACCEPT — end-to-end verified oversized reproduce
exits 1 (not 134) at several values incl. cap+1/u32::MAX, no allocation on refusal; INDEPENDENTLY
enumerated all CLI world-build sites (run capped / reproduce capped / render builds no world) → NO
sibling bypass; guard is `> MAX_CELLS` (==cap still reproduces), ordered before the key gate; byte-identity
+ forged-key refusal unchanged; exploit artifact gone; no runtime unwrap; gates green (cli 45+7 tests <1s).
Deferred follow-ups (tracked, NOT P0 blockers): (i) EngineSetError → a dedicated StepError cause when the
real engine set lands (currently mapped to Schema, unreachable for the placeholder); (ii) step_with's
per-phase WorldState clones = P1 perf (the reason default-cells runs are slow); (iii) scan_u64 first-find
hardening if header values ever become strings.
Round outcome: **CLEAN — ACCEPT** → **P0-CLI accepted.** M1 now 16/18 done. The integrator binary
`ages run/reproduce/render` works end-to-end; the P0 substrate is proven at the binary level.

## M1 / Wave 9 — P0-HARNESS-GOLDEN (`harness/determinism/tests/golden_seed.rs`) [∥ THREADCOUNT]
Crate-scoped gates: build ✓ · clippy -D warnings (forced recompile) ✓ · fmt ✓ · 5 tests ✓ (4 consecutive
runs, zero flakiness). Integration-test arm (no src/lib.rs edit).
Critic (fresh, adversarial) ran the vacuous-assertion hunt with INJECTION: copied the predicate logic into
a throwaway probe and confirmed `assert_real_record` rejects empty/garbage/2-line-stub/no-keyframe records,
and the `different_seeds_produce_different_records` discriminator collapses the BTreeSet on a constant-record
regression (caught). Seed lands in the header bytes ("seed":N) so the discriminator can't false-pass.
INDEPENDENTLY confirmed determinism: release `ages run --seed ... --cells 16` twice → identical SHA-256;
real record = 197 lines, header-leads, 3 keyframes (genesis+64+128 at DEFAULT_STEPS=192/cadence=64), RunEnd
terminal. Text scans match the edge's actual compact #[serde(tag)] NDJSON verbatim. Honest scope: reproduce_key
includes build_platform_fp ⇒ the arm correctly claims P0 SINGLE-BUILD determinism only (D-008), reproduce-
from-header is the same-build half. Findings (no BLOCKER/MAJOR/MINOR):
- **NIT1** inconsistent .expect() message richness across tests → DISMISSED (cosmetic, integration test).
- **NIT2** temp filename uses process::id() only (not +nanos) → DISMISSED (single-threaded test binary;
  best-effort cleanup; total IO, can't panic-mislead).
Round outcome: **CLEAN — ACCEPT** → **P0-HARNESS-GOLDEN accepted.** M1 now 17/18 (only THREADCOUNT remains,
its stalled arm under recovery).

## M1 / Wave 9 — P0-HARNESS-THREADCOUNT (`harness/determinism/tests/thread_count.rs`) [FINAL M1 task]
NOTE: the original implementer ran long (real threads × repeated runs) and an interim draft (with a
fragile adversarial-data contrast) is what GOLDEN glimpsed failing; the agent then rewrote the contrast to
a true-by-construction absorption witness before finalizing. A recovery fixer (dispatched on a mis-read
stall signal — transcript-mtime lag, L21) confirmed the on-disk file was already the robust version and
made NO edits. Orchestrator independently re-verified: witness-based, clippy/fmt clean, 3× green.
Crate-scoped gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 6 tests ✓ (6/6 across 5+ runs, deterministic).
Critic (fresh, adversarial) — INJECTION-verified the headline is load-bearing: replacing canonical_combine
with a plain `+` left-fold over partials DIVERGED from serial at K=4/K=8 while the genuine canonical path
matched at all K → the thread-count-invariance assertion catches a real combine regression. Determinism: both
canonical_parallel_sum and naive_parallel_sum collect partials in SPAWN/PIECE order (handles.into_iter()),
NOT completion order — no scheduler dependence; all joins panic-surface. Witness [1.0,1e16,-1e16,1.0]
verified by independent arithmetic: canonical=0.0 vs naive-left-fold=1.0, bit-for-bit, scheduling-independent.
Integer arm exact (i128). Record byte-stability arm byte-equal + non-trivial, small cells (0.04s). Honest
scope (D-001): proves the REDUCTION's thread-count invariance + record byte-stability, NOT a multi-threaded
engine run (P0 engine is single-FP-thread) — no over-claim. Findings (no BLOCKER/MAJOR/MINOR):
- **NIT** the headline is a combine-SHAPE/parenthesization check; a single-partial 1-ULP perturbation is
  absorbed (not caught) at K=2/4/8 on N=1009. → NOTED/dismissed (the realistic contract failure mode —
  wrong combine shape — IS caught; per-partial-bit fuzz is beyond AC-P0-05's scope; critic confirmed this
  does not weaken acceptance).
Round outcome: **CLEAN — ACCEPT** → **P0-HARNESS-THREADCOUNT accepted.**
### 🎯 MILESTONE 1 (P0 — determinism/conservation substrate) COMPLETE: 18/18 tasks accepted.
Next: P0 milestone-completion gates (CODEMAP regen, full suite, cargo mutants ≥80% on P0 crates, runtime
sub-smoke [the golden harness IS the sub-smoke], CI/observability, audit loop) → then D-013 P0 PR + merge.

## ===== P0 MILESTONE-COMPLETION GATES =====
- **Full suite:** `cargo test --workspace` → 377 passed / 0 failed. build ✓ · clippy -D warnings ✓ · fmt ✓.
- **Supply chain:** `cargo deny check` → advisories ok · bans ok · licenses ok · sources ok.
- **Coverage (D-005 ≥90% kernel line):** `cargo llvm-cov` (excl. harness/tests/main) → **TOTAL 97.34% line,
  97.76% region, 98.44% function.** Per-crate 95–100% except engine/src/lib.rs (86.13% line — test-fixture +
  defensive paths; region 94.93%, fn 90.48%). PASS. (Follow-up: harden engine/lib.rs line coverage in P1.)
- **Mutation (D-005 ≥80% on the determinism/conservation core):** `cargo mutants -p ages-conserve
  -p ages-numerics` → 322 mutants: **189 caught, 40 missed, 92 unviable, 1 timeout ⇒ 82.2%** (caught/viable).
  PASS. NOTE: mutants runs each crate's OWN unit tests only; the 40 missed cluster in accumulate.rs/draw_u64
  is ADDITIONALLY pinned by the multirate harness (AC-MR-00 expm1-vs-Euler) not in this scope — true
  end-to-end coverage is higher. Follow-up (tracked, P1): add numerics unit tests to kill the accumulate/rng
  arithmetic-shape mutants directly.
- **Runtime sub-smoke (SPEC §7.2):** PROVEN — golden_seed harness (AC-P0-01) + orchestrator binary smoke:
  `ages run --seed 42 --cells 16` twice → byte-identical NDJSON; RunEnd terminal ⇒ conservation closed
  (AC-P0-02); header-leads + sparse (3 keyframes / 192 beats, AC-P0-07); reproduce-from-header byte-identical.
- **CI / IaC:** `.github/workflows/ci.yml` (gates on pinned 1.94.1 + FP rustflags; coverage job; scoped
  mutation job). `rust-toolchain.toml` + `deny.toml` + `.cargo/config.toml` already present. **CODEMAP.md** authored.
- **Observability:** P0's observable surface is the NDJSON record (header + sparse events) + the structured
  `Event::Diagnostic` channel (no in-kernel logging — NF-7); documented in CODEMAP + ARCHITECTURE.
All P0 ACs (AC-P0-01..07) are met by an accepted test/harness. Pending: milestone AUDIT LOOP → then D-013 PR+merge.

## ================= P0 EXIT (Milestone 1) — GO, MERGED =================
Milestone audit: **P0 EXIT: GO** (no BLOCKER/MAJOR; 2 MINORs cleared: M1.status=done, conserve testonly
trybuild added to CI; 1 NIT engine/lib.rs 86% line tracked to P1). Gates: 377 tests, clippy/fmt/deny clean,
cov 97.34% line, mutation 82.2%, sub-smoke proven end-to-end. **PR #4 merged to main (09212af)** per D-013.
P0 = the determinism/conservation substrate is complete, integrated, and verified.
Next: P1 (the engines) — architecture/planning pass first (compounding), then wave-by-wave implement→critic.

## M2 / P1 Wave 0 — P1-SUBSTRATE-AMEND (`engine`/`world`/`schedule`/`engines` + cli call-site)
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 388 tests ✓ (up from 377); D-011 trybuild fixtures still
fail-to-compile; run-twice + reproduce byte-identical on the new build.
Critic (fresh, adversarial) wrote 6 off-book-route probes against the public ages-world API — ALL fail to
compile (E0594/E0451/E0596/E0616; double-commit is a safe no-op) → **D-011 HELD through the per-invariant
registry generalization**; no third off-book reservoir (new pub fields carry no Stock). Determinism HELD
(Vec registry, no HashMap; fixed [Phosphorus,Population] order; total canonical_boundary_order). StepCtx
threading CORRECT per firing (slow→SLOW_TIER_SENTINEL; sub-step→its sub_step_coord; macro_tick/dt/seed from
RunCtx). Deferred-commit verbatim-scalar CORRECT (one f64 binding both legs, never re-derived). cli edit
minimal/correct. No P0 regression; NF-7 + forbid-unsafe intact. Findings (no BLOCKER/MAJOR):
- **MINOR-1** per-invariant closure passed grid `n_cells` (not the arm element count) → under-scaled ε_tol
  for the Population arm (len n_cells*K). → **FIXED inline**: closure now uses `before_arms.len()` as the
  tolerance basis (== n_cells for Phosphorus, so no change there; correctly scales Population). Gate-green;
  no byte-output change (tolerance is not emitted).
- **MINOR-2 (report accuracy)** the implementer's report claimed the record is "byte-identical to P0" — it is
  NOT, and correctly so: the P1 Fast-tier placeholder fires at `sub_step_coord=0` vs P0's SLOW_TIER_SENTINEL,
  so its draws/flux/beats changed (an intended D-014 consequence; P0's value was an explicit placeholder).
  The BINDING guarantee — two runs of the NEW build byte-identical + reproduce-from-header identical — holds
  (orchestrator-verified). No frozen P0 golden vector exists; recorded for honest accuracy.
- **NIT** `accrue_deferred` doc said non-finite is ignored but the code accumulated it (NaN-poison risk). →
  **FIXED inline**: non-finite amount is now a no-op at accrual (matches the doc; commit still refuses too).
Round outcome: **CLEAN — ACCEPT** (MINOR/NIT inline per D-009; logic fixes gate-verified, no byte-change) →
**P1-SUBSTRATE-AMEND accepted.** Substrate is P1-ready. Wave 1 (P1-STAR → P1-INTERIOR) opens next.

## M2 / P1 Wave 1 — P1-STAR (Engine 1, Star, Slow) [`engines/star.rs` + `world` arms]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 407 tests ✓ · star.rs 99.52% cov · D-011 fixtures reject ·
run-twice byte-identical.
Critic (fresh, EX-ASTRO/EX-CONS/EX-TEST): the 4 MODIFIED Wave-0 world tests verified line-by-line as
LEGITIMATE truth-updates (registry now genuinely includes Energy+AngularMomentum; "unregistered" negative
tests retargeted Energy→Carbon preserving coverage; bit-identity + genesis tests UNTOUCHED) — NO
regression-masking. Single-writer (D-018) HELD: Star moves only Energy(orbital/spin)+AngularMomentum, never
touches radiogenic/interior-thermal (probe-confirmed bit-untouched); STAGES via accrue_deferred (not a move).
Conservation closes (paired transfer_arm); determinism held (rational-only physics, no transcendental/mul_add;
time-addressed draws; frozen purpose tags 0-3); D-011 preserved (private arms, off-book probes E0616/E0594).
NF-7 + honest P1-structure scope. Findings (no BLOCKER/MAJOR/MINOR):
- **NIT-1** companion DrawAddr reused for tidal draw_unit + beat-label draw_u64 (deterministic; harmless) → noted.
- **NIT-2 (architectural, tracked)** the staged deferred forcing is DROPPED at end of the Slow-tier
  with_reservoirs scope — the deferred ledger is scope-local, so Star→Interior hand-off is NOT end-to-end. →
  **D-019**: P1-INTERIOR (first consumer) must persist the deferred ledger in committed WorldState. P1-STAR is
  correct per its stage-don't-execute contract.
Round outcome: **CLEAN — ACCEPT** → **P1-STAR accepted.** M2 2/10. Next: P1-INTERIOR (carries D-019 seam fix).

## M2 / P1 Wave 1 — P1-INTERIOR (Engine 2, Slow) + D-019 deferred-ledger persistence
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 424 tests ✓ · interior.rs 99.3% cov · D-011 fixtures reject
· run-twice byte-identical.
Critic (fresh, EX-GEO/EX-ASTRO/EX-CONS/EX-TEST): D-019 ledger-in-WorldState WATERTIGHT — off-book probes
fail (E0603 private module / E0616 private field); double-commit + re-commit are NO-OPs (entry drained →
no double-spend, verified 5-macro-step probe Energy conserved, no leftover entry); cross-firing bit-identity
PROVEN (Star stages 0.1+0.2 → Interior commits the exact f64 to_bits() across SEPARATE with_reservoirs
scopes). Single-writer (D-018) HELD (Interior moves only interior-thermal/radiogenic + the tidal commit of
Star's accrual; never independently writes orbital/AngularMomentum/Phosphorus/Population). Conservation
closes (host assert_closure authoritative; ε-helper is a sum-level cross-check, NOT masking — per-leg
to_bits() paired exact). AC-P1-03 fork NON-VACUOUS + deterministic (512-seed sweep: Mobile 133/Stagnant
218/Episodic 161, 294 mode-change beats; draw-dominant vigor = documented P1-structure reachability choice,
honest per D-001). Rational-only physics; NF-7 clean; owned-files-only. Findings (no BLOCKER/MAJOR/MINOR):
- **NIT-1** commit_deferred doc said the erroring entry is "left pending" but it is DROPPED (correct — a
  non-committable amount must not poison later commits; unreachable from Star). → **FIXED inline** (doc
  corrected to: offending entry dropped, subsequent entries pending).
- **NIT-2** cli/run.rs still wires the P0 placeholder engine_set, so `ages run` doesn't yet drive Star/
  Interior. → **TRACKED for P1 completion**: wire the assembled lower-half engine set into the CLI run path
  before P1 EXIT (harnesses drive engines directly via step_with, so this only gates the end-to-end `ages
  run` planetary history). Not a per-engine concern.
Round outcome: **CLEAN — ACCEPT** → **P1-INTERIOR accepted.** M2 3/10. Cross-tier deferred seam now
end-to-end. Next: Wave 2 — P1-CLIMATE (Intermediate; Volatile escape terminal, runaway/snowball tip).

## M2 / P1 Wave 2 — P1-CLIMATE (Engine 3, Climate, Intermediate) [highest-risk engine]
(Recovered: a prior attempt crashed on an infra socket error after only world-side prep; reverted to
b5daadd, re-dispatched fresh.) Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 444 tests ✓ · climate.rs
98.7% cov · D-011 fixtures reject · no transcendental · run-twice byte-identical.
Critic (fresh, EX-CLIM/EX-CONS/EX-SCHED/EX-TEST): ALL high-risk surfaces watertight —
- Single-writer (D-018) CLEAN: sole production conserved move = paired transfer_arm(Volatile, atm→escape
  terminal) at line 383; Carbon/Nitrogen READ-ONLY via arms.arms; Energy/AngularMomentum/Phosphorus/
  Population never written.
- Volatile closure (AC-P1-01) NON-VACUOUS + host-enforced (registered + in conserved_arm_magnitudes →
  host assert_closure covers it); 512-seed probe Σ_before==Σ_after bit-exact; closes at n_sub=1 AND 4.
- Modified 2 world registry tests = legitimate truth-updates (Volatile added to expected order; Population
  magnitude index shifted with a real VOLATILE_ARM_COUNT assert) — no masking.
- AC-P1-03 NON-VACUOUS: 512-seed sweep runaway 141 / snowball 221 / temperate 150, mode-tip Beat asserted;
  pure fn of climate-state + time-addressed forcing draw (deterministic); draw-modulated forcing honestly
  scoped P1-structure reachability (TideLocked reserved/documented).
- AC-P1-02a stiff greenhouse REAL+bounded (quadratic vapor term, slope rises with T; x/(x+SCALE) saturation,
  no exp blow-up; stiff-term test load-bearing). rΔt-ceiling shrink itself harness-verified (out of scope).
- Determinism CLEAN: integer t^4 OLR + fixed-24-iter bisection inversion; no transcendental/mul_add; distinct
  frozen tags; defensive Carbon/Nitrogen read (baseline on empty). NF-7/totality clean.
Findings (no BLOCKER/MAJOR):
- **MINOR M1** cli `ages run` still wires the placeholder, so binary run-twice doesn't exercise Climate
  (covered by step_with unit test). → SAME tracked item as Star/Interior NIT-2: wire the real lower-half
  engine set into cli at P1 completion. (Harnesses drive engines directly via step_with.)
- **NIT N1** CLIMATE_DOSE coordinate reused for the global forcing draw + cell-0 dose-secondary (correlated
  but deterministic + documented) — SAME accepted pattern as Star's D-019 DrawAddr-reuse NIT. → deferred polish.
Round outcome: **CLEAN — ACCEPT** (both items pre-existing tracked patterns) → **P1-CLIMATE accepted.**
M2 4/10. Next: Wave 2 cont. — P1-GEOLOGY-DEEP (Slow; commits the deep-volatile cross-rate deferred transfer).

## M2 / P1 Wave 2 — P1-GEOLOGY-DEEP (Engine 4 deep, Slow) [AC-MR-0d consumer]
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 460 tests ✓ · geology_deep.rs 99.8% cov · D-011 reject ·
run-twice byte-identical · no transcendental.
Critic (fresh, EX-GEO/EX-CHEM/EX-CONS/EX-TEST): **AC-MR-0d bit-identity SOUND** — independently probed a
NON-zero source arm (pre-seeded 987654.321, accrue 1/3+1/7 over 4 sub-steps): the transfer is bit-identical
REGARDLESS of balance (source/dest land at exact `pre ∓ stored` bits via the one-amount-binding rule); the
genesis-zero in the unit test only cleans up the subtraction-RECONSTRUCTION check, NOT the transfer — so the
contract holds beyond genesis-zero. Multi-sub-step (1/4/16) commits the SAME stored scalar verbatim; ledger
drained (no double-spend). Single-writer CLEAN (production = commit_deferred ONLY; no transfer_arm/accrue
outside tests; no-accrual firing leaves arms byte-identical). Climate test edit LEGITIMATE (the now-false
`is_empty()` asserts updated; Climate CODE unchanged; defensive-read/baseline-fallback re-proven via Redox;
Climate single-writer independently covered). 4 world registry edits LEGITIMATE (truth-updates; the keys test
TIGHTENED to all 8 entries + exact arm counts). Volatile species 0(Climate)/1(deep) NO alias (distinct Eq
enum keys → distinct registry/closure). Conservation: Carbon/Nitrogen/deep-Volatile close + Energy/AngMom/
Volatile(0) still close (full set, no regression). Determinism + NF-7 clean. Findings (no BLOCKER/MAJOR/MINOR):
- **NIT** LIP gate draw + LIP beat-label draw share a DrawAddr but slice DISJOINT bit-ranges (53-bit unit vs
  bottom 4 bits) — deterministic, no alias; same documented Star-pacemaker pattern. → fine.
- **NIT (process)** the critic found+removed a leftover untracked `crates/engines/tests/zz_critic_probe.rs`
  from a PRIOR critic session that broke `clippy --all-targets`. Not in commit 119d10d (verified: git ls-files
  clean). → cleaned; LEARNINGS L24 added.
Round outcome: **CLEAN — ACCEPT** → **P1-GEOLOGY-DEEP accepted.** M2 5/10. Next: P1-GEOLOGY-SURFACE
(Intermediate; weathering + mass-closed C/N/O2 redox loop; ACCRUES the deferred deep commits).

## M2 / P1 Wave 2 — P1-GEOLOGY-SURFACE (Engine 4 surface, Intermediate, ID=5) — ROUND 1: ACCEPT-WITH-MINORS → fix MAJOR
Gates: build ✓ · clippy -D warnings ✓ · fmt ✓ · 476 tests ✓ · geology_surface.rs 99.8% cov · D-011 reject ·
run-twice byte-identical. Committed green at 1afe859 (critic-pending).
Critic (fresh, EX-CHEM/EX-GEO/EX-CONS/EX-TEST) verified WATERTIGHT: single-writer per Carbon CELL (deep 0/1
commit-only; surface 2/3/4; no cross-writer), signed-Redox closure host-enforced + non-vacuous, AC-MR-0d REAL
cross-rate bit-identical (deep commit-only / surface accrue-only / ledger drains), determinism + rational-only
+ NF-7 clean, the 3 cross-file test edits LEGITIMATE truth-updates. Findings:
- **MAJOR** AC-P1-02c depletion routing is wired for the WRONG SIGN + its happy-path test is production-
  unreachable. reduced-crust is documented "reducing (−)" (surface) yet "non-negative magnitude" (state.rs)
  — CONTRADICTORY. The only production move (reduced-crust→buried-organic) is a pure debit, so from genesis-
  zero reduced-crust only goes NEGATIVE (never positive). `route_depleted_reduced_crust` uses
  depletion_plan(|balance|) + transfers FROM reduced-crust → for the reachable negative near-zero regime it
  moves AWAY from zero (opposite of "retire to 0"). The passing AC-P1-02c test seeds reduced-crust POSITIVE
  (production-unreachable) ⇒ vacuous-by-reachability. Signed sum/closure always hold (paired) ⇒ NOT a BLOCKER,
  but the depletion-terminal deliverable is semantically wrong for its own convention + effectively untested
  against reachable state. → fresh fixer.
- **MINOR** Phosphorus "available↔buried" maps to SPATIAL cells 0→1 of the per-cell nutrient array (mislabeled
  as reservoir-type on multi-cell worlds); conserves + single-writer + never-terminal hold; `move_phosphorus`'s
  `_prev` is dead. → fixer: model available/buried as dedicated arm cells OR document honestly + drop dead param.
- **NIT** reduced-crust sign-convention doc internally contradictory (root of the MAJOR). → fixer reconciles.
Round outcome: MAJOR present → fresh fixer + focused re-critic (D-009).

### P1-GEOLOGY-SURFACE — ROUND 2 (MAJOR fix, recovered from stalled fixer): RE-CRITIC ACCEPT (empty ledger)
The fixer stalled at finalization (L21); work was complete+compiling → orchestrator finalized gates + did the
residual Phosphorus MINOR cleanup. Re-critic (fresh, focused on the delta 1afe859→8a70e03): EMPTY findings
ledger. Sign-coherence REAL (probe 40 seeds × 60 ticks: reduced-crust stays >=0, reaches the [0,floor]
depletion regime; production debit CLAMPED at 0; state.rs + surface docs AGREE). AC-P1-02c routing correct +
NON-VACUOUS (depletion_plan on the raw non-negative balance lands at exactly 0, credits redox-ESCAPE,
oxidized-mineral UNCHANGED, signed sum preserved, step-floor, Diagnostic; MUTATION tests confirm the test
FAILS on wrong-destination / reversed-direction / non-zero-landing). NO regression (full set closes; AC-MR-0d
bit-identical; single-writer; byte-determinism). Phosphorus _prev removed + honest spatial-proxy doc. Hygiene
clean; geology_surface.rs 99.8% cov. Round outcome: **CLEAN — ACCEPT** → **P1-GEOLOGY-SURFACE accepted.**
M2 6/10. Wave 2 complete (Climate + Geology deep+surface). Next: P1-LIFE (last lower-half engine, Fast).

## M2 / P1 Wave 3 — P1-LIFE (Engine 5 / register ID=6, Fast) — ROUND 1: REJECT (D-011 BLOCKER)
Orchestrator independent assessment (pre-critic): the engine itself is strong (Population-only moves via
paired transfer_population, accumulate-based cohort, endogenous boom-bust, AC-P1-02b mortality Flux,
gates report green) BUT it re-opened a D-011/AC-P0-06 hole:
- **B1 [BLOCKER]** `WorldState::seed_lineage_population(&mut self, cell, slot, value) -> bool` is an UNGATED
  `pub fn` doing `arena.set(slot, Stock::genesis(value))` — an OFF-BOOK Population mutator (no pairing, no
  transfer, callable mid-run by ANY &mut WorldState holder incl. an engine's advance). Re-opens the exact
  hole the 3-round D-011 saga + D-010 closed; existing trybuild fixtures don't catch it (they test
  field-assign, not this method). Production Life only uses it in #[cfg(test)] (all 4 calls > line 617);
  production advance() is conservation-clean (transfer_population only). → fix = D-010 pattern: gate behind
  `testonly` feature, ages-engines enables it as a DEV-dep only, verify cli has no testonly, add a
  compile-fail fixture. Fresh fixer (D-009).
- **ITEM 2 [to assess]** AC-P1-04 boom-bust is demonstrated with Life ALONE, not the full set, because the
  catastrophe engines (Climate forcing-swing, Geology-deep LIP, Interior episodic-flip) tip catastrophe_open
  on EVERY seed in a multi-step run (20000-seed scan) → no quiescent catastrophe-free world is reachable with
  the full set. Life-alone is a defensible endogeneity proof, but "no quiescent seed reachable" is a
  CROSS-ENGINE provisional-threshold concern that also threatens the harness wave (AC-P1-01/MR-01 need
  quiescent spans). Not the Life fixer's to tune (it doesn't own those engines) → TRACK for the harness wave
  / a threshold-calibration decision; re-critic to confirm the Life-alone AC-P1-04 proof is sound + honestly scoped.
Committed Life as a flagged WIP checkpoint (unmerged branch) for durability; B1 fix + re-critic next.

## M2 / P1 Wave 3 — P1-LIFE: ROUND 2 (full critic of engine + D-011 fix): ACCEPT-WITH-MINORS → engine ACCEPTED, AC-P1-02b reassigned
Full critic (fresh, after the orchestrator-caught D-011 BLOCKER was gated): independently RE-VERIFIED all
substantive properties — D-020 single-writer (Population-only; C/R/P byte-identical with vs without Life),
D-011 gating WATERTIGHT (seeder absent from default surface, both cargo tree checks EMPTY, fixture-proven, no
other off-book route), Population closure non-vacuous (host assert_closure, n_sub=4, never negative),
AC-P1-04 endogenous boom-bust (16/16 seeds non-monotonic, deterministic, catastrophe-free), AC-MR-00/0a
accumulate-not-Euler, determinism + byte-identity. Findings:
- **MAJOR** AC-P1-02b OVER-CLAIMED: the over-mortality branch is dead code (accumulate-decay is always > 0 so
  deaths < standing always), `mortality_flux` is built then DISCARDED (`let _`), and the FROZEN Engine::advance
  has NO Flux out-channel + plan_step's proposed_fluxes is EMPTY — so NO engine flux reaches the scheduler
  shrink ANYWHERE (a SUBSTRATE gap, also blocking Climate's AC-P1-02a). Net non-negativity IS safe (pre-clamp),
  but "forces the step-shrink" is unwired. → ORCHESTRATOR RESOLUTION (honest down-scope + substrate task,
  grounded in the critic finding + spec): (1) corrected life.rs AC-P1-02b prose + test to honest "readiness;
  the shrink wire is deferred (D-021); non-negativity via pre-clamp is the real guarantee"; renamed the test
  `..._mortality_flux_well_formed_readiness` (proves the Flux is well-formed/admissible-resolvable in
  ISOLATION, NOT an end-to-end shrink); (2) removed AC-P1-02 from P1-LIFE's claimed ACs; (3) added
  **P1-FLUX-CHANNEL** (D-021) — the engine→scheduler proposed-flux out-channel that realizes + harness-verifies
  AC-P1-02a/b. Life engine logic UNCHANGED (verified correct); AC-P1-02b's real realization gets full
  implementer→critic at P1-FLUX-CHANNEL.
- **MINOR** AC-P1-04 full-set quiescent span unreachable (catastrophe engines tip every seed) — Life-alone is a
  SOUND/stronger endogeneity proof; honestly tracked (ITEM 2, cross-engine threshold-calibration for the harness wave).
- **NIT** the default-surface absence-proof runs only under `cargo test -p ages-world` (resolver-v2 unifies the
  dev-dep testonly onto the workspace test build); the cargo-tree D-010 check is the real guarantee. → CI must
  run the per-crate test (already added a conserve testonly CI step at P0; add ages-world too at P1 completion).
Round outcome: engine **ACCEPTED** (AC-P1-01/04/05); AC-P1-02b → P1-FLUX-CHANNEL (D-021). M2 7/11.
### Wave 3 done: all 6 lower-half engines (Star/Interior/Climate/Geology-deep/Geology-surface/Life) accepted.
Next: P1-FLUX-CHANNEL (D-021 substrate, realizes AC-P1-02a/b shrink) → harness wave (MR/RANGE-CONSERVE + ITEM-2
threshold tuning so quiescent spans are reachable) → FEASIBILITY-SEED → P1 completion gates → PR+merge.

## M2 / P1 Wave 3.5 — P1-FLUX-CHANNEL (D-021, AC-P1-02a/b) — ROUND 1: ACCEPT-WITH-MINORS → fix MAJOR
Gates: build/clippy/fmt clean · 490 tests · AC-P1-02a/b/c pass · D-011 reject · cli byte-identical. Committed
green at c250476 (critic-pending).
Critic verified WATERTIGHT: flux-collection determinism (ascending-ID Vec, no HashMap, byte-identical
re-collection), additive default-empty trait (only Climate/Life override; 4 engines + P0 unchanged),
single-writer preserved (propose_fluxes moves nothing; Climate growth-arm is a pure ceiling label),
**proposed-rate == realized-rate** (both route through cohort_state_at+integrate_cohort; diff ~1e-14 FP),
AC-P1-02a non-vacuous (hot shrinks, cold + tiny-rate don't). Findings:
- **MAJOR** Life `worst_mortality` ranks cells by `rate·standing` (EXPOSURE) but the positivity ceiling binds
  on the cell with smallest `standing/rate` (soonest dt-to-negative) — OPPOSITE weighting. Probe (2-cell:
  std 1000/rate-moderate vs std 0.05/rate-high): it reports the std-1000 cell (admissible at base → NO shrink)
  while the std-0.05 cell's summed mortality vastly exceeds its stock → AC-P1-02b shrink MISSED for the actual
  offending cohort in a heterogeneous world. Population non-negativity NEVER violated (accumulate decay +
  pre-clamp) + channel not yet run-loop-wired ⇒ MAJOR not BLOCKER, but it's the wrong invariant in the helper
  the harness wave consumes; the uniform-cell test can't catch it. → fresh fixer: rank by smallest
  `standing/rate` (the binding cell) OR report per-cell fluxes; add a heterogeneous-world test.
- **MINOR** over-mortality Diagnostic branch effectively dead (accumulate decay always < standing). Honestly
  documented. → fixer: remove or keep clearly documented.
- **NIT** Climate growth `Flux::growth(arm, r, r)` sets the additive `rate` = r as a non-physical placeholder
  (only relative_rate is consumed). → fixer: set additive rate 0.0 for clarity.
Round outcome: MAJOR present → fresh fixer + focused re-critic (D-009).

## M2 / P1 Wave 3.5 — P1-FLUX-CHANNEL: ROUND 2 (MAJOR fix re-critic): ACCEPT (clean)
Re-critic (fresh, focused on 0029b21 vs c250476): binding-cell key CORRECT (smallest standing/rate via sound
cross-multiplication — overflow→inf comparisons total, no div/NaN/panic; only finite-positive cells enter);
the heterogeneous test is NON-VACUOUS + distinguishing (asserts the binding cohort != the max-exposure cohort,
the OLD key's flux IS admissible at base → would NOT shrink, the fixed channel shrinks dt<base, Population >=0);
proposed==realized rate PRESERVED (dt-independent rate, same integrate_cohort); dead Diagnostic cleanly+honestly
removed; Climate Flux::growth(arm,0.0,r) correct (only relative_rate feeds the rDt ceiling). No regression
(491 tests, all closures, AC-P1-02a/c, determinism, cli byte-identical). NIT: 2 defensive guard lines uncovered
(non-blocking, file 98%). Round outcome: **CLEAN — ACCEPT** → **P1-FLUX-CHANNEL accepted.** M2 8/12.
AC-P1-02 (a/b/c) admissibility-shrink genuinely realized across engines. Next: P1-QUIESCENCE-TUNE (D-022, ITEM 2),
then the harness wave (MR + RANGE-CONSERVE + FEASIBILITY-SEED) → completion gates → PR+merge.

## M2 / P1 — P1-QUIESCENCE-TUNE (D-022/ITEM2): ACCEPT (empty ledger)
Critic: threshold-ONLY confirmed (6 const values; life.rs 100% test-only; catastrophe-trip CONDITION shapes
untouched). Both regimes reachable + NON-VACUOUS two-sided (re-flood probe → quiescent test FAILS; zeroed probe
→ reachability test FAILS; 38% quiescent w/ 3.8x margin over the 10% floor). Catastrophes still draw-gated
(rarer not zeroed). Runaway-on-greenhouse-world ACCEPTABLE for AC-P1-03 (hand-picked SEED, not world-constrained;
RUNAWAY_TEMP 3.0→2.2 keeps band edges sensible; standard-world gain = P5). No regression (492 tests; closures/
determinism/single-writer/D-011; constants_content_fp UNCHANGED — table untouched). **CLEAN — ACCEPT.** M2 9/12.
Quiescent spans now reachable → harness wave (MR ∥ RANGE-CONSERVE ∥ FEASIBILITY-SEED) unblocked.

## M2 / P1 — Harness wave + P1-EXIT completion gates (M2 12/12)
Fresh-eyes critics (implementer ≠ critic) on the Wave-4 harness tasks + NIT-2 CLI wiring:
- **P1-MR-HARNESS** → VERDICT NIT (resolved inline): 8 AC-MR arms (00/0a/0b/0c/0d/0e/0f/01) driving the REAL
  full_life_set via step_with + closed-form substrate. AC-MR-0d surface→deep commit BIT-IDENTICAL (to_bits)
  to the fine accumulator (D-011/D-019 verbatim, no recompute) — load-bearing, critic-verified. Every arm
  non-vacuous (Euler/naive-cancellation/injected-false-negative/naive-parallel-fold discriminators, all
  exceeding floored tol by orders of magnitude). AC-MR-0f synthetic oscillator; full-Life attractor DEFERRED
  to P5 (D-001/D-006). Inline fixes: epsilon_tolerance-derived bound (was one hand-rolled tol); dropped unused
  ages-conserve dev-dep. 22 tests, determinism stable ×3. Commit 228610b.
- **P1-RANGE-CONSERVE** → VERDICT ACCEPT (NIT-only, inline): AC-P1-01..05 over the REAL full_life_set.
  Key call — the coarse==fine narrowing (cohort-path → conserved-invariant SUMS) is a CORRECT honest reading,
  NOT a weakening: the D-022 hand-seed span is classifier-ACTIVE (activity saturates ≈1.0), so per AC-MR-01
  "active span: policy refuses coarse"; conserved sums ARE n_sub-invariant (NF-2) and close at every
  resolution. D-010 testonly invariant holds (ages-cli testonly = empty). 02b binding-cell ranking +
  02c sign-coherent ESCAPE routing verified NON-regressed. 13+4 tests. Commit 0ab2233.
- **P1-FEASIBILITY-SEED** → orchestrator-verified (doc-only §5 DoF/constraint ledger seed; AC-P1-06 honestly
  DEFERRED to M3). Commit 6ff5ce9.
- **NIT-2 (wire real lower-half set into `ages run`)** → fresh critic VERDICT ACCEPT: kernel() drives
  full_life_set; run-twice BYTE-IDENTITY holds (real binary sha + AC-P0-01); render-class "dead" GENUINELY
  true (production genesis world has no testonly biosphere → biomass 0 → no biospheric epoch → classifier
  Dead), not masked; RenderState::default() kept (P4 enrichment deferred D-024); D-010 intact; scope =
  crates/cli/src only. Commit 1e52188.

P1-EXIT quality gates (orchestrator-run, mirroring CI):
- cargo build/clippy -D warnings/fmt --check/test --workspace: ALL GREEN (zero failures, 42 test-result-ok).
- Coverage (cargo llvm-cov, kernel crates): **97.97% lines / 98.30% regions** (≥90% floor). conserve 98–100%,
  numerics 99–100%, every engine 97–99%.
- Mutation (cargo mutants, conserve+numerics core): **322 mutants → 189 caught / 40 missed / 92 unviable /
  1 timeout ≈ 82% caught** (≥80% floor, D-005). The 2 conserve misses are BENIGN/equivalent — closure.rs
  i128_diff_as_f64 only formats a *failed*-closure diagnostic residual (verdict is exact integer equality),
  and reservoir.rs is_terminal has ZERO production consumers (forward-looking predicate; sole caller is a
  test). numerics misses are P0-frozen internal-bit equivalent-ish (RNG finalize mixing, bisection internals,
  quantile) where determinism tests pin reproducibility not exact internal bit values. TRACKED hardening:
  golden internal-bit vectors for rng/reduce/quantile + a non-terminal is_terminal assertion — non-blocking,
  to land when those predicates gain production consumers (L23: no churn of accepted determinism crates now).
- CODEMAP refreshed to P1 (commit 326c1cd).

## P1 EXIT — independent milestone audit: GO (mergeable)
Fresh-eyes auditor (did not build any P1 code) independently re-ran gates and verified the deliverable:
cargo build/clippy -D warnings/fmt --check/test --workspace = **517 passed / 0 failed**; D-010 testonly leak
EMPTY; trybuild off-book (conserve 4/4 + world population/reservoir fixtures) fail-to-compile correctly; CLI
`ages run`/`reproduce`/`render` work end-to-end, run-twice byte-identical. Per-AC table confirmed every claimed
AC-P1-01..05 + AC-MR-00..0e/0f/01 is met by a real non-vacuous test driving the real engines where required;
all 12 M2 tasks done-with-acceptance; honest-scope deferrals (AC-P1-06→M3, thermal split→P4, AC-MR-0f→P5,
coarse==fine narrowing) recorded and NOT falsely claimed; scope = engines 1–6 only (no 7–12, no P4/P5 smuggling).
Findings: one MINOR (bookkeeping — flip M2 milestone status to done; done at merge) + one observation (no
premature EXIT line — correct). **VERDICT: GO — P1 complete-and-verified, may merge to main.** → proceeding to
P1 PR + merge (D-013), then PAUSE (D-023).

## M3 / Wave A — P15-CRATE-SCAFFOLD (round 1)
### Objective-gate findings (orchestrator independent re-run)
- **[MINOR — FIXED] fmt:** `cargo fmt --check` exit 1. The implementer pre-declared `pub mod ledger;
  pub mod stubs; pub mod driver; pub mod solver;` in `crates/feasibility/src/lib.rs`, but rustfmt's
  default `reorder_modules` sorts them; the implementer's self-reported "fmt green" was WRONG (caught
  only by the orchestrator's independent re-run — the reason gates are re-verified, not trusted).
  Resolution: ran `cargo fmt` → modules sorted to driver/ledger/solver/stubs (semantically inert).
  Re-verified ALL gates: build clean · clippy -D warnings exit 0 · fmt exit 0 · test 518/0 · deny ok.

### Model-critic round (fresh structural critic — did NOT implement)
- **VERDICT: CLEAN** (all 8 D-026-adherence checks PASS: leaf DAG / dep direction, harness/oracle untouched,
  cross-cutting Cargo.toml members-only, manifest idiom, module pre-declaration, honest-scope zero-logic stubs,
  tree clean).
- **[MINOR — FIXED] missing per-crate clippy header:** `crates/feasibility/src/lib.rs` had only
  `#![forbid(unsafe_code)]`, missing the `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic,
  clippy::todo)]` that all 12 other lib crates carry. Added in the scaffold (compounding: Wave B–D inherit it).
  Re-verified: clippy -D warnings exit 0, fmt exit 0, feasibility tests pass. (L25/L26 codified.)
- **[NIT — noted]** harness/feasibility dev-deps are pre-provisioned for Wave D; prune to actual `tests/` usage
  in P15-HARNESS. No action now.
- **Round outcome:** CLEAN (no BLOCKER/MAJOR; both MINORs resolved inline per D-009 + objective gates re-green).

## M3 / Wave B — P15-LEDGER-CORE (round 1, two fresh critics)
Objective gates (orchestrator-verified): build · clippy -D warnings(pedantic) · fmt · 547 workspace tests/0 ·
deny ok · coverage 99.73% line / 100% fn on ledger.rs. Then two fresh model critics:
### EX-CONS transcription-audit critic — VERDICT: CLEAN on fidelity (3 MINOR coverage gaps)
- Transcription CLEAN: all 71 values/ids/owners, the 8-LiveTableField/63-SourceConst split, and all 7
  arm-balance readers (Energy/AngMom/Volatile/Carbon/Nitrogen/deepVolatile/**Redox**, signed Σ|arms| L15)
  verified correct against P1-PLAN §5 + engine source + ConstantsTable::provisional(). Count-pins genuine.
- [MINOR-1] greenhouse growth-rate `r` (AC-P1-02a) has no constraint → DEFER (D-027; no committed-state aggregate).
- [MINOR-2] Phosphorus arm-balance has no constraint (reader `WorldState::nutrient()`/Invariant::Phosphorus exists) → FIX (add).
- [MINOR-3] Population conserved-arm CLOSURE not represented (only MinLineagePopulation floor + BoomBust) → FIX (add).
### EX-CAL correctness/contract critic — VERDICT: FINDINGS 7 (1 MAJOR, 3 MINOR, 3 NIT)
- [MAJOR M1] `signed_residual` is "0 iff inside, signed distance outside" — a solver using `residual ≤ 0` would
  silently PASS AtLeast/Floor violations (8/16 constraints). Code is internally consistent (contains/is_satisfied
  use exact-zero). FIX: tighten the doc + add `violation_magnitude()->residual.abs()`; solver uses is_satisfied()
  for membership + |residual| for descent. (Confirmed: LiveDof split real, all 17 readers bind real APIs,
  perturb/read exact inverses, f64_to_u32 total, is_live⟺Substrate does NOT fight P15-STUBS.)
- [MINOR m1] `MeanActivity` reads one scalar not a mean → rename/doc. [MINOR m2] `activity_trace` half-wired
  (driver-reserved) → doc. [MINOR m3] greenhouse-r/mortality-flux no constraint → D-027 deferral note (dup of MINOR-1).
- [NIT n1] lip_catastrophe_rate band 0.5±0.5 is currently un-failable → doc as provisional/tighten-at-P5.
  [NIT n2] reach() uses Center{0.5,0.5,AtLeast} == Floor(0.0) → unify/doc. [NIT n3] BoomBust amplitude order-invariant → doc.
### Resolution plan: fresh fixer applies M1 (doc+helper), adds Phosphorus + Population arm-balance constraints
(MINOR-2/3), applies the MINOR/NIT doc-clarity fixes; greenhouse-`r` deferred (D-027). Then a fresh re-review round.

### Round 2 (fresh critic, empty context — verifying the fixer's resolutions)
- **VERDICT: CLEAN.** Independently verified every round-1 finding's resolution + the 2 new constraints against
  ground truth (`ages_world` state/arena, `Stock`): M1 `violation_magnitude == signed_residual.abs()` + tightened
  docs + trap tests (residual<0 ∧ !is_satisfied ∧ vm>0 on AtLeast/Floor); PhosphorusArmSum reads committed
  `nutrient()` (Σ|arms|, Invariant::Phosphorus); PopulationArmSum sums |value| over lineage_population cells×slots
  in stored order (Invariant::Population), distinct from MinLineagePopulation/BoomBust; counts 18 constraints /
  9 arm-balances pinned; 71-DoF unchanged (no lever crept in); D-027 deferral honest; all MINOR/NIT docs present;
  no regression, crate stays forbid(unsafe)+no-unwrap/panic, NF-1 determinism intact.
- **Wave B P15-LEDGER-CORE: CLEAN ROUND — accepted.** (Round 1 had 1 MAJOR + 5 MINOR + 3 NIT across two fresh
  critics; fixer resolved all, greenhouse-`r` deferred per D-027; round 2 fresh critic CLEAN.)

## M3 / Wave C — P15-STUBS ∥ P15-DRIVER (round 1, two fresh critics)
Objective gates (orchestrator-verified): build · clippy --all-targets -D warnings · fmt · 576 workspace tests/0 ·
deny ok · coverage driver 99.25% / ledger 99.54% / stubs 99.67% line. ledger.rs edits confirmed ADDITIVE
(is_live/table_field extended for LiveStubParam; 71-DoF seed + 18 constraints untouched). Cargo.toml = dev-dep
testonly only (AC-P0-06 intact). No stray probe files.
### EX-CAL critic (STUBS + additive ledger) — FINDINGS 6 (0 BLOCKER, 0 MAJOR, 4 MINOR, 2 NIT)
- Stubs honest (D-001 labelled), additive-only, total, Copy-enum, non-vacuous levers; contract clean.
- [MINOR-1] Under genesis-zero biosphere, science+intel stub levers are VACUOUS (scalar pinned at band edge,
  no k_* recourse) and straddle is one-sided → a NON-VACUOUS AC-P15-01 demo REQUIRES a testonly-seeded biosphere.
  Region still non-empty (on-edge feasible, NOT EmptyRegion). → HARNESS must seed biosphere.
- [MINOR-3] nothing concatenates stub_dofs/constraints into a full Ledger yet → SOLVER owns building the full
  vector (p1_seed ⧺ stubs). [MINOR-4] LiveStubParam DoF is is_live()==true but table_field()==None → SOLVER
  realization MUST branch on actuation (LiveTableField→perturb; LiveStubParam→write stub_params[index]).
- [MINOR-2] science/intel on-edge knife-edge at genesis-zero → harness assert margin only under seeded biosphere.
  [NIT-1/2] activity trace intentionally unused by stubs (doc); straddle two-sidedness needs biosphere>activity.
### EX-SCHED critic (DRIVER) — FINDINGS 6 (1 MAJOR, 2 MINOR, 3 NIT)
- Driver CODE correct/deterministic/total/honest; L30 verified TRUE (engines hardcode consts; table reaches the
  run ONLY via Schedule: plan_step reads n_sub[epoch] + step_floor, nothing else).
- [MAJOR-1] As wired, ZERO of the 8 substrate LiveDofs move run_reduced: 7 are read by nothing (engines hardcode);
  step_floor never binds (empty-flux genesis); and the ONE live lever is n_sub at the RUN epoch (index 1,
  BiosphericQuiescent) while the seed exposes NSub(4) — a DIFFERENT index. The responsiveness test passes only
  by perturbing NSub(1), not in p1_seed_dofs(). → solver sweeping the seed sees a BIT-FLAT outcome; AC-P15-01
  not demonstrable until the live n_sub index aligns with the swept DoF AND a biosphere is seeded.
- [MINOR-1] QuiescentSpan reader (1.0 iff some activity sample <=0) is fragile on a MONOTONE-non-decreasing,
  post-step-sampled activity axis (genesis 0 never sampled) → reachability may be structurally unsatisfiable on
  tip-at-tick-0 seeds. → adjust to "quiescent = below a small band" and/or sample genesis.
- [MINOR-2] run_reduced has NO injection point (always builds from from_header) → harness can't seed a biosphere
  "for free"; add a pre-seeded-WorldState entry point (harness seeds via testonly dev-dep, library stays clean).
- [NIT-1] step_floor docs overstate liveness; [NIT-2] 48-tick "enough" contingent on non-degenerate biosphere;
  [NIT-3] a finite-arms test touches ages-conserve (harmless).
### Resolution: D-028 (actuation strategy) + a fresh driver-fix wave; stub-side MINORs fold into SOLVER/HARNESS briefs.

### Round 2 (fresh critic, empty context — verifying the D-028 driver fix)
- **VERDICT: effectively CLEAN — 1 MINOR (doc-only), no BLOCKER/MAJOR.** MAJOR-1 GENUINELY resolved &
  non-tautological: driver re-classifies each tick via the real `ages_schedule::classify` (CLI path,
  deterministic); a seeded biosphere reliably visits CatastropheActive(4) so the seed's `NSub(4)` DoF is
  live; the proving test perturbs the ACTUAL p1_seed n_sub DoF via TableField::perturbed and compares two
  distinct outcomes (39/40 seeds respond — robust, not seed-fragile). Injection point + AC-P0-06 firewall
  (testonly==0) confirmed; live-slot boom-bust honest (conserved PopulationArmSum unchanged); QuiescentSpan
  min-band semantics correct/total; NIT docs corrected. No regression (71-DoF seed + 18 constraints untouched).
- [MINOR — FIXED inline] driver.rs:574 + L31 claimed "genesis-zero is inert / no n_sub lever moves it" —
  empirically FALSE (abiotic trajectory responds on 35/40 genesis-zero seeds; only population_trace is flat).
  Softened the doc + corrected L31. Re-verified: fmt/clippy clean, 62 crate tests pass.
- **Wave C (P15-STUBS ∥ P15-DRIVER): CLEAN ROUND — accepted.** (Round 1: EX-CAL 0BLK/0MAJ/4MIN/2NIT on stubs
  [forward-to-brief], EX-SCHED 1 MAJOR + 2 MIN + 3 NIT on driver; D-028 actuation strategy; fix wave; round-2 CLEAN.)

## M3 / Wave D — P15-SOLVER + D-029 arm-balance reframe (1 round, fresh critic — speed policy)
Objective gates (orchestrator-verified): build · clippy --all-targets -D warnings · fmt · 88 crate tests + workspace
0-fail · coverage solver 96.53% / ledger 98.99% / driver 99.60% line, `decide` 100% · firewall testonly==0.
- P15-SOLVER honestly surfaced a design fault: the seeded FULL ledger returned EmptyRegion because the 9 arm-balance
  constraints graded Σ|arms| (absolute magnitude) vs a near-zero band — a living world can't satisfy "near-zero
  conserved quantity". The probe working as SPEC §P1.5/AC-P15-02 intend.
- **D-029 reframe:** arm-balance constraints now grade conservation CLOSURE (signed per-invariant residual
  final−initial ≈ 0, NF-2), band 0±CONSERVATION_CLOSURE_TOL(1e-3); Σ|arms| magnitude axis retained-but-deferred to
  P5. Fixer wired driver ReducedOutcome.conservation_residual + ledger ScalarInput.conservation_residual + reworked
  the solver full-ledger test EmptyRegion→Feasible.
- **Fresh adversarial critic — VERDICT: CLEAN.** Central honesty question answered: the reframe is HONEST not gaming —
  residual is genuinely SIGNED (Stock::value, paired debit/credit cancel; signed≠abs non-trivial given signed-Redox);
  real property (injected non-closing residual FAILS the band; a DriverError run produces no outcome → infeasible;
  tol 1e-3 ≈1e-6 relative, bites); AC-P15-01 met on the GENUINELY FULL 23-constraint vector (76 DoF) with an
  INDEPENDENT evaluator re-running the engine; fault-finding retained (synthetic AC-P15-02 empty/converge assert
  strictly; genesis-zero still surfaces faults). Solver correct: structural Verdict, scalar-based liveness probe
  (5 stub + ≤1 table lever active, 7 inert dropped), engine-run cache, actuation branch, NF-7, NF-1 determinism.
- **Wave D P15-SOLVER: CLEAN ROUND — accepted.** AC-P15-01 + AC-P15-02 genuinely demonstrated at the unit level;
  the harness re-proves them end-to-end next.

## M3 / Wave E — P15-HARNESS (1 round, fresh critic — milestone gate)
Objective gates (orchestrator-verified): build · clippy --all-targets -D warnings · fmt · 16 harness tests ·
FULL workspace 621/0 · firewall testonly==0 · tree clean (scaffold.rs replaced by 4 AC files + common/mod.rs).
- **Fresh critic — VERDICT: CLEAN.** Every AC genuinely + NON-VACUOUSLY asserted end-to-end via the public API:
  AC-P15-01 (seeded biosphere → Feasible on the full 23-constraint vector, INDEPENDENT re-evaluator re-running the
  engine, margin>0 on the 5 stub + 9 closure axes, + a non-vacuity GUARD proving the evaluator can REJECT an
  infeasible assignment); AC-P15-02 (EmptyRegion band genuinely outside attainable + relax→Feasible; DidNotConverge
  jointly-hard-individually-attainable, asserted DISTINCT from EmptyRegion, wider budget→Feasible); AC-P1-06 (76 DoF
  = 71 seed+5 stub, every constraint has scalar+band, dump renders); determinism (solve twice field-equal; run_reduced
  byte-identical via to_bits). Seeding via testonly DEV-dep (firewall clean); L34 common/mod.rs workaround sound.
- **Wave E P15-HARNESS: CLEAN ROUND — accepted. M3 tasks 6/6.**

## M4 / Wave 0 — P2-SCHEMA (2 fresh critics — cross-cutting schema foundation)
Objective gates (orchestrator-verified): build · clippy --all-targets -D warnings · fmt · FULL workspace 635/0 ·
deny ok. Atomic byte-layout bump: constants 222→238B (+4 u32 caps), schema_version 1→2, fingerprint moved
(split gate honored — draw/feed axes unchanged); feasibility CapField unbroken; engine-6 SoA fields genesis-defaulted,
WorldState-internal (not emitted) so P0/P1 byte-identity preserved.
- **EX-RUST/EX-NUM byte-layout critic — CLEAN (0 findings).** Byte arithmetic EXACTLY 238 verified; decoder mirrors
  encoder (same order/width) + asserts full consumption; split gate honored; no consumer breakage; science scaffold
  correct (leaf, no engine dep, 6 doc-only stubs pre-declared); determinism intact.
- **EX-EPI/EX-COG domain critic — CLEAN (0 BLOCK/MAJOR; 3 MINOR + 1 NIT, all forward-notes for LATER waves).**
  Anti-omniscience firewall AIRTIGHT (every Node/Edge/DerivedChannel field is an integer-id newtype or closed enum
  or QualBand/QualSign — NO f64/Stock/score/fitted-value slot exists; the §F/AC-P0-06 pattern correctly transposed).
  Payloads complete (content-key tuple, relation-type, qual band/sign, ConfirmationState, the 2 collapse tags for
  P3 inheritance); Edge kinds (DependsOn/Refines/Contradicts) + DerivedChannel lifecycle adequate for KGRAPH;
  bounded growth (NF-3) confirmed (u16 ids, FixedCap slots, u16 bitset); engine-6 registry makes all 3 mind types +
  absent-manipulator + modality-SET reachable; honest scope (no science logic smuggled).
  FORWARD-NOTES (carried into later briefs, NOT P2-SCHEMA changes): [MINOR-1→P2-SEARCH/KGRAPH] derive `Ord` on
  `ContentKey` + doc-link field-order to the AC-P2-11 lexicographic contract; [MINOR-2→P2-KGRAPH] the
  ConfirmationState↔ChannelState coupling is prose-only — TEST it, don't trust ChannelState standalone;
  [NIT-1→P2-ENGINE6] clamp `manipulator_capability` to [0,1] on write (type is unenforced f64).
- **Wave 0 P2-SCHEMA: CLEAN ROUND — accepted.** (Code already committed 1d7f626 for durability.)

## M4 / Wave 1 — P2-GRAMMAR (round 1, fresh critic)
Objective gates green: build/clippy --all-targets -D warnings/fmt/23 crate tests; coverage grammar 98.86%/ordering 100%.
- **EX-EPI critic — FINDINGS 3 (1 MAJOR, 1 MINOR, 1 NIT).** Total order CLEAN (genuine deterministic total order;
  symmetric-sort/ordered-preserve correct; relation_type_id pins frozen discriminant via match with a load-bearing
  reorder-catching test; no float/alloc/map order). Honest scope + bounds CLEAN.
  - [MAJOR-1] Co-periodic/phase-lock dependency (AC-P2-01) mis-modeled: `form_depth(Periodic)≡1`, the depth-0 base
    periodicity node is unreachable through the public API, and `composed_form_dependency(Periodic)=Requires(Periodic)`
    is a discriminant-keyed SELF-edge → the bootstrapping periodicity node either self-depends (circular) or
    self-satisfies (defeating "not before dependencies exist"). The 6-variant frozen enum can't distinguish base vs
    co-periodic on the discriminant alone. → FIX per D-032.
  - [MINOR-2] AC-P2-12 lattice-symmetry assertion is tautological over the authored grammar (rotation_depth≡form_depth
    by construction; only the injected counterexample exercises a non-equal branch) → gains teeth once depth depends
    on operand structure (fix with MAJOR-1).
  - [NIT-3] arity tie-break inserted between operands and relation-type-id (beyond the AC-P2-11 tuple; deterministic,
    fine per D-031 property-parity) — informational.

## M4 / Wave 1 — P2-ENGINE6 (round 1, fresh critic)
Objective gates green: build/clippy --all-targets -D warnings/fmt/143 crate tests + workspace 0-fail; coverage
senses_minds.rs 100% line.
- **EX-COG critic — VERDICT: CLEAN.** Register-id=7 correct (D-033/D-020; DrawAddr engine_id==const ID, no collision).
  All 3 mind types + None genuinely reachable via load-bearing per-variant tests; dynamo is ONE OR-ed branch (dead-dynamo
  world still reaches the collective channel via dense-medium + chemo-syncytial legs). HONEST NOTE (not a finding):
  strict-Hive-distinct-from-Diffuse on a dead-dynamo world is unreachable — but the SPEC AC only requires each mind type
  reachable on SOME plausible input (satisfied); the brief's "strict Hive via chemo alone on dead-dynamo" was a tightening
  beyond the SPEC. Manipulator absent-capable + clamp load-bearing (raw 1.1→1.0); sense-modalities a SET with sensible
  per-signal gating; proxy inputs defensible per D-006/D-028 (proxy-distortion-once-wired deferred to INTEGRATION);
  conservation-safe (no Stock/transfer touched, arm magnitudes unchanged); deterministic + per-cell-independent + total;
  honest scope (provisional consts, not wired into any composite EngineSet — that's the adapter's job).
- **Wave 1 P2-ENGINE6: CLEAN ROUND — accepted.** (P2-GRAMMAR still in fix→re-review for MAJOR-1/D-032.)

### P2-GRAMMAR round 2 (fresh critic — verifying the D-032 MAJOR-1 fix)
- **VERDICT: CLEAN.** MAJOR-1 genuinely resolved: `form_depth(relation, &[OperandKind])` = 0/None for all-Raw (base
  periodicity node reachable — the exact bug), 1+max(producer_depth) for any Derived; same Periodic discriminant →
  depth 0 (raw) vs 1 (derived) with NO new enum variant; discriminant-keyed self-edge FULLY retired (no dead cruft);
  faithful to AC-P2-01 (a Derived operand IS the structural assertion a producer exists). MINOR-2 resolved:
  lattice-symmetry recomputes form_depth over permuted operand kinds (real teeth) with a genuine non-vacuity
  counterexample. No ordering regression (total order intact, discriminant-pin test holds); honest scope/NF-1/NF-3.
  Runtime "distinct prior node/channel exists" correctly routed to P2-SEARCH/P2-KGRAPH (D-032).
- **Wave 1 P2-GRAMMAR: CLEAN ROUND — accepted. Wave 1 (P2-GRAMMAR ∥ P2-ENGINE6) COMPLETE.**

## M4 / Wave 2 — P2-GATE ∥ P2-KGRAPH (2 fresh critics)
Integrated gates (orchestrator-verified): build/clippy --all-targets -D warnings/fmt · ages-science 70 crate tests
(incl. 5 trybuild compile-fail) · workspace 733/0 · deny ok (trybuild dev-dep).
- **EX-EPI/EX-NUM critic on P2-GATE — VERDICT: CLEAN.** Anti-omniscience firewall AIRTIGHT (GatedSummary all-private
  fields + only qualitative readouts + observe() sole writer; the 5 ui/*.stderr fixtures fail for the RIGHT errors
  incl. a Node model object cannot name a true-value slot; admission scores only post-gate integer counters). Gate
  genuinely lossy + total + NaN-safe; JointSummary fixed-size (fixed arrays, flat per-step cost AC-P2-03) + the
  AC-P2-02 conserved-vs-independent test load-bearing (same marginals, different joint); channel admission capped +
  content-key tie-break + integer score; determinism + honest provisional scope.
  [MINOR-1 cosmetic] the size_of/size_of_val invariant assertion is tautological (the .len()-after-10k + field-types
  enforce fixed-size genuinely) → optional static-assert cleanup. [NIT-1] a p||!p no-op test line. Structural
  properties hold regardless — noted, not blocking.
- **EX-EPI/EX-RUST critic on P2-KGRAPH — VERDICT: CLEAN.** Dependency-protected eviction (AC-P2-09) correct
  (is_evictable = live ∧ no-live-descendant ∧ no-in-use-channel; evict_one picks lowest (score,key,slot) — true total
  order; depth-5-chain-under-H test load-bearing, foundations never evicted, all-protected→None not panic).
  ConfirmationState↔ChannelState coupling maintained + tested BOTH directions (no orphan Active channel). Canonical-order
  retraction complete (no orphaned derived var; transitive dependent with own channel correctly retained). D-032
  backbone (publish_channel confirmed-only + DependsOn edges + dependency_depth consistent with grammar form_depth)
  adequate for SEARCH — no re-edit collision foreseen. Caps + totality (degenerate DependsOn cycle returns exactly
  cap, no hang) + determinism (byte-identical, integer score). [NIT] retraction sort defensive (edge-clears commute).
- **Wave 2 (P2-GATE ∥ P2-KGRAPH): CLEAN ROUND — accepted.**

## M4 / Wave 3 — P2-SEARCH (2 fresh critics + minor-fix; the borderline-fatal task)
Integrated gates (orchestrator-verified): build/clippy --all-targets -D warnings/fmt · ages-science 92 tests
(90 lib + 2 anti-omniscience + 5 trybuild) · workspace 755/0 · coverage search.rs 98.06% line.
- **EX-EPI correctness/honesty critic — CLEAN.** Anti-omniscience preserved (scoring reads ONLY integer banded
  counters + gate bools — no true-value reachable); D-032 dependency gate GENUINE (co-periodic generable only when
  has_in_use_channel true) and the CandidateKey-doesn't-encode-depth DEDUP TRAP genuinely fixed (dedup on (key,depth),
  load-bearing); anti-stall keys on STRUCTURE (flat channel commits nothing); wrong-under-sparse honestly fallible
  (commits unverifiable form without asserting correctness); pipeline correct; anomaly cursor content-keyed; oracle
  hooks sufficient. 1 informational doc-comment imprecision.
- **EX-NUM/EX-TEST determinism critic — FINDINGS 3 (0 BLK/0 MAJ; 2 MINOR + 1 NIT).** Determinism AIRTIGHT (no
  HashMap/float-order/clock; coordinate-addressed; byte-identity + content-key tie-break tests load-bearing); cost
  GENUINELY FLAT (500-step size-invariant); caps hold. Findings: [MINOR-1] graph-depth cap measured-not-enforced
  (latent — safe at H=8<cap=16); [MINOR-2] churn test weak; [NIT] vacuous reflexivity assertion.
- **Resolution (fixer, no MAJOR → no fresh re-review per D-009; orchestrator-verified):** depth cap now ENFORCED
  (commit_best refuses growing a DependsOn chain past graph_depth_cap; genuine non-tautological test computes chain
  length directly + a control case proving up-to-cap still assembles; AC-P2-09 deep-chain tests still pass);
  strengthened churn test (forced evict/readmit slot churn → identical cursor); dropped the vacuous assertion; doc fixed.
  Re-verified: build/clippy/fmt green, ages-science 92 / workspace 755 / 0 fail.
- **Wave 3 P2-SEARCH: CLEAN ROUND — accepted.** The borderline-fatal generate-and-select search is built + validated
  in isolation; the oracle harness (Wave 4) re-proves the AC-P2 family end-to-end next.

## M4 / Wave 4 — P2-ORACLE-HARNESS + the D-035 P2-SEARCH depth fix (fresh critic found a MAJOR; fixer + round-2 critic)
Harness gates: build/clippy --all-targets -D warnings/fmt · 15 oracle tests · workspace 770 · standalone (no engine dep).
- **Harness critic — SEVERITY VERDICT: MAJOR P2-SEARCH defect (confirmed).** The greedy step/commit_best NEVER commits a
  depth>0 form: (a) re-commits already-confirmed hypotheses (no dedupe/progress) → pinned at depth-0; (b) the co-periodic
  is a strictly-worse −1 copy of the base. So AC-P2-01 "compose a wave" + AC-P2-09 "chain assembles" were demonstrated
  only via hand-built GRAPH OPS, not the real search. Harness otherwise CLEAN (genuine non-vacuity, honest planted laws,
  determinism, isolation); findings H1 (END-TO-END framing overstated for AC-P2-01/09 — disclosure), H2 (AC-P2-02 tests
  the JointSummary substrate — a faithful reading of the literal AC text "the joint summary recovers…", with genuine
  marginal-identical-control non-vacuity; disclosed), H3/H4 (MINOR, acceptable per the AC-P2-11/12 contracts).
  → D-035: re-open P2-SEARCH, fix the search, re-drive the harness end-to-end.
- **D-035 fixer (search.rs + additive channel.rs + oracle.rs re-drive):** (a) `is_already_confirmed` excludes confirmed
  content keys from the frontier → search ADVANCES; (b) `score_coperiodic` = `JointSummary::phase_lock_support()` (NEW
  additive method: post-gate contingency-grid diagonal concentration — in-phase/anti-phase lock, anti-omniscient) so a
  genuine wave clears base−occam on real joint merit; structural fix (base over RAW only, co-periodic over DERIVED only;
  (1,1)/(2,2) conflation fixed). New step-driven end-to-end chain-assembly test + non-vacuity (no spurious wave without
  a joint lock). AC-P2-01/09 re-driven via step; AC-P2-10 strengthened.
- **Round-2 fresh critic — VERDICT: CLEAN.** Progress fix deterministic; joint scoring genuine + anti-omniscient
  (post-gate grid only) + non-vacuous (phase-lock commits, flat doesn't, distinct from base); structural split correct;
  chain assembly REAL via step (graph-ops vacuity trap retired); no regression (depth-cap/anti-stall/wrong-under-sparse/
  tie-break/flat-cost all pass); honest provisional scope. Gates: ages-science 92+2+5, workspace 772/0, coverage
  search 97.88/channel 98.45.
- **Wave 4 (P2-ORACLE-HARNESS + the D-035 P2-SEARCH re-fix): CLEAN ROUND — both accepted.** The borderline-fatal
  depth defect, caught by the isolation-first oracle BEFORE live wiring, is fixed: the science engine composes a
  meaningful layered hypothesis end-to-end.

## M4 / Wave 5 — P2-ENGINE7-ADAPTER (fresh critic; agent timed out but work complete)
Gates (orchestrator-verified — the impl agent TIMED OUT, so verified from scratch): build/clippy --all-targets
-D warnings/fmt · ages-engines 156 tests · workspace 785/0 · coverage science.rs 99.29% line · full_life_set UNTOUCHED
(separate science_engine_set; P1 golden bytes intact).
- **EX-EPI/EX-CONS critic — VERDICT: CLEAN.** COMPLETE (no half-done code despite the timeout; 13 real tests).
  register-id 8 correct (D-033; draw engine_id==8==ages_science SCIENCE_ENGINE_ID; no collision with senses_minds=7).
  ANTI-OMNISCIENCE: no true-value leak — observations built from OBSERVABLE physical SoA (insolation/temp/radiation/
  dynamo + heat_flux·medium proxy for redox), routed through gate::observe (sole writer); never reads conserved arms;
  sense_modalities correctly gate which phenomena are observable. Conservation untouched (no arms.transfer; byte-identical
  arm-magnitude test, step_with closure stays green). Determinism + per-cell independence + totality (n_civ==0/non-finite
  no-op). Caps respected live (8-step confirmable-node + 200-step cap tests load-bearing). full_life_set untouched.
  Plumbing honest (provisional field→sense mappings documented; no search logic re-implemented). One non-blocking note:
  raw_channel pre-folds a synthetic structured spread (documented provisional, anti-omniscient — routes through observe).
- **Wave 5 P2-ENGINE7-ADAPTER: CLEAN ROUND — accepted. M4 8/9.**

## M4 / Wave 6 — P2-INTEGRATION (final milestone smoke)
Gates (orchestrator-verified): build/clippy --all-targets -D warnings/fmt · the p2_engine_set + p2_closure tests ·
FULL workspace 792/0 · firewall testonly==0. (NOTE: the first INTEGRATION critic agent STALLED — 118-byte output,
8h stale, no live process, no verdict; re-dispatched a fresh critic. Codebase unaffected, tree clean throughout.)
- **EX-TEST/EX-CONS critic (re-dispatched) — VERDICT: CLEAN.** 8-engine set genuine (full_life_set + register id7 + id8;
  ids 1..=8 distinct, clean assembly proves no collision; perceiving world n_civ>=1 + seeded biosphere + full
  sense_modalities). Live byte-identity NON-VACUOUS (asserts >=1 live node + non-empty modalities BEFORE the 3-facet
  to_bits/PartialEq comparison). Confirmable node ONLY via engine 7 (P1-six contrast grows 0 — engines 1..6 never touch
  next.knowledge). Caps live (10+80-step, size-invariant, depth measured with cap+4 headroom — not tautological).
  Conservation closure NON-VACUOUS (pop0>0 so assert_closure runs on real Population) + the bit-exact leak check
  (full-8 conserved-arm bits == P1-six bits to_bits every transition, non-trivial guard). Thread invariance correct.
  The 2 disclosed weak points HONEST (ε_tol Population witness is a coarse fold sanity check; bit-exact closure covered
  by kernel assert_closure + the leak test; small grid is a faithful smoke deferring heavy validation to the isolation
  oracle, D-031). No regression, public-API-only, firewall-clean.
- **Wave 6 P2-INTEGRATION: CLEAN ROUND — accepted. M4 = 9/9, all P2 tasks done.**

---
## M5 Wave 0 — P3-SCHEMA (shared P3 substrate foundation) — 2026-06-05

**Objective gates (orchestrator + both critics re-ran):** build `--all-targets` ✓ · clippy `--all-targets -D warnings` ✓ · fmt `--check` ✓ · `cargo test --workspace` **815 passed / 0 failed** ✓. constants byte-len assert pins 262 (was 238); schema v2→3; draw/feed schema untouched (NF-6).

**Round 1 — two fresh parallel critics (neither implemented):**
- **Critic A (code-review / contract / constants byte-layout):** VERDICT CLEAN. Verified the atomic 5-part constants edit (238→262, +6×u32 appended after `graph_depth_cap`, round-trip exact, schema v3, fingerprint-perturbation test per cap), keying per D-039/OQ-P3-C (belief/tech/inheritance per-(cell,civ)=`n_cells*n_civ`; civ_state per-civ; `social_mortality` per-cell carrier), register ids 9/10/11/12 (D-033), genesis-default byte-identity preserved (new SoA WorldState-internal, not in record/keyframe), NF-3 array-bound growth, stubs doc-only. Out-of-scope `solver.rs` clippy-allow JUDGED justified (value moved into `self.base`; `&` would force a clone).
- **Critic B (EX-CONS conservation/determinism):** VERDICT FINDINGS (0/0/0/1 NIT). Re-ran gates (815/0). Confirmed `conserved_arm_magnitudes()` byte-identical to pre-P3 (9 P0/P1 invariants, references no new field) → **zero new conserved arm**; `social_mortality` is a plain `Vec<f64>` named-term carrier (no Stock/transfer); the only `&mut`-to-population route is the pre-existing testonly `seed_lineage_population` → a private civ death ledger is **structurally unavailable** (AC-P3-01 holds structurally). No HashMap-key/NaN/ordering determinism hazard; NF-3 bounded; constants reproduce-axis-only.

**Findings ledger:**
- F-M5W0-1 (NIT, both critics) — `state.rs:465` `TechCapabilitySet` doc prose wrote the bitset as `[u8; BASIS/8 …]` while the field is `[u64; BASIS.div_ceil(64)]`. **RESOLVED** inline (orchestrator) → doc prose aligned to `[u64; …]`; re-gated (build/clippy/fmt green). Comment-only, no semantic change.

**CLEAN ROUND** (lone NIT inline-resolved per SPEED POLICY; no fresh re-review round warranted). Wave accepted. COMPOUND: L45 appended by implementer (arm-ownership map, arena keying, social_mortality carrier, constants offsets, 256-byte by-value gotcha). **P3-SCHEMA = done.**

---
## M5 Wave 1a — P3-CIV-LIFE-MORTALITY (AC-P3-01 social-mortality named-term contract) — 2026-06-05

**Objective gates (orchestrator + both critics re-ran):** build/clippy/fmt `--all-targets` green · `cargo test -p ages-engines` 168/0 · `-p ages-world` 51/0 + doctests. Civ NOT in `full_life_set` (golden P0/P1/P2 unperturbed; reachable only via own `civilizations_engine_set()`).

**Round 1 — two fresh expert critics (neither implemented):**
- **EX-CONS (conservation crux):** VERDICT CLEAN. Exhaustively verified the no-private-ledger STRUCTURAL guarantee: the only Population mutator is `integrate_social_mortality_term`'s single paired `transfer_population(LIVE→DEATH)` over the PRIVATE `lineage_population` array; `social_mortality` carrier is a plain `Vec<f64>` (no Stock); §C trybuild route-closure fixtures pass → off-book social death is compile-impossible. Closes to ε_tol (naive re-sum, not to_bits). Admissibility: uncapped `-rate` flux → `WouldGoNegative` → step-shrink, non-vacuous (benign control does not shrink). `worst_social_mortality` deterministic (cross-multiplied, strict-`>` tie-break, mirrors life.rs). Seam moves Population EXACTLY once (advance does not transfer).
- **EX-POL (contract/scope/tests):** VERDICT FINDINGS (0/0/0/3 NIT). Scope discipline CLEAN (only mortality contract + skeleton; influence/trade/collapse/succession left as marked seams for P3-CIV; id=10/Fast correct; not in full_life_set). Contract+seam CLEAN, `pub use` minimal. Tests prove carrier↔flux consistency (non-tautological sub-stock case), ε_tol closure, non-vacuous admissibility, structural no-ledger.

**Findings ledger:**
- F-M5W1a-1 (NIT, EX-POL) — `civilizations.rs` `CivPhase::Succeeded => 0.5` stress lacked inline rationale. **RESOLVED** inline → added a rationale comment (residual post-collapse instability; provisional, P3-CIV owns the phase machine). Re-gated green.
- F-M5W1a-2 (NIT, EX-POL) — multi-cell carrier-consistency test where binding cell ≠ cell 0 not exercised. **DISMISSED-DEFERRED** → low value (per-cell derivation is shared code); P3-CIV's richer multi-cell worlds will cover it.
- F-M5W1a-3 (NIT, EX-POL) — L46 LEARNINGS verbose. **DISMISSED-DEFERRED** → folded into the next LEARNINGS dedup pass; content correct.

**CLEAN ROUND** (3 NIT: 1 inline-fixed, 2 dismissed-with-rationale; no fresh re-review round per SPEED POLICY). COMPOUND: L46 appended (Civ→Life social-mortality contract shape, structural no-ledger, LIFE-AMEND seam). **P3-CIV-LIFE-MORTALITY = done.**

---
## M5 Wave 1b — P3-LIFE-AMEND (Life folds social-mortality into its one mortality field, AC-P3-01) — 2026-06-05

**Objective gates (both critics re-ran):** build/clippy/fmt `--all-targets` green · `cargo test -p ages-engines` 171/0 · `-p ages-world` 56/0.

**Round 1 — two fresh expert critics (neither implemented):**
- **EX-CONS:** VERDICT FINDINGS (0/0/2 MINOR/1 NIT). Central risks all SOUND: no double-count (Life calls `integrate_social_mortality_term` once/cell; Civ `advance` doesn't transfer; Life `propose_fluxes` untouched — endogenous-only); prev/next timing SOUND (Life id6 reads immutable `prev.social_mortality` before Civ id10 writes `next` — one Fast-firing lag, deterministic, no read-before-write; re-clamp on post-endogenous `next` standing prevents over-debit, stays paired); closure to ε_tol; inertness byte-level; observable consistency (same `deaths` binding folded into `next.mortality` AND DEATH sink — cannot diverge).
- **EX-BIO:** VERDICT FINDINGS (0/**1 MAJOR**/2 MINOR/2 NIT). Production code minimal+additive (endogenous path untouched; fold order correct — re-clamp sees post-endogenous standing; indistinguishable mechanism; re-clamp biologically sound). All findings are TEST-coverage gaps.

**Aggregated findings ledger:**
- F-M5W1b-1 (**MAJOR**, EX-BIO) — `term > standing` clamp path UNTESTED (standing always ≫ term → `.min(standing)` re-clamp inert → mutation-survivable). → fresh fixer adds tiny-standing/large-term test (realized==post-endogenous remaining standing, LIVE≥0, closes to ε_tol). **MANDATES fresh re-review round.**
- F-M5W1b-2 (MINOR, EX-CONS+EX-BIO) — hand-rolled closure tolerance (`EPSILON*mag*256`) instead of kernel `epsilon_tolerance`. → switch all new ac_p3_01 closure asserts to the canonical helper.
- F-M5W1b-3 (MINOR, EX-BIO) — inert-test `bits()` omits `biosphere`(pathogen/backlog)+`gpp`. → extend bit-vector to witness boom-bust untouched.
- F-M5W1b-4 (MINOR, EX-BIO) — no multi-cell heterogeneous clamp fixture. → add ample/near-exhausted mixed world (per-cell clamp independence, no cross-cell leak).
- F-M5W1b-5 (MINOR, EX-CONS) — `no_double_count` comment overclaims (life_only doesn't exercise Civ's no-move leg). → add integrated Life+Civ assertion (real two-engine no-double-count) OR scope the comment.
- F-M5W1b-6 (NIT, both) — standalone multi-sub-step lag test. **DISMISSED-DEFERRED** to P3-INTEGRATION (both critics agree).

**Status:** round-1 MAJOR → fresh fixer dispatched (tests only; production logic unchanged), then a FRESH re-review round before acceptance. NOT yet done.

**Round 2 (fresh re-review critic, EX-CONS+EX-TEST, saw neither prior round):** VERDICT CLEAN. Diff confirmed test-only (life.rs ≥line 769 inside `#[cfg(test)]`; production `advance`/`propose_fluxes`/`integrate_cohort` byte-unchanged). Per-finding: F-M5W1b-1 PASS (clamp test non-tautological — a dropped `.min(standing)` drives LIVE→−4.5 / mortality→endo+5.0, each assertion fails independently; transfer permits negative so the guard is real); F-M5W1b-2 PASS (all ac_p3_01 closures via `assert_population_closes`→`epsilon_tolerance`); F-M5W1b-3 PASS (inert bits() now includes gpp+pathogen+maturation_backlog); F-M5W1b-4 PASS (heterogeneous per-cell clamp independence); F-M5W1b-5 PASS (integrated Life+Civ set proves sink_delta==term once AND ==life_only_delta, not self-comparison; exercises prev-read lag); F-M5W1b-6 PASS (lag deferral honest). No flakiness (fixed seeds, no HashMap/time). No new findings. Gates 174/0 engines, 56/0 world.

**CLEAN ROUND** (round-1 MAJOR fixed via tests-only + verified by a fresh re-review). COMPOUND: L47 (implementer) + L48 (fixer) — Life-side fold timing/no-double-count + the clamp/integrated/heterogeneous test patterns. **P3-LIFE-AMEND = done. Wave 1 COMPLETE → AC-P3-01 delivered end-to-end (Civ writes carrier → Life integrates through its one mortality field → Population closes; private death ledger structurally impossible).**

---
## M5 Wave 2 — P3-BELIEF (engine 9) ∥ P3-TECH (engine 11) — 2026-06-05

**Objective gates:** combined crate green — build/clippy/fmt `--all-targets`; `cargo test -p ages-engines` 212/0 (after BELIEF fixes), `-p ages-world` 56/0, `-p ages-science` 110/0. Neither engine in `full_life_set`; both carry a temporary module `#![allow(dead_code)]` export seam (removed at P3-INTEGRATION).

### P3-BELIEF — 1 fresh critic (EX-ANTH/EX-RUST/EX-TEST): FINDINGS (0/0/2 MINOR/1 NIT) → CLEAN after inline fix
All load-bearing invariants CLEAR: non-Lamarckian (writes only `next.belief`; disposition is a bounded `propose_fluxes` Population-inflow DRIVER `|rate|≤0.05`, never a heritable-trait/off-book write; calls no `transfer_*`); conservation-inert (`conserved_arm_magnitudes` byte-identical); deterministic (rational maps, frozen DrawAddr{9}, canonical order); bounded (worldview ≤1/component/step, saturates; closed-enum bands); total.
- F-M5W2-B1 (MINOR) — reserved `TAG_DOGMA`/`TAG_DISPOSITION` would become `-D dead_code` once the module allow is lifted. **FIXED** inline → per-const `#[allow(dead_code)]` (mirrors technology.rs).
- F-M5W2-B2 (MINOR) — frozen purpose_tag values unpinned by any test (determinism footgun). **FIXED** inline → added `purpose_tags_are_frozen_and_distinct` (pins 0/1/2 + distinctness, references reserved tags). engines 211→212.
- F-M5W2-B3 (NIT) — AC-P0-04 test perturbs derivation not literal draw-coordinate. **DISMISSED** → mirrors canonical senses_minds proxy; independence structurally guaranteed by the address layout.
**CLEAN ROUND** (2 MINOR inline-fixed, NIT dismissed; no MAJOR → no fresh round). COMPOUND: L48. **P3-BELIEF = done.**

### P3-TECH — 2 fresh critics (EX-CONS conservation; EX-TECH AC-P3-03): round 1 = 1 MAJOR / 4 MINOR / 4 NIT (dedup)
Core verdicts: **conservation CLOSED** (every back-action + experiment leg a paired `transfer_arm`, all 9 invariants close to ε_tol via host `assert_closure`; no unpaired/clamp/new-arm; both L49 arm-index traps correct; determinism clean). **AC-P3-03 CORRECT** (genuine 3-way coincidence; no-latch/no-catch-up — re-derived from EMPTY each step; subgraph read from live graph public fields, no parallel arena; NF-3 bitset; Beat on 0→1 only).
- F-M5W2-T1 (**MAJOR**, EX-CONS) — docstrings + L45 + the "sole-writer" test name OVERCLAIM exclusive leg ownership; Geology-surface/Climate write the same Carbon/Redox/Volatile legs as distinct paired fluxes. Conservation NOT violated → claim/test-strength defect. → fixer corrects technology.rs docstrings + renames test + propagates D-040 reframe to L45 + P3-SCHEMA WorldState ownership-map doc. **MANDATES fresh re-review round.**
- F-M5W2-T2 (MINOR, both) — experiment sink-leg outflow not in `propose_fluxes` (an over-large experiment could drive a sink negative unshrunk; tiny ≤0.5% magnitude, conservation still closes). → gate experiment on `sink_balance > amount` OR document positivity-exempt-by-bound.
- F-M5W2-T3 (MINOR, EX-TECH+EX-CONS) — `propose_fluxes` doc claims it reports "the SAME outflow advance applies"; it is a conservative OVER-estimate (prev-snapshot sum vs live sequential decay). → correct doc to "conservative upper bound" (safe — over-shrinks, never under).
- F-M5W2-T4 (MINOR, EX-TECH) — no AC-P3-04 antichain-SEED test (two different-foundation worlds → pairwise non-subset/incomparable rung sets). → add it (the property the P3-ANTICHAIN-ORACLE later grades).
- F-M5W2-T5 (NIT, EX-TECH) — unused `prev` param in `source_balance_via_arms`. → drop it.
- F-M5W2-T6 (NIT, EX-TECH) — subgraph negative-control not a pure single-variable drop. → tighten (derive from the positive world, clear only the arena).
- F-M5W2-T7 (NIT, EX-CONS) — intra-step realization order-dependence on shared global arms (deterministic, conservation-safe). → DOCUMENT as intended.
**Status:** round-1 MAJOR → fresh TECH fixer dispatched (technology.rs + doc-only L45/state.rs corrections per D-040), then a FRESH re-review round. P3-TECH NOT yet done.

**P3-TECH Round 2 (fresh re-review critic, EX-CONS+EX-TECH+EX-TEST, saw neither prior round):** VERDICT CLEAN. Scope respected (3 permitted files; state.rs diff doc-comment-only). Sibling fact-check CONFIRMS D-040 accuracy (geology_surface co-writes Carbon biomass↔atm-CO2 + Redox; climate co-writes Volatile→escape — same legs Tech uses, distinct paired fluxes). Per-finding: T1 PASS (docstrings+renamed test+L45+state.rs ownership-map doc all now single-writer-per-PROCESS, not over-corrected); T2 PASS (experiment gated `sink_balance>amount` sub-stock; still paired-closes when it fires; new near-zero-sink test real via `assert_arm_closes`); T3 PASS (doc=conservative upper bound, logic unchanged); T4 PASS (antichain-seed: A{0,2} vs B{1,3}, menu-only differentiator, real bitset `!a⊆b && !b⊆a`, non-vacuous); T5/T6/T7 PASS. Core invariants re-confirmed (paired closure to ε_tol, AC-P3-03 coincidence + no-catch-up, determinism DrawAddr{11}, NF-3 bitset). No new defect. Gates 214/0 engines, 56/0 world, science green.

**CLEAN ROUND** (round-1 MAJOR + 4 MINOR fixed + verified by fresh re-review). COMPOUND: L49 (positivity-exempt-by-bound gate, propose-vs-apply doc traps, antichain-seed recipe). **P3-TECH = done. Wave 2 COMPLETE (BELIEF + TECH).**

---
## M5 Wave 2b — P3-CIV (engine 10) ∥ P3-KNOWLEDGE (engine 12) — 2026-06-05

**Objective gates:** combined crate green — build/clippy/fmt `--all-targets`; `cargo test -p ages-engines` 242/0, `-p ages-world` 56/0, `-p ages-science` green.

### P3-KNOWLEDGE — 1 fresh critic (EX-EPI/EX-ANTH/EX-RUST/EX-TEST): FINDINGS (0/0/0/5 NIT) → CLEAN after inline fix
All AC-P3-05 load-bearing claims hold: partition CONTENT a pure fn of committed `prev` (next read ONLY for the phase-edge), boundary `into && !was` fires once; thresholds genuinely decoupled (mythologize=breadth×severity MIN-product needs BOTH; corrupt=infra map; both directions + decoupled in EFFECTS — corrupt-only seeds no myth); myth re-enters the EXACT `belief.worldview[0]` field Belief re-reads (engine order id12-after-id9, raise-only, bounded); conservation-inert; deterministic; register id 12 (D-033). NITs: doc contradiction (reworded inline), `mythologize_fires_without_corrupt` used infra=Low→tightened to Unknown asserting `corrupt==None` (inline), 3 defensive/deferred NITs dismissed (unreachable cap relies on Belief cap equality; end-to-end myth-carry test → P3-INTEGRATION). **CLEAN ROUND** (no MAJOR → no fresh round). COMPOUND: L50. **P3-KNOWLEDGE = done.**

### P3-CIV — 2 fresh critics (EX-CONS conservation; EX-POL AC-P3-02): round 1 = 2 MAJOR / 3 MINOR / 3 NIT
- **EX-CONS: VERDICT CLEAN** (1 NIT comment imprecision). Conservation fully sound: trade = paired `transfer_arm(Phosphorus)` sub-stock from LIVE arm (never over-debits across sequential canonical-order trades); displacement = paired LIVE→LIVE `transfer_population` sub-stock; NO new conserved arm; AC-P3-01 preserved (war moves NOTHING — conflict mortality routes via the social-mortality carrier; displacement is redistribution not death; `integrate_social_mortality_term` not called from Civ advance). Determinism clean (canonical civ-index order, frozen DrawAddr{10}).
- **EX-POL: FINDINGS (0/2 MAJOR/3 MINOR/2 NIT).** Conservation/figures CLEAN, but AC-P3-02 equivariance gaps where the permutation test steers around the failure:
  - F-M5W2b-C1 (**MAJOR**) — succession draw addressed by `(home_cell, civ_index)` writes `civ_state.phase` (asserted output) → a civ-index permutation can flip Succeeded↔Collapsing; permutation test uses only Rising civs (dodges it).
  - F-M5W2b-C2 (**MAJOR**) — `home_cell=civ%n_cells`; when n_civ>n_cells co-located exporters' sequential live trade is order-dependent, not permutation-recoverable; test uses only n_civ==n_cells.
  - F-M5W2b-C3 (MINOR) — `non_vacuous_naive_order_would_differ` proves pairing order-sensitivity, not a canonical-vs-naive divergence.
  - F-M5W2b-C4 (MINOR) — `collapse..then_succession` scans 16 seeds for a success (loose); negative succession arm untested.
  - F-M5W2b-C5 (MINOR) — war branch emits the DEVELOPMENT beat label (mislabeled) + war path entirely untested.
  - F-M5W2b-C6 (NIT) — `TRADE_DECISION_BASE` reused as the succession threshold (un-rationalized const overload).
  - F-M5W2b-C7 (NIT) — activation→evolution one-step lag undocumented/untested.
  - F-M5W2b-C8 (NIT, EX-CONS) — displacement-test comment imprecise (civ-only set → no social deaths).
**Status:** the 2 AC-P3-02 MAJORs hinge on the contract's exact strength (literal SPEC permits index-dependence; the plan demanded strict permutation-equivariance) → a fresh DECISION AGENT is ruling (D-041 pending). Then a fresh fixer resolves per the ruling + the MINOR/NITs, followed by a fresh re-review round. P3-CIV NOT yet done.

**P3-CIV Round 2 (fresh re-review critic, EX-POL+EX-CONS+EX-TEST, saw neither prior round):** VERDICT CLEAN. Scope: 2 permitted files; ZERO `transfer_*` call added/removed/modified (conserved-move behavior unchanged, EX-CONS stays CLEAN). Per-finding: C1 PASS (succession now `succeeds_from_collapse(status,committed)` pure-content; CIV_SUCCESSION retired to reserved `#[allow(dead_code)]`, coordinate ==3 preserved; own `SUCCESSION_INSTITUTION_BAND` threshold; collapse test = single fixed seed +/- arms; new `ac_p3_02_succession_phase_travels_with_the_civ_index_permutation` passes non-vacuously because succession is content-equivariant); C2 PASS + **honest finding ADJUDICATED CORRECT** (independently verified: co-located per-cell Phosphorus distribution IS permutation-invariant — importer decision from fixed `prev`, sum of constant-fraction sequential drains is order-independent, each cell monotonic source/sink → STRONGER than D-041 assumed; stored `civ_state` bands computed from own content + prev only → σ-equivariant; the substitute test honestly pins the genuine index-keyed per-exporter split, not dodged); C3/C4/C5/C6/C7/C8 PASS (non-vacuous test strengthened + equivariance test scoped to n_civ≤n_cells; war emits CIV_WAR_BEAT_LABEL + war-branch test; negative succession arm; separate succession const; activation lag doc+test; displacement comment). L51 narrowed accurately. Conservation/AC-P3-01/determinism/figures re-confirmed. Gates 246/0 engines, 56/0 world.

**CLEAN ROUND** (round-1 2 MAJOR resolved per D-041 ruling + verified by fresh re-review; honest finding adjudicated → P3-CIV is MORE AC-P3-02-compliant than assumed). COMPOUND: L51 narrowed (D-041 R2 exclusion-clause reading + co-located carve-out). **P3-CIV = done. ALL P3 ENGINES COMPLETE.**

---
## M5 Wave 3 — verification harness arms (CONSERVE ∥ DETERMINISM ∥ ANTICHAIN) — 2026-06-05

**Objective gates:** each harness crate build/clippy/fmt `--all-targets` green; conservation 5 p3 tests, determinism 5, oracle 8+5 grader; testonly leak guard clean (`cargo tree -p ages-cli` testonly-empty) on all three. All drive the new `full_p3_set()`.

### P3-CONSERVE-HARNESS — 1 fresh critic (EX-CONS/EX-TEST): FINDINGS (0/0/1 MINOR/2 NIT)
AC-P3-01 genuinely demonstrated (non-vacuous: collapsing civ → non-zero social_mortality → closes via kernel ε_tol NOT to_bits → enters only Life's one mortality field/one DEATH sink); leak-catcher has real TEETH (baseline = 10-engine set minus Belief/Knowledge; verified neither contains any transfer_*; `assert_ne!(final,genesis)` + measured arm deltas).
- F-M5W3-CO1 (MINOR) — trade (b) + back-action (c) closure tests don't assert the arm MOVED non-zero → would pass green on a future inert-engine regression. → add movement witness (Σ|after-before|>0).
- F-M5W3-CO2 (NIT) — harness ε_tol basis (`n_cells`) tighter than kernel per-invariant basis (`arm.len()`) → errs STRICT, safe. DISMISSED.
- F-M5W3-CO3 (NIT) — redundant hardcoded `1e-6` belt-and-suspenders bound atop the real per-step kernel check. DISMISSED.

### P3-DETERMINISM-HARNESS — 1 fresh critic (EX-POL/EX-NUM/EX-TEST): FINDINGS (0/**1 MAJOR**/1 MINOR/1 NIT)
Scoping ADJUDICATED honest + sufficient for determinism + index/cell-equivariance (verified: engines 1..8 draw RNG keyed by raw cell_index → full-set multi-step cell-permutation-equivariance is impossible AND permitted by D-041 R2; Tech co-writes Phosphorus → conserved-trade equivariance correctly proven on the ISOLATED civ set; succession now content-deterministic so civ_state σ-equivariance is real). Checks (a) determinism, (b) 1-step civ_state σ-equivariance, (c) isolated cell-reorder, (d) order-sensitive non-vacuity — all genuine/non-vacuous.
- F-M5W3-DE1 (**MAJOR**) — the headline D-041 R2 property (NO registration/iteration-order dependence) is asserted NOWHERE end-to-end; only inferable from the host `sort_by_key` (unit-tested on a 2-engine toy). → add a registration-order-independence test (register all 12 in scrambled order → byte-identical committed world). **MANDATES fresh re-review round.**
- F-M5W3-DE2 (MINOR) — check (b) hand-inlines the σ-world seeding (drift risk if `multi_civ_world` changes). → derive σ-world from the single canonical builder via a permute helper.
- F-M5W3-DE3 (NIT) — `conserved_bits` surface not self-documenting (a `conserved_arm_magnitudes()` reorder would silently change what (a) compares). → assert arm count/identity once.

### P3-ANTICHAIN-ORACLE — 1 fresh critic (EX-TECH/EX-CAL/EX-TEST): FINDINGS (0/1 MAJOR[self-probe artifact]/0/1 NIT) → deliverable CLEAN
Grader has TEETH (planted dominated/subset/single-cluster all rejected; bitset ops exact); k_floor SYMBOLIC (`ConstantsTable::provisional().caps.k_floor`, always an argument, OQ-3 honored); real ensemble drives `full_p3_set()` over 4 foundation menus → 4 pairwise-incomparable clusters ≥ symbolic floor 2; AC-P3-03 different-road non-vacuous (counterpart proves it's the MISSING FOUNDATION not a ceiling). **Union-over-trajectory semantics ADJUDICATED CORRECT + non-gaming** (empirically: {Carbon,Volatile} union {0,2} vs depleted end-state {0}; the end-state reading would manufacture false dominance from depletion artifacts — "terminal-capability" = the road's discovered footprint, menu-determined + trajectory-length-stable; every union rung was genuinely realized at some tick, cannot fabricate a missing-foundation rung).
- F-M5W3-AN1 ("MAJOR", self-inflicted) — the critic's OWN temporary `probe_union_vs_final_state` test (panic + clippy fail). **RESOLVED** by orchestrator → reverted to committed `51c90b2`; oracle green (15+8). Not a deliverable defect.
- F-M5W3-AN2 (NIT) — ragged trailing-zero words over-count the `distinct_sets` DIAGNOSTIC only (subset both-ways → comparable → unaffected cluster_count/is_antichain; unreachable in the uniform-length real ensemble). DISMISSED.

**Status:** ANTICHAIN deliverable CLEAN (accepted). CONSERVE 1 MINOR + DETERMINISM 1 MAJOR + 1 MINOR → fresh fixer dispatched (tests-only, both harness files); DETERMINISM MAJOR → FRESH re-review round before acceptance. NITs dismissed-with-rationale.

### M5 Wave 3 — fix re-review (fresh critic, EX-POL+EX-NUM+EX-CONS+EX-TEST): FINDINGS (0/0/1 MINOR/0) → CLEAN after inline fix
Re-ran gates at HEAD: both harness crates clippy-CLEAN (no stalled lint), determinism 6/6 + conservation 5/5 + sibling arms green. Per-finding: **F-M5W3-DE1 (was MAJOR) PASS** — `ac_p3_02_registration_order_does_not_change_the_committed_world` registers all 12 engines in strictly DESCENDING id order (genuine maximal non-identity permutation), asserts byte-identity vs canonical `full_p3_set()` across the full surface; critic EMPIRICALLY PROVED THE TEETH (disabling the host `sort_by_key` → the test fails loudly). DE2 PASS (`permute_civ_world` derives σ-world from the single canonical builder, no drift). DE3 PASS (`assert_conserved_arm_surface` pins the invariant set). CO1 (b) trade movement witness PASS.
- F-RR-1 (MINOR) — the CONSERVE (c) Tech-back-action test lacked the `arm_abs_movement` non-vacuity witness (would pass green on an inert-resource regression). **RESOLVED** inline (orchestrator) → accumulate `Σ_t Σ_inv arm_abs_movement` over the 4 resource arms, assert `> 1e-9`. Re-gated: conservation 5/5 green, clippy clean.
- Process note: the re-review's own `sort_by_key`-disable non-vacuity probe was restored before its gates; NOT in HEAD; orchestrator independently confirmed the tree clean + sort intact.

**CLEAN ROUND** (DETERMINISM MAJOR closed + teeth-verified; all MINOR/NIT resolved or dismissed). COMPOUND: L52/L53/L54 (conserve baseline leak-catcher; determinism full-set permutation-oracle scope + registration-order; antichain union-over-trajectory). **P3-ANTICHAIN-ORACLE + P3-DETERMINISM-HARNESS + P3-CONSERVE-HARNESS = done. Wave 3 COMPLETE.**

---
## M5 Wave 4 — P3-INTEGRATION (live engines-1..12 smoke) — 2026-06-05

**Objective gates:** both harness crates build/clippy/fmt `--all-targets` green; determinism 4 + conservation 3 new tests + sibling suites (53 total) green; testonly leak guard clean; tree clean. No lib.rs edit (reused `full_p3_set()`).

**Round 1 — two fresh critics (neither implemented):**
- **EX-ANTH (AC-P3-05 + non-vacuity): FINDINGS (0/1 MAJOR/1 MINOR/0).** Inheritance-partition determinism PASS (pure fn of collapse-time state, driven through a REAL boundary). Collapse-via-exhaustion + no-collapse control PASS. Fewer-engines discriminator PASS (correctly scoped — knowledge shared via Science id8, not over-claimed).
  - F-M5W4-1 (**MAJOR**, adjudicated genuine ENGINE GAP) — myth re-entry is a DECAYING TRANSIENT (Knowledge raises current worldview[0]; Belief blends toward a myth-independent entertainment floor → erodes within one macro-step; test reads only n_sub=1/tick-1). AC-P3-05 "successor worldview" NOT met end-to-end. → **D-042**: Belief's worldview_target reads prev.inheritance unease/myth → durable floor. **MANDATES fresh re-review.**
  - F-M5W4-2 (MINOR) — the myth-level corroborating assert is a vacuous `||` (right disjunct always true). → tighten to the exact `myth_reentry_level` map.
- **EX-CONS (conservation/caps/determinism): FINDINGS (0/0/3 MINOR/1 NIT).** Conservation closes to ε_tol per transition (kernel helper, tight vs leak ~1e-13); no-leak baseline correctly drops only inert Belief/Knowledge with `assert_ne!` teeth; determinism full-surface non-vacuous; knowledge-arena caps a GENUINE catcher (depth+headroom).
  - F-M5W4-3 (MINOR) — tech-cap assert `!set.has(BASIS)` tautological (has() always false past basis). → assert a meaningful property (bit-count ≤ basis or a Tech liveness witness).
  - F-M5W4-4 (MINOR) — `civ_state.len() ≤ CIV_CEILING` structural/never-near-cap. → acceptable; optional seed-near-cap. (Likely DISMISS.)
  - F-M5W4-5 (MINOR) — per-invariant movement witness is AGGREGATE (a single silenced arm would pass behind a live one). → accumulate per-invariant, assert each > threshold.
  - F-M5W4-6 (NIT) — same vacuous myth disjunction as F-M5W4-2.

**Status:** round-1 MAJOR (engine gap) → D-042 fix (belief.rs durable myth floor + integration persistence assertion + the test-quality MINORs) → fresh engine re-review + integration re-review. P3-INTEGRATION NOT yet done; belief.rs RE-OPENED.

**D-042 fix re-review (fresh critic, EX-ANTH+EX-EPI+EX-RUST+EX-TEST, saw neither prior round):** VERDICT CLEAN. Scope = belief.rs (engine) + the 2 integration test files only (no knowledge/world/host change). Gates: belief 250, conservation 3, determinism 4, world 51+ green; clippy clean; testonly empty. Per-finding: **F-M5W4-1 (was MAJOR) PASS — AC-P3-05 NOW genuinely met end-to-end**: `worldview_target` computes `inherited_myth_floor(prev.inheritance)` FIRST (independent of transient mind, cures the L55 blanked-mind erosion), raises `target[0]` via `.max(myth_floor)`, and since the blend moves TOWARD the (durable, prev-read) floor the successor worldview SETTLES and HOLDS — not a transient; the persistence test drives both worlds under the production n_sub=4 schedule, requires ≥3 persisted ticks + final-state, asserts collapse floor ≥ myth_floor AND strictly > control (High×High→4 vs control ≤2) — real teeth (pre-fix erosion → persisted_ticks→0 → fail). Determinism/NF-3 PASS (closed-enum/saturating-int, ≤WORLDVIEW_LEVEL_MAX). Non-Lamarckian/conservation PASS (no transfer_*, leak-catcher bit-identical vs inert baseline). Goldens PASS (Belief not in full_life_set). F-M5W4-2/6 PASS (exact `expected_myth_floor` mirror, constants cross-checked vs belief + knowledge maps). F-M5W4-3/5 PASS (popcount tech-cap catcher; per-invariant movement). F-M5W4-4 dismissed (structural). No new findings, no regression.

**CLEAN ROUND** (round-1 MAJOR engine gap fixed per D-042 across belief.rs + integration tests, verified by fresh re-review with empirical teeth). COMPOUND: L55 (impl) + L56 (durable-coupling pattern). **P3-INTEGRATION = done. ALL M5/P3 TASKS COMPLETE (11/11).**

## M6 Wave 0 — P4-RENDER-GATE-PROTO (round 1: CLEAN)
Fresh critic (EX-REC/EX-TEST, did not implement) re-ran all gates from scratch (test 4/4, clippy -D warnings clean, per-file fmt rc=0, firewall `cargo tree -p ages-cli | grep testonly` empty, workspace build clean). Verdict CLEAN — 0 BLOCKER/MAJOR/MINOR; 2 NITs (no change recommended, D-009 inline-dismiss):
- NIT-1 (lib.rs:51): `reproduce_admits` takes raw `(u16,u64,u64)` tuples not `&Header` → can't catch a future tuple-field reorder. Harmless (tests build the tuples via `Header::reproduce_key()`; production reproduce.rs compares via the method). DISMISSED — no churn to this determinism-adjacent crate.
- NIT-2 (split_gate.rs AC-2 naming): the refuse-named test also carries the admit control. Fine; clearly commented. DISMISSED.
Confirmed: Q1 faithfulness (helpers are exact mirrors of reproduce.rs:146 admit=equal/refuse=not-equal + the header.rs render_key contract — NOT a strawman); Q2 non-vacuity (every AC has a working control; AC-3 loops all 3 reproduce axes + disjointness both directions); Q3 axis isolation sound (wrapping_add/XOR can never be a fixed point; direct pub-field-set correctly bypasses the D-054 table coupling); Q4 in-memory-only scope is CORRECT for the proto (the serialized/end-to-end cross-check is assigned to P4-RERENDER-HARNESS Wave 4 — not an unguarded hole); Q5 L67 accurate+reusable.
FORWARD OBLIGATION (critic-flagged, already an AC): the complementary `Header::new`-route split proof is AC-D054-01 on P4-FEED-SCHEMA (Wave 1) — this proto's synthetic isolation is the ONLY split-gate evidence until then; the obligation must not be dropped.

## M6 Wave 0 — P4-TELLINGS-SCAFFOLD (orchestrator verification, no separate model critic)
Doc-only scaffold (zero logic, zero new external deps). Per the SPEED POLICY ("critics scaled to risk") + the D-009 inline-resolve pattern, the orchestrator's INDEPENDENT verification stands in for a model-critic round on this lowest-risk task class:
- Gates re-run from the orchestrator (forced clippy rebuild): build/clippy/fmt/test green; `rustfmt --check` per-file rc=0.
- COMPLETENESS cross-check (the one real scaffold risk = a missing/misnamed module → Wave-3 lib.rs collision): the 7 module files {feed_read,labels,history,maps,live,prose,highlight}.rs EXACTLY match the union of Wave-3 task `files_owned` — 0 missing, 0 extra. No collision risk for the parallel wave.
- Structural invariant verified: `cargo tree -p ages-tellings` pulls only ages-world/ages-constants + pure down-deps; grep for serde/serde_json/reqwest/tokio/hyper/ureq/LLM → CLEAN (AC-P4-03/04 structural absence real).
- Stubs confirmed doc-only (`//!`-only, no items); lint header + forbid(unsafe) present; `pub use` correctly deferred to P4-INTEGRATION.
- ENV NOTE: `cargo-deny` is NOT pre-installed in this fresh container (LEARNINGS §A stale on that point); installing 0.19.8 for the milestone gates. The scaffold adds zero external deps so deny is non-blocking here; deny.toml already has `allow-wildcard-paths=true` for the intra-workspace path dep.
Wave 0 CLOSED (both tasks done). Opening Wave 1 (P4-FEED-SCHEMA, the render-feed payload + D-054 fingerprint fix).

## M6 Wave 1 — P4-FEED-SCHEMA (round 1: Critic A CLEAN, Critic B findings → fixer dispatched)
Two fresh critics (neither implemented). **Critic A (EX-REC/EX-RUST/EX-SEC — D-054 + type invariants): CLEAN** — 0 BLOCKER/MAJOR/MINOR, 2 NITs. Verified the D-054 split is GENUINELY clean: canonical_bytes drops feed (only draw+constants_schema_version remain), CURRENT_SCHEMA_VERSION 4→5, length 278→276, decoder lockstep, AC-D054-01 rebuilt through Header::new (cannot pass via the old field-mutation workaround — the real-constructor proof), AC-D054-02/03 non-vacuous, schema_versions_are_distinct_axes dropped the feed arm. Type invariants hold: all sub-structs Clone+PartialEq+Debug+(manual)Default; every array bounded NF-3; NO Stock/off-book route (§C); from_committed pure read-only; FROZEN Event variant set intact; deterministic (no HashMap/clock); large_enum_variant/large_stack_arrays allows justified. NITs: (1) sub-struct pub re-exports not yet in world/lib.rs — fine for this task (consumers use ::default()), tracked for P4-EDGE-PROJ; (2) BACKLOG files_owned omits header.rs — bookkeeping (D-054(d) authorized the header.rs edit) → FIXED in BACKLOG.
**Critic B (EX-BIO/POL/ANTH/TECH/EPI — domain payload fidelity): findings (hygiene clean; under-representation of available committed signal):**
- BLOCKER-1: tech_capability (committed per-(cell,civ) bitset, L2713 keyframe-mandatory "capability state") entirely absent → FIX (project per-civ capability union).
- BLOCKER-2: per-civ claimed-cell count derivable from committed `influence` but absent (L2674/2715) → FIX (count cells with influence>0).
- MAJOR-1: tool-count derivable from tech_capability popcount, absent → FIX. The OTHER 4 per-civ scalars (population, surplus reserve, life expectancy, founding year) are GENUINELY UNMODELED in WorldState → correct D-056-class deferral → D-059 + follow-up schema task CIV-RENDER-SCALARS (auditor to rule).
- MAJOR-3: knowledge lifecycle sums mythologize+corrupt+unease into one count — semantic mis-map (the committed InheritanceDescriptor keeps them as 3 separate MythTags; L2685 wants distinct states) → FIX (separate counts).
- MINOR (downgraded MAJOR-2): producer/heterotroph biomass split derivable from per-slot trophic+biomass (faithful raw present); biomass≡population (honest, no separate kernel biomass stock) → FIX (cheap per-cell aggregate + doc note).
- PASS: collapse (severity+survivor+final-pop+ranked-pressure vector), standing_relations, atmosphere/free-O2 (correct Redox arm), worldview/dogmatism, figures cast, §C no-invented-facts — all faithful/exemplary.
RESOLUTION: fresh fixer dispatched (owns event.rs only; D-054 work untouched) for BLOCKER-1/2 + MAJOR-1(tool-count) + MAJOR-3 + MINOR. The 4 unmodeled scalars → D-059 deferral. Per the SPEED POLICY (round-1 BLOCKER → fresh re-review), a NEW domain critic round follows the fix.

## M6 Wave 1 — P4-FEED-SCHEMA (round 2: CLEAN) — task CLOSED
NOTE: the first round-2 critic agent STALLED at startup (output stuck at 118 bytes, no process, no completion signal after ~30 min) — re-dispatched a fresh round-2 critic (stall recovery, LEARNINGS §I). The replacement verified all round-1 fidelity fixes against the open-findings ledger:
- BLOCKER-1 capability union: RESOLVED — ORs tech_capability bits ONLY over claimed cells (influence>0); unclaimed bit excluded (test control); fixed-width NF-3, read-only.
- BLOCKER-2 claimed_cell_count: RESOLVED — same claimed-set as capability; bounded u32≤n_cells.
- MAJOR-1 tool_count: RESOLVED — popcount of the merged union (counted once; test seeds 2 cells, asserts ==2, no double-count).
- MAJOR-3 knowledge split: RESOLVED — distinct mythologized/corrupted/unease (3/1/2, old bug summed to 6); "transmitted" correctly NOT invented (ConfirmationState has only Proposed/Confirmed/Overturned; honest doc note).
- MINOR trophic split: RESOLVED — producer(trophic 0)/heterotroph(≥1) biomass partition; biomass≡population doc note.
Regression: name-only diff = event.rs + LEARNINGS only (D-054 constants/header UNTOUCHED); §C hygiene clean (no Stock/&mut/HashMap/clock); NF-3 bounded; NF-1 deterministic; feed_schema_version still 2; FROZEN variant set intact; the 4 D-059-deferred per-civ scalars correctly ABSENT (not faked). Gates: ages-world --lib 71 passed, clippy clean. **ROUND CLEAN → P4-FEED-SCHEMA DONE.** Compounded L68/L69. Next: P4-EDGE-PROJ (serde DTOs mirroring the grown RenderState).

## M6 Wave 1 — P4-EDGE-PROJ (round 1: CLEAN) — task CLOSED
Fresh critic (EX-REC/EX-RUST/EX-SEC, did not implement) independently re-derived every field/variant from event.rs+state.rs against the DTO tree. Verdict CLEAN — 0 BLOCKER/MAJOR/MINOR; 2 NITs (no fix): (1) enum-tag test spot-checks one variant/helper relying on the exhaustive match + frozen wire contract (sound); (2) internal serde tagging (tag="kind"/"type") byte-stable for the struct shapes used (verified). Confirmed: faithful mirror complete (all 13 source structs; AtmosphereRender's 4 fields incl. mean_pressure+atmospheric_co2; CivRender capability/claimed_cell_count/tool_count; KnowledgeSummary's 6 distinct counts NOT summed); all 14 enum→tag helpers EXHAUSTIVE (no `_` wildcard → a renamed/added variant fails to compile); byte-stable (NO HashMap/BTreeMap/serde_json::Map; declaration-ordered structs; f64 plain copies via ryu); serde boundary intact (`cargo tree -p ages-world -e normal | grep serde` EMPTY — the bare-tree hit is the trybuild DEV-dep only); one-shared-projection (both sinks route project_event→write_json_line; byte-identity test); pure/total NF-7 (zero unwrap/expect/panic in production code); [T;N]→Vec order-preserving, NF-3 bound intact; figures Empty-slot filtered (no panic); tests non-vacuous (assert concrete values + key-order + ryu string). ROUND CLEAN → P4-EDGE-PROJ DONE. L70 compounded. Next: P4-EMIT-WIRE.

## M6 Wave 1 — P4-EMIT-WIRE (orchestrator verification) — task CLOSED · WAVE 1 COMPLETE
Verification-only task (the emit policy carries RenderState opaquely; NO production-logic change). Per the SPEED POLICY (critics scaled to risk) + the doc-only-scaffold precedent, the orchestrator's independent verification stands in for a model critic on this no-production-change task:
- DIFF is test-only: 164 insertions / 1 deletion (the deletion = a widened test-module `use`); `emit_transition` body, `keyframe_due`/`KEYFRAME_CADENCE`, feed_schema_version, frozen Event variant set all unchanged (confirmed by reading the diff).
- The NF-4 cadence-invariance test (`keyframe_cadence_unchanged_by_payload_size`) is NON-VACUOUS: runs the SAME KEYFRAME_CADENCE*20+5 span twice (empty vs fat RenderState), asserts empty_count == the cadence-determined `1+(steps-1)/CADENCE` (pins the gate count), fat_count == empty_count (payload-independence — the load-bearing NF-4 proof), and fat_count*2 < steps (sparsity). A payload-dependent cadence would fail the equality.
- Other tests verified: payload carried verbatim + byte-stable through emit (== populated, != default, emit(t)==emit(t)); archetype label 0xBEEF verbatim alongside a fat keyframe (AC-P4-04 producer side). All non-vacuous.
- Gates: ages-record 22 passed, clippy 0 warnings, fmt clean, workspace green; firewall sealed (testonly empty).
TASK CLOSED. **M6 Wave 1 COMPLETE** (FEED-SCHEMA + EDGE-PROJ + EMIT-WIRE). Next: CIV-RENDER-SCALARS (Wave 1.5, the D-062 per-civ scalars) before Wave 2.

## M6 Wave 1.5 — CIV-RENDER-SCALARS (round 1: Critic A CLEAN, Critic B 2 MAJOR → fixer)
Two fresh critics (neither implemented).
**Critic A (EX-RUST/EX-REC/EX-SCHED — schema + determinism + the oracle carve): CLEAN.** Independently VALIDATED the p3_multiciv_deepen σ-oracle carve as LEGITIMATE (reproduced with an instrumented probe): the new bands surplus_reserve(home-cell resource)/life_expectancy(claimed-cell mortality) are the SAME cell-keyed class as the existing collapse final_pop/survivor carve; the carve is NECESSARY (surplus genuinely diverges Stable-vs-Exhausted under σ — not vacuous), MINIMAL (kept facets genuinely travel; founding_tick correctly kept cell-independent), and NF-1 byte-determinism is INTACT (proven by sibling p3_multi_civ.rs full-civ_state ==). §C non-conserved PASS (3 new fields Copy/no-Stock/no-arm; conserved_arm_magnitudes() byte-identical + tested); §E sweep COMPLETE (all CivState literals → ..EMPTY, build --all-targets green); determinism PASS (pure-prev writes, set-once founding, clamp≠sentinel); out-of-scope edits all necessary+correct. Findings: MINOR-1 (the oracle comment cites a byte-identity test whose DeepenSurface excludes civ_state — re-point to p3_multi_civ.rs); NIT-1 (founding_tick==u32::MAX boundary, unreachable); NIT-2 (life_exp/founding unwitnessed in the σ fixture, covered by unit tests).
**Critic B (EX-POL/EX-BIO/EX-REC — domain fidelity): 2 MAJOR.**
- MAJOR-1: life_expectancy inverts an ABSOLUTE death-count magnitude (mortality = total realized deaths), not a per-capita rate → conflates population size with longevity (populous healthy cell reads Low). Real fidelity defect → FIX (per-capita: deaths/claimed-cell-population, retune thresholds).
- MAJOR-2: founding-succession comment BACKWARDS — claims "succeeded civ keeps original founding (continuation)" vs REQUIREMENTS L2334-2335 "succession = re-founding"/"Babylon rose where Sumer had been". Currently INERT (Succeeded is terminal, never re-rises → founding written once per slot). → FIX the comment; behavior unchanged; succession-as-new-civ identity flagged for the auditor (D-063).
- Per-field: surplus FAITHFUL (notes: home-fold proxy + instantaneous-not-accumulator); life-exp FLAG→fix; founding mechanics FAITHFUL/comment FLAG→fix; population FAITHFUL (note: whole-cell-biosphere over-attribution). D-006 + completeness CLEAN.
RESOLUTION: one fresh fixer dispatched (life_expectancy per-capita + comment corrections + MINOR-1 citation + doc notes; oracle carve UNCHANGED — validated legit). Per the SPEED POLICY (round-1 MAJOR → fresh re-review), a NEW domain critic re-reviews the life_expectancy fix.

## M6 Wave 1.5 — CIV-RENDER-SCALARS (round 2: CLEAN) — task CLOSED · WAVE 1.5 COMPLETE
Fresh round-2 domain critic (EX-BIO/EX-POL/EX-REC, did not see round 1) verified the MAJOR-1 life_expectancy per-capita fix: RESOLVED + CLEAN. Confirmed per-capita correctness (rate=deaths/Σlineage_population per claimed cell, correct inversion, decouples longevity from population SIZE — the populous-healthy case now reads High); thresholds 0.10/0.02 sound (dimensionless fraction, no scale error); zero-pop guard demographically sound + no NaN/div-zero; test NON-VACUOUS (opposite bands despite the populous cell having MORE absolute deaths + the unclaimed-leak guard + would-FAIL against the old absolute-magnitude code = a genuine regression guard); no regression (4 files, pure-prev fn, conserved_arm_magnitudes() byte-identical, σ-oracle carve unchanged, enum+DTO shapes unchanged — only the VALUE derivation changed). 1 NIT (the surplus/population doc-note caveats are pre-existing design facts flagged for the auditor, not a re-open).
ORCHESTRATOR CROSS-CHECK vs open-findings ledger: MAJOR-1 round-2 CLEAN; MAJOR-2 (founding comment) + MINOR-1 (citation re-point, target verified to cover civ_state) verified directly by the orchestrator; the σ-oracle carve validated LEGITIMATE by round-1 Critic A; NITs dismissible. ALL findings resolved. **CIV-RENDER-SCALARS DONE → WAVE 1.5 COMPLETE.** The 4 D-062 per-civ scalars (population/surplus/life-expectancy/founding) now ride the v2 feed before the Wave-2 golden re-baseline. Next: Wave 2 (P4-ENGINE7-REINJECT → P4-ENGINE-SET-ADVANCE).

## M6 Wave 2 — P4-ENGINE7-REINJECT (round 1: CLEAN) — task CLOSED
Fresh EX-EPI/EX-RUST/EX-TEST critic (did not implement). Verdict CLEAN — 0 BLOCKER/MAJOR. Highest-scrutiny gates both clean:
- Q1 ANTI-OMNISCIENCE (AC-P2-04): the structuring value = max of OBSERVABLE NON-conserved diagnostic scalars (insolation/temp/dose/medium/chemical_gradient) — grep of the new region finds NO Stock/reservoir/true-value read; the re-injected channel does NOT bypass the lossy gate (its JointSummary is built through `observe`, the SOLE GatedSummary constructor, flowing the identical lossy banded path as raw channels); the structural trybuild firewall passes 5/5 unchanged. No smuggled certainty.
- Q3 GENUINE COMPOSITION: the witness asserts max_graph_depth>=1 AND has_live_descendant(producer) (a live DependsOn edge onto the planted base), wired ONLY when a co-periodic forms off a derived_source=Some channel — reachable ONLY via the reinjection; the old raw-only adapter genuinely fails it (real F-M4-1 regression guard); flat-world non-vacuity sound (structuring==0 → 1 diagonal → support 1 < floor → no spurious node).
- Q2 fidelity (faithful structured_channel shape; depth 1+source_depth correct per D-032/035; content-key collision-free + canonical); Q4 determinism (canonical DerivedChannelId order; prev-vs-next ref validity sound — next=committed.clone()); Q5 bounded+non-conserved (cap guard correct; conserved_arm_magnitudes() byte-identical, no new arm); Q6 convergence latency HONEST (single-commit, passes for the right reason).
TWO NON-BLOCKING NOTES recorded: (NIT, fidelity) the co-periodic phase-lock is adapter-synthesized (structural-capability witness, mirrors accepted raw convention — not a DISCRIMINATING phase test) → deferred SCIENCE-PHASE-DISCRIMINATION backlog item; (MINOR, realism) practical depth>0 emergence in a FULL-CHAIN production run (under max_channels-limited admission + single-commit/step) untested beyond the 32-step witness → folded as an acceptance criterion of P4-ENGINE-SET-ADVANCE's smoke. ROUND CLEAN → P4-ENGINE7-REINJECT DONE. Next: P4-ENGINE-SET-ADVANCE (the full 12-engine chain + populate RenderState + golden).

## M6 Wave 2 — P4-ENGINE-SET-ADVANCE (round 1: CLEAN) — task CLOSED · WAVE 2 COMPLETE
Fresh critic (EX-REC/EX-SCHED/EX-TEST, did not implement) independently RE-RAN the runtime smoke on TWO fresh seeds (424242: 300 lines, 999983: 325 lines) — both run exit 0 ending RunEnd (conservation closes LIVE across the full 12-engine chain), reproduce exit 0, cmp BYTE-IDENTICAL (genuine re-run-from-header via reproduce.rs, not a copy). Verdict CLEAN — 0 findings at any severity. Confirmed: the swap correct+complete (full_p3_set 12 engines, EngineSetError map preserved, from_committed on the COMMITTED next_world, no half-swap); harness tests NON-VACUOUS (populated-keyframe checks WOULD fail on genesis-empty; the minus-Science chain_without_science discriminator → 0 nodes/depth-0 proves depth>=1 is the Science engine's work; F-M4-1 reaches production); firewall EMPTY (seed_lineage_population testonly-gated, harness DEV-dep only); determinism+conservation green (p3_closure/integration/multiciv + golden self-consistency); render.rs "dead" test LEGITIMATELY held (non-seeded genesis sterile under the full chain); no scope creep (3 files, feed_schema_version 2, FROZEN sets intact). ROUND CLEAN → P4-ENGINE-SET-ADVANCE DONE. **WAVE 2 COMPLETE** — `ages run` now drives the full 12-engine chain producing the complete render feed; golden frozen (relative self-consistency) on the full payload. L74 compounded. Next: Wave 3 tellings (P4-LABELS in flight; P4-FEED-READ pending a deserialization-strategy ruling).

## M6 Wave 3 — P4-LABELS (round 1: CLEAN) — task CLOSED
Fresh critic (EX-NARR/EX-EPI/EX-TEST, did not implement) re-ran gates. Verdict CLEAN — 0 BLOCKER/MAJOR; 1 MINOR (doc-prose polish: note tectonic 0x7E00 is emitted only on a tip BACK to Stagnant via per-firing re-draw — optional), 2 NITs (defensive unreachable arms leave-as-is per §I; pub use deferred to INTEGRATION). Confirmed: Q1 structural absence (cargo tree: only ages-world/constants/conserve/numerics/grid — NO engines/science/classifier/network/LLM/serde; fn takes ONLY u16, pure/total/no-panic/deterministic); Q2 verbatim-unknown NON-VACUOUS (0xFFFF/0x5106/0x7C04 surface the raw hex); Q3 TABLE FIDELITY — every id verified against its engine const (belief 0x0B01, knowledge 0x0C01, abiogenesis 0x11FE [NOT a 0x7D00 band — the orchestrator brief's guess was wrong, impl correct], civ 0x5100-0x5105, climate 0x7C00.., LIP 0x7D00.., tectonic 0x7E00.., capability 0x7E00, star 0x0000-0x00FF), nothing missing/misnamed; Q5 contested-string honest. **Q4 COLLISION VERDICT: REAL + CO-OCCURRING** — interior.rs classify_tectonic re-draws every firing so a tip-back-to-Stagnant emits 0x7E00 (interior.rs:210-212/333), technology emits 0x7E00 (technology.rs:597), both in full_p3_set → renderer cannot disambiguate → D-065 proceeds to the engine-side fix (NOT a doc-note). ROUND CLEAN → P4-LABELS DONE.

## M6 Wave 3 — P4-FEED-READ (round 1: CLEAN — pre-merge) — task CLOSED
Fresh critic (EX-REC/EX-RUST/EX-TEST, did not implement) — pre-MERGE review. Verdict CLEAN/mergeable — 0 BLOCKER/MAJOR. The two highest-risk surfaces verified: Q1 WIRE-SHAPE FIDELITY (diffed every *View vs its projection.rs *Line field-by-field/tag-by-tag — HeaderView 12/12, RenderStateView 7/7 + the full sub-tree incl. D-062 surplus_reserve/life_expectancy/founding_tick, EventView+FigureView tags exact, no deny_unknown_fields, #[serde(other)] Unknown forward-compat); Q2 VERSION GATE keys on ConstantsTable::provisional().feed_schema_version=2 (the render key) NOT CURRENT_SCHEMA_VERSION=5, mismatch refused as a value before parsing payload, split-gate non-vacuous both directions; Q3 determinism (pure fixed-order pass, no Value/Map/clock/RNG, order preserved); Q4 structural absence (cargo tree -e normal: no edge/engine/classifier/network/LLM; ages-cli is DEV-only); Q5 no-panic NF-7 (all unwrap/expect in #[cfg(test)] only); Q6 firewall docs corrected.
FINDINGS (all MINOR/NIT, non-blocking → fast-follow `P4-FEED-READ-FASTFOLLOW`): #1 MINOR the real-record round-trip fixture doesn't populate civs/figures (NO seed found that does in a short run) so the civ/figure subtree is guarded only by a hand-written fixture (a both-sides-hand-edited-in-lockstep hole — bounded by the verified-exact static field diff; fix = an edge-generated populated-civ fixture); #2 MINOR public parse_header lacks the record=="header" guard that parse_header_at has (entry points disagree; near-impossible to hit); #3 NIT D-064(d) drafting slip ("vs CURRENT_SCHEMA_VERSION" contradicts "render key only" — impl correctly followed D-054; erratum added below); #4 NIT firewall doc names ryu but the lockfile now has zmij (the ryu successor); #5 NIT corrupt leading lines collapse to NoHeader vs MalformedLine (coarser, still non-panic). ROUND CLEAN → P4-FEED-READ DONE (mergeable). All 9+1 M6 tasks to date are fresh-eyes critic-clean.

## D-064(d) ERRATUM (per FEED-READ critic NIT #3)
D-064(d) prose says the reader version-gates "vs ages-constants CURRENT_SCHEMA_VERSION" — this is a DRAFTING SLIP. The controlling rule (same sentence + D-054) is "gate ONLY on the render key". The render key is `feed_schema_version` (=2), NOT `CURRENT_SCHEMA_VERSION` (=5, the constants-content schema). The implementation correctly gates on `ConstantsTable::provisional().feed_schema_version`. A future reader must NOT "fix" the code to use CURRENT_SCHEMA_VERSION — that would break the split gate (D-054).

---

## M6 Wave 3-ff — fast-follow critic round (2026-06-07)

### LABEL-NAMESPACE-COLLISION-FIX (D-065) — fresh critic (EX-TECH/EX-NARR/EX-REC)
- VERDICT: **CLEAN ROUND** (7/7 ACs verified against code).
- Namespace audit clean: 0x7E00 now interior-only, 0x7F00 technology-only; full_p3_set beat namespace collision-free (0x7F00 verified genuinely free; placeholder.rs draw-band is in a non-production engine_set, out of scope). interior.rs untouched. 0x7E00 control-flow traced → tectonic_band_text(0) "stagnant"; no earlier arm swallows it. Golden is relative (no absolute hash) → auto-holds. Tests non-vacuous (negative-asserts on contested wording).
- Finding NIT (doc-only) labels.rs:346 — "the collision id" wording stale. RESOLUTION: **fixed inline** (doc reworded + added 0x7F00 to the determinism case list); re-gated green (tellings 26 tests, fmt, clippy clean).

### P4-FEED-READ-FASTFOLLOW — fresh critic (EX-REC/EX-TEST/EX-SEC)
- VERDICT: **CLEAN ROUND** (8/8 ACs verified against code).
- Structural absence INTACT: `cargo tree -p ages-tellings --edges normal -i ages-edge` → "nothing to print" (ages-edge dev-only; zero normal reverse-dep path). Round-trip test genuinely load-bearing: seeds populated WorldState (1 civ + Live+Retired figures) through REAL `ages_edge::project_event` producer, parses back, asserts seeded values; field/tag drift would fail. parse_header guard + corrupt-vs-absent header distinction tested. zmij doc name correct (no ryu refs). NF-7 totality + AC-P4-01 determinism preserved (no Value/Map on read path). 26 tests pass.
- Findings: NONE.

Objective gates (wave): fmt rc=0, clippy --workspace --all-targets clean, changed-crate tests green, `cargo deny check` → advisories/bans/licenses/sources OK.

---

## M6 Wave 3 — three parallel tellings, fresh-critic round (2026-06-07)

### P4-LIVE-VIEW — fresh critic (EX-TUI/EX-NARR/EX-TEST/EX-SEC): **CLEAN ROUND**
- Verified all 8 ACs against code. Structural firewall intact (normal graph only ages-constants/ages-world/serde/serde_json; ages-edge/ages-cli dev-only). One-shared-projection cross-check genuinely load-bearing (one Vec<Event> → live snapshot vs real ages_edge::project_event→feed_read::parse_record keyframe; non-vacuous field agreement; typed-enum-vs-verbatim-string compared per-encoding). Pacing display-only proven structural (module holds no mutable state; pacing reaches only banner). fmt_f64 normalizes -0.0. NF-7 totality (.nth(k)? seek, clamped pacing). Renderer-only scope (no crossterm/ratatui). Findings: NONE.

### P4-PROSE — fresh critic (EX-NARR/EX-TEST/EX-SEC): substantively CLEAN on code
- Verified 8 ACs. Collapse memorial renders severity/survivor_fraction/final_population + ranked pressure vector VERBATIM, names pressures[0]. Significance ordering deterministic (fixed severity_rank + stable idx tiebreak; unrankable still rendered). Selection non-vacuous (variant_index=key%len; two seeds → different prose). Firewall intact. NF-7 totality (try_from total casts, no panics). Findings:
  - MINOR: build/MUTATION-P4.md (D-058-mandated) absent. RESOLUTION: **DISMISS-as-deferred** — MUTATION-P4.md is a MILESTONE-COMPLETION deliverable (M6-PLAN.md §"Milestone completion": mutation pass runs at milestone close, not per-task). Tracked; authored during M6 gates. Not a wave blocker.
  - NIT: severity_rank uses ordering not exact-value asserts. RESOLUTION: DISMISS — critic itself rated defensible (rank values are not load-bearing; sort depends only on relative order; ordering+tiebreak+unrankable cases all pinned).
  - NIT: L80 LEARNINGS test-count stale ("12 highlight" vs actual 11). RESOLUTION: fixed inline (state-file edit).

### P4-HISTORY-MAPS — fresh critic (EX-NARR/EX-POL/EX-BIO/EX-TUI/EX-TEST): NOT clean (1 MAJOR + 1 MINOR)
- Verified firewall, viewport binning (display-only, clamped), standing-relations index math (a*n_civ+b matches kernel) + bounds guard (.get→"unknown", no panic), verbatim labels, collapse fidelity, NF-7 totality — all CLEAN.
  - MAJOR: history.rs fmt_f64 did NOT normalize signed zero (-0.0 → "-0.000000"; sub-ulp negatives round to "-0.000000"), contradicting AC-P4-01 + the docstring + L79. RESOLUTION: **FIXED** by a fresh fixer (root cause: normalize the FORMATTED string, catching both -0.0 and rounds-to-negative-zero — stronger than live.rs's value-level fix; L81). Fresh re-review round dispatched (round-1 MAJOR per SPEED POLICY).
  - MINOR: the guard test omitted -0.0. RESOLUTION: FIXED (added -0.0, -1e-7, -0.0000004 assertions).

### P4-HISTORY-MAPS — fresh RE-REVIEW (round 2, EX-TEST/EX-RUST): **CLEAN ROUND — MAJOR resolved**
- Scoped re-review of the fmt_f64 fix. Verified: -0.0 and rounds-to-negative-zero (-1e-7, -0.0000004) → "0.000000"; non-zero signs preserved; non-finite tokens unchanged; guard test extended (would fail pre-fix); pure/total (no new panic path); NO float site bypasses fmt_f64 (all rendered f64 route through it; all bare-{} fields are String/Vec<u8>). tellings 72 tests, clippy, fmt clean. Open finding CLOSED.

**WAVE 3 VERDICT: CLEAN ROUND** — P4-HISTORY-MAPS ✓ (MAJOR fixed, re-review clean) · P4-LIVE-VIEW ✓ (clean) · P4-PROSE ✓ (substantively clean; MINOR deferred to milestone D-066, NITs dismissed/fixed). All three telling tasks accepted.

---

## M6 Wave 4 — P4-CLI-WIRE fresh critic (EX-RUST/EX-TUI/EX-REC/EX-TEST), 2026-06-07
- Verified CLEAN: firewall (testonly=0; tellings normal graph clean), P0 census path preserved (classify_at/outcome_label/reconstruct* unchanged+pub), NF-7 totality (all panics test-only; feed-version mismatch returns RenderError::Feed value), --telling parsing (default history; each value; invalid→InvalidValue; no-value→MissingValue), gates green (59+7 tests, clippy).
- **MAJOR — live-telling re-render fidelity seam (D-067 reconstruction is lossy).** view_to_events→render_state_from_view rebuilds RenderState via WorldState::with_dims+from_committed; the conserved-arm-derived fields have no public WorldState writer so they reconstruct to GENESIS-ZERO: global.atmosphere.free_oxygen/atmospheric_co2/atmospheric_volatile, map.nutrient, map.population, biosphere lineage population/biomass, per-civ population (influence_peak also lossy: 1 on first claimed cells). `live::render_frame` VISIBLY PRINTS atmosphere O2/CO2/volatile + per-civ population, so `render rec --telling live` shows zeros while `--telling history` shows the faithful stored values from the SAME RecordView — an operator-visible contradiction (AC-P4-02). Data IS present in RecordView (purely a reconstruction-plumbing gap). Drift-guard test masks it (seeds/asserts only the faithful subset). RESOLUTION: **FIX** — add view-based `live::render_live_from_record(&RecordView, LivePacing)` rendering frames directly from RenderStateView (like history/prose), delete the lossy view_to_events/render_state_from_view seam; keep frozen render_live(&[Event]) for the D-057 in-memory case. Fresh fixer dispatched; re-review round to follow (round-1 MAJOR).
- **MINOR — `render a b` → UnknownFlag("b") instead of UnexpectedPositional.** RESOLUTION: fix in parse_render (treat a 2nd positional as UnexpectedPositional, matching reproduce).

### P4-CLI-WIRE — fresh RE-REVIEW (round 2, EX-TUI/EX-REC/EX-RUST/EX-TEST): **CLEAN ROUND — MAJOR resolved**
- live telling now renders atmosphere/population FAITHFULLY from RenderStateView (regression tests assert non-zero stored values + absence of all-zero signature + live-agrees-with-history). Lossy seam (view_to_events/render_state_from_view/*_from_tag) fully deleted, no orphaned code (epoch_from_tag kept for the census path). render_live/frame_at_keyframe/snapshot_at_keyframe + cross-check unchanged. P0 census preserved. Determinism/verbatim-labels/NF-7 hold. MINOR fixed. Firewall intact, testonly=0. tellings 77, cli 58+7. Findings: NONE.
**P4-CLI-WIRE ACCEPTED.**

### P4-RERENDER-HARNESS — fresh critic (EX-REC/EX-TEST/EX-SEC): CLEAN ROUND (1 MINOR fixed inline)
- All 4 ACs verified GENUINELY non-vacuous against the real CLI: AC-P4-01 (two-pass byte-identity per telling + different-seeds-differ control + NF-4 real 4-keyframes/192-steps sparsity); AC-P4-02 (run_to_bytes==reproduce_record byte-for-byte across 2 seeds, reproduce genuinely re-runs from header gated on reproduce_key, n_steps=DEFAULT_STEPS; orig-vs-repro tellings identical); AC-P4-03 (cargo tree -p ages-tellings --edges normal, fails loud on empty + requires ages-world+serde_json before forbidden-absence loop; verified real path taken; forbidden list adequate); AC-P4-04 (spliced 65535 beat parses against a real header, renders 0xFFFF verbatim — confirmed 0xFFFF appears ZERO times unspliced; recognized-label 0x5101 control on prose, the correct discriminator vs history's raw-hex). Firewall testonly=0; temp files cleaned; deterministic seeds.
- MINOR: no_llm_structural.rs cargo-tree FALLBACK scanned raw Cargo.toml (comments + dev-dep ages-edge) → would FALSELY FAIL if ever taken (a false-blocker, not vacuous; real path exercised here). RESOLUTION: **fixed inline** — added normal_dependencies_section() to scan ONLY the [dependencies] body (comments stripped, [dev-dependencies] excluded); non-vacuity (ages-world+serde_json present) holds, forbidden names absent. Re-gated: 13 tests, clippy clean.
**P4-RERENDER-HARNESS ACCEPTED.**

### P4-INTEGRATION — fresh critic (EX-RUST/EX-TEST): CLEAN ROUND
- All 31 public telling items re-exported at crate root (enumerated public-surface-vs-reexport: feed_read 20 + labels/history/prose/highlight 1 each + maps 2 + live 5 = 31; nothing missing, L58 satisfied). Explicit named re-exports (no globs), no collision, pub mod kept. Gates: tellings build/clippy/77 tests, ages-cli L58 compile-smoke, firewall intact — all green. Scope: only lib.rs (+LEARNINGS). Findings: NONE.
**P4-INTEGRATION ACCEPTED. M6 Wave 4 COMPLETE — all 18 M6 tasks done; final wave closed on a CLEAN review round.**

---
## M7 W0 — review ledger (2026-06-08)
### SCIENCE-PHASE-DISCRIMINATION (T10) — critic a65f0275 — CLEAN ROUND (after inline fix)
- Verdict: discrimination GENUINE (critic verified by computation + mutation; true-negative for the right reason). No BLOCKER/MAJOR.
- F1 MINOR — PHASE_TRACK_MARGIN mis-calibrated (0.15 vs verified 3->2 crossing 0.166) + under-constrained (test-only). RESOLVED: set to 0.166, added near-boundary assertion pinning it (mutation +-0.05 fails). commit 085e057.
- F2 NIT — test comment overstated "IDENTICAL except secondary". RESOLVED: reworded to accurate "primary magnitude band + secondary phase relation". commit 085e057.
- F3 NIT — L87 numbers imprecise (0.15/0.286). RESOLVED: corrected to 0.166/0.250 (verified). W0 feed-wave commit.
- Production discrimination behavior unchanged (margin/predicate are #[cfg(test)]). 371 engine tests pass.

### M7-FEED-CONSUMERS-PLANETCARD — accepted deviation
- highlight.rs (not in owned files) had a test-only PlanetCardView fixture (now requires 5 fields) + stale v2 literal; the implementer applied the MINIMAL test-fixture-only fix to keep the mandated full-workspace gate green. ACCEPTED (no lib logic touched; necessary for compile). Folds into the feed-consumer scope.

### Pending W0 critics: M7-CLASSIFY-EXTREMES (T1), PLANET-CARD-SCALARS (T9), M7-FEED-CONSUMERS-PLANETCARD.

### M7-CLASSIFY-EXTREMES (T1) — critic ae06bfb7 — CLEAN ROUND
- Thermal totality (empty/NaN/±inf -> Dead), Intelligence separability (n_civ>0 AND (tool>=thr OR knowledge>0)), D-070 fidelity all verified + well-tested. No BLOCKER/MAJOR.
- NIT commit-msg vs L88-landing-commit: no code impact, dismissed. NIT degenerate-threshold tie untested: harmless (real values differ), dismissed. MINOR mean-vs-representative aggregation differs from climate.rs: D-073-ratified design (classifier owns a documented per-world reduction; thresholds provisional until T6) — dismissed-with-rationale (not a defect).

### PLANET-CARD-SCALARS (T9) + M7-FEED-CONSUMERS-PLANETCARD — critic a724608b — CLEAN ROUND
- Genuine derivations (D-001), real non-vacuous split-version gate (feed 2->3 render_key only; reproduce/constants/draw byte-identical), re-render byte-identity, conservation inertness, D-018 boundary all verified. No BLOCKER/MAJOR.
- MINOR triple fmt_f64 duplication (history/prose/live) w/ divergent -0.0 handling: confirmed never diverges for committed values -> TRACKED as M7-TELLINGS-FMT-CONSOLIDATE (milestone-cleanup). MINOR obliquity "Interior/geophysical" wording: consistent w/ L89 (Star owns the AM arm; tilt is geophysical) -> dismissed-with-rationale. NIT redundant moon cap: defensive, leave. NIT BACKLOG status: fixed (->done).

### M7-CENSUS-HARNESS (T2) — critic a76afd67 — ROUND 1: 2 MAJOR (OPEN), not clean
- **MAJOR-1 (sampling tick mismatch):** census classifies from the final transition (tick 191); production classify_record reads the last KEYFRAME (sparse; ~tick 128 for a quiescent 192-step run). Coincide only under today's 100%-Dead stable tail; post-D-074 calibration (life evolving in the tail) the census class will diverge from ages run's recorded class. FIX: mirror production keyframe sampling (fold keyframe_due, classify from last due keyframe) OR document the census grades the simulation not the sparse record; add a test census.outcome == classify_record(production 64-cell record bytes). OPEN.
- **MAJOR-2 (climate gate binding):** Runaway/Snowball gates test world.climate_mode (global scalar binned), but D-070 binds these extremes to the surface_temp cell-mean aggregate (which the classifier's Boiled/Frozen uses). Different reductions disagree -> gate axis != class axis. FIX: bind the gate to the same surface_temp_mean aggregate (ideally expose the classifier thermal verdict as a shared pub fn so ONE rule serves both class + gate). OPEN.
- MINOR: gates see every tick vs sparse record (document census grades simulation not record). MINOR: always-on smoke downsized 256->48 (D-069 ratified 256) — T6 to reconcile. MINOR: non-vacuity discriminator can pass on a fully-collapsed final-class axis (borrows the gate axis) — softens D-069 judge intent; add a post-calibration final-class non-degeneracy assertion. Speculative: harness doesn't enter_kernel_fp_env (low risk; default MXCSR already RNE).
- VERIFIED CLEAN: production step-loop faithfulness (exact mirror of run.rs::kernel), determinism (re-run identity asserted), Intelligence/tectonic/mind/metabolic tallies + gate_first_crossed + alive_ticks + capability_union correct, T3/T4/T5 fitness (aggregates recomputable from runs), firewall (0 testonly), NF-7 totality, scope.
- RESOLUTION PLAN: gated on D-074 (grid/step calibration); then a fresh FIXER (!= implementer) addresses MAJOR-1 + MAJOR-2 (+ the MINORs) with the calibrated config; then a fresh RE-REVIEW round. M7-CENSUS-HARNESS stays in_progress.

### M7E-SCHEMA — critic a382a007 — 1 MAJOR + 1 LOW, RESOLVED inline
- VERIFIED CLEAN (load-bearing): encode/decode/constructor field correspondence 1:1 (no transposition); 560-byte math (276+136+148); §G checklist complete (CURRENT_SCHEMA_VERSION==6, draw==2, feed==3 excluded from canonical_bytes, version-pin flipped, history, append-only); census values faithful to D-069/D-070; no conserved arm; scope clean.
- **MAJOR (clippy RED):** canonical_bytes (103 lines) tripped clippy::too_many_lines (pedantic/denied); the allow was on decode_canonical only. Orchestrator MISS (trusted implementer clippy claim, didn't re-run). RESOLVED inline: added scoped #[allow(clippy::too_many_lines)] to canonical_bytes; `cargo clippy -p ages-constants --all-targets -D warnings` now clean; 23/0. Judgment: inline-resolved without a fresh re-review round because the SUBSTANTIVE correctness (correspondence/byte-math/§G) was critic-VERIFIED clean and this is a gate-config one-liner, not a logic defect (speed policy: re-review reserved for logic/design MAJORs). PROCESS FIX: orchestrator will re-run clippy itself on every substrate commit, not trust the implementer claim.
- **LOW (floor-N drift):** provisional rarity_floor_n diverged from D-070 (Tectonic 32/Mind 1024/Chem 16). RESOLVED inline: aligned to D-070 ratified [512,64,64,64,64,256,512,512,512,256,256,256] + clarifying comment. (Still PROVISIONAL; T6 value-freezes.)

### M7E-GENESIS — critic acfff1fa — CLEAN ROUND
- VERIFIED: emerge_civilization SoA re-pack correct across ALL 12 n_civ-dependent arrays (8 per-(cell,civ) stride n_civ, 3 per-civ push, 1 per-pair matrix) — entry-preservation + determinism tested with DISTINCT per-entry values + full re-run assert_eq; append-at-highest (no reorder); sole n_civ mutator (workspace grep: only with_dims + emerge_civilization write n_civ); ceiling guard -> None no-panic; genesis charge SEED_SLOT-only; OD-7 neutral byte-identity (from_header(0)==with_dims) real; conserved arms byte-identical (frozen 9). clippy clean, 83/83.
- NIT: commit said "11 arrays", actually 12 (doc-only undercount). Biomass trap + home_cell seam correctly deferred to M7E-BIOMASS-GATE / M7E-CIV-EMERGENCE. No fix needed -> M7E-GENESIS confirmed done.

### M7E-BIOMASS-GATE — critic a2f8bebf — CLEAN ROUND
- VERIFIED: biomass = LIVE_SLOT(0) only (SEED=1/GENESIS_PRIMORDIAL_SLOT + DEATH=K-1 excluded); canonical_sum deterministic; get(LIVE_SLOT) total (no OOB). No other aggregate touched (civ_count/catastrophe/activity byte-identical). Sterility regression genuine across charges {0..1e6} (band-accident removed) + non-vacuous biospheric case; 3 mutation classes (sum SEED / wrong slot / include DEATH) all killed. Population conservation (ages-world all-slot sum) untouched. Dev-only testonly firewall intact (cli grep testonly empty). Gates re-run by critic (46/0, clippy clean). No findings -> M7E-BIOMASS-GATE done.

### M7E-ABIOGENESIS — critic acc60ca0 — ROUND 1: 1 MAJOR + 1 NIT (OPEN)
- VERIFIED CLEAN: paired SEED->LIVE transfer closes (seed_amount=0.5*reservoir<=reservoir, no over-draw); accumulator + 4 levers NOT in conserved arms (frozen 9); draw genuinely gates (graded ensemble 0<onsets<n); closed-form accumulate finite ceiling r̄/λ (marginal world sub-certainty); OD-7 structural neutral identity (rate=0 inert, bit-exact); growth-from-zero suppression does NOT strand extinct cells (cross-cell dispersal recolonizes ungated; next step standing>0 -> normal growth). 378 engine + 83 world + conservation + determinism green; clippy clean (critic re-ran).
- **MAJOR (too-hot gate missing):** life.rs:913-922 productivity `warmth=t/(1+t)` is monotone-increasing -> a scorching cell scores HIGH habitability_margin and WOULD nucleate, violating REQUIREMENTS L1397-1404 ("too-hot ... is sterile") + the code's own ~5 docstrings; the test `a_too_hot_or_too_irradiated_cell_never_instantiates` is MISNAMED (only tests irradiation, not too-hot). FIX: add an upper-temperature rolloff to the ABIOGENESIS habitability margin specifically (band/Gaussian-analog rational kernel; warmth peaks at an optimum, falls off above) — NOT the shared growth productivity (avoid perturbing existing Life dynamics + neutral identity); add a too-hot->no-instantiation test. OPEN.
- **NIT (draw-tag reuse):** LIFE_ABIOGENESIS tag consumed twice/cell (the new gate :1036 + the pre-existing beat :664); determinism-safe but correlated-draw smell. FIX: give the abiogenesis GATE its own purpose_tag. OPEN.
- RESOLUTION: fresh FIXER (life.rs) for both, then a fresh RE-REVIEW round (round-1 MAJOR per speed policy). M7E-ABIOGENESIS stays in_progress until re-review clean.

### M7E-ABIOGENESIS — RE-REVIEW (critic abec0fec) — CLEAN ROUND
- Both fixes verified correct: (MAJOR) abiogenesis_temp_viability Lorentzian kernel (OPT=1.4/WIDTH=0.8/hard cutoff |z|>=3) multiplies the abiogenesis margin ONLY (shared productivity/growth byte-identical); too-hot(t=50)->margin 0->no instantiation; temperate(OPT)->nucleates; rational/total; OD-7 neutral identity intact (rate=0 source=0 regardless of temp). (NIT) gate uses LIFE_ABIOGENESIS_GATE=5, beat stays tag 3 — correlated-draw smell gone. No regression (conservation/determinism/finite-ceiling/graded-onset/recolonization). 380 engine + conservation + determinism green; clippy clean. -> M7E-ABIOGENESIS DONE.

### M7E-GENESIS regression (caught at full-workspace merge gate) — FIXED
- ages-feasibility driver.rs `standing_population_matches_ledger_population_arm_sum` failed: the genesis SEED charge made standing Population 0.01, but the test compared it to PopulationArmSum.EVALUATE() (the conservation CLOSURE RESIDUAL, ~0 by design) — a stale invariant that only held at zero population. FIX (test-only, driver.rs): compare against PopulationArmSum.ARM_MAGNITUDE() (the Σ|slots| inventory reader) which genuinely equals standing_population_total. Production ledger code correct as-is. PROCESS LESSON: per-crate downstream sweeps for a genesis/state change MUST include ages-feasibility (or run the full workspace) — it was missed in M7E-GENESIS's sweep and only the merge-gate full run caught it.

### Orchestrator-applied fixes — fresh critic a7f057c5 — CLEAN ROUND
- Closes the fresh-eyes gap on the two fixes the orchestrator applied directly (not via a fresh implementer): FIX A (M7E-SCHEMA 831e42a — clippy allow on canonical_bytes + rarity_floor_n -> D-070 ratified values) verified value-only (no schema/layout change; CURRENT_SCHEMA_VERSION still 6, length 560; D-070 order exact; round-trip 23/0). FIX B (feasibility driver.rs 917db5b — test compares standing_population_total vs arm_magnitude not evaluate) verified a genuine stale-invariant fix (two Σ|slots| readers; production ledger untouched; conservation independently re-confirmed 3/0+4/0). No defects. ALL M7 done-tasks + applied fixes are now fresh-eyes critic-clean.

## M7E-COMPLEXITY — critic round 1 (W-E1, 2026-06-08)
Objective gates GREEN (build/clippy/fmt/deny; full workspace 1283 passed/0 failed, orchestrator-reconfirmed). Three fresh parallel critics (none implemented):
- **Critic C (Security/Safety): CLEAN.** No panic/NaN/unsafe/dep/data-loss/nondeterminism introduced; focal split is a verified paired transfer; no testonly leak (`cargo tree | grep testonly` empty); new Vecs sized once at genesis. `dt`-negativity note = pre-existing R1 convention, not a regression.
- **Critic B (EX-CONS conservation/determinism/numerics): FINDINGS(1 MAJOR, 1 LOW).**
  - **[MAJOR] OPEN — life.rs ~358 split + ~714 mortality move:** focal split debits `next.LIVE_SLOT` by `0.2·standing` (prev), then the later mortality move debits `step.deaths` (clamped to FULL prev standing, not post-split LIVE) → `next.LIVE_SLOT` can go NEGATIVE in a high-mortality+active-focal firing. Global Population still closes (paired) so closure check + the new test pass; global closure can't see a per-cell negative. Only when `focal_split_rate>0` (OD-7 neutral intact). FIX: re-clamp the death debit to post-split `next.LIVE_SLOT` (precedent: integrate_social_mortality_term re-clamp), or order split last + clamp against post-mortality LIVE; NEVER rescale to pass.
  - **[LOW] OPEN — life.rs ~636 test:** conservation test asserts GLOBAL closure only; cannot catch the per-cell negative. Add a per-cell `LIVE_SLOT ≥ 0` assertion under a high-mortality + active-focal regime (regression for the MAJOR).
  - CLEAN: conserved key-set byte-identical (frozen 9), draw determinism (tags 6/7 distinct), closed-form sub-step invariance (genuine 1×/4×/16× + finite-ceiling tests), OD-7 neutral byte-identity (real end-to-end test), NF-6 feed isolation (name-collision only).
- **Critic A (code+EX-BIO):** pending.

### Critic A (code-review + EX-BIO): FINDINGS(0 blockers, 0 majors-claimed, 3 minors, 2 nits)
A verified CLEAN: closed-form integration (R2), leaky accumulator dents-not-erases, OR-gate (not AND), Redox read-only, own coordinates (tags 6/7), standing-LIVE gate, OD-7 neutrality, biology (rare/thin, gravity-omission documented). A's findings:
- **[MINOR→ELEVATED] R3 is a memoryless per-step Bernoulli (`focal_split_rate > draw`), NOT an integrated soft hazard** — no `focal_hazard` accumulator, unlike R2. ORCHESTRATOR: elevated — a per-sub-step memoryless Bernoulli is NOT sub-step invariant (AC-MR-00 risk: firing prob scales with n_sub). FIX with #1 below.
- **[MINOR] "divergence" folded into the complexity threshold** (gates on `complexity >= isolation_criterion` only) — acceptable simplification; add a one-line comment it's proxied by the order-parameter crossing.
- **[MINOR] COMPLEXITY_SURPLUS_SCALE=1.0 saturates flat** in the production regime (surplus ~21 ⇒ s/(s+1)≈0.95) — calibration smell, T6-deferred; flag for T6 to pick a scale ~ typical surplus.
- **[NIT] three near-identical leaky-step wrappers** (sustained_surplus_step/complexity_hazard_step/abiogenesis_hazard_step) — could collapse to one `leaky_step(a0,λ,r̄,dt)` helper.
- **[NIT] byte-identity test re-runs same seed** (proves determinism, not equality to a stored pre-M7 baseline); the zero-field asserts carry the real OD-7 claim — tighten the comment.

### ORCHESTRATOR ADJUDICATION (cross-checked vs the code — trust the code)
- A vs B contradiction on over-debit RESOLVED in B's favor: conserve/transfer.rs:69 `from.debit(amount)` is unconditional (no over-debit guard); life.rs:714 death debit is clamped to full prev `standing`, not post-split `next.LIVE`. The MAJOR is REACHABLE when `focal_split_rate>0` + a high-mortality focal-bearing firing. CONFIRMED OPEN.
- RESOLUTION SET (one fresh fixer, root-cause; files_owned life.rs + state.rs):
  1. **[MAJOR]** re-clamp the endogenous death debit to the post-split `next.LIVE_SLOT` (precedent: integrate_social_mortality_term re-clamp), OR order the focal split after the death/birth moves and clamp against post-mortality LIVE. Conservation-correct; NEVER rescale.
  2. **[MAJOR/sub-step]** make R3 sub-step invariant (AC-MR-00): add a leaky `focal_hazard` accumulator symmetric with R2 (preferred — compounding + resolves A's MINOR-1 wording), with a 1×/4×/16× test.
  3. **[LOW]** add a per-cell `LIVE_SLOT ≥ 0` regression assertion under a high-mortality + active-focal regime (catches #1).
  4. **[MINOR]** divergence-proxy comment. 5. **[MINOR]** COMPLEXITY_SURPLUS_SCALE T6 note. 6. **[NIT]** optional `leaky_step` dedup. 7. **[NIT]** byte-identity test comment.
  Then a FRESH re-review round (round-1 MAJOR ⇒ fresh critics).

### M7E-COMPLEXITY — RE-REVIEW round 2 (fresh critics, post-fix) → CLEAN
Two fresh critics (neither saw round 1; both read the full fixed diff):
- **Re-review EX-CONS: CLEAN.** Death re-clamp verified correct+complete (per-cell LIVE_SLOT ≥0; paired closure debit==credit; re-clamped value propagated to mortality record + beat threshold; OD-7 neutral no-op; no bad interaction with abiogenesis [sterile-only, credit-only] or social-mortality [also re-clamps]). focal_hazard accumulator genuine closed-form + sub-step invariant (1×/4×/16×) + finite ceiling. Conserved key-set = frozen 9. Determinism (tags 6/7 distinct, per-coordinate). Totality OK. ONE NIT: drain==0 degenerate ceiling — PRE-EXISTING, shared with the accepted abiogenesis accumulator, NOT a regression → deferred-tracked (future ages-constants::validate()).
- **Re-review code+EX-BIO: core CLEAN; 2 LOW (provisional/doc), 0 blocking.** R2 hazard, R3 focal split, death re-clamp semantics (non-double-counting, conservation-correct), no abiogenesis regression, biology thinness preserved, tests genuine/non-vacuous, no dead code from the Bernoulli→accumulator rewrite. LOW-1: anaerobic OR-floor (2.0) trivially cleared vs production surplus (~21) ⇒ oxidant gate rarely binds (calibration smell). LOW-2: FOCAL_SLOT daughter is a demographically-inert parked stock at this milestone.

RESOLUTION (inline, doc-only, per speed policy — no third critic round since 0 round-2 MAJOR/BLOCKER):
- LOW-1 → added a T6 calibration note on COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR (raise floor / rescale surplus so the oxidant gate binds). DONE.
- LOW-2 → added a SCOPE NOTE on FOCAL_SLOT (daughter demographically inert / parked branch; downstream rungs key off complexity/focal_lineage markers, not FOCAL_SLOT population). DONE.
- NIT (drain==0) → DEFERRED-TRACKED (cross-task: ages-constants::validate() to forbid drain==0; pre-existing, also affects abiogenesis_drain). Logged in DECISIONS D-077.
Re-gate after doc edits: build ✓, clippy --workspace -D warnings ✓ (one doc_markdown backtick fix), fmt ✓, full suite (final) — see STATUS.
**M7E-COMPLEXITY round closed CLEAN. Implementer ≠ fixer ≠ all 5 critics (3 round-1 + 2 round-2), all fresh.**

---
## M7E-MIND (M7 W-E2) — CRITIC ROUND 1 (2 fresh parallel critics; implementer != critics)

**Critic A (code/architecture/determinism/conservation):** VERDICT CLEAN. All 8 invariants verified clean against the actual code (OD-7 neutral byte-identity via apply_mind_hazard early-return + distinct tags 1/2/3; AC-MR-00 closed-form mind_hazard_step mirrors focal_hazard_step; NF-1 per-type seed-addressed draws + ordered > select, no float-eq; NF-2 conserved_arm_magnitudes unchanged; PREV-read bounds-safe gate; anti-tautology rate-binding; persistence/no-regress; state wiring compiler-enforced struct-literal init + neutral_header zeroes 1e-6 levers).
- [MINOR] senses_minds.rs ~307-345 — within-tick double-route: when prev.mind_type==None, gate open, AND incumbent instantaneous mind_type() fired type X this tick, R4 can REPLACE instant-X with R4-Y (persistence guard tests prev_mind, not the same-tick `prior`). Deterministic, breaks no stated invariant; asymmetric latent surprise. -> RESOLVE per D-078 (gate R4 set on prior==None; pin with a test).
- [NIT] OD-7 accumulator assertion weak (rate==0 ⇒ source 0 regardless of guard; only mind==instant is load-bearing). -> add a non-zero-rate cell so the early-return is load-bearing.
- [NIT] naming: local `complexity` (gpp proxy, gain input) vs gate field prev.complexity (R2 order param). -> rename the gpp-proxy local for disambiguation.

**Critic B (EX-COG + EX-BIO domain):** VERDICT CLEAN. All 4 domain criteria met + demonstrated (3 reachable none-structurally-easier via MIND_SOURCE_BASE floor; Solitary low-bandwidth bias; Hive not dynamo-starved, electro purely additive L1792-1794; Diffuse parallel-OR L1795-1799; rarity 1e-6-binding L1713; drivers biologically defensible, no gravity/body-size mis-coupling).
- [MINOR] Diffuse electrochemical-OR leg (dynamo+medium, no chemo) untested at the R4-overlay level (only physical + chemo-syncytial legs exercised end-to-end). -> add a gain-level assertion (no-chemo+dynamo+medium -> gains[2] > base).
- [NIT] chemo_signalling and chemo_syncytial are the identical `complexity` expression (intentional: signalling cohort -> hive over diffuse) but undocumented coincidence. -> one-line comment.
- [NIT] reachability test asserts contains(&Type) not exclusivity. -> optional exclusivity tighten.

**DISPOSITION:** both CLEAN (no BLOCKER/MAJOR). Per SPEED POLICY (D) inline-resolve MINOR/NIT + re-gate = CLEAN; no fresh re-review round (reserved for round-1 BLOCKER/MAJOR). One batched fixer applies all of the above. Resolution of the substantive MINOR recorded as D-078.

**M7E-MIND ROUND 1 CLOSED — CLEAN.** All MINOR/NIT inline-resolved by one batched fresh fixer (D-078 fill-only guard at senses_minds.rs:812 + precedence test r4_does_not_override_same_tick_instantaneous_classification; OD-7 neutral test strengthened with a live-rate witness; Diffuse electrochemical-OR gain assertion; gpp_complexity rename + clarity comments; reachability exclusivity assertions). Independent orchestrator re-gate GREEN: fmt clean, clippy -D warnings clean, ages-engines 403 + ages-world 83 pass / 0 failed. No fresh re-review round (round-1 had no BLOCKER/MAJOR; SPEED POLICY D). M7E-MIND -> done.

---
## M7E-CIV-EMERGENCE (M7 W-E3) — CRITIC ROUND 1 (2 fresh parallel critics; implementer != critics)

**Critic A (code/architecture/determinism/conservation + OD-4 seam):** VERDICT CLEAN. All 7 invariants verified in production code: OD-7 early-return neutrality; AC-MR-00 closed-form civ_emergence_hazard_step (sound epsilon_tolerance per L98); NF-1 per-cell tag-6 seed-addressed, mid-loop n_civ<CIV_CEILING correct, NO use-after-resize (civ_emergence_hazard is per-cell len n_cells, emerge resizes only per-(cell,civ)/per-civ arrays); NF-2 no new arm; **OD-4 SEAM fully clean** — civ_home_cell genesis-init civ%n_cells in with_dims (the ONLY struct-literal ctor; all 12 cross-crate n_civ>0 paths funnel through it), all 15 call sites updated, the 3 param-threaded sites get &prev.civ_home_cell (correct: emerge appends only, 0..prev.n_civ byte-identical prev/next); hazard semantics disjoint (surplus>threshold vs Exhausted/Deficit); NF-7 totality; no dead code.
- [MINOR] civilizations.rs neutral-lever test is structurally non-distinguishing (at rate 0 source=0 ⇒ passes with or without the guard; counter-based RNG means tag-6 perturbs no other stream). -> add a load-bearing positive control (flip rate live, assert it DOES emerge), mirroring the R4 witness.
- [NIT] "no funnel" disjointness test comment overstates vs what it asserts. -> soften / add a freshly-emerged-civ-is-Dormant assertion.

**Critic B (EX-POL + EX-CONS domain):** VERDICT CLEAN. All 7 domain criteria met + tested: surplus-above-maintenance drive (plenty); density a multiplicative SECONDARY necessary cofactor (not trigger); emergence(Surplus) vs collapse(Exhausted/Deficit) provably-disjoint opposite states (no funnel); mind-bearing gate enforced; rate-bound rarity (1e-6, ceiling ~1e-4) keeps intelligence the exception; born Dormant -> existing activation machine (no bespoke code); n_civ growth non-conserved, arms byte-identical.
- [MINOR x2] surplus proxy is a STOCK-above-threshold not a FLOW; keys the SINGLE home cell not an influence-territory aggregate. BOTH sanctioned by the task's own job_to_be_done + the existing civ `Surplus` convention; at emergence time no influence territory exists yet. -> NOT code fixes; tracked CALIBRATION DEBT for T6/M7-CONSTANTS-FREEZE (D-079).
- [NIT x2] no production-rate ensemble rarity test (structurally evident from r̄/λ); no explicit transient-spike-drain test (leaky accumulator gives it structurally). -> the multi-world rarity assertion belongs to M7E-INTEGRATION (W-E5) scope.

**DISPOSITION:** both CLEAN (no BLOCKER/MAJOR). Per SPEED POLICY (D) inline-resolve the 2 actionable Critic-A test items + re-gate = CLEAN; no fresh re-review round. Critic-B MINORs -> D-079 calibration debt; Critic-B NITs -> M7E-INTEGRATION scope.

**M7E-CIV-EMERGENCE ROUND 1 CLOSED — CLEAN.** The 2 actionable Critic-A test items inline-resolved by a fresh test-only fixer: (1) OD-7 neutrality test made load-bearing with a positive-control witness (civilizations.rs:6046, mirrors R4); (2) no-funnel test comment softened to match what it asserts. Independent re-gate GREEN: fmt clean, clippy -D warnings clean, ages-engines 411 pass / 0 failed. Critic-B MINORs -> D-079 calibration debt (no code change); Critic-B NITs -> M7E-INTEGRATION scope. No fresh re-review round (round-1 had no BLOCKER/MAJOR). M7E-CIV-EMERGENCE -> done. EMERGENCE LADDER R1..R5 NOW FULLY WIRED.

---
## M7E-LEVERS (M7 W-E4) — CRITIC ROUND 1 (2 fresh parallel critics + a fresh decision panel; implementer != critics)

**Critic A (code/architecture + cross-file integrity):** NOT-CLEAN — 2 MAJOR (both honesty/framing, not the registration which it verified real). CLEAN axes confirmed: ★ frozen §5 DoF canon NOT weakened (the `!id.starts_with("emergence.")` filter excludes exactly the 16 new rows; per-owner counts + the §5 value-pinning dump intact, non-tautological); solver.rs + ac_p1_06.rs changes pure count-derivation; EmergenceField read/write exhaustive/total/pure (byte-pinned); 16 live DoFs = exactly the 16 from_header-mirrored fields; drain floors correct at the from_header boundary; the from_header non-inertness test is real (would fail for an inert lever).
- [MAJOR-A1] ledger.rs `unreachable_emergence_band_yields_empty_region_not_did_not_converge` is DEGENERATE: `solve` runs every candidate from a FIXED `initial`; the committed drain mirror is written only by from_header, never re-mirrored per candidate, so the deciding scalar reads constant 1e-2 at every node -> the drain DoF is dropped by active_levers, the sweep is empty, attainable = degenerate point [1e-2,1e-2]. The EmptyRegion verdict is real but would pass identically if the lever were fully inert -> does NOT prove lattice-unreachability (AC-P5-06/D-071 intent). -> Fix: test the EmptyRegion MECHANISM with a genuinely-varying deciding scalar (mirror the pre-existing `empty_region_ledger` ScalarSource::Activity) + correct the false "moves across the sweep" prose; the emergence-lever CENSUS-chain EmptyRegion is M7E-INTEGRATION's.
- [MAJOR-A2] "solver-actuatable" / "GENUINE solver-actuatable" prose (ledger.rs:99,1168,1187,1345 + Emergence doc block) OVERCLAIMS: the solve path cannot actuate any emergence DoF (the active-lever probe drops them all; drain-floor constraints non-binding under solve). Actuation is genuine ONLY at the from_header boundary. -> Fix: retitle to "from_header-actuatable; full solve-path lattice actuation (re-mirror per candidate) deferred to M7E-INTEGRATION".
- [MINOR-A3] `mind_band_center_is_inert_and_deliberately_unregistered` "(b)" arm is a no-cross-talk check, not inertness evidence (inertness rests on arm "(a)" + absence-from-mirror). -> reword.

**Critic B (EX-CAL):** NOT-CLEAN — 1 MAJOR (mind_band_center). CLEAN axes: non-inertness chain confirmed by inspection for all 16 (engine-reads-mirror at life.rs:1246/1446/1494, senses_minds.rs:775, civilizations.rs:664/696, state.rs:1508); zero-drain guard covers exactly the 3 leaky drains (+ focal via complexity_drain reuse), 1e-12 floor sensible; EmptyRegion-vs-band-relax framing correct; determinism/conservation pinned.
- [MAJOR-B1] `mind_band_center` excluded as "inert" is a PLANNED-but-never-wired R4 band-smoothing knob (M7-EMERGENCE-PLAN.md:298 + field doc), not vestigial; M7E-MIND shipped a hard step on isolation_criterion instead; tracked nowhere; misleading field doc/L99. -> resolve via decision panel.

**DECISION PANEL (fresh proposer/critic/judge) — mind_band_center wire-vs-descope:** VERDICT **B (DESCOPE)**, confidence ~0.85. The L1722-1726 loose-end anti-tautology floor is held by the binding per-type RATE (proven at the maximally-OPEN gate by r4_rarity_floor_holds_at_the_loose_gate_end_anti_tautology), NOT the band shape — softening an already-maximally-open gate changes nothing, so the band is not load-bearing for the requirement; wiring would re-open critic-clean determinism-sensitive code + needs a new WorldState mirror (no orphan benefit) = gold-plating. The genuine defect is the misleading doc, not the design. -> D-080: descope tracked; field-doc + L100 corrected; keep inert-exclusion + pin test. Risk bounded: if P5/T6 census can't hit the mind-class bands by rates alone, re-open the wiring then (D-080 scopes the promotion path).

**DISPOSITION:** round-1 has MAJORs -> fix + a FRESH RE-REVIEW round (SPEED POLICY D). Batched fresh fixer: (A1) honest EmptyRegion mechanism test, (A2) prose retitle, (A3) pin-test reword, (B1/D-080) descope docs. The solve-path emergence actuation + real census-chain EmptyRegion is EXPLICITLY M7E-INTEGRATION scope (D-081). No code change to the DoF registration / constraints / from_header proof (verified clean).

**M7E-LEVERS RE-REVIEW (fresh critic, did not see round 1) — CLEAN.** All round-1 MAJOR/MINOR resolutions independently verified RESOLVED, cross-checked against the open-findings ledger: A1 EmptyRegion test now uses a genuinely-varying LiveStubParam (Straddle/PerPathParityStraddle re-evaluated per candidate, solver.rs:436-437/545) yielding a non-degenerate observed interval that misses the band -> discriminates EmptyRegion vs DidNotConverge non-tautologically (the `other =>` arm panics on confusion); A2 emergence prose "from_header-actuatable" + D-081 deferral, genuine table/stub solver-actuatable claims left intact; A3 (b) arm reworded as no-cross-talk; B1 constants doc DOC-ONLY RESERVED framing (byte layout unchanged). No new defects; DoF registration / drain-floor constraints / EmergenceField / from_header non-inertness test all UNCHANGED. Independent orchestrator re-gate GREEN (feasibility 103, constants 23, full workspace green). M7E-LEVERS -> done. The solve-path emergence actuation + real census-chain EmptyRegion remain M7E-INTEGRATION scope (D-081).

---
## M7E-INTEGRATION (M7 W-E5) — CRITIC ROUND 1 (2 fresh parallel critics; implementer != critics) — CLEAN
**Critic A (code/proof validity):** CLEAN (2 NITs). Verified: the run_one/run_corpus -> *_with_constants refactor is BYTE-PURE (line-by-line diff; only delta is `*constants` vs hardcoded provisional, a no-op at provisional); all 5 standing proofs genuine/non-tautological (RAN proof 2: on>0/off=0/8); the shadowed-lever caveats benign + honest (abiogenesis suppression engages life.rs:729; mind Solitary/Hive via incumbent = accepted D-078/L100); OD-6 pins self-correcting; EmptyRegion deferral accurate (solver.rs:523 runs from fixed initial, no per-candidate re-mirror). NITs: ladder_integration.rs:266 always-true guard (harmless, load-bearing pins elsewhere); "never classifies Diffuse" wording overstated.
**Critic B (EX-BIO + EX-CONS + EX-CAL):** CLEAN. ★ OD-6 VERDICT: REAL (genuine Life-persistence bottleneck, NOT artifact). Evidence: integrate_cohort (life.rs:904-984) is a real host-pathogen + maturation-lag oscillator driven by HARDCODED consts (none levers); emergence-rate levers gate ONSET only (never enter integrate_cohort) so provably cannot lengthen persistence; alive-window measurement correct (downward hysteresis ⇒ real crash not peak artifact); longer horizon = more cycles not longer window. Microbial/Intelligence structurally persistence-bound. Positive proofs sound (graded onset, monotone rarity dial); EX-CONS clean (measurement pure, abiogenesis paired conserved transfer).
**DISPOSITION:** both CLEAN. The substantive NIT (Diffuse "never classifies" wording) fixed inline by the orchestrator (module-header + the non-inertness-test rationale now say "MEASURED at the census grid, does not classify" + cite the empirical 0/N A/B); the always-true guard left (Critic A marked optional; load-bearing OD-6 pins carry the proof). Re-gate GREEN (census 5 standing pass; clippy/build clean). No fresh re-review round (no BLOCKER/MAJOR). M7E-INTEGRATION -> done. ★ The OD-6 REAL finding triggers the pre-authorized persistence escalation -> D-082 + new task M7E-PERSISTENCE.

---
## M7E-PERSISTENCE (D-082) — CRITIC ROUND 1 (2 fresh parallel critics; implementer != critics)

**Critic A (code/schema/conservation/determinism):** VERDICT CLEAN (all 7 axes). Verified: OD-7 byte-identity (with_dims 0.0 + from_header set + neutral_header zeroed L96; neutral oracle would FAIL if zeroing missing); schema 6->7 byte-accounting (field appended at END, to_bytes/from_bytes same position, 560->568=+8=1 f64, length test RUN green, fingerprint-perturbation row added, round-trip covers it, NO golden-byte break elsewhere, draw_schema_version NOT bumped); schema-posture sound (genuinely-new OD-6-surfaced field, D-082-authorized, not a freeze violation); engine damps mortality AMPLITUDE only (pathogen/transmission/recovery/maturation untouched, threaded via CohortState at both build sites, clamp [0,1-EPS] NF-7); conservation (scales a rate feeding the existing pre-clamped paired transfer, no new arm); determinism (no new draw); feasibility DoF (17th, Owner::Life, bounds_unit [0,1], NOT a drain-floor). NIT: a duplicated byte-layout comment sentence (lib.rs ~1147).

**Critic B (EX-BIO + EX-CAL):** VERDICT CLEAN. ★ BOOM-BUST PRESERVED — swept damping 0.0->0.99, the ring stays NON-MONOTONIC at every value (a pure mortality-amplitude scalar on an untouched oscillator CANNOT flatten the ring); bio-coherent (herd-immunity/refugia case-fatality, not transmission). PERSISTENCE EFFECT real+sufficient (extinction-regime alive-window lengthens monotonically d=0.0->11/81 ... d=0.6->81/81). RARITY compatible (continuous, small damping rescues only near-floor worlds — L1713). ★ CALIBRATION-FEASIBILITY (EX-CAL): a feasible JOINT Intelligence-floor + boom-bust value PLAUSIBLY EXISTS — the two are NOT in fundamental tension (AC-P1-04 non-monotonicity holds at ALL damping since the oscillator shape is invariant; the only coupling is boom-bust DEPTH, a bounded 1-D tension the solver climbs d into). MINOR-1: the alive-window assertion is VACUOUS in the res=1000 never-extinct test world (floor+tail assertions carry the test) -> add an extinction-regime case. MINOR-2 (optional): the ring test doesn't bound DEPTH (the real over-damping failure mode; depth is P5-BOOMBUST-DEPTH's axis). INFO: D-082's "damping<1 that flattens the ring" worry is moot — the ring never flattens; DEPTH is the binding bound (note for the calibrator).

**PROCESS NOTE:** Critic B (a general-purpose agent with Edit access) transiently EDITED life.rs to run its damping sweeps, then reverted it before completing — the working tree returned to 87e087e clean (git checkout found 0 paths). Its review CONTENT is well-reasoned + consistent with Critic A and the code, so it is trusted; but a critic editing the code it reviews is a process risk — future critic briefs should forbid Edit or run experiments in a scratch copy. (Captured as a learning.)

**DISPOSITION:** both CLEAN (no BLOCKER/MAJOR). Per SPEED POLICY inline-resolve the test-strength MINORs + the NIT + re-gate = CLEAN; no fresh re-review round. Fresh fixer applies: extinction-regime alive-window case (MINOR-1, makes the OD-6 persistence-effect claim non-vacuous), optional depth bound (MINOR-2), comment dedup (NIT). ★ Critic B's calibration-feasibility green light de-risks M7-CONSTANTS-FREEZE (a joint value plausibly exists).

**M7E-PERSISTENCE ROUND 1 CLOSED — CLEAN.** The 3 test-strength/cosmetic findings inline-resolved by a fresh fixer: extinction-regime alive-window test (life.rs:2314, extinction_biosphere(4,0.05,5.0) — base goes extinct sub-horizon, raised damping STRICTLY lengthens the window: the OD-6 persistence-effect now PROVEN non-vacuously); boom-bust DEPTH guard (life.rs:2211, trough <= 0.75*peak at d=0.6); comment dedup (constants). Independent re-gate GREEN: fmt clean, clippy -D warnings clean, ages-engines 416 + ages-constants 23 / 0 failed. No fresh re-review round (no round-1 BLOCKER/MAJOR). M7E-PERSISTENCE -> done. The AC-P5-02 Intelligence floor is now MECHANICALLY reachable (calibration of the value is M7-CONSTANTS-FREEZE).

**M7-CENSUS-HARNESS — 2 DEFERRED MAJORs FIXED + FRESH RE-REVIEW (new critic, did not see round 1) — CLEAN.** Both RESOLVED: MAJOR-1 census gates last_outcome on `ages_record::keyframe_due` with args byte-identical to production (run.rs:172-176 -> emit.rs:153) ⇒ census outcome ≡ `classify_record` over the sparse stream; the equality test's `sparse_keyframe_stream` oracle re-derives via a structurally-distinct path + a points-differ test proves non-vacuity (acceptable proof, not a gap, given the pre-calibration all-Dead distribution). MAJOR-2 shared pub `thermal_extreme` is a PURE extraction (>=/<= operators unchanged; branch order swapped but disjoint since 0.6<2.2; only the unreachable FREEZING==BOILING tie flips, documented; empty/non-finite->Dead preserved); census Runaway/Snowball gates bind to it over render.map.surface_temp, no parallel threshold copy. arch: ages-record dep firewall-clean (deps only constants+world, no testonly). MINORs (smoke 256->48; final-class non-vacuity) correctly DEFERRED (T6 const-owner / degenerate-by-design pre-calibration). No new defects. Independent orchestrator full-workspace gate: 1326 passed / 0 failed (classifier refactor pure). M7-CENSUS-HARNESS -> done.

---
## M7-LEDGER-CENSUS-AXES (M7 P5) — CRITIC ROUND 1 (2 fresh parallel critics; implementer != critics) — CLEAN
**Critic A (feasibility code correctness):** CLEAN. ★ The NaN ungraded-sentinel VERIFIED CORRECT: Band::signed_residual returns +0.0 for NaN (NaN comparisons false ⇒ reads SATISFIED, never violated, no spurious EmptyRegion); Attain::observe skips NaN via is_finite guard (bounds not poisoned); the active-lever probe's to_bits comparison treats constant-NaN as equal (reader not spuriously activated — to_bits is load-bearing); ran the full 38-constraint ledger (census=None) -> Feasible (non-census solve byte-unperturbed). Mechanical census:None fallout pure (driver/solver/stubs/2 harness tests, no verdict-logic edit). Constraints correct (Center for class bands, Floor for rarity/parity; each path a DISTINCT CensusPath; exhaustive evaluate; bijective index). Append-only (5 stubs retained, no renumber; count 18+3->18+3+17 both sites). 2 MINOR doc-rot ("neutral 0.0" should be NaN at :852/:1002).
**Critic B (EX-CAL):** CLEAN. ★ AC-P5-01 SUM-FEASIBLE (achievable sum interval [0.56,1.38] contains 1.0 with margin; the 4 classes partition, bands accommodate the sum=1.0). AC-P5-02 SOUND (all 6 D-070 extremes; Floor is the SPEC one-sided shape; Intelligence upper-bounded by the Microbial band). AC-P5-03 SOUND (7 paths each own coordinate; anti-tautology test). Deferred-feed boundary SOUND (NaN distinguishes no-corpus from a fed 0%-floor failure; tracked downstream, not vacuous-forever). 2 INFO (passing_summary subset-vs-partition doc; FoundationCapability presence-floor scope).
**DISPOSITION:** both CLEAN (no BLOCKER/MAJOR). The 2 MINOR doc-rot (0.0->NaN) + the INFO passing_summary doc fixed inline by the orchestrator (comment-only). Independent re-gate: clippy/build clean; full workspace 1334 passed / 0 failed. No fresh re-review round. M7-LEDGER-CENSUS-AXES -> done. (★ Critic-A's NaN-sentinel verification + Critic-B's sum-feasibility check together confirm the census axes are correctly defined + jointly satisfiable — de-risks M7-CONSTANTS-FREEZE.)

---
## M7-CONSTANTS-FREEZE checkpoint (NON-CONVERGED) — CODE-DELIVERABLES review (fresh critic; calibration values out of scope -> D-083 panel) — CLEAN
Validate() guard (D-077/D-079, constants:852): CLEAN — rejects non-finite + <=0 on the 3 drains, names the field, does NOT floor persistence_damping; 5 load-bearing tests. solver.rs "sign-robust straddle" (1163): CLEAN — LEGITIMATE (both signs of d preserve the jointly-impossible/individually-attainable DidNotConverge geometry; the old d>0 assert would have panicked once the biosphere nucleated d<0; assertion stays meaningful). life.rs abio fixture (4205): CLEAN — the femto-residual is genuine FP pairwise-sum noise under the tight 2-cell epsilon_tolerance (focal split is a paired transfer; complexity is a non-conserved order param), zeroing downstream levers is the correct R1 isolation. census ladder rebase (142): CLEAN — sterile_reference() HARD-asserted LifeOnset=0&MindDiffuse=0, elevated() >0/>0; inversion still proven (ran 39.8s). ledger perturbation (3479): CLEAN — the calibrated 0.9 needed a distinct else-arm so the non-inertness probe isn't vacuous.
- [LOW] validate() is exposed+tested but NEVER called from a construction/load path (Header::new is infallible) -> the D-077 "fail-fast before any world is built" intent is unrealized; only the feasibility lattice drain-floor twin is active (solve-path). FOLD the construction-time wiring (make Header::new or a load path fallible + call validate()) into M7E-SENESCENCE-LEVER (touches constants/state anyway) or the M7-CONSTANTS-FREEZE re-run. TRACKED.
**DISPOSITION:** checkpoint code CLEAN. The NON-CONVERGED calibration is resolved by D-083 (2 structural fixes). M7-CONSTANTS-FREEZE stays pending (re-run after the fixes). The LOW (validate unwired) tracked into the senescence task / re-run.

---
## M7-THERMAL-THREADING (D-083 Fix B) — CRITIC ROUND 1 (1 fresh critic, scaled-to-risk wiring task) — CLEAN
Fresh critic (code + EX-EPI) VERDICT CLEAN, all 6 axes, no findings: (1) shared-verdict routing — all 3 production/census callers (census classify_keyframe :698, census Runaway/Snowball gates :804/809, cli/render.rs classify_at :125-130) route through table.census.freezing_mean/boiling_mean; NO production caller on the module consts (only test fixtures pass DFRZ/DBOIL defaults = the consts); census threads ONE source into both class + gates (agree by construction, L104). (2) byte-identity NON-tautological (the test re-derives the pre-change inline rule independently vs surface_temp_mean+module consts, compares to classify_record(.,0.6,2.2); all 4 classes + boundaries + empty/inf/NaN). (3) provisional()-source SOUND (run path uses provisional(); record header carries only constants_content_fp, re-hydration impossible; no custom-thermal-edge production path). (4) tunability genuine (mean=1.4 Dead -> Frozen@1.5 / Boiled@1.3). (5) D-070 semantics preserved (>= boiling / <= freezing operators unchanged, boiling-first tie, no &ConstantsTable dep, comment-only constants edit). (6) totality/determinism. Independent re-gate: full workspace 1341 passed / 0 failed. M7-THERMAL-THREADING -> done. Frozen/Boiled + Runaway/Snowball now VALUE-tunable for the re-calibration.

---
## M7E-SENESCENCE-LEVER (D-083 Fix A) — CRITIC ROUND 1 (2 fresh parallel critics) — CLEAN
**Critic A (code/schema/conservation):** CLEAN (all 7 axes). OD-7 byte-identity (with_dims 0.0 + from_header + neutral_header zeroed L96; oracle would fail without zeroing since provisional=0.9); schema 7->8 (568->576, appended-last, round-trip, draw/feed UNCHANGED, no stale golden); engine damps senescence ONLY (disease keeps its own factor; clamp [0,1-EPS] both build sites); conservation (pre-clamped paired transfer, no new arm); determinism (no new draw); 18th DoF bounded [0,1) not a drain. [MINOR/acceptable] validate() wired as debug_assert in cli/run.rs::validated_header (the SINGLE production header path — header_for/run/reproduce all route through it; neutral fixtures legitimately zero drains so from_header would trip the oracle; solve-path guarded by the L99 feasibility floor; D-077 intent met).
**Critic B (EX-BIO + EX-CAL):** CLEAN. BOOM-BUST PRESERVED (senescence does NOT feed the pathogen/maturation oscillator — pure amplitude scalar; the ring test .expect-panics on a flattened curve so it genuinely exercises rise-then-fall; un-flattenable L103). ★ MORTALITY EXHAUSTIVENESS CONFIRMED COMPLETE: mortality = senescence + disease_term (life.rs:1048), only 2 additive terms, NO third — with both levers the alive-window is FULLY controllable (the D-083 closure argument HOLDS; no 3rd structural knob implied by the engine math). RARITY preserved (onset draw-gates independently); BIO coherent (negligible-senescence/longevity phenotype, sign correct). 2 INFO: ring test asserts oscillator-shape invariance (correct decomposition); ★ alive-window MAGNITUDE on the real chain UNPROVEN (only unit ~3.7x tail lift at 0.9; 0.1 residual senescence at clamp ⇒ ~10x floor lift) — the L106 risk, correctly deferred to the orchestrator D-083 TRIPWIRE.
**DISPOSITION:** both CLEAN (no BLOCKER/MAJOR; 1 sanctioned MINOR + 2 INFO). No fresh re-review round. M7E-SENESCENCE-LEVER -> done. ★ NEXT: the MANDATORY D-083 TRIPWIRE — the orchestrator MEASURES the alive-window + Intelligence on the REAL 64-cell census chain; PASS -> re-run M7-CONSTANTS-FREEZE; FAIL (window<191 or Intelligence 0/N with both levers at ceiling) -> ESCALATE TO USER (no 3rd knob).

---
## M7E-SEED-RECYCLE (D-085) — CRITIC ROUND 1 (2 fresh parallel critics)
**Critic A (code/schema/★conservation):** CLEAN (all 7 axes). ★ The new DEATH->SEED move is an EXACTLY-paired transfer (single amount binding ⇒ debit==credit bit-identical, Population sum invariant); NO over-debit (recycle = clamp[0,1-EPS]*endogenous_deaths < the just-credited deaths ⇒ DEATH stays positive); fires AFTER the death move + BEFORE social_deaths/dispersal (no interleave); conservation test non-vacuous at f=0.5. OD-7 neutral (with_dims 0.0, move no-ops at 0, neutral_header zeroed, oracle pins it); schema 8->9 (576->584, symmetric, draw/feed unchanged, round-trip); determinism (no new draw); 19th DoF not a drain; cx_world ripple = legit FP-noise isolation; endogenous_deaths source sound.
**Critic B (EX-BIO + EX-CAL):** engine mechanism CLEAN but NOT-CLEAN on TEST COVERAGE. SUSTAIN SOUND (recycled next-SEED becomes the reservoir births draw from -> directly attacks births=matured.min(0)=0; per-firing-deaths the correct closed-loop source; detrital remineralization, bio-coherent). RARE: NATURALLY rarity-preserving (steady-state needs matured>=deaths with capacity-limited matured -> only high-gpp tail sustains; NO positive fraction universalizes life). BIO coherent (no minting, no resurrection, no spurious abiogenesis). EX-CAL tripwire forecast: PLAUSIBLE PASS, MEDIUM confidence (attacks the right/recruitment side vs the prior drain-side levers; but the unit 201 does NOT transfer — L106 magnitude caveat; the orchestrator's real-census tripwire is the confirm).
- [MEDIUM] the boom-bust ring test runs on quiescent_biosphere (SEED=1000) where the recycle is PROVABLY INERT (births never reservoir-clamped; f=0.5 byte-identical to f=0.0) -> the ring-preservation claim is validated in the ONE regime the lever can't affect; no bust-DEPTH guard where it BINDS. -> add a ring + depth-ratio test in the small-reservoir (extinction) regime at f=0.5 (mirror the persistence depth guard trough<=0.75*peak).
- [LOW] the extinction test proves only monotonic floor-lift, not a preserved oscillation. -> assert post-peak non-monotonicity in the extinction-regime runner.
- [INFO] over-replenishment damps bust depth at high fraction (documented in SEED_RECYCLE_FRACTION_CEILING, unenforced) — the calibrator keeps the production fraction low.
**DISPOSITION:** engine CLEAN (both critics). The MEDIUM+LOW are TEST-STRENGTH (boom-bust safety under-tested in the binding regime) — a fresh fixer adds the binding-regime ring+depth tests; inline-resolve + re-gate. IN PARALLEL the orchestrator runs the decisive D-085 real-census TRIPWIRE (the gating decision). Probe left by Critic B removed.

---
## M7-CATASTROPHE-EPISODIC (D-091/D-092) — CRITIC ROUND 1 (fresh critic) — CLEAN ★ THE EXTINCTION SAGA RESOLVES
Fresh critic VERDICT CLEAN, all axes: accessor catastrophe_open() correct+total, stored bool REMOVED, OD-7/genesis-quiescent preserved; ★ DETERMINISM NF-1 intact (NO new draw — the geology TTL decrement is a pure state op BEFORE the existing GEODEEP_LIP draw; byte-identity suite green; the flag feeds CatastropheActive->n_sub from committed state, no draw); TTL ordering correct (decrement-first then re-arm); climate/interior latch lines deleted (persistent modes read directly, recovery->false); ★ both at-risk test FLIPS HONEST + falsifiable (ladder OD-6 alive>STEPS/4 + microbial>0; cli/render dead->microbial — a re-latch fails them; doc-comments cite D-091/D-092; intel==0 tripwire retained honestly as a separate ceiling); reader sweep clean (~8 accesses -> accessor; projection mirror structs populated FROM the accessor). ★ INDEPENDENTLY REPRODUCED Microbial-final = 63/64. Orchestrator independent re-gate: full workspace 1368/0; independent census Microbial 63/64, max-alive 189/192, LifeOnset 64/64, all per-path gates fire.
**★ SAGA RESOLUTION (D-082..D-092):** the real-chain diagnosis method systematically closed EVERY population+classification constraint: D-082 disease-damping, D-083 senescence-damping + thermal-threading, D-085 seed-recycle (per-firing DEATH->SEED), D-087 detrital-leak (standing DEATH->SEED — closed the DEATH sink), D-089 focal-once (closed the FOCAL sink — POPULATION LOOP CLOSED, life sustains to 191), D-091/D-092 episodic-catastrophe (fixed the stuck-flag misclassification — CENSUS NOW REPORTS Microbial 63/64). The mechanism is COMPLETE + critic-clean. M7-CATASTROPHE-EPISODIC + the contributing population tasks (M7E-SEED-RECYCLE/DETRITAL-LEAK/FOCAL-ONCE) -> done. REMAINING: Intelligence=0 (a separate civ-emergence ceiling — likely civ_emergence_rate calibration now that life+minds sustain) + the AC-P5 band CALIBRATION (Microbial 0.98 too high; Frozen/Boiled 0) -> the M7-CONSTANTS-FREEZE re-run (now tractable — the mechanism produces the full range).

---
## M7-CLIMATE-BISTABILITY (D-097) — CRITIC ROUND 1 (fresh critic) — NOT-CLEAN (1 MAJOR + 2 LOW); reachability/stability/conservation/determinism CLEAN
Fresh critic independently REPRODUCED reachability (spread=0.6/gain=0.9 -> Dead 4/Frozen 18/Boiled 9/Microbial 33; spread=0 -> 0/0/0/64) and confirmed CLEAN: bistability/no-blow-up (net_forcing clamped >=0, equilibrium_temp bisects [0,4] then clamp_temp; finite-guarded; 5 unit tests pass), conservation NF-2 (feedback adds only to non-conserved net_forcing; no paired-arm touch), determinism NF-1 (pure fn of committed insolation; no draw; draw_schema stays v3), lever/schema (v11->v12, 608 bytes, DoF 21->22, D-096 tripwire honestly satisfied).
- **★ [MAJOR] OD-7 dormancy is FRAGILE (climate.rs ~458): the feedback triggers on per-cell PER-TICK insolation, which is NOT dormant at baseline.** Direct probe (spread=0, gain 0.0 vs 0.9, per-tick surface_temp bit-records): DIFFER on every seed, first divergence tick 1, 108/192 ticks divergent. WHY: tick 0 the climate reads prev.insolation = genesis default 0.0 (Star writes next; tick-0 prev unwritten) -> 0.0 < 1.45 cold threshold -> fires; ticks 1+ early young-star luminosity -> min per-cell insol 0.950 << 1.45 -> fires for ALL worlds. So [1.574,1.739] is the late/world-mean, NOT the early-tick per-cell value. OD-7 byte-identity holds ONLY because provisional gain=0.0; the moment M7-CONSTANTS-FREEZE raises climate_feedback_gain>0 the neutral-spread baseline climate diverges from goldens + the feedback is NON-SELECTIVE (fires on early-tick transients, not per-world luminosity). FIX: re-target the trigger to the per-world TICK-INVARIANT luminosity factor (world_lum, exactly 1.0 at spread=0 -> zero feedback at ANY gain -> robust OD-7 + truly selective on genuinely-deviated worlds), via a committed world-luminosity field written by star.rs + read by climate.rs.
- [LOW] state.rs:1885 / constants:403,1485,1629 — docs say "pure fn of committed surface_temp/temperature"; the trigger is insolation. Fix wording (moot after re-target to world_lum).
- [LOW] climate.rs:1516 — test comment says HOT band 1.85; the const is 1.78. Stale number.
RESOLUTION: re-target the feedback to the per-world world_lum deviation (fixes the MAJOR + both LOWs); then fresh re-review.

### M7-CLIMATE-BISTABILITY — ROUND-1 MAJOR FIX (orchestrator-applied; fresh re-review in flight)
The OD-7-fragility MAJOR is FIXED by re-targeting the feedback trigger from the noisy per-cell per-tick `insolation` to the committed per-world TICK-INVARIANT `world_luminosity_factor` (Star-written, EXACTLY 1.0 at luminosity_spread=0): new WorldState field (genesis-default 1.0); climate thresholds moved to the 1.0-centered band (COLD 0.9/HOT 1.1), scales retuned 40/70; bistable_feedback param + guards re-targeted; the 5 D-097 unit tests updated to world_lum semantics + pass; the 2 doc LOWs fixed. ★ ROBUST-OD-7 EMPIRICALLY CONFIRMED (the decisive fix-check): real-census spread=0/gain=0.0 -> (0,0,0,64) == spread=0/gain=0.9 -> (0,0,0,64) — GAIN-INVARIANT at spread=0 (was: 108/192 ticks divergent). CARVING preserved: spread=0.4/gain=0.9 -> Frozen 13/Boiled 5/Microbial 46; spread=0.6/gain=0.9 -> Frozen 22/Boiled 10/Microbial 30 (both tails off 0, monotone, Microbial dials). Full workspace 1378/0. Orchestrator applied the fix -> a fresh critic re-reviews (implementer != critic).

### M7-CLIMATE-BISTABILITY — ROUND-2 RE-REVIEW (fresh critic) — CLEAN ✓ (the OD-7 MAJOR resolved)
Fresh re-review VERDICT CLEAN: the re-target to world_luminosity_factor makes OD-7 ROBUST. Independently re-confirmed: spread=0 GAIN-INVARIANT (census counts identical + per-run byte-identical surface_temp at gain 0.0 vs 0.9 — the exact check the original insolation probe FAILED, 108/192 ticks divergent); CARVING preserved (spread=0.6/gain=0.9 -> Frozen+Boiled > 0, majority intact); gain=0 still the OD-7 anchor even at spread>0. Tick-invariance + same-macro-step ordering CLEAN (tick-0 reads genesis-default 1.0 = dormant, not stale 0); determinism NF-1 (no new draw, draw_schema untouched); conservation NF-2 (non-conserved scalar, forcing-only); the 5 D-097 unit tests + the doc LOWs CLEAN. M7-CLIMATE-BISTABILITY + M7-WORLD-LUMINOSITY-SPREAD -> DONE (critic-clean). The world-ensemble thermal-diversity mechanism (luminosity DRIVER + climate bistable LATCH) is COMPLETE: the AC-P5 Dead/Frozen/Boiled/Microbial bands are REACHABLE + tunable (luminosity_spread + climate_feedback_gain + the thermal edges), all OD-7-gated neutral-default.

### M7-CIV-SURPLUS-GPP (GAP A, D-094) — BUILT + full-workspace green; fresh critic in flight
The implementer agent crashed/ended without a clean report; orchestrator verified: gpp re-wire landed (home_resource_at emergence read -> prev.gpp[cell], civilizations.rs:770; collapse/trade home_resource STAYS on nutrient), schema 12->13, two promoted levers (civ_emergence_maintenance_floor 0.19 + civ_emergence_surplus_scale 0.05). ★ INTELLIGENCE NOW REACHABLE (the D-093 structural gap FIXED): the ladder OD-6 RE-ASSESS tripwire FIRED — "Intelligence became reachable (2/8) at emergence-rate levers, alive_max 186/192". 91 civilizations.rs unit tests pass (OD-7 rate=0 byte-identical, gpp-fed emergence, no-funnel distinctness, determinism). Full workspace 1378/0. PERF NOTE: the civ engine is O(n_civ^2); a raised civ_emergence_rate saturates n_civ -> ~27min/run, so the calibration MUST keep Intelligence RARE (few civs); the cranked ladder integration tests hold civ quiet (committed). Fresh critic re-reviews the re-wire (no-funnel + OD-7 + the promoted levers + schema).

### M7-CIV-SURPLUS-GPP (GAP A) — CRITIC CLEAN ✓
Fresh critic VERDICT CLEAN: (a) no-funnel intact (emergence home_resource_at -> gpp:771; collapse/trade home_resource -> nutrient:988 — distinct signals; the no-funnel test passes); (b) OD-7 rate=0 byte-identical (the rate>0 early-return suppresses the floor/scale reads); (c) 91 civ unit tests pass. Surplus math probe-verified (s=max(0,gpp-floor), gain=s/(s+scale), bounded); determinism NF-1 (read swap, no new draw, draw_schema stays v3); schema 12->13 (canonical 608->624, fingerprint/length/version tests pass); EMERGENCE_DOF_COUNT 22->24 (both Life-owned, bounded); mirrors complete. 1 NIT (stale test name -> FIXED to schema_version_is_v13_at_m7_civ_surplus_gpp) + 2 INFOs (doc overclaim: floor 0.19 is BELOW the gpp p10=0.198, so it does NOT bound rarity — civ_emergence_rate + mind gate carry rarity [a M7-CONSTANTS-FREEZE calibration nuance]; a stale DECISIONS spec note). GAP A -> DONE. ★ INTELLIGENCE NOW REACHABLE — all AC-P5 mechanisms exist + are critic-clean.

---
## WAVE M7.5/1 — M75-SPARSE-BIOSPHERE (2026-06-10)
Objective gates (orchestrator-rerun): fmt --check ✓, clippy -D warnings (edge/tellings/world/constants) ✓,
tests ✓ (edge 27 / tellings 96 / world 86 / constants 30 / harness-render 13), cargo deny ✓.
Fresh code-review critic (independent, did-not-implement) — verified all 5 risk areas:
- Reproduce invariance (NF-1/D-054): CONFIRMED CLEAN — feed_schema_version excluded from canonical_bytes
  (constants/src/lib.rs:967,985); 3->4 moves render axis only; reproduce byte-identity holds.
- Sparse emission (`*s != LineageRender::EMPTY`): CONFIRMED CLEAN/total — EMPTY iff zero displayable render
  info; orphaned focal_lineage index harmless (no reader indexes sparse list by it; it's a printed scalar).
- Reader completeness (maps/live/prose/history): CONFIRMED CLEAN — no dense/fixed-K assumptions.
- Round-trip/ordering: CLEAN — enumerate().filter() preserves ascending index; slot disambiguates.
- Gold-plating: CLEAN.
Findings: [MINOR] four stale `feed_schema_version: 3` reader test fixtures (maps.rs:265/prose.rs:340/
history.rs:440/highlight.rs:248) — RESOLVED: bumped to 4 + re-gated (tellings 96 pass). [NIT] stale plan
note "2->3" — RESOLVED: corrected to "3->4". No BLOCKER/MAJOR. CLEAN ROUND -> wave accepted.

---
## WAVE M7.5/2 — M75-CIV-CEILING (2026-06-10)
Objective gates (orchestrator-rerun): fmt --check ✓, clippy -D warnings (world/constants/engines) ✓,
tests ✓ (world 443 / constants 30 / engines 10 + harness suites), conservation + determinism harnesses ✓
(incl. full_record_is_byte_stable_across_runs @ 18.4s). cargo deny unaffected (no manifest change).
Fresh critic (independent) — COMPLETE enumeration of all 4 functional CIV_CEILING uses (def, genesis
validation state.rs:2044, grower guard 2545, civ pre-guard civilizations.rs:744): ALL pure comparison
bounds; none feeds a draw address / loop / modulo / serialized field. No stack [_;CIV_CEILING] array; civ
index is u16; standing_relations is heap Vec<u8> at n_civ^2. canonical_bytes length unchanged (u32 already
present), CURRENT_SCHEMA_VERSION=13 NOT bumped (value-only). Determinism claim SOUND (cap unreached at default
rate -> byte-identical apart from header caps value + expected content_fp move). VERDICT: CLEAN, 0 findings.
CLEAN ROUND -> wave accepted.

---
## WAVE M7.5/3a — M75-CIV-PERSISTENCE (2026-06-10)
Objective gates (orchestrator-rerun): fmt --check ✓, clippy -D warnings (engines/constants/world) ✓,
tests ✓ (engines 444 / constants 30 / world 86 + persistence probe), conservation + determinism + census
harnesses ✓ 0-fail (135s/115s/111s/98s/128s — the byte-identity proof at the neutral default).
Persistence probe evidence: NEUTRAL collapse lever 0.0 -> lifespan 1 tick (old bug preserved = byte-ident);
CIV-RICH 100.0 -> founding tick 34, no collapse through cap 80, lifespan ~46 ticks.
Fresh critic (independent) verified all 7 risk areas:
- Neutral byte-identity PROVABLY true (finite_nonneg guards the 0.0*gpp term against NaN/-0.0; x+0.0==x
  bit-exact; default 0.0 in provisional/with_dims/from_header).
- Schema append lock-step (new f64 LAST in canonical_bytes + decode_canonical, len 624->632, ver 13->14,
  at==bytes.len() guard); draw_schema_version stays 3 (no new draw, NF-1).
- OD-7 mirror (L95): from_header mirrors, with_dims defaults 0.0, collapse reads the COMMITTED mirror.
- Conservation (NF-2) unaffected (resource change only reclassifies the status BAND, no population arith).
- civ_rich() not wired as any default (provisional() still default -> AC-P5 untouched); 100*0.2=20 ∈ Stable.
Findings: [NIT] stale test name v13->v14 + [NIT] add non-zero round-trip of the new lever. BOTH RESOLVED
inline + re-gated (constants 30 pass). No BLOCKER/MAJOR/MINOR. CLEAN ROUND -> wave accepted.

---
## WAVE M7.5/3b — M75-TECH-PREREQ (2026-06-10)
Objective gates (orchestrator-rerun): fmt ✓, clippy -D warnings ✓, tests ✓ (engines 445 / constants 30 /
world 86 + tech probe), conservation + determinism + census harnesses ✓ 0-fail (neutral byte-identity).
Probe: NEUTRAL floor 1.0 -> tool_count 0 (bug); CIV-RICH floor 0.05 -> 3 tools. Manipulator MEASURED
(0.0->0, 0.59->3) -> self-satisfies, no second lever.
Fresh critic (independent) verified all 7 risk areas: neutral byte-identity (all 3 call sites read the
committed mirror; RESOURCE_FLOOR const only the NF-7 fallback); schema lock-step 14->15 (640 bytes, decode/
length/round-trip non-zero); ★ with_dims default = 1.0 NOT 0.0 (highest-risk item — correct neutral anchor);
earned-not-trivialized (negative control 0.0>=0.05 false still realizes nothing); NF-1 no new draw (draw_schema
3); NF-2 bitset write only; manipulator decision defensible+documented (L121). VERDICT: CLEAN, 0 findings.
CLEAN ROUND -> wave accepted. ★ Both flourish fixes COMPOSE: civ_rich civs emerge early + persist ~46 ticks
+ build a 3-tool kit.

---
## WAVE M7.5/4 — M75-ON-CIV-HOTLOOPS (measurement-satisfied) + M75-CLONE-COW (2026-06-10)
M75-ON-CIV-HOTLOOPS: PROFILE-gate (D-102) -> named civ loops 0.8% of tick -> NO change (gold-plating);
closed measurement-satisfied, byte-identical. Real blocker redirected to M75-CLONE-COW.
M75-CLONE-COW objective gates (orchestrator-rerun): compile ✓, fmt ✓, clippy --workspace -D warnings ✓,
tests ✓ (world 445 / science 110 / engines 86), determinism (run-twice byte-identity) + conservation
harnesses ✓ 0-fail. Perf: WorldState::clone 42ms -> 1.06ms (~40x) at saturated 64x128.
Fresh critic (independent) verified all 7 risk areas: read-old/write-new aliasing SAFE (make_mut deep-clones
before yielding &mut, count>1 at next=committed.clone; both sites read prev into owned Vec before make_mut on
next); make_mut COMPLETE (exactly 2 production sites, no get_mut/ptr_eq/unsafe); no make_mut on read path;
serialization byte-identical (Deref); PartialEq value-compare; independent-Arc genesis collect; no probe left.
Ran the cross-arena isolation witness one_cells_observations_do_not_change_anothers_arena. VERDICT: CLEAN, 0
findings. CLEAN ROUND -> wave accepted. ★ Unblocks the RECALIBRATE civ_rich census + CONT-* continuous sim.

---
## WAVE M7.5/5 — M75-TICK-BUDGET (2026-06-10)
Objective gates (orchestrator-run; implementer agent went quiet mid-verify, orchestrator completed): fmt ✓,
clippy -D warnings ✓, cli/edge/constants/world tests ✓ (after fixing a STALE ages-cli assertion supported 3->4
that M75-SPARSE-BIOSPHERE left red-latent — its gate skipped ages-cli; L125), determinism + render harnesses ✓
(reproduce byte-identity). New tests green: non-default-length reproduce byte-identical (50!=192), old-record-
fallback-192, monotonic length, zero-steps, invalid/missing --steps -> returned error.
Fresh critic (independent) verified all 7 risk areas: AC-P0-01 reproduce reads RECORDED n_steps (byte-equal at
50); n_steps NOT in canonical_bytes/constants_content_fp/reproduce_key/render_key (default run byte-identical,
key-scan parser so mid-line insert breaks no consumer); back-compat None->192; HEADER_SCHEMA_VERSION 1->2 +
feed stays 4 (right axis); --steps optional default 192, 0->header+terminal sane, invalid->returned error; the
3->4 fix is correct not masking regression; no new draw (NF-1). VERDICT: CLEAN, 0 findings. CLEAN ROUND.

---
## WAVE M7.5/6 — M75-ORBITAL-TIME (2026-06-10)
Objective gates: fmt ✓, clippy -D warnings (tellings) ✓, ages-tellings 104 ✓, ages-harness-render 4 ✓
(goldens GREEN = byte-identical, no schema change). Scope: crates/tellings only (+LEARNINGS).
Fresh critic (independent) verified: no sim/schema change (feed stays 4, nothing outside tellings); honest
D-001 derivation (per-world orbital_period/day_length, suppressed when !modeled, mapping internally
consistent); determinism/numeric stability (inf/NaN/<=0 guards, -0.00 normalized, saturating-sub lifespan,
scoped cast_precision_loss/float_cmp allows); no gold-plating (prose untouched). VERDICT: CLEAN, 1 INFO note
(the user label named only nominal-dt, not the dominant framing approximation). RESOLVED inline: label
"approx, nominal-dt" -> "approx framing, nominal-dt" at all 3 display sites + test; re-gated tellings 104 pass.
CLEAN ROUND -> wave accepted.

---
## WAVE M7.5/7 — M75-STOCHASTIC-SEAMS (2026-06-10)
Objective gates: fmt ✓, clippy -D warnings ✓, engines 447 (incl. 2 seam probes) / constants 30 / world 86 ✓,
determinism + conservation harnesses ✓ (neutral byte-identity).
Fresh critic (independent) verified all 7: neutral byte-identity (seam_active early-return BEFORE any draw_unit
-> DrawAddr stream unchanged; rng is stateless counter-hash so determinism can only break via re-keying, which
the not-issued guard + distinct tags close); seed-addressed non-colliding coords (enumerated ALL 5 live draw
sites :754/1640/1682/1843/1988 — TRADE_WAR=1/COLLAPSE=2 distinct from PROMOTION=4/EMERGENCE=6; draw_schema
stays 3, pre-reserved tag no-op); conservation (war branch no transfer / trade branch paired transfer_arm;
collapse reprieve just defers the paired displace_population — both conserve); schema 15->16 lock-step
(648 bytes, non-zero round-trip); borderline-only modulation w/ correct POST-evolve band timing; OD-7 mirror;
bounded scope (INFLUENCE/SUCCESSION reserved). VERDICT: CLEAN, 0 findings. CLEAN ROUND -> wave accepted.

## M76-SPEC-REWRITE (wave 1) — CLEAN
- Objective check (deterministic grep): AC-CIV-01..04 present + testable; AC-P5 demoted-not-deleted; NF-8 scoped; no residual "rare/most-worlds-die" language in default-mode prose (§1-§5). Surgical diff (20 lines SPEC). No code touched → build/lint/test N/A; full baseline independently green. Resolution: ACCEPTED.

## M8-TUI-BOOTSTRAP (M8.1) — review round 1 (fresh critic afa9edb) — 2026-06-12
Objective gates GREEN first (fmt/build/clippy-pedantic/cargo-deny/firewall-test). Model critic (code+security, did not implement) — NO BLOCKER/MAJOR. Findings + resolution:
- MINOR (lib.rs:88 new()): `execute!` non-atomic — Hide-failure-after-EnterAlternateScreen left the alt screen, contradicting the documented "terminal as found" contract. FIXED: error path now issues full reverse restore (LeaveAlternateScreen+Show, then disable_raw_mode).
- NIT (firewall.rs): non-vacuity EXPECTED list omitted `ages-tellings`. FIXED: added.
- NIT (firewall.rs fallback): manifest fallback parser blind to `[dependencies.x]` subtables / `[target.*.dependencies]`. RESOLVED: documented the blind spot (primary `cargo tree` path has no such gap; fallback is only the sandbox-degraded proof).
- FORWARD-HAZARD MINOR (writer()/Stdout): CrosstermBackend takes ownership of a writer; guard can't lend its Stdout. DISMISSED as not-a-defect-now; carried to M8-THREAD-SEAM acceptance + L133.
Re-gated after fixes: fmt/clippy/firewall-test all GREEN. CLEAN ROUND → accept.

## M8 WAVE 2 (THREAD-SEAM + COMPOSITOR + CHECKPOINT-SERDE) — 2026-06-12
OBJECTIVE GATES (orchestrator): default workspace build + clippy (default & --features checkpoint, pedantic) + fmt + tests (default tui/world/cli/conserve; --features checkpoint world+cli incl 184s cli suite) + DETERMINISM/CONSERVATION/GOLDEN byte-identity — ALL GREEN. Default build BYTE-UNCHANGED (cfg_attr-gated serde). En-route fixes (mechanical, orchestrator): cli `header_for` re-export; conserve `checkpoint` feature + Stock/Invariant/SpeciesId derives; cli optional `serde`; tui deps (edge/world/unicode-width) + pub-mod wiring; width.rs tests (bare-⚔ is width-1 → WAR_MARK FE0F + CJK); test-module expect_used allows.
MODEL CRITICS (fresh, parallel, none implemented):
- TUI critic (THREAD-SEAM + COMPOSITOR): **CLEAN ROUND** (no ≥MAJOR). Advisory: mirror per-line header re-parse (perf follow-up — feed_read::parse_event_line); resync comment overstated completeness → FIXED (now states the bounded-ring trade). NITs noted.
- CHECKPOINT critic: **MAJOR** — `reproduce_to_tick_via_checkpoint` had no provenance guard; a stale/foreign `.ckpt` (wrong seed/header/n_cells) would silently resume the wrong world, breaking D-124 byte-identity. Everything else verified clean (bounded-N deserialize OOM/panic-safe, epoch round-trip total, default serde-free, f64 exact). RESOLVED by a fresh fixer: CheckpointDto now carries provenance (reproduce_key+seed+n_cells), write_checkpoint takes the header, resume only on full provenance-match + tick<=target, else degrade-to-genesis; +5 regression tests (foreign/n_cells-mismatch rejected → byte-identical-to-genesis; matching accelerates). TOCTOU + epoch asymmetry also fixed. RE-REVIEW (fresh critic): **CLEAN ROUND** (authoritative record-side reconstruction, full-triple ==, total degrade, no tautology/new defect).
WAVE ACCEPTED — clean round on both halves.

## M8 WAVE 3 (LIFECYCLE-QUIT + RESIZE-DEGRADE + NARRATOR-RUST) — 2026-06-12
OBJECTIVE GATES: build/clippy-pedantic/fmt + 98 ages-tui tests GREEN (crates/tui only — no kernel touch). En-route orchestrator fixes: const `i32::from`→`as`; `format_push_string`→`writeln!`.
MODEL CRITICS (fresh, parallel):
- LIFECYCLE + RESIZE/DEGRADE critic: no ≥MAJOR. MINORs RESOLVED: T-4(4) wedged-join exit gap → added `EXIT_JOIN_TIMEOUT` + `exit_code_with_join` (+test); `clock_running`/`is_terminal` duplication → documented (accepted). NITs: screen `render` blank-banner → doc warning added; speculative unused surface → accepted (later loop wires it).
- NARRATOR critic: MAJOR — N-3a byte-identity violation (stream used live-view frames, replay used the whole-record tale). Fix 1 (fresh fixer): unified both on `emit_narration` + lossless tee + cross-mode equality test. RE-REVIEW: BLOCKER — `cap==None` hung/OOM/unstoppable (render-at-end + internally-owned handle). Fix 2 (fresh fixer): incremental prefix-stable delta-emit + external stop flag + incrementality/stoppability tests. RE-REVIEW: MAJOR — error path orphaned the kernel thread. Fix 3 (orchestrator): unconditional teardown (arm stop + drain + join) on every return + no-hang regression test. 4 review rounds, all resolved + regression-tested; byte-identity/incrementality/stoppability/teardown all green.
WAVE ACCEPTED. Follow-up opened: M8-NARRATOR-BOUNDED (O(1) per-event emitter; the delta-emit is O(record)/O(N²)).

## M8 WAVE 4 (MAP-PANE + CARDS + SIDEBAR + EVENT-LOG) — 2026-06-12
OBJECTIVE GATES: build/clippy-pedantic/fmt + 180 tui tests green. Orchestrator fixes en-route: .rev()->.last(); pedantic allows; test header fixtures completed (full schema + supported_feed_schema_version).
MODEL CRITICS (fresh, parallel):
- SIDEBAR+EVENT-LOG: no ≥MAJOR. MINOR war-flood-across-keyframe → FIXED (close open_war on tick advance + regression test). MINOR dedup over-merge (distinct civ-pairs coalesce because EventView::Beat carries NO pair identity — feed_read.rs:116) → recorded as an UPSTREAM emit gap (the fold is as fine-grained as the data allows; remedy is emitting civ-pair on the war/contact beat). NITs accepted (legend NEUTRAL key; stance-band persistence). SIDEBAR + EVENT-LOG ACCEPTED.
- MAP+CARDS: CARDS — MAJOR (G-1) sociality_tier banded on String::len() of the formatted population → FIXED (numeric thresholds on round-half-even value). MINOR format_fixed negative-zero → FIXED. CARDS ACCEPTED. MAP — **2 BLOCKERs + 3 MAJORs**: (B1) the pane blits render_maps which is the M6/P4 TERRITORY/INTENSITY map, NOT the §4 terrain/biome/digit world map; (B2) the projection is an index-split, NOT M-1a equirectangular, and the feed DTO PerCellMapRenderView carries NO per-cell centroid lat/long (M-1a unimplementable) or producer-biomass (M-3); (M) biome_band + the entire overlay module are DEAD (never composited); the index-adjacency boundary proxy yields WRONG boundaries. ROOT: a feed-schema + tellings gap, not a pane bug. RESOLUTION (D-132): MAP-PANE -> BLOCKED; opened M8-MAP-FEED (centroid+biomass on the render feed, schema bump) + M8-MAP-RENDER (M-1a terrain/biome/digit renderer in tellings::maps, report+pane share it); MAP-PANE rewires onto them. NOT ACCEPTED (stays open).
WAVE 4: CARDS + SIDEBAR + EVENT-LOG ACCEPTED (3/4); MAP-PANE re-sequenced behind 2 new prerequisite tasks.

## M8 WAVE 5 (MAP-RENDER + NONINTERACTIVE-DUMP) — 2026-06-12
OBJECTIVE GATES: build/clippy-pedantic/fmt + grid 24 / tellings 124 / tui 186 tests + determinism/conservation/golden byte-identity (grid change additive — kernel UNCHANGED). Orchestrator clippy fixes: f64::midpoint; boolean-not invert; redundant closure.
MODEL CRITIC (fresh): MAP-RENDER — **BLOCKER**: grid.centroid latitude HEMISPHERE-INVERTED (stored cos_south/cos_north = -cos θ; code used acos(cos_mid) not acos(-cos_mid); area path uses the DIFFERENCE so the sign cancels → determinism/golden didn't catch it). FIXED: acos(-cos_mid) + a strengthened test (south collar <0, north collar >0, monotone — catches the inversion a range-only check missed). MINOR misleading Band doc → fixed. MAJOR "byte-identity vacuous": render_world_map has NO live caller — the pane (map.rs:206) + report (cli/render.rs:188) + dump still call the OLD render_maps; the §4 renderer is correct but UNCONSUMED. RESOLUTION: that's the pending MAP-PANE REWIRE task by design — expanded MAP-PANE scope to rewire BOTH the pane AND the report (cli/render.rs) onto render_world_map (byte-identity becomes real) + use the tellings BIOME constants (resolve the MINOR dup). NONINTERACTIVE-DUMP: frame dump correct (compose_into->Buffer->text, byte-stable, lifecycle exit codes); narrate.py ABSENT (stale N-7 ref) → deferred task M8-NARRATE-PY (Rust narrator+dump cover the in-process need).
WAVE 5: MAP-RENDER ACCEPTED (renderer correct, BLOCKER fixed; consumption is MAP-PANE's job). NONINTERACTIVE-DUMP ACCEPTED.

## M8-MAP-PANE REWIRE — 2026-06-12
Rewired the World-tab pane + the post-run report (cli/render.rs) onto the §4 `render_world_map` (the M-1a terrain/biome/digit map), replacing the old `render_maps` territory view; composited the M-5a/M-6/M-7 overlay using `WorldMapGrid.owner_cell` → `grid.neighbors()` (TRUE geographic boundaries, not the 1-D index proxy); deleted the pane-local BIOME_THRESHOLDS/biome_band/population_digit dup (uses the tellings single source). GATES: build/clippy-pedantic/fmt + 187 tui + cli (73 incl history_report_contains_byte_identical_section4_world_map) tests green. Orchestrator fixes: usize->u32 cast allow; the byte-identity test (the implementer's "seed 7 has no civs" assumption was WRONG — default is CivRich + even short runs have nomad/digit overlay — rewrote to the load-bearing per-cell property: WHEREVER the overlay is None the pane glyph == the report §4 base glyph, non-vacuous over a real record). INTERPRETATION (recorded): R-2 byte-identity = the §4 PROJECTION (base terrain/biome/digit) is identical between live pane and report ("same M-1 projection"); the live territory overlay is a pane-only augmentation. The underlying `render_world_map` was critic-reviewed in wave 5 (hemisphere-inversion BLOCKER found+fixed); the MILESTONE AUDIT will re-verify the full §4 map vs the design doc. Geographic-boundary correctness proven by the discriminating fully-claimed-sphere test (no interior boundaries). MAP-PANE ACCEPTED — UNBLOCKS the critical path (INPUT-FOCUS).

## M8 INPUT-FOCUS + MAP-MONO-LEGEND — 2026-06-12
GATES: build/clippy-pedantic/fmt + 250 tui tests (incl an exhaustive binding-table test). Orchestrator clippy fixes: or-pattern, match_same_arms allow (documented intent), redundant closure, doc-list indent.
MODEL CRITIC (fresh, EX-TUI): NO BLOCKER/MAJOR — verified clean: binding global-set identical+disjoint+exactly-one-action (Esc structurally never Quit, K-1/K-11), two-level focus (single-pane permanently engaged, S-6(c) reclamp no-underflow), tab state preserved+restored, all view-state (G-7), M-5a mono boundary reuse, color degrade (Mono→None ramps), legend canonical order+3→1→0+byte-stable, no panic/unwrap. MINORs FIXED: legend `legend_rows==2` overflow (unreachable from regions but build_legend is pub) → truncate to region height; territory mono-safety digit-exclusivity invariant (no-boundary single-civ case is safe by digit-vs-comma not the boundary) → documented. NITs accepted (legend civ split into 2 entries; `Char('q')` matches under any modifier — harmless, global-quit intended). ACCEPTED.

## M8-PACE-CLOCK (the interactive paint/event loop) — 2026-06-12
GATES: build/clippy-pedantic/fmt + 284 tui tests (incl extracted pure step-fns). Wired launch(RunParams)->exit code + the bin (TerminalGuard + Terminal over a separate stdout handle, L133). The TUI now RUNS.
MODEL CRITIC (fresh, EX-TUI/EX-SCHED): 3 MAJORs (no BLOCKER): (1) speed ladder cosmetic (paced only a label); (2) unbounded join hangs on a wedged kernel + EXIT_JOIN_TIMEOUT dead; (3) silent channel disconnect spins forever (D-4(d) floor unreachable). Clock + scrollbar verified clean. FIXED (fresh fixer): (1) display-pace gates keyframe ADOPTION by wall-clock tick_rate_ms (injectable elapsed_ms; 30fps paint independent T-6; H-3a record byte-identical); (2) bounded_join (helper thread + recv_timeout(3s) + detach-on-timeout) folding join_clean into exit_code_with_join; (3) drain distinguishes Disconnected -> D-4(d) floor (exit 3). + single-step next-not-newest (H-5); deleted the self-recursing header_only_window (paint + the noninteractive twin — D-4 stack-overflow). 7 regression tests. RE-REVIEW (fresh critic): CLEAN ROUND on the 3 fixes (bounded join race-free, disconnect always terminates, pace gating no-deadlock, Option fix total). One INFO (below MINOR, PRE-EXISTING, out of scope): a user-quit where the kernel is wedged-but-alive (never re-reads the stop flag — near-impossible given per-step guards) could keep run_loop polling so bounded_join never runs; recorded for MILESTONE-CLOSE hardening (a bounded quit-grace). PACE-CLOCK ACCEPTED — the interactive app is live.

## M8 DATA TABS (Science/Tech/Culture/Life — V-2..V-5) — 2026-06-12
GATES: build/clippy-pedantic/fmt + 326 tui tests. Wired into paint::build_data_tab (list->map region, detail->sidebar, V-1).
MODEL CRITIC (fresh, EX-NARR/EX-REC/EX-TUI): NO BLOCKER/MAJOR — verified all 4 tabs read-only over committed aggregates with NO invented kernel facts (science relation names = after-the-fact labels from committed (band,sign,confirmation) ranks, N-9; tech ROAD = the per-civ capability bitset, a faithful realized-foundations proxy; culture/life bands renderer-side), DETERMINISTIC (knowledge Vec confirmed cell-major n_cells*n_civ, arena_index % n_civ is correct; no HashMap; feed-declared order), total/panic-free, width-safe (WAR_MARK only in free-text detail). MINORs: (1) the loop pinned the diplomacy matrix pair to (0,0) so the selected-pair detail was unreachable → FIXED (pair driven from selection as (0, 1+sel%(n_civ-1)), never the self-diagonal). (2) snapshot-only beats/trend gap (V-5 recent speciation/HGT/extinction beats, V-2/V-4 recent beats, true LIFE trend) → critic-judged MINOR + documented-deferred; opened M8-DATA-TABS-BEATS (thread the mirror window/beats — the data is available, a fidelity enhancement not a correctness bug). NIT: tech "road" bit-order reads as chronology (it's the faithful foundations-held set) — accepted. ACCEPTED.

## M8 TAB-COMPACT + REPLAY-SCRUB — 2026-06-12
GATES: build/clippy-pedantic/fmt (default + --features checkpoint) + 364 tui tests (incl K-12 re-seek byte-stability + D-124 checkpoint-acceleration byte-identity).
MODEL CRITIC (fresh, EX-TUI/EX-REC): 3 MAJORs (no BLOCKER): (1+2) data_pane_split gated on the conflated DegradeMode, wrongly dropping the DETAIL pane on a HEIGHT-driven Compact (short-but-wide) or the abbreviated-sidebar width window (sidebar survives) → blank wide sidebar. FIXED: gate on regions.sidebar.width > 0 (the detail rides the sidebar; sole source of truth) + 2 regression tests (abbreviated 65x40, short-but-wide 74x39). (3) the replay loop seam was a NO-OP STUB (Outcome::Seek swallowed; no ReplayState in LoopState) — the engine was tested but unreachable/unwired. FIXED: LoopState gained Option<ReplayState> (None=live/Some=replay); Seek drives the cursor (live = no-op, K-12 replay-only); build_frame_content renders the cursor keyframe (byte-stable D-3); a --replay <path> entry + a no-kernel run_replay path make replay mode REACHABLE. NITs: tab_bar_row reserve now uses str_width (column parity). Scrub byte-identity + checkpoint cfg-split verified CLEAN. Out-of-scope follow-up (documented): the checkpoint-accelerated prefix reconstruct (path-2, large on-disk records) is not wired into --replay (in-memory scrub used; the acceleration IS public + tested). The MILESTONE-CLOSE audit is the comprehensive fresh-eyes pass. ACCEPTED.

## M8-H2-ACCEPTANCE (the milestone acceptance) — 2026-06-12
The H-2 + claim-2 + D-4 acceptance harness. GATES: clippy-pedantic + fmt clean; tests GREEN.
- harness/render/tests/m8_acceptance.rs (6/6): H-2 byte-identity TWO ways — (a) whole-record: run_to_bytes vs a re-drive through run_to_writer_for+FeedWriter (the ONE shared projection) byte-identical (covers the lossy Keyframe payload feed_read can't invert), (b) per-line: parse EventView -> reconstruct Event -> re-frame through the REAL FeedWriter::write_event -> byte-identical to the stored line (structurally-invertible variants); non-vacuous (header-led, keyframes, terminal; 2 seeds differ; CivRich subtree). claim-2 (D-3): the §10 frame dump + every tab/pane/§4 map re-render byte-identically at a FIXED canvas; claim-3 (live frame across view states) explicitly NOT asserted.
- crates/tui/tests/feed_robustness.rs (6/6): D-4(a) malformed line skipped+counted; (b) unknown type -> EventView::Unknown; (d) truncated -> partial-record notice + EXIT_PARTIAL_RECORD; (e) header-only -> all-placeholder + empty notice; (f) empty/headerless -> returned error; schema-mismatch -> returned value. Each: no panic (returns), a bounded notice, no hang (pure/total renderers).
Orchestrator wired dev-deps (ages-edge + ages-tui to harness/render; ages-tellings [dev-dependencies] to crates/tui) — TEST-only, firewall unaffected. NOTE: the whole-record CivRich re-drive (h2_stored_record_equals_reprojected_record_whole_stream) is SLOW (~37min, two CivRich runs) — a milestone-gate-only test; the per-line + claim-2 checks are fast. ACCEPTED.
