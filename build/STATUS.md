# STATUS — snapshot (overwritten each checkpoint)

## ★ ACTIVE SESSION PAUSE (2026-06-08 #2): M7 / P5 — CHECKPOINT MERGE after M7E-COMPLEXITY (user-directed)
**The user directed: finish M7E-COMPLEXITY, update all progress docs, PR + merge to main as a resumable checkpoint; resume in a new session.** Tree is GREEN
(full `cargo test --workspace` **1286 passed / 0 failed**; clippy `--workspace --all-targets -D warnings` clean; `fmt --check`
clean; cargo-deny clean). M7E-COMPLEXITY (R2 complexity + R3 focal slot-split) is DONE + critic-clean. M7 emergence ladder is now wired
through R3 (W-E0 + W-E1 complete); W-E2 (mind) is NEXT. Resume from this state.

### ★ NEXT-ACTION (RESUME POINT — deterministic): build **M7E-MIND** (W-E2, R4 mind-emergence).
Dispatch a fresh implementer (EX-COG + EX-BIO). It owns ONE file — **PIN at dispatch**: confirm whether `mind_type` is written by
`crates/engines/src/science.rs` or `crates/engines/src/senses_minds.rs` and own that ONE (BACKLOG lists science.rs; verify against the
actual writer before dispatch). Job: a per-type leaky-accumulator soft hazard on a COMPLEX FOCAL cohort (gate on the committed
`complexity >= isolation_criterion` / `focal_lineage` markers M7E-COMPLEXITY just added — NOT the FOCAL_SLOT population, which is a parked
stock) that sets committed `mind_type[cell]` None→{Solitary,Hive,Diffuse} via the per-type draws **LIFE_MIND_SOLITARY/HIVE/DIFFUSE** (tags
must be the next free in the Life namespace AFTER 7 — confirm M7E-SCHEMA reserved them; if not, that is a draw-schema task, escalate not
self-bump) vs the `mind_rate_{solitary,hive,diffuse}` levers (already on ConstantsTable + WorldState-mirrored). Each type its OWN draw/route
(no type structurally easier, L1719-1721); rarity floor holds even with upstream gates at the LOOSE end (anti-tautology L1722-1726). MIRROR
the M7E-COMPLEXITY pattern: closed-form `accumulate`, sub-step invariant (AC-MR-00), ADDITIVE behind the lever (OD-7 neutral byte-identity),
NON-conserved (mind_type is an order parameter, no population move), per-cell coordinate draws (NF-1). Then critic loop (fresh critics).
After W-E2: **W-E3 M7E-CIV-EMERGENCE** (owns civilizations.rs; also switch `home_cell` to the `civ_home_cell` accessor — the open OD-4 seam),
**W-E4 M7E-LEVERS** (ledger.rs), **W-E5 M7E-INTEGRATION** (harness/census ladder test). THEN census-fix + calibration (see the task list below).

### M7 TASK STATE (22 active; 9 done, 1 in_progress-with-open-findings, 12 pending)
- **DONE (critic-clean):** SCIENCE-PHASE-DISCRIMINATION, M7-CLASSIFY-EXTREMES, PLANET-CARD-SCALARS, M7-FEED-CONSUMERS-PLANETCARD (the W0 carry-overs); **M7E-SCHEMA, M7E-GENESIS, M7E-BIOMASS-GATE, M7E-ABIOGENESIS, M7E-COMPLEXITY** (emergence ladder W-E0 + W-E1 — R3 now wired).
- **IN_PROGRESS w/ 2 OPEN MAJOR (gated on the ladder):** **M7-CENSUS-HARNESS** — built + gates green, but critic round-1 (build/REVIEW.md) found 2 MAJOR still OPEN: **MAJOR-1** census classifies the final TRANSITION (tick 191) not the last sparse KEYFRAME (production `classify_record`) — fix: mirror `keyframe_due` sampling; **MAJOR-2** Runaway/Snowball gates bound to `climate_mode` not the D-070 `surface_temp` cell-mean aggregate — fix: bind to the same aggregate (ideally a shared classifier thermal-verdict fn). Plus MINORs (every-tick vs sparse record; smoke 256->48; non-vacuity softening). Fix + a fresh RE-REVIEW round AFTER the ladder produces a real distribution.
- **PENDING — emergence ladder (build NEXT, serialized on the named single-owner files):**
  - **M7E-MIND** (R4 mind-emergence per-type; OD-2 says the mind engine owns it — PIN the file at dispatch: confirm whether `mind_type` is written by `crates/engines/src/science.rs` or `crates/engines/src/senses_minds.rs`, own that ONE; draws `LIFE_MIND_{SOLITARY,HIVE,DIFFUSE}`). Sets `mind_type` None->{Solitary,Hive,Diffuse} on a complex focal cohort; loose-end-of-band rarity guard (L1722-1726).
  - **M7E-CIV-EMERGENCE** (R5 grow n_civ; owns `crates/engines/src/civilizations.rs`) — sustained territory-surplus accumulator + secondary density, gated on a mind-bearing cohort; on fire calls `WorldState::emerge_civilization(home_cell)` (already exists, M7E-GENESIS). **MUST also switch `civilizations.rs::home_cell` (currently `civ % n_cells`, ~line 688) to read the new `WorldState::civ_home_cell` accessor** (the open OD-4 seam from M7E-GENESIS). draw `CIV_EMERGENCE`.
  - **M7E-LEVERS** (owns `crates/feasibility/src/ledger.rs`) — register the §4 emergence rates as `Actuation::LiveTableField` DoFs; wire the AC-P5-06 EmptyRegion arm. Depends on all hazard tasks.
  - **M7E-INTEGRATION** (owns `harness/census/tests/ladder_integration.rs`) — frozen-seed sweep at grid 64 asserting the full Dead->Microbial->complex->mind->n_civ>0 range is reachable (INVERT the D-074 0%-Dead). **★ MEASURES OD-6** (alive-window vs summed gate-crossing time); if the Intelligence floor is unreachable by emergence-rate levers, the D-071/D-029 PERSISTENCE-side lever promotion is PRE-AUTHORIZED (escalate a panel if non-obvious).
