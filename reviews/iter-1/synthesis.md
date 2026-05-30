# Ages — Consolidated Findings Register (iter-1 synthesis)

Synthesis of three domain reviews (astrophysics, astrogeology, astrobiology) of
`REQUIREMENTS.md`. Findings are merged where experts raised the same underlying
issue, de-duplicated, mapped to the section(s) of `REQUIREMENTS.md` they touch,
and sorted by severity (P0 → P1 → P2). Severity of a merged finding is the
**highest** among its contributors.

Shared framing all findings respect: Ages is a **high-level aggregate**
simulation (groups/cohorts/populations, not individuals; only a bounded set of
"notable figures" are individual), on a **cell grid** where each cell = a real
area = (planet surface area) / (cell count). Determinism is sacred; the accuracy
bar is **qualitative / planetary-scale**.

---

## Cross-cutting themes

Four systemic gaps span all three domains. They are not individual findings so
much as the recurring root causes behind most of them, and the design derived
from this doc should resolve them globally rather than piecemeal.

### T1 — The cell-grid + aggregate framing is never stated (universal)
All three reviewers independently flag that `REQUIREMENTS.md` **never mentions**
the fixed-area cell grid, per-area quantities, or the population/cohort/
trait-frequency unit of simulation. The only adjacent line is "models notable
figures and populations, not every individual" (§ Deliberately not in scope),
which is consistent but insufficient. Because the prose is written in
scalar/global terms (astro: "starlight," "seasons") and organism-flavored terms
(bio: "a creature," "eyes," "how long it lives"), an implementer could wrongly
default to a single global lumped model **or** to per-individual tracking. Every
spatial process — insolation, escape, tidal heat, tectonics, erosion, resources,
carrying capacity, dispersal, abiogenesis, extinction — must be expressed
**per cell / per unit area**, and every biological process at **cohort / allele-
frequency** granularity.
Contributing IDs: AP-1, AP-3, AP-4, AP-7 (+ AP cell-grid notes); AG-7, AG-8,
AG-9 (+ AG cell-grid notes); AB-3, AB-9, AB-10 (+ AB cell-grid notes).

### T2 — Conservation of mass / energy / volatiles is named but not made enforceable
The doc states "nothing conserved should appear from nowhere or vanish into
nothing" but provides no bookkeeping unit, so the rule is unenforceable in
exactly the loops most prone to violating it: the volatile/thermostat cycle,
atmospheric escape, erosion/sediment transport, the food web's energy budget,
and the joint consistency of generated planetary parameters. Conservation must
be realized as tracked stocks per reservoir/cell with balancing fluxes and
defined terminal sinks.
Contributing IDs: AP-6; AG-3, AG-6, AG-8; AB-2, AB-9.

### T3 — Reachability of extremes must be preserved (no quiet collapse to an Earth default)
The doc promises extreme-but-real states stay reachable (Venus runaway, snowball,
Mars-like death, tide-locked, lifeless worlds, hive/diffuse minds, non-water
chemistries). Multiple reviewers warn that as written, hard gates and guaranteed
feedbacks would **block** those extremes and collapse worlds toward an Earth-like
default. The full promised range must remain reachable for a "true run."
Contributing IDs: AP-2; AG-2, AG-4, AG-12; AB-1, AB-4, AB-5, AB-6, AB-7.

### T4 — Feedbacks are stated as guarantees but must be contingent and able to fail
Three load-bearing feedbacks are listed as flat features of every world —
the long-term climate thermostat, the magnetic dynamo, and the existence of life
itself ("whatever the seed, something lives there"). Each is in reality
**contingent** on preconditions and must be allowed to be weak, absent, or to
fail; otherwise extremes (T3) become unreachable and physics is violated. This
theme is the mechanism behind much of T3.
Contributing IDs: AP-2; AG-1, AG-4, AG-5; AB-1.

---

## P0 findings

