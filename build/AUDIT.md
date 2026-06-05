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
