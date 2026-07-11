# Ages — Civilization, Species & UI Roadmap

A resumable plan for the next phase of work. Written so a fresh session (ideally on a
stronger machine — several tasks are compute-bound, see **Compute notes**) can pick up
without re-deriving the design. Every item here preserves the kernel's core invariants;
none changes the simulation dynamics.

---

## Status

**Merged (PR #30, squash `1932d97` on `main`):** the technology-lineage system.
- Seven display-only lineage vocabularies (terran, resonant, chemotroph, bioelectric,
  ember, cultivated, rhythmic) across web dashboard, `ages render --lineage`, and
  `narrate.py --lineage`; byte-identity preserved, frozen AC-P4-04 label surface untouched.
- Sense-parity-faithful auto road-classification (`classify_tech_road` in Rust,
  `classifyRoad`/`classifyLineage` in `web/src/feed/lineages.ts`).
- **Science kernel fix (SCIENCE-FORM-FIT):** candidate support was relation-blind, so the
  relation FORM a civ discovered fell to a frozen discriminant tie-break — every world
  walked the same road and Threshold/Conservation were starved everywhere. Now the observed
  gated band-levels pick the form (`form_fit` in `crates/science/src/search.rs`, scaled
  support encoding `base * SUPPORT_SCALE + fit`). Provably order- and floor-preserving.
- Road narration in chronicle / history / prose; narrate.py parity drift fixed; 3 clippy
  fixes. All 88 workspace test suites green.

**Delivered on `claude/complete-roadmap` (this pass):** tasks #7, #8, #10, #11, #12, #13, #14,
#15, #16(1), and the closed-form arm of #9. Summary:
- **#15 / #16(1) (web):** the Surface view was already terrain-first (the gold-tint root bug in
  `surface.ts:82` was dead code once the political overlay landed); the fix was an HONEST legend —
  `renderField` now reports `SurfaceFacts` and the legend shows only what was painted (oceans named
  by the real solvent, ice/nations dropped when absent, undifferentiated crust flagged). The
  `TechnologyTab` civ label is now bijective base-26 (A…Z, AA…), fixing the >26-civ glyph garbage.
  *Deeper #16(2)/(3) colour/typography polish still wants a real 10,242-cell render to verify.*
- **Engine primitives (byte-identical):** `star::world_luminosity_factor` (pure, the single source
  `write_owned_fields` now calls — guarded by `world_lum_sim_parity`) and `climate::climate_lum_viable`
  + `CLIMATE_VIABLE_LUM_LO/HI` expose the engine's own latch band closed-form.
- **`crates/seedbank` (new, std-only leaf):** #7 `climate_viable_fraction`, #8 `viable_config`,
  #12 `OutcomeTier`/`SeedKey`/`SeedRecord`/`SeedDb` (versioned TSV persistence, query API), and
  #9/#13 `scan_range` (resumable, closed-form-forecloses the doomed tail before simulating).
- **#8 (cli):** `ages run` refuses a provably-doomed config with a reason (`--force` overrides).
- **#13 (census):** `seed_scan` binary wires the census oracle behind `scan_range` → the DB.
- **#10 / #11 (feed + web):** per-cell organism descriptors projected into the biosphere feed
  (`feed_schema_version` 10→11, narrate.py mirrored 5→11), and a "Cast of Lineages" species catalog
  in the Life tab tying each species type to the road its senses would drive.
- **#14 (server + web, closed-form slice):** `GET /api/viability` + a live verdict badge and
  "Generate random (not provably doomed)" in the run dialog.

**FINDING → DECISION:** the old CLI-DEFAULT `civ_rich` profile carried `luminosity_spread = 0.10`
(not 0.40), so `world_lum ∈ [0.9,1.1]` was entirely in-band and the closed-form CLIMATE filter culled
NOTHING under it — AND it saturated `CIV_CEILING = 128` on small grids (the degenerate artifact).
Both make it unreasonable, so the every-world-civ mode was **removed**: the rare-emergence
`provisional`/`Default` census (spread 0.40, ~25% viable / ~75% doomed) is now the SOLE profile.
Dropped `--realistic` (flag + `RunArgs` field), the run-dialog profile selector, the `/api/config`
profiles list, and the WS `realistic` param — `ages run`, `/ws`, `/api/viability`, and `seed_scan`
all use provisional. The `civ_rich()` constructor + `CivRich` enum variant remain so old `CivRich`
records still reproduce and the kernel civ-emergence tests still run, but no production path selects
it. The UI `min_cells` is now the census floor (64).

