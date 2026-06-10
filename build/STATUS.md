# STATUS — snapshot (overwritten each checkpoint)

## ★ NEXT-ACTION
Runtime campaign (D-107) COMPLETE — 5 byte-identical fixes committed (see below). Resume the M7.6 build:
verify M76-HABITABILITY (code-complete, D-106) on a SMALL corpus (civ_rich N=8 via recalibrate_probe, ~few
min now), then M76-ABIOGENESIS -> M76-CIV -> M76-ACCEPTANCE -> M76-MODES; then CLEANUP-DEAD-PUB,
PROJ-KNOWLEDGE-GRAPH, BEATS-EMIT, CONT-* ; milestone close (CODEMAP, full suite, mutation, smoke, AC-CIV
acceptance, AUDIT). Use small corpus per-wave, full N=64 at the gate, always --release.

## ★ THESIS (D-104 + D-106): any seed -> a UNIQUE, habitable, civ-bearing world
civ_rich profile: luminosity_spread=0.10 (genesis luminosity in the habitable basin), climate physics ON
(no flattening). Old rare-census -> opt-in --realistic. Habitability code-complete; corpus PASS still TODO.

## ★ RUNTIME CAMPAIGN (D-107) — DONE, all byte-identical (same_seed + reproduce golden + suites green)
Profile-first (corrected a wrong O(n^2)-civ hypothesis). Fixes:
1. depth_walk memoized (adjacency+DFS, cycle-guard) — removed exponential walk.
2. hoist depth memo out of per-node loop (dependency_depth_memo/_cached).
3. zero-alloc longest_chains (fixed-array CSR + [_;H] buffers) — killed its malloc churn.
4. inactive-(cell,civ) skip in technology+science (sparsity; has_confirmed_node / no-observables).
5. PARALLELIZE Science engine per-cell loop (thread::scope + split_at_mut, no unsafe) — ~2.45x wall-clock
   on heavy seeds (real 173s/user 424s for civ_rich N=2). BYTE-IDENTICAL for any partition count.
CEILING: Amdahl — Technology is SEQUENTIAL BY DESIGN (intentional intra-step shared-`arms` resource
contention, L149) so it cannot be parallelized byte-identically. ~2.45x is near the parallel-fraction limit
for technology-heavy seeds; science-heavy seeds gain more. Further speedup would require changing the
contention model (NOT byte-identical) or reducing default workload (product change) — deferred decisions.

## TASK STATE: M7.6 = 16 tasks. done: SPEC-REWRITE, PERF-TECH-DEPTHWALK, PERF-REPROFILE. in_progress:
## M76-HABITABILITY (code-complete, verify pending). pending: ABIOGENESIS, CIV, ACCEPTANCE, MODES, 5x CONT-*,
## PROJ-KNOWLEDGE-GRAPH, BEATS-EMIT, CLEANUP-DEAD-PUB. Decisions thru D-108. NO GitHub CI (D-053).

## INFRA: cargo is ORCHESTRATOR-ONLY (subagents sandbox-denied) — orchestrator runs ALL gates + profiles.
## Census is gate-class cost; small corpus per-wave, N=64 at gate, --release. COLLISION: constants/lib.rs,
## edge/projection.rs -> serialize. RNG is stateless-per-coordinate (enables safe parallelism).
