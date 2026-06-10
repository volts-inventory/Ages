# STATUS — snapshot (overwritten each checkpoint)

## ★ NEXT-ACTION
Awaiting user scope decision on the runtime campaign (D-107): pursue the allocation-churn fix #3 now
(big, byte-identical: reduce per-step malloc/free in step_with_grid — the COW WorldState clone + per-step
buffers, scaling with civ count) vs checkpoint perf (2 wins landed) and proceed to verify the M76 guarantee
chain at a small corpus (N=8, ~few min). Then continue: M76-ABIOGENESIS -> M76-CIV -> M76-ACCEPTANCE ->
M76-MODES; plus CONT-*, PROJ-KNOWLEDGE-GRAPH, BEATS-EMIT, CLEANUP-DEAD-PUB (all folded into M7.6, D-108).

## ★ THESIS (D-104 + D-106): any seed -> a UNIQUE, habitable, civ-bearing world
Mechanism = constrain genesis luminosity into the habitable basin (luminosity_spread=0.10 in civ_rich,
keep climate_feedback_gain=0.95 — physics ON, no flattening). NOT rejection sampling, NOT forcing/disabling
physics. Old rare-census -> opt-in --realistic mode. Habitability code-complete; corpus PASS pending fast verify.

## ★ RUNTIME CAMPAIGN (D-107) — user opened it ("fix it... move to other fixes for runtime too")
PROFILE-FIRST corrected my wrong O(n^2)-civ hypothesis. Measured hot path was ages_science::graph::depth_walk
(~50% engine CPU via TechnologyEngine::realized_arms_of).
- PERF-TECH-DEPTHWALK (DONE, byte-identical): memoized depth_walk (adjacency + DFS longest-chain, cycle-guard);
  proven by a differential fuzz vs retained naive oracle + same_seed_is_byte_identical.
- PERF-REPROFILE fix#2 (DONE, byte-identical): hoisted the memo out of the per-node loop (dependency_depth_memo
  + _cached); dependency_depth eliminated as a hot spot (2000->20 samples).
- REMAINING (fix#3, pending decision): wall-time is ALLOCATION-BOUND — full-tree sample shows step_with_grid
  dominated by libsystem_malloc (_nanov2_free/_malloc_zone_malloc/_free), i.e. per-step alloc/free churn from
  the COW clone + per-step buffers, scaling with civ count (up to 128 civs x 64 cells x 192 steps). civ_rich
  ~30-60s/world (variable) vs provisional 0.21s/world. Fix = byte-identical allocation reuse (bigger effort).

## TASK STATE: M7.6 = 16 tasks. done: SPEC-REWRITE, PERF-TECH-DEPTHWALK. in_progress: HABITABILITY (code-
## complete, verify pending), PERF-REPROFILE. pending: ABIOGENESIS, CIV, ACCEPTANCE, MODES, 5x CONT-*,
## PROJ-KNOWLEDGE-GRAPH, BEATS-EMIT, CLEANUP-DEAD-PUB. Decisions thru D-108. NO GitHub CI (D-053).

## INFRA (carry forward)
- Cargo is ORCHESTRATOR-ONLY (subagents sandbox-denied). Orchestrator runs ALL gates + profiles.
- Census is milestone-gate-class cost; use small corpus (N=8) per-wave, full N=64 at gate, in --release.
- COLLISION HAZARD: constants/lib.rs, edge/projection.rs -> serialize. Speed policy D-060.
