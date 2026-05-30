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
key climate-active volatiles — **carbon (CO2) and nitrogen** — are themselves named, mass-closed
reservoir sets, split across an atmospheric stock, a per-cell crustal stock, and a deep mantle
stock, with weathering, outgassing, and subduction moving carbon among them (detailed under
geology). The most important terminal sink is **atmospheric escape**: volatiles and solvent
lost to space do not come back. The rate of that escape is not fixed — it is **modulated by the
star (XUV), by the magnetic dynamo, and by the planet's own gravity**: high XUV and a weak or
absent field accelerate loss, a strong field and high gravity suppress it. Conservation is a hard
constraint — nothing is created or destroyed except through a named source or sink, and a world
can genuinely run out of what it needs. Conservation is enforced on the **global sum across all
cells each step within a documented tolerance**, and cell-to-cell transport moves area-normalized
stocks so the balance holds exactly regardless of how many cells the grid uses.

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
suffocates quickly; a high-gravity world holds onto its air even in a hostile orbit. The star's
output reaches the planet as **a per-cell, time-varying insolation flux**: this flux *is* the
handoff from astronomy to climate. Geometry, axial tilt, rotation, and orbit determine how
much energy each cell receives and how it varies through the day and the year.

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
interior — a heat source independent of the star and the planet's own decay.

Observable sky phenomena are part of the world: a **diurnal cycle**, and **eclipses** where
orbits and moons allow them, exist as real, witnessable events.

## The interior and deep time

Beneath the surface, the planet runs down. Its **internal heat budget — radiogenic decay
plus primordial heat plus any tidal heating, minus surface heat loss** — declines over deep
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

The young planet undergoes **bulk differentiation**, separating into core, mantle, and crust
and setting up the reservoirs that later geology draws on. From the heat budget follows the
single most consequential geological fork: the **tectonic regime**. A world may run in a
**mobile-lid** regime, with plates recycling crust and volatiles, or fall into a
**stagnant-lid** regime, with a stagnant crust and little recycling. This fork is explicit and
**gates the climate thermostat and the resource cycles** — a stagnant-lid world cannot run the
same carbon-and-volatile recycling that buffers an Earth-like climate, and its resources move
very differently.

The dynamo lives or dies on the same interior heat. Its strength **directly modulates the
non-thermal, stellar-wind component of atmospheric escape**: while the field is present it
suppresses stellar-wind stripping, and when the field weakens or shuts off as the interior cools
the stripping is enhanced. This is the Mars-versus-Earth contrast, and a deterministic route to
the thin-atmosphere extreme — tying the deep interior directly to the fate of the air, composing
with the gravity and XUV terms that draw on the same conserved volatile and solvent reservoirs.

## Climate, air, and ocean

Climate is the meeting point of insolation, atmosphere, solvent, and interior. The incoming
per-cell flux warms the surface; the atmosphere's composition sets the greenhouse; the
solvent moves heat around the grid and stores volatiles.

The **climate thermostat** is the central contingent feedback, and it runs on the mass-closed
carbon loop: weathering draws CO2 down, outgassing returns it. Where geology supports it — a
mobile-lid world with a working volatile cycle — this carbonate-silicate exchange can buffer
temperature against the brightening star and keep the world's solvent liquid for a long time.
But the thermostat is only as strong as the geology beneath it, and it can genuinely **stall or
saturate**: if the carbon loop runs down — most plainly on a stagnant-lid world where subducted
carbon never returns — the thermostat simply has nothing left to work with and the feedback
fails. It can also be overwhelmed.
The two great failure modes must both be reachable at honest rates: a **runaway greenhouse**
that boils the solvent away (with the vapor then lost to escape), and a **global snowball**
that freezes it over. Habitable-zone drift, interior decline, and escape all push on this
balance.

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

## Geology and resources

