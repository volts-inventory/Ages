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
a discoverer). Everything else is statistics over groups. That cast is bounded both **per live
civilization** (a small cap on how many figures any one civilization may promote) and by a **global
concurrent ceiling** across all civilizations live at once, so the cast cannot grow without bound
across deep time. When a civilization collapses its figures are **retired from the live cast** —
preserved only as record and event entries, never as ongoing individual-tracked state — so their
budget is reclaimed and a long run that sees many civilizations rise and fall still affords each its
own figures rather than starving late ages or letting the cast swell across the whole history.

Demography is **cohort-based**: a population is described by its age structure and the flows
between cohorts — births entering, survivors advancing, deaths leaving — rather than by any
list of members. The births entering the youngest cohort are not free-floating: they are set
by the population's own **heritable reproductive strategy** (detailed under Life), so the
inflow side of the cohort balance has a biological source just as the mortality side does.
The clock of that age structure is biological too, not arbitrary: how long cohorts persist
before advancing and exiting follows from the population's **lifespan / longevity** — itself
set by body size and metabolic tempo, so larger, slower-metabolizing organisms in colder cells
hold longer **cohort residence times** while small, fast, warm-cell organisms turn over quickly
(detailed under Life). The deaths-leaving side likewise has a biological floor beneath the
environmental losses: a **background senescent mortality baseline**, tied to that same lifespan,
drains every cohort even in benign, uncrowded, low-stress cells, distinct from the
environmental, disease, and catastrophe mortality layered on top of it. The rate at which a
population can grow at all — and the age at which its cohorts first contribute births — is set
the same way, so the cohort-advance and birth clocks are biologically driven rather than free
(see Life). Growth, aging, and mortality are properties of cohorts and of the environment they
sit in.

A world is not dialed in directly; it is **expanded from its seed through a named seed
prior**. Only a small set of **primitive draws** is ever sampled — stellar mass, orbital
spacing and eccentricity, planet size and mass, the total volatile-and-solvent budget and
its initial partition, the solvent's identity, and the interior's radiogenic-and-primordial
heat endowment with its initial mantle temperature. Everything else is **derived** by the
internal-consistency rules (gravity from mass and radius, a star's luminosity and lifetime
and XUV from its mass, insolation from orbit and geometry, and so on — see The star). Each
primitive is drawn from a stated distribution — a stellar mass function, an orbital-spacing
and eccentricity distribution, a size-and-volatile budget, a solvent menu, a heat endowment
— whose spread is **deliberately chosen to straddle each gate's decision boundary**: the
support places real weight on both sides of the tide-lock line, the runaway and snowball
lines, the gravity bounds, the dry-out and carbon-loop-runs-down lines, and the bistable
tectonic fork, including the un-Earth-like side of each. Width in outcomes comes from width
in inputs crossing thresholds; a prior that quietly concentrates a deciding quantity on one
side of a boundary is a defect (see Keep the full range reachable). "Sampling" is a purely
deterministic expansion: the seed addresses each primitive at a fixed coordinate, the named
distributions and their parameters are versioned constants, and the same seed yields the
same world every time — quantile-addressing a fixed distribution, never live randomness.

The world's decisive forks are not hard pass/fail thresholds but **soft, time-integrated
hazards** (see Life, Keep the full range reachable). A hazard widens across a band around the
old threshold and accumulates over the time a world spends near it, and it is realized by
comparison against a **per-event, seed-addressed deterministic draw** — a fixed quantile pulled
from the seed at a coordinate addressed by the identity of the event (which world, which gate,
which cell-cluster, which epoch). The draw is fixed the instant the world is seeded and the
accumulation is a deterministic function of realized state, so each single world sees an exact,
reproducible yes-or-no while the ensemble sees a graded fraction crossing — soft at the
population level, hard-deterministic at the trajectory level, with no new global randomness and
no order-dependence.

Space is a **grid of cells covering the planet's surface**. Each cell represents a real
area equal to the planet's total surface area divided by the number of cells; change the
planet's size and every cell's represented area changes with it. **Every spatial process is
expressed per cell** as area-based stocks held within a cell and as fluxes that move between
neighboring cells. Climate, geology, biology, populations, and territory are all carried this
way: temperature and volatiles and biomass and mineral wealth are stocks *per cell*; heat,
water, sediment, nutrients, organisms, and influence are *cell-to-cell fluxes*. There is no
spatial resolution finer than the cell, and no claim of detail below it. The grid is the
world's only geography. The social layer added in the upper half obeys this same rule:
knowledge, belief, control, and influence are all per-cell area-normalized stocks moved only
by conservative cell-to-cell fluxes, just like heat and sediment and nutrient (see The science,
Belief and culture, Civilizations, Knowledge across the ages).

The third discipline, alongside the aggregate rule and the cell-grid rule, is **deterministic
composition across engines**. Per-engine determinism is not enough on its own: a "deterministic
function of inputs" is only deterministic if those inputs are read at a defined point in a
defined order. Two rules make per-engine determinism compose into system determinism.

- **A fixed per-tick evaluation order.** Every step, the engines update in one documented, fixed
  order — star, then interior, then climate, then geology, then life, then senses and minds,
  then science, then belief and culture, then civilizations, then technology, then
  knowledge-transfer, then the record. This order is part of the constants, not an implementation
  choice an author may vary.
- **A read-old / write-new discipline.** Within a step, every cross-engine read consumes the
  *previous* step's committed state, and each engine writes the *next* step's state; no engine
  ever sees another engine's same-step partial update. This makes every mutual coupling
  order-independent within a step — worldview and science, cultural distance and contact, disease
  and plague — while the fixed order resolves anything that genuinely must be sequenced. It follows
  that every "produced by one engine, read a second time by a later engine" coupling — the surface
  radiation dose produced by climate and read by biology, the per-cell disease mortality owned by
  Life and read as a collapse pressure by civilizations — is likewise a **previous-step read**, so
  it carries an intrinsic one-step lag rather than seeing the same-step value; the step is fine enough
  in the active epochs where these couplings matter that the lag is immaterial to the story. The same
  rule applies one level down: where several civilizations act at once, they are resolved in a
  canonical deterministic order (a stable civilization index) and contested cells in a stable
  cell order, all read from the previous step's committed state (see Civilizations).

A third discipline rides alongside these two: **multi-rate, epoch-aware stepping** on a single
master clock. A history spanning planet formation, billions of sterile years, and civilizations
over millennia cannot be served by one uniform step. The world advances in coarse **macro-steps**,
each still one ordered, committed state transition that the record and conservation check see;
within a macro-step the engines are partitioned by how fast their state can meaningfully change.
**Slow engines** — the star, the interior and heat budget, tectonics, the dynamo, deep volatile
reservoirs — advance once per macro-step. **Intermediate engines** — climate and the geological
surface (weathering, sediment, nutrient transport, impacts and LIPs) — sub-step when life or
civilizations are present so the biosphere and the thermostat see a resolved climate, and ride the
coarse step when the world is sterile. **Fast engines** — populations, disease, science, belief,
civilizations, technology, knowledge-transfer — advance on **fine sub-steps nested strictly inside
the macro-step**, with the slow state held constant across them (legitimately, since it does not
change appreciably over the interval). The fixed inter-engine order and read-old/write-new apply at
the macro-step boundary and **recursively within the fine sub-steps**, exactly as they already nest
one level down for multi-civilization resolution.

Which rate runs is chosen by an **epoch classifier** over committed state: the world is always in
exactly one named epoch class — **sterile-quiescent**, **biospheric**, **civilizational**, or
**catastrophe-active** (an open impact/LIP interval, an unfolding runaway or snowball tipping, or an
epidemic in onset, which forces the finest rate for the bounded event regardless of the others).
Sterile deep time fast-forwards on the coarse rate; interesting epochs resolve finely. The classifier
uses stable thresholds on committed aggregates with **hysteresis bands** so a marginal world does not
chatter between rates. Step size — the macro interval and the number of sub-steps — is a **pure
function of committed state and versioned constants, never of wall-clock or load** (with hysteresis),
so the whole step schedule is itself a reproducible artifact replayable from the header. Coarse
stepping is admissible only across spans that are genuinely quiescent and near-linear: no live fast
entities, no open catastrophe, no reservoir crossing a stated tipping threshold (runaway, snowball,
dynamo shutoff, tectonic-regime flip) inside the step, and no integrated flux overshooting a
reservoir; any of these forces the step to shrink so the crossing lands on a step boundary at fine
resolution rather than being jumped. A coarse step is also forbidden from **enclosing the onset of a
discrete, state-dependent catastrophe** — an impact or large igneous province firing, or an epidemic
crossing into onset — because such an event would otherwise fall in the interior of a span the
quiescent fast-forward had already committed over, skipping the very transition the
catastrophe-active class exists to capture. The scheduler may fast-forward across a span only when it
can **certify that span contains no scheduled or triggerable discrete event**: the firing times of
seed-addressed events that are pure functions of seed and committed state (impacts, LIPs) are computed
ahead and used as step-boundary constraints, and the state-dependent trigger (density-driven epidemic
onset) is bounded by a pre-check on the committed density aggregate that forces the fine rate before
onset can be reached, mirroring the tipping-line pre-shrink. Any such pending discrete-event time
**bounds the next step — the step lands on or before it** — so onset is never stepped over. This
preserves both the fine-resolution timing of the event and the determinism of the schedule, since the
bounding times are themselves deterministic functions of committed state.

All randomness is drawn from a **stateless, coordinate-addressed generator** — there is no shared
global mutable RNG stream. Every draw is a pure function of an address tuple: the seed, the version,
the tick and sub-step, the engine, the cell or civilization, and a purpose-tag. Because each draw is
addressed by *where and why* it is needed rather than by *how many draws preceded it*, **adding,
removing, or reordering a draw in one engine perturbs no other engine's values**. This is the natural
completion of read-old/write-new extended to randomness, robust to the system's own evolution.
Finally, because floating-point addition is non-associative, **every reduction and every cross-cell,
cross-population, or cross-candidate loop iterates in a fixed, stated canonical order, and every tie
breaks on a stable index**: cell loops and global sums in canonical cell-index order, neighbor and
flux loops in a fixed neighbor order, horizontal gene transfer and knowledge or belief spread in a
stable population order, multi-civilization and institution iteration in stable index and category
order, and hypothesis-search candidate enumeration and score ties on a stable candidate index. Any
parallelism uses deterministic partitioning with a fixed-order or order-independent reduction so the
result matches the serial canonical order.

Together these give the load-bearing property: **the same seed and constants produce the same
history**, independent of how any one engine is implemented, because every input is read at a defined
point in a defined order. That guarantee is **scoped per build, platform, and version**: same binary,
same machine class, same version of the math and constants yields a bit-identical history given the
ordering pins above. Absolute cross-machine bit-identity is *not* promised — compilers, optimization
levels, instruction sets, and math-library rounding differ by a unit in the last place, and a chaotic
deep-time simulation amplifies that into a different story. Holding all durable state in fixed-point
and using floating point only as transient intermediates would buy true cross-machine portability, at
a large engineering cost; it is named here only as an escape hatch should such portability ever be
required, and is not adopted now. Each upper-half engine section below reads previous-step committed
state in keeping with this rule.

## Conservation & contingency

