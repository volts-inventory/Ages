# Ages — Independent Milestone Audits

---

## M3 = P1.5 (Parallel feasibility track) — Independent Audit (2026-06-05)

Auditor: fresh independent reviewer (did not build M3). Method: re-derived the P1.5 requirements
from the design docs (`docs/architecture-build-plan.md` §P1.5 ~L403-416 + ~L741-758, §5.1 item 2
~L729-739, §5 census/outcome material ~L500-536, `REQUIREMENTS.md` "Keep the full range
reachable" ~L2760-2789), then verified the current code (`crates/feasibility/src/{ledger,stubs,
driver,solver}.rs`, `harness/feasibility/tests/*`) against them. Decisions D-026/27/28/29 and
`MUTATION-M3.md` were sanity-checked against code, not taken as ground truth. `cargo test -p
ages-feasibility -p ages-harness-feasibility` was run (all green): 96 lib tests + 16 harness tests
+ doc-tests pass. Firewall verified via `cargo tree -p ages-cli -e features | grep -c testonly` = 0.

### Area 1 — Constraint-vs-DoF ledger is produced, honest, inspectable — **PASS**

- The ledger enumerates **71 DoFs** (`ledger.rs:1028` `p1_seed_dofs`; 8 substrate + 12 Star + 9
  Interior + 17 Climate + 5 Geo-deep + 10 Geo-surface + 10 Life), each a `Dof{id, owner,
  provisional_value, search_bounds, actuation}`, plus **5 stub levers** (`stubs.rs:267`). The
  per-owner counts are asserted against the §5 tables (`ledger.rs:1496+`). Constraints: 18 real-P1
  (`p1_seed_constraints`, `ledger.rs:1192`) + 5 stub = 23, each a `(deciding_scalar, band)` pair.
- The **honesty split is real and load-bearing** (`Actuation` enum, `ledger.rs:234`): only the 8
  substrate rows are `LiveTableField` (genuine `ConstantsTable` slots the solver can perturb); the
  63 engine rows are `SourceConst` (module-scope consts, NOT build-time-varyable, encoded for the
  P5 hand-off). This faithfully matches the doc's "every tunable constant is a degree of freedom"
  while NOT overclaiming that all 71 are actuatable — the split is surfaced, not hidden.
- `Ledger::dump()` (`ledger.rs:908`) renders a deterministic, inspectable artifact; AC-P1-06 harness
  (`ac_p1_06.rs`) confirms production + non-emptiness + determinism. Counts are honest (71/5/76).

### Area 2 — Feasible region demonstrated NON-EMPTY on the FULL vector, independently re-checked — **PASS**

- The solver (`solver.rs:191` `solve`) is a genuine deterministic coordinate-descent over a fixed
  lattice (`LATTICE_RESOLUTION=5`, `ITERATION_BUDGET=16`), NOT a rubber stamp. It runs the **real**
  `full_life_set()` through the **real** kernel `step_with` per candidate (`driver.rs:307`), keyed
  by a per-table-perturbation cache.
- AC-P15-01 is demonstrated on the **FULL** ledger (`full_ledger()` = `p1_seed ⧺ stubs`, 76 DoF / 23
  constraints) with a seeded biosphere, and an **INDEPENDENT evaluator** (`ac_p15_01.rs:35`,
  mirrored at `solver.rs:717`) re-realizes the assignment, re-runs the engine + readers from
  scratch, and re-checks every constraint — it does NOT trust `solve()`'s own verdict. The
  evaluator is itself proven non-vacuous: `independent_evaluator_rejects_a_deliberately_infeasible_assignment`
  (`ac_p15_01.rs:218`) drives stub levers to −50 and confirms the re-check FAILS.
- **Margin standard met**: `ac_p15_01_actuatable_late_gate_axes_clear_their_bands_with_margin`
  asserts all 5 stub axes clear strictly (not edge-touching) and the 9 closure axes sit ≪ 1e-3.
- Scrutiny of vacuity (adversarial): of the 23 constraints, several real-P1 rows ARE soft
  (reachability `AtLeast` lower-edge-0, `boom_bust` Floor(0.0), the documented un-failable
  `lip_catastrophe_rate` n1 at `ledger.rs:1213`). This is a genuine (if mild) CONCERN noted below,
  but it does not make the demonstration a sham: the **closure axes are proven non-vacuous** by an
  injected-residual test (`ledger.rs:2016`), the **stub floors are genuinely binding** (sigmoid
  lower edge 0.5; a zero-activity world sits ON the edge and fails the margin test), and
  `depletion_terminal_floor` catches negative reservoirs. The Feasible result is a moved-trajectory
  result, proven by `seeded_run_responds_to_the_p1_seed_n_sub_dof` (`driver.rs:649`).

### Area 3 — Harness distinguishes "did not converge" from "feasible region empty" — **PASS**

- The distinction is **structural** (a 3-variant `Verdict` enum, `solver.rs:131`), not a numeric
  threshold. `decide` (`solver.rs:233`) reports `EmptyRegion` iff some constraint's attainable
  interval over the whole sweep never intersects its band (a design fault — the FIRST offender), and
  EmptyRegion DOMINATES the descent. Otherwise coordinate descent yields `Feasible` or, on budget
  exhaustion with every constraint individually attainable, `DidNotConverge`.
- **Both arms are genuinely exercised** with distinct evidence: `ac_p15_02.rs` builds a synthetic
  EmptyRegion ledger (Activity required at center 1000, unreachable) → EmptyRegion; relaxing the
  band flips it to Feasible (the prescribed "add a lever" remedy). A separate synthetic ledger with
  two conflicting bands on one lever (each individually attainable) → DidNotConverge, NOT
  EmptyRegion; widening to one band reaches Feasible. The empty-vs-converge separation is real.

### Area 4 — Honest scope: real P1 engines + crude stubs + abstract late-gates; D-028/D-029 soundness — **PASS**

- Stubs are honest crude stand-ins (`stubs.rs`): every reader is a labelled abstract parametric
  scalar (`sigmoid(k·activity)`, `k·biosphere`, etc.), every id is `STUB:`-prefixed, every doc-line
  says "NOT a real engine (D-001)". They are NOT dressed up as real engines. Each contributes
  exactly one lever + one constraint on its own coordinate.
- **D-028 judgment (the inert-lever reality): SOUND and honestly surfaced.** The finding that the
  P1 engines hardcode their consts so the `ConstantsTable` reaches a run ONLY via the scheduler
  (`plan_step` → `n_sub[epoch]`), leaving 7 of 8 substrate levers inert, is exactly the kind of
  design observation P1.5 exists to expose — not a cover for an inert probe. It is NOT swept under
  the rug: `active_levers` (`solver.rs:313`) EMPIRICALLY probes liveness (perturb to both bounds,
  keep only if the scalar vector moves), so the 7 inert levers drop out self-validatingly, and the
  ONE live P1 lever (`n_sub[CatastropheActive]`) is proven to move the committed trajectory
  (`driver.rs:649`). The probe is NOT inert: the late-gate stub levers genuinely actuate the FULL
  late-gate constraint vector, which is the point of P1.5.
- **D-029 judgment (arm-balance reframe to conservation closure): FAITHFUL, not a dodge.** The
  original Σ|arms| magnitude band (≈0±1) was infeasible for any populated world because a conserved
  magnitude grows with content and no lever can move it — a genuine modeling error, not a real
  EmptyRegion. The reframe grades the per-invariant CLOSURE residual `|signed_total(final) −
  signed_total(initial)|` against a tight 0±1e-3 band (`ledger.rs:1247-1349`, `driver.rs:417`). This
  is the correct census-relevant reading of a "conservation band" (NF-2: signed totals are
  preserved; Σ|arms| is throughput). Critically it is **not a tautology**: `injected_non_closing_residual_violates_the_closure_band`
  (`ledger.rs:2016`) proves a non-closing residual FAILS the band. A non-closing run never produces
  an outcome (DriverError), so for completed runs the axis is satisfied-by-construction but still
  verified. The absolute-magnitude bands are honestly deferred to P5, not deleted (the `arm_magnitude`
  accessor is retained, `ledger.rs:651`). This is the intended P1.5 loop (probe found a fault → fix
  the design), not gaming.

### Area 5 — Determinism + non-functional reqs (NF-1, AC-P0-06 firewall, NF-2) — **PASS**

- **NF-1**: `solve`, `run_reduced`, `run_reduced_from_state` are pure functions of their inputs (no
  RNG/clock/thread); fixed lattice in pinned order; bit-identity determinism tests pass at lib AND
  harness level (`determinism.rs`, `driver.rs:486`, `solver.rs:1026`). f64 comparisons use bit-mask
  zero-sentinels, not `==`.
- **AC-P0-06 firewall HOLDS**: `crates/feasibility/Cargo.toml` `[dependencies]` use default-feature
  `ages-world` (no `testonly`); the seeding door is reached ONLY via `[dev-dependencies]`
  `ages-world/testonly` and the harness `common/mod.rs`. The LIBRARY never calls
  `seed_lineage_population` (verified by grep — only `#[cfg(test)]` / harness use it). `cargo tree
  -p ages-cli -e features | grep -c testonly` = **0** — the production binary does not gain the
  test-only seeding door.
- **NF-2** intact: closure is asserted per committed transition in the real kernel; a non-closing
  run returns `DriverError::Step` and never yields an outcome (`driver.rs:344-349`).

### Area 6 — Mutation / test strength — **PASS (with minor scrutiny notes)**

- `MUTATION-M3.md` reports 135/157 = 86.0% caught-on-viable (≥80% bar met), up from a 75.8%
  baseline, by adding 8 targeted tests that kill 16 substantive survivors. The 22 remaining
  survivors are claimed equivalent. Spot-checked 4 against the code:
  - **`<<→>>` sign-bit mask (ledger 376/622, solver 666)**: equivalence rests on `signed_residual`
    never returning `−0.0`. Verified by reading `signed_residual` (`ledger.rs:406`): satisfied paths
    return literal `0.0`, violated paths return `x − edge` where at the boundary `x − x = +0.0`
    (IEEE). The claim is correct.
  - **`&&→||` at `first_unattainable` (solver 642)**: equivalence rests on bounds being always
    both-finite-or-both-non-finite. Verified: `Attain::new` inits `(+∞,−∞)`; `observe`
    (`solver.rs:610-619`) sets both lo and hi from the same finite scalar at once. Genuinely
    equivalent.
  - **`||→&&` in `f64_to_u32` (ledger 220)**: the downstream `rounded as u32` cast already saturates
    NaN/negatives to 0, so the guard is belt-and-suspenders. Correct (and the report says the
    rationale was empirically probed).
  - **`<→<=` boundary/tie flips on min/max scans and band edges**: the measure-zero-boundary +
    tie-returns-same-extreme argument is sound for continuous-f64 scans.
  - The justifications are genuine equivalences, not rationalized real gaps. The substantive
    survivors (cache-key collapse, stall-break operands, len-guards) WERE killed with real tests.

### Area 7 — Architectural drift / security / missing NFRs — **PASS**

- `ages-feasibility` is a confirmed **leaf consumer**: grep shows no crate or harness depends on it
  (only its own manifest names it). It depends DOWN on constants/numerics/world/schedule/engine/
  engines only — no kernel-DAG perturbation.
- **No new external dependency / security surface**: deps are path-only workspace crates (D-003
  no-external-crates respected); `#![forbid(unsafe_code)]` + denies on unwrap/expect/panic/todo at
  the crate root (`lib.rs:33`). No network, no I/O, no global state.
- **No P1.5 doc requirement left without code.** The one intentional gap (greenhouse `r` + scheduler
  rΔt/CFL axes, D-027) is honestly documented in `ledger.rs:1180` as deferred — those are
  scheduler-shrink readiness axes already covered by the accepted P1 multi-rate harness, not
  census deciding scalars with a committed-state reader. This is a defensible scoping call, not a
  silent omission.

### FINDINGS (backlog — none blocking; for P5 to honor)

- **F-M3-1 (CONCERN, non-blocking):** Several real-P1 constraints are currently soft/un-failable at
  P1.5 — `lip_catastrophe_rate` (band [0,1] spans the indicator's full range; self-documented n1 at
  `ledger.rs:1213`), the reachability `AtLeast` lower-edge-0 bands, and `boom_bust_amplitude`
  Floor(0.0). These are correct per D-006 (P1.5 grades band MEMBERSHIP, not calibrated numbers), but
  they mean the real-P1 portion of the "full vector" is only weakly binding. **Backlog:** P5 must
  tighten these to sub-unit / minimum-depth bands (and feed windowed averaged rates) so a degenerate
  always-/never-fire rate or a too-shallow oscillation can actually fail. Already flagged inline; this
  audit records it so it is not lost.
- **F-M3-2 (note, non-blocking):** The boom-bust amplitude axis is graded as Floor(0.0) (any
  oscillation passes). The structural AC-P1-04 non-monotonicity property is verified elsewhere
  (P1's life harness), so this is acceptable for P1.5, but P5 should set a minimum amplitude depth.

### MILESTONE VERDICT: **GO**

P1.5 faithfully delivers what the docs require: the constraint-vs-DoF ledger is produced, honest,
and inspectable; the feasible region is demonstrated non-empty on the FULL constraint vector
(real P1 engines + crude labelled stubs + abstract late-gate stand-ins) with an independent
re-evaluation that is itself proven non-vacuous; the EmptyRegion-vs-DidNotConverge distinction is
structural and both arms are exercised; the two bold design calls (D-028 inert-lever surfacing,
D-029 closure reframe) are sound and honestly scoped, not tricks to dodge an EmptyRegion;
determinism, the AC-P0-06 firewall, and conservation hold; mutation strength clears the bar with
genuine equivalence justifications; and the crate stays a leaf with no new dependency surface. The
two findings (F-M3-1/2) are soft-band tightenings the docs already assign to the FULL P5 fit, not
P1.5 gaps — they are recorded as backlog, not blockers.

---

# M4 (P2 — Senses/Minds engine 6 + the Science data-model engine 7) — Fresh-Eyes Audit

**Auditor:** independent (did not build M4). **Date:** 2026-06-05.
**Scope:** re-derive P2 requirements from `docs/architecture-build-plan.md` (§P2 ~418-460, engine
rows 242-243, oracle harness 268, §5.1) + `REQUIREMENTS.md` ('The science — discovery and being
wrong' ~1806-1975; 'Senses and minds' mind-type ~1783-1804), then verify the code delivers.
Method: read every named file; ran `cargo test -p ages-science -p ages-harness-oracle`
(**110 science + 15 oracle + 5 trybuild compile-fail, all green**); spot-checked mutation survivors
against source. Build dir not contended.

## Area 1 — Engine 6 (Senses/Minds): PASS

- All three mind types REACHABLE, each by a distinct route, proven non-vacuously in
  `crates/engines/src/senses_minds.rs:469-529` (`mind_type`) with dedicated tests
  (`:636-751`): Solitary (default, thin medium/no chemo/dead dynamo), Hive (strict, via
  chemo+electro signalling, `:677-698`), Diffuse (four OR-ed routes: dense medium, chemical-
  syncytial, electrochemical overlap, `:700-751`). The **dead-dynamo path** is explicitly covered
  for both Hive-or-Diffuse (`:651-675`) and Diffuse (`:716-733`) — the docs' "all three reachable"
  is met and the diffuse condition is a genuine parallel-OR (REQUIREMENTS ~1795), not a stacked AND.
- Mind-`None` below the complexity floor (`:478-480`, `:620-631`) — microbial/pre-cognitive
  correctly grows no mind.
- Modality-gated senses: `sense_modalities` (`:412-450`) gates electro ONLY on dynamo-on; a missing
  modality is a permanent blind spot. Manipulator capability MAY be absent (doc 242 / REQUIREMENTS
  ~1758) — derived as a bounded proxy, allowed weak/absent.
- Conservation-safe (writes only disjoint NON-conserved descriptor SoA; never `transfer`),
  deterministic (one coordinate-addressed `DrawAddr` draw, rational maps only, no transcendentals).
  Register id 7 (D-033), no collision.

## Area 2 — Science engine 7 (the borderline-fatal piece): PASS

- **Anti-omniscience firewall is STRUCTURAL and compile-fail-checkable** (not a runtime check).
  `gate::GatedSummary` (gate.rs:151-196) has private fields, closed-enum/banded readouts only, no
  `f64`, no public ctor; `gate::observe` is the SOLE constructor. Five trybuild fixtures
  (`tests/ui/*.rs`) prove a model object naming a true value does NOT compile, incl. a `Node::Live`
  with a `true_value: f64` slot (`node_cannot_name_a_true_value.rs`). The positive side (gate is the
  sole observations writer) is also pinned. **All 5 compile-fail + 1 positive test pass.** This is
  the doc's "structural fact of the object, not a runtime check" (REQUIREMENTS ~1876) — genuinely met.
- Lossy observation gate (gate.rs:198-368): threshold/ceiling/banded/lag/sign each independently
  exercised; lossy saturation + interior banding tested; total/panic-free on empty/non-finite.
- Observed-variable channels + fixed-size joint summary (marginals + contingency grid + derived
  A⊕B + exemplar ring) in channel.rs; conserved/threshold laws recovered by the JOINT summary
  marginals miss (oracle AC-P2-02, byte-identical marginals + differing grid/derived — non-vacuous).
- Relation grammar (grammar.rs): the ONE authored content-free object; 6 forms; arity/order keyed
  per-relation-type; FORM-only (D-001), no world content.
- Fixed-capacity knowledge graph + **dependency-protected eviction** (graph.rs `is_evictable`/
  `evict_one`): a node with live descendants or an in-use published channel is ineligible; eviction
  takes the lowest-scoring eligible LEAF. Oracle AC-P2-09 assembles a real depth-4 chain and proves
  it disassembles from the TOP, foundations-last, with a non-vacuity counterexample (a plain leaf IS
  evictable). Derived-channel lifecycle (live iff producer confirmed; retract-in-one-pass) present.
- Can be WRONG under sparse data (oracle AC-P2-07): confirms a generated-but-unverifiable form; the
  engine has no ground-truth oracle. Non-vacuous (flat data confirms nothing).
- Grammar-symmetry/lattice assertion (grammar.rs:394-484, D-032): load-bearing over REAL operand-
  kind structure (not a tautology) — rotation depth recomputed from the rotated structure; a guarded
  counterexample proves the check fails on a deliberately-broken config. Oracle AC-P2-12 re-asserts.
- Discovery-order parity by the content-key tuple `(sense,phenomenon,relation-type)` (ordering.rs);
  oracle AC-P2-11 proves the frontier order EQUALS the canonical order, is input-order invariant, and
  the parity is non-vacuous (a reversed frontier is not canonical). Determinism throughout.

## Area 3 — Known-law oracle harness + the D-035 wave-composition fix: PASS

- `harness/oracle` is a genuine first-class, language-agnostic standing regression test driving the
  `ages-science` PUBLIC API standalone over three planted-law families (periodicity/threshold/
  conserved) + flat control. EVERY positive assertion is paired with a non-vacuity counterexample.
- **D-035 GENUINELY FIXED — a wave composes (depth>0) end-to-end via `step`.** The prior finding was
  the greedy search could only ever detect depth-0 periodicities. Verified fixed in two coupled
  mechanisms: (a) PROGRESS — `is_already_confirmed`/frontier exclusion (search.rs:475-497, :427+) so
  the search advances past a confirmed base instead of re-committing it; (b) GENUINE co-periodic
  scoring — `score_coperiodic` (search.rs:571-575) reads the consumer channel's JOINT phase-lock
  support (not a `-1` copy of the base), so a real wave clears `(base-occam)` on merit.
  `commit_best` publishes a phase channel from a confirmed depth-0 Periodic base (search.rs:715-724),
  and the depth-1 co-periodic consuming it commits + wires a `DependsOn` edge. Oracle test
  `ac_p2_01_the_depth_1_coperiodic_chain_assembles_onto_a_published_base` (oracle.rs:136-218) drives
  this END-TO-END through `step`: step 1 confirms+publishes the base; a later `step` feeding the
  derived phase channel COMMITS the depth-1 co-periodic and produces a `has_live_descendant`
  producer + dependency_depth==1, with a non-vacuity edge-rejection check. This is a `step`-committed
  result, not hand-built graph ops. **The fix is real, not a placeholder.**
- Honest about what is driven through `step` vs the graph API: the deep depth-4 chain in AC-P2-09 is
  explicitly framed as a graph-ops construction (eviction-ordering proof), while the depth-1 wave is
  the genuine SEARCH capability — the disclosure is accurate.

## Area 4 — AC-P2-01..12 family: PASS (with one live-scope caveat, see Area 6)

Mapped each: 01 dependency-ordered composition (oracle :62-218); 02 joint/grid/derived recovery
(:224-292); 03 flat per-step cost over 2000 ticks, frontier ≤ candidates_per_step, arena ≤ H
(:298-334); 04 structural anti-omniscience (trybuild, Area 2); 05 anti-stall passive confirmation
+ flat non-vacuity (:340-363); 06 caps respected (engine + integration tests); 07 wrong-under-sparse
(:369-403); 08 determinism/tie-break (:854-927); 09 dependency-protected eviction (:409-566); 10
recovery under a TIGHT budget, never starved (:572-686); 11 content-key ordering parity (:692-790);
12 lattice symmetry (:796-848). Spot-checked the firewall, the flat-per-step claim, the eviction, and
the sparse fallibility — all GENUINELY met and non-vacuous, none gamed.

## Area 5 — NF / determinism / honest scope: PASS

- NF-1: oracle determinism (drive-twice byte-identical, multi-step trajectory reproducible) + the
  live 8-engine smoke (`harness/determinism/tests/p2_engine_set.rs`) byte-identical on repeat AND
  across a spawned thread, non-vacuous (a node grows live; modalities evolve).
- NF-2: conservation closure — engines 6/7 touch no conserved stock (write only disjoint descriptor/
  knowledge fields, never `transfer`). `harness/conservation/tests/p2_closure.rs` proves the full
  8-engine set closes every committed transition (host `assert_closure` would error on a residual)
  AND the conserved-arm bits are byte-identical to the P1-six run (engines 6/7 moved no quantity).
- NF-3: type-level caps (constants.rs caps: H=256, depth_cap=16 so H ≫ longest-chain+margin per the
  doc constraint; arity_cap=4, candidates_per_step=32; serialized into the constants fingerprint).
- AC-P0-06 firewall intact: the production `ages run` (crates/cli/src/run.rs:125) drives ONLY
  `full_life_set` (engines 1-6 — life.rs:737-744 registers Star/Interior/Climate/GeologyDeep/
  GeologySurface/Life). Engine 7 (Science) and the science observation/testonly path are NOT reachable
  from the production binary. No production testonly leak.
- Honest scope (D-001): provisional choices labelled (gate D-006 levels, engine-6 D-028 physics
  consts, adapter D-006 windows). The D-035 fix is a genuine joint hypothesis composed on merit, not
  a placeholder.

## Area 6 — D-036 adjudication: HONEST SCOPE (not a blocking gap) — but see FINDING F-M4-1

The production `ages run` still drives `full_life_set` (engines 1-6); engines 6/7 are validated in
ISOLATION (ages-science + oracle) and INTEGRATION (the live 8-engine determinism + conservation +
caps + recovery smoke) but not in the CLI default run. **I rule this HONEST SCOPE for "P2 delivered."**
The docs mandate isolation-first phasing (§5.1: prototype/validate P2 in isolation; the full engine
CHAIN assembles over later phases — §P2 "Why here" sequences engine 7 before the social engines that
read its graph, implying chain assembly continues in P3+). M4's acceptance is the AC-P2 family (all
met) plus a live integration smoke that demonstrably runs deterministically, conserves, and respects
caps — the CAPABILITY is proven live. Advancing the CLI default to ids 1..=7 forces a golden-record
re-baseline better done once at a fuller-chain boundary than twice. Recorded as backlog
`CLI-ENGINE-SET-ADVANCE`. This is NOT a blocker.

**However**, a distinct and more substantive scope gap surfaced (see FINDING F-M4-1 below): the LIVE
engine-7 adapter never composes a wave, even though the search CAN. This is the one item I flag.

## Area 7 — Mutation / test strength: PASS

`build/MUTATION-M4.md`: 141 caught / 10 missed / 8 timeouts = **93.4% caught-on-viable (≥80% bar
MET)**, up from a 70.9% baseline via 14 tests killing 34 substantive survivors. Spot-checked 3
"justified equivalent" survivors against source and confirmed each:
- `retract_from_source` step-1 predicate flips (graph.rs:295) — MASKED by the unconditional
  `resync_channels` at graph.rs:325 which re-derives every channel state; genuinely equivalent. The
  substantive step-2 edge-drop (graph.rs:311) is a REAL kill, not rationalized.
- `generate` symmetric-dup skip `i > j` vs `i >= j` (search.rs:412) — `i == j` is `continue`d at
  search.rs:393, so the only differing case is unreachable; genuinely equivalent.
- `max_graph_depth`/`depth_walk` `> -> >=` — a min/max-scan tie class (identical maximum); the
  substantive `> -> ==` and `> -> <` collapse-to-0 flips ARE killed. Honest.
The 8 timeouts are `+= -> *=` on zero-init loop counters (`0*=1==0` → non-termination = a DETECTED
behavioral change, counted distinctly from survived) plus two `depth_walk` recursion-guard explosions.
Legitimately not-equivalent-but-detected, not gaps. The report is honest.

## Area 8 — Architectural drift / security / missing NFRs: PASS

- `ages-science` stays a clean LEAF: depends DOWN only on numerics/constants/world (foundation
  crates), NO engine crate — the §7 DAG is preserved (Cargo.toml). The kernel/world/conserve
  interfaces are not perturbed (P2-SCHEMA added only disjoint NON-conserved SoA fields + the arena
  payload types; the RelationType enum is the frozen 6-variant set).
- New dependency surface: `trybuild` is DEV-only (anti_omniscience test), no shipped-library or
  production surface. No network/LLM/unsafe (`#![forbid(unsafe_code)]`).
- No P2 requirement found with zero corresponding code, with the single caveat in F-M4-1.

## FINDINGS (backlog before milestone close)

- **F-M4-1 (CONCERN, non-blocking — open backlog task): the LIVE engine-7 adapter never composes a
  depth>0 wave.** `crates/engines/src/science.rs` `build_channels`/`raw_channel` (:284-370) builds
  ONLY `derived_source: None` (raw, depth-0) channels and never re-injects a phase channel a prior
  step's arena published back into the next step's observed-channel set. So in the LIVE engine the
  search can only ever confirm depth-0 base periodicities; the depth-1 wave composition that D-035
  exists to deliver is exercised ONLY in the oracle test (by manually feeding a derived channel).
  This is LABELLED ("All channels are RAW observed", :282/:333) and is honest at the search/oracle
  layer (the §5.1 "validate in isolation" mandate IS satisfied — the search composes via `step`), but
  it means the live science engine does not yet build layered knowledge. Recommend a backlog task
  (`ENGINE7-DERIVED-CHANNEL-REINJECTION`) to have the adapter persist/re-inject published derived
  channels so the live engine composes waves — naturally co-scheduled with `CLI-ENGINE-SET-ADVANCE`
  (D-036) since both are full-chain-assembly steps. Not a P2-acceptance blocker because the
  CAPABILITY is proven (search + oracle) and the docs scope live chain assembly to later phases.
- **F-M4-2 (NOTE, not a gap): grammar relation-type coverage vs the doc list.** REQUIREMENTS ~1879
  lists relation forms incl. "proportional or inverse", "co-periodic or phase-locked", and "causal-
  precedence". The frozen `RelationType` has 6 variants; co-periodic/phase-lock is represented via a
  `Periodic` form over a DERIVED phase channel (the clever D-032 re-keying — sound), and the
  Ordered/Symmetric convention names "causal-precedence" though no distinct `CausalPrecedence`
  variant exists yet. The grammar is content-free and extensible (additive, not a schema break) and
  the provisional set is labelled (D-006/D-001). Recommend confirming the full authored grammar basis
  is enumerated at grammar-lock/P5; no action needed for P2 acceptance.

## MILESTONE VERDICT: **GO**

P2 is complete-and-verified and faithfully delivers what the docs require. Engine 6 reaches all three
mind types incl. the dead-dynamo path; engine 7's anti-omniscience firewall is genuinely STRUCTURAL
(compile-fail-proven); the lossy gate is the sole observation writer; the grammar/search recover
periodicity/threshold/conserved law shapes (joint, not marginals), are wrong-under-sparse, bounded
flat-per-step, dependency-protected on eviction, lattice-symmetric, and content-key-ordered; and the
borderline-fatal D-035 wave-composition defect is GENUINELY fixed — a depth-1 wave composes
end-to-end through `step`, not via hand-built graph ops. Determinism, conservation closure, caps, and
the AC-P0-06 production firewall all hold live (the 8-engine smoke); mutation strength clears the bar
with honest equivalence/timeout justifications; the crate stays a leaf with no production dependency
surface. The two findings are full-chain-assembly scope items (F-M4-1 the live wave-reinjection,
F-M4-2 the grammar basis), recorded as backlog, not P2 blockers. **D-036 ruling: HONEST SCOPE.**
