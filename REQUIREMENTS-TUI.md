# Ages — TUI Dashboard & Storyteller Requirements

> **Historical note (web reframe).** The interactive *terminal* dashboard this document
> specifies has been replaced by a browser UI: a thin local web server (`ages serve`,
> `crates/server`) streams the same feed to a React app under `web/`. The interactive TUI
> and its keybindings no longer exist. What still holds — and what this document remains
> the contract for — is everything below the rendering layer: the NDJSON feed shape, the
> one-shared-projection / byte-identity guarantees, the narrator semantics, and the
> flag/run semantics (`--seed`/`--cells`/`--years`/`--realistic`). The browser dashboard
> is a faithful new front-end over that same projection, not a new projection.

Scope: the live terminal dashboard (`--cli viewport`, interactive TUI path)
and the prose storyteller (streaming narrator + replay, Rust `<narration.rs>`
and `narrate.py`). Both consume the same event feed the sim emits — a faithful,
possibly-text (NDJSON) projection of the core's canonical record — and neither
mutates it. Determinism is scoped to match the core: re-rendering a telling
(map, prose) from a stored record is deterministic by construction; reproducing
a run from its header (seed + run constants) is deterministic per build,
platform, and version. Same seed + same run constants, on the same build =>
same world, same history, same narration.
  BYTE-IDENTITY SCOPING (stated once, here, and relied on throughout). Three
distinct claims must not be conflated. (1) The NDJSON FEED is byte-identical
across viewers and across the live-vs-stored form of one run (D-1/D-3, Hook
H-2): it is the record in motion, independent of any display state. (2) RE-RENDER
of a telling — the prose/written-history, and the map at a FIXED canvas size —
is byte-identical for a given record on a given build/platform/version (N-3,
M-1a, S-4). (3) The LIVE frame is NOT byte-identical across differing view
states: it is a pure FUNCTION of mirrored event state + view state (terminal
size / color depth / units / selection / density toggle / mirrored-history depth
— the available keyframe window), so two viewers AT THE SAME view state see
identical frames, but a different canvas size or color tier legitimately yields
different bytes without that being non-determinism (D-3). The mirrored-history
depth is part of view state because some derived values — notably the trend
arrow (S-1, N-11(g)) — read over a window of the last W keyframes of mirrored
HISTORY, so a late-attached viewer's trend arrows read "steady" until W keyframes
have streamed, then converge to the canonical value. This convergence is a
property of the LIVE frame across view states only; it NEVER affects the
re-render / byte-identity claim over a stored record (claim 2), where the full
history is present.
Wherever this doc says "byte-identical" or "byte-stable", it means (1) or (2) at
a fixed canvas size — never the live frame across view states.

================================================================================
1. GENERAL / NON-FUNCTIONAL
================================================================================
G-1  The TUI shall render entirely from the sim's event feed — it owns no
     simulation logic and derives every panel from mirrored event state.
G-2  No network, no language model, no external services. All prose is
     templated from event data.
G-3  The dashboard's default MAP DISPLAY canvas is a 36x22 character grid — the
     projection target onto which the sim's equal-area cells are rasterized
     (see M-1) — occupying the middle map region only, NOT the whole frame. The
     full default frame is ~74 columns x 40 rows (see the row budget L-7), legible
     on a portrait phone terminal in compact mode. The display grid is a render
     canvas, NOT the sim's cell count and NOT a 1:1 lat-long rectangle. The
     dependency runs STRICTLY ONE WAY — planet → map: the simulated planet's
     physical size and its grid resolution (cell count, C-1a) are engineered by
     the seed and run constants with NO reference whatsoever to the display canvas
     or its dimensions, and the map is a pure downsampling projection of whatever
     the planet is. The canvas size never feeds back into the cell count, the
     tessellation, area-per-cell, or any world quantity; changing the canvas only
     re-bins how many cells share a glyph (M-1). The 36x22 canvas is the DEFAULT
     FLOOR, not a fixed size: on a terminal larger than the design frame the canvas
     GROWS to fill the available middle-map region in BOTH axes (a finer
     downsampling — L-9), and --grid-width / --grid-height set its MINIMUM
     (preferred) dimensions, not a hard cap. This changes nothing about the one-way
     planet → map dependency: a larger canvas only re-bins more finely; it never
     alters the cell count, tessellation, or any world quantity (G-7).
G-4  Rendering shall be flicker-free: each frame is composed off-screen and
     painted with absolute cursor positioning, never by scrolling the screen.
G-5  Output must be UTF-8 safe on slow/mobile SSH terminals (multi-byte
     glyphs never split across writes).
G-5a Every glyph in a fixed-cell region (the map alphabet of M-1/M-4/M-8 and the
     per-cell fill of M-6) shall be a single terminal column (display-width 1):
     the alphabets are vetted to width-1 code points, emoji-presentation and
     variation selectors are forbidden in those regions, and any width-2 or
     combining glyph is disallowed there with a width-1 ASCII fallback defined,
     so the map grid can never misalign. Width-2 symbols (e.g. the `⚔` war mark,
     S-3) are permitted only in free-flowing text regions (sidebar/log), never in
     the fixed cell grid, and the compositor accounts for their column width when
     placing following text. In a fixed-width side panel (~30 cols), a line bearing
     a width-2 glyph is HARD-TRUNCATED at the column boundary counting actual
     terminal width (a trailing … marks truncation), so no line may overflow into
     the map column even when a width-2 glyph straddles the last cell.
G-6  The sim must never be blocked or corrupted by the UI; if the UI falls
     behind, the sim applies backpressure rather than buffering unbounded.
G-7  Only the seed and the versioned run constants (carried in the record
     header, see C-15) determine the run. NO display/viewport argument —
     tick-rate-ms, frame-every-ticks, color mode, temperature unit, projection
     size (--grid-width/--grid-height), compact layout, log-lines, density
     toggle, selected view — may alter the run-determining state or the world.
     Display flags change only what is shown, never what is simulated. The
     planet → map arrow of G-3 is the normative statement of this for geography
     specifically: no world quantity (cell count, tessellation, area-per-cell,
     planet radius) is ever a function of the display canvas; the canvas is always
     and only a consumer of the engineered planet.

================================================================================
2. INVOCATION & CONFIGURATION (CLI)
================================================================================
C-1  `--seed <u64>`            Required. Run-determining. Selects planet,
                               geography, species.
C-1a `--cells <u64>`           Run-determining. Sets the sim's equal-area cell
                               count / grid resolution (the tessellation M-1
                               projects from), NOT the display canvas (C-12).
                               Carried in the record header as a versioned run
                               constant (D-2). Changing it changes the world;
                               default is the versioned run-constant default.
                               Distinct from the display-only --grid-width/
                               --grid-height projection target.
C-2  `--years <u64>`           Run-length TARGET in planet-years (sim-time),
                               honored by the core's scheduler; not a fixed
                               wall cadence. Sim-time advances by the core's
                               multi-rate epoch stepping, not a fixed 1-tick =
                               1-month rate (see C-17).
C-3  `--ticks <u64>`           Alternative run-length target expressed in the
                               core's master-clock steps; a step is a variable
                               span of sim-time, not a fixed month.
C-4  `--cli <mode>`            One of: quiet | all | highlights | viewport |
                               viewport-density. `viewport` launches the TUI
                               when stdout is a terminal.
C-5  `--out <path>`            Event-feed destination (NDJSON projection of the
                               canonical record, see C-15), always written at
                               full speed, independent of display pacing.
C-6  `--tick-rate-ms <u64>`    Display-only. Wall-clock pace of the sim thread
                               (live-adjustable). Does not change the world
                               (G-7). See the timing model (T-6).
C-7  `--frame-every-ticks <n>` Display-only data-freshness throttle: how often
                               drained sim state is snapshotted into the render
                               model (must be > 0). Does not gate the paint loop
                               (T-6).
C-8  `--viewport-log-lines <n>`Rows reserved for the scrolling log (0 disables).
C-9  `--no-color`              Disable color shading; fall back to mono. The TUI
                               also auto-detects terminal color depth (truecolor
                               / 256 / 16 / mono) and degrades gracefully; on a
                               <256-color terminal it falls back to the nearest
                               supported ramp, and below 16 colors to mono (E-5).
C-10 `--no-planet-card`        Hide the planet card to save vertical space.
C-11 `--no-viewport-compact`   Opt out of 1-char/cell compact layout.
C-12 `--grid-width / --grid-height`  Display-only. Set the DISPLAY projection
                               target — the character canvas onto which cells
                               are rasterized (default 36 x 22). MUST NOT change
                               the sim's cell count or the world (G-7). The
                               simulated cell count is a run-determining constant
                               read from the record header, set by --cells (C-1a),
                               never by this viewport flag.
C-13 `--temperature-unit <f|c|k>`    Planet-card temperature unit (default F).
                               Display-only.
C-14 `--narration`            Stream human-readable prose to stdout instead of
                               the dashboard.
C-15 `--replay-narration <path>`  Skip the sim; re-render prose from a stored
                               record / NDJSON event feed without re-running.
                               Reads the leading header (C-15 in §11) for seed,
                               run constants, version/build/platform fingerprint,
                               and the keyframe index.
C-16 Defaults (per run.sh): 5000 years (run-length target), tick-rate 50ms,
     frame-every 6 ticks, 3 log lines, random seed, compact layout, color on.
C-17 `--years`/`--ticks` (C-2/C-3) bound run length in the core's own sim-time
     terms; the TUI never converts ticks to a fixed month count. The displayed
     clock reads sim-time from the event feed's timestamps and shows the current
     epoch class (sterile-quiescent / biospheric / civilizational /
     catastrophe-active), read from the feed's COMMITTED EPOCH CLASS — the render-
     only aggregate the core exposes and carries in each keyframe (G-1), NOT a
     renderer classification and NOT the scheduler state the keyframe excludes. On
     a replay seek (K-12) the class reads "as of keyframe k" from that keyframe's
     committed epoch class. During fast-forwarded sterile deep time the clock may
     leap by large spans per frame; during fine active epochs it advances slowly.

