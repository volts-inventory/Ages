# MUTATION-M4 — science decision-logic mutation survivors (DECISIONS D-005)

Scope: `cargo mutants -p ages-science -f crates/science/src/search.rs -f crates/science/src/grammar.rs -f crates/science/src/graph.rs --timeout 120 -j 4`.

The M4 baseline scored **107 caught / 44 missed / 133 unviable / 8 timeouts = 70.9% on viable**
(107 / 151) — below the ≥80% caught-on-viable bar (D-005). This pass adds TARGETED unit tests (no
lib logic changed — kills live in the `#[cfg(test)]` modules only) that KILL the SUBSTANTIVE
survivors, JUSTIFIES the genuinely-equivalent remainder in writing, and documents every TIMEOUT as a
loop-counter non-termination (a detected behavioral change, not a survived equivalent).

## Final score (re-run)

**141 caught / 10 missed / 133 unviable / 8 timeouts (292 mutants, tested in 6m) — caught-on-viable
= 141 / (141 + 10) = 141 / 151 = 93.4% (≥80% bar MET).**

Baseline was 107 / 44 / 133 / 8 = 70.9% (107 / 151). This pass added 14 tests that KILL 34 of the
original 44 missed; the remaining **10 missed are ALL justified-equivalent** (boundary/permutation/
resync-masked, below) and **all 8 timeouts are loop-counter / recursion non-termination** (a detected
behavioral change, documented below). Every one of the 10 missed and 8 timeout entries in the re-run
matches an entry in the lists below verbatim.

All `cargo test -p ages-science` green (110 lib tests + integration/doctests); `cargo clippy
-p ages-science --all-targets -- -D warnings` clean; `cargo fmt -p ages-science -- --check` exits 0.
Tree clean (tests-only additions; `mutants.out/` is gitignored).

## KILLED survivors (substantive — each pinned by a new test)

