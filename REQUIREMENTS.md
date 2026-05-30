# Ages — Requirements

## Vision

Ages is a deterministic simulation of a single world across deep time: the birth of a
planet around its star, the slow turning of its interior, the chemistry of its air and
oceans, the gamble of life, and — rarely — the emergence of minds. It is meant to be run
and watched, not played. You set a world in motion and follow it through its ages, from a
sterile ball of rock to whatever it becomes: dead and frozen, dead and boiled, quietly
microbial forever, or, on rare occasions, home to something that looks up and wonders.

The simulation is **conceptual and qualitative at planetary scale**. It tells the story of
a whole world, not the lives within it. The goal is plausibility and range, not numerical
fidelity to any real planet. Above all, it must keep the *full range of outcomes reachable*:
most worlds should die or stay simple, and the spectacular cases — runaway greenhouses,
global glaciations, tide-locked worlds, exotic chemistries, alien kinds of intelligence —
must each occur at some honest rate rather than being smoothed away into an Earth-like
default.

## How it's modeled — scope & granularity

This is a **high-level aggregate simulation**. The unit of bookkeeping is the population,
the cohort, the group, the reservoir — never the individual. Organisms are modeled as
populations and cohorts; nothing in the system tracks a single creature's life. The one
exception is a small, **bounded set of "notable figures"** — a deliberately limited cast
that may be promoted to individual treatment for narrative color (a founder, a conqueror,
a discoverer). Everything else is statistics over groups.

Demography is **cohort-based**: a population is described by its age structure and the flows
between cohorts — births entering, survivors advancing, deaths leaving — rather than by any
list of members. Growth, aging, and mortality are properties of cohorts and of the
environment they sit in.

Space is a **grid of cells covering the planet's surface**. Each cell represents a real
area equal to the planet's total surface area divided by the number of cells; change the
planet's size and every cell's represented area changes with it. **Every spatial process is
expressed per cell** as area-based stocks held within a cell and as fluxes that move between
neighboring cells. Climate, geology, biology, populations, and territory are all carried this
way: temperature and volatiles and biomass and mineral wealth are stocks *per cell*; heat,
water, sediment, nutrients, organisms, and influence are *cell-to-cell fluxes*. There is no
spatial resolution finer than the cell, and no claim of detail below it. The grid is the
world's only geography.

## Conservation & contingency

The world is built on **conserved quantities tracked as named reservoirs**. Energy, mass,
volatiles, and the **solvent budget** (the planet's working fluid — water on an Earth-like
world, something else elsewhere) are each accounted as reservoirs with explicit fluxes
between them and explicit **terminal sinks** where they can leave the system for good. The
most important terminal sink is **atmospheric escape**: volatiles and solvent lost to space
do not come back. Conservation is a hard constraint — nothing is created or destroyed except
through a named source or sink, and a world can genuinely run out of what it needs.

The world's **load-bearing feedbacks are contingent, not guaranteed**. The climate
thermostat that buffers temperature, the magnetic dynamo that shields the atmosphere, and
**even the existence of life itself** are all stabilizing mechanisms that *may simply fail to
exist or may break*. The simulation must never assume any of them. A thermostat can be too
weak; a dynamo can shut down as the interior cools; life may never get started or may be
wiped out. Failure of a feedback is a normal, expected path, not an error state.

## The star and the world's place around it

A world begins with a star of a given type and mass, and a planet of a given size, mass,
and orbit. These choices must be **internally consistent**: gravity follows from mass and
size, the planet's heat and escape behavior follow from its gravity and its star, and a
star's luminosity, lifetime, and activity follow from its mass. You cannot independently
dial settings that contradict one another.

The star is not static. Its luminosity rises over its life, and its **activity and
high-energy (XUV) output scale with stellar type and age** — young and low-mass stars are
harsh, driving strong atmospheric escape, while quieter stars are gentler. The star's output
reaches the planet as **a per-cell, time-varying insolation flux**: this flux *is* the
handoff from astronomy to climate. Geometry, axial tilt, rotation, and orbit determine how
much energy each cell receives and how it varies through the day and the year.

The **habitable zone is not a hard gate**. It drifts outward as the star brightens, and
whether a particular world is habitable at a given moment is decided by the climate
thermostat and the world's own state, not by a binary in-or-out test. A world can be
nominally "in the zone" and dead, or marginal and alive.

For close-in worlds, **tide locking** is a real outcome. A tide-locked world must be modeled
as the distinct regimes it creates: a perpetually lit **substellar** region, a ring-like
**terminator**, and a dark, cold **antistellar** region, with the atmosphere and solvent
attempting to transport heat across them. Tidal interaction also feeds a **tidal-heating
dissipation pathway** that delivers heat into the interior — a heat source independent of the
star and the planet's own decay.

Observable sky phenomena are part of the world: a **diurnal cycle**, and **eclipses** where
orbits and moons allow them, exist as real, witnessable events.

## The interior and deep time

Beneath the surface, the planet runs down. Its **internal heat budget — radiogenic decay
plus primordial heat — declines over deep time**, and this decline is the **master driver**
of tectonics, volcanism, outgassing, and the magnetic dynamo. As the interior cools, all of
these weaken together.

The young planet undergoes **bulk differentiation**, separating into core, mantle, and crust
and setting up the reservoirs that later geology draws on. From the heat budget follows the
single most consequential geological fork: the **tectonic regime**. A world may run in a
**mobile-lid** regime, with plates recycling crust and volatiles, or fall into a
**stagnant-lid** regime, with a stagnant crust and little recycling. This fork is explicit and
**gates the climate thermostat and the resource cycles** — a stagnant-lid world cannot run the
same carbon-and-volatile recycling that buffers an Earth-like climate, and its resources move
very differently.

