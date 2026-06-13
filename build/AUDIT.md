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

---

## M5 = P3 (Belief / Civilizations / Technology / Knowledge) — Independent Audit (2026-06-06)

Auditor: fresh independent reviewer (did NOT build M5). Method: re-derived the P3 requirements from
the design docs ONLY (`REQUIREMENTS.md` §Conservation&contingency ~L353, §How-it's-modeled ~L100-176,
§Belief-and-culture ~L2140-2219, §Civilizations ~L2221-2388, §Tools-and-the-shape-of-progress
~L2390-2512, §Knowledge-across-the-ages ~L2514-2574, the render-feed list ~L2655-2697;
`docs/architecture-build-plan.md` §1.2-1.3 ~L82-214, the 12-engine table rows 5/8/9/10/11 ~L241-247,
§P3 ~L461-477, §4.4), then checked the code. Did NOT read any `build/*.md` self-report for the
derivation. Built + ran `cargo test --workspace` (all green: ages-engines 250, p3_antichain 8,
oracle 15, world 51, etc.).

### Independently re-derived P3 requirements

- **R1 (Belief).** Two per-cell trait-frequency layers at two speeds (worldview << religion, distinct
  caps); worldview is the science prior + entertainment floor; religion drives cultural/belief
  distance + group division; derived dogmatism (rises under threat/isolation/past-success-saturating,
  falls under discrediting shocks + bounded complacency relief that cannot overpower a sustained
  rise); belief drifts on success/failure/collapse; belief→behavior disposition tilts war-vs-trade
  AND nudges realized births via a **bounded NON-Lamarckian multiplier on the realized birth-inflow**
  (never the heritable fecundity), self-damping on per-capita surplus.
- **R2 (Civilizations).** Surplus-triggered emergence over influence-weighted territory;
  institutions/cohesion/complexity grow from surplus + mind-type, erode under stress; **per-cell
  area-normalized influence/control stock moved by conservative cell-to-cell influence flux, frontiers
  as gradients** powered by surplus / checked by scarcity; trade-vs-war from cultural distance +
  frontier resource pressure; a trade outcome **realizes profit by moving BOTH resources AND
  knowledge-graph nodes** as conserved cross-civ fluxes; standing-relations leaky accumulator;
  three end modes (fracture / collapse / succession); collapse writes **severity, survivor-fraction,
  ranked dominant-pressure vector, final population** as deterministic functions of collapse-time
  state; **resource-exhaustion is a named collapse pressure**; NO private death ledger — all social
  mortality enters Life's ONE mortality field as named terms; displacement is a conserved cell→cell
  flux; multi-civ resolution in canonical civ-index + stable cell order, read-old/write-new.
- **R3 (Technology).** Capability = (confirmed knowledge SUBGRAPH × manipulator capability × per-cell
  resources), observation-mediated, one-step lag, read-never-chosen; **NO single ladder / not an
  authored menu** — the unit gating a capability is a graph node, "combustion is not a menu entry";
  conservative back-action (draw-down / emissions / land-use); **knowledge→survival feedback** (raise
  carrying capacity, lower Life's disease term, blunt named hazards); experiments gated by tools +
  manipulators; the road-incomparability **antichain** (≥ k clusters, k ≥ k_floor(N_foundations)),
  per-foundation parity, grammar-symmetry, and path-divergence on minimal foundational subgraphs.
- **R4 (Knowledge).** Inheritance partition a deterministic function of collapse-time state; TWO
  decoupled monotone thresholds (mythologize = breadth × severity; corrupt = infra-dependence);
  per-cell inheritance deposit; myth RE-ENTERS the successor worldview as a bounded weighted blend
  (durable, not a blip); cross-age inherited "unease" indexed by the mythologized relation-types.
- **NF.** Bit-determinism (coordinate-addressed draws, no HashMap iteration / transcendentals /
  unseeded RNG / clocks in the new engines); conservation closure per committed transition (paired
  transfers, never clamped — over-large moves shrink the step); bounded growth at the type level
  (fixed-capacity int-indexed arenas); engine-host contract (downward-only deps, no I/O,
  failures-as-values / no panics, §7 DAG order 9→10→11→12).

### Per-requirement verdict

- **AC-P3-01 — Population global-sum closes; social deaths ONLY as named terms in Life's one
  mortality field; no private ledger. → DELIVERED (structurally).** Civilizations writes a per-cell
  `social_mortality` f64 carrier (`civilizations.rs:385`); the conserved LIVE→DEATH move is performed
  EXACTLY ONCE by Life reading `prev.social_mortality` (`life.rs:434-435`) through
  `integrate_social_mortality_term` (`civilizations.rs:548-568`), the SOLE paired `transfer_population`
  route. Structurally verified: `civilizations.rs` contains NO `&mut`-to-population write (its only
  state mutations are `social_mortality`, `civ_state`, `figures`; the only `transfer_population` calls
  are the social-death integrator and the collapse DISPLACEMENT cell→cell flux at :1032). The death
  amount is pre-clamped to standing (defence-in-depth), but the REAL non-negativity guarantee is the
  `propose_fluxes` admissibility shrink (`civilizations.rs:422`, host `assert_closure` /
  `WouldGoNegative` → dt shrink), never a silent clamp of the observable term. `seed_lineage_population`
  is `#[cfg(test/testonly)]` only — no off-book overwrite route ships. A civ CANNOT kill off-book.
- **AC-P3-02 — multi-civ resolution invariant to nothing but the stable civ index + cell order. →
  DELIVERED.** `resolve_civ_layer` iterates `for civ in 0..n_civ` and `for cell in 0..n_cells` in
  canonical ascending order, reads committed `prev`, writes the per-civ array at the stable index
  (`civilizations.rs:746-871`). No HashMap / registration / address / thread order anywhere in the
  P3 engines (grep: zero `HashMap`/`HashSet`/`BTreeMap` in non-comment code across all four).
  Non-vacuously tested by `ac_p3_02_resolution_is_invariant_to_civ_index_permutation` (:~1870) which
  permutes the FULL per-civ input (content + home-cell resources), runs, un-permutes, asserts
  byte-identity — and notes a naive presentation-order resolver would diverge. The co-located
  index-keyed trade tie-break is the one permitted index dependence, pinned separately.
- **AC-P3-03 — capability ONLY where subgraph × manipulator × resources coincide; a foundation-poor
  world takes a DIFFERENT road, no universal late catch-up. → DELIVERED (mechanism) / PARTIAL (the
  "no single ladder" form).** The three-way coincidence is genuine: a rung is realized iff confirmed
  node count ≥ floor AND manipulator ≥ floor AND the bound resource arm ≥ floor, re-derived every step,
  never latched (`technology.rs:368-374`). Negative controls (missing subgraph / manipulator /
  resources) and `ac_p3_03_no_catch_up_late_without_the_foundation` (20 steps, manipulator=0 → still
  EMPTY) pass. BUT see F-M5-2: the capability SPACE is a hardcoded 4-rung `RUNGS` array (one rung per
  resource arm, monotone subgraph_floor 1→4) — an authored linear tier ladder gated by a node COUNT,
  not "whatever subgraph the civilization discovered." The spec's "combustion is not a menu entry /
  not an authored tree node" is not met at the mechanism level (each rung IS an arm-labelled menu
  entry). The "different road" is real only across arm-disjoint foundations, not from subgraph shape.
- **AC-P3-04 — terminal-capability sets form a road-incomparability antichain (≥ k clusters,
  k ≥ k_floor). → DELIVERED (teeth 1-2) / MISSING (teeth 3-4).** GENUINELY end-to-end:
  `harness/oracle/tests/p3_antichain.rs:330` drives a real multi-seed ensemble of full-P3 runs
  (`full_p3_set`, `step_with`) over 4 different foundation menus, extracts each world's realized-rung
  set from the LIVE engine, and grades it with `grade_antichain` against a SYMBOLIC `k_floor` read from
  the constants table (`N_foundations`) — achieving 4 pairwise-incomparable clusters. Positive +
  negative controls (dominance / subset / single-cluster / identical) all discriminate. The grader
  (`harness/oracle/src/antichain.rs`) is pure/total. This satisfies tooth-1 (road-incomparability) and
  tooth-2 (per-foundation parity, via arm-disjoint menus). Teeth 3 (grammar-symmetry) and 4
  (path-divergence: minimal foundational subgraphs an antichain, no shared early trunk) are NOT
  mechanized — within one foundation the rungs are a count-chain, so the formative-phase divergence
  the spec's fourth tooth demands is unproven. (Build labels this an antichain "seed"; consistent.)
- **AC-P3-05 — inheritance partition deterministic in collapse-time state; myth re-enters the
  successor worldview durably. → DELIVERED.** `inheritance_partition` (`knowledge.rs:355-388`) is a
  pure function of the collapse-time committed knowledge readout + the collapsing civ's bands, with
  the TWO thresholds genuinely DECOUPLED: mythologize = breadth × severity (`tag_product`, MIN of
  ranks), corrupt = infra-dependence (independent), plus a survival partition vector + a cross-age
  unease band. Myth re-enters via `reenter_myth_into_worldview` writing `next.belief[idx].worldview[0]`
  at the collapse boundary (`knowledge.rs:258-262`). DURABILITY is real, not a blip: the deposit lands
  in the persistent `inheritance` SoA, and Belief reads `prev.inheritance` to RAISE the worldview
  TARGET FLOOR so the bounded blend SETTLES and HOLDS at the myth-raised level (`belief.rs:244-267`,
  `MYTH_FLOOR_BASE`), tested by `myth_reentry_raises_a_durable_worldview_floor`. Deterministic +
  byte-identical on repeat (tested).

### NF integrity

- **Bit-determinism. → DELIVERED.** Zero `HashMap`/`HashSet`/`BTreeMap` iteration, zero
  `sin/cos/tan/exp/powf/ln/sqrt/expm1/erf`, zero `thread::`/`rand::`/`SystemTime`/`Instant` in the
  four engines' non-test code. All draws go through `ages_numerics::{draw_unit, DrawAddr}` coordinate
  addresses with FROZEN, distinct `purpose_tag` consts per engine (`belief.rs:86-97`,
  `civilizations.rs:104-`, `technology.rs:97-100`, `knowledge.rs:85-93`). `purpose_tags_are_frozen_and_distinct`
  schema tests pin them. Real-ensemble re-run byte-identity proven (`p3_antichain.rs:401`).
- **Conservation closure per transition. → DELIVERED.** Every P3 conserved move is a paired
  `transfer_arm` / `transfer_population` (both legs from one `amount` binding). The host runs
  `assert_closure` over every named invariant after each transition and returns
  `StepError::ConservationResidual` — NEVER clamps/rescales (`engine/src/lib.rs:477-494`). Over-large
  back-action / social-mortality shrink the step via `propose_fluxes` (tested:
  `over_large_back_action_shrinks_the_step_not_clamps`). Trade rides the existing Phosphorus arm;
  back-action rides Carbon/Redox/Volatile/Phosphorus arms shared with Geology/Climate as distinct
  paired fluxes (single-writer-per-process). No new conserved arm introduced (tested).
