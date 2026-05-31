# Ages — TUI Dashboard & Storyteller Requirements

Scope: the live terminal dashboard (`--cli viewport`, interactive TUI path)
and the prose storyteller (streaming narrator + replay, Rust `<narration.rs>`
and `narrate.py`). Both consume the same NDJSON event stream the sim emits;
neither mutates it. Determinism is a hard promise: same seed + same args =>
same world, same history, same narration.

================================================================================
1. GENERAL / NON-FUNCTIONAL
================================================================================
G-1  The TUI shall render entirely from the sim's event stream — it owns no
     simulation logic and derives every panel from mirrored event state.
G-2  No network, no language model, no external services. All prose is
     templated from event data.
G-3  The dashboard shall fit a 74-column terminal (default 36x30 grid) and
     remain legible on a portrait phone terminal in compact mode.
G-4  Rendering shall be flicker-free: each frame is composed off-screen and
     painted with absolute cursor positioning, never by scrolling the screen.
G-5  Output must be UTF-8 safe on slow/mobile SSH terminals (multi-byte
     glyphs never split across writes).
G-6  The sim must never be blocked or corrupted by the UI; if the UI falls
     behind, the sim applies backpressure rather than buffering unbounded.

================================================================================
2. INVOCATION & CONFIGURATION (CLI)
================================================================================
C-1  `--seed <u64>`            Required. Selects planet, geography, species.
C-2  `--years <u64>`           Run length in planet-years (1 tick = 1 month;
                               converted via the planet's orbital period).
C-3  `--ticks <u64>`           Alternative raw tick count.
C-4  `--cli <mode>`            One of: quiet | all | highlights | viewport |
                               viewport-density. `viewport` launches the TUI
                               when stdout is a terminal.
C-5  `--out <path>`            NDJSON event-log destination (always written at
                               full speed, independent of display pacing).
C-6  `--tick-rate-ms <u64>`    Starting wall-clock pace per tick (live-adjustable).
C-7  `--frame-every-ticks <n>` Viewport re-render cadence (must be > 0).
C-8  `--viewport-log-lines <n>`Rows reserved for the scrolling log (0 disables).
C-9  `--no-color`              Disable 256-color shading; fall back to mono.
C-10 `--no-planet-card`        Hide the planet card to save vertical space.
C-11 `--no-viewport-compact`   Opt out of 1-char/cell compact layout.
C-12 `--grid-width / --grid-height`  Override sim grid (default 36 x 30).
C-13 `--temperature-unit <f|c|k>`    Planet-card temperature unit (default F).
C-14 `--narration`            Stream human-readable prose to stdout instead of
                               the dashboard.
C-15 `--replay-narration <path>`  Skip the sim; narrate an existing NDJSON log.
C-16 Defaults (per run.sh): 5000 years, tick-rate 50ms, frame-every 6 ticks,
     3 log lines, random seed, compact layout, color on.

================================================================================
3. LAYOUT & REGIONS
================================================================================
L-1  The screen shall divide into three regions: (a) top — planet card +
     rolling log; (b) middle — world map (left) and sidebar (right) separated
     by a vertical rule; (c) bottom — full-width log fallback when the planet
     card is hidden.
L-2  Map area defaults to ~40 columns; sidebar ~30 columns; total framed width
     ~74 columns.
L-3  When the planet card is shown, the log may ride alongside it; when hidden,
     the log occupies a dedicated full-width bottom section.
L-4  The TUI shall present tabbed views — World, Civilizations, Planet —
     selectable by Tab/number keys, sharing the same frame renderer used by
     the post-run report.

================================================================================
4. WORLD MAP
================================================================================
M-1  The map shall render one glyph per cell from a fixed terrain alphabet,
     selected by surface phase:
       Earthlike: ~ sea, ≈ deep, ░ coast, ▒ inland, · plain, △ hill, ▲ peak
       Lava (silicate hot): * magma crust, △ outcrop, ▲ peak, · plain
       Ice cap (frozen):    + ice sheet, plus the land glyphs
       Scorched (boiled):   flooded basins render as dry land (· / ▒), not sea
M-2  Surface phase shall derive from mean temperature vs the substrate's
     pressure-adjusted freeze/boil points (so a thin-atmosphere world that has
     boiled dry renders as baked land, matching the sim).
M-3  Land color shall represent producer life (vegetation), not elevation:
     a per-cell producer-biomass index drives a five-band biome ramp
     (dead -> barren -> sparse -> healthy -> lush), normalized so spatial
     structure of the biosphere is visible; a world with no producers reads
     barren rather than green.
M-4  The vegetation hue shall be keyed to the planet's chemistry: aqueous
     green, ammoniacal teal, hydrocarbon violet, silicate ember (barren bands
     darkening to basalt). Water, peaks, gas-giant cloud bands, and ice keep
     their fixed terrain colors.
M-5  Civ territory shall overlay terrain: each civ gets a stable color from a
     24-hue palette; the capital is an uppercase letter; contested cells render
     as `#`.
M-6  Default fill encodes per-cell population as a digit 1-9 (fraction of the
     cell's own carrying capacity). A density mode (toggle `d`) instead shades
     the terrain glyph by fill (dim/normal/bold).
M-7  Nomadic (pre-civ, no-flag) presence shall render in dim neutral gray —
     distinct from civ colors and the vegetation palette — showing the
     landscape it roams without claiming territory.
M-8  Gas-only / no-solid-surface worlds shall render as cloud bands (≡) and
     must not be tinted as vegetated land.

================================================================================
5. PLANET & SPECIES CARDS
================================================================================
P-1  The planet card shall show: archetype + habitability badge; atmosphere +
     mean temperature (in the configured unit) + magnetosphere; top atmospheric
     constituents; and day length / orbital period / axial tilt / moon count.
P-2  The species card shall show: cognition topology + tier; primary sense +
     primary manipulation mode; lifespan + sociality tier + communication tier
     + biochemistry; and habitat / preferred terrain.
P-3  Both cards derive from the once-per-run Planet and Species events and stay
     static for the run.

================================================================================
6. PER-CIV SIDEBAR
================================================================================
S-1  The sidebar shall list active civs (selectable, paginated) with, per civ:
     name (in civ color), capital letter + population swatch, tech tier + tool
     count, founding year, claimed-cell count, and a population trend arrow
     (rising / falling / steady).
S-2  It shall surface each civ's culture: dominant cosmology axis (5-axis,
     slow-drift) and dominant religion axis (3-axis, fast-divergent), shown
     only past a deadband so noise doesn't flicker.
S-3  It shall show cohesion (%), life expectancy (years), and active war status
     (`⚔ war: <rival>`), updated from the corresponding events.
S-4  A legend shall explain the current phase's glyph alphabet.

================================================================================
7. EVENT LOG
================================================================================
E-1  A bounded scrolling log (size = log-lines) shall surface significant
     beats, each prefixed with the sim-year, including: civ founding/collapse,
     catastrophes, contact, war declared / peace / alliances, conflict
     outcomes, tech unlocked, knowledge transmitted, relation confirmed /
     falsified / lapsed, template & tool discoveries, rival hypotheses and
     displacements, cosmology/religion drift, cohesion shifts, species drift,
     and notable figures born.
E-2  The log shall suppress per-tick chatter (ticks, snapshots, territory
     churn, recognition firings).
E-3  It shall deduplicate/coalesce floods: one line per (winner,loser) war
     defeat; first-only per relation/template confirmation/falsification/lapse;
     same-tick contacts merged (e.g. "A, B met C").
E-4  The log shall be independently scrollable (PgUp/PgDn, Home/End) without
     pausing the sim.

================================================================================
8. INTERACTION / CONTROLS
================================================================================
K-1  q / Esc / Ctrl-C / Ctrl-D : quit (clean shutdown of sim thread).
K-2  Space                     : pause / resume.
K-3  s (or .)                  : single-step one tick (then auto-pause).
K-4  Right / Left (+ / -)      : speed up / slow down along a fixed ladder
                                 (0.1x .. max).
K-5  Down / Up (j / k)         : select next / previous civ.
K-6  [ / ]                     : page the visible civ list.
K-7  Tab / Shift-Tab, 1/2/3    : switch view (World / Civilizations / Planet).
K-8  d                         : toggle density vs digit-fill map mode.
K-9  PgUp / PgDn, Home / End   : scroll the detail pane or event log.
K-10 Controls shall take effect live without restarting the run.

================================================================================
9. PERFORMANCE & THREADING
================================================================================
T-1  The sim shall run on a background thread; the UI shall run on the main
     thread and drain events over a bounded channel.
T-2  A shared pace controller shall mediate pause / step / speed / quit between
     threads.
T-3  Backpressure: when the channel is full the sim blocks rather than growing
     memory without bound.
T-4  On exit the UI shall signal quit, drain remaining events (so the sim's
     final RunEnd never deadlocks), then join the sim thread.
T-5  The UI shall refresh smoothly (~30 fps poll) regardless of sim speed.

================================================================================
10. NON-INTERACTIVE FALLBACK
================================================================================
F-1  When stdout is not a terminal (pipe / CI / file), the dashboard shall fall
     back to a plain frame dump: no alternate screen, no cursor hiding, no ANSI
     color — emitted every frame-cadence interval.
F-2  The alternate-screen TUI shall be used only on real terminals and shall
     restore the screen and cursor cleanly on exit.

================================================================================
11. STORYTELLER / NARRATOR
================================================================================
N-1  The narrator shall turn the event stream into human-readable prose, one
     line per significant event, prefixed with the sim-year, with no LLM and no
     network — the story is already in the data.
N-2  Streaming mode (`--narration`) shall emit prose live during the run while
     still writing the full NDJSON log.
N-3  Replay mode (`--replay-narration <path>`) shall regenerate identical prose
     from a recorded log without re-running the sim.
N-4  The narrator shall name entities consistently (planet, species, civs,
     figures, daughter species) by mirroring naming events, and resolve label
     tables (substrate ranges, planet-type / atmosphere / habitability /
     cognition / sociality / communication labels) from the run's metadata
     event, with sane defaults for older logs.
N-5  It shall narrate the meaningful arcs: world sampling; species derivation
     and developmental archetype; civ founding (incl. parentage), collapse,
     catastrophes; contact, war, peace, alliances, conflict outcomes; tech and
     tool unlocks; the science lifecycle (relations confirmed / measured /
     transmitted / diffused / falsified / refined / revalidated / lapsed /
     mythologized, rival hypotheses, displacements); culture drift; speciation,
     HGT, extinction; trade routes; and the archetype endpoint at the close.
N-6  It shall stay quiet on per-tick noise (ticks, snapshots, planet-map,
     per-cell vegetation, nomad churn, territory churn, recognition, metadata).
N-7  A standalone Python storyteller (`narrate.py <log.ndjson>`) shall produce a
     sectioned prose summary — THE WORLD, THE INHABITANTS, MAJOR ARCS (with
     causal linking: transmission->tech, catastrophe->collapse,
     collapse->refound), THE ENDING — from the same NDJSON and metadata.
N-8  Narration shall be deterministic and reproducible for a given log.

================================================================================
12. RELATIONSHIP TO THE POST-RUN REPORT
================================================================================
R-1  The post-run markdown report (`ages-report`) is separate from the live
     narrator: it is data-heavy (planet/species framing, per-civ chapters,
     transmissions, conflict campaigns, science-lifecycle counters, timeline
     keyframe maps, highlight reel), while the narrator is story-heavy (causal
     prose).
R-2  Both consume the same NDJSON; the report's spatial keyframes shall use the
     same frame renderer as the live map, so glyphs and phases agree.
R-3  The markdown report is monochrome; vegetation/civ coloring is a live-TUI
     concern only.
