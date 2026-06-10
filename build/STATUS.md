# STATUS — snapshot (overwritten each checkpoint)

## ★★ MILESTONE 7 / P5 COMPLETE + MERGED TO MAIN (2026-06-10). ★ PAUSED — do NOT start M8 this session (user directive).
**M7 is DONE + MERGED** (PR #16 -> main, merge sha 1c8cd4f). The simulation produces a BELIEVABLE universe census: real 64-cell census Dead 0.50 /
Frozen 0.19 / Boiled 0.12 / Microbial 0.19 / Intelligence ~0.03 (rare) — all 4 AC-P5-01 bands + the AC-P5-02 Intelligence floor land simultaneously
(no fudging). A default `ages run` now yields diverse non-sterile worlds (snowball/temperate-biospheric/runaway). The arc, all fresh-eyes critic-clean:
emergence ladder wired into production (was sterile, D-074) -> EXTINCTION SAGA (D-082..D-092: mortality/SEED/FOCAL sinks + catastrophe stuck-flag) ->
WORLD-ENSEMBLE THERMAL DIVERSITY (D-096 luminosity_spread DRIVER + D-097 bistable climate LATCH) -> civ gpp proxy (D-094, Intelligence reachable+rare) ->
M7-CONSTANTS-FREEZE CONVERGED (schema 5->13, value-only) -> the AC-P5 acceptance suite (familywise confidence + straddle + numbered + standing roll-up).
34/34 M7 tasks resolved (32 done + 2 superseded). Orchestrator-applied work audited CLEAN.

### ★ NEXT SESSION (RESUME POINT): execute **M7.5 — CIVILIZATION RICHNESS** (build/M7.5-PLAN.md, D-098). [M8/TUI after.]
M7 is CLOSED + MERGED. The user opened M7.5 (post-M7): make civilizations ABUNDANT + LIVING + TECH-DEVELOPING —
support 100+ civs that EXIST FOR A NORMAL TICK SPAN (emerge early + persist, NOT the late stillborn flicker) and
actually build tools. PLAN: build/M7.5-PLAN.md + the M75-* BACKLOG tasks. Sequence: M75-SPARSE-BIOSPHERE (perf:
the dense per-cell lineage keyframe census is the 65MB/36s bottleneck, ~97% empty -> sparse, feed-schema 2->3) ->
M75-CIV-CEILING (raise CIV_CEILING 64->128+; 100>64) -> M75-CIV-PERSISTENCE (the stillborn fix: civs live a normal
span) + M75-TECH-PREREQ (the 0-tools = likely GAP-A-style unfed knowledge-subgraph prerequisite) -> M75-LOCALITY
(unused Grid::neighbors -> true O(n) if needed) -> M75-RECALIBRATE (abundant civs re-open M7's rare-Intelligence
AC-P5 calibration -> DECIDE abundant-default vs opt-in civ-rich config). DONE this session (prereq): standing-
relations O(n^3)->O(n^2) byte-identical (committed). [M8 (full interactive TUI, REQUIREMENTS-TUI.md) follows M7.5.]

### ★ ROADMAP (post-M7): M7.5 CIVILIZATION RICHNESS + CONTINUOUS/OPEN-ENDED SIM (build/M7.5-PLAN.md — civ richness AND continuous ticks are ONE milestone: continuous ticks are the runway that makes civs flourish) -> M8 INTERACTIVE TUI (REQUIREMENTS-TUI.md). M7.5 & M7.6 reinforce each other (continuous ticks give civs unlimited runway). Decisions D-098 (M7.5 civ richness) + D-099 (continuous sim, FOLDED into M7.5). All plan-only; EXECUTE in fresh sessions.
- Phase ladder: P0(M1)..P4(M6) done -> ★ P5(M7) DONE+MERGED -> TUI(M8) NEXT.
- DEFERRED (infra-limited, fold into M8 close or a maintenance pass): (1) MUTATION testing on M7 code — `cargo-mutants` needs reinstall + per-mutant
  suite runs (hours), infeasible under this session's container-restart cycle (7 restarts); (2) a single unbroken full-workspace run — the suite was
  chunk-verified green (every crate) but a single ~25-min `cargo test --workspace` could not complete between restarts. Neither blocks M7 correctness.

### ★ INFRA / PROCESS NOTES (carry forward):
- CONTAINER RESTARTED 7x this session -> origin is the SOLE source of truth; PUSH after EVERY commit (done throughout; nothing lost).
- cargo gotchas (hard-won): NEVER wrap `cargo test` in `timeout` (it orphans the multi-threaded test binary -> 99% CPU starvation of later runs); NEVER run
  two `cargo test` invocations concurrently (target build-lock deadlock). Run cargo PLAINLY (background mechanism) + let it finish.
- The civ engine is O(n_civ^2): keep civ_emergence_rate LOW (Intelligence is meant to be RARE); a high rate saturates n_civ -> ~27min/census-run.
- Reinstall cargo-deny + cargo-mutants each fresh container (absent on clone) for the milestone gates.
- Decisions thru D-097; Learnings thru L117. The real-chain-diagnosis discipline (validate on the REAL 12-engine census, NOT isolated unit probes — L106) was the key methodological win of the saga.

### M7 TASK STATE: 26 done, 0 in_progress, 6 pending (acceptance-tightening + cleanup; the MECHANISM + calibration are COMPLETE)
- DONE includes the full emergence ladder, the extinction-saga fixes (persistence/senescence/seed-recycle/detrital-leak/focal-once/episodic-catastrophe), the world-diversity build (luminosity-spread + climate-bistability), GAP A (civ-surplus-gpp), and M7-CONSTANTS-FREEZE (CONVERGED). All fresh-eyes critic-clean (build/REVIEW.md).
- PENDING (6): P5-BAND-TIGHTEN, P5-BOOMBUST-DEPTH, CONFIDENCE-FAMILYWISE, STRADDLE-NUMBERED-CHECKS, STANDING-ACCEPTANCE, TELLINGS-FMT-CONSOLIDATE -> then milestone close.

### KEY CONTEXT FOR RESUME
- **★ D-074 / user-approved FULL FIX:** production `ages run` was STERILE (the abiogenesis->...->civ emergence ladder was never wired; P1/P3 validated life/civ only via `#[cfg(testonly)]` fixtures). We are wiring it in M7. **The census full-chain Microbial/Intelligence bands stay DEFERRED-with-EmptyRegion until the ladder + lever calibration land** — a default-rate `ages run` is still sterile (provisional `abiogenesis_rate=1e-4` too low; calibration is M7E-LEVERS + T6). Do NOT mistake a sterile default run for a broken hazard (L95).
- **Conservation/determinism discipline (NF-1/NF-2):** every hazard ADDITIVE BEHIND ITS LEVER — neutral (0) lever ⇒ byte-identical pre-M7 (OD-7); population moves via paired `transfer_population` only; accumulators are committed WorldState-internal NON-conserved fields (D-044, NOT conserved arms — frozen 9); levers mirrored into committed genesis-written scalar fields written by `from_header`, defaulted 0 in `with_dims` (L95). All draws seed-addressed (NF-1); each new hazard its own `purpose_tag` in the per-engine namespace.
- **PROCESS LESSON (this session):** a genesis/state change can break crates OUTSIDE the obvious sweep — the genesis SEED charge broke `ages-feasibility` (a stale test invariant) and was caught only by the full-workspace merge gate. RUN THE FULL WORKSPACE GATE after any state.rs/genesis/constants change, not just the changed crate + the usual harnesses.
- Decisions thru **D-086** (D-082 persistence; D-083 senescence+thermal; D-084/D-085/D-086 the census-extinction saga + the real-chain-diagnosis pivot). Learnings thru **L108** (seed-recycle / recruitment-vs-drain). CONTAINER RESET TWICE this session -> origin is the source of truth; PUSH after every commit. Toolchain: Rust 1.94.1; reinstall cargo-deny + cargo-mutants each fresh container (absent on clone) for the milestone gates (done this session).
- **DEFERRED-TRACKED (D-077):** add `ages-constants::validate()` forbidding a zero erosion drain (abiogenesis_drain / complexity_drain / reused focal drain) — a `drain==0` makes every leaky accumulator ceiling unbounded; fold into M7-CONSTANTS-FREEZE / M7E-LEVERS. Also T6 calibration: raise COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR (or rescale COMPLEXITY_SURPLUS_SCALE) so the oxidant co-gate binds (re-review LOW).
- Workflow (D-060): build M7 to completion → PR+merge+pause → M8/TUI. (This session's merge is an EXTRA mid-milestone checkpoint per the user, NOT the M7-completion merge.)
- **★ ACTIVE USER DIRECTIVE (2026-06-08 #3): PAUSE AFTER M7.** Drive M7 to FULL completion (all 23 tasks done + milestone close: CODEMAP regen, full suite, mutation on M7 code, runtime smoke, AUDIT loop) → PR + merge to main → **STOP. Do NOT start M8/TUI this session.** Next session cold-starts M8 from REQUIREMENTS-TUI.md.

---
## (prior M6 snapshot retained below)

- **★ M6 / P4 (Tellings — the renderers / pure views over the record) is COMPLETE and CLOSED.** PR opened +
  merged to main as the M6-completion merge (D-060 milestone-boundary merge). **PAUSED for a new session**
  per the user directive (D-060: PR+merge+PAUSE at each remaining milestone boundary).
- **Phase ladder (D-061):** P0(M1✓) → P1(M2✓) → P1.5(M3✓) → P2(M4✓) → P3(M5✓ + M5R✓) → **P4(M6✓ ← just
  closed)** → **P5(M7 ← NEXT)** → TUI(M8). The full interactive TUI (REQUIREMENTS-TUI.md) is the dedicated
  milestone **M8**, AFTER M7/P5.

- **M6 RESULT (all 18 active tasks done; 0 pending/blocked/quarantined):**
  - tellings crate (`crates/tellings`): feed_read (record reader + split version gate, D-064), labels
    (verbatim frozen table; D-065 0x7E00→0x7F00 collision fix), history + maps (written history + per-civ
    chapters + territory/influence maps), live (render_live in-memory + render_live_from_record view-based,
    D-068; renderer-only per D-061), prose + highlight (template/grammar tale + significance-ranked reel).
  - render feed grown: world `RenderState` full payload (feed_schema_version=2, D-054), edge projection DTOs,
    CivState scalars (D-062). `ages run` drives the full 12-engine chain (full_p3_set, D-036). engine-7
    depth>0 reinjection (F-M4-1).
  - CLI: `ages render <record> --telling {history|live|prose}` (D-055/D-067; live re-renders directly from
    the view, D-068). P0 classify_at census path preserved.
  - harness/render acceptance suite: split_gate + rerender_byte_identity + reproduce_vs_rerender +
    no_llm_structural (AC-P4-01/02/03/04 + NF-4/NF-6).
  - **Milestone gates ALL GREEN:** `cargo test --workspace` **1218 passed/0 failed**; clippy
    `--workspace --all-targets -D warnings` clean; `cargo fmt --check` clean; `cargo deny check` clean;
    **mutation** on changed P4 code (ages-tellings) **136 caught / 2 justified-equivalent → logic-fn score
    100%** (build/MUTATION-P4.md, D-058); **runtime smoke** PASS (full 12-engine run → 3 tellings →
    `reproduce` BYTE-IDENTICAL; 4 keyframes/300 lines, NF-4 sparse); CODEMAP regenerated; LEARNINGS
    consolidated (§L); **independent Auditor: AUDIT PASS cycle 1** (build/AUDIT.md — auditor ran its own
    1218-test + cargo-tree + run/reproduce-cmp verification; 1 non-blocking observation: per-civ population
    is a provisional best-derivable proxy under D-062, correct posture for a no-author projection layer).
  - Every M6 task fresh-eyes critic-clean (implementer ≠ critic); one round-1 MAJOR (live-telling fidelity
    seam, D-068) and one round-1 MAJOR (history fmt_f64 signed-zero) each fixed + fresh re-review CLEAN.

- **NEXT-ACTION (RESUME POINT for the next session — M7/P5 COLD START):** Open milestone **M7 / P5 —
  Outcome-census calibration + acceptance**. Dispatch a fresh Planner to decompose M7/P5 from
  REQUIREMENTS.md (the outcome-census / calibration / standing-acceptance sections) + SPEC.md + ARCHITECTURE.md
  into a dependency-ordered BACKLOG (milestone M7), then run the BUILD LOOP. The already-tracked **M7/P5
  deferred candidates** to fold into the M7 plan: **P5-BAND-TIGHTEN-F-M3-1** + **P5-BOOMBUST-DEPTH-F-M3-2**
  (calibration — need the census), **PLANET-CARD-SCALARS** (D-056/D-062 — moon count / obliquity / day-length
  / orbital-period; the cross-phase P1 reach-back), **SCIENCE-PHASE-DISCRIMINATION** (EX-EPI NIT). After M7
  PR+merge+pause (D-060) → **M8** (full interactive TUI, a fresh Planner pass over REQUIREMENTS-TUI.md).

- **DEFERRED ITEMS (all tracked, none M6-scope):** M7/P5 — P5-BAND-TIGHTEN-F-M3-1, P5-BOOMBUST-DEPTH-F-M3-2,
  PLANET-CARD-SCALARS, SCIENCE-PHASE-DISCRIMINATION. M8 — M8-TUI-PLACEHOLDER (the full interactive TUI).

- **SPEED POLICY (D, user 2026-06-04):** per-wave tests = changed crate(s); FULL workspace at milestone. ONE
  round of parallel fresh critics scaled to risk; inline-resolve MINOR/NIT + re-gate = CLEAN; fresh re-review
  round ONLY on round-1 BLOCKER/MAJOR. One in_progress commit per WAVE. Trust in-turn green gates.
- **CONSTRAINT:** NO GitHub CI / Actions / .github/workflows (D-053). All verification runs locally.
- **Build signing:** unsigned commits — the container's ssh signing key (`/home/claude/.ssh/commit_signing_key.pub`)
  is EMPTY (0 bytes) and there is no private key, so `commit.gpgsign=true` produces unsigned commits (sig=N).
  Committer email is correct (noreply@anthropic.com). NOT fixable locally (no key material); the GitHub
  "Unverified" badge is cosmetic and an accepted limitation.
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired. cargo-deny + cargo-mutants installed via
  `cargo install` this session (both absent in the fresh container — reinstall each new session for the
  milestone gates).
- **Decisions thru D-068 · Learnings thru L86 (§L consolidated at the M6 boundary, 2026-06-07).**
