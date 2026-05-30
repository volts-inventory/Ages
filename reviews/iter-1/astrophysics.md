# Astrophysics Review — Ages (iter-1)

## Summary

REQUIREMENTS.md is a deliberately conceptual document ("the *idea*, not the
design: no formulas, no data structures, no mechanics"), so this review judges
the **scientific claims and ambitions** it commits to, not concrete mechanics.
On the whole the astrophysical framing is sound and at the right qualitative,
planetary-scale bar: it correctly couples stellar type to luminosity, lifetime
and habitable-zone (HZ) placement; it names HZ drift, tides, tidal locking,
tidal heating from moons, gravity from mass and radius, axial-tilt seasons,
stellar storms, and atmospheric escape. However, because the document never
states the cell-based map or the aggregate/group-level modeling assumptions
that the rest of the project rests on, several astrophysical drivers are
mentioned only as bare nouns ("starlight," "seasons," "stellar storms") with no
indication that they must be resolved as **per-cell, per-area fluxes** varying
with latitude, season, and time of day. There are also a few real-physics gaps
(insolation geometry, eclipses, stellar-activity dependence on stellar type,
the long-term carbon-silicate thermostat vs. HZ drift) that would block or
distort a "true run" if not handled. None are fatal to the concept; most are
P1/P2 instructions to the forthcoming design. The single most important
astrophysics issue for a true run is that **incoming starlight must be modeled
as a spatially and temporally resolved flux per cell**, not a single global
number, because nearly all downstream realism (seasons, climate bands, ice
caps, tidal-lock day/night asymmetry, habitability) depends on it.

## Findings

### AP-1 — Insolation must be a per-cell, per-area, time-varying flux (geometry of illumination)
**Severity: P0**
The doc lists "incoming starlight" and "seasons from axial tilt" as climate
drivers but treats them as scalar concepts. For a true run, insolation is the
master input and is intrinsically spatial: the stellar flux absorbed by a cell
is F = (L / 4πd²) · cos(θ) · (1 − A), where θ is the local solar zenith angle
set by latitude, axial tilt, season (orbital phase), and time of day, d is the
instantaneous star–planet distance (which varies over the orbit for eccentric
orbits), and A is the cell's albedo. **Why it matters:** without the cos(θ)
geometry and the 4πd² falloff resolved per cell, you cannot get equator-to-pole
temperature gradients, ice caps, seasonal swings, Hadley/circulation drivers,
or the day/night dichotomy of a tide-locked world — i.e., the qualitative
behavior of every climate the project promises (snowball, hothouse, desert,
tide-locked) collapses. **Fix:** specify that each grid cell receives, every
timestep, a top-of-atmosphere flux per unit area computed from the star's
luminosity, the current orbital distance, the cell's latitude, the axial tilt,
the orbital/seasonal phase, and the diurnal phase, then reduced by the cell's
albedo. Aggregate over the diurnal cycle if the timestep is longer than a day.
This is the load-bearing astrophysics→climate handoff and should be called out
explicitly even in a concept doc.

### AP-2 — Habitable-zone drift must be coupled to the long-term climate thermostat, not used as a hard gate
**Severity: P1**
The doc says the HZ "moves as the star ages" and (separately) that the world
has "a long-term climate thermostat" and that runaway/snowball must stay
reachable. These two statements need to be reconciled. **Why it matters:** if
"in the HZ / out of the HZ" is treated as a binary habitability switch, then
(a) the carbon-silicate weathering thermostat — the actual reason planets stay
temperate over Gyr despite a brightening star — has nothing to do, and (b)
runaway and snowball end-states become unreachable because the gate would
forbid them. The HZ is a *guideline boundary*, not a physical law; whether a
specific world is temperate is an emergent outcome of insolation (AP-1) plus
greenhouse plus albedo plus the thermostat. **Fix:** treat HZ edges only as
informative bounds and let per-cell energy balance + global thermostat decide
the actual climate state. As the star brightens (luminosity rises ~10% per Gyr
on the main sequence for a Sun-like star), the rising global mean flux per cell
should push the thermostat toward its limits, and exceeding them is what
*produces* a Venus-like runaway or, with declining flux/weathering shutoff, a
snowball. Drift should manifest as a slowly rising L feeding AP-1, not as a
moving on/off region.

### AP-3 — Tide-locked worlds need explicit substellar/antistellar and terminator treatment on the grid
**Severity: P1**
Tidal locking is promised ("tide-locked" worlds, "tidal locking" as an orbital
relationship) but locking has strong, specific consequences that only make
sense on the cell grid. **Why it matters:** a 1:1 locked world has a permanent
substellar point (cos θ ≈ 1, peak flux), a permanent night side (flux ≈ 0,
radiative cooling only, possible atmospheric collapse/CO2 freeze-out), and a
terminator ring that is often the only habitable band. If the illumination
model (AP-1) doesn't fix the substellar point in cell coordinates for a locked
world, you lose the eyeball-Earth climate, the night-side cold trap, and the
terminator-habitability story. Also note spin-orbit resonances other than 1:1
(e.g., 3:2 like Mercury) for eccentric orbits, which give a slow day rather
than a fixed face. **Fix:** when locked, hold the substellar longitude fixed
(or rotating at the resonance rate) so per-cell flux is steady-state; allow
night-side cells to cool toward radiative equilibrium and permit volatile
cold-trapping there as an extreme-but-real outcome.

### AP-4 — Stellar activity / flares / XUV must scale with stellar type and age, and drive escape per unit area
**Severity: P1**
The doc lists "stellar storms" and an atmosphere that "can slowly bleed into
space," which is good, but gives no link between the *kind* of star and the
*severity* of space weather and escape. **Why it matters:** low-mass M dwarfs —
the most common HZ hosts and a natural seed outcome — are far more active
relative to their luminosity, have close-in HZs, stay XUV-bright for hundreds
of Myr, and can strip the atmospheres of HZ planets; Sun-like and earlier stars
are comparatively quiescent. Without this coupling, an M-dwarf world will
either be unrealistically Earth-like or unrealistically dead, and the "bleed
into space" channel won't correlate with anything physical. **Fix:** make
flare/XUV/stellar-wind intensity a function of stellar mass/type and age (high
and persistent for low-mass stars, declining with age for all), delivered as an
incident energetic flux per unit area at the planet's orbital distance, then
modulated per cell by the magnetic field (poles vs. equator) and atmospheric
column. Escape rate should scale with this incident XUV flux and the planet's
gravity (low gravity + high XUV → fast escape). This keeps runaway loss and
desiccation reachable without making them universal.

### AP-5 — Eclipses and the diurnal cycle are missing as explicit phenomena
**Severity: P2**
The output promises a record "the inhabitants can observe," and the science
loop explicitly depends on what a civilization "can perceive" (e.g., cyclical
phenomena enabling wave concepts). Eclipses (moon–star and, for multi-moon or
multi-star systems, more complex configurations), lunar phases, and the basic
day/night cycle are exactly the kind of regular celestial events real
civilizations build astronomy, calendars, and physics on — yet none are named.
**Why it matters:** for a "true run" of the *science* subsystem, the sky must
furnish observable, predictable periodicities; their presence/absence (e.g., a
tide-locked world has no day/night sky motion; a moonless world has no
eclipses) should gate what astronomy is discoverable. **Fix:** generate the
predictable celestial events (diurnal cycle except when locked, lunar phases,
eclipses when geometry permits, seasonal sun-path shifts) as derived
quantities from the orbital/rotational state, available to the perception layer
at the group/civilization level (a civilization in a cell-region observes the
sky available there).

### AP-6 — Gravity, planet size, and stellar mass should be internally consistent (no conserved quantity from nowhere)
**Severity: P2**
The doc states gravity "follows from a world's mass and size" (correct: g =
GM/R²) and that "nothing conserved should appear from nowhere." For a true run
these must be jointly consistent: surface gravity, escape velocity, the orbital
period (Kepler's third law, P² ∝ a³/M_star), the insolation distance d, and the
stellar mass→luminosity→lifetime relations all derive from the same generated
parameters and must not be drawn independently. **Why it matters:** independent
sampling can yield a planet whose orbit, gravity, and irradiation contradict
each other (e.g., an HZ distance inconsistent with the chosen period and stellar
mass), breaking plausibility and the conservation promise. **Fix:** define a
generation order where stellar mass fixes L, T_eff, R, and lifetime via
main-sequence relations; orbital distance + stellar mass fix the period via
Kepler; distance + L fix the baseline per-cell flux (AP-1); planet mass + radius
fix gravity and escape velocity (feeding AP-4). Note this is a design-ordering
instruction; it need not be in a concept doc, hence P2.

### AP-7 — Tidal heating from moons needs a dissipation pathway, not just a mention
**Severity: P2**
"Tidal heating from moons" is listed. For it to behave correctly it must depend
on the right variables: tidal heating rises steeply with orbital eccentricity
and inverse distance and with moon mass (Io-like volcanism is driven by forced
eccentricity from resonances). **Why it matters:** a true run should let a moon
system produce a volcanically hyperactive world (extra internal heat budget) or
nothing, depending on the configuration — and that heat is a planet-wide
internal source, distinct from insolation, that the geology/climate thermostat
must see. **Fix:** make tidal heating a function of moon mass, eccentricity
(possibly maintained by resonance), and orbital distance, delivered as an extra
internal heat flux per unit area at the surface (roughly uniform globally, or
concentrated as the geology layer dictates), feeding volcanism and the heat
budget rather than the top-of-atmosphere flux.

## Cell-grid & aggregation notes

I evaluated the document against the project's cell-area mapping (planet surface
partitioned into grid cells, each cell = surface area / cell count, all spatial
processes per unit area) and its aggregate/group-level assumption (populations
and cohorts, not individuals; only bounded "notable figures" individual).

- The document itself **never states either assumption** — no mention of a grid,
  cells, per-area fluxes, or population/cohort granularity appears anywhere.
  Since this is the concept doc, that may be intentional, but every
  astrophysical driver it lists (starlight, seasons, stellar storms, tidal
  heating) is the kind of quantity that *must* be resolved per cell and per unit
  area downstream. AP-1, AP-3, AP-4, and AP-7 are precisely the places where the
  per-cell/area framing is currently absent and needs to be made explicit in the
  design.
- Insolation (AP-1) is the primary astrophysics→cell-grid coupling: it is a
  flux per unit area that varies by cell latitude and timestep. This is the one
  the design must not get wrong.
- Stellar-activity/XUV and tidal heating (AP-4, AP-7) are also per-area fluxes
  (incident energetic flux per unit area; internal heat per unit area) and
  should be expressed that way.
- Group-level framing is respected by the astrophysics layer as written: the sky
  and its observable phenomena (AP-5) are environmental inputs consumed by
  civilizations/populations occupying cell-regions, not by individuals, which is
  consistent with the aggregate assumption.
- No astrophysical claim in the doc violates the qualitative/planetary-scale
  accuracy bar or demands engineering-grade precision; the findings stay within
  that bar.
