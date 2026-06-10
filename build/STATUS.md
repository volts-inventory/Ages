# STATUS — snapshot (overwritten each checkpoint)

## ★ ACTIVE MILESTONE: M7.5 — CIVILIZATION RICHNESS (+ folded-in CONTINUOUS SIM). M7/P5 DONE+MERGED.
M7 merged (PR #16). M7.5 makes civs ABUNDANT + LIVING + TECH-DEVELOPING. The flourish MECHANISM is now
DELIVERED (civs emerge early, persist ~46 ticks, build a 3-tool kit, ceiling 128, clone 40x faster). All fixes
behind NEUTRAL-DEFAULT levers (D-101) so the M7 AC-P5 baseline stays byte-identical; the default flip is the
terminal M75-RECALIBRATE decision. M8/TUI follows M7.5.

## NEXT-ACTION — continue the M7.5 BUILD LOOP (dependency-ordered)
DONE: M75-SPARSE-BIOSPHERE (feed 3->4), M75-CIV-CEILING (128, D-100), M75-CIV-PERSISTENCE (collapse-gpp lever,
schema 13->14), M75-TECH-PREREQ (tech_resource_floor lever, schema 14->15), M75-ON-CIV-HOTLOOPS (profile-
satisfied, D-102: civ loops are 0.8% of tick — no change), M75-CLONE-COW (Arc-share knowledge arenas, clone
42ms->1.06ms ~40x, byte-identical).
IN_PROGRESS: M75-TICK-BUDGET (configurable header-encoded run length; --steps; reproduce reads recorded n_steps;
neutral default 192 = byte-identical).
PENDING (sequence): M75-ORBITAL-TIME (time in orbits/days, world/event.rs + tellings) -> M75-STOCHASTIC-SEAMS
(optional richness: wire reserved civ draw purpose_tags behind a neutral lever) -> M75-RECALIBRATE (TERMINAL
decision: abundant-civ default vs opt-in civ-rich; re-derive AC-P5 if default flips) -> CONT-LOOP / CONT-
STREAMING / CONT-REPRODUCE / CONT-ACCEPTANCE / CONT-PHYSICS (continuous/open-ended sim) -> milestone close
(CODEMAP regen, full suite, mutation on M7.5 code, runtime smoke, AUDIT loop) -> then M8 TUI.

## TASK STATE: M7.5 6 done, 1 in_progress, 8 pending (incl. new M75-CLONE-COW). Overall ~133/148 done.

## INFRA / PROCESS (carry forward)
- Container restarts frequent -> origin is the SOLE source of truth; PUSH after EVERY commit.
- cargo: NEVER wrap `cargo test` in `timeout` (orphans test binary -> CPU starvation); NEVER two concurrent
  `cargo test` (target lock deadlock). Foreground, let finish. Heavy harnesses (determinism/conservation/
  census) take ~2-6 min each — background them and read the captured log.
- cargo-deny 0.19.8 + cargo-mutants 27.1.0 installed this session (reinstall each fresh container).
- ★ COLLISION HAZARD: crates/constants/src/lib.rs (Header + schema versions + levers) — SERIALIZE any two
  tasks that touch it. edge/projection.rs (project_header vs project_renderstate) also a shared file.
- Toolchain Rust 1.94.1. NO GitHub CI/Actions/workflows (D-053) — all gates local.

## KEY CARRY-FORWARD
- The M7.5 lever discipline (D-101): each civ-flourish fix is a neutral-default lever (default reproduces M7
  byte-identical); a `ConstantsTable::civ_rich()` profile activates flourishing (density 0.05, collapse_gpp
  100.0, tech_resource_floor 0.05). civ_rich is NOT the shipped default yet (RECALIBRATE decides).
- Schema versions: constants_schema 15 (CURRENT_SCHEMA_VERSION), feed_schema 4 (->5 if TICK-BUDGET bumps it).
  feed_schema is RENDER-axis only (excluded from canonical_bytes, D-054); civ_ceiling/levers ARE in
  canonical_bytes (content-fp moves, expected). Goldens RELATIVE (run-twice/split), not pinned hex.
- DEFERRED (fold into milestone close): mutation testing on M7/M7.5 code (cargo-mutants, hours); a single
  unbroken full-workspace `cargo test` run (chunk-verified green; container restarts prevented one pass).
- Decisions thru D-102. Learnings thru L123 (+ in-flight). Speed policy (D-060): per-wave tests = changed
  crate(s); full workspace at milestone; inline-resolve MINOR/NIT + re-gate = CLEAN; fresh re-review round
  only on round-1 BLOCKER/MAJOR.