The world is built on **conserved quantities tracked as named reservoirs**. Energy, mass,
volatiles, and the **solvent budget** (the planet's working fluid — water on an Earth-like
world, something else elsewhere) are each accounted as reservoirs with explicit fluxes
between them and explicit **terminal sinks** where they can leave the system for good. The
key climate-active volatiles — **carbon (CO2) and nitrogen**, joined once life appears by the
biogenic **free oxygen (O2)** it produces — are themselves named, mass-closed
reservoir sets, split across an atmospheric stock, a per-cell crustal stock, and a deep mantle
stock, with weathering, outgassing, and subduction moving carbon among them (detailed under
geology). The most important terminal sink is **atmospheric escape**: volatiles and solvent
lost to space do not come back. The rate of that escape is not fixed — it is **modulated by the
star (XUV), by the magnetic dynamo, and by the planet's own gravity**: high XUV and a weak or
absent field accelerate loss, a strong field and high gravity suppress it. Escape is not the only
boundary term, though: balanced against it is a **bounded exogenous delivery source** — the late
accretion and cometary-asteroidal infall that brings water and volatiles in from outside the
system, the genuine external counterpart of the escape sink, so the volatile and solvent budget
can **grow as well as bleed**. This delivery is a **seeded, deterministic, bounded** stream (the
infall times and amounts are pure functions of seed and elapsed sim-time, declining over deep
time as the young system clears, adding no new randomness), and the **impacts that geology
already fires physically deliver this exogenous fraction**, not merely shuffle the world's own
mantle store (see Geology and resources). The conserved invariant is restated to carry both
boundary terms: **total volatile, solvent, carbon, nitrogen, and biogenic oxygen — minus whatever
leaves through escape, plus whatever exogenous delivery brings in — is invariant on the global
sum** (biotic burial and oxygen production move quantity between named reservoirs, never create
it — see Life, Geology and resources), each
delivery a paired credit into the named reservoir from the declared external source exactly as
each escape is a debit to the declared sink. Conservation is a hard
constraint — nothing is created or destroyed except through a named source or sink, and a world
can genuinely run out of what it needs. Conservation is **exact by construction**:
each flux is a paired debit and credit of the *same* amount between two reservoirs or cells, so
the global sum closes identically. Over a coarse macro-step a flux is **integrated over the
longer interval** and the paired debit/credit uses that same integrated amount, so the balance
holds exactly **regardless of step size**, just as it already holds regardless of how many cells
the grid uses — step size joins cell count as a dimension the construction is invariant to. This
same step-size-independence is required of **every other accumulated-over-time quantity in the
world, not the conserved reservoir fluxes alone**: the **leaky-accumulator gates** (the sustained-
surplus accumulator that fills while surplus is present and drains slowly when it lapses — see Life),
the **soft-hazard integrals** (abiogenesis, complexity, focal-lineage, and mind-emergence hazards
accumulated over alive-time — see Life and Senses and minds), and the **standing-relations**
accumulator between civilization pairs (see Civilizations) are each integrated over the step interval
by the **same paired, closed-form discipline** as a conserved flux, including the slow drain term.
Their accumulated value over a span is therefore **invariant to how that span is subdivided** — one
coarse step and N fine steps that cover the same interval yield the same accumulated value, within the
doc's stated determinism scope (per build, platform, and version). Because the accumulation is itself
step-size-independent, the answer at any gate — *whether* a gate is crossed and the sim-time *at
which* it is crossed — does not depend on the step schedule, which closes the otherwise-circular
coupling between the schedule and the gates: the schedule is chosen from the **committed state at the
start of each step** by a conservative refining rule (a step that would carry an accumulator across
its tipping band is shrunk or bisected until the crossing lands on a step boundary), and since
subdividing the interval cannot change the accumulated total, the crossing time and the crossing
answer are both **schedule-independent** rather than artifacts of how finely the world happened to be
stepped. The
real hazard of a coarse step is overshoot, not leakage: a **step-admissibility condition** forbids
any integrated draw from pulling a reservoir, cohort, or stock below zero or jumping a stated
tipping threshold, and such a condition deterministically **shrinks the step rather than clamping
state**. The **documented-tolerance check is therefore a read-only validation assertion** — it
verifies the canonically-ordered global sum closed to within floating-point rounding and may never
clamp, rescale, or redistribute a residual, since any such correction would make state depend on
summation order and silently reintroduce order-dependence. This global-sum
discipline extends to the social layer: when a civilization loses people to war, famine, plague,
or persecution, that loss is a real subtraction from the one conserved population reservoir, not a
separate narrative ledger (see Life and Civilizations); the social engines may move and remove
population only through named demographic terms, never off-book.

The world's **load-bearing feedbacks are contingent, not guaranteed**. The climate
thermostat that buffers temperature, the magnetic dynamo that shields the atmosphere, and
**even the existence of life itself** are all stabilizing mechanisms that *may simply fail to
exist or may break*. The simulation must never assume any of them. A thermostat can be too
weak; a dynamo can shut down as the interior cools; life may never get started or may be
wiped out. Failure of a feedback is a normal, expected path, not an error state.

Conservation and terminal sinks make every world's generic long-time trajectory a slide toward a
dead state — the alive-and-complexifying phase is a transient, not an attractor. For minds to
appear at any honest rate, that transient must stay open long enough for the chain of contingent
steps to finish, so the **alive-window is a designed quantity, not an emergent coincidence**. The
ratio of the alive-window's length — the span over which the persistence hazards stay low, set by
the depletion rates against the re-injection sources the world already has (tidal heating, impact
and LIP outgassing pulses, bounded exogenous volatile delivery, post-catastrophe
carrying-capacity boosts) — to the summed time it
takes to cross abiogenesis, complexity, focal lineage, and mind is held, by the versioned
constants, so that on the **favorable sub-ensemble** of worlds the window stays stochastically
longer than the gate chain. On the unfavorable majority the window closes early and the world
dies, which is the intended dead majority. This budget is inoperable on a single global step,
which is one reason the stepping is multi-rate (see How it's modeled): the hazard accumulation of
each gate is integrated on the same clock as the engine that feeds it, so time-to-cross and the
alive-window are denominated in the same units. That this budget actually keeps the window open
often enough — and that the dead majority, the extremes, and rare minds all land at their intended
rates — is not left to faith: it is pinned to a **versioned target outcome census** and verified by a
standing run-many-seeds acceptance check (see Keep the full range reachable).

## The star and the world's place around it

A world begins with a star of a given type and mass, and a planet of a given size, mass,
and orbit, and with **whatever moons it carries** — their count and gross characteristics part of the
**once-per-run world description** set when the world is seeded, so a planet telling can report how
many moons attend it and what kind, not merely whether an eclipse can occur. These choices must be
**internally consistent**: gravity follows from mass and
size, the planet's heat and escape behavior follow from its gravity and its star, and a
star's luminosity, lifetime, and activity follow from its mass. A star's **effective
temperature and spectral band** likewise follow from its type and mass, so the *quality* of
light a world receives — not merely its total amount — is a derived stellar property carried
forward to biology. You cannot independently dial settings that contradict one another.

The star is not static. Its luminosity rises over its life, and its **activity and
high-energy (XUV) output scale with stellar type and age** — young and low-mass stars are
harsh, driving strong atmospheric escape, while quieter stars are gentler. This XUV is one of
two co-modulators of how fast a world bleeds its air: the **escape flux rises with incident
XUV but falls with the planet's own gravity (escape velocity)**, which itself follows from the
mass-and-radius consistency rule. A low-gravity world under a harsh young star desiccates and
suffocates quickly; a high-gravity world holds onto its air even in a hostile orbit. Escape is
not blind to the air it erodes, either: a **thicker atmospheric column self-shields**, so a
denser column slows its own loss while a thinned one bleeds faster, and the loss is
**species-selective**, the lightest gases escaping first while heavier ones linger — so the
column's depth and composition feed back into the escape rate that thins them, and composition
and escape **co-evolve as a loop** (the same previous-step committed column the surface
radiation dose already reads, carrying the standard one-step lag) rather than escape acting as
an external tap indifferent to the reservoir it drains. The star's
output reaches the planet as **a per-cell, time-varying insolation flux**: this flux *is* the
handoff from astronomy to climate. Geometry, axial tilt, rotation, and orbit determine how
much energy each cell receives and how it varies through the day and the year.

The orbital geometry is not frozen for the run. The **orbital elements — obliquity (axial
tilt), eccentricity, and the precession / longitude of the axis and orbit — vary slowly and
deterministically over deep time**, oscillating on long cycles seeded once at world creation,
the way a real planet's geometry wanders under the tug of its companions. This secular
variation is a **Milankovitch-like pacemaker**: it slowly reshapes how insolation is parcelled
across latitude and season, walking each cell's energy balance up and down through its
glacial and interglacial tipping bands so that the climate has an internal oscillatory forcing
beyond the monotone brightening of the star and the carbon loop. The elements vary as a pure,
bounded function of seed and elapsed sim-time — no new randomness — so the same world paces its
ice ages the same way every run.

The **habitable zone is not a hard gate**. It drifts outward as the star brightens, and
whether a particular world is habitable at a given moment is decided by the climate
thermostat and the world's own state, not by a binary in-or-out test. A world can be
nominally "in the zone" and dead, or marginal and alive.

For close-in worlds, a world's rotation is best understood as a **spin-orbit resonance ratio**
rather than a binary "locked or free." A perfectly **tide-locked** world is the 1:1 case, where
one face stays lit forever; but an eccentric close-in world can settle into a **higher resonance**
(such as 3:2), giving it a slow but genuine day. The 1:1 world is the limit where the day is
infinite, and a fast rotator is the opposite limit. For any non-1:1 resonance the substellar
point migrates across the grid at the resonance rate, so each cell's insolation flux cycles on a
long **effective solar day** instead of sitting at a fixed steady state. The fixed-face 1:1 world
must still be modeled as the distinct regimes it creates: a perpetually lit **substellar**
region, a ring-like **terminator**, and a dark, cold **antistellar** region, with the atmosphere
and solvent attempting to transport heat across them. Keeping the whole resonance continuum
reachable keeps the slow-day climates it permits inside the outcome distribution. Tidal
interaction also feeds a **tidal-heating dissipation pathway** that delivers heat into the
interior — a heat source independent of the star, though not of the planet's own decay. Like
every other source in the world, this one draws on a finite reservoir and runs down: the heat
is dissipated out of the **orbital and spin energy** that powers it, so tidal heating **damps
the eccentricity and drives the spin toward resonance** as it works, draining the very orbital
geometry that feeds it. Unless a third body or a fresh resonance re-pumps that geometry, the
tap circularizes the orbit and settles the spin, and the tidal heat wanes — the eccentricity
and resonance state evolving as a deterministic consequence of the dissipation, in keeping
with the conservation ethos that every world's heat sources deplete (see Conservation &
contingency). The same slowly evolving eccentricity is one of the orbital elements the
Milankovitch pacemaker above walks through deep time.

Observable sky phenomena are part of the world, and they are the raw material later civilizations
have to explain. The full set of witnessable sky phenomena the world already produces are real,
present events: the **diurnal cycle** (or, on a 1:1 tide-locked world, its conspicuous absence —
a sky that never turns); the **seasonal cycle** set by axial tilt and orbit; **the star itself and
the quality of its light** — its apparent size, color, and spectral band, derived from stellar type
and mass; **eclipses** where orbits and moons allow them; and, on a non-1:1 resonant world, the
**migrating substellar point** that sweeps the grid over the long effective solar day. These are
the same per-cell, time-varying patterns the astronomy and climate engines already compute — no new
physics — gathered here as the sky phenomena the science engine later draws on, each witnessable
only insofar as the lineage has a sense modality that registers it (see The science).

## The interior and deep time

Beneath the surface, the planet runs down. Its **internal heat budget — radiogenic decay
plus primordial heat plus any tidal heating, minus the heat drawn off to drive the core
dynamo, minus surface heat loss** — declines over deep
time (tidal heating can dominate and sustain the engine on close-in or high-eccentricity,
Io-like worlds long after radiogenic heat wanes), and this decline is
the **master driver** of tectonics, volcanism, outgassing, and the magnetic dynamo. As the
interior cools, all of these weaken together. The rate at which the interior loses heat is itself
**set by the tectonic regime and summed over crustal area**: a **mobile-lid** world sheds heat
efficiently, its loss scaling with the rate of crust creation and recycling across cells, while a
**stagnant-lid** world sheds heat slowly, conducting through a thick, motionless lid. Because this
regime-dependent loss feeds back into the very mantle temperature that selects the regime, the
tectonic fork is **self-reinforcing and bistable** — once a world settles into mobile or stagnant
behavior it tends to stay there, and deep-time cooling, waning outgassing, and dynamo decline all
follow the regime the world locked into.

The fork is not, however, decided purely from below. **Surface conditions feed back into which
tectonic regime the world can hold**, read from the previous step's committed surface state in
keeping with the read-old/write-new discipline (so this upward coupling carries the same
one-step lag as the radiation-dose and disease couplings, never a same-step mutual dependence).
The decisive surface input is the **presence and loading of the solvent**: a standing ocean
hydrates and lubricates the lithosphere and is what lets plates stay mobile at all, while its
mass and the sediment it carries bear on whether crust can subduct. A world that keeps a deep
ocean is **biased toward the mobile-lid regime**; a world that **loses its solvent to escape**
(a stated outcome — see Climate) loses that lubrication and is pushed toward, and can lock into,
the **stagnant-lid regime**, where the carbon loop and resource cycles run down. So the interior
remains the master driver, but the surface it produces can tip the very regime that drives it.

The young planet undergoes **bulk differentiation**, separating into core, mantle, and crust
and setting up the reservoirs that later geology draws on. From the heat budget follows the
single most consequential geological fork: the **tectonic regime**. A world may run in a
**mobile-lid** regime, with plates recycling crust and volatiles, or fall into a
**stagnant-lid** regime, with a stagnant crust and little recycling. This fork is explicit and
**gates the climate thermostat and the resource cycles** — a stagnant-lid world cannot run the
same carbon-and-volatile recycling that buffers an Earth-like climate, and its resources move
very differently.