### C-P0-1 — Spatial/aggregate framing must be made explicit (cell grid + per-area + cohort granularity)
**Severity: P0** (highest of merged) · **Merges: AP-1, AP-3, AP-4, AP-7, AG-7,
AG-8, AG-9, AB-3, AB-9, AB-10** (the recurring T1 theme).
**Issue.** The document never states the fixed-area cell grid or the
population/cohort unit of simulation. Every driver it names is written as a
scalar (insolation, stellar storms, tidal heat) or in organism terms (carrying
capacity, age structure, dispersal), with no indication it must be resolved per
cell / per unit area, or at cohort/trait-frequency granularity.
**Why it matters for a true run.** Without the framing, the engine can default
to either a single global number or per-individual tracking. The most
load-bearing case is **insolation (AP-1)**: it is the master climate input and is
intrinsically spatial — flux per cell = (L/4πd²)·cos(θ)·(1−A), varying with
latitude, axial tilt, orbital/seasonal phase, and diurnal phase. Without the
cos(θ) geometry and 4πd² falloff per cell there are no equator-to-pole gradients,
ice caps, seasons, circulation drivers, or tide-locked day/night dichotomy — and
every promised climate (snowball, hothouse, desert, tide-locked) collapses.
The same per-area requirement governs stellar XUV/escape footprint (AP-4),
tidal heating as an internal heat flux (AP-7), tide-locked substellar/terminator
geometry (AP-3), crust/substrate and conservative drift (AG-7), erosion/sediment
transport (AG-8), per-cell resource endowment (AG-9), area-scaled carrying
capacity and dispersal flux (AB-3), per-cell nutrient/biomass stocks (AB-9), and
age/stage cohorts (AB-10). If quantities are not area-normalized, grid resolution
would change qualitative outcomes for a given seed — breaking both realism and
the intent of determinism.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — the entire physical and
  biological bullet lists.
- "## The world"
- "## The life"
- "## Deliberately not in scope" — "It models notable figures and populations,
  not every individual." (the one adjacent statement; needs the grid + cohort
  framing added alongside it)
- "## Easy to get wrong (worth deciding early)" — "Keep the full range
  reachable." and "Guard the determinism."

### C-P0-2 — Internal heat budget + radiogenic decay: the missing master driver of all geology
**Severity: P0** · **Merges: AG-1.**
**Issue.** The doc lists drifting crust, volcanism, the thermostat, and a
flippable magnetic field as outcomes, but never names the single driver that
produces and ties them together: the planet's internal heat budget (accretion/
differentiation heat + radiogenic decay of long-lived isotopes) declining over
the run's multi-Gyr arc.
**Why it matters for a true run.** Without a decaying heat budget the world is a
static backdrop, not the "living physics that runs the whole time": volcanism
never wanes, tectonics never slows, the dynamo cannot naturally weaken, and the
realistic small-world (Mars-like, cools fast, dies) vs large-world (stays active)
divergence is unreachable. This budget is the upstream root of T4: it gates
whether the thermostat, dynamo, and outgassing function at all.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "A world is geologically
  alive: drifting crust, volcanism, erosion, a long-term climate thermostat, a
  magnetic field that can weaken and flip..."
- "## The world" — "it has a living physics that runs the whole time."

### C-P0-3 — Tectonic regime (mobile-lid vs stagnant-lid) must be an explicit, switchable fork
**Severity: P0** · **Merges: AG-2.**
**Issue.** "Drifting crust" is stated as if mobile-lid plate tectonics is the
default. Real terrestrial planets occupy at least two regimes — mobile-lid
(Earth) and stagnant-lid (Mars, Venus, Moon) — and the regime gates the
thermostat (needs subduction to recycle carbon), resource emplacement, and
outgassing style.
**Why it matters for a true run.** If "drifting crust" is hardwired, Venus-like
and Mars-like worlds become unreachable (violating T3), and the thermostat is
silently assumed to always exist (T4). The regime should be generated from heat
budget, size/gravity, volatile content, and temperature, and should be able to
**switch** over time (active → stagnant) as the heat budget declines.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "drifting crust... a
  long-term climate thermostat."