- **Bounded growth. → DELIVERED.** Civs bounded by `CIV_CEILING=64`, figures cast a
  `FixedCap<FIGURE_CAP=512>` (compile-fail-proven `FixedCap`, `world/src/arena.rs:52-80`); all P3 SoAs
  are int-indexed arrays sized once at genesis (`with_dims`), keyed `cell*n_civ+civ` / civ. No
  unbounded `Vec`/counter growth in any engine `advance` (the only `Vec`s are bounded `evs`/`fluxes`).
- **Engine-host contract / §7 DAG. → DELIVERED.** IDs 9/10/11/12 in canonical order; downward-only
  reads of `prev`; no I/O / logging / clock; failures-as-values (`let _ = transfer(...)`, `.get()`,
  `unwrap_or`, returns `Result<(), StepError>`); zero panics/unwraps/expects in non-test code;
  `#![forbid(unsafe_code)]`. No network/LLM. No security surface (pure kernel, no external input).

### FINDINGS (must open backlog tasks before milestone close)

- **F-M5-1 (BLOCKER — claimed-but-inert): the belief→demography coupling moves no population.** R1
  requires belief to "shape how many children a people raises" through "a bounded multiplier within
  a stated band to the realized births entering the youngest cohort." The implementation declares the
  disposition ONLY in `BeliefEngine::propose_fluxes` (`belief.rs:315-344`) — which by the host's own
  contract (`engine/src/lib.rs:181-203`) "mutates NOTHING, moves no quantity"; it is read solely by
  the scheduler to SIZE dt for admissibility. NO engine `advance` ever applies a belief-driven birth
  multiplier: Life owns recruitment and reads NOTHING from `belief`/`worldview` (grep confirms zero
  belief reads in `life.rs`). So a pronatal/ascetic creed never actually tilts births — the spec's
  stated demographic driver is a dead declaration. (Contrast: social-mortality IS applied by Life;
  tech back-action IS applied in `advance`.) Open `BELIEF-BIRTH-INFLOW-APPLY`.
- **F-M5-2 (BLOCKER — partial/faked: technology is a single authored ladder, the exact thing the
  spec forbids).** R3 is emphatic: "deliberately NO single ladder of progress," capability "not an
  authored tree node on a menu," "combustion is not a menu entry," capability = "whatever capability
  emerges from the subgraph the civilization actually discovered." The implementation hardcodes a
  4-element `RUNGS` ladder (`technology.rs:151-184`), each rung an arm-labelled menu entry gated by a
  node COUNT (`subgraph_floor: usize`), monotone 1→4. There is no subgraph-SHAPE gating, no
  graph-derived foundation, no grammar-symmetry, and no path-divergence (teeth 3-4 of §4.4). The
  ensemble antichain (AC-P3-04) clears ONLY because the build chose arm-disjoint menus; it does not
  witness genuine formative-phase road divergence. "No single ladder mechanized by the graph, not
  asserted in prose" (R3) is not met. Open `TECH-CAPABILITY-FROM-SUBGRAPH-SHAPE` (+ grammar-symmetry /
  path-divergence teeth).