The dynamo lives or dies on the same interior heat — indeed it is one of the **draws on the
core's heat**, since the convecting core that sustains the field is cooled by running it, so the
dynamo term sits in the interior heat budget above rather than riding along as a free passenger
of mantle cooling. Its strength **directly modulates the
non-thermal, stellar-wind component of atmospheric escape**: while the field is present it
suppresses stellar-wind stripping, and when the field weakens or shuts off as the interior cools
the stripping is enhanced. This is the Mars-versus-Earth contrast, and a deterministic route to
the thin-atmosphere extreme — tying the deep interior directly to the fate of the air, composing
with the gravity and XUV terms that draw on the same conserved volatile and solvent reservoirs.
The dynamo also **emits its field as a per-cell quantity** — the field strength and orientation
resolved across the grid (poles, equator, and the spatial variation between them), not merely a
global on-or-off level — so that the magnetoreceptive sense which reads "the dynamo's field"
(see Senses and minds) consumes a cell-resolved signal the physics actually produces, rather
than a signal asserted only at the consumer.

## Climate, air, and ocean

Climate is the meeting point of insolation, atmosphere, solvent, and interior. Each cell's
**temperature is the result of an energy balance, not an asserted value**: the cell absorbs a
share of its incoming insolation — the share set by **one minus its surface albedo** — and
**radiates heat back to space** at a rate that climbs with its own temperature, and the gap
between energy **absorbed and energy radiated** is what drives the temperature up or down. The
atmosphere's composition sets the **greenhouse** that throttles the outgoing radiation, so a
thicker greenhouse warms the surface by holding heat in; and the surface does not jump to its
balance point but lags behind it through **thermal inertia** — the heat capacity of the solvent,
ground, and air buffering the swing — so temperature is a slowly relaxing stock that integrates
the imbalance rather than a flux read off instantaneously. Where absorbed insolation exceeds
radiated heat the cell warms; where it falls short the cell cools; a steady climate is where the
two balance across the grid.

The surface **albedo is itself per-cell state with a baseline that differs by surface type** —
a dark, low-albedo **ocean** absorbing most of what reaches it, a brighter **land** surface
reflecting more, and a **bright ice or snow** surface reflecting most of all. This baseline is
what makes the **ice-albedo feedback** a real mechanism rather than an assertion: when a cell
cools enough to freeze its surface, its albedo jumps toward the ice value, so it absorbs less
insolation and **cools further** — a positive feedback that, once enough of the grid freezes,
can run away into a **global snowball**, the freeze brightening the world faster than the carbon
thermostat can warm it back. The converse closes the loop on the way out: warming melts ice back
to darker ocean or land, which absorbs more, which **warms further**, so a snowball can deglaciate
once outgassing or the brightening star pushes a margin of cells over the melting line. Albedo is
also perturbed transiently by impacts and LIPs and, later, by life and land use (see Geology,
Life, Tools).

The atmosphere does not only set the greenhouse; its **summed gas reservoirs over the surface
gravity set the per-cell atmospheric pressure** — pressure is the weight of the air column above
each cell, derived from how much gas the carbon, nitrogen, oxygen, and other reservoirs hold
divided through by gravity, not an independent dial. This is the pressure the viability window,
demography, and the body/metabolism envelope all read (see Life, Senses and minds), so as the
atmosphere thickens by outgassing or thins by escape the pressure those consumers see moves with
it.

Heat does not stay where it lands. The **solvent and the atmosphere both transport heat across
the grid**, and the transport has a stated driver: **circulation**, set in motion by the
**temperature gradient** itself — the equator-to-pole gradient on a fast rotator, the
substellar-to-antistellar gradient on a tide-locked world — which drives **winds in the air and
overturning currents in the solvent** that carry heat down-gradient from the hot cells toward the
cold ones. (This is the heat-redistributing wind the antistellar and polar cells would otherwise
lack.) Because the circulation is driven by the very gradient it works to erase, it carries a
**feedback with a sting on a tide-locked world**: if the antistellar side cools far enough, the
circulation that ferries heat to it can **weaken and collapse**, removing the transport that was
staving off freeze-out, so the dark side can freeze its atmosphere and solvent out entirely — a
self-reinforcing collapse of the very flow that prevents it. The circulation reads the previous
step's committed temperature field, so this loop carries the standard one-step lag rather than a
same-step dependence.

The atmosphere's composition sets the greenhouse, and the solvent stores volatiles and moves
heat as above.

The **climate thermostat** is the central contingent feedback, and it runs on the mass-closed
carbon loop: weathering draws CO2 down, outgassing returns it. The negative feedback that makes
it *regulate* lives in the **rate of silicate weathering**, which is **not constant but rises
with temperature and with runoff** — a hotter, wetter surface weathers silicate faster and so
draws CO2 down faster, cooling the world, while a cold or dry surface weathers slowly and lets
outgassed CO2 build back up, warming it. That temperature-and-runoff dependence is the whole
mechanism by which the loop pushes back against a forcing. Where geology supports it — a
mobile-lid world with a working volatile cycle — this carbonate-silicate exchange can buffer
temperature against the brightening star and keep the world's solvent liquid for a long time.
But the thermostat is only as strong as the geology beneath it, and it can genuinely **stall or
saturate**, and the saturation has a stated mechanism too: weathering becomes **supply-limited**
when there is no fresh exposed silicate left to weather, or **runoff-limited** when the surface
freezes and liquid runoff vanishes, so the drawdown side of the loop **stalls even where carbon
remains** — and if the carbon loop runs down outright (most plainly on a stagnant-lid world where
subducted carbon never returns) the thermostat simply has nothing left to work with and the
feedback fails. It can also be overwhelmed.
The two great failure modes must both be reachable at honest rates: a **runaway greenhouse** and
a **global snowball** that freezes it over. The runaway turns on a second, amplifying feedback
that is **tracked alongside the carbon greenhouse**: as the surface warms, more **solvent
evaporates into the air**, and solvent vapor is **itself a greenhouse gas**, so the warming
drives more vapor, which warms the surface further — a positive loop that, past a tipping point,
**boils the solvent away** (the vapor then lost aloft to escape). Habitable-zone drift, interior
decline, and escape all push on this balance.

The same stellar activity that drives escape also reaches the ground. The **stellar XUV and
particle output**, the **magnetic dynamo's field strength**, and each cell's **atmospheric
column** compose — the field and the air shielding what the star throws — to set a **per-cell
surface radiation dose**: how much high-energy radiation actually arrives at the surface of
each cell. This is the same XUV and the same dynamo that govern atmospheric escape, now read a
second time for what they do at the surface rather than the top of the air. A harsh flare star,
a dead dynamo, or a thinned atmosphere lets the dose climb; a quiet star behind a strong field
and thick air keeps it low. This per-cell dose is delivered to biology as a habitability gate
(see Life), so harsh-star and dead-dynamo branches can sterilize exposed surfaces while sheltered
or deep cells remain viable.

Volatiles and solvent are conserved and can be permanently lost. A world can dry out, suffocate,
or freeze depending on how its reservoirs and sinks play out.

The solvent is not a placeless store: its **budget sets a sea level**, and the sea level crossed
against the grid's elevation sets the **per-cell land-versus-ocean partition** — which cells are
submerged, which are dry, and where the coastline sits. Because the partition follows the budget,
**gaining, losing, or freezing solvent moves the coastline**: solvent lost to escape or locked
into ice in a glaciation drops sea level and **exposes land**, while gaining or melting it floods
land back to ocean. That moving partition feeds back through several channels, all read from the
previous step's committed state: it changes the **exposed silicate area** that drives weathering
(and thus the thermostat — see Geology), it changes the **surface albedo** as cells switch
between the ocean, land, and ice baselines above, and it changes the **count of habitable cells**
and the fraction where the solvent is actually liquid that gates life (see Life). So the solvent
budget is not merely stored; reshaping it reshapes the surface that climate and life run on.

## Geology and resources

The surface is shaped by **erosion, weathering, and sediment transport**, modeled as
**conservative per-cell transport**: material removed from one cell is carried to and
deposited in others, never lost from the rock budget except through proper sinks. Over deep
time this redistributes the surface and drives the weathering side of the thermostat. The same
transport also **carries the per-cell available-nutrient stock** (below) as an area-normalized
cell-to-cell flux — uplands weather and shed nutrient, downstream and coastal cells concentrate
it — so the nutrient that limits life is delivered to where life can use it, conserved on the
global sum except through proper sinks such as burial.

Where a biosphere exists it **reshapes this surface itself**, quite apart from any civilization's
land use. Life builds **soil** from broken rock and dead biomass, changing how a cell weathers and
holds runoff; vegetation and surface mats give a cell a **biogenic albedo** distinct from bare
land, ocean, or ice (folded into the per-cell albedo state Climate reads); biogenic **sediment and
reefs** build up crustal and coastal stock and reshape the coastline; and **bioturbation** — the
churning of surface material by living things — alters how exposed silicate weathers. All of these
are read by climate and geology from the **previous step's committed biomass and trait state**, so
the coupling carries the standard one-step lag, and each acts through the same conserved transport
and albedo state already named rather than any new off-book quantity. So a living world weathers,
reflects, and sediments differently from a sterile one of the same geology.

**Minerals and resources are held per cell**, distributed unevenly across the grid by the
world's geological history, and made available or locked away by the tectonic regime. The
resources a future biosphere or civilization can reach depend on where the geology put them.

From this mineral and element inventory geology also maintains a **per-cell available-nutrient
stock** — the limiting biological elements (such as nitrogen and phosphorus), drawn from the
per-cell mineral inventory, from weathering and volcanism, and from the already-named nitrogen
reservoir. This stock is **mass-closed**: it is drawn down as life takes it up, returned on death
and recycling, transported between cells by the sediment flux above, and conserved on the global
sum except through proper sinks. It is the geological handoff to the biosphere — the nutrient that
**co-limits primary production** alongside the available energy source (see Life), so where the
geology delivers little nutrient, production stays low however much energy a cell receives.

Carbon moves through the world as a **mass-closed loop** across these per-cell
stocks: weathering pulls area-scaled carbon from the **atmosphere into per-cell carbonate/crustal
stock**, outgassing returns carbon from the **mantle to the atmosphere**, and — only on a
**mobile-lid** world — subduction carries **crustal carbonate back into the mantle** to be
outgassed again. On a **stagnant-lid** world that return flux is effectively zero, so carbon
piles up in the crust with no way back: the loop runs down, the atmosphere thins of its
greenhouse gas, and the world drifts toward a cold trap.

Once life appears it becomes a carbon agent in its own right, and unlike its earlier balanced
uptake-and-return cycling this is a genuine **net flux**, not a wash. Photoautotrophy **fixes
atmospheric carbon into biomass**, and while most of that biomass is respired or recycled back to
the air, a **fraction is buried** — carried down as organic carbon into the per-cell crustal and
organic stock and removed from circulation for the long term. That burial is a true net debit on
the atmospheric carbon reservoir paired with a credit to the per-cell crustal/organic stock, so it
**draws down atmospheric CO2** without creating or destroying carbon — the standing composition of
the air actually shifts, where the pre-life uptake-and-return left it untouched. Life also
**enhances silicate weathering** (roots, soils, and biogenic acids accelerating the breakdown of
exposed rock), strengthening the drawdown side of the thermostat. Between burial and
weathering-enhancement, a biosphere can cool its world and pull down its greenhouse **long before
any civilization arises**, and on a mobile-lid world the buried carbon can still subduct and
eventually outgas, while on a stagnant-lid world it locks away for good. Total carbon — minus
whatever leaves through the escape sink, plus whatever exogenous delivery brings in — is invariant
on the global sum; biotic burial moves carbon between named reservoirs, it never creates or
destroys it.

Life's other lasting mark on the air is a reservoir that did not exist before it: a biogenic
**free-oxygen (O2) atmospheric reservoir**, produced as the **net byproduct of photoautotrophic
primary production** — the oxygen left over once the carbon that photoautotrophy fixed is buried
rather than respired back. This is the redox partner of biotic carbon burial: the same buried
organic carbon that draws CO2 down is what frees the matching oxygen to accumulate, so the two are
mass-coupled and the carbon loop stays closed. O2 does not build up the moment life starts. It is
first consumed by its **sinks — oxidative weathering of exposed rock and the buffering of reduced
volcanic gases** — and only **accumulates once net production outpaces those sinks**, a threshold
crossing that is a genuine **oxygenation transition** rather than a smooth ramp: while the sinks
dominate the air stays anoxic however long life has been fixing carbon, and once they are
saturated free oxygen climbs. That standing O2 then **gates aerobic metabolism and the larger
body-energy budgets it permits** (read by Life and by the body/metabolism envelope — see Life,
Senses and minds), and it stands as a **biosignature** the air carries. The O2 reservoir is itself
mass-closed: it is credited by net burial-coupled production, debited by its oxidative sinks, and
its escape to space is a terminal sink like any other, so total oxygen across air, oxidized
crust, and escape is invariant on the global sum.