The surface is shaped by **erosion, weathering, and sediment transport**, modeled as
**conservative per-cell transport**: material removed from one cell is carried to and
deposited in others, never lost from the rock budget except through proper sinks. Over deep
time this redistributes the surface and drives the weathering side of the thermostat. The same
transport also **carries the per-cell available-nutrient stock** (below) as an area-normalized
cell-to-cell flux — uplands weather and shed nutrient, downstream and coastal cells concentrate
it — so the nutrient that limits life is delivered to where life can use it, conserved on the
global sum except through proper sinks such as burial.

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

Carbon (and nitrogen) move through the world as a **mass-closed loop** across these per-cell
stocks: weathering pulls area-scaled carbon from the **atmosphere into per-cell carbonate/crustal
stock**, outgassing returns carbon from the **mantle to the atmosphere**, and — only on a
**mobile-lid** world — subduction carries **crustal carbonate back into the mantle** to be
outgassed again. On a **stagnant-lid** world that return flux is effectively zero, so carbon
piles up in the crust with no way back: the loop runs down, the atmosphere thins of its
greenhouse gas, and the world drifts toward a cold trap. Total carbon, minus whatever leaves
through the escape sink, is invariant on the global sum.

Geology also acts in sudden, violent strokes. **Impacts and large igneous provinces (LIPs)**
are first-class geological and volatile agents, modeled as **seeded, deterministic events acting
on the cell grid**. They **resurface affected cells**, adding to their crustal and volcanic stock;
they **pulse the conserved carbon and nitrogen reservoirs**, injecting or releasing CO2 and
aerosols — a LIP delivers a transient outgassing surge followed by an enhanced-weathering rebound;
and they perturb albedo and weathering for a **bounded interval**. Only after the grid and the
volatile budget have shifted does the biological consequence follow: the resulting climate and
cell state impose **catastrophe-biased selection** on whatever life exists — episodes that kill
broadly and favor the survivors of catastrophe rather than the fittest of calm times — followed
by the rebound and adaptive radiation described under Life.

## Life

Life is **contingent and may never appear**. Its origin is gated by an **abiogenesis
precondition**: only when a world meets the necessary conditions does life have a chance to
begin, and even then it is never guaranteed. Many worlds stay sterile forever, and that is a
normal outcome.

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
unproductive. Above that base, each higher trophic level draws from the level below it at a
**bounded per-level transfer efficiency, with roughly ten percent as the qualitative anchor**, so
total heterotroph biomass in a cell is capped and **energetically pinned to its GPP** rather than
fabricated.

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
range, energy needs — that the catastrophe mortality field reads. Disease, alongside the discrete
impact and LIP catastrophes and the famines that follow an energy-surplus collapse, makes the
trajectory **non-monotonic: boom, bust, and recovery**, dips followed by trait-frequency-biased
rebound, rather than a tidy climb. All of this is **deterministic and qualitative** — density
dependence, epidemic onset, and transmission are deterministic functions of per-cell density,
dispersal links, and trait-frequencies, with no new randomness, so the same world and seed
reproduce the same boom-and-bust history.

Over the long run, life follows a **trajectory from microbes toward a focal species** —
the simulation begins with simple, broad microbial life and, on the rare worlds where it
happens, narrows toward the lineage that may eventually carry complexity and mind. This trajectory
runs entirely at the population and lineage level, never the individual, and turns on three
contingent steps. First, a **complexity transition** toward multicellular or aggregate
organization, **gated by sustained per-cell energy surplus** and a suitable medium, with its
energy cost modulated by the world's **surface gravity** (the single mass-radius value used for
escape and the interior, now read by biology too) — where the surplus never appears, the
transition never happens. Second, **diversification as branching
populations**, whose trait-frequencies diverge once cell clusters are **isolated by habitability
barriers**, with microbial **horizontal gene transfer modeled as cross-population trait-frequency
exchange that tapers as complexity rises**. Third, **focal-lineage selection keyed on emergent
traits** — information-integration capacity, sociality, manipulator capability — **rather than a
preset body plan**. Because every step is gated, most biospheres never get past the microbial
stage, and there is no privileged path to any particular form.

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
exception, not the trend.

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
coldest-cell organisms run slowest and the smallest, warmest fastest. This body-size-and-tempo
state is not consumed by morphology and sensing alone: it is the same envelope demography reads to
set reproductive rate, generation time, lifespan, maintenance cost, and the senescent death floor
(see Life). Physical state thus sets the envelope within which form and sense can emerge.

