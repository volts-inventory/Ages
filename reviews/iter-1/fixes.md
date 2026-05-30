# Ages — Iteration 1 Fix Proposals

**Role:** Fix-proposal agent. For every theme (T1–T4) and consolidated finding (C-P0-*, C-P1-*, C-P2-*) in `reviews/iter-1/synthesis.md`, this document proposes a concrete, conceptual-level fix the next agent will weave into a full rewrite of `REQUIREMENTS.md`.

**Inputs read:** `reviews/iter-1/synthesis.md`, `REQUIREMENTS.md`, the three domain reviews.

**Date:** 2026-05-30

---

## Shared framing every fix honors

- **Aggregate, not individual.** Units of simulation are groups / cohorts / populations and reservoirs. Individuals exist only as a bounded set of "notable figures."
- **Cell grid.** Each cell = a real area = (planet surface area) / (cell count). Every spatial process is a per-cell, per-area flux or stock; transport is cell-to-cell.
- **Determinism is sacred; accuracy bar is qualitative/planetary-scale.** The doc stays conceptual — no formulas, data structures, or mechanics — describing WHAT must be true and modeled.
- **Reachability of extremes preserved** (runaway, snowball, Mars-like death, tidal lock, stagnant lid, alternative biochemistries, hive/diffuse minds, lifeless worlds).
- **Load-bearing feedbacks are contingent** (thermostat, dynamo, existence of life): able to weaken, fail, or never form — never guaranteed.

The doc currently has **no section stating the modeling framing**. Several fixes below depend on a new early section to hold it.

---

## Recommended NEW sections (summary)

The rewrite should add these (titles proposed; rewriter may renumber):

1. **"How it's modeled — scope & granularity"** — early, before "## The world." Holds T1 / C-P0-1, the cohort rule (C-P2-7), and the bounded notable-figures exception. Defines vocabulary: cell, cohort, reservoir, stock, flux, notable figure.
2. **"Conservation & contingency"** — a cross-cutting principles section. Holds T2 (conservation as tracked stocks/fluxes/sinks) and T4 (load-bearing feedbacks must be able to fail). Anchors C-P1-1 and C-P1-2.
3. **"The internal world (interior & deep time)"** — holds C-P0-2 (heat budget) and C-P2-2 (differentiation); the multi-Gyr declining-heat spine geology hangs from. (May instead be folded into an expanded "## The world.")

All other findings extend existing sections (mainly "## Grounded in real science," "## The world," "## The life," "## Upheaval," "## Tools and the shape of progress," "## The science," "## Deliberately not in scope," "## Easy to get wrong").

---

# Cross-cutting themes

## T1 — The cell-grid + aggregate framing is never stated

**Restatement:** The doc never states the fixed-area cell grid, per-area quantities, or the cohort/trait-frequency unit; prose reads scalar/global or organism-flavored.