- "## Easy to get wrong (worth deciding early)" — "Keep the full range
  reachable."

---

## P1 findings

### C-P1-1 — Conserved volatile / mass / energy budgets must be tracked with balancing fluxes and terminal sinks
**Severity: P1** · **Merges: AG-3, AG-6, AG-8, AB-2, AB-9, AP-6** (the T2 theme).
**Issue.** The conservation principle is stated abstractly with no bookkeeping
unit. The systems that depend on it are unspecified: the volatile inventory
behind the thermostat/outgassing/escape (AG-3), atmospheric escape's drivers and
sink (AG-6), erosion as transport-and-deposition rather than destruction (AG-8),
the food web's gross-primary-production energy base (AB-2), per-cell nutrient/
biomass stocks (AB-9), and the joint consistency of generated stellar/planetary
parameters (AP-6).
**Why it matters for a true run.** Conservation is only enforceable as tracked
stocks with balancing flows. The thermostat is itself a conservation loop
(CO2-analog outgassed → drawn down into carbonate sediment by weathering →
returned by subduction); with no shared conserved pool it cannot regulate and
escape has no sink. A food web with no defined per-cell GPP can manufacture
energy from nothing, so ~10%/level trophic attenuation and carrying capacity
become meaningless. Erosion that destroys mass starves deposition (no deltas, no
placer/sedimentary resources). And independently-sampled stellar/planet
parameters can yield an orbit, gravity, and irradiation that contradict each
other. Define: conserved volatile reservoirs {interior, crust+sediment, ocean/
solvent, atmosphere, escaped-to-space} with balanced fluxes; escape as the
terminal global sink (gravity + XUV + field + per-gas mass driven); erosion as
net-zero downslope transport; per-cell GPP as the energy base with ~10% transfer;
and a generation order where stellar mass → L, T_eff, R, lifetime; distance +
mass → period (Kepler); distance + L → baseline flux; planet mass + radius →
gravity/escape velocity.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "Nothing conserved should
  appear from nowhere or vanish into nothing"; "a long-term climate thermostat...
  an atmosphere that can slowly bleed into space"; "erosion"; "energy thins as it
  climbs the food chain... matter cycles through the system"; "gravity follows
  from a world's mass and size."

### C-P1-2 — Climate feedbacks (thermostat, dynamo) are stated as guarantees but must be contingent and able to fail
**Severity: P1** · **Merges: AG-4, AG-5, AP-2** (the T4 theme; ties to T3).
**Issue.** The long-term thermostat and the magnetic field are listed as flat
features of every world. In reality the silicate-weathering thermostat requires
exposed silicate land, a liquid solvent in its window, and active recycling/
outgassing (AG-4); a dynamo requires a convecting conductive core with sufficient
heat flow and rotation (AG-5). Separately, "the HZ moves as the star ages" must
be reconciled with the thermostat and with the requirement that runaway/snowball
stay reachable (AP-2).
**Why it matters for a true run.** If the thermostat is unconditional it would
rescue every world from runaway/snowball, making those promised extremes
unreachable (T3) — the thermostat must be able to **fail**. If the dynamo has no
generation mechanism it cannot weaken/die as a world cools (Mars), so accelerated
escape never follows. And if the habitable zone is treated as a binary on/off
gate, the thermostat has nothing to do and extremes are forbidden; the HZ is a
guideline boundary, not a physical law. Treatment: thermostat strength emergent
from exposed-silicate fraction + solvent window + recycling flux; dynamo state
from core heat flow (C-P0-2) + core size/conductivity + rotation, with reversals
as seeded-stochastic excursions while active and decay to zero when convection
stops; HZ drift expressed as a slowly rising L feeding per-cell flux (C-P0-1),
with actual climate decided by per-cell energy balance + greenhouse + albedo +
thermostat.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "a long-term climate
  thermostat, a magnetic field that can weaken and flip"; "A star's type sets...
  where its habitable zone falls; that zone moves as the star ages"; "Extreme but
  real outcomes — a runaway hothouse like Venus, a frozen snowball — should be
  reachable, not blocked."