Nitrogen runs its own mass-closed loop with the same discipline but different fluxes: it sits
mostly in an **atmospheric stock**, is **fixed into the per-cell crustal and biological stock**
by weathering and by life's uptake, and is **returned to the air** by outgassing and by the
decay-and-recycling of dead biomass — the same return path that releases the per-cell nutrient
stock back to the cell. As with carbon, the **mobile-lid vs stagnant-lid** fork governs whether
buried nitrogen recycles or is locked away, and atmospheric escape is its only terminal sink, so
total nitrogen minus escape is likewise invariant on the global sum. Because this same nitrogen
is a limiting nutrient (see below), its loop is what ties the air's composition to the fertility
of the ground.

Geology also acts in sudden, violent strokes. **Impacts and large igneous provinces (LIPs)**
are first-class geological and volatile agents, modeled as **seeded, deterministic events acting
on the cell grid**. They **resurface affected cells**, adding to their crustal and volcanic stock;
they **pulse the conserved carbon and nitrogen reservoirs**, injecting or releasing CO2 and
aerosols — a LIP delivers a transient outgassing surge followed by an enhanced-weathering rebound;
and they perturb albedo and weathering for a **bounded interval**. Impacts are also the channel
through which the **bounded exogenous volatile delivery** of Conservation & contingency physically
arrives: an infalling body carries a seeded, deterministic fraction of water and volatiles from
outside the system, credited into the cell's volatile and solvent reservoirs as a genuine external
source — distinct from a LIP, which only redistributes the world's own mantle store. So the volatile
budget gains here as well as bleeding to escape, and the global sum still closes because each delivery
is a paired credit from the declared external source. Only after the grid and the
volatile budget have shifted does the biological consequence follow: the resulting climate and
cell state impose **catastrophe-biased selection** on whatever life exists — episodes that kill
broadly and favor the survivors of catastrophe rather than the fittest of calm times — followed
by the rebound and adaptive radiation described under Life.

## Life

