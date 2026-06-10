# STATUS — snapshot (overwritten each checkpoint)

## ★★ VISION PIVOT (D-104, user 2026-06-10) — Ages becomes EVERY-WORLD CIVILIZATION. RESUME ON THE M4.
The user inverted the thesis: "I made a big mistake. I want every seed to generate a habitable world that spawns
civs." Confirmed: (1) REPLACE the believable census — rewrite the SPEC vision (every-world-civ is THE default;
AC-P5 demoted to an optional --realistic mode); (2) HARD GUARANTEE for ALL seeds (every seed habitable +
civ-spawning by construction; accepts forcing the climate outcome / flatter thermal diversity). This SUPERSEDES
D-103 + the AC-P5 rarity thesis. New milestone **M7.6 — EVERY-WORLD CIVILIZATION**. Plan: build/M7.6-PIVOT-PLAN.md.

## ★ NEXT-ACTION (M4 session — execute the PIVOT)
Decision contract: build/DECISIONS.md **D-104**. Plan + task breakdown: build/M7.6-PIVOT-PLAN.md. Sequence:
1. **M76-SPEC-REWRITE** (FIRST — locks the vision): rewrite SPEC.md §1 + acceptance to the new thesis (every seed
   -> habitable -> life -> >=1 developing civ; range lives in CHARACTER + civ TRAJECTORY, not in WHETHER life/civ
   appears). Define AC-CIV-01..04 (habitable / life / developing-civ / varied-trajectory for EVERY seed). Keep old
   AC-P5 text as the --realistic-mode spec.
2. **M76-HABITABILITY-GUARANTEE**: force every seed's climate into the habitable band (clamp luminosity; relax the
   D-096/D-097 snowball/runaway dead-end latches). Worlds vary WITHIN habitable.
3. **M76-ABIOGENESIS-GUARANTEE**: force abiogenesis to fire every world -> life always originates + persists.
4. **M76-CIV-GUARANTEE**: force >=1 civ to emerge early + develop on every world (inverse of M7.5 rarity: lower
   civ_density_secondary_threshold + raise civ_emergence_rate; couple to TICK-BUDGET runway). Flourish levers
   (already default) make it develop.
5. **M76-ACCEPTANCE**: new corpus suite asserting AC-CIV-01..04 for EVERY seed (replaces AC-P5; old tests ->
   --realistic). The milestone gate.
6. **M76-MODES**: repurpose the RECALIBRATE WIP profile-selector -> default=every-world-civ, --realistic=old census.
7. THEN CONT-* (continuous sim, re-framed for a guaranteed-civ world) -> milestone close (CODEMAP, full suite,
   MUTATION [feasible on M4], runtime smoke, the new AC-CIV acceptance, AUDIT) -> M8 TUI.

## ★ DISPOSITION OF THE RECALIBRATE WIP (commit 8a62a80, now SUPERSEDED-BY-PIVOT)
The tree at HEAD carries the RECALIBRATE WIP. Under the pivot:
- KEEP: the flourish levers graduated to provisional() default (collapse_gpp 100, tech_resource_floor 0.05) — a
  civ developing once it exists is CORRECT for the pivot.
- REPURPOSE: the header-encoded constants-profile selector + the CLI flag (cli/edge/world/tellings edits) become
  the M76-MODES --realistic switch (default becomes the every-world-civ table, not provisional-rarity).
- MOOT: the AC-P5 golden updates in the WIP (AC-P5 is demoted). The M76-ACCEPTANCE suite replaces them.
- The recalibrate_probe.rs example is still useful (measures bands at a profile) — reuse it for AC-CIV verification.
M75-RECALIBRATE is marked SUPERSEDED in BACKLOG; its valid parts fold into M7.6.

## ★ ENV-CHANGE (x86 container -> M4 ARM64)
- CROSS-ARCH DETERMINISM: reproducibility is (seed, constants, BUILD); header carries build_platform_fp because FP
  differs by arch. x86 records will NOT byte-match ARM64 records, but each machine is INTERNALLY reproducible
  (same seed -> same record). Determinism goldens are RELATIVE (run-twice, L307) -> arch-portable. If a golden pins
  an x86-specific value, re-baseline on the M4 (arch artifact, not a logic regression).
- Reinstall cargo-deny + cargo-mutants. Rust 1.94.1 (rust-toolchain.toml pins it). The M4 makes the heavy gates
  (deep census, mutation) feasible at milestone close.

## TASK STATE: M7.5 mechanism 8 done (critic-clean) + M75-RECALIBRATE SUPERSEDED-BY-PIVOT. M7.6: 6 pending +
CONT-* 5 pending. Overall ~137/154 done. NO GitHub CI (D-053). Decisions thru D-104. Learnings thru L127.
Schema at 8a62a80: constants_schema 16, feed_schema 4, HEADER_SCHEMA_VERSION 2 (+ profile-selector).

## M7.5 MECHANISM (preserved — the pivot's foundation; all critic-clean)
A civ that emerges persists ~46 ticks, builds a 3-tool kit, feels distinct (trade/war/collapse seams), scales to
128 with a 40x-faster clone (Arc-COW), runs at configurable length (--steps), reads time in orbits. The pivot
supplies the OTHER half: force habitability + abiogenesis + civ-emergence so EVERY seed gets a developing civ.

## INFRA / PROCESS (carry forward)
- CLEANUP/WIRING WORKLIST: build/DEAD-CODE-AND-PROPAGATION-AUDIT.md (2026-06-10 review) — dead pub code +
  TRADE_DECISION_BASE to DELETE (CLEANUP-DEAD-PUB); knowledge-graph topology to PROJECT before M8
  (PROJ-KNOWLEDGE-GRAPH); census levers stay reserved for --realistic (M76-MODES). Fix from a future session.
- Origin is the SOLE source of truth; PUSH after EVERY commit. cargo: never `timeout`-wrap `cargo test`; never two
  concurrent `cargo test`; foreground, background heavy harnesses + read the log.
- COLLISION HAZARD: crates/constants/src/lib.rs (Header/schema/levers) + edge/projection.rs -> serialize tasks
  touching them. Speed policy D-060 (per-wave tests = changed crate; full workspace at milestone; inline-resolve
  MINOR/NIT + re-gate; fresh re-review only on round-1 BLOCKER/MAJOR).