- "## Easy to get wrong (worth deciding early)" — "Keep the full range
  reachable."

### C-P1-3 — Stellar activity / XUV / escape must scale with stellar type and age
**Severity: P1** · **Merges: AP-4** (couples to AG-6 under C-P1-1).
**Issue.** "Stellar storms" and an atmosphere that "can slowly bleed into space"
are named, but with no link between the kind of star and the severity of space
weather and escape.
**Why it matters for a true run.** Low-mass M dwarfs — the most common HZ hosts
and a natural seed outcome — are far more active relative to luminosity, have
close-in HZs, stay XUV-bright for hundreds of Myr, and can strip HZ-planet
atmospheres; Sun-like and earlier stars are quiescent. Without this coupling an
M-dwarf world is either unrealistically Earth-like or unrealistically dead, and
the escape channel correlates with nothing physical (collapsing the range, T3).
Make flare/XUV/wind intensity a function of stellar mass/type and age, delivered
as incident energetic flux per unit area, modulated per cell by the magnetic
field and atmospheric column, and feeding escape (which also scales with gravity).
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "a magnetic field that can
  weaken and flip, and an atmosphere that can slowly bleed into space"; "A star's
  type sets how bright it is, how long it lives, and where its habitable zone
  falls."

### C-P1-4 — Tide-locked worlds need explicit substellar / terminator / night-side treatment on the grid
**Severity: P1** · **Merges: AP-3.**
**Issue.** Tide-locked worlds are promised, but 1:1 locking has specific
consequences that only make sense on the cell grid: a permanent substellar point
(peak flux), a permanent night side (radiative cooling, possible atmospheric
collapse / volatile cold-trapping), and a habitable terminator ring. Spin-orbit
resonances other than 1:1 (e.g., 3:2 like Mercury) for eccentric orbits give a
slow day rather than a fixed face.
**Why it matters for a true run.** If the illumination model does not fix the
substellar longitude in cell coordinates for a locked world, the eyeball-Earth
climate, night-side cold trap, and terminator-habitability story are all lost.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "tides, tidal locking,
  tidal heating from moons."
- "## The world" — "tide-locked" among the world types that must be reachable.

### C-P1-5 — Abiogenesis preconditions: life must be gated, not guaranteed
**Severity: P1** · **Merges: AB-1** (the T4/T3 theme for biology).
**Issue.** The doc promises every world is "genuinely habitable" and "whatever
the seed, something lives there," but never states the preconditions for life to
**arise**: a liquid solvent in range over a sustained area, a sustained
free-energy gradient, and CHON-equivalent building blocks. A molten or
frozen-through world should yield no life, not life-by-fiat.
**Why it matters for a true run.** Forcing life onto a world with no solvent
window or energy gradient is the biggest astrobiology realism break and makes the
"grounded, not gamey" promise false. Add a per-cell abiogenesis gate (solvent
liquid in its window + energy gradient above a per-area threshold + building
blocks); life seeds only in qualifying cells and disperses from there. Reframe
the promise: the generator **biases** seeds toward habitable worlds, but
lifeless outcomes are reachable and yield a lifeless record.
**Touches:**
- "## What makes it interesting" — "Every world is genuinely alien, and genuinely
  habitable... Whatever the seed, *something* lives there."
- "## Grounded in real science (the accuracy bar)" — "Life's chemistry fits its
  world... each viable only in its own temperature and solvent window."
- "## Easy to get wrong (worth deciding early)" — "Keep the full range
  reachable."

