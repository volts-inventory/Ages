# Astrogeology Review — Ages (iter-1)

## Summary

REQUIREMENTS.md is a deliberately formula-free concept document, and judged as
such it sets the right ambition: a geologically *alive* world (drifting crust,
volcanism, erosion, a long-term climate thermostat, a magnetic field that can
weaken and flip, and atmosphere that bleeds to space), with extreme-but-real end
states (Venus hothouse, snowball) explicitly kept reachable, and conservation
("nothing conserved appears from nowhere") named as a rule. That is a sound
qualitative-bar foundation. However, the geoscience is named only as a flat list
of *outcomes* with no statement of the *drivers* that produce or gate them, and
the document is entirely silent on the two shared modeling assumptions that this
review must enforce: the per-cell fixed-area grid and the aggregate/group-level
granularity. The most consequential omissions for a true run are: the planet's
internal heat budget and radiogenic decay (the master clock behind tectonics,
volcanism, outgassing, and the dynamo); the tectonic *regime* choice (mobile-lid
vs stagnant-lid) that determines whether the thermostat and resource cycles even
function; the volatile/mass budget that the carbonate-silicate thermostat and
atmospheric escape implicitly depend on; and any notion of how plates,
continents, erosion, and resources map onto discrete cells of fixed area. None
of these block the concept, but each must be added (at qualitative granularity)
before a design can be derived that yields qualitatively correct planets.
Recommendation: CHANGES_REQUESTED.

## Findings

### AG-1 — Internal heat budget and radiogenic decay are absent (P0)
**Issue.** The doc lists drifting crust, volcanism, the thermostat, and a flippable
magnetic field as outcomes, but never names the single driver that produces and
*ties together* all of them: the planet's internal heat budget — initial
accretion/differentiation heat plus radiogenic decay of long-lived isotopes —
declining over the multi-millennia-to-billion-year arc. Tectonic vigor,
volcanic/outgassing flux, and core dynamo strength are all functions of this
budget and its decline.
**Why it matters for a true run.** Without a heat budget that decays, the world
cannot behave qualitatively like a real planet over its life: volcanism would not
wane, tectonics would not slow, and the dynamo could not naturally weaken — the
geology would be a static backdrop rather than the "living physics that runs the
whole time" the doc promises. It also produces the realistic divergence between
small worlds (cool fast, go geologically dead, lose field and air — Mars-like) and
large worlds (stay hot and active — super-Earth-like).
**Suggested fix.** State that each world has an internal heat budget set at
generation from bulk mass/composition (radiogenic inventory) plus accretion heat,
and that this budget declines over time and drives tectonic vigor, global
volcanic/outgassing flux, and dynamo strength. At aggregate granularity this is a
small set of slowly-evolving global scalars; volcanic/outgassing flux and crust
production are then distributed across cells (per fixed-area cell) according to
tectonic setting, rather than tracked per individual volcano.

### AG-2 — Tectonic regime (mobile-lid vs stagnant-lid) is not a modeled fork (P0)
**Issue.** The doc says "drifting crust" as if mobile-lid plate tectonics is the
default. Real terrestrial planets occupy at least two regimes — mobile-lid (Earth)
and stagnant-lid (Mars, Venus, the Moon) — and the prompt explicitly requires that
stagnant-lid vs mobile-lid remain reachable.
**Why it matters for a true run.** The regime gates almost everything downstream:
the carbonate-silicate thermostat depends on continual crust recycling and
subduction to draw carbon back down; resource emplacement (ore-forming arcs,
hydrothermal systems) differs sharply by regime; outgassing style and atmosphere
evolution differ. If "drifting crust" is hardwired, Venus-like and Mars-like
worlds become unreachable, violating the accuracy bar, and the thermostat is
silently assumed to always exist.
**Suggested fix.** Make the tectonic regime an explicit generated property,
selected from heat budget, planet size/gravity, water/volatile content (water
lubricates subduction), and surface temperature. Allow regimes to *switch* over
time as the heat budget declines (active → stagnant). Spell out that the thermostat
and many resource processes are weakened or absent under stagnant-lid.