The dynamo lives or dies on the same interior heat. When it fades, the world loses its
magnetic shield and atmospheric escape accelerates — tying the deep interior directly to the
fate of the air.

## Climate, air, and ocean

Climate is the meeting point of insolation, atmosphere, solvent, and interior. The incoming
per-cell flux warms the surface; the atmosphere's composition sets the greenhouse; the
solvent moves heat around the grid and stores volatiles.

The **climate thermostat** is the central contingent feedback. Where geology supports it — a
mobile-lid world with a working volatile cycle — weathering and outgassing can buffer
temperature against the brightening star and keep the world's solvent liquid for a long time.
But the thermostat is only as strong as the geology beneath it, and it can be overwhelmed.
The two great failure modes must both be reachable at honest rates: a **runaway greenhouse**
that boils the solvent away (with the vapor then lost to escape), and a **global snowball**
that freezes it over. Habitable-zone drift, interior decline, and escape all push on this
balance.

Volatiles and solvent are conserved and can be permanently lost. A world can dry out, suffocate,
or freeze depending on how its reservoirs and sinks play out.

## Geology and resources

The surface is shaped by **erosion, weathering, and sediment transport**, modeled as
**conservative per-cell transport**: material removed from one cell is carried to and
deposited in others, never lost from the rock budget except through proper sinks. Over deep
time this redistributes the surface and drives the weathering side of the thermostat.

**Minerals and resources are held per cell**, distributed unevenly across the grid by the
world's geological history, and made available or locked away by the tectonic regime. The
resources a future biosphere or civilization can reach depend on where the geology put them.

Geology also acts in sudden, violent strokes. **Impacts and large igneous provinces (LIPs)**
are first-class geological agents: they reshape cells, alter the atmosphere, and impose
**catastrophe-biased selection** on whatever life exists — episodes that kill broadly and
favor the survivors of catastrophe rather than the fittest of calm times.

## Life

Life is **contingent and may never appear**. Its origin is gated by an **abiogenesis
precondition**: only when a world meets the necessary conditions does life have a chance to
begin, and even then it is never guaranteed. Many worlds stay sterile forever, and that is a
normal outcome.

The solvent is not assumed to be water. The simulation must support **non-water solvents**,
with the world's **geology and biochemistry gated by the chosen solvent** — a different
working fluid implies different chemistry, different temperatures of operation, and different
limits on what life can do. Water is one case among several, not the default.

Where life does take hold, it rests on a base of **primary production (gross primary
production)** — the conversion of an energy source into biomass — which feeds the rest of the
food web. Populations spread and persist according to **carrying capacity and dispersal
expressed in per-cell-area terms**: each cell can support only so much, and organisms move
between cells as fluxes.

Over the long run, life follows a **trajectory from microbes toward a focal species** —
the simulation begins with simple, broad microbial life and, on the rare worlds where it
happens, narrows toward the lineage that may eventually carry complexity and mind. Most
biospheres never get past the microbial stage.

## Senses and minds

When complexity does climb far enough, **minds may emerge — but rarely**. Intelligence is the
exception, not the trend.

Sensing is governed by a **general sense-modality rule**: a sense exists when there is a
**usable signal**, a **medium that carries it**, and a **receiver for which the cost is worth
the benefit**. Any modality — chemical, mechanical, electrical, thermal, visual — is allowed
or disallowed on these grounds for a given world and lineage, rather than assuming the
Earth-like set. In particular, the project's "**no sound**" stance means **no audio output**
as a feature of the simulation; it does **not** mean creatures cannot hear. Hearing, as a
sense modality, is permitted by the general rule like any other.

Minds, where they arise, come in **types** with distinct emergence criteria: **solitary**
minds, **hive** minds, and **diffuse** (distributed) minds. The world's biology, ecology, and
sensory situation decide which type, if any, can emerge — and all of them must be reachable,
not just the solitary, human-like case.

## Keep the full range reachable — the non-collapse requirement

The system **must not collapse toward an Earth-like default**. This is a primary requirement,
not a nicety. The intended **outcome distribution** is explicit:

- **Most worlds end up dead or simple** — sterile, frozen, boiled, or permanently microbial.
- **The extremes occur at real, non-negligible rates** — runaway greenhouses, snowball
  glaciations, tide-locked worlds, stagnant-lid worlds, alternative (non-water) biochemistries,
  and hive and diffuse minds must each show up across many runs.
- **Intelligence is rare**, and human-like solitary intelligence is only one of several rare
  endpoints.

Any tuning, feedback, or default that quietly funnels worlds toward a temperate, water-based,
solitary-minded, Earth-like result is a defect. The contingency of every load-bearing feedback
exists precisely to keep this distribution wide.

## Non-goals and constraints

- **No AI or LLM components.** The simulation contains no machine learning and no language
  models of any kind.
- **No network.** It runs entirely offline; no services, no remote calls.
- **Terminal-only.** The interface is the terminal. There is no GUI.
- **One planet, one species.** A run follows a single planet and, where life and a focal
  lineage emerge, a single species — not a galaxy or an ecosystem of civilizations.
- **Planetary / qualitative scale.** The simulation is conceptual at planetary scale, not a
  numerically precise model of any real body.
- **No sound as audio.** There is no audio output. (This is distinct from hearing as a sense,
  which is allowed; see Senses and minds.)
- **Determinism is foundational.** The same world and the same seed always produce the same
  history. Determinism is a load-bearing property of the whole system, not an option.