### C-P1-6 — Microbe-to-focal-intelligent-species macro-trajectory is unspecified
**Severity: P1** · **Merges: AB-4.**
**Issue.** The doc jumps from "grows life suited to that planet" to "one species
per story" with an intelligent focal species, but never specifies the path:
origin of complexity/multicellularity (or its alien equivalent), lineage
branching, and selection of one lineage as focal.
**Why it matters for a true run.** Intelligence needs a plausible chain (energy
surplus → complex organization → nervous-system-equivalent → encephalization
under selection). Skipping it risks a default intelligent biped regardless of
world (collapsing the range, T3). Require, at population/lineage level: a
complexity transition gated by energy surplus + suitable medium; diversification
as branching populations with trait-frequency divergence under cell-cluster
isolation; and a focal-lineage selection rule based on emergent traits
(information integration, sociality, manipulator capability), not a fixed body
plan. Microbial horizontal gene transfer = cross-population allele-frequency
exchange, tapering as complexity rises.
**Touches:**
- "## The life" — "A species grows to fit the world it's given... Life can evolve
  over the ages."
- "## Grounded in real science (the accuracy bar)" — "Life evolves the way life
  evolves: heritable variation, selection... the branching of new species, and
  gene-swapping among microbes."
- "## The world" — "There is one planet and one species per story."

### C-P1-7 — Mind-type emergence (solitary / hive / diffuse) has no selection criteria
**Severity: P1** · **Merges: AB-5.**
**Issue.** "Solitary minds, hive minds, even diffuse colony-intelligences" are
promised and must stay reachable (T3), but the doc gives no environmental/
ecological criteria for which type emerges.
**Why it matters for a true run.** Without explicit drivers the engine defaults
to a single-brain solitary mind (the Earth-familiar case), and mind type
propagates into senses, society, and science — high leverage. Specify group-level
drivers (resource patchiness/predation favoring coloniality; communication-medium
bandwidth/density favoring hive/diffuse cognition; reproductive/kin structure
shaping sociality), and encode mind type as a group-level attribute of the
population/cohort — which the aggregate framing makes natural (a diffuse
intelligence is inherently population-level).
**Touches:**
- "## The life" — "The species can take many forms — solitary minds, hive minds,
  even diffuse colony-intelligences — and the kind of mind it has colors
  everything that follows."

### C-P1-8 — Crust / continent state and conservative drift on the cell grid
**Severity: P1** · **Merges: AG-7** (the spatial-substrate half of T1; pairs with
C-P0-1).
**Issue.** "Land," "drifting crust," and "continents" are purely narrative. The
doc never says how crust type, elevation/bathymetry, plate membership, age, or
tectonic setting are represented per cell, nor how drift moves material while
conserving area and crustal mass.
**Why it matters for a true run.** Erosion, weathering, sediment, resources, sea
level, and where life/civilizations settle all operate per cell and depend on
each cell's substrate, elevation, and tectonic setting. Without a per-cell
crustal state and a conservative drift rule the geography is not lawful and
downstream systems have no consistent substrate. Give each cell a crustal state
(type, elevation, plate membership, age, setting); drift remaps membership and
boundary type across cells, conserving total area (fixed) and crustal mass
(created at arcs, recycled at subduction under mobile-lid). Continents are
emergent contiguous clusters, not authored shapes.
**Touches:**
- "## The world" — "its land... its place in its solar system... it should be
  able to be almost anything."
- "## Grounded in real science (the accuracy bar)" — "drifting crust."

### C-P1-9 — Erosion / weathering / sediment / soil as per-cell conservative transport
**Severity: P1** · **Merges: AG-8** (mass-conservation half of T2; pairs with
C-P1-1).
**Issue.** "Erosion" is listed; sediment and soil are implied by ecology/resource
needs but not modeled, and there is no statement that eroded mass is transported
and deposited (conserved) rather than destroyed.
**Why it matters for a true run.** Soil/sediment underpin biosphere productivity,
nutrient cycling, floodplain/delta fertility for early civilizations, and the
thermostat's carbonate sink. Erosion that destroys mass violates conservation and
starves deposition. Model erosion as per-cell removal driven by relief, solvent
flow, and erodibility, with removed mass transported downslope/downstream and
deposited in lower/ocean-margin cells (net zero plus what subducts). Soil is a
per-cell stock built from weathered rock + organic input.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "erosion"; "matter cycles
  through the system"; "Nothing conserved should appear from nowhere."