**FIX — the doc should now say:** Add an early framing section establishing, in plain conceptual language:
- The planet's surface is a fixed grid of **cells**, each a **real equal area** = surface area / cell count. Cell size is a chosen resolution, not a physical scale.
- All surface processes are expressed **per cell / per unit area** — stocks held in a cell, fluxes crossing its boundaries — so outcomes for a given seed do **not** change qualitatively if resolution changes.
- The simulation is **aggregate**: it tracks **cohorts / populations and reservoirs** as distributions (counts, biomass, trait/allele frequencies), never individual organisms or particles.
- **Transport** (heat, volatiles, solvent, nutrients, migrating cohorts) moves **cell-to-cell between neighbours**, never globally/instantly.
- The **only** exception to aggregation is a **bounded** set of "notable figures" (see C-P2-7's companion, the notable-figures clause) — a narrative overlay, not a parallel per-individual simulation.

**WHERE:** NEW section "How it's modeled — scope & granularity," before "## The world." Promote the existing "models notable figures and populations" line (under "Deliberately not in scope") into a cross-reference to it.

**Knock-on:** Reword "## The world," "## The life," and both bullet lists under "## Grounded in real science" into per-cell / cohort vocabulary. This theme is the root that C-P0-1 and many P1 findings build on.

---

## T2 — Conservation is named but not made enforceable

**Restatement:** "Nothing conserved should appear from nowhere" has no bookkeeping unit, so it is unenforceable in the loops most prone to break it.

**FIX — the doc should now say:** State as a principle that every conserved quantity lives in **named reservoirs** (per cell and/or global) and changes **only by balancing fluxes between reservoirs, with defined terminal sinks**. The planet is a **closed budget** apart from explicitly named openings (stellar radiation in/out, slow escape to space, impact delivery). Conserved quantities to name: **energy; total mass; volatiles (the solvent/"water," CO2-analog, atmospheric gases); crustal mass; the biological energy/biomass budget; the key elements behind cycles.** A flux may **move** or **transform** stock but never create or destroy it; sources and sinks must balance against a named reservoir.

**WHERE:** NEW "Conservation & contingency" section (conservation half). Replace the lone "Nothing conserved..." bullet with a pointer to it.

**Knock-on:** Directly anchors C-P1-1 (volatile/mass/energy budgets), and is cited by C-P0-3 (regime), C-P1-8 (crust), C-P1-9 (erosion), C-P1-11 (GPP), C-P2-4 (impacts add/remove from budget).

---

## T3 — Reachability of extremes must be preserved

**Restatement:** Hard gates and guaranteed feedbacks, as currently implied, would collapse worlds toward an Earth-like default and block promised extremes.

**FIX — the doc should now say:** State a standing requirement that the **full promised range stays reachable**: runaway hothouse, snowball, Mars-like death, tide-locked, stagnant-lid, lifeless, microbe-only, and the alien biochemistries / mind types — each must appear at some rate across seeds. No feedback may be modeled in a way that **forbids** an extreme. The expected outcome distribution is **dominated by harsh, dead, or simple worlds**; Earth-likeness and intelligence are **rare** results, not the center of mass.

**WHERE:** Strengthen "## Easy to get wrong" → "Keep the full range reachable" with this explicit non-collapse requirement; cross-reference the new "Conservation & contingency" section. Reword "## What makes it interesting" so "genuinely habitable / something lives there" no longer promises life on every world (ties to C-P1-5).

**Knock-on:** Governs C-P0-3, C-P1-2, C-P1-4(C-P1-2 dynamo), C-P1-5 (abiogenesis gated), C-P1-6, C-P1-7, C-P2-5, C-P2-6/(tide-lock under C-P1-4). It is the acceptance bar these fixes must satisfy.

---

## T4 — Feedbacks stated as guarantees must be contingent and able to fail

**Restatement:** The climate thermostat, the dynamo, and the existence of life are listed as flat features of every world; each is really contingent.

**FIX — the doc should now say:** State the principle that **load-bearing feedbacks are contingent on preconditions and must be allowed to be weak, absent, or to fail.** Specifically: the climate thermostat exists only when its preconditions hold (C-P1-2); the magnetic dynamo exists only while the core supports it and can die (C-P1-2/C-P1-4); and **life is not guaranteed** — abiogenesis is gated and may never fire (C-P1-5). Failure of any of these is a normal, reachable outcome, not an error.

**WHERE:** NEW "Conservation & contingency" section (contingency half). Reword the "geologically alive" and "magnetic field" bullets under "## Grounded in real science" from declarative ("a world is... has...") to contingent ("a world *may* be... when conditions allow").

**Knock-on:** Mechanism behind T3; anchors C-P0-2 (declining heat budget enables failure), C-P1-2, C-P1-4(dynamo), C-P1-5.

---

# Consolidated findings — P0

## C-P0-1 — Spatial/aggregate framing must be made explicit (cell grid + per-area + cohort granularity)

**Restatement:** Master finding behind T1 — no cell grid, no per-area quantities, no cohort granularity stated; the load-bearing case is insolation as an intrinsically spatial per-cell flux.

**FIX — the doc should require:** The new framing section (T1) plus the concrete consequence that **insolation is the master, intrinsically spatial input**: stellar flux reaching each cell varies with the cell's latitude/incidence geometry, the star's distance, axial tilt, and orbital/diurnal phase — so the model must carry **per-cell illumination**, producing equator-to-pole gradients, ice caps, seasons, circulation drivers, and the day/night (or substellar/terminator) structure. Every other spatial driver named in the doc — escape footprint, tidal/internal heat, tectonics, erosion, resource endowment, carrying capacity, dispersal, abiogenesis, extinction — is likewise **per cell / per unit area**, and biological state is **cohort / trait-frequency**. State that because quantities are area-normalized, **grid resolution must not change qualitative outcomes for a seed** (a determinism requirement, ties to "Guard the determinism").

**WHERE:** NEW "How it's modeled — scope & granularity" (the per-area + cohort core). Rewrite the climate bullet under "## Grounded in real science" so insolation is per-cell. Add the cohort framing alongside the "notable figures and populations" line.

**Knock-on:** Root for C-P1-1, C-P1-4 (tide-lock grid), C-P1-8, C-P1-9, C-P1-10, C-P1-11, C-P2-7. Reword "## The world" / "## The life" to per-cell / cohort terms.

---

## C-P0-2 — Internal heat budget + radiogenic decay: the missing master driver of all geology

**Restatement:** The doc names drifting crust, volcanism, thermostat, and flippable field as outcomes but never the single driver tying them together — the planet's declining internal heat budget.

**FIX — the doc should require:** Name the planet's **internal heat budget** — left-over formation/differentiation heat plus **radiogenic decay of long-lived isotopes** — as the engine of geology, **declining over the run's multi-Gyr arc**. State that this budget **gates** whether volcanism, tectonic recycling, and the dynamo are active, and that as it wanes they **slow and can stop** — producing the realistic divergence between small worlds (cool fast, go geologically dead, Mars-like) and large worlds (stay active longer). This is the upstream contingency that lets the thermostat, outgassing, and dynamo all eventually fail (ties to T4). Heat is a **conserved energy budget** (ties to T2): radiogenic source in, surface heat-flow out.

**Conserved quantity / contingency added:** interior heat (energy) budget; geological activity becomes contingent and time-declining.

**WHERE:** NEW "The internal world (interior & deep time)" section (or expand "## The world"). Reword the "geologically alive" bullet under "## Grounded in real science" to make this the driver.

**Knock-on:** Feeds C-P0-3 (regime from heat), C-P1-2 (dynamo from core heat flow), C-P2-2 (differentiation sets radiogenic inventory & core), C-P2-3 (tidal heating as an extra interior source).

---

## C-P0-3 — Tectonic regime (mobile-lid vs stagnant-lid) must be an explicit, switchable fork

**Restatement:** "Drifting crust" assumes mobile-lid plate tectonics; real worlds also run stagnant-lid, and the regime gates the thermostat, outgassing, and resources.

**FIX — the doc should require:** State that a world's **tectonic regime emerges** from its heat budget (C-P0-2), size/gravity, volatile content, and temperature, and that **both mobile-lid and stagnant-lid are reachable** outcomes. The regime can **switch over time** (active → stagnant) as the interior cools. Because the carbon/volatile thermostat depends on subduction recycling, a stagnant-lid world has muted volcanism and a **weakened or absent thermostat** (links C-P1-2), and different resource emplacement (links C-P1-10). Make explicit that hardwiring "drifting crust" would block Venus-like and Mars-like worlds (violating T3).

**Contingency added:** tectonic regime contingent and time-variable.

**WHERE:** Reword the "drifting crust" bullet under "## Grounded in real science"; expand "## The world." Cross-reference "Keep the full range reachable."

**Knock-on:** C-P0-2 (heat source), C-P1-1 (outgassing as the volatile source), C-P1-2 (thermostat precondition), C-P1-8 (crust creation/recycling), C-P1-10 (resources).

---

# Consolidated findings — P1

## C-P1-1 — Conserved volatile / mass / energy budgets with balancing fluxes and terminal sinks

**Restatement:** Conservation is abstract; the dependent systems (volatile inventory, escape, erosion transport, food-web energy base, per-cell stocks, generation consistency) are unspecified.

**FIX — the doc should require:** Realize conservation (T2) concretely. Name **volatile reservoirs** — interior, crust+sediment, ocean/solvent, atmosphere, escaped-to-space — with **balancing fluxes** between them per cell, and **escape to space as the terminal sink** (driven by gravity, stellar XUV, field state, per-gas). State that the **climate thermostat is itself a conservation loop** (CO2-analog outgassed → drawn into carbonate sediment by weathering → returned by subduction) and so cannot regulate without a shared conserved pool. Name **per-cell gross primary production as the conserved energy base** of every food web, with attenuation up trophic levels (links C-P1-11). State that **planet/star parameters must be generated in a consistent dependency order** so gravity, orbit, and irradiation cannot contradict each other (links C-P2-2).

**Conserved quantities added:** volatiles, mass, energy, biological energy — all as tracked reservoirs with sinks.

**WHERE:** NEW "Conservation & contingency" (conservation half) carries the principle; the volatile-reservoir and escape-sink specifics extend "## Grounded in real science" (the "atmosphere can bleed into space" and "nothing conserved" bullets).

**Knock-on:** C-P0-3, C-P1-2, C-P1-3 (escape scaling), C-P1-9 (erosion transport), C-P1-11 (GPP), C-P2-2 (generation order), C-P2-4 (impacts move budget).

---

## C-P1-2 — Climate feedbacks (thermostat, dynamo) must be contingent and able to fail

**Restatement:** Thermostat and magnetic field are flat features of every world; the moving habitable zone must be reconciled with reachable runaway/snowball.

**FIX — the doc should require:** State that the **silicate-weathering thermostat** exists only when its preconditions hold — exposed silicate land, a liquid solvent in its window, and active recycling/outgassing — and **must be able to fail**, allowing runaway and snowball (ties T3). State that the **dynamo** emerges from core heat flow (C-P0-2), core size/conductivity, and rotation; while active it can produce **reversals** (seeded-stochastic), and it **decays to zero** when core convection stops — after which atmospheric escape accelerates (links C-P1-3). State that the **habitable zone is a guideline, not an on/off gate**: as the star brightens with age, the HZ drifts (a slowly rising per-cell stellar flux), and **actual climate is decided per cell** by energy balance + greenhouse + albedo + whatever thermostat exists.

**Contingency added:** thermostat and dynamo both contingent and failure-capable; HZ is soft.

**WHERE:** NEW "Conservation & contingency" (contingency half) for the principle; reword the "long-term climate thermostat" and "magnetic field that can weaken and flip" bullets and the "habitable zone... moves as the star ages" bullet under "## Grounded in real science."

**Knock-on:** C-P0-2 (heat drives both), C-P0-3 (regime gates thermostat), C-P1-1 (thermostat is a conservation loop), C-P1-3 (field modulates escape).

---

## C-P1-3 — Stellar activity / XUV / escape must scale with stellar type and age

**Restatement:** "Stellar storms" and atmospheric bleed are named with no link between star kind and the severity of space weather and escape.

**FIX — the doc should require:** State that **flare/XUV/wind intensity is a function of the star's mass/type and age** — low-mass M dwarfs are disproportionately active, with close-in habitable zones and centuries-of-Myr XUV brightness that can strip atmospheres, while Sun-like and hotter stars are quieter. Deliver this as **incident energetic flux per unit area per cell**, modulated by the magnetic field (C-P1-2) and atmospheric column, and feeding **escape** (which also scales with gravity) as the terminal volatile sink (C-P1-1). This makes M-dwarf worlds neither default-Earth nor default-dead.

**WHERE:** Reword the "magnetic field / atmosphere bleed" and "a star's type sets..." bullets under "## Grounded in real science."

**Knock-on:** C-P1-1 (escape sink), C-P1-2 (field shielding), C-P0-1 (per-cell incident flux).

---

## C-P1-4 — Tide-locked worlds need explicit substellar / terminator / night-side treatment on the grid

**Restatement:** Tide-locked worlds are promised, but 1:1 locking has grid-specific consequences (permanent substellar point, permanent night side, habitable terminator) that only make sense per-cell; non-1:1 resonances give a slow day.

**FIX — the doc should require:** State that a world's **rotation/spin state emerges** from orbital and tidal parameters and can evolve toward **tidal lock**. For a 1:1 locked world the model must, on the cell grid, fix a **permanent substellar region** (peak per-cell flux), a **permanent night side** (radiative cooling, possible atmospheric collapse / volatile cold-trapping — links C-P1-1), and a **habitable terminator ring**. Note that **non-1:1 spin-orbit resonances** (e.g., 3:2) on eccentric orbits give a slow day rather than a fixed face. Tide-locked must be a **reachable** outcome (T3).

**Contingency added:** rotation/lock state contingent; locked extreme reachable.

**WHERE:** Reword "tides, tidal locking" bullet under "## Grounded in real science"; add tide-locked handling to "## The world" world-types. Builds on C-P0-1 (per-cell illumination).

**Knock-on:** C-P0-1 (per-cell flux), C-P1-1 (night-side cold trap), C-P1-2 (climate per cell).

---

## C-P1-5 — Abiogenesis preconditions: life must be gated, not guaranteed

**Restatement:** The doc promises every world is habitable and "something lives there," but never states preconditions for life to arise; lifeless worlds should be possible.

**FIX — the doc should require:** State a **per-cell abiogenesis gate**: life can originate only where a **liquid solvent sits in its window over a sustained area**, a **sustained free-energy/redox gradient** exists, and **building blocks** are present — plus a deterministic-but-stochastic chance that may **never** fire. Life seeds only in qualifying cells and **disperses cell-to-cell** from there. Reframe the promise: the generator may **bias** seeds toward habitable worlds, but **lifeless and microbe-only outcomes are reachable and common**, yielding a lifeless (or microbial) record. No life-by-fiat. (Contingency of life — the third T4 feedback.)

**Contingency added:** existence of life is contingent and failure-capable.

**WHERE:** Reword "## What makes it interesting" ("genuinely habitable... something lives there") and the life-chemistry bullet under "## Grounded in real science." Cross-reference "Keep the full range reachable."

**Knock-on:** T3/T4, C-P1-6 (path to complexity), C-P1-11 (energy base), C-P2-5 (which biochemistry).

---

## C-P1-6 — Microbe-to-focal-intelligent-species macro-trajectory is unspecified

**Restatement:** The doc jumps from "grows life" to an intelligent focal species without the path: origin of complexity, lineage branching, selection of one focal lineage.

**FIX — the doc should require:** Describe, at **cohort/lineage level**, a contingent chain: a **complexity transition** (multicellularity or alien equivalent) **gated** by sustained energy surplus and a suitable medium; **diversification** as branching cohorts whose **trait/allele frequencies diverge** under cell-cluster isolation; and a **focal-lineage selection rule** based on emergent traits (information integration, sociality, manipulator capability) — **not** a fixed body plan or a default biped. Microbial **horizontal gene transfer** is cross-cohort trait-frequency exchange that tapers as complexity rises. State explicitly that each step is **possible but not guaranteed** (ties C-P0-4-style contingency under T2/T3): many worlds stall at microbes.

**Contingency added:** complexity and intelligence are gated, non-teleological outcomes.

**WHERE:** Reword "## The life" ("a species grows to fit... life can evolve over the ages") and the evolution bullet under "## Grounded in real science"; reconcile "one planet and one species" in "## The world" with the lineage-then-focal account.

**Knock-on:** C-P1-5 (must have life first), C-P1-7 (mind type), C-P1-11 (energy surplus), C-P2-4 (extinctions reset progress).

---

## C-P1-7 — Mind-type emergence (solitary / hive / diffuse) has no selection criteria

**Restatement:** The three mind types are promised but with no environmental/ecological criteria for which emerges; default is a solitary single brain.

**FIX — the doc should require:** State **group-level drivers** that select mind type: resource patchiness/predation favouring coloniality; communication-medium bandwidth/density favouring hive or diffuse cognition; reproductive/kin structure shaping sociality. Encode **mind type as a group-level attribute of the cohort** — natural under the aggregate framing, since a diffuse intelligence is inherently population-level. All three types (and intermediates) must stay **reachable** (T3) and must propagate consistently into senses, society, and the science a civilization can do.

**WHERE:** Reword "## The life" (the "solitary / hive / diffuse minds" sentence). Build on "How it's modeled" (cohort = natural home for a diffuse mind).

**Knock-on:** C-P0-1 (cohort framing), C-P1-6 (focal lineage), and "## The science" (mind type bounds perception/inquiry).

---

## C-P1-8 — Crust / continent state and conservative drift on the cell grid

**Restatement:** Land, drifting crust, and continents are purely narrative; no per-cell crustal state, no conservative drift rule.

**FIX — the doc should require:** Give each cell a **crustal state** — type, elevation/bathymetry, plate membership, age, tectonic setting. **Drift** remaps plate membership and boundary type across cells while **conserving total surface area (fixed grid) and crustal mass** (created at arcs/ridges, recycled at subduction under mobile-lid; conserved differently under stagnant-lid, C-P0-3). **Continents are emergent contiguous clusters**, not authored shapes. This per-cell substrate is what erosion, weathering, sediment, resources, sea level, and settlement all read from.

**Conserved quantity added:** crustal mass and total area.

**WHERE:** Reword "## The world" ("its land...") and the "drifting crust" bullet under "## Grounded in real science." Build on C-P0-1 (per-cell) and T2 (conservation).

**Knock-on:** C-P0-3 (regime), C-P1-9 (erosion substrate), C-P1-10 (resource emplacement), C-P2-4 (impacts modify crust).

---

## C-P1-9 — Erosion / weathering / sediment / soil as per-cell conservative transport

**Restatement:** Erosion is listed; sediment/soil are implied but unmodeled, and there is no statement that eroded mass is transported and deposited (conserved) rather than destroyed.

**FIX — the doc should require:** Model **erosion as per-cell removal** driven by relief, solvent flow, and erodibility, with the removed mass **transported downslope/downstream and deposited** in lower / ocean-margin cells (net-zero, plus whatever subducts — conserved, ties T2/C-P1-1). **Soil/sediment is a per-cell stock** built from weathered rock plus organic input, and it underpins biosphere productivity, nutrient supply, delta/floodplain fertility for early civilizations, and the thermostat's carbonate sink. Weathering both shapes terrain and consumes CO2-analog (links C-P1-2).

**Conserved quantity added:** sediment/crustal mass in transport.

**WHERE:** Reword the "erosion" / "matter cycles" / "nothing conserved" bullets under "## Grounded in real science." Build on C-P1-8 (substrate) and C-P2-5 (solvent sets erosive behavior).

**Knock-on:** C-P1-2 (weathering = thermostat sink), C-P1-10 (placer/sedimentary resources), C-P1-11 (soil → productivity).

---

## C-P1-10 — Per-cell mineral / element / resource endowment tied to geologic process

**Restatement:** "What its world offers" is named for tech, but resources are never said to be spatially distributed or geologically derived.

**FIX — the doc should require:** Give each cell a **resource endowment** (a per-cell set of stocks) **derived from its geologic history** — ores at volcanic arcs/hydrothermal systems, fuels from buried biomass in sedimentary basins, placers from erosion (C-P1-9). Endowment **varies by world and by location** and is **consumed by extraction** (not regenerating except where geologically renewed). This is what makes "no single ladder of progress" real, gives different worlds different tech foundations, and creates the **resource asymmetry** that drives trade.

**Conserved quantity added:** resource stocks (consumed, not conjured).

**WHERE:** Reword "## Tools and the shape of progress" ("what its world offers") and "## The civilizations" (trade). Build on C-P0-1 (per-cell), C-P0-3 (regime), C-P1-8/9.

**Knock-on:** C-P1-8 (geologic setting), C-P1-9 (placers/sediments), and the no-privileged-path spirit in "## Easy to get wrong."

---

## C-P1-11 — Primary energy source / GPP must be named as the root of every food web

**Restatement:** Trophic attenuation and matter cycling are asserted, but no defined primary producer / energy-capture mechanism per environment.

**FIX — the doc should require:** State that each cell carries a **gross primary production density** set by its **dominant energy source** — photoautotrophy where there's usable light, otherwise chemoautotrophy, thermosynthesis, or radiolysis. All higher trophic levels draw from this base with **loss at each step** (the ~tenfold attenuation), so carrying capacity and boom/bust are computed against a real, conserved energy base (ties C-P1-1, T2) and **no web manufactures energy from nothing**. Primary-producer type is **environment-selected, not defaulted to photosynthesis** — a sunless ocean world routes base production through chemoautotrophy.

**Conserved quantity added:** biological energy (GPP base) flowing up trophic levels.

**WHERE:** Reword the "energy thins as it climbs the food chain / matter cycles" bullet under "## Grounded in real science" and "## The life" ("a creature of a sunless ocean world won't have eyes"). Build on C-P0-1 (per-cell) and C-P1-5 (life present).

**Knock-on:** C-P1-1 (energy budget), C-P1-6 (energy surplus → complexity), C-P2-5 (solvent/chemistry sets viable producers).

---

# Consolidated findings — P2

## C-P2-1 — Eclipses and the diurnal cycle missing as observable celestial phenomena

**Restatement:** The science loop depends on perceivable cyclical phenomena, yet day/night, lunar phases, and eclipses are never named as the regular events astronomy/calendars/physics are built on.

**FIX — the doc should require:** State that the sky must furnish **observable, predictable periodicities** — the day/night cycle, lunar phases, eclipses, planetary motions — **derived from the world's orbital/rotational/moon configuration** and made available to the perception layer at group/civilization level. Their **presence or absence gates discoverable astronomy**: a tide-locked world has no day/night sky motion (links C-P1-4); a moonless world has no eclipses. This is the concrete substrate for "a species that never sees anything cyclical can't conceive of a wave."

**WHERE:** Extend "## The science" ("bounded by what it can perceive") and the cyclical-perception line in "## What makes it interesting."

**Knock-on:** C-P1-4 (tide-lock → no diurnal sky), C-P2-2/orbital config, "## Tools and the shape of progress" (different foundations).

---

## C-P2-2 — Bulk differentiation (core/mantle/crust) feeding gravity, dynamo, heat, resources; generation consistency

**Restatement:** Gravity-from-mass is correct, but bulk mass/composition is not connected to differentiation (core/mantle/crust), which sets core size, radiogenic inventory, and element palette; the stellar/orbital side needs the same consistent-generation discipline.

**FIX — the doc should require:** State that from the seed a world gets **bulk mass, radius (→ gravity, density), and composition**, then **differentiates into core/mantle/crust fractions** — one-time global properties from which per-cell state inherits. Core size feeds the **dynamo** (C-P1-2), radiogenic content feeds the **heat budget** (C-P0-2), and the surface element palette feeds **resources** (C-P1-10). State that **all generated parameters (stellar and planetary) must be internally consistent** — derived in a dependency order so gravity, orbit, irradiation, and composition cannot contradict each other ("everything fits together").

**WHERE:** Reword "gravity follows from a world's mass and size" under "## Grounded in real science" and "internally consistent — everything fits together" in "## The world." Best placed in (or adjacent to) the new "The internal world" section.

**Knock-on:** C-P0-2 (heat), C-P1-2 (dynamo), C-P1-10 (element palette), C-P1-1 (consistent generation order).

---

## C-P2-3 — Tidal heating from moons needs a dissipation pathway, not just a mention

**Restatement:** "Tidal heating from moons" is listed without the variables it depends on (eccentricity, distance, moon mass) or where the heat goes.

**FIX — the doc should require:** State that **tidal heating is a function of moon mass, orbital eccentricity, and distance** (steeply rising for close, eccentric, massive configurations — Io-like), delivered as an **internal heat flux per unit area** feeding volcanism and the **interior heat budget** (C-P0-2) — explicitly **not** added to top-of-atmosphere insolation. A moon system can therefore make a world volcanically hyperactive or contribute nothing, by configuration.

**Conserved/energy note:** tidal heat enters the interior energy budget, not the radiative one.

**WHERE:** Reword the "tidal heating from moons" bullet under "## Grounded in real science." Build on C-P0-2.

**Knock-on:** C-P0-2 (extra interior source), C-P0-3 (can sustain activity), C-P1-2 (volcanism/outgassing).

---

## C-P2-4 — Impacts and large igneous provinces are geological agents, not just mortality knobs

**Restatement:** Upheavals appear only as things that kill life; geologically they reshape crust and volatiles, and biologically the catastrophe-biased-selection mechanism is unspecified and framed in civ-preparedness rather than population terms.

**FIX — the doc should require:** Route **impacts and large igneous provinces through geology**: they **modify per-cell crust/elevation/resources** and **inject or remove volatiles from the budget** (impacts deliver volatiles — a named opening, T2/C-P1-1; LIPs inject CO2/SO2-analogs, perturbing the thermostat and climate, C-P1-2). Model **extinction as per-cell mortality fields** acting on **cohort trait frequencies** (differential survival), followed by **radiation into emptied cells** (raised carrying capacity, re-colonization). Event **frequency is seeded-deterministic** and **declines over time** (early heavy bombardment → rare later). This is how catastrophes **steer** the world rather than merely kill.

**Conserved/contingency note:** volatile delivery is a named non-conserving input; selection is contingent and local.

**WHERE:** Rewrite "## Upheaval" to add the geological-agent and population-selection mechanisms. Build on C-P1-8 (crust), C-P1-1 (budget), C-P1-6 (trait frequencies).

**Knock-on:** C-P1-1, C-P1-2, C-P1-6, C-P1-8, C-P1-10.

---

## C-P2-5 — Non-water solvents: geology and biochemistry must key off the actual solvent, not assume water

**Restatement:** Alternatives are allowed in chemistry, but the solvent's **geological** role is described only in water terms, and biochemistry selection isn't gated to the planet's realized conditions.

**FIX — the doc should require:** State that the planet's **solvent (its "water") parameterizes its geological behavior** — liquid range, density, viscosity, erosive/dissolving power, recycling support — so erosion (C-P1-9), weathering/thermostat (C-P1-2), and the volatile cycle (C-P1-1) all **key off the actual solvent**; and state **explicitly whether a given solvent supports a weathering thermostat at all**. Separately, **biochemistry selection is conditioned on the planet's realized environment**: the chosen chemistry's temperature/solvent window must overlap conditions where the solvent is actually liquid — so no water-life on a 600 K world. Earth-like water chemistry is **one outcome, not the default** (T3).

**Contingency added:** solvent and biochemistry type contingent; Earth-like not privileged.

**WHERE:** Reword the "chemistry tied to the world's actual makeup / what its 'water' is" and "credible alternatives... solvent window" bullets under "## Grounded in real science" and "oceans (or whatever stands in for oceans)" in "## The world."

**Knock-on:** C-P1-1, C-P1-2, C-P1-9 (solvent-keyed geology), C-P1-5 (abiogenesis solvent gate), C-P1-11 (chemistry sets producers).

---

## C-P2-6 — Sense-modality rule needs the general "usable signal + medium + receiver cost/benefit" form

**Restatement:** Light/sound examples state the right principle but enumerated by Earth case; other modalities need the general rule, and the "No sound" scope line ambiguously reads as disabling biological hearing.

**FIX — the doc should require:** Generalize the rule: a sense modality (vision, hearing, chemo-, electro-, thermo-, mechano-, magnetoreception, others) arises in a given environment/cell-type only when **(a)** an informative signal exists, **(b)** the **local medium carries it**, and **(c)** the receiver's cost is repaid by fitness benefit — applied per environment, not from an eyes-and-ears default. **Clarify the "No sound" scope line** to mean the program emits no audio output, **not** that biological acoustic sensing is disabled.

**WHERE:** Reword the "eyes where there's light / sound where there's a medium" bullet under "## Grounded in real science" and "## The life"; edit the "No sound" line under "## Deliberately not in scope" to remove the ambiguity.

**Knock-on:** C-P1-7 (mind type colors senses), C-P2-1 (perceivable phenomena), "## The science" (perception bounds discovery).

---

## C-P2-7 — Demography must be represented as age/stage cohorts, not lumped numbers

**Restatement:** Age structure and reproductive strategy are listed, but with individuals out of scope the doc should say these live as cohort/age-class distributions, not tracked organisms.

**FIX — the doc should require:** State that each population is represented as **age/stage cohorts within a cell**, with **stage-specific survival and fecundity** set by reproductive strategy and environment; carrying capacity and scarcity act on **cohort survival/recruitment**. This is what makes r- vs K-strategy behavior, generation time, and boom/bust real — and is **fully consistent with the no-individual rule** (it is the cohort granularity of T1/C-P0-1, applied to demography). Pair this with the **bounded notable-figures** clause: the only individuals are a capped narrative overlay surfaced from cohorts, with no separate per-individual simulation feedback.

**WHERE:** Reword the "populations behave like real populations" bullet under "## Grounded in real science" and "how long it lives, how it reproduces" in "## The life." Define notable figures in "How it's modeled" and reword the "notable figures and populations, not every individual" line under "## Deliberately not in scope" to point there.

**Knock-on:** C-P0-1 (cohort framing), C-P1-6 (cohort traits evolve), C-P2-4 (cohort mortality fields).

---

# Coverage / sign-off

**Every theme and finding ID in `synthesis.md` has a proposed fix:**

- **Themes:** T1, T2, T3, T4 — all addressed.
- **P0:** C-P0-1, C-P0-2, C-P0-3 — all addressed.
- **P1:** C-P1-1, C-P1-2, C-P1-3, C-P1-4, C-P1-5, C-P1-6, C-P1-7, C-P1-8, C-P1-9, C-P1-10, C-P1-11 — all addressed.
- **P2:** C-P2-1, C-P2-2, C-P2-3, C-P2-4, C-P2-5, C-P2-6, C-P2-7 — all addressed.

**None left unaddressed.**

**NEW sections recommended for the rewrite:**
1. **"How it's modeled — scope & granularity"** — T1 / C-P0-1, cohort demography (C-P2-7), bounded notable-figures exception.
2. **"Conservation & contingency"** — T2 (conservation as reservoirs/fluxes/sinks; anchors C-P1-1) and T4 (load-bearing feedbacks may fail; anchors C-P1-2, C-P1-5).
3. **"The internal world (interior & deep time)"** — C-P0-2 (declining heat budget) and C-P2-2 (differentiation); may instead be folded into an expanded "## The world."

Plus a standing **"Keep the full range reachable"** strengthening under "## Easy to get wrong" to carry T3 as an explicit non-collapse / outcome-distribution requirement.