Life is **contingent and may never appear**. Its origin is gated by an **abiogenesis
precondition**: only when a world meets the necessary conditions does life have a chance to
begin, and even then it is never guaranteed. Many worlds stay sterile forever, and that is a
normal outcome. Abiogenesis is not a hard pass/fail line, though, but a **soft hazard integrated
over realized alive-time** (see How it's modeled): the per-step chance of life taking hold rises
smoothly across a band around the old threshold rather than snapping on at a cliff, and it
**accumulates over every step the world spends in favorable conditions**, so a world that is never
comfortably over the line but lingers near it for a long age earns real cumulative opportunity to
cross. Realized against the per-event, seed-addressed deterministic draw, each world sees an exact
reproducible yes-or-no while the ensemble sees a graded fraction of worlds catching — the
mechanism that widens the alive-middle from a knife-edge into a genuine basin.

The solvent is not assumed to be water. The simulation must support **non-water solvents**,
with the world's **geology and biochemistry gated by the chosen solvent** — a different
working fluid implies different chemistry, different temperatures of operation, and different
limits on what life can do. Water is one case among several, not the default. Crucially, the
chosen biochemistry must be **conditioned on the realized environment, not merely the nominal
solvent**: only a chemistry whose **stability and operating window overlaps a non-trivial
fraction of cells where its solvent is actually liquid across the relevant epoch** may take hold.
Mismatched chemistries are excluded — no water-based life on a 600 K world, no hydrocarbon life
where the hydrocarbon is gaseous. The viability test is not on temperature and solvent alone: a
cell is viable only when its **full realized physical state** lies inside the chemistry's window —
temperature, solvent phase, chemistry, and also **pressure**, **light / energy-source
availability**, and the **per-cell surface radiation dose** delivered from climate. A cell whose
radiation dose is too high — under a flare star, a dead dynamo, or a stripped atmosphere — is
sterilized as surely as one that is too hot, so the abiogenesis precondition and ongoing biosphere
persistence both read radiation, pressure, and light, not just heat and solvent. Where several
chemistries qualify in different cell bands, **distinct biospheres may arise in distinct bands**.
The chosen viability window is **recorded** across all of these axes, so that later drift along any
of them — climate, pressure, light, or radiation — can push a biosphere out of it, stressing or
extinguishing life when the world wanders outside the conditions that allowed it.

Where life does take hold, it rests on a base of **primary production (gross primary
production)**. Each cell carries a **GPP density — energy or biomass per cell-area per time —
set by its dominant *available* energy source, chosen per cell from an explicit menu**:
photoautotrophy where light penetrates, chemoautotrophy at redox or vent interfaces,
thermosynthesis, or radiolysis. Where the choice is photoautotrophy, the base of the food web is
wired directly to the star: **photoautotrophic GPP is driven by the same per-cell, time-varying
insolation flux that climate consumes**, so it inherits the diurnal, seasonal, and effective-
solar-day structure of the light, and whether photoautotrophy is even on a cell's menu is gated
by the **star's effective temperature and spectral band** — a star whose light is the wrong
quality cannot power it however bright. It is **never defaulted to photosynthesis** — a sunless
or light-forbidding world still produces a base by other means. Whatever the energy source, GPP
is **co-limited by the per-cell available-nutrient stock** that geology delivers: production
follows the lesser of available energy and available nutrient, uptake draws the nutrient stock
down, and death and recycling return it, so a cell rich in energy but starved of nutrient stays
unproductive. Photoautotrophic production is also the source of the world's two great biotic net
fluxes on the air (see Geology and resources): the carbon it fixes is mostly recycled but a
**buried fraction** durably draws down atmospheric CO2, and the **free oxygen** left over once that
carbon is buried is what feeds the biogenic O2 reservoir and its oxygenation transition. That
standing O2, once it has accumulated, **gates aerobic metabolism** — only past the oxygenation
threshold can a lineage run the higher-yield aerobic energy budget that supports larger bodies and
costlier trophic structure, so a pre-oxygenation biosphere is held to lower per-organism energy
budgets however rich its GPP. Above that base, each higher trophic level draws from the level below
it at a **bounded per-level transfer efficiency, with roughly ten percent as the qualitative
anchor**, so total heterotroph biomass in a cell is capped and **energetically pinned to its GPP**
rather than fabricated.

Births have a biological source. Each population carries a **heritable reproductive-strategy
trait-frequency**: a per-cell-area **fecundity** (clutch or brood size combined with reproductive
cadence), an **age at maturity** (the first cohort that contributes to births), and a position on
an **r- versus K-selection axis** — many cheap offspring matured early, or few expensive offspring
matured late. None of these float free of the body: the **attainable fecundity and cadence and
the age at maturity are bounded by body size and metabolic tempo** (themselves derived from
gravity, medium, thermal regime, and solvent — see Senses and minds), so small, fast-metabolizing
organisms in warm cells mature early and breed fast while large, slow-metabolizing organisms in
cold cells mature late and breed slowly. The r- versus K position is likewise **anchored to body
size and metabolic tempo** — small and fast biasing toward the r end (many cheap offspring, early
maturity, short residence), large and slow toward the K end (few expensive offspring, late
maturity, long residence) — with environmental selection then **perturbing this biological anchor**
rather than choosing freely. The **birth inflow to the youngest cohort** is this fecundity acting on
the mature cohorts, and together with the environment-and-trait mortality field and the per-cell
carrying capacity it sets the population's **intrinsic growth rate** — whose ceiling (the maximum
rate of increase a cell's population can sustain) and whose **generation time** therefore follow
from biology, not from energy and density alone: larger, slower-metabolizing organisms approach a
cell's carrying capacity more slowly, smaller faster-metabolizing ones more quickly. Lifespan
mirrors this — larger, slower-metabolizing organisms in colder cells **live longer**, lengthening
cohort residence, and carry a correspondingly **lower background senescent mortality** beneath the
environment-and-trait mortality field, while small fast warm-cell organisms turn over fast under a
higher intrinsic death floor. This realized fecundity is not fixed: it **reads the cell's per-cell
energy surplus** — the GPP-and-nutrient budget remaining after a **metabolic maintenance cost** is
paid. That maintenance cost, the upkeep per unit biomass, **scales with metabolic tempo, the cell's
thermal regime, and body size**, so warmer cells and higher-metabolism bodies spend a larger share
of the cell's energy/nutrient budget on upkeep and leave a smaller reproductive surplus, while
colder, slower-metabolism bodies bank more; the split merely partitions the existing budget into
upkeep versus reproductive surplus and creates nothing. Fecundity draws only on that surplus, so
births rise where a cell is energy-rich or under-occupied and fall under scarcity or crowding, and
they are gated down toward the edges of the recorded viability window (thermal, solvent, chemical,
pressure, light, or radiation stress). This completes a symmetric, environment-driven demography:
births up with surplus, deaths up with stress, all at the cohort and trait-frequency level with no
individuals.

Populations spread and persist according to **carrying capacity and dispersal expressed in
per-cell-area terms**: each cell can support only so much — its carrying capacity built from GPP
and the available-nutrient stock — and organisms move between cells as fluxes. Growth toward that
capacity is **density-dependent and S-shaped**: net growth slows as a cell fills, so a cell
approaches its carrying capacity on a logistic curve rather than jumping to it instantly or
climbing without bound. Nor is the climb smooth. **Disease is an explicit per-cell, density-
dependent process**: the likelihood and severity of an epidemic **rise with population density** as
crowding makes transmission easy, and the disease **propagates across the same cell-to-cell
dispersal links** that carry organisms, reading the same trait-frequencies — resistance, dispersal
range, energy needs — that the catastrophe mortality field reads. Where a civilization exists it
**feeds this process the conditions disease thrives on**: its **concentrated per-cell population
density raises transmission**, and its **long-range contact and trade links open new propagation
paths** between cells that organic dispersal alone would not connect — so a dense, trade-networked
civilization is **markedly more plague-prone** than empty biology. Crucially this stays one-directional
into ownership: **Life remains the single owner of disease and computes it once**; the civilization
engine only *supplies* the density and contact-link inputs Life reads (from the previous step's
committed state, the standard one-step lag), the exact reverse of the plague-mortality read by which
Life hands its disease result back to civilizations — civ shapes the inputs, Life owns the outcome. Disease, alongside the discrete
impact and LIP catastrophes and the famines that follow an energy-surplus collapse, makes the
trajectory **non-monotonic: boom, bust, and recovery**, dips followed by trait-frequency-biased
rebound, rather than a tidy climb. All of this is **deterministic and qualitative** — density
dependence, epidemic onset, and transmission are deterministic functions of per-cell density,
dispersal links, and trait-frequencies, with no new randomness, so the same world and seed
reproduce the same boom-and-bust history. This same **per-cell mortality field** — which already
sums environmental, disease, senescent, and catastrophe losses — is also where the social engines
deposit their deaths: war, famine, and persecution later enter as **additional named terms in this
one field** (see Civilizations), exactly as the catastrophe term already does, so the population
reservoir remains the single owner and sink of all death in the world. **Disease itself is owned
here, in Life, and computed once**: the civilization engine that treats plague as a collapse
pressure only *reads* this engine's per-cell disease mortality and never advances disease of its
own, mirroring how the surface radiation dose is produced by climate and read a second time by
biology.

Over the long run, life follows a **trajectory from microbes toward a focal species** —
the simulation begins with simple, broad microbial life and, on the rare worlds where it
happens, narrows toward the lineage that may eventually carry complexity and mind. This trajectory
runs entirely at the population and lineage level, never the individual, and turns on three
contingent steps. Like abiogenesis, each is a **soft hazard integrated over alive-time** — a graded
slope across a band around the old threshold, not a cliff — so marginal worlds yield a real fraction
that cross rather than a clean line with nothing complexifying beside it. First, a **complexity
transition** toward multicellular or aggregate organization, **gated by sustained per-cell energy
surplus** and a suitable medium, with its energy cost modulated by the world's **surface gravity**
(the single mass-radius value used for escape and the interior, now read by biology too) — where the
surplus never appears, the transition never happens. The "sustained" in *sustained surplus* is a
**leaky accumulator, not a resettable clock**: it fills while surplus is present and drains slowly
when surplus lapses, so a single boom-bust dip **dents progress without erasing it** and a
post-catastrophe surplus spike can top it over the line — the requirement to sustain surplus and the
required boom-bust history stop being in tension. Second, **diversification as branching
populations**, whose trait-frequencies diverge once cell clusters are **isolated by habitability
barriers**, with microbial **horizontal gene transfer modeled as cross-population trait-frequency
exchange that tapers as complexity rises**. Third, **focal-lineage selection keyed on emergent
traits** — information-integration capacity, sociality, manipulator capability — **rather than a
preset body plan**. None of these is a single required spine: where the world allows alternatives —
multiple per-cell energy-source menus, several qualifying chemistries in distinct cell bands, more
than one route to complexity or to a focal lineage — they stand as **parallel OR-paths**, redundant
routes any one of which advances the world, rather than one fragile AND-chain whose every link must
hold. The redundancy raises the joint chance of reaching the next stage and **serves
no-privileged-path at once**, since no single route is load-bearing. Because every step is still
gated, most biospheres never get past the microbial stage, and there is no privileged path to any
particular form.

Mass extinctions are not just an end but a turning point. A catastrophe reads the geophysical
and climate state left by an impact or LIP and acts as a **per-cell mortality field whose
intensity interacts with population trait-frequencies** — heat tolerance, dormancy, dispersal
range, energy needs — so survivors are a **biased sample**, not a random one. What follows is
**adaptive radiation**: emptied cells carry **raised carrying capacity and relaxed competition**,
and the surviving lineages' trait-frequencies **diverge to refill the vacated niches**. This
boom-after-bust, expressed entirely at the trait-frequency and per-cell-density level, is a
primary accelerant of the long biography and of the slow narrowing toward a focal species —
contingent, as always, on survivors existing at all.

## Senses and minds

When complexity does climb far enough, **minds may emerge — but rarely**. Intelligence is the
exception, not the trend. Mind emergence, like abiogenesis and the complexity transition before it
(see Life), is a **soft hazard integrated over alive-time** rather than a hard threshold: the chance
varies smoothly across a band around the old line and accumulates over the time a complex biosphere
spends in favorable conditions, realized against the per-event seed-addressed draw — so the ensemble
sees a graded, small-but-nonzero fraction of worlds cross while each single world sees an exact
reproducible outcome. The three mind types below are themselves **parallel paths, not a ranked
ladder**: solitary, hive, and diffuse each have their own emergence route and their own draw, so a
world can reach a mind by whichever the lineage's biology and sensory situation make reachable, and
no type is structurally easier than the others.

Before minds, bodies. **Body size, body plan, metabolic rate, and tolerances are not free
inventions but bounded functions of per-cell physical state**, carried as population and cohort
trait-frequencies. Characteristic achievable size scales against the world's **surface gravity** —
the same single value the mass-radius rule hands to escape and the interior, now consumed by
biology so one gravity drives all three layers rather than being computed for two and dropped by
the third; a heavy world bounds organisms small and stout, a light world permits the large and
slender. Locomotion, structural support, and sensory reach follow the **medium** — the cell's
solvent and atmosphere, their phase and density. Metabolic tempo tracks the **thermal regime** and
the **solvent's operating temperature** — the same per-cell climate temperature the viability
window reads — and metabolic rate **per unit biomass also falls with body size**, so the largest,
coldest-cell organisms run slowest and the smallest, warmest fastest. Metabolic tempo also reads
the cell's **pressure regime** — the same per-cell atmospheric pressure climate derives from the
summed gas reservoirs over gravity (see Climate, air, and ocean) — because pressure governs gas
exchange and the respiratory cost of running a body: a thin-air cell raises that cost and caps the
achievable metabolic rate, a denser column relaxes it, and the **free-oxygen level** the biosphere
has accumulated sets whether the high-yield aerobic budget is available at all (see Life). So the
body envelope consumes pressure and oxygen, not temperature alone. This body-size-and-tempo
state is not consumed by morphology and sensing alone: it is the same envelope demography reads to
set reproductive rate, generation time, lifespan, maintenance cost, and the senescent death floor
(see Life). Physical state thus sets the envelope within which form and sense can emerge.

From this same envelope comes a derived **manipulator capability** — the lineage's bounded ability
to grasp, shape, and work the world with part of its body. Like body size and the senses, it is
**not a free invention**: it is a bounded function of per-cell physical state and body plan —
gravity, medium, body size, and metabolic tempo — carried as a **cohort trait-frequency**, and it
is **explicitly allowed to be absent or weak** (a lineage may have no fine manipulators at all).
Manipulator capability is one of the emergent traits focal-lineage selection can key on (see Life),
and it is read downstream rather than asserted there: the tools a civilization can build and the
experiments it can mount both depend on what its bodies can actually manipulate (see Tools, and
The science).

Sensing is governed by a **general sense-modality rule**: a sense exists when there is a
**usable signal**, a **medium that carries it**, and a **receiver for which the cost is worth
the benefit**. Any modality — chemical, mechanical, electrical, thermal, visual — is allowed
or disallowed on these grounds for a given world and lineage, rather than assuming the
Earth-like set. Each modality's "usable signal" is a specific quantity an upstream engine
already produces, so a sense is possible only where that quantity actually exists at the cell:
**vision** reads the star's per-cell insolation within the lineage's usable **spectral band**
(no light reaching a cell — sunless ocean depth, the antistellar face, a perpetually clouded
sky — no vision); **hearing / mechanoreception** reads pressure and vibration in the cell's
**medium** (the solvent or atmosphere, by its phase and density — a near-vacuum carries none);
**chemoreception** reads chemical and redox gradients in that medium; **thermoreception** reads
the per-cell **thermal regime** and its gradients; **electroreception and magnetoreception** read
the **dynamo's field** and bio-electric gradients; **touch** reads direct mechanical contact.
A modality whose signal an engine never produces at a cell is simply unavailable there, so the
realized sense set is a consequence of the world's physical state, not a lineage's free choice. In particular, the project's "**no sound**" stance means **no audio output**
as a feature of the simulation; it does **not** mean creatures cannot hear. Hearing, as a
sense modality, is permitted by the general rule like any other.

Minds, where they arise, come in **types** with distinct emergence criteria: **solitary**
minds, **hive** minds, and **diffuse** (distributed) minds. The type is selected by explicit
**group-level drivers**, so solitary is one outcome among three rather than a silent default:
**resource patchiness and predation pressure** favor coloniality; **communication-medium
bandwidth together with population density** favors information integrated across many bodies
(hive or diffuse) over information concentrated in one body (solitary); and **reproductive
strategy and kin structure** shape how far sociality can go. Mind type is encoded as a
**group-level attribute of the population or cohort**, consistent with the no-individual rule — a
diffuse mind is naturally a population-level entity. The world's biology, ecology, and sensory
situation decide which type, if any, can emerge, and all of them must be reachable, not just the
solitary, human-like case.

## The science — discovery and being wrong

Where minds take hold, they do not merely live in the world — they try to **explain** it.
This is the heart of the thing, and it rests on one load-bearing separation between two strictly
distinct bodies of state.

On one side is the **world's hidden true state**: the actual physics, chemistry, geology,
climate, and biology variables that the lower-half engines already compute. This is the only
ground truth, and it is the simulation's private business. On the other side is each
civilization's **model of the world**: a group-level body of belief and explanation about why
the world behaves as it does. The model is a **separate stock**, and the rule that governs
everything below is that **the model may never read the true variables directly**. There is no
path by which the content of a civilization's model is simply set equal to a true quantity. This
**model-truth separation** is what makes being wrong possible at all and what makes omniscience
forbidden: a people only ever knows its model, never the world as the simulation knows it.

A civilization touches the true state only through a **perceptual gate**. It receives not the
true variables but **observations** — quantities *derived from* the true state and then
**filtered through the sense modalities the lineage actually possesses** (see Senses and minds),
extended by whatever its instruments can reach, and limited to the **phenomena its cells actually
produce** (the climate, geology, sky, and chemistry around it — including the full set of
witnessable sky phenomena gathered under the astronomy section). An observation is a **lossy,
biased reading** of the true quantity beneath it: the gate applies each modality's response shape —
a threshold below which nothing registers, a saturating ceiling, a coarse banded resolution, a lag,
a sign — so what the model fits is a degraded, possibly distorted image of the world, never the
world itself. This loss is what makes being wrong possible at all. The gate is a hard bound, the
mechanism behind "no wave without a cyclical sense": **a phenomenon that casts no signal in any
modality the lineage has produces no observation and cannot be theorized.** No observation, no
hypothesis about it; a modality the lineage lacks is a permanent blind spot. The space of models
a people can hold is bounded by the space of observations it can take, which is bounded in turn
by its realized senses crossed with its world's realized phenomena. Different senses laid over
different worlds therefore yield **genuinely different bodies of knowledge**, not the same science
reached early or late — there is no universal canon of truths waiting to be uncovered in a fixed
order.

The objects the search ranges over are **observed variables** — named channels, each one a
realized sense modality (or a built instrument) applied to a phenomenon a cell actually produces.
A lineage with a chemical sense and no light sense has a chemical-gradient channel and *no*
insolation channel at all; insolation is a permanent blind spot, not a hidden-but-known variable.
The whole channel set is exactly **(realized senses plus instruments) crossed with realized
phenomena** — emergent, never authored: nobody writes that a world has a temperature variable; a
thermal modality laid over cells that vary in temperature *produces* a thermal channel, while a
thermally flat world produces one that carries no usable structure. The channel set is **capped at
a small maximum count** per cell-civilization, admitted in a deterministic priority order by how
much structured variation each carries. Each channel keeps only a **bounded rolling summary** — a
small fixed budget of qualitative descriptors (typical level, spread, trend sign, typical level per
perceived phase) plus a tiny ring of recent exemplars for anomaly detection — never a growing log,
so the observation set a hypothesis is scored against has fixed size and **does not grow with deep
time**. Observations are held at the group level, per cell, as an aggregate stock that spreads
cell-to-cell along contact links like any other.

Knowledge itself is an **emergent generate-and-select search** over the model space, not a
scripted ladder. A **hypothesis is a representable object**: one **relation-type drawn from a
small authored grammar**, applied to a bounded-arity tuple of observed variables, carrying only
**qualitative fitted parameters** — bands and signs, never numbers — together with the
**dependency-edges** to whatever lower-level hypotheses it presupposes. Its variables are always
observation channels, never hidden quantities; **no model object has any slot that could name or
hold a true value**, so anti-omniscience is a structural fact of the object, not a runtime check.
The **only authored thing in the entire engine is the grammar of relation-types** — a small,
closed set of content-free forms: monotonic up or down, proportional or inverse, threshold or
gated, periodic, co-periodic or phase-locked, conserved or trade-off, and causal-precedence. A
relation-type is about *form*, never *content*: "monotonic-up" carries no world knowledge, and
*which* variables make it true is discovered, not authored. The grammar can never encode a specific
law such as "this warms the planet"; only the search, fed real observations, can fill in the
variables. Because the grammar is fixed and tiny but the variables are whatever a particular
lineage's senses-crossed-with-world deliver, the **discoverable space is emergent and
world-dependent** — there is no catalog of laws waiting to be rediscovered.

Hypotheses **compose into a per-cell knowledge graph** — the civilization's whole model of the
world, held as the same per-cell knowledge stock named below. Its nodes are hypotheses and its
edges are dependencies: an edge means a hypothesis is only *expressible* once the one it rests on
is held. A confirmed hypothesis may **publish a derived channel** that the search may then use — a
confirmed periodicity on a channel publishes that channel's *phase*, which alone makes
co-periodicity, phase-lock, and eventually a propagating wave expressible. So **no periodicity node
means no phase channel means a wave is literally unrepresentable** — the data-model realization of
"no wave without a cyclical sense," by which a missing sense cascades into whole missing regions of
knowledge. Graph depth and out-degree are capped by constants so derived-variable publication
cannot run away, and this graph is exactly the object that later fossilizes on collapse (see
Knowledge across the ages) — no separate knowledge representation is needed.

The civilization runs a deterministic loop over this model: it refreshes the bounded summaries
through the gate, then from the current variable set and the grammar **generates a bounded frontier
of candidate hypotheses** — restricted by the arity cap, by **graph-locality** (candidates form
among variables already linked or near in the graph and from newly-published channels, so the
search expands outward from what is known rather than rescanning the whole space), and by a fixed
candidates-per-step budget. It **scores** each surviving candidate by how well its form, read off
the bounded summaries, predicts the observations it claims to relate, and **penalizes complexity** —
a qualitative **Occam pressure** rising with arity, relation elaborateness, and graph depth, under
which a simpler account beats a needlessly elaborate one at equal fit. Every dimension that could
blow up is bounded by a stated constant — channels, arity, candidates per step, live hypotheses
(new candidates evict the lowest-scoring held node when the cap is hit), and graph depth — so cost
is flat per step and per cell, never combinatorial and never growing with deep time. The loop
carries explicit guards, all of them now structural. **Anti-authoring**: only the grammar of forms
is ever written down. **Anti-omniscience**: scoring consumes only summaries, the lossy gate is the
sole one-way bridge from truth, and no model object can hold a quantity. **Anti-stall**: any channel
carrying structured variation always yields at least a low-arity candidate the loop will confirm,
and passive observation keeps refreshing anomaly pressure even for a lineage that cannot run
experiments, so a perceiving, surplus-bearing civilization is never frozen forever at zero
knowledge. **Bounded cost**: the caps above. Between these guards, knowledge is neither handed down
as a fixed canon nor read off the world — it is searched for and selected.

A civilization need not only watch and wait. **Passive observation** takes whatever signals the
world happens to cast; an **experiment** is an institution-level action that **deliberately
produces a phenomenon** in order to generate **discriminating observations** — observations that
separate rival accounts faster than waiting ever could. This is the difference between empirical
science and mere natural history. Experiment is gated by the lineage's **tools and manipulator
capability** (see Tools and Senses and minds — a people that cannot work the world cannot stage a
probe) and remains bound by the perceptual gate: an instrument or an experiment can sharpen,
extend, or reach otherwise-unavailable signals, but **only within modalities the lineage already
possesses**; no instrument manufactures a sense the species does not have. Producing a phenomenon
is a physical act, so an experiment is **not epistemics-only**: deliberately producing it writes a
**small, conserved perturbation into the true per-cell state** — a local heat, emission, or
material draw debited from the same named reservoirs the bulk Tools fluxes use and balanced on the
global sum, never an off-book effect — alongside the observation it routes back. The footprint is
bounded and small, but the social→physical pathway is no longer the bulk Tools fluxes alone: an
experiment leaves a real, conserved mark on the world it interrogates.

What a civilization knows is steered, before any testing, by what it **believes**. The slow,
deep **worldview** beneath its culture (see Belief and culture) acts as a **group-level prior over
the model space** — itself a small trait-frequency over **stances toward relation-types and
variable-classes** (favoring cyclic explanations, distrusting action across non-adjacent cells,
treating certain variable-classes as inert), so a candidate's "qualitative compatibility" is a
defined match between its form and variable-classes and those stances. That compatibility
multiplies into its selection weight, and a candidate that falls below an **entertainment floor**
is **dismissed before it is ever tested**. A people hardened into **dogma** carries a higher floor
and so refuses accounts a more flexible people would weigh. This prior modulates **selection weight
only** — never the observation scoring, which preserves the anti-omniscience guard — and it is what
lets two civilizations facing the **same evidence reach different accounts of it**.

"Confirmation" in this world is **provisional adequacy, not truth**. A "confirmed" explanation, a
"consensus," is only the *current best-supported account* — it carries a **support level** and an
**entrenchment**, never a truth flag. Entrenchment is a held quantity that **grows with how long a
consensus is held and how much downstream knowledge, technology, and institution comes to rest on
it**, and it **raises the margin a rival account must beat to overturn it**. Correction is therefore
a **race**: accumulating **anomaly pressure** — observations the consensus predicts poorly — against
**entrenchment plus the worldview floor**. That anomaly pressure has **two sources, not one**:
experiment produces discriminating observations faster, but **passive natural-history observation
alone also mounts pressure** on a poorly-predicting consensus, just more slowly — so a lineage that
cannot run experiments (manipulator-poor, hive, or diffuse) still accumulates the counter-force and
is never structurally frozen into permanent dogma. A lightly entrenched belief under mounting
anomalies is overturned; a deeply entrenched belief behind a high floor can be carried for ages, or
never fall at all. Entrenchment is not a one-way ratchet: beyond overturn it also carries a **slow
deterministic decay** so the ossification ratchet always has a counter-force for every lineage, not
only for peoples rich enough in tools to experiment their way out — keeping the whole thing
deterministic while never letting lock-in become structurally permanent.

Being wrong is thus part of the story, not a failure of it. Under **sparse observations a
wrong-but-adequate model can win** — it predicts the little that is actually seen — and **persist**
through entrenchment until richer data finally overturns it, or until the civilization falls. On
collapse, surviving fragments of the model stock can **fossilize into myth**, handed down to whoever
comes after (see Knowledge across the ages).

All of this is carried at the **group and institution level** — what a people collectively
understands, what its schools and orders hold to be so — never as the insight of any single scholar,
in keeping with the aggregate rule (an institution is a group-level aggregate, a named distribution
such as the share of a people organized into schools or orders, not an enumerated roster). The model
is held as a **per-cell knowledge stock** — a trait-frequency-like body of held explanation, one per
civilization — that **spreads cell-to-cell** along the same contact and dispersal links that carry
populations, exactly as horizontal gene transfer does in Life: isolated cell clusters can diverge,
and what is lost on collapse can be lost in particular cells. The whole loop is a deterministic
function of held observations, the worldview prior, and entrenchment, all read from the previous
step's committed state: the same world and seed reach the **same discoveries, the same errors, and
the same overturnings, every time**.

## Belief and culture

Alongside what a civilization knows runs what it **believes**, and belief moves in two layers
at two speeds. Beneath everything sits a slow, deep **worldview** — the largely unspoken sense
of what kind of place the world is and what sort of explanation feels plausible at all. This
worldview is the **prior the science engine reads** (see The science): its qualitative
compatibility with a candidate explanation multiplies into that explanation's selection weight,
and a candidate that falls below an **entertainment floor** is dismissed before it is ever tested.
This is the precise lever behind "biases what a people will even entertain," and it is what lets
two civilizations facing the same evidence lean toward different accounts of it. The coupling runs
both ways: science names the worldview as an input, and belief names the floor it sets. Above the
worldview moves a faster-changing **religion** — the layer that supplies identity, belonging, and
the lines that **divide one group from another**.

How rigid that floor sits is governed by a derived **dogmatism** — a group-level trait-frequency,
not a flourish. Dogmatism **rises under rigidity-associated conditions** — prolonged stability or
isolation, repeated external threat, and the entrenching weight of past success — and **falls under
discrediting shocks** that expose a belief as wrong, all read from the same success, failure, and
collapse state that drives the rest of belief drift. This one quantity is read in two places at
once: it **raises the science entertainment floor** above (a dogmatic people refuses accounts a
flexible one would weigh), and it feeds the **ossification and zealotry collapse path** in
Civilizations. A culture that hardens into dogma can refuse the very discoveries that would have
saved it, **ossify, and die** of its own rigidity.

Belief is not fixed. It **drifts as a society succeeds, fails, and collapses** — prosperity,
catastrophe, and decline each push a people's worldview, religion, and dogmatism in their wake.
The **cultural and belief distance** between two groups is load-bearing — together with resource
pressure at the frontier it governs whether contact turns to **trade or to war** (see
Civilizations). Belief also acts on behavior **beyond that pairwise distance term**: the worldview
and religion carry a group-level **cooperation-versus-conflict disposition** that tilts a people's
**war-versus-trade bias** independent of how distant the other party is (a belligerent or insular
creed leans toward war, an open or mercantile one toward trade) and shapes its **reproductive
strategy** — pushing the heritable fecundity Life carries toward higher or lower birth output (a
pronatal or expansionist worldview lifting births, an ascetic or stability-prizing one damping
them). These are read from the previous step's committed belief state and act through the
encounter bias and the demographic terms Life already owns — no new finer state — so "identity and
belonging" is a stated driver of cooperation, conflict, and demography, not merely a label feeding
the distance term. All of this is carried as **group-level population trait-frequencies** held as
**per-cell stocks** that propagate cell-to-cell along the same contact and dispersal links that
carry knowledge — the distribution of belief across a people and across its territory — never as
the conviction of any individual, per the aggregate rule, and it unfolds deterministically from the
previous step's committed state.

## Civilizations

Civilizations arise not from crowding but from **plenty**. The trigger is a **sustained per-cell
energy/biomass surplus above maintenance** — the very surplus Life already computes after the
metabolic upkeep cost is paid (see Life) — accumulated across a **contiguous cluster of cells**.
That a focal species also grows **dense enough** is a secondary necessary condition, not the
trigger; density at capacity is the *famine* condition that ends a civilization, not the one that
begins it, so emergence and collapse read opposite cell states and no run is funnelled into a
rise-and-immediate-fall arc. Sustained surplus frees labor from subsistence, surplus permits
**specialization**, and specialization grows **institutions and social complexity**. Social
complexity and **cohesion** are carried as **group-level aggregates** — not enumerated bodies —
that grow from surplus and from the lineage's mind-type and communication drivers (see Senses and
minds, so hive, diffuse, and manipulator-poor lineages do not silently inherit a human-like
institutional default) and **erode under sustained stress**.