================================================================================
3. LAYOUT & REGIONS
================================================================================
L-1  The screen shall divide into three regions: (a) top — planet card +
     rolling log; (b) middle — world map (left) and sidebar (right) separated
     by a vertical rule; (c) bottom — full-width log fallback when the planet
     card is hidden.
L-2  Map area defaults to ~40 columns (a 36-col canvas plus frame padding) and
     ~22 rows; sidebar ~30 columns; total framed width ~74 columns and total
     framed height ~40 rows (see the row budget L-7). These are nominal at the
     design size; the layout recomposes against the live terminal size (L-5).
L-3  When the planet card is shown, the log may ride alongside it; when hidden,
     the log occupies a dedicated full-width bottom section.
L-4  The TUI shall present tabbed views, selectable by number keys (K-7) and shown
     in a tab bar that highlights the active tab. The tab set is:
       1 World          map-centric (§4)
       2 Civilizations  per-civ sidebar + detail (§6)
       3 Planet         planet + species cards (§5)
       4 Science        knowledge-state summary (V-2)
       5 Technology     capability / tool summary (V-3)
       6 Culture        belief / culture + diplomacy matrix (V-4)
       7 Life           lineages / ecology / figures summary (V-5)
     Number keys 1-9 jump DIRECTLY to a tab (1-7 occupied; 8-9 reserved for future
     tabs; an unbound digit is a no-op). Tabs 4-7 are LIVE SUMMARY views (§15, V-1):
     scannable summaries + trends, NOT the post-run report's deep tables, which stay
     in R-1. Tab / Shift-Tab cycle to the next / previous tab (K-9a); pane focus is a
     separate TWO-LEVEL model (Enter / Esc / arrows, K-9b), never tied to tab keys.
     All tabs share the same
     frame renderer used by the post-run report (R-1/R-2).
L-5  The TUI shall query terminal size at startup and on every resize (SIGWINCH
     / crossterm resize event, or a per-frame size re-query) and recompose the
     framed layout against the live dimensions, re-rasterizing the map onto the
     resized display canvas. Rapid drag-resize shall be debounced so the
     compositor does not thrash.
L-6  When the terminal is SMALLER than the framed layout, the TUI shall: drop to
     compact/portrait mode below a width threshold where possible — concretely,
     compact engages below 60 columns (a 36-col map canvas plus minimal sidebar
     framing), and below 36 columns the TUI clips to the canvas and shows banner
     only; otherwise
     clip/letterbox the frame and show a "terminal too small (need ≥74x40)"
     banner rather than wrapping or painting outside the viewport. The 74x40
     threshold is the full-frame minimum at default settings; with vertical-space
     knobs applied (--no-planet-card C-10, fewer --viewport-log-lines C-8, or a
     shorter --grid-height C-12) the minimum height drops accordingly per the row
     budget (L-7). Behavior is defined for every size, so the fixed design is
     never a corruption source.

L-7  ROW BUDGET. At the default frame the 40 total rows are allocated top-to-
     bottom and MUST sum exactly to 40:
       1   top border
       1   tab bar (L-4) + clock (C-17)
       6   planet-card region (P-1, multi-line card incl. its 1-row lower divider)
       22  middle band = map canvas (G-3) = sidebar height (L-2)
       1   divider below the middle band
       4   scrolling log: C-8/C-16 default 3 lines + its 1-row header/border
       3   legend (S-4)
       1   status / key-hint line
       1   bottom border
       --
       40  total
     These add up at the default size and are the authoritative tally; G-3 (map
     canvas 22 rows), L-2 (framed height 40), L-6 (need ≥74x40), and C-8/C-16
     (3 log lines) are mutually consistent with it. The planet-card region's 6
     rows INCLUDE its own 1-row lower divider, so --no-planet-card (C-10) frees
     EXACTLY 6 rows (40→34), no off-by-one; the "divider below the middle band"
     is a DISTINCT structural row, not subsumed by the planet card's divider and
     not freed when the card is hidden. When height is tight the regions degrade in a fixed order, most-
     droppable first: (1) the legend (S-4) collapses 3→1 row (a single-line key)
     at the first threshold, then drops to 0 at the next — so the minimum frame
     height is 38 (legend at 1 row) then 37 (legend dropped) before any other
     region shrinks; (2) the scrolling log shrinks toward 0 lines (the C-8 /
     --viewport-log-lines floor) and, with --no-planet-card (C-10), the log moves
     to the full-width bottom slot it frees (L-3); (3) the planet card is hidden
     (C-10), freeing its 6 rows; the map canvas and sidebar (the middle band) are
     the last to shrink and never drop below a one-line content height. The minimum
     frame height after a given set of knobs is the sum of the regions still
     present; L-6's banner threshold tracks that reduced minimum.

