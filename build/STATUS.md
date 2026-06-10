# STATUS — snapshot (overwritten each checkpoint)

## ★ ACTIVE MILESTONE: M7.5 — CIVILIZATION RICHNESS (+ folded-in CONTINUOUS SIM). M7/P5 DONE+MERGED.
M7 (the believable AC-P5 census) is COMPLETE + MERGED (PR #16 -> main). The user opened **M7.5** post-M7:
make civilizations ABUNDANT + LIVING + TECH-DEVELOPING — support 100+ civs that emerge early, persist a
normal tick span, and build tools. Plan: build/M7.5-PLAN.md. The M8/TUI pause directive does NOT block M7.5
(M7.5 was opened by the user after M7; M8/TUI is the NEXT milestone after M7.5).

## NEXT-ACTION
Continue the M7.5 BUILD LOOP. Sequence (dependency-ordered):
1. DONE  M75-SPARSE-BIOSPHERE (commit 7c57d00; sparse lineage census, feed schema 3->4, critic-clean).
2. IN_PROGRESS  M75-CIV-CEILING (raise CIV_CEILING 64->128, D-100; implementer running).
3. M75-TECH-PREREQ (0-tools fix: the GAP-A-style unfed confirmed-knowledge subgraph) + M75-CIV-PERSISTENCE
   (stillborn fix: civs emerge early + persist a normal span) — the flourish fixes.
4. M75-ON-CIV-HOTLOOPS (true O(n) civ hot loops — neighbor-gated relations + O(claimed) influence arena).
5. M75-STOCHASTIC-SEAMS (optional richness: wire reserved draw purpose_tags) ; M75-TICK-BUDGET
   (configurable header-encoded run length) ; M75-ORBITAL-TIME (time in planet orbits/days).
6. M75-RECALIBRATE (terminal DECISION: abundant-civ default vs opt-in civ-rich config; re-run AC-P5 calib).
7. CONT-* (continuous/open-ended sim — folded into M7.5): CONT-LOOP, CONT-STREAMING, CONT-REPRODUCE,
   CONT-ACCEPTANCE, CONT-PHYSICS. Then milestone close (CODEMAP regen, full suite, mutation, smoke, AUDIT).
8. After M7.5 -> M8 INTERACTIVE TUI (REQUIREMENTS-TUI.md).

## TASK STATE (M7.5): 1 done, 1 in_progress, 12 pending (M75-* + CONT-*). Overall 124/147 done.

## INFRA / PROCESS NOTES (carry forward)
- Container restarts are frequent -> origin is the SOLE source of truth; PUSH after EVERY commit.
- cargo gotchas: NEVER wrap `cargo test` in `timeout` (orphans the test binary -> CPU starvation); NEVER run
  two `cargo test` invocations concurrently (target build-lock deadlock). Run plainly, let it finish.
- Reinstall cargo-deny + cargo-mutants each fresh container (done this session: deny 0.19.8, mutants 27.1.0).
- The civ engine is O(n_civ^2); keep civ_emergence_rate LOW until M75-ON-CIV-HOTLOOPS lands.
- Toolchain Rust 1.94.1. NO GitHub CI / Actions / workflows (D-053) — all gates local.
- Decisions thru D-100. Learnings thru L118 (+ in-flight). Speed policy (D-060): per-wave tests = changed
  crate(s), full workspace at milestone; inline-resolve MINOR/NIT + re-gate = CLEAN; fresh re-review round
  only on round-1 BLOCKER/MAJOR.

## KEY CARRY-FORWARD CONTEXT
- Conservation/determinism (NF-1/NF-2): every hazard additive behind its lever; neutral lever => byte-identical;
  population moves via paired transfer_population only; all draws seed-addressed; each hazard its own purpose_tag.
- feed_schema_version is RENDER-axis only (excluded from canonical_bytes, D-054); civ_ceiling IS in
  canonical_bytes (content-fp moves when raised — expected, D-100). Goldens are RELATIVE (run-twice / split),
  not pinned hex (L307) -> they stay green across content-fp moves.
- DEFERRED (fold into M7.5/M8 close): mutation testing on M7 code (cargo-mutants, hours); a single unbroken
  full-workspace `cargo test` run (chunk-verified green, container restarts prevented one ~25-min pass).
