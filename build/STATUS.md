# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M6 = P4 (Tellings — the renderers / pure views over the record).** Standing D-025
  run-to-completion in force (scoped WITHIN a milestone — D-060). Phase ladder (D-061): P0(M1✓) → P1(M2✓) →
  P1.5(M3✓) → P2(M4✓) → P3(M5✓ + M5R✓) → **P4(M6 ← HERE)** → P5(M7) → **TUI(M8)**. **D-060: PR+merge+PAUSE at
  EACH remaining milestone boundary** (M6→PR/merge→pause→M7→PR/merge→pause→M8). M6 ships the live-view
  RENDERER; the full interactive TUI (REQUIREMENTS-TUI.md) is the dedicated milestone M8 AFTER M7 (D-061).
- **M5 (P3) CLOSED** — PR #8 (`8492265`, "M5 — Phase P3 deepened to full design fidelity"), independent
  milestone Auditor GO. **M5R residuals CLOSED** — PR #9 (`67262f3`, D-047/D-048#4/D-049 deepest-fidelity
  closes + GitHub Actions CI removed per D-053, focused re-audit GO). All four P3 engines (Belief id9 /
  Civilizations id10 / Technology id11 / Knowledge id12) complete; AC-P3-01..05 met.
- **RESUME baseline (this session, 2026-06-07) re-verified against the CODE (records were stale):** build
  ✓, full `cargo test --workspace` ✓ (exit 0), `cargo fmt --all --check` ✓, `cargo clippy --workspace
  --all-targets` ✓. Tree clean at `67262f3`. The prior on-disk STATUS/PROGRESS lagged at M5 Wave 2b; trusted
  git/code over the records per the resume protocol and advanced the snapshot to true state.
- **KEY P4 REALITY:** the render feed is currently **EMPTY** — `crates/world/src/event.rs`
  `RenderState { reserved: () }` placeholder; every keyframe carries `RenderState::default()`;
  `crates/edge/src/projection.rs` serializes `RenderStateLine {}`. `crates/cli/src/render.rs` is a thin P0
  classify-only stub. P4 must FIRST expand the render-feed payload (a `feed_schema_version` bump on the
  PROVISIONAL layout), wire engine-12 emission to populate it from committed `WorldState`, project it at the
  edge, THEN build the three tellings (written-history+maps+highlight-reel / live view / template-grammar
  prose). Two deferred M6 tasks fold in: `CLI-ENGINE-SET-ADVANCE` (D-036 — advance `ages run` to the full
  12-engine chain + golden re-baseline) and `ENGINE7-DERIVED-CHANNEL-REINJECTION` (F-M4-1) — sequenced early
  so tellings have rich real histories to render.
- **M6 PROGRESS: Wave 0 CLOSED (2/2 done).** P4-RENDER-GATE-PROTO (split-gate risk-retirement harness
  `harness/render`, critic CLEAN) + P4-TELLINGS-SCAFFOLD (`crates/tellings` pure-view crate, 7 doc-only module
  stubs, orchestrator-verified). 15 M6 tasks total (3 placeholders superseded). `cargo-deny 0.19.8` installed
  (was absent in this fresh container; deny gate now reachable). Decisions D-054..D-058 recorded.
- **NEXT-ACTION:** Wave 1 IN PROGRESS — **P4-FEED-SCHEMA** dispatched (grow the EMPTY RenderState to the full
  render-feed payload mirroring committed WorldState fields + bump feed_schema_version 1→2 + land D-054 [exclude
  feed_schema_version from constants canonical_bytes, bump constants_schema_version 4→5, update 4 tests, add
  AC-D054-01/02/03]). The golden byte-identity baseline WILL move once here (re-frozen jointly in Wave 2
  P4-ENGINE-SET-ADVANCE). After FEED-SCHEMA: domain-expert critic round → P4-EDGE-PROJ (serde DTOs) →
  P4-EMIT-WIRE (carry payload, NF-4 sparsity unchanged), all SERIAL. Then Wave 2 (ENGINE7-REINJECT →
  ENGINE-SET-ADVANCE) · Wave 3 (FEED-READ+LABELS → HISTORY-MAPS∥LIVE-VIEW∥PROSE) · Wave 4 (CLI-WIRE →
  RERENDER-HARNESS → INTEGRATION). Then M6 milestone gates: CODEMAP, full suite, mutation (changed P4 code,
  MUTATION-P4.md per D-058), runtime smoke (full 12-engine chain → record → re-render the 3 tellings +
  reproduce cross-check), LEARNINGS dedup, AUDIT loop. Plan: build/M6-PLAN.md.
- **AC targets (build/SPEC.md §P4):** AC-P4-01 re-render byte-identity + split gate (re-render gates ONLY on
  feed/projection schema version); AC-P4-02 reproduce-vs-re-render cross-check (full-header re-run = bit-identical
  record; both produce identical tellings); AC-P4-03 NO LLM/network in renderer path (structural); AC-P4-04
  development-character/archetype label printed VERBATIM from the core-emitted field (no renderer-side classifier;
  unknown label still prints verbatim — N-9a / D-4(a)).
- **Relevant experts:** EX-REC (record/NDJSON/schema-versioning), EX-TUI (live view), EX-NARR (template-grammar
  prose), plus EX-RUST / EX-TEST / EX-SEC and physical/social experts for render-feed payload fidelity.

- **SPEED POLICY (D, user 2026-06-04):** per-wave tests = changed crate(s); FULL workspace at milestone. ONE round of
  parallel fresh critics scaled to risk (2 logic/contract, 1 scaffold/doc); inline-resolve MINOR/NIT + re-gate = CLEAN;
  fresh re-review round ONLY on round-1 BLOCKER/MAJOR. One in_progress commit per WAVE. Trust in-turn green gates.
- **CONSTRAINT:** NO GitHub CI / Actions / .github/workflows (D-053). All verification runs locally through the gates.
- **Build signing:** unsigned commits (empty ssh signing key in container; commit.gpgsign=false). Not fixable locally.
- **Toolchain:** Rust 1.94.1; FP-determinism rustflags wired. cargo-deny pre-installed; llvm-cov / cargo-mutants via
  `cargo install` in milestone gates (re-verify before gating).
- **Deferred to P5 (M7):** F-M3-1/2 (band tightenings), OQ-3 (`N_foundations`/`k_floor` census calibration), the full
  outcome-census fit. Tracked in BACKLOG as M7 tasks.
- **Decisions thru D-053 · Learnings thru L66 (append-only; canon consolidated at M3/M4/M5 boundaries).**
