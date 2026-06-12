# Dead-code & propagation audit — actionable worklist

Source: review session 2026-06-10 (Opus 4.8). Question answered: *"did we write stuff that
ended up never being used, and did we miss any features / have them not propagate up?"*

This is a **fix-from-another-session worklist**. Every finding carries file:line evidence, a
disposition (DELETE / KEEP / WIRE), the removal/wiring blast radius, and where it should land
(a milestone or a proposed new task id). Compiler gates (`cargo check`/clippy) are CLEAN — the
workspace denies warnings, so everything here is the class the compiler *cannot* see:
cross-crate dead `pub` API, fingerprinted-but-inert config, and engine output that never reaches
an output surface.

Verification legend: **[V]** = orchestrator re-grepped this session (zero external refs / reads
confirmed); **[A]** = surfaced by a sub-audit, re-verify the exact line before acting.

---

## Disposition summary

| # | Finding | Disposition | Lands in |
|---|---------|-------------|----------|
| A | 10 truly-dead `pub` items (def + own-tests only) | **DELETE** | `CLEANUP-DEAD-PUB` (new) |
| B | `TRADE_DECISION_BASE` orphaned const | **DELETE** (safe, zero blast) | `CLEANUP-DEAD-PUB` (new) |
| C | Census-calibration levers + `mind_band_center` | **KEEP** (reserved for `--realistic`) | `M76-MODES` (exists, pending) |
| D | Engine draw-tag `#[allow(dead_code)]` seams | **KEEP** (intentional frozen coords) | — (no action) |
| E | Knowledge-graph topology never projected | **WIRE** (projection-layer) | `PROJ-KNOWLEDGE-GRAPH` (new, pre-M8) |
| F | `dogmatism_accumulator` + `capability` bitset unrendered | **WIRE** (already in record) | M8 panels V-2/V-3 |
| G | Documented feed items with no emitter | **WIRE / triage** | M76-* / M8 / new tasks |
| H | Needlessly-`pub` internal types (API surface) | **OPTIONAL** demote to `pub(crate)` | low priority |

---

## A. Truly dead `pub` code — DELETE [V]

All 10 are referenced ONLY by their own defining file + its `#[cfg(test)]`; zero production and
zero cross-crate use (re-grepped this session: `external_files=0`, `non_comment_refs_outside_def=0`).

| Symbol | Location |
|--------|----------|
| `engine::P0_NUTRIENT_INVARIANT` | `crates/engine/src/lib.rs:168` |
| `engine::step_ctx` | `crates/engine/src/lib.rs:134` |
| `numerics::rng::run_origin` | `crates/numerics/src/rng.rs:101` |
| `science::channel::max_channels_is_usable` | `crates/science/src/channel.rs:338` |
| `science::grammar::all_arities_within` | `crates/science/src/grammar.rs:267` |
| `science::graph::collapse_tags` (getter) | `crates/science/src/graph.rs:560` |
| `science::ordering::sort_candidates` | `crates/science/src/ordering.rs:218` |
| `classifier::census_labels` | `crates/classifier/src/lib.rs:466` |
| `engines::civilizations::social_mortality_arm_balances` | `crates/engines/src/civilizations.rs:396` |
| `feasibility::ledger::ScalarInput::from_state_with_census` | `crates/feasibility/src/ledger.rs:993` |

**Fix:** delete each item and any same-file `#[cfg(test)]` test that exists ONLY to exercise it.
If a test asserts a real property through the dead fn, fold the assertion onto the live path
instead of deleting it. **Gate:** per-crate `cargo test -p <crate>` + clippy for each touched crate
(`ages-engine`, `ages-numerics`, `ages-science`, `ages-classifier`, `ages-engines`,
`ages-feasibility`), full workspace at the cleanup's close.

**Caveat — `graph::collapse_tags`:** its sibling setter `set_collapse_tags` (graph.rs:526) IS used
by a harness test; only the *getter* is dead. Delete the getter, keep the setter.

---

## B. `TRADE_DECISION_BASE` — DELETE, zero blast radius [V]

`crates/engines/src/civilizations.rs:233` — `const TRADE_DECISION_BASE: f64 = 0.5;`

- Was LIVE: the retired `CIV_SUCCESSION` draw compared against it. A later iteration demoted that
  draw to a reserved frozen coordinate (content-equivariance, NF-1) and left this const orphaned.
- Verified: the ONLY reference in the repo is its own definition. Not a `ConstantsTable` field —
  **not in `canonical_bytes`, not serialized, not schema-versioned.**
- What must be preserved for NF-1 is the frozen draw *coordinate* (`CIV_SUCCESSION` tag), NOT this
  comparison threshold. If a future stochastic trade-vs-war refinement wants `0.5`, it is a
  one-line re-add.