| file:line | mutation | function | killing test |
|-----------|----------|----------|--------------|
| grammar.rs:270:40 | `> -> ==` | `all_arities_within` | `all_arities_within_is_a_strict_greater_than_at_the_cap_boundary` |
| grammar.rs:270:40 | `> -> >=` | `all_arities_within` | `all_arities_within_is_a_strict_greater_than_at_the_cap_boundary` |
| grammar.rs:387:13 | `< -> <=` | `rotation_depth_structural` | `rotation_depth_structural_uses_modular_index_arithmetic_over_real_operands` |
| grammar.rs:388:43 | `% -> /` | `rotation_depth_structural` | `rotation_depth_structural_uses_modular_index_arithmetic_over_real_operands` |
| grammar.rs:388:38 | `+ -> *` | `rotation_depth_structural` | `rotation_depth_structural_uses_modular_index_arithmetic_over_real_operands` |
| graph.rs:311:44 | `&& -> \|\|` | `retract_from_source` (edge drop) | `retraction_drops_only_dependson_edges_pointing_at_the_overturned_source` |
| graph.rs:425:29 | `&& -> \|\|` | `evict_node_at` (channel retire) | `evict_retires_only_its_own_channels_and_drops_only_its_own_edges` |
| graph.rs:439:27 | `\|\| -> &&` | `evict_node_at` (edge drop) | `evict_retires_only_its_own_channels_and_drops_only_its_own_edges` |
| graph.rs:511:18 | `> -> ==` | `max_graph_depth` | `max_graph_depth_returns_the_true_maximum_over_live_nodes` |
| graph.rs:511:18 | `> -> <` | `max_graph_depth` | `max_graph_depth_returns_the_true_maximum_over_live_nodes` |
| graph.rs:715:9 | delete `Some(&Node::Live{..})` arm | `candidate_key_of` | `candidate_key_of_reads_a_live_nodes_content_key` |
| graph.rs:777:38 | `+ -> -` | `node_score` | `node_score_packs_confirmation_band_sign_with_exact_lexicographic_weights` |
| graph.rs:777:38 | `+ -> *` | `node_score` | `node_score_packs_confirmation_band_sign_with_exact_lexicographic_weights` |
| graph.rs:777:33 | `* -> /` | `node_score` | `node_score_packs_confirmation_band_sign_with_exact_lexicographic_weights` |
| search.rs:151:9 | `arity -> 0` | `Candidate::arity` | `candidate_arity_accessor_reports_the_real_operand_count` |
| search.rs:151:9 | `arity -> 1` | `Candidate::arity` | `candidate_arity_accessor_reports_the_real_operand_count` |
| search.rs:349:56 | `> -> ==` | `generate` (unary arity guard) | `generate_periodic_unary_guard_is_strict_greater_at_the_arity_cap_boundary` |
| search.rs:349:56 | `> -> >=` | `generate` (unary arity guard) | `generate_periodic_unary_guard_is_strict_greater_at_the_arity_cap_boundary` |
| search.rs:390:23 | `<= -> >` | `generate` (binary arity guard) | `generate_binary_guard_admits_arity_two_forms_under_the_cap` |
| search.rs:399:47 | `\|\| -> &&` | `generate` (derived-pair skip) | `generate_skips_any_pair_touching_a_derived_channel_not_only_all_derived_pairs` |
| search.rs:412:47 | `&& -> \|\|` | `generate` (symmetric-dup skip) | `generate_keeps_both_orderings_of_an_ordered_binary_relation` |
| search.rs:542:44 | `&& -> \|\|` | `sort_candidates_by_key` (dedup) | `sort_candidates_dedups_only_on_equal_key_and_equal_depth` |
| search.rs:542:33 | `== -> !=` (key) | `sort_candidates_by_key` (dedup) | `sort_candidates_dedups_only_on_equal_key_and_equal_depth` |
| search.rs:542:57 | `== -> !=` (depth) | `sort_candidates_by_key` (dedup) | `sort_candidates_dedups_only_on_equal_key_and_equal_depth` |
| search.rs:717:66 | `&& -> \|\|` | `commit_best` (publish gate) | `commit_publishes_a_channel_only_for_a_periodic_and_depth0_base` |
| search.rs:893:19 | `< -> <=` (visited bound) | `anomaly_fixed_point` | `anomaly_one_full_pass_entertains_each_below_floor_candidate_exactly_once` |
| search.rs:893:33 | `&& -> \|\|` | `anomaly_fixed_point` | `anomaly_one_full_pass_entertains_each_below_floor_candidate_exactly_once` |
| search.rs:893:54 | `< -> <=` (budget bound) | `anomaly_fixed_point` | `anomaly_partial_pass_stops_at_the_per_step_budget_and_leaves_a_cursor` |
| search.rs:897:24 | `+ -> *` (idx advance) | `anomaly_fixed_point` | `anomaly_one_full_pass_entertains_each_below_floor_candidate_exactly_once` |
| search.rs:904:17 | `+= -> *=` (visited counter) | `anomaly_fixed_point` | `anomaly_one_full_pass_entertains_each_below_floor_candidate_exactly_once` |
| search.rs:919:34 | `&& -> \|\|` | `anomaly_fixed_point` (exhaustion) | `anomaly_exhaustion_requires_a_full_wrap_and_the_whole_set_covered` |
| search.rs:919:45 | `>= -> <` | `anomaly_fixed_point` (exhaustion) | `anomaly_exhaustion_requires_a_full_wrap_and_the_whole_set_covered` |
| search.rs:933:41 | `/ -> %` | `force_entertain_budget` | `force_entertain_budget_is_candidates_per_step_divided_by_four` |
| search.rs:933:41 | `/ -> *` | `force_entertain_budget` | `force_entertain_budget_is_candidates_per_step_divided_by_four` |

**34 substantive mutants killed by 14 new tests** (8 in search.rs, 4 in graph.rs, 2 in grammar.rs).

### Why the originals survived (degenerate-fixture root cause)

- **all_arities_within** — the pre-existing tests probed `arity_cap = 4` and `= 1`, never the `cap ==
  max-arity (2)` boundary where the STRICT `>` and the `>=`/`==` mutants diverge.
- **rotation_depth_structural** — the existing rotation test used 1- and 2-operand authored configs;
  `form_depth` is a position-invariant MAX, so a 2-operand permutation can't expose a broken index
  map. A FULL-WIDTH (4-operand) config with its lone deep operand OFF position 0 makes a dropped /
  replicated index OBSERVABLE (depth 4 → 0), and `i <= n` writes `rotated[4]` (OOB → panic).
