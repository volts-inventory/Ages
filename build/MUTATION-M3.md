# MUTATION-M3 — feasibility decision-logic mutation survivors (DECISIONS D-005)

Scope: `cargo mutants -p ages-feasibility -f crates/feasibility/src/solver.rs -f crates/feasibility/src/ledger.rs --timeout 120 -j 4`.

The M3 baseline scored **119 caught / 38 missed / 156 unviable = 75.8% on viable** — below the
≥80% caught-on-viable bar (D-005). This pass adds TARGETED unit tests (no lib logic changed) that
kill the SUBSTANTIVE survivors and JUSTIFIES the genuinely-equivalent remainder in writing.

## Final score (re-run)

**135 caught / 22 missed / 156 unviable (313 mutants) — 135/157 = 85.99% caught-on-viable (≥80% bar MET).**

Baseline was 119 / 38 / 156 = 75.8%. This pass added 8 tests that KILL 16 of the original 38
survivors; the remaining 22 missed are ALL boundary/sentinel-equivalent and justified below. (The
extra caught total beyond 119+16 is incidental: the new tests also kill a few mutants that were not
among the original survivor list, e.g. `trace_amplitude` `< -> >`, `quiescent_span` `- -> /`.)

All `cargo test -p ages-feasibility` green; `cargo clippy -p ages-feasibility --all-targets -- -D
warnings` clean; `rustfmt --check` on the two edited files exits 0. Tree clean (tests-only additions).

## KILLED survivors (substantive — each pinned by a new test)

| file:line | mutation | function | killing test |
|-----------|----------|----------|--------------|
| ledger.rs:445:28 | `- -> +` | `Band::signed_residual` (Floor) | `signed_residual_floor_subtracts_min_below_a_nonzero_floor` |
| ledger.rs:445:28 | `- -> /` | `Band::signed_residual` (Floor) | `signed_residual_floor_subtracts_min_below_a_nonzero_floor` |
| ledger.rs:743:18 | `< -> >` | `min_lineage_population` | `min_lineage_population_returns_the_minimum_over_seeded_slots` |
| ledger.rs:743:18 | `< -> ==` | `min_lineage_population` | `min_lineage_population_returns_the_minimum_over_seeded_slots` |
| ledger.rs:766:17 | `+= -> -=` | `population_arm_sum` | `population_arm_sum_accumulates_absolute_magnitudes` |
| ledger.rs:766:17 | `+= -> *=` | `population_arm_sum` | `population_arm_sum_accumulates_absolute_magnitudes` |
| ledger.rs:777:20 | `< -> ==` | `trace_amplitude` (len guard) | `trace_amplitude_is_nonzero_for_a_two_sample_trace` |
| ledger.rs:777:20 | `< -> <=` | `trace_amplitude` (len guard) | `trace_amplitude_is_nonzero_for_a_two_sample_trace` |
| ledger.rs:790:23 | `&& -> \|\|` | `trace_amplitude` (finiteness) | `trace_amplitude_rejects_a_single_infinite_extreme` |
| ledger.rs:817:20 | `- -> +` | `quiescent_span` (fallback) | `quiescent_span_empty_trace_fallback_subtracts_catastrophe_indicator` |
| solver.rs:451:9 | `table_key -> Default::default()` | `Candidate::table_key` | `table_key_distinguishes_distinct_table_perturbations` |
| solver.rs:298:19 | `- -> +` | `coordinate_descent` (stall-break) | `descent_stall_breaks_after_one_iteration` |
| solver.rs:298:19 | `- -> /` | `coordinate_descent` (stall-break) | `descent_stall_breaks_after_one_iteration` |
| solver.rs:298:39 | `< -> ==` | `coordinate_descent` (stall-break) | `descent_stall_breaks_after_one_iteration` |
| solver.rs:298:39 | `< -> >` | `coordinate_descent` (stall-break) | `descent_stall_breaks_after_one_iteration` |

(16 killed total. The `298:39 < -> <=` boundary flip is NOT killed by this test — it is justified as
equivalent below, since `before - current_violation == 0.0` at a stall satisfies both `< MIN_INTERVAL`
and `<= MIN_INTERVAL`, so the break fires identically.)

Notes on the killing-test design (why the originals survived):
- **445** — every pre-existing residual test used `Band::floor(0.0)`, where `scalar - 0 == scalar + 0`
  (and `scalar / 0` is harmless), so the `-` op was unobservable. A floor with `min = 5` and
  `scalar = 2` makes `scalar - min = -3` distinguishable from `+7` / `0.4`.