### AG-3 — Volatile / mass budget for the volatile cycle is not stated; conservation underspecified (P1)
**Issue.** The doc invokes the carbonate-silicate-style thermostat ("long-term
climate thermostat"), outgassing, atmospheric escape, and a generic "water" cycle,
and states a conservation principle in the abstract — but never says there is a
*tracked global volatile inventory* (the C/O/N/H-analog and the solvent) partitioned
among interior, crust/sediment, ocean, atmosphere, and space.
**Why it matters for a true run.** The thermostat is by construction a
conservation loop: CO2-analog is outgassed from the interior, drawn down into
carbonate sediment by silicate weathering, and returned by subduction/metamorphism.
If there is no shared, conserved volatile pool flowing between these reservoirs, the
thermostat cannot regulate, outgassing has nothing to draw from, and atmospheric
escape has no sink — the stated "nothing appears from nowhere" rule would be
violated in exactly the system most prone to it. Snowball recovery (volcanic CO2
build-up under ice) also depends on this loop being conservative.
**Suggested fix.** Declare an explicit conserved volatile budget per volatile
species with reservoirs {interior, crust+sediment, solvent/ocean, atmosphere,
escaped-to-space}. Fluxes between reservoirs (outgassing, weathering drawdown,
sedimentation/burial, subduction return, escape) must balance. At granularity:
interior/atmosphere/space reservoirs are global scalars; the crust/sediment and
ocean reservoirs are per-cell stocks summed to the global total, so weathering and
burial can vary by cell (wet/warm cells weather faster) while remaining globally
conservative.

### AG-4 — Carbonate–silicate thermostat described as guaranteed, not contingent (P1)
**Issue.** A "long-term climate thermostat" is listed as a flat feature of every
geologically alive world. In reality the silicate-weathering thermostat requires
silicate land exposed to a liquid solvent and an active outgassing/recycling source;
it is weak or inoperative on water-worlds with no exposed silicate, on stagnant-lid
worlds with little recycling, and outside the liquid-solvent window.
**Why it matters for a true run.** If the thermostat is unconditional, Venus-like
runaway and snowball lock-in become hard to reach (the thermostat would rescue them),
contradicting the explicit requirement that those extremes stay reachable. The
thermostat must be able to *fail* for the climate extremes to be genuine.
**Suggested fix.** Make thermostat strength an emergent function of exposed-silicate
land fraction (sum of land cells with weatherable substrate), solvent availability
and temperature window, and recycling/outgassing flux (AG-1/AG-2). When any factor
collapses, the thermostat weakens or fails, allowing runaway/snowball. For non-water
solvents, state whether an analogous weathering-drawdown chemistry exists or whether
those worlds simply lack a thermostat.

### AG-5 — Core dynamo / magnetic field has no stated generation mechanism or decay tie-in (P1)
**Issue.** The doc says the magnetic field "can weaken and flip" but never says what
generates it. A planetary dynamo requires a convecting electrically-conductive fluid
core, which depends on core size/composition, sufficient heat flow out of the core
(again the heat budget), and rotation.
**Why it matters for a true run.** Field strength gates atmospheric escape (AG-6),
which gates long-term air/volatile retention and thus habitability and climate.
Without a generation mechanism the field is decorative; in particular a world cannot
realistically *lose* its field as it cools (Mars scenario) and then suffer accelerated
escape. Flips ("can flip") should be stochastic excursions of an active dynamo, not a
scripted event, and they should cease once the dynamo dies.
**Suggested fix.** Derive dynamo state from core heat flow (from AG-1), core
size/conductivity, and rotation rate. Field strength is a slowly-varying global
scalar; reversals are deterministic-stochastic events drawn from the seeded RNG while
the dynamo is active; the field decays to zero when core convection stops, after which
escape (AG-6) increases. No per-cell representation needed (field is global), but its
effect feeds the per-cell atmosphere-loss/radiation environment.

### AG-6 — Atmospheric escape lacks drivers; conservation of "escaped" volatiles unclear (P1)
**Issue.** "Atmosphere can slowly bleed into space" is listed without drivers. Escape
rate depends on gravity (planet mass/radius), upper-atmosphere temperature/stellar
XUV (star type and age), molecular mass of the species (light gases go first), and
magnetic shielding (AG-5).
**Why it matters for a true run.** Escape is what makes small/low-gravity worlds and
worlds around active stars lose their air and water over time — a core qualitative
behavior. If it is a flat constant rate rather than driven by gravity + stellar
flux + field, you cannot reproduce the Mars-vs-Earth-vs-Venus divergence, and the
"genuinely alien but habitable" range narrows toward a default.
**Suggested fix.** Make escape flux a function of gravity, stellar XUV (coupled to the
star module's type/age and its moving habitable zone), magnetic field strength, and
per-gas molecular mass (preferential loss of light/H-bearing species, including the
solvent's components). The escaped reservoir is the terminal global sink in the AG-3
volatile budget — once gone it does not return, preserving conservation.

### AG-7 — Crust/continent formation and drift not mapped to the cell grid; no per-cell substrate state (P1)
**Issue.** The doc speaks of "land," "drifting crust," and "continents" purely
narratively. The shared assumption is a fixed-area cell grid, but the doc never says
how crust, oceanic vs continental substrate, elevation, or plate membership are
represented per cell, nor how drift moves material across cells while conserving area
and crustal mass.
**Why it matters for a true run.** Erosion, weathering (thermostat), sediment/soil,
resource emplacement, sea level / solvent coverage, and where life and civilizations
can settle all operate per cell and depend on each cell's substrate, elevation, and
tectonic setting. Without a per-cell crustal state and a conservative drift rule, the
geography is not lawful and downstream systems (climate, ecology, civ expansion) have
no consistent substrate.
**Suggested fix.** Give each cell a crustal/substrate state: crust type
(continental/oceanic-analog), elevation/bathymetry, plate membership, age, and
tectonic setting (rift/arc/passive/collision). Drift relocates plate membership and
remaps elevation/setting at plate boundaries across cells over time, conserving total
surface area (fixed) and total crustal mass (continental crust created at arcs,
recycled at subduction under mobile-lid; little recycling under stagnant-lid).
Continents are emergent contiguous clusters of continental-crust cells, not authored
shapes.

### AG-8 — Erosion, weathering, sediment, and soil not expressed as per-cell, conservative transport (P1)
**Issue.** "Erosion" is listed; "sediment/soil" is implied by the ecology/resource
needs but not modeled. There is no statement that eroded mass is *transported and
deposited* (conserved) rather than simply removed.
**Why it matters for a true run.** Soil and sediment underpin the biosphere's
productivity, nutrient cycling (the ecology's "matter cycles through the system"),
floodplain/delta fertility for early civilizations, and the carbonate sink of the
thermostat. Erosion that destroys mass instead of relocating it violates conservation
and starves the deposition side (no deltas, no sedimentary resources).
**Suggested fix.** Model erosion as per-cell removal driven by relief (elevation
gradient to neighbor cells), solvent flow/precipitation, and substrate erodibility,
with the removed mass transported downslope/downstream and deposited in lower cells
and ocean-margin cells — net zero across the grid plus what subducts. Soil is a
per-cell stock built from weathered rock + organic input and lost to erosion. Keep
this at cell-area granularity, not individual landforms.

### AG-9 — Mineral / element availability per cell is not addressed (P1)
**Issue.** Tools-and-progress depends on "what its world offers" (metals, fuels,
fissionables, mineral analogs), and the prompt flags per-cell resource availability,
but the doc never says resources are spatially distributed or tied to geologic
process.
**Why it matters for a true run.** The promised "no single ladder of progress" and
world-dependent tech foundations require that resources actually vary by world and by
location and arise from geology (e.g., ores at volcanic arcs/hydrothermal systems,
fuels from buried biomass in sedimentary basins, placer deposits from erosion). If
resources are uniform or hand-placed, civ trajectories collapse toward a default and
trade (which is driven by resource asymmetry) loses its basis.
**Suggested fix.** Assign each cell a resource/element endowment derived from its
geologic history: bulk planetary abundances set the available palette; tectonic/
volcanic/hydrothermal settings concentrate ores; sedimentary basins + buried biomass
yield fuel analogs; erosion redistributes placers downstream. Endowment is a per-cell
vector of stocks, consumed (not regenerated, except where geologically renewed) by
later civ extraction.

### AG-10 — Impacts and large igneous provinces named only as hazards, not as geological agents (P2)
**Issue.** Impacts and eruptions appear under "Upheaval" as things that kill life, but
not as geological/geochemical events: impacts excavate/redistribute crust, deliver and
strip volatiles, and reset cells; large igneous provinces resurface many cells, inject
CO2/SO2-analogs (perturbing the thermostat and climate), and create resource
provinces.
**Why it matters for a true run.** Real planetary histories are punctuated — flood-basalt
volatile pulses drive climate swings and mass extinctions; big impacts alter
atmospheres and add/remove volatiles. Treating them only as a mortality knob loses the
geosphere-climate-biosphere coupling that makes catastrophes *steer* the world (which
the doc wants for evolution).
**Suggested fix.** Route impacts and LIPs through the geology: they modify per-cell
crust/elevation/resource state over an affected cell-radius and inject/remove volatiles
from the AG-3 budget (perturbing the thermostat and climate), in addition to their
mortality effect. Frequency tied to system debris/age (impacts) and heat budget/plume
activity (LIPs); both seeded-deterministic.

### AG-11 — Differentiation, gravity, and bulk density relationships not made explicit (P2)
**Issue.** The doc says gravity follows from mass and size, which is correct, but does
not connect bulk mass/composition to internal differentiation (core/mantle/crust
fractions) — which sets core size (→ dynamo, AG-5), radiogenic inventory (→ heat
budget, AG-1), and available surface elements (→ resources, AG-9).
**Why it matters for a true run.** These bulk properties are the upstream root of most
findings above; if they aren't generated coherently, the derived geology can be
internally inconsistent (e.g., a high-density world with no core able to drive a
dynamo). Keeping them consistent is what makes the world "internally consistent —
everything fits together," as the doc demands.
**Suggested fix.** At generation, derive from seed: bulk mass, radius (→ gravity,
density), and composition, then differentiate into core/mantle/crust fractions that
feed the dynamo, heat budget, and surface element palette. These are one-time global
scalars; everything per-cell inherits from them.

### AG-12 — Non-water solvent worlds: geology of the "water cycle" left generic (P2)
**Issue.** The doc rightly allows ammonia/hydrocarbon/high-temperature chemistries and
a generic "water" stand-in, but the *geological* role of the solvent (erosion agent,
weathering agent, subduction lubricant, sediment transport, thermostat medium) is
described only in water terms.
**Why it matters for a true run.** A methane-solvent or ammonia-solvent world erodes,
weathers, and possibly recycles crust very differently (different densities, viscosities,
freezing points, dissolving power). If the geology silently assumes water behavior, those
alien worlds won't behave plausibly and will collapse toward an Earth default — the very
failure mode the doc warns against.
**Suggested fix.** Parameterize the solvent's geological behavior (liquid range, density,
erosive/dissolving power, whether it enables subduction-style recycling) so erosion (AG-8),
weathering/thermostat (AG-4), and the volatile cycle (AG-3) all key off the actual solvent.
State explicitly whether a given solvent supports a weathering thermostat at all.

## Cell-grid & aggregation notes

I evaluated REQUIREMENTS.md against the two shared modeling assumptions and found
that **the document does not mention either** — there is no statement of a
fixed-area cell grid nor of group/aggregate granularity anywhere in it. This is
the single largest framing gap from a geoscience standpoint, because every
geological process in scope is inherently spatial and must be expressed per cell.
Concretely, for a true run the design derived from this doc must establish:

- **Fixed-area cells.** Surface area = planet surface area / cell count; every
  per-area flux (volcanic resurfacing, outgassing, weathering drawdown, erosion,
  escape footprint) is computed per cell at that resolution. Total surface area is
  conserved even as plates drift (drift remaps membership, not area).
- **Plates/continents as cell sets.** A plate is a set of cells that move together;
  a continent is an emergent contiguous cluster of continental-crust cells. Drift
  is movement of plate membership and boundary type across cells, conserving total
  crustal mass under the active tectonic regime (AG-2/AG-7).
- **Conservative inter-cell transport.** Erosion/sediment (AG-8) and placer
  resources (AG-9) move mass between neighboring/downstream cells with net-zero
  loss except to defined sinks (subduction, escape, burial).
- **Global vs per-cell state split.** Heat budget, dynamo/field strength, escaped
  volatiles, and bulk planet properties are global scalars (AG-1, AG-5, AG-6,
  AG-11); crust/substrate, elevation, sediment/soil, resource endowment, tectonic
  setting, and weathering rate are per-cell stocks/states whose sums reconcile to
  the global volatile and crustal budgets (AG-3, AG-7).
- **Aggregate granularity respected.** Geology already lives above the individual
  level (no per-volcano, per-river, per-ore-body tracking is implied or needed);
  the only adjustment is to state that explicitly so the geosphere couples to the
  population/cohort-level biosphere and civ layers at matching, per-cell-area
  resolution.

None of these conflict with the concept; they are additions the doc must make for
the geoscience to be lawful and conservative on the grid.
