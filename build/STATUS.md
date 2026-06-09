# STATUS — snapshot (overwritten each checkpoint)

## ★ ACTIVE SESSION (2026-06-09 #3): M7 / P5 — ★ EXTINCTION SAGA RESOLVED; the census now shows persistent LIFE; CALIBRATION next
**★ The simulation now produces a persistent, correctly-classified biosphere.** Real 64-cell census: Microbial-final **63/64** (was 0), max-alive
**189/192** (was ~66), LifeOnset 64/64, MindDiffuse 55/64. The long extinction saga (D-082..D-092) is closed: the real-chain-diagnosis method
systematically closed every population + classification constraint — mortality (disease+senescence), the SEED reservoir (detrital leak), the FOCAL sink
(focal-once → population loop closed, life sustains to 191), and the catastrophe stuck-flag (episodic → sustained biospheres classify Microbial). All
critic-clean; full workspace 1368/0. TWO gaps remain, both for CALIBRATION/investigation: (1) Microbial 0.98 is WAY above the AC-P5-01 0.18 band +
Frozen/Boiled=0 (needs value calibration); (2) **Intelligence = 0** (minds emerge but civilizations don't — a separate civ-emergence ceiling, likely a
civ_emergence_rate calibration now that life+minds sustain, or the next structural finding).

### ★ NEXT-ACTION (RESUME POINT — deterministic): re-run **M7-CONSTANTS-FREEZE** (now TRACTABLE — the mechanism produces the full Dead→Microbial→mind range).
Dispatch a fresh implementer (EX-CAL). Owns `crates/constants/src/lib.rs` (VALUE-ONLY). EMPIRICALLY CALIBRATE the provisional values on the REAL 64-cell
census (`run_corpus_with_constants`) so it lands in the AC-P5-01 bands (Dead~.55/Frozen~.12/Boiled~.12/Microbial~.18) + clears the AC-P5-02 floors
(Intelligence ≥1/512). LEVERS: DIAL DOWN the life-axis (abiogenesis_rate / focal_split_rate / detritus / seed_recycle / persistence / senescence) so only
~18% reach Microbial-FINAL (currently 98% — too easy); tune census.freezing_mean/boiling_mean for Frozen/Boiled tails; RAISE civ_emergence_rate for the
Intelligence floor. ★ INTELLIGENCE TRIPWIRE: FIRST sweep civ_emergence_rate (with life+minds sustaining) — if Intelligence reaches >0 it's a calibration;
if it stays 0 even at a high rate -> a civ-emergence STRUCTURAL gap (real-chain diagnose like the saga; do NOT force). Update the golden-fp tests
(values, not layout). Then fresh critic loop. Then P5-BAND-TIGHTEN -> P5-BOOMBUST-DEPTH -> CONFIDENCE/STRADDLE -> STANDING-ACCEPTANCE -> TELLINGS-FMT
cleanup -> milestone close (CODEMAP, full suite, MUTATION on M7 code, RUNTIME SMOKE, AUDIT loop) -> PR+merge to main -> ★ PAUSE (user: no M8 this session).

### M7 TASK STATE (29 active; 22 done, 0 in_progress, 7 pending — the population+classification MECHANISM complete; calibration + acceptance remain)
- **DONE (critic-clean):** SCIENCE-PHASE-DISCRIMINATION, M7-CLASSIFY-EXTREMES, PLANET-CARD-SCALARS, M7-FEED-CONSUMERS-PLANETCARD (W0); **M7E-SCHEMA, M7E-GENESIS, M7E-BIOMASS-GATE, M7E-ABIOGENESIS, M7E-COMPLEXITY, M7E-MIND, M7E-CIV-EMERGENCE, M7E-LEVERS, M7E-INTEGRATION** (ladder W-E0..W-E5 — R1..R5 wired, DoFs registered, ladder PROVEN + OD-6 bottleneck measured).
- **M7E-PERSISTENCE** (D-082) — DONE + critic-clean (the Life-persistence damping lever; AC-P5-02 floor now mechanically reachable).
- **M7-CENSUS-HARNESS** — DONE + critic-clean (2 deferred MAJORs fixed: keyframe_due sparse cadence + shared thermal_extreme; fresh re-review CLEAN).
- **PENDING — P5 calibration (build NEXT):** **M7-LEDGER-CENSUS-AXES** -> **M7-CONSTANTS-FREEZE** (VALUE-ONLY freeze per D-075 OD-5 — calibrate the emergence levers + census constants so the realized census lands in the AC-P5-01 bands + AC-P5-02 floors; M7E-SCHEMA already did the 5->6 schema append) -> **P5-BAND-TIGHTEN-F-M3-1** -> **P5-BOOMBUST-DEPTH-F-M3-2** (serialized on ledger.rs/constants); then **M7-CONFIDENCE-FAMILYWISE** ‖ **M7-STRADDLE-NUMBERED-CHECKS**; then **M7-STANDING-ACCEPTANCE** (NF-8 + AC-P5-06/07). Cleanup: **M7-TELLINGS-FMT-CONSOLIDATE** (MINOR fmt_f64 dedup).
- **MILESTONE CLOSE (after all tasks done):** regenerate CODEMAP (STALE — not updated since M6); full suite; MUTATION on M7-changed code; RUNTIME SMOKE (the now-non-sterile core path); AUDIT loop; then PR+merge+pause -> **M8 (full interactive TUI, fresh Planner over REQUIREMENTS-TUI.md)**.

### CRITIC COVERAGE (confirmed at pause)
- EVERY done M7 task is fresh-eyes critic-clean (implementer != critic), recorded in build/REVIEW.md: SCIENCE-PHASE-DISCRIMINATION, CLASSIFY-EXTREMES, PLANET-CARD-SCALARS+FEED-CONSUMERS, M7E-GENESIS, M7E-BIOMASS-GATE = CLEAN; M7E-SCHEMA = MAJOR+LOW fixed inline; M7E-ABIOGENESIS = round-1 MAJOR+NIT fixed -> RE-REVIEW CLEAN. The 2 orchestrator-applied fixes (M7E-SCHEMA inline + the feasibility test-invariant) got a dedicated fresh critic = CLEAN. M7-CENSUS-HARNESS = the 2 deferred MAJORs fixed -> FRESH RE-REVIEW CLEAN (done). M7E-MIND/CIV-EMERGENCE/LEVERS/INTEGRATION/PERSISTENCE all fresh-eyes critic-clean (LEVERS + PERSISTENCE via fresh re-review after MAJOR/honesty fixes).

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