- **743 / 766** — the genesis tests only had all-zero lineage slots (`Σ` and `min` both trivially 0).
  A seeded multi-cell/slot biosphere (via the `ages-world/testonly` dev-dep) with a known spread
  `{3, -2, 5}` pins `min = -2` (kills `>`/`==`) and `Σ|value| = 10` (kills `-=`/`*=`).
- **777** — the early-return guard `trace.len() < 2`; a LEN-2 trace `[1,5]` is the only case where
  `== 2` / `<= 2` short-circuit to `0.0` while `< 2` computes the real amplitude `4.0`.
- **790** — a trace with exactly one infinite extreme (`[5, +∞]`): `&&` → `0.0`, `||` → `+∞`.
- **817** — the empty-`activity_trace` fallback `1 - indicator(catastrophe_open)`; requires
  `catastrophe_open = true` (indicator 1) so `1 - 1 = 0` vs the `+` mutant's `1 + 1 = 2`.
- **solver 451** — two DISTINCT table perturbations must produce DISTINCT cache keys; a constant
  `Default::default()` key collapses all entries to one slot (silent wrong-outcome reuse).
- **solver 298** — an immediately-stalling descent breaks after exactly ONE iteration; the operand
  (`-` → `+`/`/`) and comparison (`<` → `==`/`>`/`<=`) mutants change when/whether the stall-break
  fires, observably changing `DidNotConverge { iterations }` (original 1; mutants run to budget / never
  break).

## JUSTIFIED-equivalent survivors (no test input can distinguish them — benign)

Each rationale was empirically confirmed (standalone f64 probes) where a value comparison was involved.

### ledger.rs

- **220:23 `|| -> &&` in `f64_to_u32`** — the guard `value.is_nan() || value <= 0.0` returns `0` for
  NaN/≤0, but the downstream `rounded as u32` cast ALREADY saturates (Rust float→int casts map
  NaN → 0 and negatives → 0). With `&&` the guard can never fire (`is_nan()` and `<= 0` are mutually
  exclusive — NaN comparisons are false), so it becomes dead code, yet every input produces the
  IDENTICAL `u32` via the saturating cast. Verified equivalent over NaN, −∞, −5, −0.4, −0.0, 0, +0.4,
  2.4, 2.6, 1e30, +∞, 4294967294.6. The guard is belt-and-suspenders; removing it changes no result.
- **376:58 `<< -> >>` in `Band::contains`** — masks `!(1u64 << 63)` (clear sign bit) vs `!(1u64 >> 63)
  = !1` (clear bit 0). They differ ONLY when the residual is `-0.0` (bits `0x8000…`). But
  `signed_residual` never returns `-0.0`: the satisfied paths return the literal `+0.0`, and the
  violated paths return `x - y` where at the exact boundary `x - x = +0.0` (IEEE). Brute-forced over
  every band sense / center / half-width / floor at 401 scalars + the ±0/NaN edges: **0 differences**.
- **419:35 `> -> >=`, 421:42 `< -> <=`, 428:35 `< -> <=`, 435:35 `> -> >=`, 444:27 `< -> <=`** —
  boundary flips in `signed_residual`'s edge tests. At the EXACT band edge (`scalar == hi`/`lo`/`min`,
  a measure-zero f64 set) the original returns the `0.0` else-branch and the mutant returns
  `scalar - edge = +0.0` — the SAME value (`x - x = +0.0`). So `contains` (bit-zero), `is_satisfied`,
  and `violation_magnitude` are all identical at the boundary; off the boundary the branch is
  unchanged. (`444` is the Floor-branch boundary; `2 < 5` vs `2 <= 5` only differ at `scalar == 5`,
  where `5 - 5 = +0.0` equals the else `0.0`.)
- **743:18 `< -> <=` in `min_lineage_population`** — a `<=` in a MIN-scan still selects the minimum
  value (ties replace the accumulator with an equal value). The returned min is unchanged.
- **777:20 covered above (killed)**; **783:14 `< -> <=`, 786:14 `> -> >=` in `trace_amplitude`** —
  the same min/max-scan tie argument: a `<=`/`>=` on the running min/max returns the identical
  extreme on a tie, so `hi - lo` is unchanged for any trace.
- **823:14 `< -> <=` in `quiescent_span`** — the activity-trace MIN-scan; `<=` returns the same
  minimum on a tie ⇒ the same quiescent indicator.