- **graph eviction / retraction** — the existing tests used single-source / single-channel fixtures;
  the cross-source effects (an *unrelated* node's Active channel; a DependsOn edge to a *different*
  target; the victim's *outgoing* edge) need a SECOND node to be observable.
- **max_graph_depth / node_score** — the existing asserts were `<= cap` (vacuously true at 0) and a
  `>` ordering, not the EXACT value; pinning `== 2` / `== 241` kills the collapse-to-0 and the
  arithmetic-operator flips.
- **generate / sort / commit / anomaly** — the existing end-to-end `step` tests asserted aggregate
  invariants (`committed.is_some()`, frontier bounded) that several local flips preserve. Calling the
  private fns (`generate`, `sort_candidates_by_key`, `commit_best`, `anomaly_fixed_point`,
  `force_entertain_budget`) directly with PLANTED inputs pins the exact value/structure each mutant
  breaks.

## JUSTIFIED-equivalent survivors (no input distinguishes them — benign)

### grammar.rs

- **234:13 `< -> <=` in `form_of`** — the loop bound `i < GRAMMAR.len()`. `GRAMMAR` authors EVERY
  frozen `RelationType` variant, so `grammar_relation_eq` matches and the loop RETURNS before `i`
  reaches `len()`; the `<=` extra iteration (which would index `GRAMMAR[len()]`) is unreachable for
  any valid enum input. Equivalent (an off-by-one on an unreachable loop tail).
- **384:30 `% -> /` in `rotation_depth_structural`** — `s = shift % n` vs `shift / n`. `s` is used
  ONLY inside `(i + s) % n`, which is a full cyclic rotation (a permutation) for ANY `s`. `form_depth`
  is the position-invariant MAX over the operands, so every rotation — by `shift % n` or by
  `shift / n` — recovers the SAME depth. Equivalent.
- **384:30 `% -> +` in `rotation_depth_structural`** — `s = shift % n` vs `shift + n`. Both feed
  `(i + s) % n`, and `(i + (shift % n)) % n == (i + (shift + n)) % n` because `shift % n ≡ shift ≡
  shift + n (mod n)` — the rotated array is BYTE-IDENTICAL. Equivalent.
- **474:21 `< -> <=` in `lattice_symmetric_over`** — the inner `shift < n_rot` bound. The extra
  shift `n_rot` (`= n_operands` for a non-degenerate config) is the IDENTITY rotation (`s = n_rot % n
  == 0`), whose recomputed depth equals `config_d`, so `rotation_depth(config, n_rot) < config_d` is
  false and the predicate is unchanged. Equivalent (an off-by-one whose extra step is the identity).

### graph.rs

- **295:18 `== -> !=`, 295:28 `&& -> ||`, 295:37 `!= -> ==` in `retract_from_source`** — the step-1
  channel-retire predicate `s == source && state != Retired`. `retract_from_source` ENDS with an
  unconditional `resync_channels(arena)` (step 3), which is the AUTHORITY: it re-derives EVERY
  non-Deprecated `Live` channel's state to `Active` iff its source is `Confirmed`, else `Retired`.
  Step 1 only ever sets `Retired` on `Live` channels, and resync overwrites that for every channel,
  so the END state of `overturn_node` (the only caller) is INDEPENDENT of the step-1 predicate. The
  step-2 EDGE drop is NOT resynced (no resync for edges) and IS observable — its `&& -> ||` flip
  (311:44) is killed above. Equivalent (a defensive pre-pass masked by the global resync).
- **490:26 `> -> >=` in `depth_walk`** — `if child > max_child`. A MAX-scan with `>=` replaces the
  running max with an EQUAL child on a tie → the returned maximum is identical for any edge set.
  Equivalent (the min/max-scan tie class).
- **511:18 `> -> >=` in `max_graph_depth`** — `if d > m`. Same MAX-scan tie argument: `>=` keeps the
  identical maximum depth on a tie. (The `> -> ==` and `> -> <` flips, which COLLAPSE the scan to 0,
  ARE substantive and killed above.) Equivalent.

### search.rs

- **412:52 `> -> >=` in `generate`** — the symmetric-duplicate skip `is_symmetric(relation) && i > j`.
  The enclosing double loop `continue`s on `i == j` (line 393) BEFORE this line, so `i != j` always
  holds here; `i > j` and `i >= j` therefore decide identically for every reachable `(i, j)`.
  Equivalent (the only differing case, `i == j`, is unreachable).

## TIMEOUT survivors — loop-counter non-termination (detected, not survived)

Each is a `+= -> *=` on a LOOP COUNTER that starts at 0: `0 *= 1 == 0`, so the counter never
advances and the loop NEVER terminates. A non-terminating mutant IS a detected behavioral change (the
program no longer halts); cargo-mutants records it as a TIMEOUT, which is counted DISTINCTLY from
`missed`/`survived`. No artificial `#[timeout]` is added — the timeout is the detection. (The
caught-on-viable bar is `caught / (caught + missed)`; timeouts are not "viable survivors".)

| file:line | mutation | function | loop |
|-----------|----------|----------|------|
| grammar.rs:238:11 | `+= -> *=` | `form_of` | `i *= 1` (0) freezes the `while i < GRAMMAR.len()` linear scan → never advances past slot 0 → non-terminating |
| grammar.rs:273:11 | `+= -> *=` | `all_arities_within` | `i *= 1` (0) freezes the `while i < GRAMMAR.len()` scan → non-terminating (GRAMMAR[0].arity 0 ≤ cap, never returns) |
| grammar.rs:306:11 | `+= -> *=` | `form_dependency` | `i *= 1` (0) freezes the `while i < operand_kinds.len()` scan → non-terminating for any non-empty operand slice |
| grammar.rs:389:11 | `+= -> *=` | `rotation_depth_structural` | `i *= 1` (0) freezes the `while i < n` rotate loop (n ≥ 1) → non-terminating |
| grammar.rs:479:19 | `+= -> *=` | `lattice_symmetric_over` | `i *= 1` (0) freezes the outer `while i < configs.len()` loop → non-terminating |
| grammar.rs:481:11 | `+= -> *=` | `lattice_symmetric_over` | `shift *= 1` (0) freezes the inner `while shift < n_rot` loop → non-terminating |

### The two `depth_walk` timeouts (graph.rs:488) — non-termination by uncontrolled recursion

| file:line | mutation | function | why it is a non-terminating / detected change |
|-----------|----------|----------|-----------------------------------------------|
| graph.rs:488:27 | `&& -> \|\|` | `depth_walk` | The recursion guard `from == id && is_live_node(arena, to)` becomes `from == id \|\| is_live_node(arena, to)` → the walk recurses on EVERY edge whose TARGET is live (regardless of `from`), exploding the branching factor across the whole edge set at every level. Over a cyclic / dense graph this blows the recursion / wall-clock past the 120s timeout — a detected behavioral change (timeout), not a survived equivalent. The non-mutated guard's correctness (only `from == id` children) is pinned by `dependency_depth_is_longest_dependson_chain_bounded_by_cap` and `depth_walk_is_bounded_even_with_a_cycle_no_panic`. |
| graph.rs:488:21 | `== -> !=` | `depth_walk` | `from == id` becomes `from != id` → the walk follows every edge NOT originating at the current node, again exploding the traversal across the graph at each level until the timeout fires. Detected as a timeout (behavioral change). |

## Method note (reusable)

The two M3 equivalence classes recur here: **(1)** `<`/`<=`, `>`/`>=` boundary flips on a CONTINUOUS
min/max scan (graph `depth_walk`/`max_graph_depth`) or an unreachable loop tail (grammar `form_of`,
`lattice_symmetric_over`); **(2)** index-arithmetic flips that stay a PERMUTATION (`rotation_depth`
`% -> /` / `% -> +`) leave a position-invariant MAX unchanged. NEW classes specific to this graph/
search logic: **(3)** a defensive pre-pass masked by a later authoritative re-derivation (the
`retract_from_source` step-1 channel retire masked by `resync_channels`); **(4)** `+= -> *=` on a
zero-initialized LOOP COUNTER → non-termination → TIMEOUT (a detection, documented not chased).
The SUBSTANTIVE kills needed PLANTED non-degenerate fixtures: a `cap == max-arity` boundary; a
4-operand config with the deep operand off position 0; a SECOND graph node so cross-node eviction /
retraction effects are observable; EXACT-value asserts (`max_graph_depth == 2`, `node_score == 241`)
instead of `<= cap` / ordering asserts; and calling the private `generate` / `sort_candidates_by_key`
/ `commit_best` / `anomaly_fixed_point` with crafted candidate vectors instead of relying on the
aggregate `step` invariants.