An **institution** is itself a **group-level aggregate** — a named distribution, such as the share
of a people organized into schools, orders, or temples — never an enumerated roster of bodies. Any
institution or leader promoted to individual treatment **counts against the bounded "notable
figures" budget**; there is no back-door to individual-level tracking.

Civilizations hold **territory** not as a binary set of cells but as a **per-cell, area-normalized
influence/control stock**, one per civilization. Expansion and contest are a **conservative
cell-to-cell influence flux**, and **frontiers are gradients** in that stock — advancing and
receding across the grid like any other transported quantity, cell-count-independent exactly as
heat and sediment are. The flux has a stated **driver**, not merely a shape: it is **powered by the
per-cell energy and resource surplus** behind the frontier and **checked by scarcity** ahead of it,
read from the previous step's committed surplus state. Influence advances out of cells carrying
spare surplus — the same plenty that founds a civilization now funding its expansion — and stalls or
recedes where the surplus is exhausted or the destination is barren, so a people grows while it can
feed the growth and contracts when it cannot, rather than the influence stock drifting on its own. A civilization's **knowledge and belief** ride the same machinery: per-cell
(or per-territory) trait-frequencies that propagate cell-to-cell along the same contact and
dispersal links (see The science, Belief and culture). "Two peoples touch" means **grid adjacency
in the influence stock**, nothing more.