**Resolved after the initial pass:**
- **#9 deeper arm — DONE, with a finding.** `run_one_with_foreclosure` in `harness/census` stops a
  run the instant the whole committed `Population` reservoir is drained to ~0 (a PROVABLE
  life-is-impossible-forever fixed point — not a time cutoff). The corpus test
  `foreclosure_preserves_outcome` proves it changes no classified outcome. **Finding: it is sound but
  INERT** — `Population` is conserved (never drains to zero), so the only provable foreclosures are the
  climate-latched worlds, which the seedbank scan already rejects CLOSED-FORM before simulating
  (roadmap #8). A non-inert deeper foreclosure would need a biased time/stability cutoff, which the
  roadmap rules out. Kept as a sound, guarded mechanism + the documentation of the finding.
- **#13 — DONE (0..8000).** A real sweep ran via the release `seed_scan` (extended 0..2000 → 0..8000,
  resumable): 6015 closed-form-doomed skipped, ~1985 simulated → 3167 frozen / 2995 boiled / 1266 dead
  / 239 microbial / **333 civ** (572 life-bearing). The server serves this live (`/api/coverage` →
  `{scanned:8000, life:572, civ:333}`). `seeds.db` is gitignored.
- **#14 — DONE.** `/api/good` (draw-good-at-tier), `/api/coverage`, and the `db_tier` field on
  `/api/viability` (known good/bad) all read the DB; the run dialog has "Generate good (civ/life)"
  buttons + a live coverage line + a "scanned: grew a civilization" verdict note.

**Scale verification (browser-free):** seed 14 ran cleanly at **2562 cells** (573 MB of valid feed,
no OOM on a 24 GB machine) and at 642 cells — the pipeline works far beyond the degenerate 32-cell
config. OBSERVATION: the render feed is very verbose at scale (a 642-cell / 48-step record is ~350 MB —
the per-cell map + fixed-K biosphere arrays dominate). A future feed-slimming pass (sparser per-cell
map emission / delta keyframes) is worth considering; it is orthogonal to these roadmap tasks.

**Still pending:**
- **#13 at even larger scale:** the catalog covers 0..8000; a broader sweep wants more cores/time.
- **#16(2)/(3):** the dataviz colour/legend/typography polish. Still requires visual verification on a
  RENDERED large-grid world — this environment has 24 GB RAM (renders fine) but NO browser
  (no Chrome/Chromium/Playwright), so the visual pass can't be validated here. The colormaps are a
  deliberate dark-atlas aesthetic; changing them blind risks regressing the look, so this is left for a
  session with a browser. (#16(1), the concrete label-overflow bug, is fixed.)

---

## Invariants (do not break these)

1. **Science correctness / physics dynamics are never altered.** Every task below either
   (a) decides *which* configs to run, (b) *remembers* outcomes, or (c) *surfaces* data the
   kernel already computes. No task changes an engine's math.
2. **Determinism (NF-1):** same `(seed, cells, steps, constants_fingerprint)` → same world,
   forever. This is what makes the seed database sound and cacheable.
3. **Conservation (NF-2):** no flux off a mass-closed reservoir.
4. **Byte-identity / versioned constants:** any new lever defaults to a neutral value that
   keeps existing records byte-identical; changing it is a new constants fingerprint. Feed
   shape changes bump `feed_schema_version` and must be mirrored in `narrate.py`.
5. **Anti-omniscience (AC-P2-04):** emitted/render data carries only gated *qualitative*
   descriptors (small enums / bitsets / band indices), never a true reservoir value.

---

## Key facts established this session

- **Civ count:** `CIV_CEILING = 128` (`crates/world/src/state.rs:82`). The default
  every-world-civ (`civ_rich`) profile cranks `civ_emergence_rate` to `5e-3` and saturates
  the ceiling; the realistic profile uses `1e-6` (rare, ~1/512 intelligence floor). 128 civs
  on a 16–32-cell grid is the degenerate small-grid artifact, not organic growth.
- **Climate viability is closed-form.** Each world's fate-luminosity `world_lum` is a single
  genesis draw: `world_lum = 1 + spread·(2·draw − 1)` (`crates/engines/src/star.rs`), a pure
  function of the seed — computable WITHOUT simulating. The climate engine permanently
  latches dead below `world_lum = 0.9` and above `1.1` (`CLIMATE_COLD/HOT_LUM_THRESHOLD`,
  `crates/engines/src/climate.rs:233-234`). At the default `luminosity_spread = 0.40`
  (`constants/lib.rs:1293`) `world_lum ∈ [0.6, 1.4]`, so ~**25%** of seeds are climate-viable
  and ~75% are provably doomed and rejectable for free.
- **Intelligence is emergent, not a genesis parameter.** Only climate can be pre-filtered
  closed-form; abiogenesis→complexity→minds→civ depend on the deep-time trajectory. You
  filter the hopeless and *observe* the rest — you never predict intelligence.
- **Species are per-cell, not per-planet.** Each cell has its own fixed-K lineage-slot arena
  (`crates/world/src/arena.rs:184`), its own `focal_lineage`, and per-cell organism
  descriptors (body plan, size, tempo, sense modalities, mind type, manipulator) written by
  `senses_minds.rs`. A world is a mosaic of many lineages; multiple intelligent species per
  planet is the norm. BUT those descriptors are **not emitted** to the render feed (the feed
  carries only trophic level, biomass, population, a traits vector) — see task #10.
- **Life requires a solvent.** Habitability gates on the world's liquid-solvent band
  (`life.rs:338`); a `hydrosphere == 0` world can't originate life (`climate.rs:642`). A
  world with civs provably has a hydrosphere. An all-land-looking map is an *undifferentiated*
  water world (stagnant tectonics never carved basins) plus the map bug below — never dry.
- **The map readability bug:** the Surface compositor mixes every civ-claimed cell **50–90%**
  toward settlement gold (`web/src/lib/surface.ts:82`, `f = 0.5 + 0.4·influence`). A
  civ-saturated world paints the whole map gold and buries the terrain.

---

## Work streams & tasks

Dependency notation: `A → B` means B is blocked by A.

### Stream A — Seed viability + outcome database
The user's flow: a persistent good/bad seed database with **Generate random** (random seed
not provably doomed & not known-bad), **Generate good** (from the DB at a chosen outcome
tier), **manual seed**, and a **settings scan** that populates the DB. All physics-honest;
"good" is a *selected* sample (label it so), manual is unfiltered.