- **Fix:** delete the line. No fingerprint / schema / golden / behavior impact. Bundle into
  `CLEANUP-DEAD-PUB`.

---

## C. Census-calibration levers + `mind_band_center` — KEEP (do NOT remove) [V]

`crates/constants/src/lib.rs`: `family_wise_alpha` (:518), `class_target_bands` (:523),
`rarity_floor_n` (:539), `census_corpus_size_smoke` (:512), `census_corpus_size_deep` (:515),
and `mind_band_center` (:254).

Currently read by NOTHING in production (verified). They LOOK like dead config, but per the docs
they are **reserved for a roadmapped mode, not abandoned**:

- SPEC NF-8 / D-104 (`build/SPEC.md:159, :226`): the outcome-census thesis (AC-P5-01..07) is
  **demoted, not deleted — it still gates the opt-in `--realistic` mode**. These five fields are
  the *parameters* that census acceptance runs against (`family_wise_alpha` = family-wise
  significance for the rarity-floor checks; `class_target_bands`/`rarity_floor_n` = census target
  bands + floors; corpus sizes = census run sizing). Their consumer (`M76-MODES` + `M76-ACCEPTANCE`,
  both **pending**) has not been built yet — this is dead-pending-consumer, not dead-by-design.

**Removal is NOT a safe cleanup — it is a schema event:**
- They are `CensusConstants` fields folded into `canonical_bytes`; `constants_schema_version` is
  currently **16** (lib.rs:798), values frozen at T6 (D-075). Removing any of them forces a
  **schema bump 16→17**, breaks decode of every existing v16 record/header, and needs a
  golden/determinism rebaseline. STATUS flags `constants/src/lib.rs` as a serialize-only collision
  hazard.
- `mind_band_center` is the one genuinely-INERT lever (D-028: read by no engine) — but it lives in
  the same table AND is tracked as a DoF in the feasibility ledger
  (`EmergenceField::MindBandCenter`, `ledger.rs:374/408`), so excising it alone still costs the
  schema bump plus a ledger edit for one `f64`.

**Disposition:** KEEP as-is. The right place to either *wire* them (so the fingerprint earns its
keep) or *consciously cut* `--realistic` config is `M76-MODES` — owned, sequenced, and the only
context that can do the schema bump deliberately. Do not delete from a cleanup pass.

---

## D. Engine draw-tag reserved seams — KEEP (no action) [A]

Every `#[allow(dead_code)]` in `crates/engines/src/{belief,knowledge,technology,civilizations}.rs`
(`TAG_DOGMA`, `TAG_DISPOSITION`, `TAG_MYTH`, `TECH_BACK_ACTION`, `CIV_INFLUENCE`,
`CIV_SOCIAL_MORTALITY`, `CIV_SUCCESSION`) is a genuinely-reserved FROZEN draw coordinate with an
accurate comment and a live sibling tag that IS drawn. `CIV_SUCCESSION` was deliberately retired
from a live draw to a frozen coordinate (content-equivariance). The M75 stochastic-seam lever
(`civ_stochastic_seam_strength`) IS wired into the live `--realistic` path. This category is
healthy — recorded here only so a future cleanup does not mistake them for dead weight and break
NF-1 coordinate stability by deleting them.

---

## E. Knowledge-graph topology never propagates to output — WIRE (pre-M8) [A]

**The highest-value finding.** Across iterations the *engine half* was picked up — derived-channel
reinjection is live (`crates/engines/src/science.rs:398`), so the science engine composes depth>0
knowledge with a real dependency graph. But the **projection half never caught up**: the layered
structure is computed every step and thrown away at the surface.

- `KnowledgeArena::edges` (DependsOn/Refines/Contradicts topology) — written `science/graph.rs:176`,
  stored `world/arena.rs:201`. **`project_knowledge` (`world/event.rs:839`) never reads it.**
- `KnowledgeArena::derived` (derived channels) — `world/arena.rs:203`. Never projected.
- Per-node `content_key` / `band` / `sign` — `world/arena.rs:356-372`. Collapsed to bare
  confirmation counts (`event.rs:853-857`); hypothesis identity/strength/sign never surface.
- `inheritance.partition` — `world/state.rs:635`. Read engine→engine but never projected.

**Why M8 will NOT fix this on its own:** M8 is a strictly read-only re-render over the EXISTING
projection — "there is no second projection" (REQUIREMENTS-TUI.md M-1a). It can only render what is
already in the record, and the V-2 "knowledge-state summary" panel needs only the summary that
*does* exist — so the M8 planner has no signal that the richer graph is missing. Surfacing it
requires extending `project_knowledge` in `world/event.rs` + the DTO in `edge/projection.rs`, which
is core/projection work OUTSIDE M8's read-only boundary.

