# Round-2 Seam Critic — REQUIREMENTS.md ↔ REQUIREMENTS-TUI.md interface

> Fresh cross-document consistency pass focused ONLY on the seam: the core's render-feed
> contract (REQUIREMENTS.md §"What you get out of it" + "### The render feed", l.981–1081,
> plus the engine-state/granularity sections it exposes) vs. the TUI/storyteller doc as the
> consumer (REQUIREMENTS-TUI.md, whole). Closed items from
> `reviews/tui-audit/consistency-recheck.md` are not re-flagged. I did not re-review either
> doc internally; only where they must agree at the interface.

## Bottom line

The big-ticket reconciliations from round 1 hold: cell-count-vs-viewport, epoch sim-time clock,
header-bearing feed, run-vs-display split, aggregate/bounded-figures vocabulary, keyframes,
backpressure, and the per-build/platform/version determinism scope all line up cleanly, with no
stronger claim on either side. The seam is in good shape.

What remains is **vocabulary drift at the edges of the event list**: the TUI renders three
civilization-relations concepts — **alliances**, **trade routes**, and a generic **"conflict
outcomes"** — that the core's contact model never establishes (it has a binary **trade-or-war**
encounter only) and the feed's event enumeration never names. Separately, the planet card renders a
**moon count** that the core never samples or derives. None of these break determinism or the
pure-view invariant, but each is a place where the TUI promises to render something the core never
says it produces. The lingering editorial nit (the run-side cell-count parameter has no ID) is still
present.

No SERIOUS issue. Two MINOR substantive gaps + one MINOR editorial nit.

---

## Findings (ranked)

### MINOR-1 — "alliances" is a TUI concept the core contact model does not have
- **TUI side:** E-1 surfaces "war declared / peace / **alliances**"; N-5 narrates "contact, war,
  peace, **alliances**, conflict outcomes".
- **Core side:** the Civilizations encounter model is explicitly binary — "the encounter — **trade
  or war** — is decided by …" (l.842–848) — with no third "alliance" state anywhere in the doc. The
  render-feed event list (l.1054–1057) names "contact, **war and peace**, catastrophes …" but never
  "alliance".
- **Why it's a seam issue:** the TUI promises to render/narrate an event class (alliances) the core
  neither models nor emits. A renderer "owns no simulation logic and derives every panel from
  mirrored event state" (G-1), so an alliance line has no source event behind it.
- **Fix (one line):** either add an explicit alliance/peace-accord outcome to the core Civilizations
  contact model + name it in the feed event list, or drop "alliances" from TUI E-1/N-5 and fold any
  non-war outcome under "peace"/"trade" which the core does model.

### MINOR-2 — "trade routes" rendered by the TUI, never named as a feed/record object
- **TUI side:** N-5 narrates "**trade routes**" among the meaningful arcs.
- **Core side:** "**trade**" exists only as one of the two encounter outcomes (l.842–848). There is
  no "trade route" as a spatial object, stock, or beat; the feed event list (l.1054–1057) does not
  mention trade at all (it lists war-and-peace, not trade-and-war).
- **Why it's a seam issue:** the narrator promises a "trade routes" arc with no corresponding emitted
  beat. Influence/territory move as cell-to-cell fluxes (l.824–827, l.883), but no inter-civ trade
  link is reified that a route could be drawn from.
- **Fix (one line):** add a trade-link/route beat to the core feed event list (it would naturally
  ride the contact→trade outcome already modeled), or downgrade TUI N-5 "trade routes" to "trade"
  consistent with the core's encounter outcome.

### MINOR-3 — planet card "moon count" has no core source
- **TUI side:** P-1 planet card shows "… / axial tilt / **moon count**".
- **Core side:** the primitive draws are enumerated exhaustively — stellar mass, orbital
  spacing/eccentricity, planet size/mass, volatile/solvent budget+partition, solvent identity, heat
  endowment (l.50–55) — and **moons are not among them**, nor derived anywhere. "moons" appears once,
  incidentally, only as a condition for eclipses (l.269). The feed exposes a generic "once-per-run
  world and planet description" (l.1049) but the core never establishes moon count as a tracked
  quantity for it to carry.
- **Why it's a seam issue:** the card promises a concrete field with no run-determining input or
  derived state behind it; unlike day-length / orbital-period / axial-tilt (all derivable from the
  orbit/spin primitives), moon count is not reachable from any named primitive or derivation.
- **Fix (one line):** either add a moon-count primitive (or a derivation) to the core and list it
  under the planet description the feed exposes, or drop "moon count" from P-1 (and treat eclipse
  occurrence, which the core does produce at l.269, as the only moon-dependent surface).