- **#7 — Measure the climate-viable seed fraction.** Compute `world_lum` closed-form over a
  large seed range (no simulation); confirm the derived ~25% in-basin at `spread = 0.40`.
  Foundation for #8. *Cheap.*
- **#8 — `viable_config(seed, cells)` pre-flight gate** *(← #7)*. Closed-form climate check
  (reject `world_lum ∉ [0.9,1.1]`, reading the engine's own thresholds — zero physics change)
  + grid floor (reject cells below the census grid, ~64). Wire into `ages run` (refuse a
  doomed config with a reason) and as the instant filter behind "Generate random". Necessary-
  condition filter, NOT a guarantee. Neutral-default / fingerprint-safe. *Cheap.*
- **#9 — Foreclosure-only early-exit gates.** Abort a run the instant the intelligence chain
  is *provably* dead (climate latched dead, reproduction reservoir exhausted). Correctness-
  preserving (only skips worlds that CANNOT produce a civ). **No time-based cutoffs** — those
  bias the sample. Makes the scan (#13) cheap. *Medium.*
- **#12 — Seed-config outcome database (schema + persistence).** Each row keys on
  `(seed, cells, steps, constants_content_fingerprint)` and stores the classified outcome
  tier `dead|frozen|boiled|microbial|civ` + peak `n_civ` (NOT a bool — "good" is a threshold
  chosen at query time). Fingerprint in the key auto-invalidates stale rows. Persistence: a
  versioned file (JSON/SQLite) the server reads/writes. **Open decision:** ship a small
  curated good-seed catalog in-repo (works out of the box) + grow a local DB via scan
  (recommended: both). Query API: draw-random-not-bad, draw-good-at-tier, lookup-verdict.
- **#13 — Background seed-scan job → populate the DB** *(← #12)*. Resumable sweep reusing the
  census harness (`harness/census`, already a pure seed→outcome classifier). Cheap by
  construction: closed-form-reject ~75% (#8), foreclosure-abort duds early (#9), pay the
  O(n_civ²) civ cost only on the viable tail. Settings-launched, incremental, resumable.
  ***Compute-bound — the main reason to resume on a stronger machine.***
- **#14 — Run-dialog UX: Random / Good / Manual + Settings scan** *(← #12)*. Four paths (see
  stream intro); manual entry shows a live verdict badge (closed-form climate instantly +
  known good/bad/unknown from DB); settings panel launches/monitors the scan & shows DB
  coverage. Record always stores the real kernel seed (exact reproduction). Label "good" as a
  selected sample honestly.

Current seed flow (baseline): user-supplied. Browser pre-fills a suggested seed 7
(`crates/server/src/config.rs:14`), editable, with a 🎲 random button (`RunDialog.tsx:63`).
`ages run --seed` is required. No filtering today — ~75% of seeds are climate duds.

### Stream B — Species catalog
- **#10 — Project organism descriptors into the biosphere feed.** Add
  `body_plan, body_size, metabolic_tempo, sense_modalities, mind_type, manipulator_capability`
  (already in `WorldState` per cell) to `LineageRenderLine` (`crates/edge/src/projection.rs`)
  + the RenderState wire (`crates/world/src/event.rs`) + the tellings view
  (`crates/tellings/src/feed_read.rs`). Bump `feed_schema_version`; mirror in `narrate.py` if
  it reads the affected frame. Keep anti-omniscience (gated qualitative descriptors only).
  This also surfaces WHY a civ walked a road — sense modalities ARE the road-determining input.
- **#11 — "Cast of Lineages" species catalog** *(← #10)*. Dedup per-cell focal lineages into
  distinct species types keyed on `(body_plan, size, tempo, sense-modality set, mind_type)`;
  render a Life-tab panel (replacing the trophic-only aggregate) + a species section in
  history/prose. Tie each type to the tech road its senses would drive. Honest scope: a
  per-cell descriptor-bundle clustering, not a global phylogeny.

### Stream C — UI / map fixes
- **#15 — Fix Surface-map readability.** Root bug: the 50–90% gold nation tint
  (`web/src/lib/surface.ts:82`). Make Surface terrain-first — nations as restrained
  low-opacity tint or thin borders, or move full political view to the dedicated
  Civilization-influence layer. Honest legend: when crust is undifferentiated (near-uniform
  `sea_level`/`continental_area`, e.g. stagnant tectonics), say so instead of showing
  Ocean/Land/Ice swatches that don't appear; surface real oceans when they exist. **Load the
  `dataviz` skill before touching colors/legends.** Verify on both a differentiated
  (mobile-tectonics, large-grid) and an undifferentiated world.
- **#16 — UI polish pass** (dataviz-guided). (1) Tooling-leaderboard civ labels overflow past
  'Z' into garbage glyphs (`¬`, `®`, `²`) at >25 civs — `civLabel = String.fromCharCode(65+i)`
  in `web/src/tabs/TechnologyTab.tsx`; fix to A…Z, AA… or the civ index. (2) colormap/legend
  consistency across all analytical layers, light/dark-aware. (3) spacing/typography/legibility.
  Verify against a real large-grid world, not the degenerate 32-cell test config.

---

## Recommended build order

1. **#15 map overlay fix + the #16 leaderboard-label one-liner** — fast, highest visible
   impact; then re-screenshot a real 10,242-cell mobile-tectonics world to establish the true
   UI baseline before deeper polish.
2. **#12 (DB schema)** — the keystone unblocking #13 and #14; pure infra, no kernel risk.
3. **#7 → #8, and #9 in parallel** — the cheap filters that make the scan affordable.
4. **#13 → #14** — fill the DB, then wire the four-button dialog. *(#13 wants the strong machine.)*
5. **#10 → #11** — species catalog; independent, run anytime.

---

## Compute notes (why a stronger machine helps)

This session ran in a small container that **OOM-killed the default 10,242-cell run** and
was slow even at 64–162 cells; only tiny grids (16–32 cells, degenerate) or the lighter
`--realistic` profile completed. Consequently the screenshots were of a degenerate 32-cell
world, and no full-scale seed sweep was possible.

- **#13 (seed scan)** and any **large-grid / full-census sweep** are the compute-bound items —
  they want real cores + RAM. The census "deep corpus" is documented at ~1.75h for N≤512 at
  64 cells.
- **#15/#16 verification** wants a real 10,242-cell world rendered, which needs the RAM the
  small container lacked.
- To drive/screenshot the dashboard: `./target/release/ages serve --port <N>`, then Playwright
  with `executablePath: "/opt/pw-browsers/chromium"` (the pinned browser; do NOT
  `playwright install`). The `ages` binary is the **server** crate: `cargo build --release -p
  ages-server`.

---

## Open decisions to confirm on resume

1. **Seed-DB location** (#12): in-repo curated catalog vs local SQLite vs both. (Lean: both.)
2. **"Good" bar** for Generate-good (#14): life (~19%, cheap) vs civ (~1/512, expensive) —
   or a user-selectable tier (recommended, since #12 stores the tier not a bool).
3. **Manual-seed UX** (#14): validate-in-place (warn on a doomed seed) vs allow-anything with
   a verdict badge. (Lean: allow-anything + live verdict badge — honest.)
4. **Depth of UI polish** (#16) after the map fix + real-world screenshot.

---

## Branch / git

Follow-up work restarts the designated branch from the latest `main` (the previous branch
was merged as PR #30). This doc lives on `claude/resonant-civilization-ages-vnye8j` rebased
onto `main` @ `1932d97`.