### C-P1-10 — Per-cell mineral / element / resource endowment tied to geologic process
**Severity: P1** · **Merges: AG-9** (spatial-resource half of T1; pairs with
C-P0-1).
**Issue.** Tools-and-progress depends on "what its world offers," but the doc
never says resources are spatially distributed or tied to geology.
**Why it matters for a true run.** "No single ladder of progress" and
world-dependent tech foundations require resources to vary by world and location
and to arise from geology (ores at volcanic arcs/hydrothermal systems, fuels from
buried biomass in sedimentary basins, placers from erosion). Uniform or
hand-placed resources collapse civ trajectories toward a default and remove the
basis for trade (driven by resource asymmetry). Assign each cell a resource
endowment derived from its geologic history; endowment is a per-cell vector of
stocks, consumed (not regenerated except where geologically renewed) by
extraction.
**Touches:**
- "## Tools and the shape of progress" — "Technology grows out of what a
  civilization understands, what its body can build, and what its world offers...
  no single ladder of progress."
- "## The civilizations" — "trade in peace and war when pushed."

### C-P1-11 — Primary energy source / GPP must be named as the root of every food web
**Severity: P1** · **Merges: AB-2** (energy half of T2; pairs with C-P1-1).
**Issue.** Trophic attenuation, predators/prey, keystones, and matter cycling are
asserted, but the doc never requires a defined primary producer / energy-capture
mechanism (photoautotrophy, chemoautotrophy, thermosynthesis, radiolysis) per
environment.
**Why it matters for a true run.** ~10%/level attenuation is only meaningful
relative to a fixed gross primary production. Without per-cell GPP set by the
actual energy source, carrying capacity and boom/bust cannot be computed and the
web manufactures energy from nothing. A sunless ocean world (correctly noted in
the doc) must route base production through chemoautotrophy, not light. Require
each cell to carry a GPP density derived from its dominant energy source; all
higher levels draw from it at ~10% efficiency. State that primary-producer type
is environment-selected, not defaulted to photosynthesis.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "energy thins as it climbs
  the food chain... keystone species matter, and matter cycles through the
  system."
- "## The life" — "A creature of a sunless ocean world won't have eyes."

---

## P2 findings

### C-P2-1 — Eclipses and the diurnal cycle missing as explicit, observable celestial phenomena
**Severity: P2** · **Merges: AP-5.**
**Issue.** The science loop depends on what a civilization can perceive (e.g.,
cyclical phenomena enabling wave concepts), yet eclipses, lunar phases, and the
day/night cycle are never named as the regular celestial events real
civilizations build astronomy, calendars, and physics on.
**Why it matters for a true run.** The sky must furnish observable, predictable
periodicities; their presence/absence (a tide-locked world has no day/night sky
motion; a moonless world has no eclipses) should gate what astronomy is
discoverable. Generate these as derived quantities from orbital/rotational state,
available to the perception layer at group/civilization level.
**Touches:**
- "## The science" — "what a civilization *can* discover is bounded by what it
  can perceive."
- "## What makes it interesting" — "A species that never sees anything cyclical
  can't even conceive of a wave."

### C-P2-2 — Bulk differentiation (core/mantle/crust) feeding gravity, dynamo, heat, and resources
**Severity: P2** · **Merges: AG-11, AP-6** (generation-consistency, shares root
with C-P1-1).
**Issue.** Gravity from mass and size is correct, but the doc does not connect
bulk mass/composition to internal differentiation (core/mantle/crust fractions),
which sets core size (→ dynamo), radiogenic inventory (→ heat budget), and
surface element palette (→ resources). AP-6 makes the parallel point for the
stellar/orbital side.
**Why it matters for a true run.** These bulk properties are the upstream root of
most geology findings; if not generated coherently the derived world is
internally inconsistent (e.g., a high-density world with no core to drive a
dynamo), contradicting "internally consistent — everything fits together." Derive
from seed: bulk mass, radius (→ gravity, density), composition, then differentiate
into core/mantle/crust fractions feeding the dynamo, heat budget, and element
palette. One-time global scalars from which per-cell state inherits.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "gravity follows from a
  world's mass and size."
