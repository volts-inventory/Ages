# STATUS — snapshot (overwritten each checkpoint)

## ★ ACTIVE SESSION (2026-06-08 #3): M7 / P5 — persistence lever DONE; census-fix NEXT
**M7E-PERSISTENCE (D-082) is DONE + critic-clean (2 fresh critics CLEAN — schema/conservation/OD-7 + boom-bust-preservation; ★ EX-CAL critic
confirmed a feasible JOINT Intelligence-floor + boom-bust calibration value PLAUSIBLY EXISTS).** The `persistence_damping` lever (× (1-damping) on
the disease mortality amplitude) lifts the boom-bust survival floor — neutral-default 0.0 byte-identical, ring un-flattenable (amplitude scalar on an
untouched oscillator), registered as the 17th feasibility DoF. **The AC-P5-02 Intelligence floor is now MECHANICALLY REACHABLE** (the realized value is
M7-CONSTANTS-FREEZE). Tree GREEN: ages-engines 416 + ages-constants 23 / 0 failed; full workspace exit 0; fmt + clippy --workspace clean. The full
M7 emergence+persistence MECHANISM is complete; what remains is the census-classification fix + P5 calibration + milestone gates. Resume from here.

### ★ NEXT-ACTION (RESUME POINT — deterministic): fix **M7-CENSUS-HARNESS** (2 open MAJORs, now un-gated — the ladder+persistence produce a real distribution).
Dispatch a fresh implementer (EX-CAL). It owns the census classification path (PIN the file at dispatch — `harness/census/src/lib.rs` + the production
`classify_record`/`classify` it must mirror; grep `keyframe_due`, `classify_record`, `climate_mode`, `surface_temp`). The 2 OPEN MAJORs (build/REVIEW.md):
**MAJOR-1** census classifies the final TRANSITION (tick 191) not the last sparse KEYFRAME the production `classify_record` reads — fix: mirror the
`keyframe_due` sparse sampling so the census verdict == the production telling. **MAJOR-2** Runaway/Snowball gates bound to `climate_mode` not the
D-070 `surface_temp` cell-mean aggregate — fix: bind to the same aggregate (ideally a SHARED classifier thermal-verdict fn so census + production
agree). Plus the tracked MINORs (every-tick vs sparse record; smoke 256->48; non-vacuity softening). Then a FRESH RE-REVIEW round (the 2 MAJORs were
deferred-tracked, so they get fresh critics now that a real distribution exists). Then P5 calibration -> milestone close.
(below: the SUPERSEDED M7E-PERSISTENCE NEXT-ACTION is retained for context — IGNORE, M7E-PERSISTENCE is DONE.)

### (SUPERSEDED) prior NEXT-ACTION: build M7E-PERSISTENCE (D-082 — the pre-authorized D-071/D-029 persistence lever) — DONE.
Dispatch a fresh implementer (EX-BIO + EX-CONS + EX-CAL). Owns `crates/engines/src/life.rs`, `crates/world/src/state.rs`, `crates/constants/src/lib.rs`,
`crates/feasibility/src/ledger.rs` (serialized — touches the shared schema). Job (FULL spec in DECISIONS D-082): add `persistence_damping: f64` to
EmergenceLevers (constants append: struct + to_bytes + from_bytes + byte-accounting + fingerprint tests; constants_schema_version LAYOUT bump, NO draw
bump), mirror to a committed WorldState scalar via from_header, NEUTRAL DEFAULT 0.0 in with_dims (OD-7 byte-identity), extend the neutral_header helper
to zero it (L96 trap). At life.rs:949 multiply `disease_term *= (1.0 - persistence_damping)` (clamp [0,1)), threaded through CohortState EXACTLY like
the existing F-M5-6 `survival_lift` (life.rs:948-949, same arithmetic shape — but from a GENESIS lever, solving the pre-civ chicken-and-egg). Damps
mortality AMPLITUDE only ⇒ boom-bust RING preserved (ac_p1_04 non-monotonic + P5-BOOMBUST-DEPTH still hold), bust survival floor lifts so a RARE
fraction persist to the terminal rungs (L1713). No new draw (deterministic); mortality stays the pre-clamped paired transfer (conserved). Then register
persistence_damping as a bounded [0,1) LiveTableField feasibility DoF (NOT a drain — no zero-drain floor). RUN THE FULL WORKSPACE GATE (state/constants
change — STATUS process lesson L: a genesis/constants change broke ages-feasibility via a stale invariant). At-risk tests (D-082): ac_p1_04 boom-bust
(life.rs:2014), disease_term-form test (life.rs:3506 — update + assert inert at default), OD-7 neutral oracles, constants size/fingerprint tests
(deliberately update). Then critic loop (fresh critics).
After M7E-PERSISTENCE: census-fix (M7-CENSUS-HARNESS MAJOR-1/2 + re-review) -> P5 calibration (M7-LEDGER-CENSUS-AXES -> M7-CONSTANTS-FREEZE [calibrate
persistence_damping + emergence rates JOINTLY so AC-P5-02 Intelligence floor CLEARS AND ac_p1_04 boom-bust holds; + D-079 surplus-proxy debt + the
DEFERRED runtime ages-constants::validate() zero-drain guard] -> band-tighten/boombust -> confidence/straddle -> standing-acceptance -> tellings-fmt).
THEN milestone close (CODEMAP regen, full suite, MUTATION on M7 code, RUNTIME SMOKE, AUDIT loop) -> PR+merge+pause -> M8/TUI.

### M7 TASK STATE (23 active; 14 done, 1 in_progress-with-open-findings, 8 pending)
- **DONE (critic-clean):** SCIENCE-PHASE-DISCRIMINATION, M7-CLASSIFY-EXTREMES, PLANET-CARD-SCALARS, M7-FEED-CONSUMERS-PLANETCARD (W0); **M7E-SCHEMA, M7E-GENESIS, M7E-BIOMASS-GATE, M7E-ABIOGENESIS, M7E-COMPLEXITY, M7E-MIND, M7E-CIV-EMERGENCE, M7E-LEVERS, M7E-INTEGRATION** (ladder W-E0..W-E5 — R1..R5 wired, DoFs registered, ladder PROVEN + OD-6 bottleneck measured).
- **M7E-PERSISTENCE** (D-082) — DONE + critic-clean (the Life-persistence damping lever; AC-P5-02 floor now mechanically reachable).
- **IN_PROGRESS w/ 2 OPEN MAJOR (gated on the ladder):** **M7-CENSUS-HARNESS** — built + gates green, but critic round-1 (build/REVIEW.md) found 2 MAJOR still OPEN: **MAJOR-1** census classifies the final TRANSITION (tick 191) not the last sparse KEYFRAME (production `classify_record`) — fix: mirror `keyframe_due` sampling; **MAJOR-2** Runaway/Snowball gates bound to `climate_mode` not the D-070 `surface_temp` cell-mean aggregate — fix: bind to the same aggregate (ideally a shared classifier thermal-verdict fn). Plus MINORs (every-tick vs sparse record; smoke 256->48; non-vacuity softening). Fix + a fresh RE-REVIEW round AFTER the ladder produces a real distribution.
- **PENDING — persistence unblock (build NEXT, before census-fix/calibration):**
  - **M7E-PERSISTENCE** (D-082; owns life.rs + state.rs + constants/lib.rs + ledger.rs) — `persistence_damping` lever × `(1-damping)` on the disease mortality term (neutral default 0.0 byte-identical; raised ⇒ a rare fraction persist to Microbial/Intelligence); boom-bust ring preserved; registered as a bounded [0,1) feasibility DoF. Unblocks AC-P5-02.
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
