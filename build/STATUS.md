# STATUS — snapshot (overwritten each checkpoint)

- **ACTIVE MILESTONE: M6 = P4 (Tellings — the renderers / pure views over the record).** Standing D-025
  run-to-completion in force. Phase ladder: P0(M1✓) → P1(M2✓) → P1.5(M3✓) → P2(M4✓) → P3(M5✓ + M5R✓) →
  **P4(M6 ← HERE)** → P5(M7).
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
- **NEXT-ACTION:** integrate the fresh Planner's M6/P4 task graph into BACKLOG.json (open milestone M6),
  resolve any flagged ambiguities via a decision agent, then run BUILD LOOP Wave 0 (the render-feed-schema
  cross-cutting foundation task — single owner on `world/event.rs` + `edge/projection.rs`). Then milestone
  gates: CODEMAP, full suite, mutation scoped to changed P4 code, runtime smoke (the SPEC core path through
  the full chain → record → re-render), LEARNINGS dedup, AUDIT loop.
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