They run their course, fall, and are succeeded: sometimes **side by side** as rivals sharing a
world, sometimes **one after another** down the same ground, the way Babylon rose where Sumer had
been. Where several civilizations act in the same step, they are resolved in a **canonical
deterministic order** — a stable civilization index — and every contested cell in a **stable cell
order**, with all pairwise contact and influence flux read from the **previous step's committed
state** (the read-old/write-new discipline applied one level down — see How it's modeled). So a
contested cell's partition is a deterministic function of the prior step's influence stocks, never
of iteration order, and territory and population are neither double-counted nor dropped.

When two peoples meet, the encounter — **trade or war** — is decided by **both** the **cultural and
belief distance** between them (and their kinship) **and** the **resource pressure at the frontier**:
the per-cell surplus or scarcity of the contested cells together with the **resource
complementarity** of the two territories. High distance and high frontier scarcity push toward
**war**; complementarity and low distance push toward **trade**. This replaces any vague "rivalry
pushed too far" with explicit determined state, so **culturally similar neighbors can fight over
scarce land, water, or minerals** while **culturally distant peoples can trade because both profit**.

A trade outcome **realizes that profit** rather than merely recording a stance: it **moves
resources and knowledge between the two peoples** as conserved cross-civilization fluxes, read from
the previous step's committed state. The complementarity that motivated the trade — one people rich
where the other is poor — drives a **conservative transfer of the per-cell mineral and resource
stocks** from surplus territory toward scarcity (debited from one civilization's cells and credited
to the other's, balanced on the global sum, never created), and a **flow of knowledge-graph nodes**
along the contact link, the same cell-to-cell knowledge spread that already operates within a people
now crossing between two. So a trade contact feeds back into both civilizations' **resource,
population, and knowledge state** — easing the scarcity that drove it, spreading capability between
partners — closing the trade side of contact exactly as war's losses already close into the mortality
field and territory moves by influence flux. War remains the destructive counterpart; trade is no
longer a dead-end diplomatic accumulator.

Beneath this per-encounter binary lies a slower, persistent backdrop: a per-civ-pair **standing
relations** state (the pair's **diplomatic stance**), a **leaky accumulator** that builds from the
history of repeated trade-or-war outcomes between the two peoples — warming with sustained trade,
cooling with repeated conflict, and draining slowly back toward neutral when contact lapses. It is a
**group-level aggregate of the pair**, not a per-individual state and not a new finer granularity:
one stance per ordered or unordered pair of civilizations, accumulated from the binary outcomes the
encounter model already produces. The binary trade-or-war decision still happens **per encounter**;
standing relations is its **accumulated memory**, and as a leaky accumulator it obeys the same
step-size-independence discipline as the other accumulators in the world (see Conservation &
contingency), so one coarse step and several fine steps over the same span of contact history leave
the stance at the same value. The stance is read back as one of the inputs to subsequent encounters
— a pair long warmed by trade is biased toward trade again, a pair hardened by repeated war toward
war — but it never overrides the per-encounter resource-and-distance reading; it only tilts it. The
human-facing band labels a telling puts on this stance — **rivalry**, **neutral**, **trade-partner**,
**alliance**, and "**trade route**" for a sustained trade-partner link — are **renderer-side,
after-the-fact named bands over the aggregate stance**, the same idiom as the tech-tier and cosmology
naming (see What you get out of it), **not new typed kernel facts**: the kernel carries one
continuous stance per pair, and the bands are drawn over it downstream of the record.

Civilizations end in three distinct, mechanically separate ways, all expressed as cell-and-group
changes. A **fracture** is a deterministic split driven by lost cohesion or doctrinal distance: the
influence cell-set and the belief trait-frequencies **divide into side-by-side rivals**. A
**collapse** is driven not by any single sufficient cause but by **accumulated stress across
multiple coupled pressures relative to the civilization's resilience** — resilience built from its
**surplus reserve**, its **cohesion and complexity**, and its **belief-flexibility** (the inverse of
dogmatism — see Belief and culture). A single shock is usually survivable; only **compounding**
stresses bring a civilization down, and a stressed people may instead **contract, relocate, or
reform its beliefs and recover** — survival, adaptation, and recovery are first-class outcomes
alongside fracture and collapse, so the long-lived and resilient civilization the non-collapse
distribution requires stays reachable. When a collapse does occur it **vacates cells, drops
complexity, and leaves an inheritance deposit** (see Knowledge across the ages). A **succession** is
a **surplus-gated re-founding** on cells that still carry such a deposit.

The pressures that drive collapse are read, never re-invented: **famine** when a cell's energy
surplus and GPP fail and the climate turns against them (see Life and Climate); **war**;
**stagnation** or **zealotry** when belief ossifies (see Belief and culture); **plague**;
**resource exhaustion** when the civilization's own draw-down has drained the per-cell mineral and
resource stocks it depends on (see Tools) below the level its institutions and population need — the
debit Tools already takes from the conserved stocks, now **read back as a named collapse pressure**
in its own right, so a people that mines the ground beneath it to nothing feels it as stress rather
than only indirectly through famine; and **disaster** when an impact or large igneous province
reshapes their cells (see Geology and resources). Two of these read a single owning engine rather than running their own copy: **plague**
*reads* the per-cell disease mortality that Life owns and computes once (the civilization engine
advances no disease of its own), and **disaster** reads the existing impact/LIP path — exactly as
the surface radiation dose is produced by climate and read a second time by biology.

Crucially, the civilization engine keeps **no private death ledger**. All social mortality —
**war, zealotry/persecution, famine, plague** — is returned to the **one conserved per-cell
population and cohort reservoir from Life**, entered as **additional named terms in the same
per-cell mortality field** that already carries the environmental, disease, senescent, and
catastrophe losses (see Life). **Displacement** of refugees out of contested or collapsing cells
moves population as a **conserved cell-to-cell flux**, never a vanish-and-reappear. Everything
balances on the **global population sum each step**: the social engines may write into the Life
mortality field and move population by flux, but may not create or destroy a single head off-book,
closing the population → civilization → population loop.

Territory and **influence move as cell-to-cell fluxes** — frontiers advance and recede across the
grid like any other transported stock. A civilization's **notable leaders** — a founder, a
conqueror, a reformer — may be the bounded **"notable figures"** exception promoted to individual
treatment for narrative color (counting against that budget); everything else is statistics over
groups. The whole rise, persistence, and fall is **deterministic**, read each step from the
previous step's committed state.

## Tools and the shape of progress

A civilization's technology grows from three things at once, none of them a free dial: what it
**understands** (its science), what its **body can build** (its body plan, its **manipulator
capability**, and its mind type, all *read* from Senses and minds — where the manipulator capability
is derived as a bounded cohort trait-frequency that **may be absent**, so a people with no fine
manipulators or no integrated way to coordinate labor builds differently than one with both), and
what its **world offers** (the per-cell minerals and resources that geology happened to lay down,
from Geology and resources — a people can only forge what the ground beneath them provides).

There is **deliberately no single ladder of progress**, and a capability is **not an authored tree
node on a menu**. It is **unlocked, the same way GPP is derived from insolation, by reading existing
state**: a **knowledge-graph node** (a held relation, or a small subgraph, over *manipulable*
observed variables — see The science) crossed with **manipulator capability** (can the body act on
the variables that relation links? — see Senses and minds, where the manipulator capability may be
absent) crossed with **per-cell resources** (does the cell supply the material those variables are
realized in? — see Geology and resources). All three are read, never chosen. So **"combustion" is
not a menu entry**: it is whatever capability emerges when a lineage holds a subgraph relating a
fuel channel, an oxidizer channel, and an ignition-precedence relation, **and** has ignition-capable
manipulators, **and** sits on cells that supply the fuel and oxidizer. The unit that gates a
capability is therefore a **graph node, not a named category** — combustion, living chemistry, fields
or resonance, the pull of tides, the gift of starlight, and "**others not yet named**" are **not an
enumerated menu the engine selects from** but only **illustrative examples of characters a world's
development might be named for in hindsight**. Each is whatever capability emerges from the same
coincidence of subgraph, body, and resource, so the list is a set of after-the-fact labels, never a
precondition any of which the engine reaches for first. "**Others not yet named**" thus stops being
an admission of an open authored list and becomes a **guarantee**: any subgraph of manipulable-variable
relations a world makes discoverable, crossed with a body that can act and a cell that can supply,
**is** a foundation. The set is open because the *world* is open, not because an author keeps adding
rows — which is what makes "no single ladder" a fact mechanized **by the graph**, not asserted in
prose. A world's development **character** — what we would call its combustion-road or tide-road or
field-road — is accordingly a **templated view over whichever subgraph the civilization actually
discovered and exploited**: it is **named in the record after the fact** by a template over that
subgraph — a view over the canonical record, consistent with prose-from-templates and never an LLM
(see What you get out of it) — and is **never an authored precondition chosen from a list**. Naming
happens *after* discovery, downstream of the record, not before it. **Multiple foundations may coexist, and none is ever assumed** — there is no
default to combustion. A world that cannot make fire does not climb the same rungs late; it takes an
entirely **different road**, named for what it actually discovered rather than scored against a
universal yardstick. Because the foundations differ, the **ultimate fates differ too**: there is no
one shared singularity that all roads approach, only the destination each particular foundation
permits. Nothing here may privilege a **fire-and-industry arc** as the real or default path; that
privileging is exactly the collapse the non-collapse requirement forbids (see Keep the full range
reachable).

Technology does not only draw on the world — it **acts back on it** as conservative fluxes. A
civilization's tools impose a per-cell **resource draw-down** that depletes the conserved mineral and
nutrient stocks, **emissions** that pulse the conserved carbon and nitrogen reservoirs (the way a LIP
does — see Geology and resources, Climate), and **land use** that alters per-cell biomass and albedo.
Each is drawn from a named reservoir and balanced on the global sum, so technology is a conserving
consumer and producer, never a free effect, and a civilization can genuinely exhaust the ground
beneath it. Land use reaches past the bulk biomass scalar into the **lineage and trait-frequency
structure Life carries**: by converting or hunting a cell's habitat a civilization can drive
**other lineages locally extinct** — pushing their per-cell trait-frequencies and populations down,
through Life's own mortality field and conserved on the population sum — or **domesticate** a lineage,
raising the focal people's effective surplus by binding a useful lineage to its cells. So the social
layer's biotic footprint is the **trait-frequency biosphere Life actually tracks**, not only a biomass
number, with Life still the owner of every population it adjusts and the global sum still closing.

Accumulated knowledge and technology also **feed back into survival**, closing the loop that
surplus opens — for the loop runs not only surplus → knowledge but **knowledge → survival → more
surplus**. Held capabilities, read from the previous step's committed knowledge-and-capability state
(so this carries the standard one-step lag, never a same-step dependence), act back on the same Life
quantities that demography already owns: agriculture and husbandry **raise the per-cell carrying
capacity** above what raw GPP and nutrient alone would set, medicine **lowers the disease term in
Life's one mortality field**, and defensive and engineering capability **blunts a named hazard** —
softening the famine, disaster, or plague pressure a cell would otherwise suffer. None of these
creates population or energy off-book: they reshape the carrying-capacity ceiling and the
named mortality terms Life already owns, so the population reservoir stays the single sink and the
flux stays conserved. This is the engine the long-lived, capability-rich civilization needs — a
people that learns can lift its own ceiling and damp its own deaths, not merely consume — so a
civilization is no longer a pure consumer doomed to stagnate or fall.

Tools are also what let a civilization do more than watch. An **experiment** is an institution-level
action **gated by the lineage's tools and manipulator capability** (a people that cannot work the
world cannot stage a probe): it targets a chosen perceivable phenomenon-class and yields a sharper or
otherwise-unavailable observation, raising the rate at which anomaly pressure discriminates among
rival accounts (see The science). Instruments **extend but never escape** the perceptual gate — they
sharpen, deepen, or reach faint signals only **within modalities the lineage already possesses**, and
can never manufacture a sense the species does not have.

## Knowledge across the ages — inheritance and myth

When a civilization falls, **most of what it knew is lost**. What degrades is not some separate
narrative of "knowledge" but the very **per-cell model/knowledge stock** the science engine built
(see The science) — the held body of explanation, placed on the grid — so the object that fossilizes
is exactly the object discovery produced. Knowledge passes **imperfectly**, and the three-way
partition is a **deterministic function of stated collapse-time state**, not an arbitrary split.
Each body of knowledge is sorted by its **institutional breadth** and its **material or
infrastructure dependence** (see The science — broadly-held, low-dependency knowledge versus narrow
or infrastructure-bound knowledge) crossed with the **collapse severity**, the **survivor fraction**,
and the **time since collapse**. Broadly-held, low-dependency knowledge **survives intact and
usable**. Narrow or infrastructure-dependent knowledge is **misunderstood or corrupted** in the
handing-down, half-remembered and half-wrong. The rest **degrades into myth and folklore** — stories
and observances whose original meaning is gone, carried forward not as understanding but as inherited
shape. Because the stock is per-cell, what survives and what is lost can differ cell to cell, and a
collapse leaves an **inheritance deposit** on the cells it vacates for a later succession to re-found
upon (see Civilizations).

That myth does not merely sit; it is **injected into the successor's worldview trait-frequency** (see
Belief and culture) and so feeds back as a **prior over the next civilization's model space** (see
The science) — closing the cross-age loop in which myth becomes worldview becomes the bias on which
hypotheses the heirs will even entertain. The next civilization builds its own knowledge atop that
uncertain, mythologized foundation, seeded with figures and fears it can no longer explain.

So the **species carries on across the rise and fall of many civilizations**. The species is the
hero of the long story; the civilizations are its **chapters**, each inheriting a degraded fraction
of the last. This inheritance is tracked at the **group and institution level** — what survives in a
people's collective keeping, an institution being a group-level aggregate and never an enumerated
roster — never per scholar, and it runs **deterministically** from the previous step's committed
state.

## What you get out of it — the record and its tellings

A run produces a faithful **record of everything that happened** — every stock and flux, every
discovery and war and collapse, across the whole life of the world. This record is the
**canonical product**; everything else the program shows is a **view over it**, never a separate
truth. From the record the program renders several tellings of the one history.

There is a **written history**: the story of the planet, then of the species, then a **chapter
per civilization** — its rise, its discoveries, its beliefs, its wars, its fall, and the heirs it
left — together with **maps of who lived where** across the cell grid as territory and influence
shifted, and a **highlight reel** of the moments that mattered. There is a **live view** you can
watch as the world unfolds in motion. And there is a **prose telling** for anyone who would rather
read the whole thing as a tale.

