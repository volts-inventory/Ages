# STATUS — snapshot (overwritten each checkpoint) — RESUME POINT for a fresh session

## ★ NEXT-ACTION (resume here) — updated 2026-06-13 (M8 CLOSED + post-M8 binary unify MERGED)
NEXT-ACTION = **none pending — at a clean, gated checkpoint on `main`.** M8 (the full interactive TUI per
REQUIREMENTS-TUI.md) CLOSED (D-133, audit cycle-2 CLEAN PASS). The post-M8 UX refactor is MERGED to main
(PR #20, D-134): ONE `ages` binary — `ages tui [flags]` is the dashboard (former `ages-tui` binary),
`ages run|reproduce|render` delegate to `ages_cli::run_cli`, bare `ages` prints usage; `--ticks-per-sec`/
`--tps` added (display-only, `tick_rate_ms = round(1000/tps)`); the briefly-added `--years-per-sec`/`--yps`
was dropped (displayed year == macro_tick ⇒ no render-speed effect). The dead `crates/cli/src/main.rs` was
deleted (it would auto-discover as a redundant `ages-cli` bin). All gates green (fmt/build default+checkpoint/
clippy --workspace --all-targets/ages-tui 385 tests/G-2 firewall); README + tracking docs (DECISIONS D-134,
BACKLOG POST-M8-BINARY-UNIFY, PROGRESS, CODEMAP) brought current.
DEFERRED post-M8 (audit-accepted, NON-BLOCKING): M8-MAP-M4-HUE, M8-DATA-TABS-BEATS, M8-NARRATOR-BOUNDED.
NO GitHub CI (D-053). cargo is orchestrator-only.

IN-FLIGHT (branch `claude/tui-architecture-7bpsjy`, NOT yet merged — updated 2026-06-16, D-135): a
user-requested dashboard UX series on top of post-M8 main. The World tab gained a LIVE NARRATION PANEL
(N-13) and a RESPONSIVE wide layout — three columns `sidebar | map | narration` (L-9a), fill-height band
(L-9b), the map re-bins to fill width with `--grid-width/-height` as a floor (L-9c / amended G-3), and the
redundant World-tab event log is dropped when the panel is present (E-6). All display-only (G-7), byte-stable
at a fixed canvas (D-3). Gated: `cargo build` / `clippy --all-targets` / `test -p ages-tui` green (378 lib +
integration), G-2 firewall intact; REQUIREMENTS-TUI.md + README + DECISIONS (D-135) + PROGRESS updated.
Next: review / merge to main (no PR opened yet).

[stale-but-historical below] Prior NEXT-ACTION was MAP-PANE REWIRE (now done):
Rewire BOTH the live pane (crates/tui/src/panes/map.rs) AND the post-run report (crates/cli/src/render.rs)
to call `ages_tellings::maps::render_world_map` (the §4 M-1a terrain/biome/digit map) instead of the old
`render_maps` (territory/intensity) — so report==pane byte-identity is REAL; composite the M-5a/M-6/M-7
overlay using `WorldMapGrid.owner_cell` → `grid.neighbors()` for TRUE boundaries; use the tellings BIOME
constants (delete the pane-local dup). Owns map.rs + map_overlay.rs + cli/render.rs. THEN MAP-MONO-LEGEND
(deps MAP-PANE) → INPUT-FOCUS (deps MAP-PANE+SIDEBAR+EVENT-LOG) → PACE-CLOCK → 4 data tabs → TAB-COMPACT →
REPLAY-SCRUB (needs the deferred disk checkpoint-store — DONE as M8-CHECKPOINT-SERDE) → H2-ACCEPTANCE →
MILESTONE-CLOSE. Also pending: M8-NARRATOR-BOUNDED (O(1) emitter, off critical path) + deferred M8-NARRATE-PY.

WAVE 5 DONE: MAP-RENDER (grid.centroid additive — kernel byte-identical; the §4 M-1a renderer in
ages_tellings::maps; a fresh critic caught + we FIXED a hemisphere-INVERSION in grid.centroid that the
determinism gate could NOT catch because the area path uses the cos DIFFERENCE — L142) + NONINTERACTIVE-DUMP
(§10 frame dump; narrate.py ABSENT → deferred M8-NARRATE-PY). No feed-schema bump (D-132 collapsed: centroid
is a pure fn of n_cells). Tasks 150 done / 8 superseded / 13 pending / 1 deferred.

--- prior (M8 wave 4) ---
NEXT-ACTION = **DISPATCH M8 WAVE 5**: (critical path, DETERMINISM-SENSITIVE — gate golden/determinism)
**M8-MAP-FEED** (surface per-cell centroid lat/long + producer-biomass into the render feed; feed_schema
bump, NF-6 re-render axis — like PROJ-KNOWLEDGE-GRAPH; owns edge/projection.rs + world/event.rs +
feed_read.rs + constants/lib.rs — COLLISION HAZARDS, serialize) — then M8-MAP-RENDER (M-1a terrain/biome/
digit renderer in tellings/maps.rs, report+pane share it) — then MAP-PANE REWIRE (blit §4 map + composite
overlay). PARALLEL off critical path (disjoint): **M8-NONINTERACTIVE-DUMP** (§10 F-1; owns noninteractive.rs
+ narrate.py) and **M8-NARRATOR-BOUNDED** (O(1) emitter; owns tellings/live.rs + narrator/stream.rs — NOTE
both MAP-RENDER and NARRATOR-BOUNDED touch tellings, different files: maps.rs vs live.rs, disjoint).

WHY MAP re-sequenced (D-132): a fresh critic found MAP-PANE blits render_maps = the M6/P4 TERRITORY map,
NOT the §4 terrain/biome/M-1a map; the feed (PerCellMapRenderView) lacks per-cell centroid + biomass so
M-1a is unimplementable without a feed enrich. MAP-PANE -> BLOCKED behind M8-MAP-FEED + M8-MAP-RENDER.

WAVE 4 (3/4 ACCEPTED): CARDS (P-1..P-4, fmt_num round-half-even; G-1 sociality_tier fixed) + SIDEBAR
(S-1..S-6, trend deadband, 0-civ-safe) + EVENT-LOG (E-1/E-3 dedup; war-keyframe fix). 180 tui tests green.
Lessons L141. Known upstream gap: EventView::Beat carries no civ-pair identity → log dedup over-merges
distinct wars/contacts (fix at the beat EMITTER, a follow-up). Pane panes/ wired (panes/mod.rs + lib.rs).

--- prior (M8 wave 3 DONE) ---
NEXT-ACTION = **DISPATCH M8 WAVE 4 (parallel, disjoint pane files, orchestrator owns lib.rs)**:
M8-MAP-PANE (panes/map.rs+map_overlay.rs — M-1a blit, byte-identical to report keyframe) + M8-CARDS
(planet/species cards P-1..P-4) + M8-SIDEBAR (per-civ S-1..S-6) + M8-EVENT-LOG (E-1..E-4) + M8-NONINTERACTIVE-DUMP
(§10 F-1, deps COMPOSITOR+NARRATOR — both done). All consume the FrameContent contract + feed_read DTOs +
the Regions/Compositor/width seam. NOTE: MAP-PANE may extend crates/tellings/src/maps.rs (M-6 overlay
precedence, D-130 ambiguity #6) — if so, SERIALIZE it against any data-tab task that also touches maps.rs.
After wave 4: MAP-MONO-LEGEND (deps MAP-PANE) → INPUT-FOCUS (deps MAP/SIDEBAR/LOG) → PACE-CLOCK → data tabs.

WAVE 3 DONE: LIFECYCLE-QUIT + RESIZE-DEGRADE + NARRATOR-RUST. Narrator took 4 review rounds (byte-identity
N-3a → cap=None hang BLOCKER → error-path thread-orphan), all resolved+regression-tested; delta-emit is
O(record) (follow-up M8-NARRATOR-BOUNDED opened). 98 tui tests green. Lessons L138-L140.

--- prior (M8 wave 2 DONE) ---
NEXT-ACTION = **DISPATCH M8 WAVE 3 (parallel, all crates/tui, disjoint files; orchestrator owns lib.rs
integration)**: M8-LIFECYCLE-QUIT (T-4/H-4 RunAborted + clean RunEnd exit codes; owns lifecycle.rs) +
M8-RESIZE-DEGRADE (L-5/L-6/L-8 live resize+recompose over the COMPOSITOR; owns resize.rs/degrade.rs/
screen.rs) + M8-NARRATOR-RUST (N-1..N-12 + F-1 prose narrator, --narration/--replay-narration; owns
narrator/{mod,stream,replay}.rs). Pattern proven in wave 2: implementers write only their module files;
orchestrator adds `pub mod` wiring + runs all gates. After wave 3: MAP-PANE/CARDS/SIDEBAR/EVENT-LOG
(deps RESIZE-DEGRADE) become ready.

WAVE 2 DONE (commit pending) — THREAD-SEAM + COMPOSITOR + CHECKPOINT-SERDE, all gates green + clean
critic round (1 MAJOR found+fixed: checkpoint sidecar provenance guard). Default build BYTE-IDENTICAL.
ratatui+crossterm live (D-129); checkpoint feature gated, serde-free default. Lessons L134-L137.
Seam now in crates/tui: seam/mirror/pace (thread fan-out + mirror + pacing), regions/width/compositor
(layout + width discipline + diff-paint); checkpoint store in cli (feature-gated, provenance-guarded).

--- prior (M8.1 BOOTSTRAP done) ---
NEXT-ACTION = **DISPATCH M8-THREAD-SEAM** (M8.1, depends on BOOTSTRAP=done). Build the kernel↔UI thread seam:
the kernel runs `ages_cli::run_until_stop_to_writer`/`run_segment_to_writer` on its FP-owning thread, fanning
the NDJSON feed out to (i) the `--out` writer (lossless, H-3a backpressure) and (ii) a BOUNDED UI channel
(H-1) that the UI thread drains, with the H-3 RESYNC PREFIX (header + latest keyframe + events-since) for a
late subscriber. Carry FORWARD-NOTE from L133: `CrosstermBackend::new` takes ownership of a writer — build the
Backend over a SEPARATE `io::stdout()` handle, NOT the TerminalGuard's; quiesce the render thread before the
guard drops (restore can interleave with a render on the global stdout lock). THEN M8-LIFECYCLE-QUIT (T-4/H-4
RunAborted + clean RunEnd exit codes). M8-COMPOSITOR (M8.2) also depends only on BOOTSTRAP (can run alongside).
Early parallel branches off BOOTSTRAP: M8-CHECKPOINT-SERDE (M8.9, owns crates/world/{state,event}.rs —
collision-hazard, NEVER parallel with other world edits) and M8-NARRATOR-RUST (M8.8).

M8.1 BOOTSTRAP DONE (commit pending): crates/tui scaffold (lib+bin), ratatui 0.29 (default-features=false,
features=["crossterm"]) + crossterm 0.28 wired; TerminalGuard RAII (F-2); G-2 firewall test green (forbids
network/LLM only — engine/edge legit via run seam, L131); deny.toml gained targeted ignore RUSTSEC-2024-0436
(paste unmaintained via ratatui, D-131/L132). All gates green. Lessons L131-L133.

M8 PLAN: build/M8-PLAN.md. 23 tasks, M8.1–M8.10. Stack decision D-129 (ratatui+crossterm, content stays in
ages_tellings; byte-stable canvas = claim-2 upstream, live paint = claim-3 not byte-stable). Planner defaults
ratified D-130. ratatui fetch CONFIRMED (exit 0, ~70 transitive crates). Critical path:
BOOTSTRAP→COMPOSITOR→RESIZE-DEGRADE→{MAP,CARDS,SIDEBAR,LOG}→INPUT-FOCUS→PACE-CLOCK→{4 data tabs}→TAB-COMPACT→
H2-ACCEPTANCE→MILESTONE-CLOSE.

SEAM crates/tui CONSUMES READ-ONLY (all impl+tested in M7.6): `ages_tellings::feed_read` (view DTOs +
FeedWindow + read_window) · `ages_tellings::{live::{render_live,render_live_from_record,frame_at_keyframe,
snapshot_at_keyframe}, maps::{render_maps,MapViewport}}` · `ages_cli::{run_until_stop_to_writer,
run_segment_to_writer,ResumePoint,CONTINUOUS_RUN,reproduce_to_tick,reproduce_to_tick_to_writer}`. DEFERRED disk
checkpoint-store (D-124) is now task M8-CHECKPOINT-SERDE.

--- prior M7.6 close context retained below ---

M7.6 CLOSED (D-128): all 11 backlog tasks done; full suite 1458 passed/0 failed/9 ignored; clippy+fmt clean;
golden determinism + conservation green (production byte-unchanged); runtime smoke green; scoped mutation on
read_window/FeedWindow 18 caught/0 missed (100%); CODEMAP regenerated. M7.5 was already fully closed.

JUST DONE — **CLEANUP-DEAD-PUB** (this checkpoint, status=done, D-127): 7 dead pub items DELETED (real
properties folded onto live paths), 2 DEMOTED to `#[cfg(test)]` (from_state_with_census + social_mortality_
arm_balances — dead pub but exercise LIVE readers via 12 / flagship AC-P3-01 tests), `TRADE_DECISION_BASE`
deleted, `set_collapse_tags` kept. CORRECTION: `engine::step_ctx` was an audit FALSE-POSITIVE (live at
engine/lib.rs:485+543) — KEPT. Per-crate gates + workspace build/clippy + golden_seed + conservation green;
production byte-UNCHANGED.

ALL 6 CONT-* DONE: LOOP (open-ended driver) / STREAMING (read_window+FeedWindow) / REPRODUCE (resume engine
+ reproduce_to_tick; disk checkpoint-store serde DEFERRED to land with M8) / ACCEPTANCE (outcome_trajectory)
/ PHYSICS (long_run_report). M8/TUI BUILDING BLOCKS (all committed, consume read-only from a parallel session):
ages_tellings::{read_window, FeedWindow}; ages_cli::{run_until_stop_to_writer, run_segment_to_writer,
ResumePoint, reproduce_to_tick}; the `live` telling module. Put the TUI in a NEW crate (crates/tui) off
latest main to avoid conflicts.

JUST DONE — **CONT-PHYSICS** (this checkpoint, status=done, D-126): verified long runs stay a LIVING HISTORY.
Physics already correct (Star main-sequence brightening BASE→2·BASE + XUV decay, age=tick·dt). `long_run_report
(seed, constants, cells, early, late)` (census harness) + `cont_physics.rs` (provisional, corpus 3, 16 cells,
horizon 768=4×CENSUS_STEPS, parallel): CONT-PHYS-01 totality+conservation (no abort over 768 ticks) / -02
stellar evolution (insolation rises, XUV falls) / -03 epoch turnover (≥2 classes) / -04 determinism.

PRIOR — **CONT-ACCEPTANCE** (done, D-125): open-ended acceptance via the outcome
TRAJECTORY. `outcome_trajectory(seed, constants, snapshot_ticks)` (census harness) samples the verdict at a
SCHEDULE of ticks at the SAME sparse keyframe cadence as run_one; at [CENSUS_STEPS] it equals run_one's
endpoint BY CONSTRUCTION (192-baseline preserved). `cont_acceptance.rs` (provisional, corpus 12, schedule
[48,96,144,192], parallel, ~140s): CONT-ACC-01 baseline-preserved, -02 determinism, -03 structure, -04
discriminating + settling. Also fixed latent clippy in census test/example targets (gate lints lib only).

PRIOR — **CONT-REPRODUCE** (done, D-124): the checkpoint determinism model.
(1/2) resume engine: `ResumePoint{tick,world,epoch}` = the COMPLETE loop-carried kernel state (EmissionContext
stateless; rest rebuilds from header), so `run_segment_to_writer(&Header, Option<ResumePoint>, cap, stop, w)`
recomputes only `[C,N)` BIT-FOR-BIT (NF-1). (2/2) `reproduce_to_tick(path, target)` reproduces a record's
prefix to tick N, event lines byte-identical to the original (resumes from a checkpoint when given, else
genesis). Finite/continuous paths byte-identical (golden green). 2 proof tests. DEFERRED (scoped, non-blocking):
the DISK checkpoint store (serde over ~52 ages-world types + sidecar format) — lands with M8's continuous TUI;
reproduce-to-N is correct today via genesis prefix, the store only accelerates it.

PRIOR — **CONT-STREAMING** (done, D-123): bounded-memory READ. The WRITE side
already streamed (edge bounded sync_channel cap=64 + per-event FeedWriter write; nothing accumulates). Added
`read_window<R: BufRead>(reader, capacity) -> FeedWindow` (tellings/feed_read.rs): streams the header (same
split-gate) then folds each event into a `capacity`-bounded ring (VecDeque) ⇒ O(capacity) RAM regardless of
record length. `FeedWindow`: dropped()/total_events()/keyframes()/beats()/events()/latest_keyframe(). Kept
`parse_record` for finite records. New `FeedReadError::Io`. 5 new tests + clippy green. No live-tail loop yet
(M8/TUI wiring). [[ages-every-seed-unique-habitable-world]]

PRIOR — **CONT-LOOP** (done, D-122): the kernel run loop is now OPEN-ENDED.
Private `drive(header, cap: Option<u64>, should_stop: FnMut(u64)->bool, writer)` replaces the hardcoded
`for 0..n_steps`; termination = cap reached OR stop predicate fires (checked at loop top, before any draw).
Finite public API (`run_to_writer_for`/`run_to_bytes`, u64) kept stable — delegates with `Some(n_steps)` +
`|_|false` ⇒ BYTE-IDENTICAL (golden_seed + reproduce-from-header green). New `run_until_stop_to_writer(...,
Arc<AtomicBool>, writer)` is the continuous entry (cap=None runs till stop; header n_steps = `CONTINUOUS_RUN`
= u64::MAX sentinel, reproduce deferred to CONT-REPRODUCE). 3 new tests (capped==finite, continuous-stopped-
at-K==capped-at-K, prearmed-stop==header+RunEnd). NO CLI continuous flag yet (needs an event loop to drive
the stop flag → folded into M8/TUI + CONT-STREAMING). 16 run-module tests + clippy green.

PRIOR — **M76-MODES** (done, D-121): default `ages run` = every-world-civ `CivRich`; `--realistic` opts in
to the demoted rare-emergence `Default`/provisional census. Pure `profile_for(realistic)` + no-sim mapping
test; cli tests on `--realistic` (suite 765s→~210s). Header-encoded ⇒ reproduce reconstructs profile (NF-1).

RICH-TECH COMPLETE (D-114/116/119/120, all committed, all gates green incl census OD-7):
- BAND-2 UNLOCKED (D-120, commit bb6b577): apex depth-2 tier realizes. seed0 charge=5: bands "0--"→"012",
  union 9→25 distinct tools, end=Microbial, life=true, full 192-tick run. Fix = gate reads biomass+buried
  (fossil reserve), burn at biomass throughput, conserved back-action ONCE PER ARM PER STEP (NF-2). All
  civ_rich-effective; provisional byte-identical (OD-7).
- SEARCH PERF (D-119, commit ea48e96): 2.9x (1581→552 s/seed) — the census is gradable.
- Resource+depth chain (D-114/116): charge 5.0, science-engine committed-mirror, phase-window 1.3, basis 64,
  binary-deepening. RUNTIME: civ_rich ~9 min/seed (deep knowledge); keep acceptance corpora N=4-8/wave.
VERIFYING: N=4 band-2 sweep (bands 012 + AC-CIV-01..04 across seeds) — running. Then commit + below.
NEXT (in order):
M76-CIV-GUARANTEE (in_progress) — "a bunch of tools" campaign. D-114 + D-116 IMPLEMENTED + ALL GATES GREEN
(build/clippy/science115/constants30/world88/engines468/determinism/oracle/census-OD7/conserve) + COMMITTED.
BAND-1 UNLOCKED: civ_rich tools union 9→14, bands "0--"→"01-", knowledge conf 26→256, ALL seeds habitable+
life (Dead=0). Fixed 3 root-cause bugs (resource charge 0.5→5.0; the science-engine-reads-HARDCODED-
provisional trap → committed-mirror for phase_primary_window_hi + deep_chain_publish; phase-lock window
miscalibration → win_hi 1.3 MEASURED). + capability basis 32→64 (unclip deep Periodic) + binary-form
deepening (deep_chain_publish-gated). 2 PRE-EXISTING test failures also fixed (D-115: stale Silicate pin +
antichain over-strict assertion). Schema 20→21. ALL civ_rich-gated ⇒ provisional byte-identical (OD-7).

BAND-2 RESOLVED (D-117): the arena-H 256→1024 bump was TESTED (user "go big") — conf grew 256→790 but tools
were BYTE-IDENTICAL (zero gain) at 1.36 GB + 82 min/N4 ⇒ band-2 is blocked by the depth-2 CHAIN, not arena
size. REVERTED (H back to 256). Band-2's marginal value is only ~2-4 deep-Periodic bits at high cost ⇒
ABANDONED. M76-CIV-GUARANTEE = DONE (band-1 union 9→14, AC-CIV-03 met on tested seeds). RUNTIME WARNING:
civ_rich is now ~5.5 min/seed (band-1 depth) — keep acceptance corpora SMALL (N=4-8) per wave; full N=64
ONLY at the milestone gate (~6 h — schedule deliberately).
NEXT:
2. **M76-ACCEPTANCE** — milestone GATE: frozen corpus asserting AC-CIV-01..04 (SPEC §6 P7.6). Probe
   `civ_tuning_sweep <charge> <N>` (release) already measures bands/union/life/habitability; turn it into a
   standing acceptance test like harness/census/tests/m76_*.
3. **M76-MODES** — DONE (see top). default = every-world-civ (civ_rich); `--realistic` = provisional/Default.
4. **CONT-*** (5 tasks: LOOP/STREAMING/REPRODUCE/PHYSICS/ACCEPTANCE) — continuous open-ended sim. ← NEXT
5. **CLEANUP-DEAD-PUB** — delete the 10 dead pub items + TRADE_DECISION_BASE (DEAD-CODE-AND-PROPAGATION-AUDIT §A/B).
6. **MILESTONE CLOSE**: regenerate CODEMAP.md, full suite, MUTATION (scoped to M7.6 changes), runtime SMOKE,
   the new AC-CIV acceptance, then the AUDIT LOOP. Then M8 (TUI).

## ★ TOOLING (this session): `civ_tuning_sweep` (harness/census/examples) decodes the capability bitset by
(form,band,channel) — run `cargo run --release -p ages-harness-census --example civ_tuning_sweep -- <charge> <N>`.
`civ_tuning_detail` (harness/census/src/lib.rs) is the lib fn behind it. ~20-22 min for N=4 (deep graphs are slow).

## ★ THESIS (D-104 + D-106): any seed -> a UNIQUE habitable, life-bearing, civ-DEVELOPING world.
civ_rich profile holds all the forcing; provisional/Default = the opt-in `--realistic` census (byte-identical).

## ★ DONE THIS SESSION (all committed; build+clippy+conservation+determinism green throughout)
RUNTIME (D-107): ~2.45x via Science-engine parallelization (Technology stays serial — intentional intra-step
  `arms` resource contention, can't parallelize byte-identically). + 4 byte-identical compute/alloc fixes
  (depth_walk memoize/hoist, zero-alloc longest_chains, inactive-(cell,civ) skip).
EVERY-WORLD-CIV CHAIN:
- AC-CIV-01 HABITABLE (D-106): civ_rich luminosity_spread=0.10 -> 0 Frozen/Boiled. DONE.
- AC-CIV-02 LIFE (M76-ABIOGENESIS done): abiogenesis_rate 1.2e-6->1e-1 -> LifeOnset=1.0, Dead=0, 8/8 civ-bearing.
- CULTURE/RELIGION: verified working (varied worldviews/dogmatism/religions). No fix needed.
- TERRITORY (D-110): civ_collapse_resource_gpp_scale 100->500 -> civs SEED influence (home_resource clears surplus).
- TECH MECHANISM (D-111/D-112): genesis_resource_charge (biomass-direct, civ_rich=0.5) -> tools CAN realize.
ENGINE DEPTH AUDIT (D-113, ALL DONE): SCIENCE depth-1 confirmation (entrenchment-bonus, non-vacuity preserved),
  LIFE trophic+traits, STAR Milankovitch, INTERIOR per-cell dynamo, CLIMATE tide-lock/ozone/ice-load,
  FIGURE-ARCS archetypes, BEATS-EMIT (oxygenation/contact-peace/knowledge-confirmed-overturned),
  PROJ-KNOWLEDGE-GRAPH (topology projected), DIFFERENTIATION (new conserved Silicate invariant, felsic flux).
PERF DISCIPLINE: caught+fixed a reintroduced memo-rebuild regression (producer_entrenchment: 183->28 s/world);
  LEARNINGS has the anti-pattern rule.

## ★ SCHEMA / KEY STATE (current)
- constants CURRENT_SCHEMA_VERSION = **20** (levers added this session: genesis_resource_charge,
  milankovitch_amplitude, tide_lock_strength, differentiation_rate — each OD-7-neutral 0.0 in provisional,
  ON in civ_rich; provisional/Default stay byte-identical).
- feed_schema_version = **5** (PROJ-KNOWLEDGE-GRAPH topology fields; NF-6 re-render axis only).
- conserved Invariants now **10** (added Silicate). HEADER_SCHEMA_VERSION unchanged.
- Decisions thru **D-113**. Learnings updated. NO GitHub CI (D-053).

## ★ KNOWN OPEN / RISKS
- Tools still LOW on most seeds (resource-capped) — M76-CIV resource tuning is the next lever (NEXT-ACTION 1).
- DEPTH-CLIMATE deferred the CONSERVED sea-level<->solvent paired transfer (shipped the non-conserved ice-load
  accumulator; the conserved version risks NF-2 — a follow-up).
- DIFFERENTIATION: feasibility STATIC ledger left at 9 axes (a SilicateArmSum static axis is an optional
  follow-up); runtime NF-2 fully enforced by the generic closure loop.
- civ_rich census is ~28-45 s/world (gate-class). Per-wave: SMALL corpus (N=4-8); full N=64 at the milestone gate.

## ★ INFRA / PROCESS (carry forward)
- cargo is ORCHESTRATOR-ONLY (subagents are sandbox-denied) — the orchestrator runs ALL gates + profiles.
- PROFILE-FIRST + re-time after any per-step/graph change (a graph-memo regression cost 4.4x once).
- COLLISION HAZARDS (serialize edits): crates/world/src/state.rs, crates/world/src/event.rs,
  crates/edge/src/projection.rs, crates/constants/src/lib.rs. Disjoint-file tasks CAN run parallel agents.
- Helper: `python3 build/_setstatus.py <TASK> <status>` flips BACKLOG.json. Cargo at ~/.cargo/bin (1.94.1).
