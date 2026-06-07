# M6 / P4 — Tellings (renderers / pure views over the record) — PLAN

Decomposed by a fresh Planner (read-only architect pass) + an orchestrator decision panel (D-054) and
four orchestrator rulings (D-055..D-058). 15 tasks across 5 waves. The full task records live in
build/BACKLOG.json (milestone M6).

## Grounding reality (verified in-tree)
- **The render feed is EMPTY.** `crates/world/src/event.rs` `RenderState { reserved: () }`;
  `crates/edge/src/projection.rs` serializes `RenderStateLine {}`; `crates/cli/src/render.rs` is a thin
  classify-only P0 stub. BUT every aggregate field the feed must carry already exists as committed state on
  `WorldState` (surface_temp/albedo/sea_level/pressure/mineral_stocks/biosphere/civ_state/belief/
  tech_capability/inheritance/knowledge/influence/collapse/standing_relations/figures + accessors). So the
  schema/projection work is **transcription of existing committed state**, not new kernel facts
  (REQUIREMENTS L2651 — "views and derivations over the aggregate engine state … not new authored kernel facts").
- **`feed_schema_version` is folded into `constants_content_fp`** (constants/lib.rs:326) → a feed bump moves
  the reproduce key + the golden. **D-054 RULING: FIX** — exclude it from canonical_bytes (bump
  constants_schema_version 4→5), folded into P4-FEED-SCHEMA, re-baseline the golden ONCE.
- **`full_p3_set()` (12 engines) already exists** (engines/lib.rs:73); `run.rs` currently calls
  `full_life_set()` (engines 1-6). The engine-set advance is a swap + RenderState population.
- **The split-gate infra is sound** (header.rs render_key/reproduce_key correctly split) but the in-tree
  proof test works around the D-054 coupling by direct field mutation — fixed by D-054.

## Biggest risk + isolation-first (drives Wave 0)
The **split-version-gate collision with `constants_content_fp`** + the **dense-payload determinism surface**
(keyframes gain the first floats — ryu-formatted, deterministic per build, but a new byte-stability/NF-4
surface). Conflating the two gates is a NAMED prior defect (NF-6). **P4-RENDER-GATE-PROTO (Wave 0)** retires
this risk FIRST against synthetic in-memory records — exactly as P2's oracle harness caught the borderline
defect before live wiring.

## New crates (D: justified)
- **`crates/tellings`** (pure-view): NO serde / NO network / NO LLM (structural AC-P4-03/AC-P4-04 — proven by a
  Cargo.toml that simply lacks those deps, the AC-P2-04 structural-absence pattern). Depends DOWN on
  ages-world (frozen types) + ages-constants only. Modules pre-declared so Wave 3 parallelizes without lib.rs
  collisions (L-D). Keeps `cli` thin.
- **`harness/render`** (publish=false): the split-gate proto (Wave 0) + the reproduce-vs-re-render cross-check
  (Wave 4) drive the REAL CLI + reproduce path against stored records — mirrors harness/{oracle,determinism}.

## Wave plan
| Wave | Tasks | Dispatch | Forcing constraint |
|---|---|---|---|
| **0** | P4-RENDER-GATE-PROTO → P4-TELLINGS-SCAFFOLD | serial on `Cargo.toml` (both add a member) | proto first (retires the biggest risk before any payload churn) |
| **1** | P4-FEED-SCHEMA → P4-EDGE-PROJ → P4-EMIT-WIRE | strictly serial | distinct cross-cutting FROZEN/serde/emit files (event.rs / projection.rs / emit.rs) + hard dep chain; FEED-SCHEMA moves constants_content_fp (D-054) — nothing runs against a half-migrated schema |
| **2** | P4-ENGINE7-REINJECT → P4-ENGINE-SET-ADVANCE | serial | both converge on the live chain + the golden; reinject precedes advance so the advanced chain produces DEEP histories; advance owns run.rs + re-baselines the golden ONCE (jointly with the Wave-1 feed bump) |
| **3** | (head) P4-FEED-READ + P4-LABELS → (parallel) P4-HISTORY-MAPS ∥ P4-LIVE-VIEW ∥ P4-PROSE | **parallel** (4 disjoint pre-declared modules) | the ONLY genuinely parallel wave — earned by the Wave-0 scaffold; lib.rs NOT edited (pub use deferred to INTEGRATION, L-D) |
| **4** | P4-CLI-WIRE → P4-RERENDER-HARNESS → P4-INTEGRATION | serial | CLI-WIRE owns cli collision files; RERENDER-HARNESS drives the wired CLI; INTEGRATION does the tellings/lib.rs pub-use + golden re-freeze + workspace gate |

## Acceptance-criteria map
- **AC-P4-01** re-render byte-identity + split gate (re-render gates ONLY on feed/projection schema version):
  P4-RENDER-GATE-PROTO, P4-FEED-READ, P4-HISTORY-MAPS/PROSE, P4-RERENDER-HARNESS.
- **AC-P4-02** reproduce-vs-re-render cross-check (full-header re-run = bit-identical record; both produce
  identical tellings): P4-ENGINE-SET-ADVANCE (golden), P4-RERENDER-HARNESS.
- **AC-P4-03** NO LLM/network in renderer path (STRUCTURAL — cargo tree/deny over a dep-less crate):
  P4-TELLINGS-SCAFFOLD, every telling task, P4-RERENDER-HARNESS (no_llm_structural.rs).
- **AC-P4-04** development-character/archetype label VERBATIM from the core-emitted field (no renderer-side
  classifier; unknown label still prints verbatim): P4-LABELS (structural — fn signature takes only the record
  field), P4-RERENDER-HARNESS (end-to-end through the CLI).
- **NF-1** byte-determinism of record AND tellings; **NF-4** record sparsity must NOT regress when the payload
  grows (P4-EMIT-WIRE, P4-ENGINE-SET-ADVANCE, P4-RERENDER-HARNESS); **NF-6** split gate (D-054).

## Milestone completion (after Wave 4 clean)
CODEMAP regenerate · full `cargo test --workspace` · mutation scoped to changed P4 code (≥80%; logic fns,
template survivors justified in MUTATION-P4.md per D-058) · runtime smoke (the SPEC core path: full 12-engine
run → record → re-render the three tellings + reproduce cross-check) · LEARNINGS dedup · AUDIT loop (fresh
auditor briefed on docs+code only). No CI (D-053).

## Decisions resolved for M6
D-054 (feed-schema fingerprint coupling: FIX) · D-055 (CLI verb `ages render <rec> --telling {…}`) · D-056
(planet-card: render modeled scalars only, placeholder the rest) · D-057 (live-view test stream = in-memory
Vec<Event>) · D-058 (tellings mutation/coverage bars: logic-fn standard, template survivors justified).