### MINOR-4 (editorial, carried over) — run-side cell-count parameter still has no ID
- **TUI side:** D-2 cross-refs "(including the simulated cell count, C-12)" while C-12 is the
  *display* flag (`--grid-width/--grid-height`); C-12 says the count is "set by a separate run
  parameter," but C-1 only defines `--seed` and no flag is ever given for the cell count.
- **Core side:** correctly puts the cell count in the header as a run constant (l.1037–1038); no
  conflict, the core is fine.
- **Status:** unchanged since the recheck (`consistency-recheck.md` "Remaining issue"). Still
  present. Editorial only — give the run-side cell-count knob an ID (e.g. a `C-1a --cells`) and point
  D-2 at it instead of at the display flag C-12.

---

## Seam points verified ALIGNED

- **Per-cell map fields.** Every field M-1..M-9 render — surface phase (M-1/M-2), surface temperature
  (M-2, planet card), producer-biomass (M-3/M-4), population-vs-carrying-capacity (M-6), civ
  influence/territory (M-5/M-6), nomadic presence (M-7) — is named one-for-one in the core feed's
  per-cell map-field bullet (l.1051–1053: "surface phase and temperature, producer biomass,
  population against carrying capacity, civilization influence and territory, and nomadic presence"),
  at per-cell granularity on both sides, as the same stocks the engines own ("not recomputed").
- **Events/beats list.** TUI E-1/N-5 beats (founding/collapse, catastrophe, contact, war/peace,
  tech/capability unlock, science-lifecycle confirm/overturn/transmit/mythologize, culture/worldview
  drift, speciation/extinction, notable figures) map to the core feed event bullet (l.1054–1057)
  term-for-term — except the alliances/trade-routes gaps flagged above.
- **Tech-tier / cosmology+religion axes / archetypes / development "character" / names.** All declared
  renderer-side templated views over aggregates + after-the-fact naming on both sides — TUI N-9 (and
  S-1/S-2/P-3) ↔ core l.1043–1061 and Tools l.906–924 ("character … templated view over whichever
  subgraph the civilization actually discovered," "after the fact"). The TUI never claims these as
  kernel enumerals; the core never promises them as such. Aligned, including the "development
  character" term which both docs use.
- **Epoch classes / epoch clock.** Identical set and names on both sides:
  sterile-quiescent / biospheric / civilizational / catastrophe-active (TUI C-17 l.102–103 ↔ core
  l.126–127), with the same fast-forward-vs-fine-step semantics (TUI C-17 ↔ core l.1063–1068). No
  drift in name, set, or transition framing.
- **Notable figures.** TUI bounds the figures stream to the core's BOUNDED cast (E-1/N-5/N-9) ↔ core
  "single exception of the deliberately bounded notable-figures cast" (l.1045–1046, l.25, l.821–822).
  Same term, same bound. The core's "notable leaders" (l.884) is the same cast, not a second concept.
- **Header / determinism scope.** Both carry exactly seed + ALL versioned run constants (incl.
  simulated cell count + eval order/version) + version/build/platform fingerprint + keyframe index
  (TUI D-2/C-15/N-3/N-8 ↔ core l.1008–1013, l.1025–1031). Both scope reproduce-determinism per
  build/platform/version and call re-render deterministic-by-construction; neither overclaims
  cross-machine bit-identity (TUI G-7/preamble l.6–12 ↔ core l.155–165, l.1004–1007). No stronger
  claim on either side.
- **Run-determining vs display-only.** Line drawn in the same place: cell count = run constant in
  header; viewport/canvas size + pacing + color + glyph + unit = display-only (TUI G-7/C-12/D-3 ↔
  core l.1033–1041). The cell-count-vs-viewport-size distinction matches exactly.
- **Keyframes / replay / re-render.** TUI replay reads the header + keyframe index and re-renders
  without re-running (C-15/N-3, D-2) ↔ core periodic keyframes "so a viewer may jump to an age …
  without replaying the history" (l.1070–1074). Aligned, same reproduce-vs-re-render split.
- **Backpressure / drain / decoupling.** TUI sim-blocks-on-full-channel + drains on quit + record
  written at full speed independent of display (G-6, T-3, T-4, C-5, D-3) ↔ core "where a live channel
  backs up, the simulation paces or blocks against it rather than growing memory unboundedly, but the
  written record is always complete and canonical" (l.1076–1081). Aligned.
- **Pure-view / read-only feed.** TUI owns no sim logic, never writes back, NDJSON byte-identical
  whether watched/piped/narrated (G-1, D-1, D-3) ↔ core "strictly read-only, and no renderer may ever
  write back into the world" (l.1017–1023). Aligned.
- **Dangling refs.** No term cited across the seam that the other side doesn't use, EXCEPT the
  alliances / trade-routes / moon-count cases flagged above (TUI naming concepts the core doesn't
  establish). No reverse dangling: every core feed bullet is consumed by some telling.