- **PENDING — census fix + P5 calibration (AFTER the ladder):** fix M7-CENSUS-HARNESS MAJOR-1/2 + re-review; then **M7-LEDGER-CENSUS-AXES** -> **M7-CONSTANTS-FREEZE** (VALUE-ONLY freeze per D-075 OD-5 — calibrate the emergence levers + census constants so the realized census lands in the AC-P5-01 bands + AC-P5-02 floors; M7E-SCHEMA already did the 5->6 schema append) -> **P5-BAND-TIGHTEN-F-M3-1** -> **P5-BOOMBUST-DEPTH-F-M3-2** (serialized on ledger.rs/constants); then **M7-CONFIDENCE-FAMILYWISE** ‖ **M7-STRADDLE-NUMBERED-CHECKS**; then **M7-STANDING-ACCEPTANCE** (NF-8 + AC-P5-06/07). Cleanup: **M7-TELLINGS-FMT-CONSOLIDATE** (MINOR fmt_f64 dedup).
- **MILESTONE CLOSE (after all tasks done):** regenerate CODEMAP (STALE — not updated since M6); full suite; MUTATION on M7-changed code; RUNTIME SMOKE (the now-non-sterile core path); AUDIT loop; then PR+merge+pause -> **M8 (full interactive TUI, fresh Planner over REQUIREMENTS-TUI.md)**.

### CRITIC COVERAGE (confirmed at pause)
- EVERY done M7 task is fresh-eyes critic-clean (implementer != critic), recorded in build/REVIEW.md: SCIENCE-PHASE-DISCRIMINATION, CLASSIFY-EXTREMES, PLANET-CARD-SCALARS+FEED-CONSUMERS, M7E-GENESIS, M7E-BIOMASS-GATE = CLEAN; M7E-SCHEMA = MAJOR+LOW fixed inline; M7E-ABIOGENESIS = round-1 MAJOR+NIT fixed -> RE-REVIEW CLEAN. The 2 orchestrator-applied fixes (M7E-SCHEMA inline + the feasibility test-invariant) got a dedicated fresh critic = CLEAN. M7-CENSUS-HARNESS (in_progress, NOT done) carries 2 tracked OPEN MAJORs whose fix+re-review is deliberately gated on the ladder.

### KEY CONTEXT FOR RESUME
- **★ D-074 / user-approved FULL FIX:** production `ages run` was STERILE (the abiogenesis->...->civ emergence ladder was never wired; P1/P3 validated life/civ only via `#[cfg(testonly)]` fixtures). We are wiring it in M7. **The census full-chain Microbial/Intelligence bands stay DEFERRED-with-EmptyRegion until the ladder + lever calibration land** — a default-rate `ages run` is still sterile (provisional `abiogenesis_rate=1e-4` too low; calibration is M7E-LEVERS + T6). Do NOT mistake a sterile default run for a broken hazard (L95).
- **Conservation/determinism discipline (NF-1/NF-2):** every hazard ADDITIVE BEHIND ITS LEVER — neutral (0) lever ⇒ byte-identical pre-M7 (OD-7); population moves via paired `transfer_population` only; accumulators are committed WorldState-internal NON-conserved fields (D-044, NOT conserved arms — frozen 9); levers mirrored into committed genesis-written scalar fields written by `from_header`, defaulted 0 in `with_dims` (L95). All draws seed-addressed (NF-1); each new hazard its own `purpose_tag` in the per-engine namespace.
- **PROCESS LESSON (this session):** a genesis/state change can break crates OUTSIDE the obvious sweep — the genesis SEED charge broke `ages-feasibility` (a stale test invariant) and was caught only by the full-workspace merge gate. RUN THE FULL WORKSPACE GATE after any state.rs/genesis/constants change, not just the changed crate + the usual harnesses.
- Decisions thru **D-077** (D-076 = prior checkpoint-merge; D-077 = M7E-COMPLEXITY critic-contradiction adjudication + deferred drain-validate). Learnings thru **L96** (over-debit-after-pre-debit trap; R3 sub-step-invariance; neutral-header lever-zeroing trap). Toolchain: Rust 1.94.1; reinstall cargo-deny + cargo-mutants each fresh container (absent on clone) for the milestone gates (done this session).
- **DEFERRED-TRACKED (D-077):** add `ages-constants::validate()` forbidding a zero erosion drain (abiogenesis_drain / complexity_drain / reused focal drain) — a `drain==0` makes every leaky accumulator ceiling unbounded; fold into M7-CONSTANTS-FREEZE / M7E-LEVERS. Also T6 calibration: raise COMPLEXITY_ANAEROBIC_SURPLUS_FLOOR (or rescale COMPLEXITY_SURPLUS_SCALE) so the oxidant co-gate binds (re-review LOW).
- Workflow (D-060): build M7 to completion → PR+merge+pause → M8/TUI. (This session's merge is an EXTRA mid-milestone checkpoint per the user, NOT the M7-completion merge.)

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