L-8  COLUMN BUDGET. Mirroring the row budget (L-7), at the default frame the ~74
     total columns of the MIDDLE BAND are allocated left-to-right and MUST sum to
     the framed width, each field carrying a MINIMUM width below which it
     abbreviates or drops:
       1    left border
       38   map region = 36-col map canvas (G-3) + 2 cols frame padding (min 36+0)
       1    vertical rule between map and sidebar (L-1)
       30   sidebar (S-1..S-4): per-civ name (min 8, then ellipsized) + non-color
            identifier (1) + capital/swatch (2) + tech-tier label (min 4) + counts
            (min 6) + trend arrow (1); fields are HARD-TRUNCATED at the panel edge
            per G-5a, never wrapped into the map column
       1    right border
       --
       ~74  total
     These are mutually consistent with L-2 (map ~40 incl. padding, sidebar ~30,
     total ~74) and G-3. COMPACT MODE (<60 columns, the L-6 threshold): the SIDEBAR
     is the first to give. It first ABBREVIATES (drop the tech-tier label and
     counts to icons, keep name + identifier + trend), then DROPS entirely below
     the 60-col threshold; when the sidebar is dropped, CIV INFO moves to the
     SCROLLING LOG and the selected-civ detail is reachable only via the
     Civilizations tab (K-7), so no civ information is silently lost. The map
     canvas and its 36 columns are the LAST to shrink (mirroring L-7's row order),
     and below 36 columns the TUI clips to the canvas and shows the banner only
     (L-6). The minimum framed width after compaction is the sum of the regions
     still present; L-6's banner threshold tracks that reduced minimum just as it
     does for height.
L-9  WIDE-TERMINAL LAYOUT (responsive, beyond the default frame; see D-135). The
     row/column budgets (L-7/L-8) describe the DEFAULT ~74x40 frame; on a LARGER
     terminal the layout fills the extra space rather than leaving blank margins:
       (a) THREE-COLUMN middle band. When the terminal is wide enough, the middle
           band becomes sidebar (LEFT) | map (CENTER) | NARRATION PANEL (RIGHT, the
           §11/N-13 live chronicle) — i.e. the civ sidebar moves to the left and a
           full-height narration column joins on the right, alongside the map. The
           narration column is the MOST-DROPPABLE middle-band column: below the
           three-column width budget it drops FIRST and the band falls back to the
           two-column map|sidebar layout (L-1/L-8), so the default/narrow frame is
           exactly as L-1..L-8 describe.
       (b) FILL HEIGHT. When the terminal is taller than the row budget (L-7), the
           middle band absorbs the surplus rows, so the map, sidebar, and narration
           grow to fill the screen height instead of leaving a blank band below the
           status row.
       (c) RESPONSIVE MAP. In the three-column layout the map takes the BULK of the
           horizontal slack and re-bins to fill it (G-3); the narration column takes
           a bounded share up to a comfortable reading width; the sidebar keeps its
           nominal width. --grid-width / --grid-height become the map's MINIMUM
           (preferred) canvas size, not a hard cap.
     All of L-9 is display-only (G-7): the responsive sizing re-bins the projection
     (M-1), never the world, and a re-render at a FIXED canvas size stays byte-stable
     (D-3).

================================================================================
4. WORLD MAP
================================================================================
M-1  The map is a fixed, deterministic PROJECTION of the sim's equal-area cell
     tessellation onto the display character grid (G-3), keyed on each cell's
     stable cell index. The projection is a pure deterministic function of the
     sim cell set and the current display-canvas size: for a given canvas size it
     is computed once and stays stable; on resize (L-5) it is recomputed for the
     new canvas size by the same deterministic mapping (same cells, same rule,
     new target), so a resize never changes which cell a glyph represents for a
     given size and never perturbs the run. Where multiple sim cells fall on one glyph cell, a representative
     cell is chosen deterministically (lowest stable cell index among those
     mapped, with population/territory as a documented tiebreak when overlay
     content must dominate). The map never assumes one sim cell per glyph.
M-1a PROJECTION RULE (fully specified, identical for the live map, the report
     keyframes R-2, and re-render). The SOURCE coordinate of each sim cell is its
     centroid latitude/longitude as carried by the cell-grid module (the equal-area
     tessellation's per-cell centroid, read from the feed's per-cell map fields, not
     recomputed by the renderer — G-1). The TARGET projection is the equirectangular
     (plate carrée) mapping: column = longitude linearly across canvas width,
     row = latitude linearly across canvas height. Equirectangular is chosen for
     a stable, cheap, debuggable cell→glyph map; its area distortion toward the
     poles is ACCEPTED (on-screen equal-area fidelity is NOT a goal — the sim's
     cells are already equal-area, and the glyph grid is a coarse index display,
     not a measurement surface). A cell centroid at (lat, long) maps to
     col = round_half_even((long + 180)/360 · (W−1)) and
     row = round_half_even((90 − lat)/180 · (H−1)), W/H the canvas size (G-3),
     using ROUND-HALF-TO-EVEN (N-11) so the integer (row,col) is byte-stable. A
     glyph cell onto which NO sim cell maps takes the empty-glyph fill — a single
     space (the canvas background), distinct from the all-unknown placeholder fill
     of an empty record (D-4(e)). This ONE rule is shared by the live map and the
     post-run report (R-2); there is no second projection.
     Each glyph is drawn from a fixed terrain alphabet selected by surface phase:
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
     barren rather than green. The banding is part of the number contract
     (N-11(g)) so the two narrators agree on every cell's band.
M-4  The vegetation hue shall be keyed to the planet's chemistry: aqueous
     green, ammoniacal teal, hydrocarbon violet, silicate ember (barren bands
     darkening to basalt). Water, peaks, gas-giant cloud bands, and ice keep
     their fixed terrain colors.
M-5  Civ territory shall overlay terrain: each civ gets a stable color from a
     24-hue palette; the capital is an uppercase letter; contested cells render
     as `#`. Past 24 concurrent civs, hue = civ-index mod 24, with the
     constraint that two same-hue civs are never simultaneously adjacent on the
     map (resolve by a brightness/secondary attribute) and the color-keyed
     sidebar name (S-1) always carries a non-color identifier (capital letter /
     index) so a reused hue is never the only discriminator. Past 26 capitals,
     letters reuse with the civ color as disambiguator (or double letters where
     a cell budget allows); the capital glyph is never the sole identifier.
M-5a Civ territory shall carry a NON-COLOR claimed-cell discriminator that
     survives mono and digit-fill mode (M-6), so E-5's claim holds where civ
     color is unavailable. The renderer draws a per-civ territory BOUNDARY along
     edges where a claimed cell borders a differently-owned, nomad, or unclaimed
     cell (single-width box-rule/hatch glyphs vetted to width-1 per G-5a), and the
     capital uppercase letter (M-5) anchors the interior. The boundary glyphs are a
     FIXED width-1 micro-alphabet — the ONLY permitted boundary glyphs — `│`
     (U+2502), `─` (U+2500), `┼` (U+253C), `╌` (U+254C); no impl may substitute
     other box-rule/hatch code points, so boundary rendering is width-safe and
     identical across impls. A claimed interior cell
     is therefore distinguishable from nomad (M-7) and unclaimed cells by the
     enclosing boundary even with all color stripped. Where the boundary cannot be
     drawn (cell-budget or adjacency), the mono fallback is a per-civ low-glyph
     territory overlay; the digit-in-civ-color is never the SOLE claimed-cell
     discriminator. In full color the boundary may be suppressed (color already
     distinguishes territory) and is shown in mono / <16-color tiers (C-9).
M-6  Default fill encodes per-cell population as a digit 1-9 (fraction of the
     cell's own carrying capacity), bucketed per the number contract (N-11(g)).
     A density mode (toggle `d`) instead shades
     the terrain glyph by fill (dim/normal/bold). Composition precedence with
     overlays: in digit-fill mode a claimed cell shows the population digit in
     the civ color, the capital letter at the capital cell, `#` at contested
     cells; in density mode the terrain glyph is shaded by fill and tinted by
     the civ color, capital letter and `#` as above. Nomad cells (M-7) use the
     neutral gray in both modes, with digit/dim conveying their population. Every
     combination resolves to a single width-1 glyph.
M-7  Nomadic (pre-civ, no-flag) presence shall render in dim neutral gray —
     distinct from civ colors and the vegetation palette — showing the
     landscape it roams without claiming territory.
M-8  Gas-only / no-solid-surface worlds shall render as cloud bands (≡) and
     must not be tinted as vegetated land.
M-9  When no civ exists yet (early in every run) the map shows terrain + biome
     + any nomad gray only. When the world is sterile or dead (the majority
     outcome) the map shows terrain/biome with no life overlay and reads as a
     lifeless world, never blank or broken.

================================================================================
5. PLANET & SPECIES CARDS
================================================================================
P-1  The planet card shall show: archetype + habitability badge; atmosphere +
     mean temperature (in the configured unit) + magnetosphere; top atmospheric
     constituents; and day length / orbital period / axial tilt / moon count and
     characteristics. The moon count (and any moon characteristics shown) are read
     from the core's once-per-run WORLD / PLANET description in the feed — the core
     promotes moons into that description — and are NOT assumed or invented by the
     renderer (G-1). The day length / orbital period / axial tilt, the magnetosphere
     / dynamo state, and the top atmospheric constituents share that same source:
     ALL planet-card scalars are read from the once-per-run world / planet
     description the feed enumerates (the core carries rotation / day length, orbital
     period, obliquity / axial tilt, magnetosphere / dynamo state, and top
     atmospheric constituents there), never computed or invented renderer-side (G-1),
     and stay static for the run (P-3). When the world description carries no
     moons, the card reads "moons: none" rather than omitting the field.
P-2  The species card shall show: cognition topology + tier; primary sense +
     primary manipulation mode; lifespan + sociality tier + communication tier
     + biochemistry; and habitat / preferred terrain.
P-3  Both cards derive from the once-per-run Planet and Species events and stay
     static for the run. Human-facing categories shown on the cards ("tier"
     labels, habitability badge) are renderer-side templated views
     over the aggregate state and after-the-fact naming the core emits — not
     assumed to arrive as discrete typed kernel facts (see N-9). The
     development-"character"/archetype label shown on the cards is the core-emitted
     field printed VERBATIM (N-9a), not a renderer classification.
P-4  When the world is sterile/dead and no species arose, the species card shall
     show a "no inhabitants arose" line over the planet/biosphere state rather
     than a blank or placeholder card.

================================================================================
6. PER-CIV SIDEBAR
================================================================================
S-1  The sidebar shall list active civs (selectable, paginated) with, per civ:
     name (in civ color, plus a non-color identifier per M-5), capital letter +
     population swatch, tech-tier label + tool count, founding year, claimed-cell
     count, and a population trend arrow (rising / falling / steady) computed by
     the deadband-and-window rule of the number contract (N-11(g)). Because that
     arrow reads over a window of the last W keyframes of mirrored history, it is
     part of the live frame's view state (scoping note, claim 3): a late-attached
     viewer reads "steady" until W keyframes have streamed, then converges to the
     canonical arrow — without affecting the byte-identity re-render of a stored
     record. These are
     rendered as summaries of GROUP-LEVEL AGGREGATES (the core carries civ /
     culture / knowledge as group aggregates and trait-frequencies, and "tech
     tier" is a renderer-side label over that aggregate, not a kernel enumeral —
     see N-9).
S-2  It shall surface each civ's culture as renderer-side derived labels: a
     dominant cosmology axis (slow-drift) and a dominant religion axis
     (fast-divergent), shown only past a deadband so noise doesn't flicker. The
     axis labels and any axis-count split are renderer templating choices over
     the core's worldview/belief aggregates, not kernel-fixed axis records.
S-3  It shall show cohesion (%), life expectancy (years), active war status
     (`⚔ war: <rival>`), and the selected civ's STANDING-RELATION bands toward
     other civs — ALLIANCE / RIVALRY / TRADE-PARTNER / NEUTRAL (per E-1a) —
     listing notable non-neutral pairs (allies, rivals, trade partners) with the
     rival name, updated from the corresponding events. These bands are renderer-
     side names over the core's mirrored standing-relations stance value (E-1a),
     NOT typed kernel relation facts; the active-war marker is the live war beat,
     while the ally/rival/trade-partner labels are the leaky-accumulator stance
     read after-the-fact.
S-4  A legend shall explain the current phase's glyph alphabet, recomputed from
     the current surface phase each frame so it tracks phase changes mid-run. It
     shall include the active overlay keys (civ colors / contested `#`, nomad
     gray, and the digit-fill-vs-density indicator reflecting the K-8 toggle),
     and where the displayed map mixes phases it shall show all glyphs currently
     on screen. In mono / <16-color tiers, the legend shall also key the M-5a
     territory-BOUNDARY glyphs (`│ ─ ┼ ╌`) as the claimed-cell discriminator,
     since color is unavailable to distinguish territory there. Legend entry
     ORDERING is FIXED — a canonical glyph order (terrain alphabet in the M-1/M-4
     declaration order for the phase, then overlay keys in a fixed declared order:
     civ / contested `#` / nomad gray / boundary glyphs / fill-mode indicator),
     NOT the order glyphs were discovered or first appeared on screen — so the
     legend is stable frame-to-frame and identical across impls. "All glyphs
     currently on screen" is scoped to the CANVAS SIZE the same way the map is
     (M-1, D-3): the set of legend entries is a pure function of mirrored event
     state + canvas size, so the legend block is byte-stable only at a FIXED canvas
     size (just like the map), and a resize that changes which cells/glyphs land on
     the canvas may change the legend set without that being non-determinism.
S-5  When no civ exists yet, the sidebar shall show a "No civilizations yet"
     placeholder; civ-select (K-5) and pagination (K-6) are no-ops; selection
     and page math are defined for 0 and 1 civ (no off-by-one, no division by
     zero in page count).
S-6  When the SELECTED civ (K-5) dies/collapses, the selection transition is
     defined for both live and replay: (a) the detail pane shows a one-beat
     read-only "‹civ› collapsed in ‹year›" memorial (founding/collapse years,
     final population, collapse SEVERITY, and the DOMINANT PRESSURE(S) — the
     top-ranked named pressure(s) from the collapse beat's deterministically-ordered
     ranked pressure vector, NOT a singular "cause," since the core writes no single
     sufficient cause) — never a live detail pane for a civ no longer in
     the active set, and the trend arrow (S-1) and war status (S-3) read from the
     final committed state, not as live values; (b) on the next selection move, or
     after a bounded memorial interval — the memorial is shown until the next
     selection move (K-5/K-6) or at most N frames at the UI poll rate (T-5),
     whichever comes first, N a render constant (default 90 ≈ 3s at 30fps) —
     selection RE-CLAMPS to the same ordinal
     position in the new active list (the civ that shifted into that slot), or to
     None if the list is now empty (then the S-5 "No civilizations yet" / no-op
     path applies); (c) the page index (K-6) is re-clamped so it never points past
     the shrunk list, and the active-pane scroll offset (K-9) is re-clamped to the
     new pane's range. In replay the same transition fires at the tick the collapse
     beat is read, deterministically from the feed.

================================================================================
7. EVENT LOG
================================================================================
E-1  A bounded scrolling log (size = log-lines) shall surface significant
     beats, each prefixed with the sim-year, including: civ founding/collapse,
     catastrophes, contact, war declared / peace, conflict outcomes, STANDING-
     RELATION stance changes (E-1a), tech unlocked, knowledge transmitted,
     relation confirmed / falsified / lapsed, template & tool discoveries, rival
     hypotheses and displacements, cosmology/religion drift, cohesion shifts,
     species drift, and notable figures promoted. The figures stream respects the
     core's BOUNDED notable-figures cast — only the limited promoted cast are
     surfaced as individuals (see N-5/N-9), not a free stream of every birth.
E-1a STANDING-RELATION BANDS. The core emits per-civ-pair STANDING RELATIONS — an
     AGGREGATE leaky-accumulator diplomatic-stance value built from repeated
     trade-or-war encounter outcomes — plus timestamped stance-CHANGE beats. The
     TUI does NOT treat ALLIANCE / RIVALRY / TRADE-PARTNER / NEUTRAL or "TRADE
     ROUTE" as standalone typed kernel facts; it derives them as RENDERER-SIDE
     named BANDS over that mirrored stance value (after-the-fact naming, the same
     idiom as tech-tier in N-9), satisfying G-1. The log surfaces a stance-change
     beat ("‹A› and ‹B›: now ALLIED" / "… now RIVALS" / "… TRADE PARTNERS" / "…
     back to NEUTRAL") only when a stance-change beat crosses a band boundary, so
     leaky-accumulator noise inside a band does not flicker the log (deadband, cf.
     S-2). A "TRADE ROUTE" line is the renderer's name for a pair sitting in the
     trade-partner band, not a separately reified spatial object; the band names
     and their thresholds are renderer templating choices over the stance value,
     not kernel-fixed relation records.
E-2  The log shall suppress per-tick chatter (ticks, snapshots, territory
     churn, recognition firings).
E-3  It shall deduplicate/coalesce floods: one line per (winner,loser) war
     defeat; first-only per relation/template confirmation/falsification/lapse;
     same-tick contacts merged (e.g. "A, B met C").
E-4  The log shall be independently scrollable as the ACTIVE pane — PgUp/PgDn,
     Home/End page it whenever it is highlighted-or-engaged, Up/Down scroll it
     line-by-line only when ENGAGED (K-9/K-9b) — without pausing the sim.
E-5  Map glyphs and civ identity shall remain distinguishable by SHAPE, not
     color alone. Capitals and the contested `#` carry per-civ identity without
     color, and interior claimed cells carry CLAIMED-vs-unclaimed status without
     color via the mono territory affordance (M-5a): in mono, claimed interior
     cells are bracketed by a territory boundary/hatch that nomad (M-7) and
     unclaimed populated cells never draw, so a claimed `5`, a nomad `5`, and a
     plain populated `5` are no longer the same glyph. Thus mono mode (C-9) is an
     acceptable fallback that loses biome/civ HUE and full per-civ attribution of
     interior cells (those read as "this civ's territory" via the boundary and the
     capital anchor, not as an individually color-keyed civ) but never loses
     terrain, claimed/nomad/unclaimed STATUS, or capital/contested identity. Below
     256 colors the TUI degrades the shading ramps to the nearest supported set
     rather than rendering an unreadable 256-color path.
E-6  WORLD-TAB NARRATION PANEL (log reclaim; see D-135). When the live narration
     panel (N-13) is present — the World tab on a terminal wide enough for the
     three-column layout (L-9) — the bottom event log is DROPPED on that tab and its
     rows are reclaimed by the height-filling middle band, because the panel already
     carries the same significant beats through the SAME selection (E-1) and
     dedup/coalesce (E-3). Every OTHER tab, and the World tab on a terminal too
     narrow for the panel, keeps the scrolling log unchanged. The terminal /
     robustness notices (H-4 run-aborted / run-ended, D-4 corrupt-line / empty
     record) surface in whichever of the two — log or narration panel — is shown.

================================================================================
8. INTERACTION / CONTROLS
================================================================================
K-1  q / Ctrl-C / Ctrl-D       : quit (clean shutdown of sim thread, T-4).
                                 Focus-independent global key (active in every
                                 focus, like Left/Right speed — see K-11). Esc is
                                 NOT a quit key — it is the cancel / disengage key
                                 (K-9b), so a stray Esc never exits the run.
K-2  Space                     : pause / resume. Focus-independent global key
                                 (active in every focus, like Left/Right — K-11).
K-3  s (or .)                  : single-step one tick (then auto-pause). A
                                 single step forces an immediate frame re-render
                                 regardless of --frame-every-ticks, so the visible
                                 change is always shown. Focus-independent global
                                 key (active in every focus, like Left/Right — K-11).
K-4  Left / Right (+ / -)      : speed up / slow down along a fixed ladder
                                 (0.1x .. max). Left/Right always drive speed,
                                 in every view.
K-5  Down / Up (j / k)         : when the civ-list is the ACTIVE pane and ENGAGED
                                 (K-9b), select next / previous civ — the detail pane
                                 updates live as the selection moves; j / k are a
                                 direct shortcut for the same. At the NAV level these
                                 keys instead move the pane HIGHLIGHT (K-9b), so the
                                 action is fixed per focus state (K-11).
K-6  [ / ]                     : page the visible civ list — active only when the
                                 civ-list is the ACTIVE pane (K-11), matching the
                                 K-5 gating; no-op elsewhere.
K-6a f                         : set the highlighted/selected subject as FOCAL —
                                 focal civ when the Civilizations list is the active
                                 pane, focal lineage when the Life list is active
                                 (V-5); no-op where there is no focal concept and at
                                 the NAV level. Not a global key (K-11).
K-7  1 .. 9                     : switch view DIRECTLY by number — 1 World,
                                 2 Civilizations, 3 Planet, 4 Science, 5 Technology,
                                 6 Culture, 7 Life (L-4); 8-9 reserved, an unbound
                                 digit is a no-op. Direct number access and
                                 Tab / Shift-Tab (K-9a) are the two ways to change
                                 TAB; neither ever moves pane focus (that is K-9b).
K-8  d                         : toggle density vs digit-fill map mode.
                                 Focus-independent global key (active in every
                                 focus, like Space and s/. — see K-11).
K-9  PgUp / PgDn, Home / End   : page-scroll the ACTIVE pane — the engaged pane, or
                                 if none is engaged the highlighted pane (paging has
                                 no NAV-level meaning, so it is unambiguous in either
                                 state, K-9b). The active pane may be a detail pane,
                                 the event log, or a data tab's list / matrix / detail
                                 (V-1). A scrollable pane shows a visible
                                 SCROLL-POSITION INDICATOR (a right-edge scrollbar
                                 track + thumb, or a "row r/N" marker in the pane
                                 header) so long lists and the diplomacy matrix (V-4)
                                 are navigable; the indicator is view-state (D-3),
                                 never part of the feed.
K-9a Tab / Shift-Tab           : cycle to the NEXT / PREVIOUS tab (L-4), wrapping.
                                 Always a TAB switch — in every focus and engagement
                                 state, never pane focus. A more fluid equivalent of
                                 the number keys (K-7); switching tabs carries each
                                 tab's own NAV/ENGAGED + highlight state (D-3, K-9b).
                                 Tab never drives speed (K-4) or selection (K-5).
K-9b PANE FOCUS — TWO-LEVEL (Enter / Esc / Up / Down). Within a tab, input is
     either at the NAVIGATION level or ENGAGED in one pane:
       NAV level : Up / Down move the pane HIGHLIGHT among the tab's focusable panes
                   in a fixed cyclic order (not spatial); Enter ENGAGES the
                   highlighted pane.
       ENGAGED   : Up / Down (and j / k) act INSIDE the active pane — move the
                   SELECTION in a list pane (detail pane updating live, K-5) or
                   scroll LINES in a text / detail pane. In an ENGAGED MATRIX pane
                   (the V-4 diplomacy grid) Up / Down move the ROW and h / l (the
                   horizontal complement to j / k) move the COLUMN; Left / Right stay
                   global speed (K-4) and never move the matrix cursor. Esc
                   DISENGAGES back to the NAV level.
     (PgUp/PgDn/Home/End page the ACTIVE pane in BOTH levels per K-9, independent of
     engagement — paging has no NAV-level meaning, so it is unambiguous either way.)
     A SINGLE-PANE tab (Planet, or a data tab narrowed to one pane, V-6) is
     PERMANENTLY ENGAGED: there is nothing to pick, so Up/Down scroll it immediately
     and Esc is a no-op there. Engagement applies only when a tab has >= 2 focusable
     panes; a tab with ZERO focusable panes (placeholder state, V-6a/S-5) treats
     Up/Down/Enter/Esc as no-ops. ENTER EDGE CASES: Enter on a non-engageable
     highlighted pane (e.g. a static context strip) is a no-op; Enter while already
     ENGAGED is a no-op (selection is live, K-5 — there is no separate row-commit)
     unless a tab documents a drill-in. The default on first entering a multi-pane
     tab is NAV level with the PRIMARY pane highlighted; the NAV highlight cycles
     panes in a FIXED canonical order per tab (primary first, the S-4 fixed-ordering
     discipline): World log -> map -> sidebar; Civilizations list -> detail; Culture
     culture -> diplomacy-matrix; Science / Technology / Life data tabs list ->
     detail. Tab/number switching (K-7/K-9a) and the global keys (K-11) work in BOTH
     levels and PRESERVE each tab's NAV/ENGAGED + highlight + selection state (D-3).
     Esc PRECEDENCE: an open overlay (help / confirm) closes first; else Esc
     disengages an engaged pane; else (NAV level, nothing open) Esc is a no-op —
     quit is q / Ctrl-C / Ctrl-D (K-1). The engagement bit is part of the focus
     state, so Up/Down still map to exactly one action per focus state (K-11).
K-10 Controls shall take effect live without restarting the run, and every
     interactive action (pause/resume, view/state change, single step) forces a
     redraw so the display always reflects the latest committed tick.
K-11 The TUI shall maintain an explicit TWO-LEVEL input-focus model across
     panes/tabs (K-9b), with a visible indicator that distinguishes the NAV-level
     pane HIGHLIGHT (a thin highlight on the picked pane) from an ENGAGED pane (a
     bold / colored border + a "scrolling" marker), plus a mode-aware key hint in
     the status line (NAV: "Up/Down pick . Enter engage"; ENGAGED: "Up/Down scroll .
     Esc back"). A default highlighted pane is defined per tab (World -> log;
     Civilizations -> civ list w/ detail; Planet -> card, permanently engaged as a
     single-pane tab; Science -> relations list; Technology -> capabilities/civs
     list; Culture -> culture pane; Life -> lineages/figures list). The binding
     table is unambiguous — each key maps to exactly one action per FOCUS STATE
     (tab + highlighted pane + engaged bit), and no two keys collide on one action
     in a state (documented vi-synonyms — Up/Down == j/k for in-pane select/scroll,
     h/l for matrix columns — are intentional aliases, not collisions):
       . 1-7 / Tab / Shift-Tab change TAB only (K-7/K-9a; 8-9 reserved);
       . Enter ENGAGES the highlighted pane, Esc DISENGAGES / cancels (K-9b);
       . Up/Down (j/k) move the pane HIGHLIGHT at NAV level, else select / scroll the
         ACTIVE pane when ENGAGED; h/l move the matrix COLUMN when a matrix pane is
         engaged (K-9b/K-5);
       . PgUp/PgDn/Home/End page-scroll the ACTIVE pane (K-9, E-4);
       . [ / ] page the civ list, and f sets the FOCAL subject, when the relevant
         list is the active pane (K-6/K-6a).
     A FOCUS-INDEPENDENT GLOBAL set fires the same action in every state: Left/Right
     (+/-) speed (K-4), Space pause/resume (K-2), s/. single-step (K-3), d density
     toggle (K-8), and q/Ctrl-C/Ctrl-D quit (K-1) — none is gated by the focus state,
     satisfying "exactly one action per focus". The mode-aware hint shares the single
     status row (L-7) with the replay keyframe index (K-12); under width pressure the
     hint abbreviates first (G-5a). No key is claimed by two conflicting actions.
K-12 KEYFRAME SEEK (replay mode only — C-15/N-3). When re-rendering a stored
     record, the TUI supports keyframe seeking over the record-header keyframe
     index (C-15): `<` / `>` step backward / forward one keyframe; `g` / `G`
     seek to the first / last keyframe. The current keyframe index and the total
     are shown in the status/key-hint line. Seeking RE-RENDERS the active view (map +
     sidebar, or the active data tab V-1) from the keyframe state deterministically
     (re-render, never re-run); per-tab focus / engagement / selection / scroll
     (K-9a/K-9b) is viewer view-state (D-3), is NOT in the record, and is preserved
     across a seek (a claim-3, not claim-2, concern). These
     keys are active only in replay mode; in a live run `<` / `>` and `g` / `G`
     are unbound. Home / End keep their K-9 active-pane page-scroll meaning in EVERY
     mode (they are never reassigned to keyframe seek), so no focus state has two
     actions on one key in either live or replay mode (K-11 holds throughout).
     SEEK SEMANTICS: a seek SNAPS to the keyframe's reconstructed state — there is
     NO interpolation between keyframes and the sim is NEVER re-run (re-render
     only, N-3). Keyframe ordering for the status-line index/total follows FEED
     ORDER (the emit order the record stores), the same order used for the
     non-monotonic-timestamp handling (D-4(b)), so the "k / N" status
     is well-defined even when timestamps are non-monotonic.
K-12a KEYFRAME CADENCE SUFFICIENCY. The core's keyframe cadence (the record's
     keyframe index, C-15/D-2) is required to be dense enough that every NARRATED
     beat (E-1/N-5) has a renderable map state at keyframe resolution — i.e. no
     significant beat falls in a gap with no reconstructable map. Where a beat
     nonetheless lands strictly between two keyframes, the RESYNC RULE is: the map
     shown for that beat is the NEAREST keyframe AT OR BEFORE the beat's feed
     position (never a later keyframe, never an interpolation), and the status line
     marks the displayed map as "as of keyframe ‹k›" so the viewer knows the map is
     a snapshot earlier than the beat. This is deterministic from feed order and is
     identical in live and replay.

================================================================================
9. PERFORMANCE & THREADING
================================================================================
T-1  The sim shall run on a background thread; the UI shall run on the main
     thread and drain events over a bounded channel.
T-2  A shared pace controller shall mediate pause / step / speed / quit between
     threads.
T-3  Backpressure: the two output paths have DISTINCT disciplines. The bounded UI
     channel is NON-BLOCKING-WITH-DROP — when it is full the kernel NEVER blocks on
     it; the consumer-side path MAY coalesce or DROP DISPLAY frames to keep up
     (G-6, the lossy side, D-3/H-3a) rather than growing memory without bound. Only
     the canonical record writer applies TRUE backpressure that blocks the kernel
     (H-3a, lossless): on a full UI send the kernel drops the display frame and
     proceeds, so UI-channel pressure gates UI UPDATES ONLY and NEVER blocks the
     --out file write (C-5). The kernel services the non-blocking UI channel and the
     backpressured file-write path INDEPENDENTLY, so a slow or stalled viewer
     throttles ONLY the display — the canonical record is never stalled by it and is
     written at full speed (it stalls only on its own slow sink, H-3a).
T-4  On quit the UI shall (1) set quit/abort on the shared pace controller; (2)
     switch the channel to drain/discard mode and keep draining (or close the
     receiver) so a sim blocked on a backpressured sink — the record writer (H-3a),
     the only path that blocks the kernel; the UI channel is non-blocking-with-drop
     (T-3) and never wedges the kernel — always makes progress: any such blocking
     send is a select over (sink-has-space, quit-observed) so it wakes on quit,
     emits its final RunEnd, and disconnects; (3) join only after the channel is
     observed closed, never while the sim may still be blocked on send; (4) if the sim thread has not exited within a bounded timeout
     (max(2×tick-rate-ms, 500ms)), the UI FORCE-ABORTS the join, logs "sim thread
     did not exit cleanly", and exits non-zero — so a buggy or wedged sim can never
     hang the UI indefinitely. This protocol cannot deadlock against backpressure (T-3).
T-5  The UI shall refresh smoothly (~30 fps poll) regardless of sim speed.
T-6  The three cadences are independent, composed clocks: the ~30fps UI poll
     (T-5) is the SOLE paint loop and drives input handling and clock/cursor
     redraws regardless of sim progress (so pause/slow never starves
     responsiveness); --frame-every-ticks (C-7) only gates how often newly
     drained sim state is snapshotted into the render model (data freshness);
     --tick-rate-ms (C-6) only paces the sim thread. frame-every-ticks never
     reduces UI responsiveness — only how often map content updates.

================================================================================
10. NON-INTERACTIVE FALLBACK
================================================================================
F-1  When stdout is not a terminal (pipe / CI / file), the dashboard shall fall
     back to a plain frame dump: no alternate screen, no cursor hiding, no ANSI
     color. CADENCE (NORMATIVE, so the dump is reproducible-by-design): the dump
     emits EXACTLY ONE FRAME PER SNAPSHOT INTERVAL (the --frame-every-ticks data-
     freshness boundary, C-7) PLUS A FINAL FRAME at RunEnd/RunAborted, with an
     opt-in FINAL-FRAME-ONLY mode that emits only the last frame. This caps output
     volume on long runs and makes the F-1 dump a deterministic function of the
     feed + the snapshot cadence (no wall-clock-dependent frame count). On a
     TRUNCATED stream (no RunEnd/RunAborted beat reached, e.g. a hard panic per
     H-4) the dump emits its last available snapshot as the final frame plus a
     one-line "end of stream (partial record)" notice (D-4(d)), giving the
     non-interactive path the same guaranteed-observable truncation floor as the
     live and replay paths. The NDJSON
     machine record goes to `--out` (C-5); the F-1 dump is a human-readable
     progress artifact, never the canonical feed.
F-2  The alternate-screen TUI shall be used only on real terminals and shall
     restore the screen and cursor cleanly on exit.

================================================================================
11. STORYTELLER / NARRATOR
================================================================================
N-1  The narrator shall turn the event feed into human-readable prose, one
     line per significant event, prefixed with the sim-year, with no LLM and no
     network — the story is already in the record.
N-2  Streaming mode (`--narration`) shall emit prose live during the run while
     still writing the full NDJSON event feed.
N-3  Replay mode (`--replay-narration <path>`) shall re-render identical prose
     from a stored record / NDJSON feed without re-running the sim. Re-render
     determinism is by construction (a lossless record through a fixed-order
     template pass); the produced prose is identical for a given record on a
     given build/platform/version (the core's determinism scoping), not claimed
     absolute across builds. This byte-identity is claim (2) of the scoping note
     in the header: prose is byte-identical, and a re-rendered MAP is byte-stable
     at a FIXED canvas size (M-1a); the live frame across differing view states is
     NOT (claim 3). Keyframe SEEK (K-12) snaps to keyframe-resolution state with NO
     interpolation and never re-runs the sim — re-render only.
N-3a STREAMING-VS-REPLAY BYTE-IDENTITY (after-the-fact names). The core's
     after-the-fact naming (entity names and the development-"character"/archetype
     labels, N-9a) is carried as its OWN timestamped name beats in the feed, not
     folded silently into the first event that mentions an entity. So that
     streaming (N-2) and replay (N-3) prose are byte-identical (a streaming
     narrator has not yet seen a name the record only fixes later), the STREAMING
     narrator emits an entity's beats only ONCE that entity's name beat has been
     seen, OR emits a STABLE deterministic placeholder (e.g. "an unnamed people")
     that REPLAY also emits for the same pre-name beats — never a name in replay
     where streaming showed a placeholder. The chosen discipline is fixed in
     `narration.rs` (N-10) so both modes select the identical token at the
     identical beat, satisfying N-8.
N-4  The narrator shall name entities consistently (planet, species, civs,
     figures, daughter species) by mirroring the core's after-the-fact naming,
     and resolve label tables (substrate ranges, planet-type / atmosphere /
     habitability / cognition / sociality / communication labels) from the run's
     header/metadata, with sane defaults for older logs.
N-5  It shall narrate the meaningful arcs: world sampling; species derivation
     and developmental archetype (the core-emitted character label, verbatim per
     N-9a); civ founding (incl. parentage), collapse,
     catastrophes; contact, war, peace, conflict outcomes; STANDING-RELATION
     stance changes — narrated as crossings into the renderer-named ALLIANCE /
     RIVALRY / TRADE-PARTNER / NEUTRAL bands (E-1a), including a civ pair settling
     into the TRADE-PARTNER band narrated as a "trade route"; tech and tool
     unlocks; the science lifecycle (relations confirmed / measured / transmitted
     / diffused / falsified / refined / revalidated / lapsed / mythologized, rival
     hypotheses, displacements); culture drift; speciation, HGT, extinction; and
     the archetype endpoint at the close. Alliances, rivalries, and trade routes
     are derived after-the-fact from the core's mirrored standing-relations stance
     value and its stance-change beats (E-1a, G-1), not from standalone typed
     kernel facts. Individuals appear only for the core's bounded notable-figures
     cast (N-9).
N-6  It shall stay quiet on per-tick noise (ticks, snapshots, planet-map,
     per-cell vegetation, nomad churn, territory churn, recognition, metadata).
N-7  A standalone Python storyteller (`narrate.py <log.ndjson>`) shall produce a
     sectioned prose summary — THE WORLD, THE INHABITANTS, MAJOR ARCS (with
     causal linking: transmission->tech, catastrophe->collapse,
     collapse->refound), THE ENDING — from the same feed and header. It is an
     explicitly NON-canonical convenience/summary view (N-10).
N-8  Narration shall be deterministic and reproducible for a given record under
     the same build/platform/version (matching N-3's scoping).
N-9  The human-facing categories the narrator and TUI emit — "tech tier",
     cosmology / religion axes (S-2), archetype names, entity names — are
     RENDERER-SIDE templated views over the core's group-level
     aggregates and after-the-fact naming, not assumed to be discrete typed
     kernel facts. The civ/culture/knowledge data are group aggregates per the
     core; the sidebar and log render summaries of them. Individuals exist only
     for the core's bounded notable-figures cast; the renderer must not treat
     figures as a free per-birth stream. The development-"character"/archetype
     label is the ONE exception (N-9a): it is carried as a CORE-EMITTED record
     field, not renderer-derived.
N-9a DEVELOPMENT-"CHARACTER" / ARCHETYPE LABEL. The development-"character"
     (species developmental archetype) and the civ/world archetype-endpoint labels
     are CORE-EMITTED record fields — the core's own after-the-fact templated naming
     over the discovered subgraph and realized history (matching the spec's "mirror
     the core's after-the-fact naming"). Both narrator implementations and the cards
     (P-1/P-2/P-3) print the emitted label VERBATIM and NEVER classify the subgraph
     features themselves, so the two narrators cannot diverge on the label and there
     is no renderer-side classifier to keep in sync. A renderer that does not
     recognize a given label still prints it verbatim (forward-compat, D-4(a)). This
     is consistent with N-4 (mirror the core's naming) and the feed's after-the-fact
     naming/development-"character" fields.
N-10 The Rust `narration.rs` is the ONE canonical narration ruleset for
     streaming and replay (label-table resolution N-4, the suppression set N-6 /
     E-2, entity naming, dedup/coalesce E-3). `narrate.py` shall conform to the
     same templated rules — reading the same header/metadata rather than
     re-deriving them — and is a convenience summary view that cannot diverge in
     event SELECTION, entity NAMES, or causal LINKS, even though its prose
     formatting differs (it is not bit-identical to the Rust prose).
N-11 CANONICAL FORMATTING CONVENTION. Beyond event SELECTION, entity NAMES, and
     causal LINKS (N-10), both `narration.rs` and `narrate.py` shall render every
     NUMBER, UNIT, and DATE/TIME by ONE fixed convention so the figures inside the
     prose match byte-for-byte across the two implementations:
       (a) Locale-independent: both run under the C / POSIX locale; `narrate.py`
           forces it explicitly (never inherits the host locale) so digit
           grouping, decimal point, and `%` placement cannot drift.
       (b) Integers (populations, claimed-cell counts, tool counts): grouped with
           ASCII `,` every three digits, no leading zeros.
       (c) Fixed rounding: cohesion and other percents (S-3) to whole percent with
           a trailing `%`; life expectancy (S-3) and other year-spans to whole
           years; ratios/fractions (e.g. fill, M-6) to a stated fixed number of
           decimals using round-half-to-even, with `.` as the decimal mark.
       (d) Temperatures: the C-13 unit (f/c/k), formatted as a whole number
           followed by the bare unit letter (e.g. `288K`, `15C`, `59F`), the same
           unit symbol in both implementations. Temperatures are rounded to whole
           numbers using ROUND-HALF-TO-EVEN (banker's rounding), consistent with
           N-11(c), so 288.5K renders identically (288, not 289) in both impls.
       (e) Large-magnitude sim-years / time-spans (C-17): a single shared scaling
           rule, given NORMATIVELY (not by example) so two impls cannot disagree —
             • < 10,000: plain integer with `,` grouping (N-11(b));
             • 10,000 – 999,999: `<int>k`, no decimals;
             • 1,000,000 – 999,999,999: `<N.N>M`, 1 decimal, round-half-to-even;
             • ≥ 1,000,000,000: `<N.NN>Gyr`, 2 decimals, round-half-to-even.
           Tier selection is applied AFTER rounding, to close the M→Gyr seam:
           for a value in the M tier, compute `round(value/1e6, 1)`; if that
           result is ≥ 1000.0 (e.g. 999,999,999 → 1000.0), it is PROMOTED to the
           Gyr tier and formatted `<N.NN>Gyr` (1.00Gyr) rather than `1000.0M`.
           This pins both impls to the identical output at the seam.
           Both implementations use EXACTLY these thresholds and precisions, so
           deep-time leaps read the same prose number byte-for-byte.
       (f) List joining: the same separator and final conjoiner (e.g. `A, B, and C`
           — Oxford comma, ASCII) for coalesced lists (E-3).
       (g) FP-DERIVED MAP/SIDEBAR REDUCTIONS. Several glyph-/swatch-/arrow-selecting
           values are floating-point reductions of feed fields and would otherwise
           sit outside (a)–(f); they are pinned here so the Rust and Python narrators
           (and the live map) select the identical band/digit/arrow for the same
           feed state. All comparisons use round-half-to-even (N-11(c)) and the
           reductions are computed PER KEYFRAME (not per display frame), from the
           per-cell feed fields, so re-render reproduces them exactly:
             • BIOME / producer-biomass ramp (M-3): the five bands
               (dead/barren/sparse/healthy/lush) are selected by FIXED absolute
               thresholds on the per-cell producer-biomass index as the feed carries
               it (NOT per-frame min/max normalized — per-frame normalization would
               make a cell's band depend on the rest of the visible map and break
               byte-stability). The thresholds are a versioned render constant
               t1<t2<t3<t4; band = count of thresholds the value is ≥ (so 0→dead …
               4→lush), value rounded to the contract's fixed decimals before the
               comparison. "dead" is the index being exactly 0 (no producers, M-3).
             • PER-CELL POPULATION DIGIT (M-6): let f = population / the cell's own
               carrying capacity (both from the feed). The cell is BLANK (no digit,
               terrain only) when population is exactly 0; otherwise the digit is
               clamp(1, 9, floor(f·9) + 1) — FLOOR, not round, and biased so any
               nonzero-but-tiny population reads `1` (never `0`, which means
               uninhabited) and a cell at or above its own capacity reads `9`. f is
               rounded to the contract's fixed decimals before the floor.
             • POPULATION TREND ARROW (S-1): compared over a FIXED window of the last
               W keyframes (W a render constant) — current civ population vs its value
               W keyframes earlier — with a symmetric relative DEADBAND ±δ (δ a render
               constant): rising if the relative change > +δ, falling if < −δ, else
               steady. Fewer than W keyframes of history reads steady. The window is
               in KEYFRAMES (feed order, K-12/D-4(b)), never wall-clock or display
               frames, so live and replay pick the same arrow at the same keyframe.
     This pins the one place N-10's prose-formatting carve-out could otherwise let
     deterministic narration (N-8) diverge: phrasing may differ, the numbers may
     not.
N-12 OUT-OF-PROCESS FEED CONTRACT (`narrate.py`). `narrate.py` is the canonical
     example of an OUT-OF-PROCESS consumer of the feed contract: it reads the
     leading header (D-2) and CHECKS the feed/projection schema version, degrading
     per the banner rule (D-4(f)) on an unrecognized version — best-effort prose
     plus a one-line "feed schema ‹V›: newer than this script, best-effort" notice,
     never a crash. It resolves all label tables from the SAME header/metadata
     (N-4), never re-deriving them, so it cannot diverge from `narration.rs` on
     event SELECTION, entity NAMES, or causal LINKS (N-10). Being out-of-process,
     it relies on NO shared in-memory state with the kernel — only the NDJSON file
     — and therefore depends only on the framing and header guaranteed by D-2.
N-13 LIVE NARRATION PANEL (dashboard; see D-135). Distinct from the stdout
     STREAMING (N-2) and REPLAY (N-3) prose modes, the World tab renders a LIVE
     narration panel: a FULL-HEIGHT chronicle, alongside the live map (L-9), of the
     run's significant beats as year-prefixed prose lines (N-1) — "‹sim-year›:
     ‹verbatim label›[ (×N)]". It reuses the ONE canonical selection (E-1 /
     N-6 suppression), dedup/coalesce (E-3), and verbatim labels (N-4 / N-9a) that
     the event log and the narrator already use — it authors NO second ruleset
     (N-10) and NO LLM/network prose (G-2). It is a pure deterministic view over the
     mirrored feed (G-1 / D-3), so a re-render at a fixed canvas is byte-stable. On
     the World tab it REPLACES the bottom event log when present (E-6); on a terminal
     too narrow for the three-column layout the panel is absent and the log remains.

================================================================================
12. RECORD, FEED & DISPLAY-STATE ISOLATION
================================================================================
D-1  The event feed the TUI/narrator consume is a faithful, possibly-text
     (NDJSON) PROJECTION of the core's canonical record. The NDJSON is a view;
     the record is canonical; the two agree (the live NDJSON and the stored
     record never disagree on what happened).
D-2  The feed MUST carry and preserve the record HEADER as a leading record:
     the seed, ALL versioned run constants (including the simulated cell count
     set by --cells, C-1a), a version/build/platform fingerprint, the
     constants-content fingerprint, and a FEED/PROJECTION SCHEMA VERSION, plus the
     keyframe index. The feed/projection schema version is a FOURTH identity axis,
     DISTINCT from (i) the run-constants schema, (ii) the constants-content
     fingerprint, and (iii) the build fingerprint: it is bumped only when an event
     type's field shape or the keyframe payload LAYOUT changes, so a consumer can
     tell a feed-layout change from a run-determining change. Framing is NORMATIVE
     NDJSON: one JSON object per newline-terminated UTF-8 line, the header object
     leading, keyframes carried INLINE as a typed event (not a side channel), and
     events in emit order — parseable line by line with no length prefix or
     out-of-band schema, and the live channel and the on-disk record share this one
     framing.
     Replay/re-render (C-15, N-3) reads this header; a record is re-renderable
     and reproducible only under the build that produced it.
D-3  All transient display state — scroll position, selected civ, active tab, the
     pane HIGHLIGHT and per-tab NAV/ENGAGED bit (K-9b), density toggle, color mode,
     temperature unit, projection size — is
     display-only and MUST NOT influence the NDJSON feed, the narration, or the
     run. The NDJSON feed is byte-identical whether the run is watched, piped
     (F-1), or narrated (N-2), guaranteeing G-1 and narration determinism. The
     displayed frame is a pure function of mirrored event state + view state, so
     two viewers at the same tick with the same view state see identical frames.
     FRAME COALESCING/DROPPING FIREWALL: when the live UI channel falls behind
     (G-6/T-3), the consumer MAY coalesce or DROP DISPLAY FRAMES to keep up — but
     this is a UI-CONSUMER property ONLY. It can NEVER affect what the record edge
     emits or the `--out` projection writes (those are lossless and backpressured,
     not dropped — H-3a below); a dropped or coalesced display frame loses
     nothing durable. So which frames a given viewer happened to skip is not part
     of the feed and not a determinism input.
D-4  FEED-CONTRACT ROBUSTNESS. The TUI and narrator treat the feed (D-1) as
     append-only and possibly partial/forward-versioned, and never crash or hang
     on a malformed or unexpected record:
       (a) UNKNOWN / FUTURE event types (forward-compat with a newer sim) are
           IGNORED-AND-LOGGED — one bounded log notice ("unknown event ‹type›,
           skipped"), never an abort; this is the forward-compat rule N-4's "sane
           defaults for older logs" implies.
       (b) GAP / OUT-OF-ORDER timestamps: the displayed clock (C-17) is treated as
           monotonic — a backward or duplicate timestamp is CLAMPED to the last
           value (not advanced) with a one-line "non-monotonic timestamp, clamped"
           note; log ordering follows feed order, not re-sorted; a forward GAP is
           rendered as a normal large leap (C-17), not an error. A log entry KEEPS
           its RAW feed-timestamp prefix even when that prefix is earlier than the
           clamped clock, so the clock and a log year-prefix MAY disagree in this
           case — that disagreement is the DEFINED behavior for non-monotonic input,
           not a bug.
       (c) HEADER MISMATCH on replay (C-15, N-3): when the record's build/platform/
           version fingerprint (D-2) does NOT match the running build, the TUI
           still RENDERS best-effort but shows a persistent badge/banner
           "recorded under build ‹X›, running ‹Y› — re-render not guaranteed";
           it flags determinism-not-guaranteed and never silently asserts a
           reproducible re-render.
       (d) TRUNCATED / CORRUPT line: a partial or unparseable final NDJSON line is
           DROPPED (render what parsed); a corrupt interior line is skipped-and-
           logged like (a). On replay the renderer shows an explicit "end of
           stream (partial record)" banner rather than hanging or crashing.
       (e) EMPTY / HEADER-ONLY feed (valid header, zero subsequent events —
           distinct from the dead-world M-9, which still carries planetary beats):
           the startup frame renders from the header with an "empty record" notice
           rather than a blank or broken screen. Because the header carries no
           per-cell map data, the map renders as an ALL-UNKNOWN PLACEHOLDER — a
           uniform · fill in mono, pinned to that SINGLE glyph so a re-rendered
           empty/header-only frame is byte-stable at a fixed canvas (M-1a); the ?
           glyph is reserved for a field that is PRESENT-BUT-UNPARSEABLE, not for
           the absent-data fill — with the "empty record" notice overlaid, never
           blank, never broken, and never a default Earth-like map (cf. M-9).
       (f) UNRECOGNIZED FEED/PROJECTION SCHEMA VERSION (D-2): when the header's
           feed/projection schema version is one the consumer does not recognize
           (a newer or unknown layout), the TUI/narrator RENDERS BEST-EFFORT and
           shows a persistent banner "feed schema ‹V›: layout newer than this build,
           rendering best-effort" — the same degrade-with-banner discipline as the
           build-fingerprint mismatch (c), never a silent crash and never a silent
           assertion of a faithful re-render. Fields it does recognize render
           normally; unknown event types within the stream still take the (a) path.
           `narrate.py` (the out-of-process consumer) applies this same rule (N-12).

================================================================================
13. RELATIONSHIP TO THE POST-RUN REPORT
================================================================================
R-1  The post-run markdown report (`ages-report`) is separate from the live
     narrator: it is data-heavy (planet/species framing, per-civ chapters,
     transmissions, conflict campaigns, science-lifecycle counters, timeline
     keyframe maps, highlight reel), while the narrator is story-heavy (causal
     prose). Both are re-renderings of the canonical record.
R-2  Both consume the same record/feed; the report's spatial keyframes shall use
     the same frame renderer (and the same cell-index projection, M-1) as the
     live map, so glyphs and phases agree.
R-3  The markdown report is monochrome; vegetation/civ coloring is a live-TUI
     concern only (and civ identity must survive in mono via shape, E-5).

================================================================================
14. TUI ↔ KERNEL INTEGRATION SEAM
================================================================================
H-1  LIVE-WATCH SUBSCRIPTION MECHANISM (normative). The kernel emits events to an
     EDGE marshalling boundary — the RECORD EDGE — which is the single point where
     the canonical event-and-keyframe stream leaves the kernel. The edge FANS OUT
     to (i) the canonical record / `--out` writer and (ii) the bounded UI channel
     (T-1/T-3). The `step()` kernel itself NEVER touches a UI channel and does NO
     rendering, NO NDJSON serialization, and NO work that could change the
     floating-point rounding mode on the kernel thread: each step pushes a PURE
     EVENT VALUE into a queue, and ALL NDJSON serialization plus ALL TUI-crate
     rendering happen on the CONSUMER side of the edge. The kernel and the TUI run
     on SEPARATE THREADS, the kernel thread OWNING its FP environment (rounding
     mode, denormal handling) for the whole run. This thread/value split is exactly
     what makes the core's per-step rounding-mode discipline SUFFICIENT against
     in-process TUI crates: no third-party rendering or serialization code runs on
     the kernel thread where it could perturb FP state mid-step. (Out-of-process
     consumers — `narrate.py`, an `--out` tail — are isolated by the process
     boundary and need no further argument here, N-12/H-3.)
H-2  ONE SHARED PROJECTION, NO DUAL-WRITE. The live NDJSON feed and the on-disk
     record are OUTPUTS OF ONE SHARED PROJECTION FUNCTION over the single canonical
     event-and-keyframe stream — never a dual-write (D-1, mirroring the core spec).
     The live channel carries the IDENTICAL event objects the record stores; there
     is no second emission path that could diverge from the durable one. The feed
     carries the feed/projection schema version (D-2); consumer behavior on an
     unrecognized version is the best-effort-plus-banner degrade of D-4(f).
     ACCEPTANCE CHECK: the NDJSON emitted LIVE for a run MUST be BYTE-IDENTICAL to
     the NDJSON RE-PROJECTED from that run's stored record (same shared projection,
     same framing) — a checkable property that pins "the feed is the record in
     motion" structurally, not as an asserted invariant.
H-3  LIVE-ATTACH RESYNC. A live watcher NEED NOT have seen the stream from t0.
     (a) OUT-OF-PROCESS (tailing `--out`): a watcher attaching mid-run reads the
     file from BYTE 0 to ingest the leading header (D-2) plus the MOST RECENT
     keyframe at or before its current read position, then FOLLOWS the tail —
     keyframe-resync on attach, mirroring replay's keyframe index (K-12). (b)
     IN-PROCESS (the bounded UI channel): the FIRST items delivered on ANY subscribe
     are the header, the LATEST keyframe, AND THEN THE EVENTS FROM THAT KEYFRAME
     FORWARD TO THE LIVE CURSOR — the same "header + keyframe + events since" prefix
     an out-of-process tailer (a) reconstructs — so a freshly-attached or re-attached
     consumer always starts from a complete reconstructable state, never from a
     mid-event fragment, AND never misses the beats (e.g. a collapse beat or a
     stance change) that fell between the latest keyframe and the next live event.
     Replaying the gap forward — not the keyframe alone — is what keeps beat-driven
     panes (the event log, stance-change history) CONSISTENT across the two attach
     paths. This in-process RESYNC PREFIX (header + latest keyframe + events since,
     synthesized for a late subscriber) is a UI-CHANNEL SUBSCRIBER AFFORDANCE
     ONLY: it is NOT part of the `--out` byte stream and is OUTSIDE the H-2
     byte-identity scope, which covers the emit-order feed (the record in motion).
     Either way the watcher resyncs to keyframe resolution plus the since-keyframe
     beats and renders a complete map and a consistent log immediately.
H-3a RECORD-WRITER BACKPRESSURE (distinct from the UI channel). The canonical
     record writer applies BACKPRESSURE to the kernel when its sink is slow — it
     NEVER drops and NEVER coalesces, because the record is LOSSLESS — and this is
     acceptable exactly because WALL-CLOCK PACE IS NOT RUN-DETERMINING: blocking the
     kernel on a slow disk changes how FAST history is produced, never WHAT history
     is produced. This is EXPLICITLY DISTINCT from the live UI channel, which MAY
     coalesce/drop DISPLAY frames (G-6/T-3/D-3): record-writer backpressure is
     lossless and edge-side; UI coalescing is lossy and consumer-side, and the two
     paths are serviced INDEPENDENTLY (T-3) so a slow viewer throttles only the
     display and never the `--out` write.
H-4  LIVE-WATCHER BEHAVIOR ON KERNEL FAULT. On a fault the kernel emits, AT THE
     EDGE before exiting, a TERMINAL `RunAborted` BEAT carrying a CAUSE —
     conservation-residual / admissibility-exhaustion / panic-unwind — DISTINCT
     from the clean `RunEnd` (T-4). On reading `RunAborted` the live watcher: shows
     a PERSISTENT banner "run aborted: ‹cause› at year ‹Y›"; KEEPS the last good
     frame (reusing the partial-record affordance of D-4(d)); STOPS the clock; and
     the PROCESS EXIT CODE reflects the abort (non-zero), as distinct from a clean
     `RunEnd` exit. A consumer of a truncated stream thus learns WHY it ended
     rather than seeing it merely stop. Replay of a record ending in `RunAborted`
     shows the same banner deterministically at the beat where it is read.
       PANIC-UNWIND FALLBACK. The `panic-unwind` `RunAborted` is emitted by the
     edge's `catch_unwind` boundary and is BEST-EFFORT: if the panic prevents the
     beat from being flushed, no terminal beat reaches the consumer, which then
     falls back to the D-4(d) "end of stream (partial record)" banner with a
     non-zero exit. So `RunAborted`-with-cause is the NORMAL path (the fault is
     named), and truncation is the GUARANTEED-OBSERVABLE FLOOR on a hard panic —
     either way the consumer never silently treats the run as cleanly ended.
H-5  SINGLE-STEP IN A LIVE RUN (K-3). The `s` / `.` single-step commands the
     SCHEDULER to take its NEXT already-determined step — the schedule is a PURE
     FUNCTION of committed state + run constants — and NEVER injects a tick count,
     a step size, or any cadence into the run. Single-step changes only WHEN the
     next committed step is taken (and forces an immediate re-render, K-3), never
     WHAT that step is, so it cannot perturb the world (G-7) and live single-step
     and a full run produce the identical record.

================================================================================
15. LIVE TAB VIEWS (SUMMARIES)
================================================================================
V-1  GENERAL. Tabs 4-7 (Science, Technology, Culture, Life — L-4/K-7) are LIVE
     SUMMARY views: each is a PURE DETERMINISTIC view over mirrored event state
     (G-1, D-3), rendered as scannable summaries + trends, NEVER the post-run
     report's deep tables (those stay in R-1). Each is renderer-side templating
     over the core's GROUP-LEVEL AGGREGATES and after-the-fact naming (N-9/N-9a) —
     never new typed kernel facts, never per-individual data (except the bounded
     notable-figures cast, N-9). LAYOUT: a data tab repurposes the MIDDLE BAND (the
     map+sidebar region, L-1/L-2) as a scrollable content region, normally a left
     LIST pane and a right DETAIL pane sharing the two-level focus model (K-11, K-9b); the
     tab-bar/clock, scrolling log, and status rows keep their L-7 allocation; the
     LEGEND row (S-4) is repurposed as that tab's KEY (status glyphs / band colors);
     and the planet card may collapse to a one-line context strip on tabs 4-7 (it is
     not the active subject there), freeing rows for the content region. Long lists
     and the diplomacy matrix scroll per K-9 with its scroll-position indicator.
     DETERMINISM: active tab, selection, and scroll offset are display-only view
     state (D-3, G-7) — they never touch the feed or the run; re-render of a tab from
     a stored record is byte-stable at a fixed canvas (scoping note claim 2); per-tab
     focus/selection state is viewer-only (D-3), never in the record. SELECTION
     LIFECYCLE: when a data tab's selected subject leaves the active set — a relation
     lapses, a civ-pair dissolves, a lineage goes extinct, a figure exits — the
     selection follows the S-6 idiom (one-beat memorial where applicable, then
     re-clamp to the same ordinal or None), identically in live and replay. FEED
     DEPENDENCY: the data tabs introduce NO per-individual data and NO new typed
     kernel facts; they render only from the GROUP-LEVEL AGGREGATES the core OWNS and
     exposes in its render-feed contract (REQUIREMENTS.md, "The render feed — what the
     simulation exposes to its tellings"). Mapped to the core's own vocabulary, all in
     that contract: knowledge-graph relation status + entrenchment (V-2); technology /
     capability unlocks + after-the-fact labels (V-3); the standing-relations stance and
     its rivalry / neutral / trade-partner / alliance bands (V-4 — the CORE's term, not a
     TUI coinage); worldview / culture drift including the group-level dogmatism trait
     (V-4); the fixed-K lineage-slot biosphere composition — per-slot trophic level,
     biomass, trait distribution — and the focal lineage (V-5); the per-cell resource-
     reservoir stocks, atmosphere, and territory from which tool-era resource-drawdown /
     emission / land-use trends are DERIVED (V-3); and the bounded notable-figures cast
     (V-5). The renderer derives bands / labels / tallies from these (N-9/N-9a) and never
     invents kernel facts. The fields §15 surfaced into the core render-feed contract —
     each already MODELLED in the core, now stated as feed-exposed — are the lineage-slot
     composition + focal lineage (Life's fixed-K slot array), the per-cell resource-
     reservoir stocks (Geology's per-cell mineral reservoirs), and the per-civilization
     group-level scalars the sidebar reads each frame (cohesion, surplus reserve, life
     expectancy, founding year, population, claimed-cell count, tool count — the
     civilization engine's own group aggregates); every other aggregate above was already
     enumerated in that contract.
V-2  SCIENCE & KNOWLEDGE (tab 4). Summarizes discovery from the knowledge-graph
     aggregates: global and selected-civ tallies of relations by status (active /
     confirmed / measured / transmitted / falsified / refined / lapsed /
     mythologized, cf. N-5/E-1), the most-entrenched confirmed relations (named
     after-the-fact, N-9/N-4), live hypotheses near confirmation, recent confirmed /
     falsified beats. LIST pane: relations (status
     glyph + after-the-fact name + holding civ), scrollable; DETAIL pane: the
     selected relation's lineage (dependency parents, a confirming-evidence summary,
     entrenchment band). Summary-level: counts, top-N, and status — not the full
     per-cell graph (R-1). The renderer shows only what the feed exposes, consistent
     with the engine's observation-gate discipline (no model-side true values).
V-3  TECHNOLOGY & TOOLS (tab 5). Summarizes capability state: per-civ tech-tier
     label (N-9) + tool count, the capabilities/tools each civ holds (capability =
     knowledge-subgraph × manipulator × resources, surfaced as after-the-fact
     labels), and back-action trends (resource draw-down, emissions, land-use)
     DERIVED from the feed's per-cell resource-reservoir stocks, atmosphere, and
     territory (V-1). LIST pane: capabilities or civs; DETAIL pane: the selected civ's realized
     "ROAD" — which foundations it took — so the NO-SINGLE-LADDER property is
     visible on screen (different civs show different roads, not the same ladder
     reached late). Summary-level: held/derived capabilities + trends, not the full
     subgraph (R-1).
V-4  CULTURE & DIPLOMACY (tab 6). Two stacked panes. CULTURE: per-civ dominant
     cosmology axis (slow-drift) and religion axis (fast-divergent) and dogmatism
     band, each shown past a deadband (the S-2 idiom) so noise does not flicker.
     DIPLOMACY: the STANDING-RELATIONS MATRIX — an N×N grid of civ-pair stance BANDS
     (ALLIANCE / RIVALRY / TRADE-PARTNER / NEUTRAL, E-1a) as a scrollable matrix
     (row = civ, col = civ, cell = band glyph + color), with the selected pair's
     detail (current band, recent stance-change beats, active-war marker ⚔ S-3).
     Both are RENDERER-SIDE bands over the mirrored stance / worldview aggregates
     (E-1a, N-9), never typed kernel relation facts. Summary-level: bands and axes,
     not the underlying leaky-accumulator values.
V-5  LIFE, LINEAGES & ECOLOGY (tab 7). Summarizes the biosphere from the per-cell
     aggregates: the cell/world LINEAGE SLOTS (the fixed-K array) with each slot's
     headline trait-distribution highlights (body-size/tempo envelope, sociality,
     manipulator capability, cognition topology), trophic structure (producer vs.
     consumer share), recent speciation / HGT / extinction beats, the focal lineage,
     and the bounded NOTABLE-FIGURES cast (promoted individuals only, N-9 — never a
     per-birth stream). LIST pane: lineages or figures; DETAIL pane: the selected
     lineage's trait highlights + population trend (the S-1 arrow idiom), or a
     selected figure's memorial-style card (the S-6 idiom). Summary-level: per-
     lineage one-liners + trends, never full trait histograms (R-1).
V-6  EMPTY & COMPACT. (a) Each tab 4-7 defines a PLACEHOLDER when its subject does
     not yet exist — "no relations discovered yet" (V-2), "no tools yet" (V-3), "no
     civilizations yet" (V-4, cf. S-5), "no inhabitants arose" (V-5, cf. P-4) —
     rendered over the available state, never blank or broken (mirroring
     S-5/P-4/M-9/D-4(e)). On a header-only feed (D-4(e)) the same placeholders render
     and are byte-stable at a fixed canvas, like the all-unknown map fill. (b) On narrow terminals the TAB BAR degrades like the
     sidebar (L-8): full names → abbreviations → active-tab-name-plus-index only
     (e.g. "6/7 Culture"), with number-key access (K-7) unchanged throughout. (c)
     Below the compact width threshold (L-6) a data tab drops its DETAIL pane first
     (list-only), then becomes a single-pane scroll list; the World/map tab is the
     last to shrink, matching the L-7/L-8 degrade order. When compaction drops the
     ENGAGED pane, focus re-clamps to the surviving pane per the S-6(c) idiom and the
     now-single-pane tab becomes PERMANENTLY ENGAGED (scroll clamped to range); at
     NAV level the collapsed tab auto-engages its sole pane, and on re-expansion it
     returns to NAV level with the primary pane highlighted (K-9b/K-11). The minimum
     frame after compaction is the sum of the regions still present (L-7), and L-6's
     banner threshold tracks it.