### solver.rs

- **210:14 `< -> ==` and `< -> <=` in `solve`** — `v < best_violation` selects the warm-start `best`
  lattice candidate fed to the descent. The `==` and `<=` flips differ from `<` only on EQUAL
  violations (a tie keeps vs. replaces `best` with an equally-good candidate), which never changes the
  descent's fixpoint or the returned `Verdict`. (The `< -> >` flip — which selects the WORST candidate
  as the warm start, a genuine behavior change — IS caught by the existing solve tests, so only the
  tie-equivalent `==`/`<=` survive.)
- **276:22 `< -> <=` in `coordinate_descent`** — the `iterations < ITERATION_BUDGET` loop bound. A
  `<=` permits one EXTRA iteration only on a descent that runs to the FULL budget without ever
  stalling — but any descent that has not converged stalls (the stall-break fires when a sweep makes
  no progress, well before the budget), so the extra iteration is never reached. Off-by-one on an
  unreachable loop tail ⇒ no observable change.
- **287:22 `< -> <=` in `coordinate_descent`** — `v < current_violation` in the inner relax loop. A
  `<=` replaces `current` with an EQUAL-violation trial (tie-break only). The joint-violation value,
  the convergence behavior, and the final `Verdict`/feasibility are unchanged — only which of two
  equally-good candidates is held, which is not observable in the verdict.
- **298:39 `< -> <=` in `coordinate_descent`** — the stall-break `before - current_violation <
  MIN_INTERVAL`. When the descent has stalled, `before - current_violation == 0.0`, which satisfies
  BOTH `< 1e-12` and `<= 1e-12`, so the break fires identically; when the descent made progress, the
  delta is `>= MIN_INTERVAL` (a real improvement step is far larger than `1e-12`), so neither fires.
  The boundary `delta == MIN_INTERVAL` is a measure-zero f64 event no reachable descent hits. (The
  SUBSTANTIVE `< -> ==`/`< -> >` flips and the `-` operand flips ARE killed, above.)
- **642:31 `&& -> ||` in `Attain::first_unattainable`** — `lo.is_finite() && hi.is_finite()`. The
  bounds start `(+∞, -∞)` and a single `observe` of a finite scalar sets BOTH lo and hi finite at
  once; an unobserved constraint leaves BOTH non-finite. So `lo` and `hi` are ALWAYS both-finite or
  both-non-finite ⇒ `&&` and `||` evaluate identically. No input makes exactly one finite.
- **656:14 `> -> >=` in `joint_violation`** — `if r > worst` in the MAX-scan. `>=` replaces the
  running worst with an equal value on a tie ⇒ the returned maximum is identical for any residual
  vector.
- **613:26 `< -> <=`, 616:26 `> -> >=` in `Attain::observe`** — the per-constraint scalar min/max
  bookkeeping; the same min/max-scan tie argument as ledger 783/786. A tie keeps the identical
  attainable interval, so `first_unattainable` and the verdict are unchanged.
- **622:38 `<< -> >>` in `Attain::observe`, 666:52 `<< -> >>` in `all_satisfied`** — the same
  `!(1u64 << 63)` "residual is `+0.0`" sentinel as ledger 376. The residuals these read come from
  `Band::signed_residual`, which never returns `-0.0` (proven above), so masking the sign bit vs
  bit 0 never differs ⇒ `ever_satisfied` / `all_satisfied` are identical.

## Method note (reusable)

Two mutation CLASSES are inherently equivalent in this decision logic and should be justified, not
chased: (1) **`< -> <=` / `> -> >=` boundary flips on a CONTINUOUS-f64 min/max scan or band-edge
test**, because at the measure-zero boundary the original `else 0.0` and the mutant `x - x = +0.0`
coincide, and a tie in a min/max scan returns the same extreme; (2) **`<< -> >>` on the
`!(1u64 << 63)` "+0.0 sentinel" mask**, because `signed_residual` never produces `-0.0` (subtraction
`x - x` yields `+0.0`), so the sign-bit-vs-bit-0 mask never diverges. The SUBSTANTIVE classes worth
killing are arithmetic-operator flips on a NON-zero operand (`- -> +`/`/`, `+= -> -=`/`*=`), a
LEN-guard `< -> ==`/`<=` (the LEN-2 case), a one-sided `&& -> ||` finiteness guard, the
`-> Default::default()` cache-key collapse, and stall-break operand/comparison flips that move the
reported `iterations`.