- "## The world" — "The planet should feel internally consistent — everything
  fits together."

### C-P2-3 — Tidal heating from moons needs a dissipation pathway, not just a mention
**Severity: P2** · **Merges: AP-7.**
**Issue.** "Tidal heating from moons" is listed without the variables it depends
on: it rises steeply with orbital eccentricity, inverse distance, and moon mass
(Io-like volcanism driven by resonance-forced eccentricity).
**Why it matters for a true run.** A moon system should be able to produce a
volcanically hyperactive world (extra internal heat) or nothing, depending on
configuration — and that heat is a planet-wide internal source distinct from
insolation that the geology/thermostat must see. Make tidal heating a function of
moon mass, eccentricity, and distance, delivered as an internal heat flux per
unit area feeding volcanism and the heat budget (C-P0-2), not the
top-of-atmosphere flux.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "tidal heating from moons."

### C-P2-4 — Impacts and large igneous provinces are geological agents, not just mortality knobs
**Severity: P2** · **Merges: AG-10, AB-8.**
**Issue.** Impacts and eruptions appear under "Upheaval" only as things that kill
life. Geologically, impacts excavate/redistribute crust and deliver/strip
volatiles; large igneous provinces resurface cells and inject CO2/SO2-analogs
(perturbing thermostat and climate). Biologically (AB-8), catastrophe-biased
selection is asserted but the mechanism — differential survival by trait
frequency across cells, then radiation into emptied niches — is unspecified and
described in civ-preparedness rather than population terms.
**Why it matters for a true run.** Real planetary histories are punctuated;
flood-basalt volatile pulses drive climate swings and mass extinctions. Treating
upheavals only as a mortality knob loses the geosphere-climate-biosphere coupling
that makes catastrophes **steer** the world (which the doc wants for evolution).
Route impacts/LIPs through geology (modify per-cell crust/elevation/resources,
inject/remove volatiles from the budget) and model extinction as per-cell
mortality fields interacting with population trait frequencies, with post-event
radiation via raised K in emptied cells. Frequency seeded-deterministic.
**Touches:**
- "## Upheaval" — "The world throws disasters at its life — eruptions, plagues,
  impacts, stellar storms, ice ages... Catastrophes don't just kill; they steer
  evolution, biasing which traits carry forward."

### C-P2-5 — Non-water solvents: geology and biochemistry must key off the actual solvent, not assume water
**Severity: P2** · **Merges: AG-12, AB-7.**
**Issue.** The doc allows ammonia/hydrocarbon/high-temperature chemistries and a
generic "water" stand-in, but the **geological** role of the solvent (erosion,
weathering, subduction lubricant, sediment transport, thermostat medium) is
described only in water terms (AG-12), and biochemistry selection is not gated to
ensure the chosen chemistry's window overlaps the planet's realized conditions
and that the solvent is actually liquid there (AB-7).
**Why it matters for a true run.** A methane- or ammonia-solvent world erodes,
weathers, and recycles crust differently (density, viscosity, freezing point,
dissolving power); silent water-behavior assumptions collapse alien worlds toward
an Earth default (T3). And choosing biochemistry without checking overlap yields
water-life on a 600 K world. Parameterize the solvent's geological behavior
(liquid range, density, erosive/dissolving power, recycling support) so erosion,
weathering/thermostat, and the volatile cycle key off it; state explicitly
whether a given solvent supports a weathering thermostat at all. Condition
biochemistry selection on the planet's realized environment.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "Chemistry is tied to the
  world's actual makeup — what its 'water' is..."; "water-based life, but also
  credible alternatives (ammonia, hydrocarbon, high-temperature chemistries),
  each viable only in its own temperature and solvent window."
- "## The world" — "its atmosphere and oceans (or whatever stands in for
  oceans)."

