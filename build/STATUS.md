# STATUS — snapshot (overwritten each checkpoint)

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