That prose is **assembled from templates and grammars**, **not generated by a language model** —
consistent with the standing rule that the simulation contains no AI or LLM of any kind (see
Non-goals and constraints). Because the record is canonical and the tellings are only views over
it, the same story can always be **replayed and retold exactly**, in keeping with determinism — but
"replayed" covers two distinct guarantees that must not be conflated. To **reproduce** a history is
to **re-run the simulation from its header alone — the seed and the constants** — and arrive at the
identical record; the stored record is redundant for this, because compositional determinism (see
How it's modeled) makes the re-run exact. To **re-render** is to regenerate any telling — written
history, live view, prose — **from the stored record without re-running** the simulation, which is
how the program shows the story quickly. The two carry different determinism exposure: **re-render**
is deterministic by construction — a lossless record passed through a fixed-order template-and-grammar
pass, with none of the floating-point deep-time chaos that reproduce runs through — while
**reproduce** is deterministic **per build, platform, and version** (see How it's modeled). So the
record's **header is the complete and only source of run-determining inputs**: it carries the seed,
*all* the versioned constants, and a **version/build/platform fingerprint**, and a record is
reproducible only under the build that produced it. Both tellings are exact, and they cross-check
each other: a stored record must be **bit-identical to one produced by re-running from its header on
the same build and machine class**. That same-build equality is what makes the determinism guarantee
auditable rather than merely asserted.

### The render feed — what the simulation exposes to its tellings

The tellings do not reach into the running simulation. Every renderer — the **live view**, the
**prose telling**, the **post-run written history** — consumes the **canonical record**, or a
faithful **streamed projection of it** (a line-by-line event view emitted as the world advances),
and never the live internal sim state. The feed is therefore the record, in motion or at rest; it
is **strictly read-only**, and no renderer may ever write back into the world. This is the
pure-view invariant of the record (see above), restated for the interface layer: a telling is a
view, never a second source of truth, and a viewer can never perturb the history it is watching.

Because a telling must be re-renderable and verifiable, **any streamed or serialized form of the
feed carries the record header** — the seed, *all* the run-determining constants (among them the
grid's cell count and resolution, and the engine evaluation order and version), and the
**version/build/platform fingerprint** (see What you get out of it). A bare stream of events with
its header stripped is not a faithful projection. Carrying the header is what lets a telling be
re-rendered and cross-checked against a reproduce-run, and it scopes determinism per build,
platform, and version for the interface exactly as the rest of the spec scopes it.

This forces a clean split between two kinds of input. Only the **seed and the run-determining
constants in the header** shape the world and its history; everything a renderer chooses about
*how* to show that history is **display-only and may never alter the run**. Display pacing, the
size of a projection or viewport, color, glyph alphabet, and units are presentation choices that
leave the record untouched. In particular, **the simulated cell count is a run constant carried in
the header**, while any viewport or canvas size a renderer rasterizes the grid into is display-only;
a viewport is a projection of the equal-area cell grid (see How it's modeled), never an override of
it. No display knob can be in the run-determining set without breaking both determinism and the
pure-view invariant.

What the feed exposes are **views and derivations over the aggregate engine state and the knowledge
graph**, surfaced for rendering — not new authored kernel facts, and never finer than the
cell/aggregate granularity the rest of the simulation holds to. Everything is a group-level,
aggregate fact, with the single exception of the deliberately **bounded notable-figures cast** (see
How it's modeled). Concretely, the feed exposes:

- the **once-per-run world and planet description** — including the planet's **moon count and the
  gross characteristics** of its moons — and the **species description**, the static framing a
  telling sets the scene with;
- the **per-cell aggregate map fields** a spatial view needs — surface phase and temperature, the
  **land-versus-ocean partition and coastline** the solvent budget's sea level sets, surface albedo,
  the **atmospheric composition including the biogenic free-oxygen level** (and the oxygenation
  transition as a beat), producer biomass, population against carrying capacity, civilization
  influence and territory, and nomadic presence — read as the same per-cell stocks the engines
  already own, not recomputed;
- the **significant timestamped events and beats** — civilization founding and collapse, contact,
  war and peace, the **standing-relations stance between civilization pairs and its significant
  changes** (a pair warming into a durable trade partnership, or cooling into rivalry — over which a
  telling lays the renderer-side rivalry / neutral / trade-partner / alliance and "trade route"
  bands), catastrophes, technology and capability unlocks, the science-and-knowledge
  lifecycle (relations confirmed, overturned, transmitted, mythologized), culture and worldview
  drift, speciation and extinction, and the notable figures within the bounded cast;
- the **after-the-fact templated naming and development-"character" labels** applied over the
  discovered subgraph and the realized history (consistent with the no-LLM, template-and-grammar
  rule) — names for the planet, species, civilizations, and figures, and qualitative archetype
  labels, all derived from the record rather than authored into the kernel.

Time in the feed is **sim-time**, consistent with multi-rate epoch stepping (see How it's modeled).
Events and fields are stamped on the master sim clock: during fast-forwarded sterile epochs the feed
advances in large sim-time leaps, while during fine active epochs it advances in small steps. Because
the feed exposes sim-time directly, a renderer can **pace its display independently of the variable
sim-time-per-step** — a live view can dwell on an eventful millennium and skim a quiet eon without
the sim's step schedule dictating its rhythm.

So that a telling can seek and re-render without re-running, the feed and record carry **periodic
keyframes** alongside the event stream (consistent with the record being event-and-keyframe based).
A keyframe is a complete enough snapshot that any moment can be reconstructed and re-rendered
directly — the re-render half of the reproduce-versus-re-render distinction (see above) — so a viewer
may jump to an age and see its map and state without replaying the history that led there. "Complete
enough" means the snapshot carries every aggregate field a telling reads — the per-cell stocks the map
shows, the per-cell knowledge graph that is the civilizations' accumulated science and capability
state, the standing-relations stances, and the bounded notable-figures cast — so that seeking to a
keyframe reconstructs not just the map but the science, relations, and cultural state of that moment.
Anything finer than this aggregate state is never required, since no telling renders below it.

Finally, the simulation's progress and the record it writes are **independent of any live display's
pacing**. A slow viewer never corrupts the run and is never allowed to make it buffer without bound:
where a live channel backs up, the simulation **paces or blocks against it** rather than growing
memory unboundedly, but the **written record is always complete and canonical** regardless of whether
anyone is watching or how fast. Display and history are decoupled; the record is the durable truth and
the live feed is only its fastest telling.

## Keep the full range reachable — the non-collapse requirement

The system **must not collapse toward an Earth-like default**. This is a primary requirement,
not a nicety. The intended **outcome distribution** is explicit, and it is not left as adjectives:
it is promoted into a **target outcome census** — a versioned table of the fractions the seed
ensemble is *required* to produce, each with a tolerance:

- **Most worlds end up dead or simple** — sterile, frozen, boiled, or permanently microbial.
- **Complex life without minds is its own outcome class** — worlds that cross the complexity
  transition into rich multicellular biospheres but never reach intelligence carry their own named
  census row and target band, distinct from both the microbial-forever floor and the rare mind
  endpoints.
- **The extremes occur at real, non-negligible rates** — runaway greenhouses, snowball
  glaciations, tide-locked worlds, stagnant-lid worlds, alternative (non-water) biochemistries,
  and hive and diffuse minds must each show up across many runs, each listed **separately** in the
  census with its own small-but-nonzero target.
- **Intelligence is rare**, and human-like solitary intelligence is only one of several rare
  endpoints — each rare endpoint, intelligence included, carries a **rarity budget**: a small target
  share *and* a "**≥ once per N seeds**" floor that makes "rare but reachable" a **checkable
  acceptance property** rather than a hope, bounded away from zero by construction.

The census is what makes the distribution real rather than aspirational, and it rests on four
mechanisms that together **defeat the multiplicative collapse** that would otherwise drive every run
to all-dead. First, the gate sensitivities (each soft hazard's band center and width, see Life and
Senses and minds) and the seed-prior spreads (see How it's modeled) are **calibrated once, at build
time, against the census**: a **large seed ensemble is run, the realized distribution over outcome
classes is measured**, and these sensitivities and spreads are **tuned as versioned constants** until
the realized distribution falls inside the target bands and meets every rarity floor — after which
they are **frozen**. The fit is on the **joint pass-rate to minds, not each gate in isolation**:
because the target is the end-to-end census it can loosen early gates and tighten late ones (or the
reverse) so the *product* of conditional crossing rates lands on the small-but-nonzero intelligence
budget, explicitly to defeat the multiplicative collapse that independently chosen per-gate
thresholds would produce. Calibration is never a per-run knob — it sets versioned constants and adds
**no runtime randomness**, so determinism and no-per-run-tuning are untouched. Second, that joint
rate is calibrated **conditional on the survivors, not the full ensemble**: because the favorable
seed draws (a good volatile budget, a mobile-lid heat endowment, a habitable-zone orbit) **travel
together** through one correlated world, the worlds reaching the complexity gate are already those
carrying sustained surplus and the worlds reaching mind emergence are already complexity-bearing, so
later gates are conditioned on the surviving favorable sub-ensemble and the joint reach-rate is a
product of conditional rates over that pre-selected sub-ensemble — orders of magnitude larger than a
product of marginal rates over random worlds. Third, the favorable routes run as **parallel OR-paths**
(multiple energy-source menus, multiple qualifying chemistries, three mind types, multiple
technological foundations), a redundant network rather than one fragile AND-spine, raising the joint
reach-rate while serving no-privileged-path. Fourth, the alive-window-versus-gate-chain budget (see
Conservation & contingency) keeps the alive transient **stochastically longer than the summed
gate-crossing time on the favorable sub-ensemble**, so a gate that is "passable in principle but
never in time" — a silent multiplicative zero — is removed.

Once frozen, the census becomes a **standing acceptance test**, the thing that turns "keep the full
range reachable" and "no Earth-like-default collapse" from intentions into checkable properties. The
test is a **run-many-seeds census check**: a large ensemble of seed-addressed runs is executed, the
realized distribution over outcome classes is tabulated, and the test **fails if that distribution
drifts outside any target band or if any rarity floor — intelligence and each promised extreme,
"≥ once per N seeds" — goes unmet**. Any change to the constants must re-pass it, so a drift toward an
Earth-like default or a quietly vanishing extreme is caught rather than shipped. The census is run
over **seed-addressed runs**, so it adds **no runtime randomness** and the underlying determinism
stands: each run in the ensemble is the same exact, reproducible history it would be on its own, and
the census merely reads across many of them. No-privileged-path is part of what the test checks —
**per-path census parity** below means each named extreme and each mind type must independently clear
its own band and floor, so the ensemble cannot pass by funnelling worlds onto a single easy route.

No-privileged-path survives this widening because the widening is built to be **path-blind**. Every
gate's hazard is shaped on the **same family of curve** against a **shared, path-agnostic yardstick**
(distance into the favorable region, normalized identically for each branch), so no branch is handed
an easier band by hand. The census enforces **per-path parity**: it lists each named extreme and each
mind type separately, each with its own small-but-nonzero target the calibration must hit, so the
overall intelligence budget cannot be satisfied by letting one easy route (solitary, water-based,
manipulator-rich) dominate — a "loosest gate wins" funnel shows up as a census miss and is corrected
at build time. Each chemistry, mind type, and foundation draws its hazard quantile from its **own**
seed-addressed coordinate, so no path inherits another's luck. And the seed prior's **straddle
requirement is symmetric about every boundary**: it must place non-trivial mass on *both* sides of
each gate's band, **including the un-Earth-like side** — low-mass harsh stars, high and low gravity,
non-water solvents, stagnant-lid heat endowments, eccentric resonance ladders — so a prior that
quietly concentrates toward the temperate-water-solitary corner is a defect the census catches. The
widening makes the basins wider without making the Earth-like basin wider faster.

The straddled primitive priors above cover the **physical** forks, but the late biological and social
forks the parity floors also demand width on — **which mind type** a lineage reaches (solitary, hive,
diffuse) and **which technological foundation** a world takes — are not physical primitives and would,
without their own width source, be a mere deterministic image of the physical-prior distribution,
leaving a parity floor (a non-negligible diffuse-mind fraction, say) asserted but unreachable. Each
such late branch point therefore carries its **own stated source of seed-driven width at the fork**: a
**seed-addressed straddle of the fork's own group-level drivers** — for mind type, the
patchiness-and-predation, communication-bandwidth-times-density, and kin-structure drivers (see Senses
and minds); for foundation, the body-times-resource-times-subgraph coincidence (see Tools) — drawn at
its own coordinate so the realized world straddles the driver boundary that selects among the paths,
not merely the physical boundaries upstream of it. And calibration is given a **handle on these late
forks directly**: the **per-path hazard band centers and widths for mind type and foundation are
themselves versioned calibration constants**, tuned against the census exactly as the physical-gate
sensitivities and seed-prior spreads are, so the build-time fit can widen an underpopulated path's band
until its parity floor is met rather than having no constant to turn. The parity floors are thereby
**reachable by construction**, not asserted against a distribution the calibration cannot reshape.

The same expectation applies to the *shape* of a population's history. Growth must be
**density-dependent and non-monotonic**: an S-shaped approach toward carrying capacity, broken by
the dips of disease, famine, and catastrophe, so a biosphere's record reads as boom, bust, and
recovery. A smooth, unbroken climb to a full world — or a population that snaps instantly to its
carrying capacity — is a defect, not a success.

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
  history — bit-identical **per build, platform, and version** (same binary, same machine class),
  not as an absolute cross-machine guarantee; fixed-point durable state is named only as an escape
  hatch should true cross-machine portability ever be required (see How it's modeled). Determinism
  is a load-bearing property of the whole system, not an option.