Sensing is governed by a **general sense-modality rule**: a sense exists when there is a
**usable signal**, a **medium that carries it**, and a **receiver for which the cost is worth
the benefit**. Any modality — chemical, mechanical, electrical, thermal, visual — is allowed
or disallowed on these grounds for a given world and lineage, rather than assuming the
Earth-like set. In particular, the project's "**no sound**" stance means **no audio output**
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
This is the heart of the thing. A civilization observes what is around it, forms
**hypotheses** about why the world behaves as it does, **tests** those hypotheses against
what it can actually witness, **confirms** the explanations that hold, **refines** them as
new observation accumulates, **entertains competing explanations** at once, and now and
then **overturns an old consensus** when a better account arrives. It need not only watch
and wait: a civilization can **build experiments** to probe the world deliberately, posing
questions to nature rather than only receiving its answers.

What a civilization *can* discover is hard-bounded by what it can **perceive**. The sense
modalities a lineage actually possesses (see Senses and minds) set the edge of the knowable:
a people draws its picture of reality only from the signals its bodies receive, so a species
that never senses anything cyclical can no more conceive of a wave than a sightless one can
conceive of color. Discovery is bounded a second time by the **world itself** — the climate,
geology, sky, and chemistry the civilization happens to live among supply the phenomena there
are to be explained at all. Different senses laid over different worlds therefore yield
**genuinely different bodies of knowledge**, not the same science reached early or late. There
is no universal canon of truths waiting to be uncovered in a fixed order.

Being wrong is part of the story, not a failure of it. Civilizations **hold mistaken
beliefs**, argue over them, build on them, and sometimes carry them for ages before a rival
account unseats them — and sometimes never do. Knowledge is carried at the **group and
institution level** — what a people collectively understands, what its schools and orders
hold to be so — never as the insight of any single scholar, in keeping with the aggregate
rule. The whole process is **deterministic**: the same world and seed reach the same
discoveries, the same errors, and the same overturnings, every time.

## Belief and culture

Alongside what a civilization knows runs what it **believes**, and belief moves in two layers
at two speeds. Beneath everything sits a slow, deep **worldview** — the largely unspoken sense
of what kind of place the world is and what sort of explanation feels plausible at all. This
worldview **biases the science engine above**: it shapes which hypotheses a people will even
entertain and which it will dismiss before testing, so two civilizations facing the same
evidence can lean toward different accounts of it. Above the worldview moves a faster-changing
**religion** — the layer that supplies identity, belonging, and the lines that **divide one
group from another**.

Belief is not fixed. It **drifts as a society succeeds, fails, and collapses** — prosperity,
catastrophe, and decline each push a people's worldview and religion in their wake. A culture
that hardens into **dogma** resists new ideas: it can refuse the discoveries that would have
saved it, **ossify, and die** of its own rigidity. The **cultural and belief distance** between
two groups is load-bearing — it governs whether contact turns to **trade or to war** (see
Civilizations). All of this is carried as **group-level population trait-frequencies** — the
distribution of belief across a people — never as the conviction of any individual, per the
aggregate rule, and it unfolds deterministically.

## Civilizations

Where the focal species grows **dense enough** — where per-cell population density presses
against the carrying capacity built from GPP and nutrient (see Life) — **civilizations arise**.
They run their course, fall, and are succeeded: sometimes **side by side** as rivals sharing a
world, sometimes **one after another** down the same ground, the way Babylon rose where Sumer
had been. Each civilization holds **territory** as a set of cells on the grid, and carries its
own **institutions and leaders**, its **beliefs** (see Belief and culture), its **knowledge**
(see The science), and its **tools** (see Tools and the shape of progress).

