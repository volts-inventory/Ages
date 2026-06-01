# Round-2 Seam Recheck — REQUIREMENTS.md ↔ REQUIREMENTS-TUI.md

> Narrow re-verification after round-2 edits: (a) core gained standing relations + moon
> promotion; (b) TUI revised to consume them as renderer-side bands / from the world
> description. Confirms whether the three MINOR seam leaks + editorial nit from
> `reviews/round2/seam-critic.md` are closed, and whether the extension introduced new drift.
> Scope is the interface only; neither doc re-reviewed internally.

## Bottom line

All four items are RESOLVED. The standing-relations extension is named and scoped identically
on both sides (one continuous per-pair AGGREGATE stance, leaky accumulator, explicitly "not a
new finer granularity / not per-individual"), with the human-facing band vocabulary
(ALLIANCE / RIVALRY / TRADE-PARTNER / NEUTRAL + "trade route") declared renderer-side
after-the-fact on BOTH sides and as NOT typed kernel facts on both sides. Moons are now a
first-class part of the once-per-run world/planet description the feed exposes, and the TUI
planet card sources them from there. The run-side cell-count knob now has its own ID (C-1a
`--cells`) and the cross-refs point at it. The broader seam (determinism/header story, aggregate
granularity, bounded figures, pure-view) is undisturbed. No new leak found.

**4 of 4 resolved. No new or residual seam mismatch.**

---

## The 4 items

### 1. ALLIANCES / standing relations — RESOLVED
- **Core emits:** A per-civ-pair **standing relations** state — the pair's diplomatic stance, a
  **leaky accumulator** built from repeated trade-or-war outcomes, warming with trade, cooling
  with war, draining to neutral on lapse — explicitly "a **group-level aggregate of the pair,
  not a per-individual state and not a new finer granularity**: one stance per ordered or
  unordered pair" (REQUIREMENTS.md l.894–911). The render feed exposes "the **standing-relations
  stance between civilization pairs and its significant changes**" plus stance-change beats
  (l.1118–1124). The band labels rivalry / neutral / trade-partner / alliance + "trade route" are
  declared **renderer-side, after-the-fact named bands over the aggregate stance, not new typed
  kernel facts** on the core side too (l.907–911, l.1121–1122). The accumulator is named under the
  step-size-independence discipline (l.216, "standing-relations accumulator between civilization
  pairs").
- **TUI consumes that:** E-1a states the core emits the per-pair AGGREGATE leaky-accumulator
  stance + timestamped change beats, and the TUI derives ALLIANCE / RIVALRY / TRADE-PARTNER /
  NEUTRAL as **renderer-side named bands over that mirrored stance value** (after-the-fact, same
  idiom as tech-tier N-9), satisfying G-1. S-3 surfaces the selected civ's standing-relation bands
  "renderer-side names over the core's mirrored standing-relations stance value (E-1a), NOT typed
  kernel relation facts." E-1 logs "STANDING-RELATION stance changes (E-1a)"; N-5 narrates them as
  crossings into the renderer-named bands.
- **Names match both sides:** alliance / rivalry / trade-partner / neutral appear verbatim on each
  side; the active-war marker (S-3 `⚔ war`) is correctly tied to the live trade-or-war encounter
  beat the core still emits per encounter (l.886–900), distinct from the accumulated stance.
- **No remaining over-claim:** The TUI no longer asserts a relation state the core does not emit;
  every relation surface is the mirrored stance or a stance-change beat. Resolved.

### 2. TRADE ROUTES — RESOLVED
- **Core:** "...and '**trade route**' for a sustained trade-partner link — are renderer-side,
  after-the-fact named bands over the aggregate stance... not new typed kernel facts"
  (REQUIREMENTS.md l.907–911); feed exposes the stance "over which a telling lays the renderer-side
  ... and 'trade route' bands" (l.1121–1122). It is explicitly NOT a reified spatial object.
- **TUI:** E-1a — "A 'TRADE ROUTE' line is the renderer's name for a pair sitting in the
  trade-partner band, **not a separately reified spatial object**." N-5 — a pair settling into the
  trade-partner band is "narrated as a 'trade route'," derived after-the-fact from the mirrored
  stance (E-1a, G-1), "not from standalone typed kernel facts."
- **Both sides agree:** "trade route" = renderer label over sustained trade-partner stance, nothing
  spatial reified. Resolved.

### 3. MOON COUNT — RESOLVED
- **Core:** The planet is seeded "with **whatever moons it carries** — their count and gross
  characteristics part of the **once-per-run world description** set when the world is seeded, so a
  planet telling can report how many moons attend it and what kind, not merely whether an eclipse
  can occur" (REQUIREMENTS.md l.268–270). The render feed's exposes-list now carries "the
  once-per-run world and planet description — **including the planet's moon count and the gross
  characteristics of its moons**" (l.1112–1113).
- **TUI:** P-1 — moon count and characteristics "are read from the core's once-per-run WORLD /
  PLANET description in the feed — **the core promotes moons into that description** — and are NOT
  assumed or invented by the renderer (G-1); they share the source of day length / orbital period /
  axial tilt and stay static for the run (P-3)." Adds a graceful "moons: none" when the description
  carries none.
- **Both sides agree:** moons are a sourced field of the once-per-run description, not a renderer
  invention. Resolved.

### 4. Editorial nit (run-side cell-count parameter ID) — RESOLVED
- **TUI:** `--cells <u64>` now has its own ID **C-1a** (REQUIREMENTS-TUI.md l.53–60): run-determining,
  sets the sim's equal-area cell count, carried in the header (D-2), distinct from the display-only
  `--grid-width/--grid-height` (C-12).
- **Cross-refs repointed:** C-12 now says the simulated cell count is "read from the record header,
  **set by --cells (C-1a)**, never by this viewport flag" (l.94–96). D-2 carries "the simulated cell
  count **set by --cells, C-1a**" (l.535–536). G-7 lists `--grid-width/--grid-height` among
  display-only flags. The cross-refs no longer point at the display flag for the run-side knob.
- **Core:** unchanged and consistent — cell count is a header run constant (l.1090, l.1100–1101).
  Resolved.

---

## Broader-seam re-check (extension did not disturb the rest)

- **Standing relations scoped identically.** AGGREGATE, one stance per pair, leaky accumulator,
  explicitly "not a per-individual state and not a new finer granularity" on the core side
  (l.898–899); the TUI mirrors it as a single stance value and never claims per-individual relation
  state (E-1a, S-3). No granularity drift introduced by the new concept.
- **Determinism / header story unchanged.** The new standing-relations accumulator is folded into
  the existing step-size-independence discipline (l.216) and changes nothing in the header contract;
  TUI D-2/C-15/N-3/N-8 header and determinism-scope language is untouched and still matches core
  l.1071–1076, l.1089–1094. No new run-determining input crossed the display/run line.
- **Bounded figures / aggregate vocabulary intact.** TUI E-1/N-5/N-9 still bound figures to the
  core's BOUNDED notable-figures cast (core l.1109–1110, l.25–33); the core's "notable leaders"
  (l.947) remains the same cast, not a second concept. No change.
- **No NEW TUI-rendered term the core doesn't emit.** Re-scanned the TUI's relations, figures, and
  planet rendering:
  - S-3 cohesion %, life expectancy, active-war status — all read existing core aggregates / the
    live war beat; no new object.
  - S-1/S-2 tech-tier, cohesion, founding year, claimed-cell count, cosmology/religion axes — all
    declared renderer-side labels over core group aggregates (N-9), matching core l.1125–1128.
  - P-1 planet-card fields (archetype, habitability badge, atmosphere, mean temp, magnetosphere,
    constituents, day length / orbital period / axial tilt / moon count) — all sourced from the
    once-per-run world/planet description the feed exposes (core l.1112–1117); the previously-flagged
    moon-count gap is now the only one that needed a source and it has one.
  - "conflict outcomes" (E-1, N-5) rides the trade-or-war encounter outcome the core does model and
    emit (l.886, war/peace beats l.1118); not a new reified object. No leak.
  No reverse dangling: every core feed bullet (world/planet+species description, per-cell map fields,
  timestamped events incl. standing-relations stance, after-the-fact naming) is consumed by a TUI
  telling.

---

## Residual / new mismatches

None. The three round-2 MINOR seam leaks (alliances, trade routes, moon count) and the editorial
ID nit are all closed, and the standing-relations + moon-promotion extension introduced no new
cross-document drift.