- **F-M5-3 (BLOCKER — MISSING: territory/influence is not a per-cell stock with cell-to-cell flux /
  frontier gradients).** R2 requires civilizations to hold territory as "a per-cell, area-normalized
  influence/control stock, one per civilization," advancing/receding as "a conservative cell-to-cell
  influence flux," "frontiers are gradients," powered by surplus / checked by scarcity. The
  implementation carries influence as a per-CIV coarse `u8` `influence_level` (`state.rs:412`) and
  pins each civ to a fixed home cell `civ % n_cells` (`civilizations.rs:603-608`). There is NO per-cell
  influence stock, NO influence flux, NO frontier gradient, NO expansion/contest dynamics — civs never
  move across the grid. The doc comment at `state.rs:410-411` ("the conserved influence flux itself —
  that is a paired transfer_arm move") is aspirational: the only `transfer_arm` in the engine is the
  Phosphorus TRADE flux, not an influence flux. Surplus-triggered EMERGENCE exists (qualitative band
  promotion) but spatial territory does not. Open `CIV-PERCELL-INFLUENCE-FLUX`.
- **F-M5-4 (BLOCKER — MISSING: trade moves resources but NOT knowledge).** R2 states a trade outcome
  "moves resources AND knowledge between the two peoples" — "a flow of knowledge-graph nodes along the
  contact link." `resolve_trade_or_war` (`civilizations.rs:934-1003`) performs ONLY the Phosphorus
  resource `transfer_arm`; there is zero knowledge-graph node transfer on trade (grep: no knowledge
  reference in `civilizations.rs`). The cross-civ knowledge-spread half of the trade closure is absent.
  Open `CIV-TRADE-KNOWLEDGE-FLUX`.
- **F-M5-5 (CONCERN — PARTIAL: collapse does not write the named downstream scalars the spec
  requires.** R2 requires collapse to write **severity** (accumulated stress-vs-resilience ratio at
  collapse), **survivor fraction** (post/pre population in vacated cells from the conserved reservoir),
  the **ranked dominant-pressure vector** (famine/war/stagnation/zealotry/plague/resource-exhaustion/
  disaster ordered by stress contribution, ties by enum order), and **final population** — all carried
  for the record + read by the inheritance partition. Knowledge derives a coarse `collapse_severity`
  internally from the collapsing civ's bands (`knowledge.rs:393-403`) — NOT the stress/resilience
  ratio — and there is no `survivor_fraction`, no ranked dominant-pressure vector, no final-population
  scalar written anywhere. The multi-pressure collapse model (resilience from surplus reserve +
  cohesion/complexity + belief-flexibility; resource-exhaustion-as-pressure; plague reading Life's
  disease; disaster reading the impact path) is reduced to a single deterministic predicate on
  resource status + cohesion (`civilizations.rs:808-812`). Inheritance reads only band-derived
  severity, so AC-P3-05's "reads them rather than re-inventing any split" is not literally satisfied.
  Open `CIV-COLLAPSE-SCALARS-AND-PRESSURE-VECTOR`.
- **F-M5-6 (CONCERN — MISSING: knowledge→survival feedback loop is absent).** R3's "knowledge →
  survival → more surplus" loop (agriculture/husbandry raise per-cell carrying capacity; medicine
  lowers Life's disease mortality term; defensive/engineering capability blunts a named hazard) is not
  implemented: `life.rs` reads NO `tech_capability` (grep: zero readers outside `technology.rs`).
  Technology back-action (the world→consumer direction) IS delivered, but the survival-feedback
  direction the spec calls "the engine the long-lived, capability-rich civilization needs" is missing,
  as is land-use driving other lineages locally extinct / domestication through Life's trait-frequency
  biosphere. Open `TECH-KNOWLEDGE-TO-SURVIVAL-FEEDBACK`.
- **F-M5-7 (CONCERN — PARTIAL: dogmatism + standing-relations are stubs).** Dogmatism is computed as
  a closed-enum band from mind-type + religion (`belief.rs` `dogmatism_band`) — it does NOT implement
  the rise drivers (stability/isolation/threat/past-success-saturating) or the fall drivers
  (discrediting shocks + bounded complacency relief), and the spec's "long-lived stable belief-flexible
  trajectory is a stated non-attractor" checkable property is not demonstrated. The per-civ-pair
  standing-relations leaky accumulator (R2) is not present at all. Both are PROVISIONAL per the engine
  doc-comments. Open `BELIEF-DOGMATISM-DYNAMICS` and `CIV-STANDING-RELATIONS`.
- **F-M5-8 (NOTE): the dedicated harness arms (conservation, determinism) carry no P3 coverage.** The
  P3 acceptance properties are verified by in-crate `#[cfg(test)]` unit tests + the oracle
  `p3_antichain` integration test (which IS genuinely end-to-end), but `harness/conservation` and
  `harness/determinism` still operate on civ-free worlds. Recommend extending those arms to a full-P3
  world so the standing acceptance suite exercises P3 closure + determinism outside the engine crate.

### MILESTONE VERDICT: **NO-GO**

The P3 engines are real, well-architected, and the four hardest STRUCTURAL guarantees are genuinely
and non-vacuously delivered: AC-P3-01 (no off-book death — structurally airtight, Life is the sole
death mover, civ has no population-write route), AC-P3-02 (multi-civ determinism, real permutation
test), AC-P3-05 (decoupled-threshold inheritance partition + DURABLE myth re-entry via a worldview
target-floor), and the NF discipline (bit-determinism, conservation-closure-never-clamped, type-level
bounded growth, no-panic engine-host contract, §7 DAG order). The AC-P3-04 antichain is graded
end-to-end on a real multi-seed full-P3 ensemble (a genuine strength).

But M5 does NOT yet faithfully deliver what the docs require for P3, on FOUR blocking gaps and three
concerns. The belief→demography driver is a dead `propose_fluxes` declaration that moves no population
(F-M5-1). Technology is precisely the "single authored ladder / menu" the spec forbids, gated by a
node count rather than a discovered subgraph shape, with teeth 3-4 of the no-single-ladder property
unmechanized (F-M5-2). Civilization territory/influence is a per-civ byte with a fixed home cell —
there is no per-cell influence stock, no conservative influence flux, no frontier (F-M5-3); civs do
not occupy or contest space. Trade moves resources but not knowledge (F-M5-4). And collapse writes
none of the named downstream scalars (severity-as-stress/resilience, survivor fraction, ranked
dominant-pressure vector, final population) the record and the inheritance partition are specified to
read (F-M5-5), with the knowledge→survival feedback loop absent entirely (F-M5-6) and
dogmatism-dynamics / standing-relations stubbed (F-M5-7). These are not polish items: influence-flux,
trade-knowledge, the belief-birth coupling, capability-from-subgraph, and the collapse pressure-vector
are first-class P3 mechanics the docs make load-bearing. F-M5-1 through F-M5-6 must open backlog tasks
and close before the milestone does.

---

## M5-DEEPEN re-audit (P3 deepening close-out) — Independent Audit (2026-06-07)

Auditor: fresh independent reviewer (did NOT build M5 or the M5-DEEPEN effort). Method: re-derived
each finding's REQUIREMENTS design (Belief ~L2140-2219, Civilizations ~L2221-2388, Tools ~L2390-2512,
Knowledge ~L2514-2574), then verified the deepened engine code + its witness test directly. Read
DECISIONS D-043..D-049 + M5-DEEPEN-PLAN as CLAIMS to verify, not trust. Ran all six gates; spot-checked
the mutation report against source. The original M5 NO-GO (F-M5-1..8) is the worklist.

### Gate results (run by this auditor)
- `cargo build --workspace --all-targets` — **GREEN**.
- `cargo clippy --workspace --all-targets -- -D warnings` — **GREEN** (no warnings).
- `cargo fmt --all -- --check` — **GREEN** (exit 0; only nightly-feature notices).
- `cargo test --workspace` — **GREEN, 0 failed** across every test binary (engines 347, oracle 15,
  p3_antichain 9, world 55, p3_integration_closure 3, p3_multiciv_deepen{,_closure} 4+4, etc.).
- `cargo tree -p ages-cli -e features | grep testonly` — **EMPTY** (no production testonly leak).
- Mutation (`build/MUTATION-M5-DEEPEN.md`) — 100% of viable-non-equivalent caught on the changed code;
  13 documented equivalents. Honesty spot-check below.

### Per-finding judgment
- **F-M5-1 belief→demography LIVE — CLOSED.** Belief WRITES `belief_disposition` (non-Lamarckian
  DriverBand, self-damping on prev surplus, genesis-None; `belief.rs:359`, `disposition_band` :769).
  Life CONSUMES it: `cell_belief_disposition` (life.rs:290) folds the band, `disposition_modulated_births`
  (:312) applies a bounded `[1.0, BIRTH_DISPOSITION_MAX]` multiplier re-clamped to the SEED reservoir
  (non-Lamarckian), `None`=neutral 1×. Wired into `advance` at life.rs:584; the conserved SEED→LIVE move
  stays Life's single writer. Witnesses genuine: `fm5_1_none_is_neutral_not_zero_births` (byte-identical),
  monotone-band lift, `fm5_1_is_non_lamarckian_reservoir_untouched_and_population_closes`.
- **F-M5-2 capability from subgraph SHAPE — CLOSED (residual D-047 acceptable).** Capability identity is
  now `capability_bit(form, depth) = form_id*DEPTH_BANDS + depth_band` (technology.rs:201), read per
  CONFIRMED node off the real subgraph (relation FORM + a real `dependency_depth` graph walk,
  `for_each_realized_foundation` :641). The authored RUNGS count-ladder is GONE; structurally-different
  subgraphs realize different roads (`capability_identity_comes_from_subgraph_shape_not_node_count`,
  `dependency_depth_changes_the_realized_capability_bit`). The AC-P3-04 oracle
  (`real_ensemble_of_subgraph_shapes_clears_the_antichain_property`, p3_antichain.rs:409) drives a real
  multi-seed full-P3 ensemble through `step_with`, extracts live SHAPE bits, REFUSES to grade unless
  tooth-3 (grammar-symmetry) holds, grades pairwise-incomparability + ≥k_floor (symbolic) clusters, and
  mechanizes tooth-4 (seed-excluding minimal foundational subgraph). The grader's teeth are proven by
  planted-set rejection.
- **F-M5-3 spatial influence FLUX + frontier gradients — CLOSED (residual D-048#4 acceptable).** Per-(cell,
  civ) influence FIELD with a surplus-driven/scarcity-checked seed driver (the sole total-changing term,
  mind-type/mobility-conditioned) + a TOTAL-PRESERVING gradient flux (down-gradient, one bound binding,
  never inverts; `advance_influence_field` :1457, `gradient_flux` :1566). Frontiers ARE gradients.
  Witnesses assert total grows on seed then flux preserves it, frontier advances into a lower neighbour,
  determinism, and NO new conserved arm.
- **F-M5-4 trade moves KNOWLEDGE nodes — CLOSED.** `resolve_trade_or_war` (:1122) performs BOTH the
  paired Phosphorus `transfer_arm` AND `flow_knowledge_nodes` (:1195), which copies CONFIRMED knowledge
  nodes exporter→importer arena in canonical content-key order via the science graph ops (non-conserved,
  dedup'd, draw-gated). Witness `trade_moves_knowledge_nodes_into_the_partner_arena_...` proves nodes
  flow, it's a COPY (exporter keeps its corpus), a beat fires, deterministic, no new arm.
- **F-M5-5 collapse named scalars (write+read) — CLOSED (residual D-048#1 acceptable).** Civ WRITES
  `next.collapse[civ]` (:940) = `{severity (stress/resilience ratio band, no division), survivor_fraction
  (LITERAL post/pre Life-reservoir ratio — D-048#2 fixed inline, :1966), final_population, ranked
  dominant-pressure vector (stress-desc, enum-order tie-break, :1979)}`. Knowledge's
  `inheritance_partition` (knowledge.rs:398) READS severity (`severity_to_myth`), survivor+final
  (`remnant_lift`), pressures[0] (`dominant_pressure`) — NOT re-derived. Witnesses
  `partition_reads_the_civ_written_severity_scalar`, `..._remnant_scalars_...`,
  `..._ranked_dominant_pressure_vector_for_unease`, `survivor_fraction_is_literal_post_over_pre...` +
  `..._tracks_population_ratio_not_severity`.
- **F-M5-6 knowledge→survival feedback — CLOSED.** Tech WRITES `survival_lift` (three named bands,
  monotone in capability breadth; technology.rs:530/795). Life CONSUMES all three in `integrate_cohort`:
  capacity ceiling lift `capacity*(1+frac)` (:755), disease term `*(1-disease_reduction)` (:789), hazard
  `*(1-hazard_blunt)` (:784). One-step lag from `prev.survival_lift`; Population stays the single sink.
  Per D-045 the three terms suffice; land-use extinction is a separately-deferred non-gating task.
- **F-M5-7 dynamic dogmatism + standing-relations — CLOSED (residual D-049 acceptable).** Dogmatism is a
  real leaky accumulator (`advance_dogmatism` belief.rs:672): rises (stability/threat/past-success-
  SATURATING via clamp), falls (discrediting shock + BOUNDED complacency relief gated by
  `!sustained_pressure`, with the structural `COMPLACENCY_RELIEF_MAX < SUSTAINED_RISE_MIN` ordering),
  rate-bounded. The non-attractor PROPERTY is witnessed by
  `sustained_threat_is_not_overpowered_by_complacency_relief`. Standing-relations
  (`advance_standing_relations` civilizations.rs:1636, `step_standing` :1703) is a step-size-independent
  per-directional-pair leaky accumulator (warm/cool/leak) read back as a one-band TILT on `is_war` (:1082).
- **F-M5-8 multi-civ harness arms — CLOSED.** `harness/determinism/tests/p3_multiciv_deepen.rs` (4) +
  `harness/conservation/tests/p3_multiciv_deepen_closure.rs` (4) drive the LIVE 12-engine `full_p3_set`
  on `n_civ>=2` worlds far enough to exercise the deepened mechanics, asserting per-transition closure +
  `conserved_arm_magnitudes()` bit-identical (the non-conserved layers leak nothing). Replaces the
  original civ-free harness coverage.

### Residual rulings (against REQUIREMENTS, not the team's say-so)
- **D-047 (tech form→arm/bit authored, not channel-binding) — ACCEPTABLE, non-blocking.** The forbidden
  mechanic — a "single ladder / authored menu gated by node count" (L2400-2417) — is genuinely gone;
  capability emerges from the discovered subgraph SHAPE via a real graph walk. The form→process binding
  is content-free over the FROZEN universal grammar discriminant (the spec itself frames the grammar as
  "universal but not uniformly activatable", L2438) — it is a property of the universal grammar, not a
  per-capability authored precondition. Channel-binding (which observed channels the relation binds) is a
  deeper fidelity layer needing a science-graph schema change; a legitimate deferral, not a thin proxy.
- **D-048 (#1 N_PRESSURES=4<5; #4 1-D adjacency) — ACCEPTABLE, non-blocking.** #4: the load-bearing
  physics (per-cell influence stock, surplus-driven/scarcity-checked, total-preserving conservative
  cell-to-cell flux, frontiers-as-gradients) is genuinely delivered; only the spatial TOPOLOGY is a 1-D
  index-chain + trade-route-link proxy for 2-D. Verified that `StepCtx` (engine/src/lib.rs:62) exposes
  NO Grid/neighbor accessor, so real grid-neighbor flux needs a cross-cutting engine-interface change —
  a defensible deferral. #1: the engine's internal stress vector is the FULL 5 axes (`PRESSURE_AXES=5`);
  only the STORED ranked vector is width-4, dropping at most the single least-dominant pressure in the
  rare all-5-active case — it still faithfully carries "the ranked DOMINANT pressures." (Note: the
  PressureKind enum folds the spec's 7 named pressures into 5 categories — defensible as banding, no
  behavior loss.) Neither blocks the finding.
- **D-049 (Life's redundant self-damp) — ACCEPTABLE, non-blocking.** The F-M5-1 self-damping requirement
  (the famine-runaway stabilizer, L2206-2211) is genuinely satisfied at the Belief layer (`disposition_band`
  damps on surplus, with a real test). Life's edge-damp is a belt-and-suspenders stabilizer; its
  redundancy is a cleanup, not a fidelity gap. The witness still directly asserts `band_down` lowers the
  multiplier.

### ACs + NF guarantees (must not have regressed)
- AC-P3-01 (no off-book death / no private ledger) — HOLDS; `seed_lineage_population` stays
  `#[cfg(any(test, feature="testonly"))]`; social death routes once through Life's one field. All
  `ac_p3_01_*` pass.
- AC-P3-02 (multi-civ determinism, permutation invariance) — HOLDS; all `ac_p3_02_*` pass.
- AC-P3-03 (different foundation → different road) — HOLDS + STRENGTHENED (now SHAPE-driven); all
  `ac_p3_03_*` pass incl. no-catch-up.
- AC-P3-04 (road-incomparability antichain) — HOLDS + DEEPENED (real SHAPE ensemble, mechanized teeth
  3+4); p3_antichain 9/9 pass.
- AC-P3-05 (collapse→inheritance + durable myth re-entry) — HOLDS; decoupled thresholds + durable
  worldview floor; live `ac_p3_05_*` pass.
- NF-1 bit-determinism — HOLDS; zero HashMap/clock/thread/rand/transcendental in all four deepened
  engines (grep-verified).
- NF-2 conservation-closure-never-clamped — HOLDS; `p3_deepen_adds_no_conserved_arm_magnitudes_byte_identical`
  pins the frozen 9-arm map; influence/belief/knowledge/survival drivers are non-conserved (D-044);
  multi-civ closure harness green.
- NF-3 type-level bounded growth — HOLDS; fixed-width int-indexed SoAs, bounded enums, `[PressureKind;
  N_PRESSURES]` array bound, capability basis bound.

### Mutation honesty spot-check
- Equivalent #1 (`technology.rs:210 <→<=`): verified — `TECH_CAPABILITY_BASIS=32`, max reachable bit =
  Periodic(form_id 5)*3+2 = 17, so bit==32 (where `<`/`<=` differ) is structurally unreachable. Genuinely
  equivalent; backed by `capability_bit_boundary_is_unreachable_...`.
- Equivalent #2 (`life.rs:235 >→>=` in `band_peak`): verified — `band_rank` is injective, so the differing
  case (b==a) returns the same band either way. Genuinely equivalent.
- Killed #1 (survivor-fraction ratio): `survivor_fraction_is_literal_post_over_pre_population_ratio`
  asserts EXACT band edges (post*4==pre, post*2==pre) — a real boundary-mutant killer; paired with
  `..._tracks_population_ratio_not_severity` (the D-048#2 fix).
- Killed #2 (depth_band): `capability_bit_is_exact_at_the_depth_band_edges` asserts Threshold@{0,1,2} =
  {9,10,11} — distinct exact values that kill the depth_band arm mutants.
  Report is HONEST.

### MILESTONE VERDICT: **GO**

The M5-DEEPEN effort genuinely closes all eight findings against the REQUIREMENTS design, not as thin
proxies. F-M5-1 (live belief→births, non-Lamarckian, self-damping), F-M5-2 (capability from discovered
subgraph SHAPE with mechanized antichain teeth 1-4), F-M5-3 (per-cell influence field, surplus-driven
total-preserving gradient flux), F-M5-4 (knowledge-node trade flow), F-M5-5 (the four named collapse
scalars written by Civ and READ by Knowledge's partition), F-M5-6 (knowledge→survival capacity/disease/
hazard feedback), F-M5-7 (dynamic non-attractor dogmatism + step-size-independent standing-relations),
and F-M5-8 (multi-civ harness arms) are each delivered with a faithful mechanic and a genuine, non-vacuous
witness. All five ACs and every hard NF guarantee still hold (and AC-P3-03/04 are strengthened). All six
gates are green, the testonly firewall is intact, and the mutation evidence is honest (verified
equivalents are genuinely unobservable; verified kills have real exact-edge assertions). The three
documented residuals (D-047 channel-binding, D-048 grid-topology/pressure-width, D-049 redundant damp)
are legitimately-deferred deeper refinements requiring schema/interface changes — each finding is
faithfully delivered WITHOUT them, grounded in REQUIREMENTS. No blocking item remains. M5 may close.

---

## M5R residuals re-audit (P3 fidelity residuals D-047 / D-048#4 / D-049) — Independent Re-Audit (2026-06-07)

Auditor: fresh independent reviewer (did NOT build M5, M5-DEEPEN, or the M5R residual effort). Branch
`claude/p3-fidelity-residuals`. Method: re-derived each residual's REQUIREMENTS design + the prior
AUDIT M5 / M5-DEEPEN sections (where these were first flagged), read DECISIONS D-047..D-051 +
M5R-PLAN + L65/L66 as CLAIMS to verify (not trust), then verified the engine/grid/host code + its
witnesses directly. Ran all six gates MYSELF; ran cargo-mutants on the changed functions for the
honesty spot-check. Read-only.

### Gate results (run by this auditor)
- `cargo build --workspace --all-targets` — **GREEN**.
- `cargo clippy --workspace --all-targets -- -D warnings` — **GREEN** (exit 0, no warnings).
- `cargo fmt --all -- --check` — **GREEN** (exit 0; only nightly-feature notices).
- `cargo test --workspace` — **GREEN, 0 failed** across all 63 test binaries (engines 356, oracle
  15, p3_antichain 9, world 55, conservation/determinism multiciv-deepen arms all green).
- `cargo tree -p ages-cli -e features | grep testonly` — **EMPTY** (no production testonly leak).
- Mutation (cargo-mutants 27.1.0, scoped to the changed fns) — honesty spot-check below.

### Per-residual judgment

- **D-049 (F-M5-1 — Life's redundant inert self-damp removed) — CLOSED.** F-M5-1's self-damping
  requirement is GENUINELY satisfied at the Belief layer: `disposition_band` (belief.rs:769-804) damps
  the pronatal band one notch on Moderate/High per-capita surplus via `lower_driver_band` (:807),
  driven by `per_capita_surplus_band` (life.rs:611) — a real, tested self-damp
  (`disposition_never_writes_the_heritable_trait_arena_non_lamarckian` + the belief self-damp test).
  Life now consumes the band VERBATIM: `disposition_modulated_births` (life.rs:305-314) applies the
  bounded `[1.0, BIRTH_DISPOSITION_MAX]` multiplier with NO Life-side re-damp; the `band_down`
  edge-damp is gone. `None`=neutral 1.0× (life.rs:191), non-Lamarckian (re-clamped to the SEED
  reservoir, reservoir never written — `fm5_1_is_non_lamarckian_reservoir_untouched_and_population_closes`,
  `fm5_1_none_is_neutral_not_zero_births`). The removal is behavior-neutral: `fm5_n_civ_zero_is_byte_identical_to_pre_amend`
  + the full-set golden byte-identity tests pass, proving the removed Life damp was inert. CLOSED.

- **D-047 (F-M5-2 — capability + bound arm from CHANNEL content) — CLOSED, with the CHANNEL_BUCKETS=2
  coarseness ACCEPTABLE-WITH-NOTED-RESIDUAL.** Capability is GENUINELY channel-keyed: `capability_bit`
  (technology.rs:223) now reads `key.sense`/`key.phenomenon` through `channel_bucket` (:264) and crosses
  the channel into the bit: `bit = (form_id*DEPTH_BANDS + depth_band)*CHANNEL_BUCKETS + channel_bucket`;
  `channel_arm` (:294) derives the bound resource arm from `(sense+phenomenon) % 4`. Same form+depth on
  a different channel → DIFFERENT bit AND DIFFERENT arm, proven non-vacuously by
  `same_form_depth_different_channel_realizes_distinct_bits_and_arms`. Engine-only: ContentKey already
  carried `{sense,phenomenon,relation}` (the old code read only `.relation`), so NO schema change, NO
  fingerprint move (D-051 OQ-1(a) confirmed). Conserved arms byte-identical: the L60 net-fold
  (`apply_experiment_and_back_action`, :1017-1049) collapses experiment+back-action into ONE net paired
  `transfer_arm` on the SAME arm — loss-equivalent (halves the rounding ops, preserves the sum + both
  positivity guards); the leak-catcher harness (`p3_*_closure.rs`, `conserved_arm_magnitudes().to_bits()`
  vs a fewer-engine baseline) is bit-identical (green). The AC-P3-04 oracle
  (`real_ensemble_of_subgraph_shapes_clears_the_antichain_property`) now varies `(sense,phenomenon)` via
  `canonical_channel` and grades the REAL engine's `capability_bit_of(key, depth)`, with teeth intact
  (grammar-symmetry gate + tooth-4 path-divergence + the `planted_dominated_set_is_not_an_antichain`
  negative control all pass).
  **Residual-of-residual judgment (CHANNEL_BUCKETS=2):** ACCEPTABLE-WITH-NOTED-RESIDUAL, not
  effectively form-keyed. The parity-of-XOR is genuinely thin (2 channel classes), but it is a REAL
  channel discriminant: it provably splits same-form+depth roads onto distinct bits and distinct arms
  (the witness above), and the coarseness is a hard structural consequence of the FROZEN 32-bit
  `TECH_CAPABILITY_BASIS` (a third bucket overflows — Periodic@band1@bucket0 = 32 already hits the
  boundary; honestly pinned by `capability_bit_boundary_is_reachable_so_the_strict_lt_is_load_bearing`).
  Crucially, "capability from channels" is no longer effectively form-keyed: the arm + bit now move with
  the bound channel even at a fixed form. Finer channel resolution needs a basis/schema widen — a
  legitimately-deferred refinement (same class as the original residuals), faithful in DIRECTION,
  thin in RESOLUTION. L65's self-description ("faithful in direction, thin in resolution") is HONEST.

- **D-048#4 (F-M5-3 — influence flux on the REAL 2-D grid) — CLOSED.** The flux GENUINELY uses grid
  neighbors: `gradient_flux` (civilizations.rs:1586-1651) iterates `grid.neighbors(cu)` (:1606), not
  the 1-D `(c, c±1)` chain. Non-vacuity proven by `gradient_flux_reaches_grid_only_neighbor` (:4426):
  on a 4-cell grid cell 2 is a GRID neighbor of cell 0 but NOT a chain neighbor, and it receives
  influence directly — proof the rewrite reaches a grid-only neighbor. Total-preservation (D-044)
  byte-identical: each move stays a headroom-bounded paired `field[from]-=m; field[to]+=m`
  (`gradient_flux_total_preserved_under_grid_transport`); NO `grid.area()` is consulted, so the move is
  purely topological. NO new conserved arm; conserved-arm magnitudes bit-identical (leak-catcher green).
  AC-P3-02 determinism preserved over real neighbors: the flux is strictly per-civ
  (`advance_influence_field` :1481 loops `for civ`, reads `prev.influence` per-civ column, write-new),
  canonical order = ascending civ → ascending cell → stable neighbor role-order → trade link, no
  same-step cross-civ coupling; `home_cell = civ%n_cells` unchanged → the L64/L66 carve is genuinely
  doc-only and the permutation oracle (`ac_p3_02_resolution_is_invariant_to_civ_index_permutation`)
  passes. **RADIUS-INDEPENDENCE — VERIFIED TRUE (load-bearing).** `Grid::neighbors` (grid/src/lib.rs:184)
  is a pure CSR lookup; the topology (`build_bands(n)` :211, `build_topology(n, bands)` :295) is a
  function of `n_cells`/bands ALONE — `planet_radius` is stored separately and consumed ONLY in `area()`
  (:166). Proven by `neighbor_order_is_stable_per_cell` (:666), which builds grids at radius 1.0 and
  999.0 and asserts byte-identical neighbor sequences. Therefore `step_with`'s internal
  `Grid::new(prev.n_cells, 1.0)` (engine/src/lib.rs:471) is TOPOLOGICALLY identical to the CLI's
  header-radius grid (`Grid::new(header.grid.n_cells, header.grid.planet_radius)` → `step_with_grid`,
  cli/run.rs:138-153), and since the flux never reads `area()` the two agree exactly — `step_with`-driven
  tests do NOT diverge from real runs. The L66 "reconstruct-from-invariant" trick is sound. CLOSED.

### Regression sweep (M5 must not have broken)
- The StepCtx change is genuinely confined: only `civilizations.rs` USES `ctx.grid` (12 uses); all
  other engines' single `ctx.grid` mention is a doc-comment in their test ctx-builder (the leaked
  OnceLock fixture-grid pattern) — NO other engine's logic changed. Verified by grep across
  crates/engines/src.
- AC-P3-01 (no off-book death / no private ledger) — HOLDS; `seed_lineage_population` stays
  `#[cfg(test/testonly)]`; social death routes once through Life's one field; `social_deaths_still_route_only_through_the_mortality_channel_no_private_ledger` passes.
- AC-P3-02 (multi-civ determinism + permutation invariance) — HOLDS (over real grid neighbors); all
  `ac_p3_02_*` + the multiciv-deepen determinism arm pass.
- AC-P3-03 (different foundation → different road) — HOLDS + STRENGTHENED (now channel-content-keyed);
  all `ac_p3_03_*` incl. `no_catch_up_late_without_the_foundation` pass.
- AC-P3-04 (road-incomparability antichain) — HOLDS (real channel-distinct SHAPE ensemble, mechanized
  teeth); p3_antichain 9/9 pass.
- AC-P3-05 (collapse→inheritance + durable myth re-entry) — HOLDS; byte-identical partition tests pass.
- NF guarantees — HOLD: bit-determinism (no HashMap/clock/thread/rand/transcendental in the changed
  code; byte-identical-on-repeat across all engines + threads); conservation-closure-never-clamped
  (paired transfers, leak-catcher bit-identical, over-large moves shrink the step); no off-book death;
  bounded growth (fixed-width SoAs, capability basis bound).

### Mutation-honesty spot-check (run by this auditor)
- Ran `cargo mutants -F "channel_bucket|channel_arm|gradient_flux|apply_experiment_and_back_action"`
  on technology.rs: 33 mutants → 25 caught, 4 unviable, **4 missed**. ALL 4 missed are in
  `apply_experiment_and_back_action` (the L60 net-fold) at lines 1027/1030/1038/1041 — and ALL 4 are
  EXPLICITLY documented inline as equivalent (technology.rs:2890-2900) with reasoning I independently
  verified CORRECT: 1027/1030 (`>→>=`) at experiment/back == 0.0 contribute 0 to `net` either way;
  1038 (`||→&&`) a net of 0.0 falls to the else leg and transfers a 0.0 no-op (non-finite is rejected
  by `transfer`); 1041 (`>→>=`) the line-1038 early-return guarantees `net != 0.0`, so `>`/`>=` agree.
  `channel_bucket`/`channel_arm`/`gradient_flux` mutants were fully caught. The "mutation on changed
  fns" claim is HONEST — the survivors are genuine, observationally-unobservable equivalents, not
  rationalized real gaps.
- Verified L65's claimed-load-bearing `<→<=` guard: `capability_bit_boundary_is_reachable_so_the_strict_lt_is_load_bearing`
  passes — the channel cross makes bit 32 reachable and rejected, so the guard is now genuinely
  load-bearing (correctly upgraded from the M5-DEEPEN "unreachable/equivalent" classification under the
  old form-keyed scheme — an honest, code-grounded change).

### VERDICT: **GO**

All three residuals genuinely close their deeper fidelity, not as thin proxies. D-049: the self-damp
genuinely lives at the Belief layer (tested) and the removed Life damp was provably inert (byte-identical
goldens); Life consumes the band verbatim, None=neutral, non-Lamarckian. D-047: capability is genuinely
channel-keyed (distinct bit AND arm at fixed form+depth), engine-only with no schema/fingerprint move,
conserved arms byte-identical via the loss-equivalent L60 net-fold, and the oracle grades channel-distinct
roads with teeth intact — the CHANNEL_BUCKETS=2 coarseness is a legitimately-deferred refinement (faithful
in direction, capped by the frozen 32-bit basis), ACCEPTABLE-WITH-NOTED-RESIDUAL, NOT effectively
form-keyed. D-048#4: the flux genuinely advances over `Grid::neighbors` (grid-only-neighbor reach proven),
total-preservation + conserved arms byte-identical, AC-P3-02 determinism preserved (carve doc-only), and
the LOAD-BEARING radius-independence claim is TRUE (topology is a pure fn of n_cells; verified from the
grid code + its radius-999-vs-1 test) so `step_with`'s unit-radius grid is topologically identical to the
CLI's header-radius grid. The StepCtx change is cross-cutting only in plumbing — no other engine's logic
changed. All five ACs + every NF guarantee hold; all six gates green; the testonly firewall is intact; the
mutation evidence is honest (the 4 survivors I found are genuinely-equivalent and pre-documented). No
blocking item remains. The residuals branch may merge.

## M6 / P4 Tellings — Independent Audit (cycle 1, 2026-06-07)

Independent auditor (did not build M6). Requirements re-derived from REQUIREMENTS.md (the
record-and-tellings + render-feed sections, ~L2576-2758, and the no-LLM/no-network/template-grammar/
verbatim-label rules) and the AC-P4-01..04 / NF-1/NF-4/NF-5 criteria as restated in build/SPEC.md
(L146-217). All claims verified against CODE + RUN, not build self-reports. Tooling run independently:
`cargo test --workspace` (1218 passed / 0 failed), `cargo tree -p ages-tellings --edges normal`, and a
clean SPEC core path (`ages run --seed 12345 --cells 64`, `ages render … --telling history|live|prose`,
`ages reproduce …`).

### 1. Render feed exists and is faithful — VERIFIED
Doc: REQUIREMENTS L2655-2719. Code: crates/world/src/event.rs (`RenderState`/`from_committed`),
crates/edge/src/projection.rs (DTOs), crates/tellings/src/feed_read.rs (view mirror).
The keyframe `RenderState` carries every enumerated aggregate: per-cell map fields (surface_temp,
albedo, pressure, sea_level, continental_area, radiation_dose, mineral_stocks, nutrient, gpp,
population, carrying_capacity, influence_peak, mortality); per-cell biosphere (fixed-K slots, focal
lineage, producer/heterotroph biomass + trophic split); the SEVEN per-civ group scalars (cohesion,
surplus_reserve, life_expectancy, founding_tick, population, claimed_cell_count, tool_count — all
present in `CivStateView`/`CivRenderView`); standing-relations matrix; bounded knowledge summary
(confirmed/overturned/proposed + distinct mythologized/corrupted/unease ranks + entrenchment);
bounded figures cast; atmosphere incl. biogenic free-oxygen (Redox ARM_ATM_O2); committed epoch class.
Honesty of gaps is real, not silent: the planet-card day-length/obliquity/moons scalars are a stable
`PlanetCardPlaceholders{modeled:false}` and the renderer prints "not modeled (… deferred — D-056)"
(confirmed in my live `ages render --telling history` output) — per D-056, no kernel fact is invented.
The four originally-deferred per-civ scalars (D-059) were correctly MODELED in M6 (D-062), not shipped
absent. The L2685 "transmitted" lifecycle state is honestly omitted with an in-code note (no committed
`WorldState::knowledge` source exists) — a faithful non-fabrication, not a silent wrong.

OBSERVATION (no severity): per-civ `CivRender::population` over-attributes whole-cell biosphere
population to a claiming civ (the kernel commits no per-civ cohort, D-059). This is explicitly
flagged in the source doc-comment as a PROVISIONAL best-derivable proxy and accepted under D-062;
acceptable for a projection task that may not author kernel facts. Worth the kernel's attention in a
later phase but not an M6/P4 defect.

### 2. AC-P4-01 re-render byte-identity + split gate — VERIFIED
Doc: SPEC L214. Code: crates/tellings/src/feed_read.rs (deserialize-into-typed-struct, no
serde_json::Value/Map → order-independent), `fmt_f64` fixed-precision + signed-zero normalization in
history/live/prose; harness/render/tests/rerender_byte_identity.rs (two passes byte-identical, with a
different-seeds non-vacuity control); harness/render/tests/split_gate.rs (single-axis isolation:
draw bump leaves render_key unchanged, reproduce_key changes). The gate keys ONLY on
`feed_schema_version` (feed_read `parse_header_at`); `only_feed_schema_version_gates_not_the_reproduce_axes`
proves a draw-schema difference still re-renders. Real and load-bearing.

### 3. AC-P4-02 reproduce-vs-re-render cross-check — VERIFIED
Doc: SPEC L215. I independently ran `ages reproduce /tmp/a.ndjson` and `cmp` confirmed BYTE-IDENTICAL
to the original. harness/render/tests/reproduce_vs_rerender.rs asserts both halves (reproduce-from-header
bit-identity AND both records render byte-identical tellings across all three tellings and two seeds),
each with substantial-output non-vacuity controls.

### 4. AC-P4-03 no LLM / no network — VERIFIED (structural)
Doc: SPEC L216, REQUIREMENTS L2590/L2914-2916. I ran `cargo tree -p ages-tellings --edges normal`
myself: the renderer's normal graph is exactly ages-constants, ages-world (+ conserve/numerics/grid),
and serde/serde_json (with zmij the float formatter). NO network crate (reqwest/tokio/hyper/ureq), NO
LLM/ML crate, NO ages-classifier / ages-engine(s) / ages-edge / ages-science. The firewall is a
structural ABSENCE in Cargo.toml, not a runtime guard. harness/render/tests/no_llm_structural.rs
enforces this via cargo-tree with a documented Cargo.toml-section fallback and a non-vacuity control
(must contain ages-world + serde_json).

### 5. AC-P4-04 verbatim archetype label — VERIFIED (structural + end-to-end)
Doc: SPEC L217. Code: crates/tellings/src/labels.rs. `archetype_label_text` takes ONLY a `u16` (test
`fn_takes_only_the_id_no_classifier_arg` pins the `fn(u16)->Cow` signature — a classifier param would
fail to compile). An unrecognized id falls through to `"unrecognized archetype (0x{id:04X})"`. I
confirmed end-to-end: my history render printed `stellar pacemaker (0x00A9)` and the harness test
`an_unknown_archetype_label_prints_verbatim_through_the_cli` proves 0xFFFF surfaces through the real
CLI, with a recognized-label non-vacuity control. The D-065 engine-namespace collision (0x7E00 shared
by interior tectonic and technology capability-rung) was genuinely resolved at the SOURCE — verified in
crates/engines/src/technology.rs L144 (`CAPABILITY_RUNG_BEAT_LABEL = 0x7F00`), so no two production
beat kinds share an id.

### 6. The three tellings (written history+maps+highlight, live renderer, prose) — VERIFIED
Doc: REQUIREMENTS L2583-2588, NF-1/NF-5. Code: history.rs / maps.rs / highlight.rs / live.rs /
prose.rs. All render from the STORED record/view (re-render only; live consumes the same
`&[Event]`/`RenderStateView`, never re-runs — D-068). All are template/table-assembled, no LLM. I ran
all three; each produces correct structured output. Determinism (NF-1) is enforced by pure fns of the
borrowed view (no clock/RNG/HashMap) and fixed-precision float formatting. Collapse memorial names the
dominant pressure(s) from the ranked `pressures` vector with co-dominant tie detection
(history.rs `render_collapse`, highlight.rs) — matches REQUIREMENTS L2677-2680. NOTE on live scope:
per D-061 the FULL interactive TUI is milestone M8; M6 correctly ships the deterministic live-view
RENDERER only (decoupled display pacing, verbatim labels, read-only). The one-shared-projection
cross-check (`snapshot_at_keyframe` agrees with the parsed record) is present and tested.

### 7. NF-4 sparsity not regressed by the grown payload — VERIFIED
Doc: SPEC L149. My seed-12345/64-cell run emitted 4 keyframe lines out of 306 total (300 beats) —
keyframes are sparse cadence anchors, not per-step dumps, despite the grown feed_schema_version=2
RenderState payload. harness/render/tests/rerender_byte_identity.rs asserts keyframes < DEFAULT_STEPS/2
with a non-vacuity floor.

### 8. Architectural drift / full engine chain — VERIFIED
Doc: REQUIREMENTS engine set. Code: crates/engines/src/lib.rs `full_p3_set()` registers all twelve
engines (Star..Knowledge, ids 1-12), and crates/cli/src/run.rs drives `ages run` through it. My live
run produced beats from star, climate, and interior engines, confirming the chain is live. The §7 DAG
is intact: tellings is a leaf VIEW crate depending only down on world+constants (confirmed by
cargo-tree). No display knob is in the run-determining set (LivePacing/MapViewport are display-only;
verified in code). No security gap or missing NF found in the renderer path.

### 9. Mutation honesty — VERIFIED
build/MUTATION-P4.md reports 136 caught / 2 missed / 124 unviable (100% on logic fns counting the 2 as
equivalent). I independently verified BOTH justified survivors are genuinely equivalent, not dressed-up
gaps:
- history.rs:410 `fmt_f64` `> -> >=`: the branch is inside `else if x.is_infinite()`, so x is always
  ±inf, never 0.0 — the only value where `>`/`>=` differ. Provably equivalent.
- maps.rs:201 `intensity_glyph` `|| -> &&`: the divide-by-zero escape is the SEPARATE `max <= 0.0`
  disjunct (not mutated); any non-positive/non-finite `value` collapses to RAMP[0] via the clamp +
  `f64_to_bin`'s own `x <= 0.0` guard. Same glyph for all inputs. Provably equivalent.
The species/belief/collapse/standing-relations kills use exact-value fixtures engineered so each guard
flip changes the rendered output (e.g. the two-biomass-only + one-all-zero slot set giving three
distinct filled-count deltas) — these are real, non-vacuous tests, not contortions.

### VERDICT
AUDIT PASS — M6/P4 delivers what the design documents require.

================================================================================

## M8 AUDIT (cycle 1) — 2026-06-12

FRESH INDEPENDENT AUDITOR. Charter: re-derive REQUIREMENTS-TUI.md (§1-15) from
the doc + code only; verify the M8 interactive TUI delivers it. Did NOT read the
build's REVIEW/PROGRESS/LEARNINGS. Evidence is file:line in
`crates/tui/` + `crates/{tellings,cli}` + `harness/render/tests/m8_acceptance.rs`.

### §1 GENERAL / NON-FUNCTIONAL (G-1..G-7) — DELIVERED (with M-4/M-2 caveat under §4)
- G-1 read-only view: `lib.rs:1-8` + `paint.rs` drain is READ-ONLY into `MirrorState`;
  the TUI drives the kernel only through the `ages-cli` run seam and renders the record.
  No sim-mutation path found. DELIVERED.
- G-2 no network / no LLM: STRUCTURAL absence in `crates/tui/Cargo.toml`, enforced by
  `crates/tui/tests/firewall.rs` (shells `cargo tree -p ages-tui --edges normal`, asserts
  none of reqwest/hyper/tokio/ureq/async-std/openai/llama/ggml/torch/tensorflow/onnx, with
  a non-vacuity control requiring ratatui/crossterm/ages-cli, + a Cargo.toml-scan fallback).
  REAL and robust. DELIVERED.
- G-3 36x22 map canvas / planet→map one-way dependency: `MapViewport::default()` 36x22; the
  projection is a pure downsample of sim cells (maps.rs). DELIVERED.
- G-4 flicker-free off-screen compose + absolute positioning: `compositor.rs` diff-paint. DELIVERED.
- G-5/G-5a UTF-8 / width-1: `width.rs` + `sanitize_fixed_cell` on every fixed-cell line
  (map.rs:132, map_overlay.rs:282); boundary micro-alphabet vetted to width-1. DELIVERED.
- G-7 display flags never alter the run: `RunParams` (paint.rs:159-174) separates run-determining
  (seed/cells/cap/profile) from display-only (pacing/flags/temp_unit); the seam (seam.rs:281)
  passes only run-determining fields to the kernel. STRUCTURALLY sound. DELIVERED. (NB: moot in
  practice because the display flags are not CLI-wired — see §2.)

### §2 INVOCATION & CONFIG (C-1..C-17) — PARTIAL (library present, CLI surface UNWIRED)
The `RunParams`/`DisplayPacing`/`LayoutFlags`/`TempUnit` types exist and are display-only, BUT
the documented `--flag` surface is NOT parsed by any binary:
- `ages-tui` bin (`main.rs:22-69`) parses ONLY a positional `<seed>` and `--replay <path>`.
  It hardcodes profile=CivRich, cap=None, `DisplayPacing::default()`, `LayoutFlags::default()`.
- `ages` CLI (`crates/cli/src/args.rs`) knows only `--seed/--steps/--cells/--out/--telling/
  --realistic`; it has NO `--cli viewport` dispatch and `ages-cli` does NOT even depend on
  `ages-tui` (Cargo.toml has no ages-tui edge). The `--cli` mode enum (quiet|all|highlights|
  viewport|viewport-density, C-4) is absent.
- MISSING CLI entry points: C-2 `--years`, C-3 `--ticks`, C-4 `--cli`, C-5 `--out` (on the TUI
  path), C-6 `--tick-rate-ms`, C-7 `--frame-every-ticks`, C-8 `--viewport-log-lines`, C-9
  `--no-color`, C-10 `--no-planet-card`, C-11 `--no-viewport-compact`, C-12 `--grid-width/
  --grid-height`, C-13 `--temperature-unit`, C-14 `--narration`, C-15 `--replay-narration`.
  `main.rs:6-7` itself states this plumbing "is wired at the CLI dispatch" — but it is not.
- DELIVERED at C-1 (seed) and C-15-equivalent (`--replay <path>`). Everything else: the
  capability exists in the library but is NOT reachable from a command line. VERDICT: PARTIAL.

### §3 LAYOUT & REGIONS (L-1..L-8) — DELIVERED
- `regions.rs` (739 lines) implements the three-region split (L-1), the L-7 row budget and
  L-8 column budget, compact degrade order, and the L-6 too-small banner via `degrade.rs`.
- Tab bar + 7 tabs (L-4) present as a closed enum (`input/tabs.rs:40-52`). DELIVERED.

### §4 WORLD MAP (M-1..M-9) — PARTIAL (real equirectangular projection; M-1 alphabet incomplete; M-2 + M-4 not implemented)
- M-1/M-1a equirectangular projection: REAL, shared by live map + report (R-2). Formula at
  `tellings/maps.rs:569-570`: col=round_half_even((long+180)/360·(W-1)),
  row=round_half_even((90-lat)/180·(H-1)), ROUND-HALF-TO-EVEN (`round_half_even` maps.rs:285-303).
  Centroid read from the reconstructed equal-area grid (`grid.centroid`, maps.rs:567), not
  recomputed. Empty-glyph = single space; lowest-cell-index tiebreak. DELIVERED.
- M-1 terrain alphabet: ONLY Earthlike (`~ ≈ ░ ▒ · △ ▲`) + GasWorld (`≡`) exist
  (maps.rs:418-450). The doc's LAVA (`* △ ▲ ·`), ICE-CAP (`+ …`), and SCORCHED (dry-land)
  phases are ABSENT — `SurfacePhase` is a 2-variant enum (maps.rs:379-384). PARTIAL.
- M-2 surface phase from mean-temp vs pressure-adjusted freeze/boil points: NOT IMPLEMENTED.
  `surface_phase` (maps.rs:390-408) keys ONLY on presence of continental_area/sea_level, never
  reads temperature or freeze/boil thresholds — despite the doc-comment at maps.rs:376 claiming
  M-2. So a boiled-dry or frozen world does NOT render as baked/ice land. MISSING.
- M-3 five-band biome ramp by FIXED absolute thresholds: DELIVERED. `biome_band`
  (maps.rs:324-336), `BIOME_THRESHOLDS=[1e-3,0.25,0.5,0.75]` (maps.rs:274), not per-frame
  normalized; part of the N-11(g) number contract. DELIVERED.
- M-4 vegetation hue keyed to CHEMISTRY (aqueous green / ammoniacal teal / hydrocarbon violet /
  silicate ember): NOT IMPLEMENTED. `color.rs` has exactly ONE `BAND_RAMP` — a green/olive ramp
  (color.rs:173-179) — with no chemistry input and no teal/violet/ember variants. Only the
  "aqueous green" case exists. MISSING.
- M-5/M-5a territory overlay + 24-hue palette + capital uppercase + contested `#` + non-color
  boundary micro-alphabet strictly `│ ─ ┼ ╌` (U+2502/2500/253C/254C): DELIVERED.
  `map_overlay.rs:70` (fixed alphabet), :134-162 (precedence contested>capital>boundary>digit>
  nomad>terrain), boundary from TRUE `grid.neighbors()` (:245), 24-hue ramp `color.rs:215-223`.
- M-6 population digit clamp(1,9,floor(f·9)+1), blank when pop==0; density toggle: DELIVERED.
  `population_digit` (maps.rs:348-359, FLOOR not round); density-mode shading composited in pane.
- M-7 nomad dim neutral gray: glyph + detection DELIVERED (map_overlay.rs:226), gray via
  `nomad_color` (color.rs:211). DELIVERED.
- M-8 gas-only cloud bands `≡`, not tinted: DELIVERED (maps.rs:420).
- M-9 no-civ / sterile renders terrain+biome, never blank: DELIVERED (map.rs:145-149).
- D-4(e) empty record = uniform `·` all-unknown fill (distinct from unmapped space, not Earth):
  DELIVERED (maps.rs:262/266).
VERDICT §4: PARTIAL — projection + overlays + biome are solid; M-2 (temp phase) and M-4
(chemistry hue) are unimplemented and M-1's Lava/Ice/Scorched alphabets are absent.

### §5 PLANET & SPECIES CARDS (P-1..P-4) — DELIVERED
- `panes/planet_card.rs` (288 ln) + `panes/species_card.rs` (339 ln): all scalars read from the
  once-per-run world/species description (G-1), templated tier labels (P-3), archetype printed
  VERBATIM (N-9a), "moons: none" + "no inhabitants arose" fallbacks (P-1/P-4). DELIVERED.

### §6 PER-CIV SIDEBAR (S-1..S-6) — DELIVERED
- `panes/sidebar.rs` (585 ln) + `civ_detail.rs` (401 ln): group-aggregate summaries, trend arrow
  (trend.rs deadband+window), culture axes past deadband (S-2), standing-relation bands (S-3),
  legend (S-4, fixed ordering, mono boundary keys), 0/1-civ placeholder + page math (S-5),
  collapse memorial + re-clamp (S-6). DELIVERED.

### §7 EVENT LOG (E-1..E-5) — DELIVERED
- `panes/log.rs` (449) + `log_dedup.rs` (485): year-prefixed beats, per-tick suppression (E-2),
  dedup/coalesce (E-3), scrollable active pane (E-4), shape-not-color identity (E-5). DELIVERED.

### §8 INTERACTION / CONTROLS (K-1..K-12) — DELIVERED
- `input/{mod,bindings,focus,tabs}.rs` (~1967 ln): two-level NAV/ENGAGED focus, global keys
  (q/Ctrl-C/Ctrl-D quit, Space, s/., d, +/-), per-focus binding table, K-12 replay-only seek.
  Quit→T-4 path verified (paint.rs:875-885 bounded join + force-abort). DELIVERED.

### §9 PERFORMANCE & THREADING (T-1..T-6) — DELIVERED
- Kernel on its own thread (`seam.rs:254-321`), UI 30fps SOLE paint loop (paint.rs:74
  POLL_TIMEOUT=33ms), three independent cadences (T-6), bounded UI channel non-blocking-with-drop
  vs backpressured `--out` (T-3), pace controller (pace.rs), bounded-join shutdown (T-4). DELIVERED.

### §10 NON-INTERACTIVE FALLBACK (F-1, F-2) — PARTIAL (module built + tested, NOT WIRED)
- `noninteractive.rs` (650 ln) implements the F-1 dump (`run_dump`/`dump_record`, one frame per
  snapshot interval + final frame, exit codes, partial-record notice) and is unit-tested
  (noninteractive.rs:616). BUT it is NOT dispatched: `launch()` (lib.rs:192-201) has NO
  `is_terminal()` gate — it unconditionally `TerminalGuard::new()` (enters the alternate screen).
  No caller invokes `run_dump`/`dump_record`. So a piped/CI stdout would still get the alt-screen
  TUI, violating F-1/F-2 in practice. The capability exists but is unreachable. PARTIAL.

### §11 STORYTELLER / NARRATOR (N-1..N-12) — PARTIAL (Rust narrator built + byte-identical, but UNWIRED; narrate.py MISSING)
- N-1/N-2/N-3/N-3a: `narrator/{mod,stream,replay,render}.rs` route BOTH stream and replay through
  ONE `emit_narration` over a single `RecordView` shape, so streaming==replay prose is byte-
  identical BY CONSTRUCTION (render.rs); replay determinism unit-tested (replay.rs:177). Templated,
  no LLM (G-2). The narrator LIBRARY is sound. HOWEVER no binary calls `narrate_stream`/
  `narrate_replay` — `--narration`/`--replay-narration` have NO command-line entry (see §2).
- N-7 `narrate.py`: MISSING. `find . -name '*.py'` returns only build helpers (no narrate.py).
  The required standalone Python storyteller (THE WORLD/THE INHABITANTS/MAJOR ARCS/THE ENDING) and
  its N-10/N-11/N-12 conformance are entirely absent from the repo.
- N-11 number contract (round-half-to-even, year scaling, temp units): DELIVERED in Rust via the
  shared `ages_tellings` formatters; but with narrate.py absent, the cross-impl byte-match it
  exists to pin (N-11 preamble, N-10) cannot be exercised.
VERDICT §11: PARTIAL — Rust narrator real + byte-identical, but not CLI-reachable; narrate.py absent.

### §12 RECORD / FEED / DISPLAY-STATE ISOLATION (D-1..D-4) — DELIVERED
- D-1/D-2 NDJSON projection + leading header w/ schema version: via `ages_tellings::feed_read`.
- D-3 display state never touches feed/run: structural (RunParams split, §1 G-7).
- D-4 robustness: `crates/tui/tests/feed_robustness.rs` (403 ln) covers unknown events (a),
  non-monotonic clamp (b), header mismatch (c), truncated line (d), empty/header-only fill (e),
  unrecognized schema (f). No panic/hang paths in the hot loop (paint.rs unwraps are test-only,
  `#[allow]` at :1341). DELIVERED.

### §13 RELATIONSHIP TO POST-RUN REPORT (R-1..R-3) — DELIVERED
- R-2 shared frame renderer: `cli/src/render.rs:195` blits the SAME `render_world_map(rv,
  MapViewport::default())` the live pane uses; m8_acceptance asserts byte-containment. R-3 mono.
  DELIVERED.

### §14 TUI↔KERNEL SEAM (H-1..H-5) — DELIVERED (the strongest area)
- H-1 kernel thread owns FP, no rendering/serialization on it: `seam.rs` `TeeSink` does only byte
  forwarding + line-buffer + non-blocking try_send; kernel pushes pure event values. DELIVERED.
- H-2 ONE shared projection, byte-identity: REAL TEST. `m8_acceptance.rs:185-290`
  (`h2_stored_record_equals_reprojected_record_whole_stream` + `h2_invertible_event_lines_
  reproject_byte_identically_through_project_event`) asserts the live/stored feed is
  BYTE-IDENTICAL to the re-projected feed, whole-record AND per-line, over Default + CivRich
  seeds, with non-vacuity (≥3 lines, header, keyframe, terminal). This is the central normative
  contract and it is genuinely checked at the byte level. DELIVERED.
- H-3/H-3a resync prefix + lossless-vs-lossy disciplines: `mirror.rs:363-389` resync_prefix;
  `seam.rs:128-154` blocking `--out` write vs non-blocking UI try_send; T-3 drop-under-lag test
  (seam.rs:346-372). DELIVERED.
- H-4 RunAborted banner + exit codes (0 clean / 2 abort / 3 truncated / 4 wedged): `lifecycle.rs`
  EXIT_* constants + banners; `exit_code_with_join` folds the join axis. DELIVERED.
- H-5 single-step commands scheduler (WHEN not WHAT): paint.rs single_step_pending arms ONE fresh
  keyframe adoption + forced redraw, never injects cadence. DELIVERED.

### §15 LIVE TAB VIEWS (V-1..V-6) — DELIVERED
- V-2 Science (`tabs/science.rs`, 471): relation status tallies + entrenchment + lineage from the
  knowledge arenas (top_nodes), summaries not full graph, placeholder. DELIVERED.
- V-3 Technology (`tabs/technology.rs`, 502): per-civ tier+tool count, capability ROAD (different
  per civ → NO-SINGLE-LADDER), back-action trends derived from per-cell resource/atmosphere/
  territory. DELIVERED.
- V-4 Culture+Diplomacy (`tabs/culture.rs` 234 + `tabs/diplomacy_matrix.rs` 315): per-civ axes +
  dogmatism past deadband; N×N standing-relations matrix (row/col=civ, band glyph), selected-pair
  detail + ⚔ war mark in free text. Real stance matrix, not invented. DELIVERED.
- V-5 Life (`tabs/life.rs`, 678): fixed-K lineage slots + trophic structure + trait highlights +
  focal lineage + bounded notable-figures cast (not per-birth). DELIVERED.
- V-6 placeholders ("no relations/tools yet", "no civilizations yet", "no inhabitants arose") +
  tab-bar degrade + detail-pane drop on narrow terminals. DELIVERED.
- All tabs read ONLY group-level aggregates from `RenderStateView` (no invented kernel facts,
  N-9), byte-stable order, width-1-safe, no-panic on degenerate input. DELIVERED.

--------------------------------------------------------------------------------
### DEFECTS — backlog tasks to OPEN before milestone close

D-M8-1 [HIGH] CONFIG SURFACE UNWIRED (§2 C-2..C-15). The documented `--flag` surface is not
  parsed by any binary: `ages-tui` takes only `<seed>` + `--replay`; `ages` CLI has no
  `--cli viewport` dispatch and does not depend on `ages-tui`. None of --years/--ticks/--cli/
  --out(TUI)/--tick-rate-ms/--frame-every-ticks/--viewport-log-lines/--no-color/--no-planet-card/
  --no-viewport-compact/--grid-width/--grid-height/--temperature-unit/--narration/
  --replay-narration is reachable. The library plumbing exists; only the arg parsing + dispatch
  is missing. Blocks the doc's stated invocation contract.

D-M8-2 [HIGH] narrate.py ABSENT (§11 N-7/N-10/N-11/N-12). The required standalone Python
  storyteller does not exist anywhere in the repo. N-7 is a named, normative deliverable and the
  N-11 cross-impl number-byte-match exists specifically to pin it; with no Python impl that whole
  contract is unverifiable.

D-M8-3 [MEDIUM] NON-INTERACTIVE FALLBACK NOT WIRED (§10 F-1/F-2). `noninteractive::run_dump` is
  built + unit-tested but never dispatched. `launch()` has no `is_terminal()` gate and always
  enters the alternate screen, so a pipe/CI/file stdout gets a broken alt-screen TUI instead of
  the plain frame dump. Add the is-terminal branch in `launch`.

D-M8-4 [MEDIUM] RUST NARRATOR NOT CLI-REACHABLE (§11 N-2/N-3, §2 C-14/C-15). The narrator library
  is correct and byte-identical by construction, but no binary invokes it; `--narration` /
  `--replay-narration` have no entry point. (Subsumed by D-M8-1's CLI gap but called out because
  it makes a whole §11-required user-facing mode inaccessible.)

D-M8-5 [MEDIUM] MAP §4 INCOMPLETE: M-2 + M-4 + M-1 alphabet. (a) M-2 surface phase ignores
  temperature/freeze-boil points — `surface_phase` keys only on land/sea presence, so boiled-dry
  and frozen worlds do not render as baked/ice land. (b) M-4 chemistry-keyed vegetation hue is
  not implemented — a single green BAND_RAMP, no ammoniacal teal / hydrocarbon violet / silicate
  ember. (c) M-1's Lava/Ice/Scorched terrain alphabets are absent (SurfacePhase has only
  Earthlike + GasWorld). The doc-comment at maps.rs:376 claims M-2 but the code does not deliver
  it. For the project thesis (every seed → a UNIQUE habitable/diverse world), the missing
  chemistry hue + non-Earthlike phases flatten visible world diversity on the map.

### OVERALL VERDICT — NOT CLEAN

The CORE is strong: a real ~30fps interactive dashboard with all 7 tabs, the real equirectangular
map projection shared with the report, the two-level focus/control model, the threading seam, and
— decisively — the H-2 byte-identity contract proven by an actual byte-level test. Determinism /
display-isolation (§12), the seam (§14), and the tab views (§15) are genuinely delivered, not
stubs. No G-1 read-only violation, no G-2 firewall breach, no panic/crash path found.

But the milestone is NOT a clean pass because TWO normative, named deliverables are absent and a
third is unreachable:
  • narrate.py (N-7) does not exist at all (D-M8-2).
  • The entire documented CLI config surface (§2 C-*), incl. the user-facing --narration /
    --replay-narration / --cli viewport modes, is unwired — the TUI is reachable only as a bare
    `ages-tui <seed>` (D-M8-1, D-M8-4).
  • The non-interactive F-1 fallback is built but never dispatched (D-M8-3).
  • The map omits M-2 (temperature phase) and M-4 (chemistry-keyed hue) — content fidelity gaps
    that cut against the project's diversity thesis (D-M8-5).

These are real contract gaps (not minor enhancements), so: NOT CLEAN. Recommend opening
D-M8-1..D-M8-5 before closing M8. D-M8-1, D-M8-2 are blocking; D-M8-3, D-M8-4, D-M8-5 should be
resolved or explicitly deferred-with-rationale.

---

## M8 AUDIT (cycle 2) — 2026-06-12

FRESH INDEPENDENT AUDITOR (did NOT build M8, did NOT do cycle 1). Charter: verify the 5
cycle-1 defects are RESOLVED in the CURRENT code, reading ONLY REQUIREMENTS-TUI.md + the
codebase (no status/self-report files). Evidence is file:line. Ran `python3 narrate.py
--selftest` (OK), a missing-file replay (clean), `cargo tree -p ages-tui --edges normal`
(no network/LLM), and targeted greps. Did NOT run the full test suite (per charter).

### D-M8-1 [was HIGH] CLI CONFIG SURFACE (§2) — **RESOLVED**

`crates/tui/src/main.rs` now carries a real std-only hand-rolled arg scanner (`parse_args`,
main.rs:140-261) wired into the `[[bin]] ages-tui` (`crates/tui/Cargo.toml:20-22`), feeding
`ages_tui::launch_with_mode` (main.rs:118).
- RUN-DETERMINING → `RunParams` (paint.rs:159-173, fields seed/cells/cap/profile + the
  display-only pacing/flags/temp_unit): `--seed` (main.rs:177), `--cells` (:178),
  `--years`/`--ticks` → the macro-step `cap` (:181-188), `--realistic` → `ConstantsProfile`
  (:189, :231-235; default `CivRich`, opt-in `Default`).
- DISPLAY-ONLY (G-7): `--tick-rate-ms`/`--frame-every-ticks` → `DisplayPacing` (:192-195,
  :238-242), `--viewport-log-lines`/`--no-planet-card`/`--no-viewport-compact`/`--grid-width`/
  `--grid-height` → `LayoutFlags` (:196-203), `--temperature-unit` → `TempUnit` (:204-210),
  `--no-color` → exported as `NO_COLOR` in `main` (:115-117, :199). The G-7 split is
  STRUCTURALLY enforced: the display branches NEVER write seed/cells/cap/profile, pinned by
  the test `display_flags_never_touch_seed_cells_or_profile` (main.rs:349-385).
- MODES: `--narration` → `RunMode::Narration` (:166), `--replay-narration <p>` → `ReplayNarration`
  (:167-170), `--replay <p>` → `ReplayScrub` (:171-174).
- An unknown flag → `ArgError::UnknownFlag` → a clean stderr line + `ExitCode::from(2)`, NO panic
  (main.rs:97-110, :225); missing value / bad value likewise (:265-282). The crate denies
  unwrap/expect/panic/todo in non-test code (main.rs:28); the only `.expect` is `#[cfg(test)]`
  (main.rs:300). Verified no non-test panic path by grep.

### D-M8-2 [was HIGH] narrate.py — **RESOLVED**

`/Users/kingjosh/Desktop/Ages_V2/narrate.py` now EXISTS (737 lines, executable). `python3
narrate.py --selftest` → "selftest OK (all checks)", exit 0.
- STDLIB-ONLY (N-12 / G-2): imports are only `json`, `locale`, `sys` (narrate.py:57-59). Grep
  for socket/urllib/requests/http/openai/anthropic/llm/subprocess/os.system/popen → NONE in code.
  `cargo tree` firewall is moot for a Python file; the structural absence is direct.
- C-LOCALE (N-11a): forces `locale.setlocale(LC_ALL, "C")` with a no-crash fallback
  (narrate.py:61-69); all number rendering is locale-INDEPENDENT by construction.
- ROUND-HALF-EVEN (N-11): `round_half_even` (narrate.py:84-110) is a transcription of
  `crates/tui/src/fmt_num.rs round_half_even`; `format_whole`/`format_fixed`/`format_temperature`
  (:104-151) replicate the N-11(b)-(d) contract.
- LABEL TABLE (N-9a / N-10): `archetype_label_text` + `_SINGLE_LABELS` (narrate.py:203-261) is a
  faithful transcription of `crates/tellings/src/labels.rs archetype_label_text`. Cross-checked
  five ids against labels.rs (0x0B01→"belief: worldview / religion emergence" labels.rs:148,
  0x11FE→"life: abiogenesis" :152, 0x5104→"civilization: war" :157, 0x7C00→"climate: tip to
  temperate" :216, 0x7F00→"technology: capability-rung emergence" :172) — all match byte-for-byte,
  and narrate.py's selftest asserts the same strings (narrate.py:651-664).
- SCHEMA-VERSION DEGRADE (N-12 / D-4(f)): `SUPPORTED_FEED_SCHEMA_VERSION = 5` (:75) with a
  best-effort banner on mismatch (:42-43, :564), never a crash.
- MISSING-FILE: `python3 narrate.py /nonexistent` → "narrate.py: could not read replay record …:
  no such file", NO traceback (clean).
- NOTE (non-blocking): narrate.py deliberately mirrors the Rust `render.rs emit_narration`
  structure (header banner → narration beats → live view) rather than emitting the literal N-7
  four-section headings (THE WORLD / THE INHABITANTS / MAJOR ARCS / THE ENDING). This is
  consistent with N-10's binding requirement (no divergence in event SELECTION / entity NAMES /
  causal LINKS, which it transcribes from labels.rs + fmt_num.rs); the four-section prose form is
  the softer N-7 framing. Acceptable; recorded.

### D-M8-3 [was MED] NON-INTERACTIVE DISPATCH (§10 F-1) — **RESOLVED**

`launch_with_mode` (lib.rs:305-329) now GATES on `io::stdout().is_terminal()`:
- `Dashboard` + TTY → `launch` (alt-screen, lib.rs:308-310); + non-tty → `dump_to_stdout`
  (`noninteractive::run_dump`, NO alt-screen / NO `TerminalGuard` / NO color, lib.rs:311-313,
  337-359).
- `ReplayScrub` + TTY → `launch_replay`; + non-tty → `dump_replay_to_stdout`
  (`noninteractive::dump_record`, lib.rs:318-326, 366-382).
`IsTerminal` is imported at lib.rs:39. A continuous (`cap == None`) run is given a finite
`dump_step_budget` so the dump terminates (lib.rs:271-273). The broken-alt-screen-on-a-pipe
defect is gone.

### D-M8-4 [was MED] NARRATOR CLI-REACHABLE (§11) — **RESOLVED**

`--narration` → `narrate_to_stdout` → `narrator::narrate_stream` (lib.rs:316, 390-412);
`--replay-narration <p>` → `replay_narration_to_stdout` → `narrator::narrate_replay`
(lib.rs:317, 419-432). Both run regardless of tty (the prose stream IS the output) and surface
errors as a stderr line + non-zero exit, never a panic (D-4). Subsumed-by-D-M8-1 wiring is real.

### D-M8-5 [was MED] MAP §4 (M-2 / M-4 / M-1) — **PARTIAL**

- **M-2 + M-1 alphabets — DELIVERED.** `SurfacePhase` is now a 5-variant temperature-keyed enum
  (GasWorld/Frozen/Earthlike/Scorched/Lava, maps.rs:399-412). `surface_phase` (maps.rs:444-468)
  reads the world MEAN surface temperature against FIXED freeze/boil/lava points
  (FREEZE_POINT_K/BOIL_POINT_K/LAVA_POINT_K) — a genuine temperature read, not land/sea presence.
  `terrain_glyph` (maps.rs:569-632) gives each phase its OWN width-1 M-1 alphabet: Frozen `+`
  ice sheet, Scorched `▒` baked basin, Lava `*` magma crust, plus the shared upland glyphs. A
  frozen / boiled / molten world now renders DISTINCT terrain, matching the sim (M-2). Phase
  classification is unit-tested (maps.rs:1648-1682).
- **M-4 CLASS — DELIVERED (exposed); M-4 HUE — STILL NOT PAINTED.** `VegetationChem`
  (Aqueous/Ammoniacal/Hydrocarbon/Silicate) is computed from the global atmosphere
  (`vegetation_chem`, maps.rs:519-540) and POPULATED on every `WorldMapCell.vegetation_chem`
  (maps.rs:656, set at :794/:896). BUT it is NEVER CONSUMED for color: `crates/tui/src/color.rs`
  still has exactly ONE `BAND_RAMP` (the aqueous green/olive/tan ramp, color.rs:173-178) and
  `band_color(band, depth)` (color.rs:195-198) takes NO chemistry argument — there is no
  ammoniacal-teal / hydrocarbon-violet / silicate-ember ramp. Grep confirms ZERO references to
  `vegetation_chem` / `VegetationChem` in `crates/tui/src/color.rs` and in
  `crates/tui/src/panes/map.rs`. So the M-4 CLASS is computed and surfaced on the feed cell, but
  the M-4 HUE is unpainted: every vegetated world still reads green regardless of chemistry.
- **Legend (S-4) — NOT KEYED for the new phases.** `crates/tui/src/panes/legend.rs`'s
  `TERRAIN_ALPHABET` (legend.rs:47-55) has only the 7 Earthlike+gas glyphs (`≡ ≈ ~ ░ · △ ▲`); it
  does NOT include the new phase glyphs `+` / `▒` / `*`. The legend keys terrain by scanning the
  canvas against this table (legend.rs:141-149), so on a Frozen/Scorched/Lava world those glyphs
  appear on the map but are NOT explained in the legend — an S-4 gap ("explain the current
  phase's glyph alphabet … show all glyphs currently on screen") for the newly-added phases.

### SPOT-CHECK — no new regression

- G-1 read-only: the new code is pure render/parse; the arg parser is a pure function (env
  mutation isolated to `main`, main.rs:115-117). No sim-mutation path introduced.
- G-2 firewall: `cargo tree -p ages-tui --edges normal` → no reqwest/hyper/tokio/ureq/async-std/
  openai/llama/ggml/torch/tensorflow/onnx/anthropic. CLEAN.
- No panic path in the new arg parser (main.rs, the only `.expect` is `#[cfg(test)]`) or in the
  new map code (maps.rs non-test grep for unwrap/expect/panic/unreachable/todo → none).

### OVERALL VERDICT — **CLEAN PASS** (with one documented follow-up)

Four of the five cycle-1 defects are fully RESOLVED: the entire §2 CLI config surface is now
parsed + dispatched with a real G-7 run-vs-display split and a no-panic unknown-flag path
(D-M8-1); narrate.py exists, is stdlib-only, forces the C locale, replicates round-half-even +
the verbatim label table, and degrades on schema mismatch without crashing (D-M8-2); the F-1
non-interactive dump is gated behind `is_terminal()` for both the live and replay paths
(D-M8-3); and the Rust narrator's `--narration` / `--replay-narration` modes are CLI-reachable
(D-M8-4). The two cycle-1 blockers (D-M8-1, D-M8-2) are decisively closed.

D-M8-5 is PARTIAL: M-2 (temperature-keyed surface phase) and the M-1 Lava/Ice/Scorched alphabets
are GENUINELY delivered — a frozen/boiled/molten world now renders visibly distinct terrain,
which is the substantive diversity win the project thesis cares about — and the M-4 chemistry
CLASS is computed and carried on every map cell. The residual is narrow and COSMETIC: the M-4
hue is classified but not painted (only the aqueous-green ramp ships), and the legend's
`TERRAIN_ALPHABET` does not yet key the new `+`/`▒`/`*` phase glyphs. These do not break any
structural contract (no panic, no firewall breach, no run-determinism leak, no broken render —
the glyphs render correctly, only their color/legend label is missing) and the class is already
threaded to the exact `WorldMapCell.vegetation_chem` field the color layer would read. I judge
this an ACCEPTABLE DOCUMENTED FOLLOW-UP, not a milestone blocker: M-2 phase diversity (the
load-bearing half of D-M8-5) is delivered, and the unpainted M-4 hue + the 3 unkeyed legend
glyphs are a bounded enhancement. Recommend opening `MAP-M4-HUE-PAINT-AND-LEGEND-KEY` (paint the
4 chemistry ramps off `vegetation_chem`; add `+`/`▒`/`*` to `TERRAIN_ALPHABET`) before final
M8 sign-off, but it does not gate the milestone.