Civilizations are not static. They **expand across cells** and so come to **meet their
neighbors**; where two peoples touch, the **cultural and belief distance** between them — and
their kinship — decides the encounter, turning to **trade** in peace and to **war** when
rivalry is pushed too far. They **fracture from within** when cohesion is lost or a doctrinal
split runs too deep. And they **collapse**: from **famine** when a cell's energy surplus and GPP
fail and the climate turns against them (see Life and Climate); from **war**; from **stagnation**
or **zealotry** when belief ossifies (see Belief and culture); from **plague**, carried by the
same density-dependent disease process that runs through Life; or from **disaster** when an
impact or large igneous province reshapes their cells (see Geology and resources). Territory and
**influence move as cell-to-cell fluxes** — frontiers advance and recede across the grid like any
other transported stock. A civilization's **notable leaders** — a founder, a conqueror, a
reformer — may be the bounded **"notable figures"** exception promoted to individual treatment for
narrative color; everything else is statistics over groups. The whole rise and fall is
**deterministic**.

## Tools and the shape of progress

A civilization's technology grows from three things at once: what it **understands** (its
science), what its **body can build** (its body plan, its manipulators, and its mind type, all
from Senses and minds — a people with no fine manipulators or no integrated way to coordinate
labor builds differently than one with both), and what its **world offers** (the per-cell
minerals and resources that geology happened to lay down, from Geology and resources — a people
can only forge what the ground beneath them provides).

There is **deliberately no single ladder of progress**. A world that cannot make fire does not
climb the same rungs late; it takes an entirely **different road**. Development rests on whatever
**foundation the world provides** — combustion on one world, living chemistry on another, fields
or resonance, the pull of tides, the gift of starlight, others not yet named, and combinations of
these — and the record should **recognize and name the character** of the road a given
civilization took rather than scoring it against a universal yardstick. Because the foundations
differ, the **ultimate fates differ too**: there is no one shared singularity that all roads
approach, only the destination each particular foundation permits. Nothing here may privilege a
**fire-and-industry arc** as the real or default path; that privileging is exactly the collapse the
non-collapse requirement forbids (see Keep the full range reachable).

## Knowledge across the ages — inheritance and myth

When a civilization falls, **most of what it knew is lost**. Knowledge does not pass cleanly to
whoever comes after; it passes **imperfectly**. Some survives intact and usable. Some is
**misunderstood or corrupted** in the handing-down, half-remembered and half-wrong. And some
**degrades into myth and folklore** — stories and observances whose original meaning is gone,
carried forward not as understanding but as inherited shape, seeding the next civilization's
**worldview** (see Belief and culture) with figures and fears it can no longer explain.

So the **species carries on across the rise and fall of many civilizations**. The species is the
hero of the long story; the civilizations are its **chapters**, each inheriting a degraded,
mythologized fraction of the last and building its own knowledge atop that uncertain foundation.
This inheritance is tracked at the **group and institution level** — what survives in a people's
collective keeping — never per scholar, and it runs **deterministically**.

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
it, the same story can always be **replayed and retold exactly**, in keeping with determinism. The
record together with its **header — the seed and the constants** — is sufficient to **reproduce or
re-render the entire story** from nothing else.

## Keep the full range reachable — the non-collapse requirement

The system **must not collapse toward an Earth-like default**. This is a primary requirement,
not a nicety. The intended **outcome distribution** is explicit:

- **Most worlds end up dead or simple** — sterile, frozen, boiled, or permanently microbial.
- **The extremes occur at real, non-negligible rates** — runaway greenhouses, snowball
  glaciations, tide-locked worlds, stagnant-lid worlds, alternative (non-water) biochemistries,
  and hive and diffuse minds must each show up across many runs.
- **Intelligence is rare**, and human-like solitary intelligence is only one of several rare
  endpoints.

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
  history. Determinism is a load-bearing property of the whole system, not an option.
