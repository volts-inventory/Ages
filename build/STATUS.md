# STATUS — snapshot (overwritten each checkpoint)

## ★ PAUSED MID-M75-RECALIBRATE — RESUME ON THE STRONGER MACHINE (M4) TO RUN THE AC-P5 CHECK AT MAX
M7.5 (CIVILIZATION RICHNESS) is ~93% done. The civ-flourish MECHANISM is COMPLETE + critic-clean (8 waves:
SPARSE-BIOSPHERE, CIV-CEILING=128, CIV-PERSISTENCE, TECH-PREREQ, ON-CIV-HOTLOOPS[profile-satisfied], CLONE-COW
[40x], TICK-BUDGET, ORBITAL-TIME, STOCHASTIC-SEAMS). The TERMINAL task M75-RECALIBRATE is CODE-COMPLETE but its
AC-P5 census verification is PENDING — deferred to a stronger machine (this container is only 4-core/2.1GHz;
user moving to a 24GB M4). Last commit: 8a62a80 (the RECALIBRATE WIP checkpoint — compiles, fmt, harnesses green).

## ★ NEXT-ACTION (M4 session — do this FIRST after STARTUP/reconcile)
RECALIBRATE is in_progress at commit 8a62a80. Decision contract: build/DECISIONS.md **D-103** (refined Option A:
rarity stays calibrated; flourish-once-emerged GRADUATES to default GATED on AC-P5 holding; --civ-rich = opt-in
abundant). The code is done; RUN THE VERIFICATION AT MAX:
1. Reinstall gate tools (fresh machine): `cargo install cargo-deny cargo-mutants`.
2. Measure BASELINE vs GRADUATED bands on the REAL census (L106) AT MAX corpus using the committed tool:
   `cargo run --release -p ages-harness-census --example recalibrate_probe -- provisional 4096`
   and `... -- civ_rich 4096` (or 1024/2048 if 4096 is slow even on the M4). The current tree ALREADY has the
   graduated levers in provisional() (collapse_gpp 100.0, tech_resource_floor 0.05), so to get the TRUE pre-
   graduation BASELINE you must temporarily revert those two values OR `git stash`/compare against commit
   8df86d8 (the pre-graduation state). Compare: do AC-P5-01 (Dead/Frozen/Boiled/Microbial) + AC-P5-02
   (Intelligence rarity floor ~0.03) HOLD with the graduation? Hypothesis (analysis): YES — emergence rarity is
   set UPSTREAM (the ~3% civ-bearing worlds via the emergence threshold, UNCHANGED), and the flourish levers are
   DOWNSTREAM (persistence+tools), so the Intelligence RATE shouldn't move — only those rare civs now flourish
   instead of flicker. has_intelligence (harness/census/src/lib.rs:874) = n_civ>0 AND (tools OR confirmed
   knowledge); graduation makes the OR both-true on the SAME worlds, not rate-changing.
3. Also run the `#[ignore]`d AC-P5 tests at max (`cargo test -p ages-harness-census -- --ignored`) + the active
   band tests + standing acceptance.
4. IF bands HOLD: graduation succeeds -> dispatch a FRESH CRITIC on the RECALIBRATE diff (8a62a80 vs 8df86d8 —
   focus: --civ-rich reproduce round-trip byte-identity, the header profile-selector encoding, the golden
   updates are legit-not-masking-regression, neutral discipline), then mark M75-RECALIBRATE DONE.
5. IF a band SHIFTS: D-103 fallback — re-tune the lever values within bounded effort, ELSE REVERT the provisional()
   graduation (collapse_gpp->0.0, tech_resource_floor->1.0) AND the golden updates in this checkpoint (they were
   updated FOR the graduated default — revert together), keep flourish behind --civ-rich only, document.
6. THEN proceed to the CONT-* arc (continuous/open-ended sim — see build/M7.5-PLAN.md Part 2): CONT-LOOP,
   CONT-STREAMING, CONT-REPRODUCE, CONT-ACCEPTANCE, CONT-PHYSICS -> milestone close (CODEMAP regen, FULL suite,
   MUTATION on M7.5 code [now feasible on the M4], runtime smoke, AUDIT loop) -> then M8 TUI.

## ★ ENV-CHANGE NOTES (x86 container -> M4 ARM64)
- CROSS-ARCH DETERMINISM: Ages reproducibility is (seed, constants, BUILD); the header carries build_platform_fp
  precisely because FP results differ across architectures. So x86 records will NOT byte-match ARM64 records, and
  vice versa — but each machine is INTERNALLY reproducible (same seed -> same record on that machine). The
  determinism goldens are RELATIVE (run-twice / parallel-vs-serial byte-identity, L307) -> arch-PORTABLE, stay
  valid on ARM. WATCH FOR any golden that pins an x86-specific value/hash (should be none per L307; if one
  surfaces on ARM it's an arch artifact, re-baseline it on the M4, not a logic regression).
- Reinstall cargo-deny + cargo-mutants each fresh machine. Rust 1.94.1 toolchain (rust-toolchain.toml pins it).
- The M4 makes the DEFERRED heavy gates feasible: the DEEP 4096-world AC-P5 floor + MUTATION testing on M7/M7.5
  code (both were infeasible on the 4-core box) -> run them at the milestone-close gate.

## TASK STATE: M7.5 8 done, 1 in_progress (M75-RECALIBRATE, code-complete/verify-pending), 5 pending (CONT-*).
Overall ~137/148 done. NO GitHub CI (D-053) — all gates local. Decisions thru D-103. Learnings thru L127.

## CIV-RICHNESS RESULT (mechanism, all critic-clean)
A rare emerged civ now: persists ~46 ticks (was 1-3, CIV-PERSISTENCE collapse-gpp lever), builds a 3-tool kit
(was 0, TECH-PREREQ resource-floor lever), feels distinct (STOCHASTIC-SEAMS trade/war/collapse variety),
scales to 128 civs (CIV-CEILING) with a 40x-faster clone (CLONE-COW Arc-COW knowledge arenas), runs at
configurable length (TICK-BUDGET --steps, header-encoded reproduce), and reads time in its own orbits/days
(ORBITAL-TIME). All behind neutral-default levers; civ_rich() profile + --civ-rich flag = the abundant opt-in.
RECALIBRATE graduates the flourish (not the abundance) to the shipped default, pending the AC-P5 confirmation.

## INFRA / PROCESS (carry forward)
- Container restarts frequent -> origin is the SOLE source of truth; PUSH after EVERY commit.
- cargo: NEVER wrap `cargo test` in `timeout` (orphans -> CPU starvation); NEVER two concurrent `cargo test`
  (target-lock deadlock). Foreground; background heavy harnesses + read the captured log.
- COLLISION HAZARD: crates/constants/src/lib.rs (Header/schema/levers) + edge/projection.rs (project_header vs
  project_renderstate) -> serialize tasks touching them.
- Schema state at 8a62a80: constants_schema (CURRENT_SCHEMA_VERSION) 16; feed_schema 4; HEADER_SCHEMA_VERSION 2
  (+ the RECALIBRATE profile-selector — verify its version handling on resume). Speed policy D-060.