**Disposition:** open **`PROJ-KNOWLEDGE-GRAPH`** (new) and sequence it **before M8** so the topology
is in the record when the TUI opens. Touches `world/event.rs` (projection) + `edge/projection.rs`
(DTO/feed schema → likely a `feed_schema_version` bump, NF-6 split-gate) + a `tellings` renderer.
Collision hazard: `edge/projection.rs` — serialize against other schema-touching work.

---

## F. Serialized-but-unrendered scalars — WIRE (M8-eligible, data already in record) [A]

These DO reach the projection/record but no telling renders them — only their coarsened
derivatives surface:

- `dogmatism_accumulator` — `edge/projection.rs:322`, written `belief.rs:339`, parsed back
  `feed_read.rs:287`. Only the dogmatism *band* is rendered (`history.rs:343`); the leaky-accumulator
  level is dead weight in the schema.
- `capability` bitset — `edge/projection.rs:325`, parsed `feed_read.rs`. Only the derived
  `tool_count` scalar is rendered; *which* tech foundations a civ holds is invisible.
- `KnowledgeSummaryRenderLine` (confirmed/overturned/entrenchment) — `edge/projection.rs:387`,
  parsed `feed_read.rs:348`. Rendered by NO telling (verified: the only `.knowledge` refs in
  `crates/tellings` are test fixtures).

**Disposition:** these are **M8's job** — the data is already in the record, and M8's view list
names "4 Science → knowledge-state summary (V-2)" and "5 Technology → capability/tool summary (V-3)"
(REQUIREMENTS-TUI.md:172-173). Add to the M8 decomposition checklist so the planner wires these
panels to the existing fields rather than re-deriving coarse scalars. No projection change needed.

---

## G. Documented feed items with no emitter — triage [A]

REQUIREMENTS.md render-feed list (~L2654-2710) names items that have no projection field or no beat:

- **Per-cell maps:** `maps.rs` draws only 2 layers (`influence_peak`, `population`,
  `maps.rs:115/130`). `surface_temp`, `albedo`, `sea_level`, `continental_area`, `radiation_dose`,
  `mineral_stocks`, `nutrient`, `gpp`, `carrying_capacity`, `mortality` are all projected but never
  drawn. → likely M8 (V-map panels) since data is in the record.
- **Missing beats** (no emitter anywhere): contact / peace / standing-relations-change (L2696),
  oxygenation transition (L2666), catastrophe-as-beat (L2702), knowledge confirmed/overturned/
  transmitted (L2702). Only `CIV_WAR_BEAT` fires. → engine-layer work (emit beats), NOT M8.
- **Absent from projection entirely:** per-moon characteristics (L2655, only `moon_count`),
  species description (L2658), nomadic presence (L2669), per-lineage trait distribution
  (`LineageRenderLine.traits`, projected but unread). → projection + engine work.

**Disposition:** triage at the M7.6 close / M8 decomposition. Split into "data in record → M8 render"
vs "needs an engine beat/projection field → pre-M8 task". Not safe to assume M8 covers the beats.

---

## H. Needlessly-`pub` internal types — OPTIONAL [A]

Used internally but with zero cross-crate consumers; demoting to `pub(crate)` shrinks the API
surface without changing behavior. Not urgent. Largest cluster: the `feasibility::ledger::Census*`
enum/fn family (`CensusOutcomeClass`, `CensusExtreme`, `CensusPath`, `extreme_fraction`,
`path_fraction`, `catastrophe_rate`) + `constants::{GateBand, CensusConstants, N_GATE_BANDS,
N_CENSUS_CLASSES, N_RARITY_FLOORS}` + several `science::grammar`/`science::channel` types. Re-grep
each for external use before demoting (some are touched by harness tests).

---

## Suggested task wiring (for BACKLOG.json)

- **`CLEANUP-DEAD-PUB`** (new): delete §A (10 items) + §B (`TRADE_DECISION_BASE`). Per-crate gates.
  Zero schema impact. Independent / parallel-safe.
- **`PROJ-KNOWLEDGE-GRAPH`** (new, **pre-M8**): §E — project edges/derived/node-identity; renderer.
  feed-schema bump (NF-6). Serialize vs other `edge/projection.rs` work.
- **`M76-MODES`** (exists, pending): owns the §C decision — wire the census levers into `--realistic`
  or consciously cut them with a `constants_schema_version` bump.
- **M8 decomposition checklist** (when M8 opens): §F (V-2/V-3 panels over existing record fields) +
  the data-already-in-record half of §G (map layers). Flag the §G beats as NOT-M8.