### C-P2-6 — Sense-modality rule needs the general "usable signal + medium + receiver cost/benefit" form
**Severity: P2** · **Merges: AB-6.**
**Issue.** The light/sound examples state the right principle but enumerated by
Earth case; other modalities (chemo-, electro-, thermo-, mechano-,
magnetoreception) and alien light/medium regimes need the general rule. Also, the
"No sound" scope line refers to the program's audio output, not biological
hearing, and should be clarified so the engine doesn't wrongly disable acoustic
sensing.
**Why it matters for a true run.** An example-based rule invites an eyes-and-ears
default; sunless, opaque, or exotic-atmosphere worlds need whichever modalities
have a usable carrier in that cell's medium. Gate each modality on (a) an
informative signal existing, (b) the local medium carrying it, (c) receiver cost
repaid by fitness benefit — applied per environment/cell-type.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "you only get eyes where
  there's light to see by, sound where there's a medium to carry it."
- "## The life" — "A creature of a sunless ocean world won't have eyes."
- "## Deliberately not in scope" — "No sound." (clarify: program audio, not the
  biological hearing modality)

### C-P2-7 — Demography must be represented as age/stage cohorts, not lumped numbers
**Severity: P2** · **Merges: AB-10** (cohort half of T1; pairs with C-P0-1).
**Issue.** "Age structure, reproductive strategies," "how long it lives, how it
reproduces" are listed, but with individuals out of scope the doc should make
clear these live as cohort/age-class distributions, not tracked organisms.
**Why it matters for a true run.** r- vs K-strategy behavior, generation time,
and boom/bust all depend on age-structured cohorts; without them the population
model is a single lumped number and loses the promised demographic realism.
Represent each population as age/stage cohorts within a cell, with stage-specific
survival and fecundity set by strategy and environment; carrying capacity and
scarcity act on cohort survival/recruitment. Fully consistent with the
no-individual assumption.
**Touches:**
- "## Grounded in real science (the accuracy bar)" — "Populations behave like
  real populations: age structure, reproductive strategies, carrying capacity,
  boom and bust under scarcity."
- "## The life" — "how long it lives, how it reproduces."
- "## Deliberately not in scope" — "It models notable figures and populations,
  not every individual."

---

## Appendix — merge map (every original ID accounted for)

| Consolidated | Severity | Original IDs |
|---|---|---|
| C-P0-1 | P0 | AP-1, AP-3, AP-4, AP-7, AG-7, AG-8, AG-9, AB-3, AB-9, AB-10 (framing aspect) |
| C-P0-2 | P0 | AG-1 |
| C-P0-3 | P0 | AG-2 |
| C-P1-1 | P1 | AG-3, AG-6, AG-8, AB-2, AB-9, AP-6 |
| C-P1-2 | P1 | AG-4, AG-5, AP-2 |
| C-P1-3 | P1 | AP-4 |
| C-P1-4 | P1 | AP-3 |
| C-P1-5 | P1 | AB-1 |
| C-P1-6 | P1 | AB-4 |
| C-P1-7 | P1 | AB-5 |
| C-P1-8 | P1 | AG-7 |
| C-P1-9 | P1 | AG-8 |
| C-P1-10 | P1 | AG-9 |
| C-P1-11 | P1 | AB-2 |
| C-P2-1 | P2 | AP-5 |
| C-P2-2 | P2 | AG-11, AP-6 |
| C-P2-3 | P2 | AP-7 |
| C-P2-4 | P2 | AG-10, AB-8 |
| C-P2-5 | P2 | AG-12, AB-7 |
| C-P2-6 | P2 | AB-6 |
| C-P2-7 | P2 | AB-10 |

Note: several IDs (AP-3, AP-4, AP-6, AP-7, AG-7, AG-8, AG-9, AB-2, AB-9, AB-10)
appear in more than one consolidated finding — once under the systemic framing/
conservation finding (C-P0-1 / C-P1-1) and once under their domain-specific
mechanism finding — because each carries both a cross-cutting aspect and a
distinct concrete requirement. All 7 AP, 12 AG, and 10 AB original findings are
represented.
