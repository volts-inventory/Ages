# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M6 = P4 (Tellings — the renderers / pure views over the record).** Standing D-025
  run-to-completion in force (scoped WITHIN a milestone — D-060). Phase ladder (D-061): P0(M1✓) → P1(M2✓) →
  P1.5(M3✓) → P2(M4✓) → P3(M5✓ + M5R✓) → **P4(M6 ← HERE)** → P5(M7) → **TUI(M8)**. **D-060: PR+merge+PAUSE at
  EACH remaining milestone boundary** (M6→PR/merge→pause→M7→PR/merge→pause→M8). M6 ships the live-view
  RENDERER; the full interactive TUI (REQUIREMENTS-TUI.md) is the dedicated milestone M8 AFTER M7 (D-061).
- **Prior phases CLOSED:** M1/P0, M2/P1, M3/P1.5, M4/P2, M5/P3 (PR #8) + M5R residuals (PR #9) — all with
  independent milestone-Auditor GO. The full 12 engines (ids 1-12) exist; AC-P0..P3 met.

- **M6 PROGRESS — 10/17 active tasks done (Waves 0, 1, 1.5, 2 COMPLETE; Wave 3 head DONE: LABELS + FEED-READ).**
  - **Wave 0 ✓** P4-RENDER-GATE-PROTO (split-gate risk harness, critic CLEAN) · P4-TELLINGS-SCAFFOLD
    (`crates/tellings` pure-view crate, 7 module stubs).
  - **Wave 1 ✓** P4-FEED-SCHEMA (grew the EMPTY RenderState → full render-feed payload + landed **D-054** —
    excluded feed_schema_version from the constants fingerprint, constants_schema_version 4→5;
    feed_schema_version now **2**) · P4-EDGE-PROJ (serde DTOs, byte-stable) · P4-EMIT-WIRE (carry payload,
    NF-4 sparsity intact). Two-critic round; D-054 split verified clean (AC-D054-01 via real Header::new).
  - **Wave 1.5 ✓** CIV-RENDER-SCALARS (**D-062** — the 4 per-civ scalars pulled INTO M6: population derived,
    surplus/life-expectancy bands, founding-tick; two-round critic loop fixed a real per-capita
    life-expectancy defect; σ-oracle carve validated legit). The render feed is now COMPLETE + faithful.
  - **Wave 2 ✓** P4-ENGINE7-REINJECT (**F-M4-1** — live engine-7 composes depth>0 science; EX-EPI critic
    CLEAN, anti-omniscience firewall intact) · P4-ENGINE-SET-ADVANCE (**D-036** milestone HINGE — `ages run`
    now drives the full 12-engine chain + live RenderState::from_committed; runtime smoke run→RunEnd +
    reproduce BYTE-MATCH on multiple seeds; critic CLEAN).
  - **Wave 3 head:** P4-LABELS ✓ (canonical frozen archetype-label table + verbatim-unknown AC-P4-04; critic
    CLEAN; surfaced **D-065** the real 0x7E00 collision) · **P4-FEED-READ ✓** (the tellings record reader;
    **D-064** = serde_json + tellings-local Deserialize view structs mirroring projection.rs + the
    feed_schema_version split gate; critic CLEAN/mergeable — 5 MINOR/NIT fast-follows in P4-FEED-READ-FASTFOLLOW).

- **★ USER-DIRECTED PAUSE CHECKPOINT (2026-06-07, mid-M6):** the user asked to pause + PR + merge to checkpoint
  before switching sessions. M6 is 10/17 done; everything committed is gate-green AND fresh-eyes critic-clean
  (every task incl. FEED-READ was critic'd before this merge). Pre-merge full gate suite GREEN: workspace 1126
  tests, fmt, clippy, cargo-deny all clean; `ages run` + reproduce byte-match. PR #10 merged to main (merge f4d28fc) as a
  WIP checkpoint (NOT an M6-completion merge — D-060's milestone-boundary merge still happens when M6 closes).
- **NEXT-ACTION (RESUME POINT for the next session):** (1) **P4-FEED-READ-FASTFOLLOW** (the 5 FEED-READ critic
  MINOR/NIT — esp. #1 the edge-generated populated-civ/figure round-trip fixture + #2 the parse_header guard;
  cheap). (2) **LABEL-NAMESPACE-COLLISION-FIX** (D-065 — re-assign the colliding 0x7E00 const, before the
  tellings build). (3) **Wave 3 parallel tellings** (P4-HISTORY-MAPS ∥ P4-LIVE-VIEW [renderer only — full TUI
  is M8] ∥ P4-PROSE — disjoint pre-declared module files; depend on FEED-READ + LABELS, both done). (4) **Wave 4**
  serial (P4-CLI-WIRE `ages render` dispatch → P4-RERENDER-HARNESS [AC-P4-01 re-render byte-identity + AC-P4-02
  reproduce cross-check + AC-P4-03 no-LLM structural] → P4-INTEGRATION [tellings/lib.rs pub-use + golden re-freeze
  + workspace gate]). (5) **M6 milestone gates** (CODEMAP, full suite, mutation on changed P4 code → MUTATION-P4.md
  per D-058, runtime smoke, LEARNINGS dedup, AUDIT loop) → **M6 PR + merge + PAUSE** (D-060) before M7.
  The tellings consume `ages_tellings::feed_read::{parse_record, RecordView, ...}` + `labels::archetype_label_text`.

- **DEFERRED ITEMS (all tracked; audited 2026-06-07 — none are M6-scope):**
  - M6 (being fixed in-milestone, NOT deferred): LABEL-NAMESPACE-COLLISION-FIX (D-065 — fix before the label
    table freezes).
  - M7/P5: P5-BAND-TIGHTEN-F-M3-1 + P5-BOOMBUST-DEPTH-F-M3-2 (calibration — need the census, definitionally
    P5) · PLANET-CARD-SCALARS (D-056/D-062 — disproportionate P1 cross-phase physics reach-back; static
    framing ⇒ no deferral-rework cost; the BORDERLINE one) · SCIENCE-PHASE-DISCRIMINATION (EX-EPI NIT —
    discriminating phase test, P5/audit fidelity).
  - M8: M8-TUI-PLACEHOLDER (the full interactive TUI — D-061, your decision).
  PRINCIPLE: cheap + in-scope + rework-if-deferred items were pulled INTO M6 (the per-civ scalars, the label
  collision fix); the rest fail that test (impossible-without-census / cross-phase detour / your M8 call).

- **SPEED POLICY (D, user 2026-06-04):** per-wave tests = changed crate(s); FULL workspace at milestone. ONE round of
  parallel fresh critics scaled to risk (2 logic/contract, 1 scaffold/doc); inline-resolve MINOR/NIT + re-gate = CLEAN;
  fresh re-review round ONLY on round-1 BLOCKER/MAJOR. One in_progress commit per WAVE. Trust in-turn green gates.
- **CONSTRAINT:** NO GitHub CI / Actions / .github/workflows (D-053). All verification runs locally through the gates.
- **Build signing:** unsigned commits (empty ssh signing key in container; commit.gpgsign=false). Not fixable locally.
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired. **cargo-deny 0.19.8 installed THIS session** (was absent
  in the fresh container — LEARNINGS §A stale on that). llvm-cov / cargo-mutants via `cargo install` for milestone gates.
- **Decisions thru D-065 · Learnings thru L75 (append-only; canon consolidated at M3/M4/M5 boundaries).**
