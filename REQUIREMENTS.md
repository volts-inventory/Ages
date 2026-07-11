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
Promotion when the global cast is full is **comparative, not first-come**: each figure carries a
**significance** — a derived scalar read **only from contemporaneous, previous-step-committed state**,
with **no forward-looking term** — and a candidate whose significance exceeds the
**lowest-significance live figure in an already-failing civilization** may trigger a
**deterministic preemptive retirement** of that figure to make room. The definition is **explicitly
non-teleological**: significance is the magnitude of the figure's mark **on state already committed at
confirmation time** — the influence-stock delta attributable to the figure's institution, the
knowledge-graph entrenchment of a node at the step it is confirmed, the collapse-severity at a fall —
and **never** reads downstream consequence (how much later history comes to rest on the figure),
because such a read would let the **future** decide promotion, break read-old/write-new, and bias the
cast toward large, long-lived, Earth-like-trajectory civilizations and conquest/founder archetypes,
privileging one civilizational form against the non-collapse requirement. To the same end the
comparison is **normalized per mind-type and per civilization-form** before figures contend for the
shared budget, so the cast budget is **not structurally biased toward conquest-and-founder
archetypes**: a diffuse-mind or hive lineage's figures are scored against their own form's scale and
cannot be starved by the larger raw influence deltas a dense conquest-state throws off. The
normalization denominator is a **versioned per-form constant** — fixed exactly like the census
per-form bands, **not the form's contemporaneous realized distribution** — so that normalization
removes the conquest bias **without** introducing an inverted, live-composition-dependent counter-bias
(a flourishing-epoch form deflating its own figures against a large live denominator, coupling
promotion to the ensemble's current composition). Reading a versioned constant also keeps the
normalization cleanly within the previous-step-committed / read-old discipline rather than reading a
live realized scale. The **per-civ cap is reserved**
so that a crowded epoch can never starve a live civilization below its guaranteed allotment: preemption
draws only against figures above that floor. When a promotion is deferred rather than granted, the
candidate's **significance score is emitted on the promotion-deferred event**, so the allocation is
auditable from the record rather than silent.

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
same world every time — quantile-addressing a fixed distribution, never live randomness. The
**seed→prior quantile-inversion path itself — the inverse-CDF, `erfinv`, `log`, and any iterative
root-finder it uses — runs under the same pinned-libm and floating-point discipline as the step
kernel** (see How it's modeled: determinism scope), and any iterative inverse-CDF uses a **fixed
iteration count, never a tolerance-based loop** whose iteration count could vary across builds, so the
expansion is bit-reproducible within the doc's determinism scope just as the step kernel is.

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
  it carries an intrinsic one-step lag rather than seeing the same-step value. Naming this honestly:
  fixed-order read-old/write-new across engines is **first-order (Lie–Trotter) operator splitting**,
  and its inter-engine lag injects an **O(Δt) schedule-dependent error** — the same order this doc
  forbids for intra-engine accumulators (the inadmissible first-order Euler above). The "step is fine
  enough that the lag is immaterial" claim is therefore not left to prose but **bounded by a
  coupling-CFL admissibility constraint**, parallel to the `rΔt` ceiling: for each tightly-coupled
  engine pair, **macro-Δt × coupling-rate must stay below a versioned ceiling**, so the splitting lag
  is a stated upper bound on the macro-step rather than an asserted irrelevance — any pair that would
  exceed its ceiling forces the step to shrink. For the **tightest pairs — climate↔biology and the
  climate↔geology thermostat** — the split may instead be made **symmetric (Strang) or
  predictor–corrector** to drop the coupling error to **O(Δt²)**; this is named as the available
  refinement, the coupling-CFL ceiling being the floor under either choice. The same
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
exactly one named epoch class — **sterile-quiescent**, **biospheric-quiescent**, **biospheric-active**,
**civilizational**, or
**catastrophe-active** (an open impact/LIP interval, an unfolding runaway or snowball tipping, or an
epidemic in onset, which forces the finest rate for the bounded event regardless of the others).
The **biospheric** class is split in two because a life-bearing world spends most of its history not at
the fine rate but cycling endogenously on a bounded attractor (the host-pathogen and trophic limit cycles
of Life): **biospheric-active** is the fine rate for a biosphere trending toward a regime change, and
**biospheric-quiescent** is a coarser **fast-tier** macro-step for a biosphere proven to be resting on a
bounded limit cycle (detailed below). Sterile deep time fast-forwards on the coarse rate, and quiescent
microbial eras fast-forward on the fast tier; interesting epochs resolve finely. The classifier
uses stable thresholds on committed aggregates with **hysteresis bands** so a marginal world does not
chatter between rates. Step size — the macro interval and the number of sub-steps — is a **pure
function of committed state and versioned constants, never of wall-clock or load** (with hysteresis),
so the whole step schedule is itself a reproducible artifact replayable from the header. Two distinct coarsenings must not be conflated: the **coarse RATE** is the sterile fast-forward,
licensed by **no live fast entities**, while the **fast-TIER coarsened macro-step** is the
biospheric-quiescent fast-forward, licensed instead by the **bounded-attractor certificate** (detailed
below). The "no live fast entities" gate governs the coarse rate **only**, and must not be misread as
forbidding the biospheric-quiescent class — a biospheric-quiescent world by definition **has** a live
fast entity (the endogenous oscillator), and is coarsened on the fast tier precisely because that
oscillator is certified ON a bounded attractor, not because it is absent. The coarse RATE
is admissible only across spans that are genuinely quiescent and near-linear: no live fast
entities, no open catastrophe, no reservoir crossing a stated tipping threshold (runaway, snowball,
dynamo shutoff, tectonic-regime flip) inside the step, and no integrated flux overshooting a
reservoir; any of these forces the step to shrink so the crossing lands on a step boundary at fine
resolution rather than being jumped. A stiff tipping crossing is landed on a step boundary by a
**two-stage rule** that reconciles the boundary requirement with the classifier's hysteresis-banded
operation. **(1) A pre-shrink** triggered by the classifier's **outer hysteresis band** — a band
that opens *before* the physical threshold, with margin — drops the world into the fine rate ahead of
the crossing, so the threshold is approached only inside the fine regime; this outer/pre-shrink band
is itself among the **versioned hysteresis constants** alongside the inner classifier bands.
**(2) Within the fine regime**, the step is **bisected on the physical threshold** so the crossing
lands exactly on a boundary. Bisection is invoked **only after** the pre-shrink has guaranteed a
**monotone, single-crossing approach** within the (now fine) step. This presumes a **transient stiff
crossing** — runaway, snowball onset, dynamo shutoff, inner-core nucleation, tectonic-regime flip —
whose approach *is* monotone once the pre-shrink has dropped the world into the fine rate; for these,
a non-monotone driver that could re-cross within one step is handled by widening the **pre-shrink
margin** until the approach is monotone at the fine rate, never by asking bisection to resolve
multiple crossings. But a genuinely **oscillatory driver** — orbital/Milankovitch-forced
glacial–interglacial tipping, where the seeded pacemaker walks a cell's energy balance back and forth
across its tipping band — has **no finite monotone margin**: widening the pre-shrink only admits more
oscillation, so these two cases are handled differently rather than forced through the same single
crossing. A transient stiff crossing **bisects** as above; **oscillatory band-residence** is instead
**routed to the catastrophe-active fine rate for the entire duration of band residence** — the world
runs at the finest rate while any cell sits within the tipping band and is released only when it
clears the band's hysteresis margin — rather than asking bisection to resolve a single crossing that
does not exist. To keep the widen step finite, the pre-shrink margin is widened by at most a
**versioned, bounded number of doublings**; if the approach is still non-monotone at the last
doubling, or the admissible step has reached the **step-floor**, the **floor fallback is forced
fine-rate band-residence, never bisection** — the monotone-single-crossing precondition is *checked*,
with fine-rate residence as its defined failure path, so the floor never leaves bisection's
precondition violated with undefined behavior. A coarse step is also forbidden from **enclosing the onset of a
discrete, state-dependent catastrophe** — an impact or large igneous province firing, or an epidemic
crossing into onset — because such an event would otherwise fall in the interior of a span the
quiescent fast-forward had already committed over, skipping the very transition the
catastrophe-active class exists to capture. The scheduler may fast-forward across a span only when it
can **certify that span contains no scheduled or triggerable discrete event**: the firing times of
seed-addressed events that are pure functions of seed and committed state (impacts, LIPs) are computed
ahead and used as step-boundary constraints. The state-dependent trigger — density-driven epidemic
onset — is **not** certifiable from a start-of-step density pre-check, because the disease reservoir is
a fast, lagged, **endogenous host-pathogen oscillator** (see Life): a cell that begins a coarse span
sub-threshold can cross into onset and run a whole boom-bust pulse *within* the span, so an
instantaneous committed-density check certifies "quiescent" while the lagged trajectory goes over the
pulse the span just stepped past. The certificate therefore does **not** rest on that pre-check.
An instantaneous committed-density pre-check therefore cannot license a coarse step over a populated
cell, and a blanket **"coarse stepping is inadmissible over any span containing a populated cell"**
would be sound but would defeat the multi-rate architecture exactly where it is most needed: the
host-pathogen oscillator **cycles endogenously** and is present on a quiescent life-bearing world, so a
cell above the disease threshold is **perpetually past onset and already cycling** — it never returns
sub-threshold for a density pre-check to clear, and the forward-reachability escape hatch (which licenses
a coarse step only when no reachable trajectory can *reach* onset) never fires for an already-oscillating
cell. Pulling the fine rate wherever a populated cell exists would thus force fine-rate stepping across
the **entire multi-Gyr microbial era of every life-bearing world** (~1e7–1e8 fine sub-steps), negating
the deep-time fast-forward this architecture exists to provide for the most common world class
("permanently microbial"). The certificate is therefore stated as a **positive proof of bounded-attractor
residence**, not as a density pre-check: a populated cell is **biospheric-quiescent** — and admits the
coarser **fast-tier** macro-step — only when it is **provably ON its bounded limit-cycle attractor**:
the oscillator's amplitude and period sit within versioned bounds, with **no monotone trend toward any
tipping band, no onset of a new regime, and no scheduled or triggerable discrete event reachable in the
span** (the same forward-reachability envelope — a Lipschitz/interval bound on the *maximum attainable*
prevalence over the span, not the instantaneous committed density — gating reachability). For such a
cell the fast-tier step applies the **precomputed cycle-averaged net effect of the oscillator** —
a **cycle-average accumulator** — rather than resolving each individual boom-bust cycle. This is
**not** an exact closed-form `expm1` analogue of the leaky-accumulator: the leaky-accumulator closed
form is exact only because it is a **linear constant-coefficient ODE**, whereas the host-pathogen
(SIRS-type) and trophic (Holling / Lotka–Volterra) oscillators are **nonlinear limit cycles with no
closed-form cycle-average in the expm1 family**. Instead the bounded-attractor certificate establishes
that the cell rests on a bounded attractor whose **amplitude and period lie within versioned bounds**,
and over a coarsened fast-tier span the accumulator applies a **deterministic, versioned,
tabulated/precomputed cycle-averaged net effect** — a deterministic function of the **certified
attractor parameters (amplitude, period) and the cell's aggregate state**, evaluated from the versioned
amplitude–period bounds of the certified bounded attractor, not from a closed-form expm1 expression.
A coarsened span is generally a **non-integer number of periods**, so the **partial-period boundary
residual is bounded by the admissibility discipline (to ε_tol)**, exactly as for the other
step-size-invariant accumulators. The integrated effect is applied as a **paired transfer** of the
conserved per-cell population invariant (prey-debit == consumer-credit + nutrient-recycle-credit)
whose **amount is step-size-invariant** — one coarse fast-tier step equals the N fine sub-steps it
replaces to ε_tol (see Conservation & contingency). The instant the cell trends
toward a tipping band, toward the onset of a new regime, or makes a discrete event reachable, it reverts
to **biospheric-active** and the fine rate, under the **same pre-shrink / hysteresis discipline** that
governs tipping-band approach: the outer band opens before the physical crossing, so the revert to fine
rate precedes the trajectory leaving the attractor. This **restores the deep-time fast-forward over
quiescent microbial eras while preserving the correctness guarantee** — no boom-bust pulse or threshold
crossing is ever stepped over, because only a cell verified ON a bounded attractor with **no reachable
crossing** is coarsened, and its effect over the span is applied via the precomputed cycle-average accumulator rather than skipped.
The coarse step is licensed by the positive bounded-attractor certificate, **never** by "quiescent
density" alone. Any pending discrete-event time **bounds the next step — the step lands on or before
it** — so onset is never stepped over. This preserves both the fine-resolution timing of the event and
the determinism of the schedule, since the bounding times, the attractor-residence certificate, and the
reachability envelope are themselves deterministic functions of committed state.

All randomness is drawn from a **stateless, coordinate-addressed generator** — there is no shared
global mutable RNG stream. Every draw is a pure function of an **address struct with pinned field
widths**: the seed, the **draw-schema version**, the macro-tick, a **hierarchical sub-step
coordinate** (below), the engine, **separate non-overlapping coordinate fields for cell-index and
civilization-index** (never a shared "cell-or-civ" slot), and a purpose-tag. The struct's keyspace
is **collision-free by construction** — each axis occupies its own field width wide enough for its
domain, and the address is fed to a **counter-based hash (Threefry/Philox-class)** so the exact field
packing is irrelevant to stream independence. The **sub-step coordinate is hierarchical and addressed
by the sub-step's sim-time fraction within the macro-step** — a schedule-invariant quantity — **never
by ordinal index**, so the epoch classifier's dynamic changes to the sub-step count do not re-index
draws and couple the RNG stream to the schedule; the slow/macro-tier draws and Geology's two
sub-components (interior-tier and surface-tier) each carry a **distinct reserved sentinel coordinate**
so they cannot alias a fast-tier sub-step-0 draw. The "version" in this tuple is specifically a
**draw-schema version** — a small integer bumped only when a draw is **added, removed, or repurposed
across an engine boundary** — and it is **distinct from the record header's version/build/platform
fingerprint** (which scopes per-build determinism, see What you get out of it) and **distinct again
from the constants-content fingerprint** (a hash over the canonical serialization of the
run-determining constants table *values* — see What you get out of it). All three non-seed identity
axes are carried in the header and independently frozen before a golden-seed baseline; **changing a
draw's schema bumps the draw-schema version, changing a constant's value bumps the constants-content
fingerprint, and changing the binary or machine class bumps the build fingerprint** — each
perturbation keyed to exactly one axis. Because each draw is addressed by *where and why* it is needed
rather than by *how many draws preceded it*, **adding, removing, or reordering a draw in one engine
perturbs no other engine's values**. This is the natural completion of read-old/write-new extended to
randomness, robust to the system's own evolution.
Finally, because floating-point addition is non-associative, **every reduction and every cross-cell,
cross-population, or cross-candidate loop iterates in a fixed, stated canonical order, and every tie
breaks on a stable index**: cell loops and global sums in canonical cell-index order, neighbor and
flux loops in a fixed neighbor order, horizontal gene transfer and knowledge or belief spread in a
stable population order, multi-civilization and institution iteration in stable index and category
order, and hypothesis-search candidate enumeration and score ties on a stable candidate index. Every
conserved-reservoir reduction in particular uses a **single canonical f64 reduction: a fixed-shape
pairwise (binary-tree) sum whose tree shape is a pure function of `N_cells` alone** — independent of
partition or thread count — never a naive sequential running sum, so its rounding error grows like
log2(N_cells) rather than N_cells. The shape, not a Kahan running compensation, is what makes the f64
result reproducible: **Kahan-class sequential summation is *not* partition-count-invariant** (it
yields a different bit pattern under a different split), so it is **not** the mandated f64 path here. A
parallel partition combine is admissible only insofar as it **reproduces that exact `N_cells`-keyed
tree shape**; f64 thread-/partition-invariance holds **because the tree shape is fixed by `N_cells`**,
not because any accumulator is order-independent. **Integer / fixed-point accumulation, under which
the reduction is exact and genuinely order-independent, is the recommended representation for conserved
reservoirs** and makes the closure tolerance below degenerate to an equality. The **bit-for-bit
"regardless of partition" claim is reserved for that integer/fixed-point path**; the f64 pairwise-tree
path is bit-reproducible only while the tree shape is held fixed by `N_cells`. Any parallelism uses
deterministic partitioning that reconstructs the fixed `N_cells`-keyed tree (or the exact integer
sum), so the result matches the serial canonical order bit-for-bit.

Together these give the load-bearing property: **the same seed and constants produce the same
history**, independent of how any one engine is implemented, because every input is read at a defined
point in a defined order. That guarantee is **scoped per build, platform, and version**: same binary,
same machine class, same version of the math and constants yields a bit-identical history given the
ordering pins above. Part of that scope is a **pinned math library**: every transcendental the model
evaluates — `exp`, `expm1`, `log`, `log1p`, `pow`, the trigonometric functions, `erf`/`erfinv`, and
the others the step kernel and the seed→prior inversion use — is taken from a single versioned libm,
since libm rounding in the last place differs between implementations and a chaotic deep-time
simulation amplifies that into a different story. Absolute cross-machine bit-identity is *not*
promised — compilers, optimization levels, instruction sets, and math-library rounding differ by a
unit in the last place, and that amplification is exactly why the libm is pinned within the scope
rather than assumed uniform across it. Holding all durable state in fixed-point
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
stock, with weathering, outgassing, and subduction moving carbon among them; oxygen carries a
**per-cell oxidized-mineral stock**, a per-cell **reduced-crust stock** (the ferrous/reductant
counterparty its oxidative sinks consume), and a transient **reduced-gas stock**, nitrogen a **mantle stock**
and a **biological stock**, and the limiting nutrients a **per-cell buried-nutrient stock**, each a
named arm of its species' loop (detailed under geology). The most important terminal sink is **atmospheric escape**: volatiles and solvent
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
boundary terms: **total volatile, solvent, carbon, nitrogen, and redox — each summed
across all of its named arms (the redox ledger is denominated in **redox / electron-equivalents** and
sums the atmospheric O2 stock plus the transient reduced-gas stock plus the per-cell reduced-crust
stock plus the per-cell oxidized-mineral stock plus the **buried-organic-carbon stock** (the biogenic
reductant minted as O2's conjugate at burial; standing organic carbon cycles redox-neutral),
oxidant counted positive and reduced residue negative; for carbon, the atmospheric CO2 plus
the standing organic/biomass carbon arm plus the biogenic-CH4 plus the buried-organic-carbon plus the
crust/mantle carbonate stocks; for nitrogen, the atmospheric plus
biological plus crustal plus mantle stocks; for the limiting nutrients, the available plus
buried-nutrient stocks) — minus whatever leaves through escape, plus whatever exogenous delivery brings
in — is invariant on the global sum** (biotic burial, oxygen production, and oxidative weathering move quantity between named
reservoirs, never create or destroy it; only escape is terminal — see Life, Geology and resources), each
delivery a paired credit into the named reservoir from the declared external source exactly as
each escape is a debit to the declared sink.

Energy is conserved with the same discipline rather than carried as a free-floating owned scalar.
Two energy reservoirs are named and balanced. The **interior thermal-energy reservoir** holds the
planet's primordial heat plus the latent heat released by differentiation plus the accumulated
radiogenic production, with **surface heat loss as its paired debit** and **tidal heating as a paired
credit**; **mantle temperature is a stated function of that reservoir**, so the secular cooling that
runs every world down — weakening tectonics, outgassing, and the dynamo — is **conserved by
construction rather than asserted**, and the reservoir appears in the conservation-invariant list and
the tolerance treatment below alongside the volatile reservoirs. Its radiogenic credit is **not heat
from nothing**: a named **radiogenic-inventory reservoir**, seeded once from the world's primordial
endowment of heat-producing isotopes, is the counterparty, and radiogenic heating is a **paired
transfer that debits the radiogenic inventory and credits the interior thermal reservoir**, integrated
over the step by the **same closed-form exp-decay accumulator** (the `expm1` form below, the decay
constant standing in for λ), so the interior's only otherwise-unbounded internal source is itself a
finite, depleting stock and the books pair like every other flux.

Mechanical evolution is conserved not as a single draining energy scalar but as **two conserved
quantities tracked together — orbital-and-spin energy and angular momentum** — because tidal
despinning, eccentricity damping, and resonance are governed by **angular-momentum exchange between
spin and orbit** (mediated by the lag of the tidal bulge), of which only the non-conserved part
dissipates as heat. **Total angular momentum is a named conserved quantity**, partitioned into a
**spin-L arm** and an **orbital-L arm**, with each **tide-raising companion (the star and every seeded
moon)** an **explicit source/sink arm** that the partition trades against: the tidal torque moves
angular momentum **between spin-L and orbital-L** (and, for a moon, into that companion's own orbital
arm), conserving the sum, so the sign of semi-major-axis evolution is represented honestly — a moon
outside the corotation radius **recedes**, its orbital arm *gaining* energy and angular momentum at the
spin's expense, while a close-in body spirals in. **Tidal heat is the deficit**, not the whole
transfer: it is the **total drop in system mechanical energy** (Δ of rotational kinetic energy plus
orbital energy, the latter **including gravitational potential, −GMm/2a**, summed over all tide-raisers),
and only that deficit is the **paired credit into the interior
thermal reservoir** — no separate "work against the companion" is subtracted, since the companion's
orbital-energy change is already one of the summed terms (its total orbital energy *rises* as it
recedes, *falls* as a close-in body spirals in). So whether tidal heat waxes or wanes follows from whether the geometry that feeds
it is being maintained or drained, not asserted. The **orbital-and-spin energy reservoir** holds the
world's orbital and rotational mechanical energy and is debited/credited consistently with these
angular-momentum trades; the heat deficit is the **paired transfer out of it into the interior thermal
reservoir**, so the eccentricity damping and spin-toward-resonance evolution it drives are the
depletion of a real stock, not a separate bookkeeping (see The star, The interior). Both the energy
and angular-momentum reservoirs are **slow-tier**, so this is a **same-tier cross-engine
transfer**, and to keep its arms from mismatching by a step it is declared **INTERIOR-OWNED**: the
**Interior engine executes the single paired angular-momentum trade and the matching debit(orbital/spin
energy)/credit(interior-thermal heat-deficit) once per macro-step**, reading the **prior-committed
orbital/spin state, companion arms, and mantle state** under the standard
read-old/write-new discipline, so debits and credits are computed from the same committed inputs,
are **bit-identical**, and cannot drift apart — the Star engine never writes the interior arm itself. Conservation is a hard
constraint — nothing is created or destroyed except through a named source or sink, and a world
can genuinely run out of what it needs. Conservation is **exact by construction**:
each flux is a paired debit and credit of the *same* amount between two reservoirs or cells, so
the global sum closes identically. Over a coarse macro-step a flux is **integrated over the
longer interval** and the paired debit/credit uses that same integrated amount, so the balance
holds exactly **regardless of step size**, just as it already holds regardless of how many cells
the grid uses — step size joins cell count as a dimension the construction is invariant to.

A flux whose paired debit and credit live on **different rate tiers** — the Geology deep-volatile
slow tier against the Life/Climate fast tier for the O2/carbon and reduced-gas loops, where one arm
sub-steps and the other advances once per macro-step — cannot be applied as two independent writes,
since the fast arm's many sub-step debits and the slow arm's single credit would not be the same
number and the pair would not close. Every such shared cross-tier reservoir is therefore declared
**fine-tier owned**, and the cross-tier flux is a **deferred paired transfer**: the fast tier
**accumulates the integrated amount it moved across all N_sub sub-steps**, and the slow-tier
component applies the **bit-identical matching debit/credit at macro-step commit** so the pair closes
exactly; equivalently, the slow component contributes only a **once-per-macro-step flux into the fine
accumulator**, never a direct write to the shared reservoir. The cross-tier shared reservoirs are
named: the **atmospheric carbon stock** (fast biotic burial/respiration against slow
subduction/outgassing), the **biogenic O2 stock and its per-cell oxidized-mineral counterpart** (fast
production against slow oxidative-weathering and subduction return), the **reduced-gas stock** (fast
O2 consumption against slow outgassing supply), and the **deep mantle volatile/nitrogen stocks** (slow
outgassing into the fast atmosphere). Each shared flux is assigned a **single integration interval** —
the fine accumulator's — so no quantity is integrated twice on two clocks.

This
same step-size-independence is required of **every other accumulated-over-time quantity in the
world, not the conserved reservoir fluxes alone**: the **leaky-accumulator gates** (the sustained-
surplus accumulator that fills while surplus is present and drains slowly when it lapses — see Life),
the **soft-hazard integrals** (abiogenesis, complexity, focal-lineage, and mind-emergence hazards
accumulated over alive-time — see Life and Senses and minds), the **standing-relations**
accumulator between civilization pairs (see Civilizations), and the **cycle-average accumulator**
(the biospheric-quiescent fast-tier macro-step over a certified bounded-attractor cell — see How it's
modeled) are each integrated over the step interval
by the **same paired, step-size-invariant discipline** as a conserved flux, including the slow drain term.
The cycle-average accumulator is the one member of this list whose per-step amount is **not** an exact
closed-form `expm1` integral — its oscillator is a **nonlinear limit cycle with no closed-form
cycle-average** — but it is held to the **identical paired-transfer / step-size-invariance discipline**:
its precomputed cycle-averaged net moved (a deterministic, versioned function of the certified attractor's
amplitude, period, and the cell's aggregate state) is applied as a **paired transfer** of the conserved
per-cell population invariant (prey-debit == consumer-credit + nutrient-recycle-credit), and **one coarse
fast-tier step equals the N fine sub-steps it replaces to ε_tol**, with the **partial-period boundary
residual** of a non-integer-period span **bounded by ε_tol within the admissible-step bound**, exactly
as the leaky-accumulator, soft-hazard-integral, and standing-relations accumulators are.
That closed form is stated, not left to the implementer, and stated in the numerically safe algebraic
form rather than the naive one: a leaky accumulator with drain rate λ and a source rate held at its
committed value r̄ over the step advances by **A(t+Δt) = A(t)·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ**, the
exact integral over the interval. The source term is written with **`expm1`, not the algebraically
equal `(1−exp(−λΔt))`**, because the latter suffers **catastrophic cancellation as λΔt→0** (the common
slow-drain regime) and the lost ULPs are **libm-dependent — a determinism hazard, not merely an
accuracy one**. Below a **versioned λΔt threshold** the source term degrades smoothly to the series
**r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)**, which carries cleanly to the λ=0 limit **A + r̄·Δt**, so the same
expression is well-conditioned across the whole range of drain rates. **First-order Euler stepping is
explicitly inadmissible**, since it would make the accumulated value depend on the step subdivision
and silently break step-size invariance. For a **decoupled** accumulator — one whose source is a
function of the accumulator itself plus slow or frozen inputs — the accumulated value over a span is
therefore **invariant to how that span is subdivided**: one coarse step and N fine steps that cover
the same interval yield the same accumulated value to ε_tol, within the doc's stated determinism scope
(per build, platform, and version). For a **coupled** source — one that depends on a second reservoir
updated in the same sub-step — read-old/write-new holds the source at its committed value over each
step, so the coarse and fine runs integrate the *same* committed source and agree at the gate to
ε_tol, with any residual cross-resolution difference (intra-step source drift) bounded **first-order
(~Δt) within the scheduler's admissible step bound**. That O(Δt) residual is harmless for a *value*
comparison but not automatically for the gate's realized answer, which is a **binary threshold
comparison** of the accumulated value against a seed-addressed quantile: at a **near-tangent approach**
an O(Δt) accumulator difference can land the crossing on **opposite sides** of the draw, a discrete
divergence the schedule↔gate coupling would not otherwise close for coupled hazards. The coupling is
therefore closed for coupled hazards **only under a tightened bound**, stated here as load-bearing:
near any **coupled-hazard band** the admissible step is made **value-margin-aware** — the
accumulator's O(Δt) cross-resolution drift must be provably **below the distance from the accumulated
value to its realized quantile** — **or**, equivalently, the scheduler **bisects coupled-hazard
crossings on the threshold** and **forbids realizing a coupled hazard** (comparing its accumulator to
its draw) anywhere but **on a fine step boundary**. The schedule-independence guarantee for coupled
hazards holds **only under this tightened, value-margin-aware bound**; for decoupled hazards the
ε_tol agreement above already suffices. Because of this, the answer at any gate —
*whether* a gate is crossed and the sim-time *at which* it is crossed — is **schedule-independent to
within the admissible-step tolerance** (the value-margin-aware bound, for a coupled hazard), which
closes the otherwise-circular coupling between the
schedule and the gates: the schedule is chosen from the **committed state at the start of each step**
by a conservative refining rule (a step that would carry an accumulator across its tipping band is
shrunk or bisected until the crossing lands on a step boundary, the admissible-step bound keeping that
crossing time stable), so the crossing time and the crossing answer are not artifacts of how finely
the world happened to be stepped. The
real hazard of a coarse step is overshoot, not leakage. **Positivity is held two distinct ways, and
the distinction is load-bearing.** Quantities that are **positive by construction** — multiplicative
ratios and the exp-decay accumulators above — cannot go negative however the step is chosen and need
no guard. Quantities that are only **positive by admissibility** — a logistic population against a
moving carrying capacity K, and a reservoir drained by **summed** mortality or flux sinks — stay
positive only if the step is short enough, so the scheduler must honor **explicit step-admissibility
triggers** that deterministically **shrink the step rather than clamp state**: (i) an **`rΔt` ceiling
for every logistic / growth term**, well below 2 so the step never reaches the period-doubling or
negative-excursion regime; (ii) an **"integrated sink exceeds standing stock" check on the population
reservoir's total mortality** — the sum of all named mortality terms over the step may not exceed the
cohort's standing stock — mirroring the flux-overshoot check that forbids any integrated draw from
pulling a reservoir, cohort, or stock below zero or jumping a stated tipping threshold. Step-shrink
cannot be allowed to deadlock against the step-floor: a **depletion-terminal rule** governs the
asymptote. When a reservoir falls below a versioned **ε_depletion · R_max**, it is declared
**EXHAUSTED** by a **deterministic paired transfer of its residual to that reservoir's own declared
sink arm** (so the global sum still closes), rather than chasing the asymptote with sub-floor steps.
That sink arm is **terminal or reservoir, whichever the species declares**, and **the declared arm must
preserve whatever sum that species closes on** — the *signed* electron-equivalent sum for a redox
species, not merely an unsigned mass total. A residual with a genuine
escape route (the volatile and solvent species) goes to a **true terminal sink**, but a residual with
no escape route — per-cell available-phosphorus and the other non-volatile limiting nutrients, whose
only sinks are other reservoirs — transfers instead to its **buried-nutrient stock**, never to a
terminal sink, since routing it off-book to a terminal sink would **destroy conserved mass** the
species can never lose; here the global sum still closes because available-P and buried-P **share a
sign**, so moving mass between them is sum-neutral. This physical-escape-route criterion is the
**default**; the reduced-crust case below is the one routed to a terminal sink on a **different
criterion** — signed-sum preservation, not physical escape route — and the two are reconciled there,
not in conflict. The **per-cell reduced-crust stock is the one case
where this matters for sign**: reduced-crust is a **negative-signed reductant** in the electron-equivalent
ledger while the oxidized-mineral stock is **redox-neutral (zero-signed)**, so retiring the reduced-crust
residual *unilaterally* into oxidized-mineral would shift the signed sum by +r — a spurious oxidation of
the books. Its declared depletion-terminal arm is therefore **not** oxidized-mineral but the **redox-escape
term**: the residual is retired as **escaped reduced-equivalents into the same cumulative-escape sink that
absorbs the solvent-hydrogen reductant**, so the signed sum's *minus-escape* arm carries it and the
electron-equivalent books close. Reduced-crust is a solid crustal reductant with **no physical escape
route**, so this routing is governed by the **signed-sum-preservation criterion, not the physical-escape-route
criterion** — the redox-escape arm is the only sign-compatible arm that preserves the signed redox sum, the
residual is **sub-ε by construction**, and reduced-crust carries **no separate mass invariant** that the
"escape" labeling could falsify (only the signed electron-equivalent sum, which the escape arm preserves
exactly). The two criteria are thus **reconciled, not contradictory**: physical-escape-route governs the
default volatile/non-volatile split, signed-sum-preservation governs this sign-bearing residual. If the admissible
step computed by the triggers above would fall **below the step-floor, the transition taken is the
exhaustion transition — never a clamp**: the reservoir is retired to its terminal sink at the floor
rather than the state being silently corrected.

The same floor deadlock can arise for **non-depletion triggers**, and is resolved by a parallel rule
rather than left undefined. When two or more **boundary constraints** — two seeded discrete events
(impact, LIP firing), an event together with a tipping-band crossing, or **a coupled-hazard gate
crossing realized on a fine boundary** (the bisect-on-threshold branch of the coupled-hazard rule
above) — fall **closer together than
one step-floor width**, they cannot all be landed on distinct step boundaries: the only alternatives
would be a sub-floor step (a floor violation) or enclosing an event in a step interior (the exact
thing the fast-forward certificate forbids). The resolution is stated explicitly: when multiple
boundary constraints fall within one floor-width, the step **lands on the EARLIEST** of them and **all
enclosed events are processed at that single boundary in a stated canonical event order** (a fixed
ordering over event kind, then cell-index, then civilization-index), and a **diagnostic is emitted**
recording the sub-floor clustering so it is auditable from the record. This is a **named deterministic
transition at the floor** — exactly parallel to the EXHAUSTED rule — never a silent sub-floor step nor
a silent interior enclosure.

The **documented-tolerance check is therefore a read-only validation assertion** — it verifies the
canonically-ordered global sum closed to within a **quantified floating-point tolerance** and may
never clamp, rescale, or redistribute a residual, since any such correction would make state depend on
summation order and silently reintroduce order-dependence. The bound is **derived from the mandated
reduction, not from naive sequential summation**: because every reservoir sum uses the mandated
fixed-shape `N_cells`-keyed pairwise tree (see How it's modeled), the per-committed-
transition tolerance is **ε_tol = ε · log2(N_cells) · Σ|arms|**, where ε is the f64 machine epsilon
(~2.2×10⁻¹⁶), the **log2(N_cells)** factor is the pairwise-tree-reduction error growth (not the
N_cells of naive summation), and **Σ|arms| is the sum of the absolute magnitudes of the reservoir's
contributing arms** — not a single per-reservoir |R_max|, so a near-cancelling invariant such as the
O2 redox ledger is bounded by the true magnitude of its terms rather than by a net that hides them.
The check is applied **per committed transition**, so **N_sub does not enter as a multiplier**: a
sub-step is its own committed transition checked on its own. Only a genuinely **cross-step cumulative
invariant** — if any is checked across many steps — carries its own tolerance, scaled by
**√(N_steps)** for the random-walk growth of independent rounding, and is named as such where it is
used. A residual **beyond the applicable bound is an off-book mutation and fails the run** rather than
being clamped away. The honest route to making this bound tight — and to making it **thread-count- and
schedule-invariant** — is **integer / fixed-point accumulation for the conserved reservoirs**, under
which closure is **exact** (zero residual) rather than tolerance-bounded; it is the recommended
representation for every conserved reservoir for exactly that reason, and where it is adopted the
tolerance check degenerates to an equality. This global-sum discipline extends to the social layer:
when a civilization loses people to war, famine, plague, or persecution, that loss is a real
subtraction from the conserved population invariant (the sum over the cell's lineage-slot reservoirs),
not a separate narrative ledger (see Life and
Civilizations); the social engines may move and remove population only through named demographic
terms, never off-book.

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
star's luminosity, lifetime, and activity follow from its mass. The luminosity track in
particular is a function of stellar **mass and age together**, covering both the pre-main-sequence
contraction phase and the main-sequence brightening, so a low-mass star's early super-luminous
phase is part of the derived history rather than smoothed away. A star's **effective
temperature and spectral band** likewise follow from its type and mass, so the *quality* of
light a world receives — not merely its total amount — is a derived stellar property carried
forward to biology. You cannot independently dial settings that contradict one another.

The star is not static. Its luminosity rises over its life, and its **activity and
high-energy (XUV) output scale with stellar type and age** — young and low-mass stars are
harsh, driving strong atmospheric escape, while quieter stars are gentler. This XUV drives the
thermal channel of how fast a world bleeds its air: the **XUV-driven escape flux rises with
incident XUV but falls with the planet's own gravity (escape velocity)**, which itself follows
from the mass-and-radius consistency rule. A second, non-thermal channel — **stellar-wind ion
stripping** — runs independently of XUV, modulated by both the stellar wind's ram pressure
(itself a function of stellar type and age) and the planet's own magnetic field (detailed under
The interior). A low-gravity world under a harsh young star desiccates and
suffocates quickly; a high-gravity world holds onto its air even in a hostile orbit. Escape is
not blind to the air it erodes, either: a **thicker atmospheric column self-shields** against
XUV, slowing its own loss — though the shielding efficiency depends on the column's composition
as well as its depth, since the XUV-absorbing upper layers are modulated by the gas species
present, composing with the species-selective loss that co-evolves with it — so a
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
beyond the star's luminosity evolution — a net brightening across the main sequence, but
preceded, on low-mass stars, by a luminous pre-main-sequence contraction phase that can dominate
early atmospheric and volatile loss before the habitable zone even settles — and the carbon loop. The elements vary as a pure,
bounded function of seed and elapsed sim-time — no new randomness — so the same world paces its
ice ages the same way every run. Eccentricity is **not defined twice**: it is a slow secular
**Milankovitch oscillation riding on top of a tidally-evolving mean**, not a second independent
definition that overwrites the tidal one. The **mean eccentricity is the damped stock** driven by
tidal dissipation (the orbital-and-spin energy reservoir bleeding into the interior — see The
interior, Conservation & contingency), while the **seeded Milankovitch oscillator is a bounded
oscillation about that drifting mean**; the same precedence governs obliquity and precession, whose
secular means likewise evolve under the tidal and companion torques with the seeded pacemaker
oscillating about them. Where eccentricity, obliquity, precession, and tidal damping are discussed
together, this is the resolution: tidal evolution sets the mean, the pacemaker rides it.

The **amplitude and stability of the obliquity oscillation are themselves a function of the seeded
moon system**, not a fixed property of the planet alone. A sufficiently massive, close-in moon raises
the precession rate enough to **detune the spin axis from the orbital resonances that would otherwise
drive it chaotic**, so a large-moon world holds a **bounded, gently oscillating obliquity** about its
secular mean. A **moonless world (or one with only minor moons) has no such stabilizer**: its obliquity
is **unbounded by the small-amplitude pacemaker and instead executes large, chaotic excursions** —
swinging across a wide band of tilts over deep time as the spin axis wanders through overlapping
secular resonances. This is a **distinct climate-forcing outcome the census needs**: the same seeded
moon census that drives despinning and tidal heat (above) sets whether a world enjoys a stable seasonal
regime or suffers the climate whiplash of a tumbling axis. The chaotic excursion is still **seeded and
bounded-by-construction** — its envelope and pacing are pure functions of seed and elapsed sim-time, no
new randomness — so a moonless world tumbles the same way every run; it is the *width* of the band, not
its randomness, that distinguishes it from the moon-stabilized case.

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
interior — a heat source independent of stellar luminosity and XUV (it does not care how brightly
the star shines). It is **a sum over every tide-raiser the world carries — the star and each
seeded moon** — not the star alone: each raiser contributes with the standard qualitative scaling
**∝ (m_raiser/M)²·(R/d)⁶·e²/Q**, so a close-in massive moon can dominate the despinning, the
obliquity torque, and the Io-like heating even around a modest star, and the seeded moon system is an
actual driver of spin, heat, and eccentricity rather than scenery. It
adds to the radiogenic and primordial sources rather than substituting for them. Like
every other source in the world, this one draws on a finite reservoir and runs down: tidal heating is
the **heat-deficit of a paired angular-momentum-and-energy trade out of the orbital-and-spin
reservoir into the interior thermal reservoir** (see Conservation & contingency) — angular momentum is
conserved by trading spin-L against the orbital-L of whichever raiser raised the bulge, only the
non-conserved part dissipating — so it **damps the mean eccentricity and drives the spin toward
resonance** as it works, draining the very orbital geometry that feeds it; a moon outside corotation
**recedes** (gaining orbital energy and angular momentum at the spin's expense) rather than feeding the
heat, so the sign of the semi-major-axis evolution and whether the heat waxes or wanes are read off the
angular-momentum trade, not assumed. Which resonance a world is captured into is itself a deterministic consequence of that
dissipation rather than a free choice: it depends on the **eccentricity at the moment tidal
spindown sweeps each commensurability** and on the world's **tidal quality factor Q** (derived
from its composition and interior): higher eccentricity at the spindown sweep favors capture in a
higher resonance (each resonance's capture zone widens with eccentricity), while higher Q slows the
overall spindown, raising the probability of capture into whichever resonance the eccentricity makes
accessible rather than spinning through it all the way to 1:1. Capture across a commensurability is
intrinsically **probabilistic** — the chaotic separatrix gives a true capture *probability*, not a hard
outcome — but determinism is kept the same way every other contingent fork is: the **capture
probability is computed deterministically from e and Q at the crossing**, and whether this world is
captured is decided by **comparing it against a per-event, seed-addressed quantile** (a fixed draw
pulled from the world's seed at that commensurability — no mid-run randomness, exactly the
quantile-addressing discipline used for impacts, abiogenesis, and the other contingent forks; see
Conservation & contingency, How it's modeled). The resonance is fixed once, at the spindown
crossing, from those primitives and that one seed-addressed draw; subsequent tidal evolution then damps
the eccentricity from within the captured resonance unless a third body re-pumps it. Unless a third body or a fresh
resonance re-pumps that geometry, the
tap circularizes the orbit and settles the spin, and the tidal heat wanes — the **mean**
eccentricity and the resonance state evolving as a deterministic consequence of the dissipation, in
keeping with the conservation ethos that every world's heat sources deplete (the heat is the paired
transfer out of the orbital-and-spin energy reservoir into the interior thermal reservoir — see
Conservation & contingency). This **tidally-evolving mean eccentricity is the stock**, and the
Milankovitch pacemaker above is the **bounded oscillation riding on top of it**, not a competing
definition: tidal dissipation drives the mean, the seeded pacemaker oscillates about it.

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

Beneath the surface, the planet runs down. The interior carries a closed **interior thermal-energy
reservoir** (see Conservation & contingency): its stock is primordial heat plus the latent heat of
differentiation plus accumulated radiogenic production, **credited** by ongoing radiogenic decay —
itself a **paired transfer debiting a named radiogenic-inventory reservoir** seeded once from the
world's primordial isotope endowment and decaying by the closed-form `expm1` accumulator, so the
radiogenic credit draws on a finite, depleting stock rather than appearing from nothing — and
by **tidal heating** (the heat-deficit of a paired angular-momentum-and-energy trade out of the
orbital-and-spin reservoir, whose
depletion damps the mean eccentricity and drives spin toward resonance, as described above — the
**Interior engine owns and executes this same-tier transfer once per macro-step** from the prior-
committed orbital/spin, companion, and mantle state, so its debit and credit are bit-identical) and **debited** by
surface heat loss. The energy released by **ongoing inner-core crystallization** is **not a net
external credit**: it is an **internal repartition within the interior-thermal reservoir** that the
books keep unambiguous by **splitting it into its two physically distinct terms**, not conflating them
under one label. The **latent heat of crystallization** is a **thermal** term — heat released as core
liquid freezes — that drives **thermal convection**; the **gravitational/compositional energy of
light-element release** is a separate term — buoyant light elements segregating upward as the inner
core grows, gravitational potential energy converting to heat — that drives **compositional
convection**. Both are internal to the interior-thermal reservoir and move energy between its own forms
without crossing the credit/debit boundary, but only the segregation term is gravitational, so labelling
the whole as "gravitational PE → heat" is corrected here. **Mantle temperature is a function of that reservoir's stock**, so
the net of these terms is the world's secular cooling — declining over deep time (tidal heating can
dominate and sustain the engine on close-in or high-eccentricity, Io-like worlds long after
radiogenic heat wanes) — and this decline, conserved by construction rather than asserted, is
the **master driver** of tectonics, volcanism, outgassing, and the magnetic dynamo. As the
interior cools, all of these weaken together. The rate at which the interior loses heat is itself
**set by the tectonic regime and summed over crustal area**: a **mobile-lid** world sheds heat
efficiently, its loss scaling with the rate of crust creation and recycling across cells, while a
**stagnant-lid** world sheds heat slowly, conducting through a thick, motionless lid. The regime is
**not a committed discrete label that is merely biased**; it is governed by a **continuous order
parameter — an effective lithospheric strength** that is a function of **mantle temperature, solvent
loading, and sediment** (a hot, hydrated, sediment-loaded lithosphere is weak and yields plates; a
cold, dry, bare one is strong and locks). **Mobile-lid and stagnant-lid are the two stable fixed
points of that parameter**, and **episodic (overturn) is the transient** between them. Because the
regime-dependent heat loss feeds the very mantle temperature that enters the order parameter, the
fork is **self-reinforcing** — once the parameter settles toward a fixed point it tends to stay
there, and deep-time cooling, waning outgassing, and dynamo decline all follow the pole the world
relaxed into. The **separatrix** between the two basins is a named **calibration target** (its
location in the strength parameter is a versioned constant tuned so both poles, and traversal across
them, occur at honest rates — see Keep the full range reachable). Episodic overturn — periodic
foundering and resurfacing without sustained plates, the mechanical home for LIP-class volcanic
pulses on an otherwise stagnant world (see Geology and resources) — is the transient excursion as the
parameter moves, never a third permanent attractor: a world can traverse it (a hot stagnant lid
building toward an overturn pulse, a cooling world flickering before it locks) on its way between the
two poles.

The fork is not, however, decided purely from below. **Surface conditions feed back into which
tectonic regime the world can hold**, read from the previous step's committed surface state in
keeping with the read-old/write-new discipline (so this upward coupling carries the same
one-step lag as the radiation-dose and disease couplings, never a same-step mutual dependence).
The decisive surface input is the **presence and loading of the solvent**, which enters directly
as a term in the effective-lithospheric-strength order parameter: a standing ocean hydrates and
lubricates the lithosphere and is what lets plates stay mobile at all, while its mass and the
sediment it carries bear on whether crust can subduct. A world that keeps a deep ocean holds its
strength parameter in the **mobile-lid** basin; a world that **loses its solvent to escape** (a
stated outcome — see Climate) loses that lubrication, and the solvent-loss term moves the strength
parameter **deterministically across the separatrix into the stagnant-lid basin** — not merely
biasing a committed regime but driving the continuous parameter over the fixed-point boundary — where
the carbon loop and resource cycles run down. So the interior remains the master driver, but the
surface it produces can carry the order parameter across the separatrix and so tip the very regime
that drives it.

The young planet undergoes **bulk differentiation**, separating into core, mantle, and crust
and setting up the reservoirs that later geology draws on. From the heat budget follows the
single most consequential geological fork: the **tectonic regime**. A world may run in a
**mobile-lid** regime, with plates recycling crust and volatiles, or fall into a
**stagnant-lid** regime, with a stagnant crust and little recycling. This fork is explicit and
**gates the climate thermostat and the resource cycles** — a stagnant-lid world cannot run the
same carbon-and-volatile recycling that buffers an Earth-like climate, and its resources move
very differently.

The dynamo lives or dies on the same interior heat — indeed it is one of the **draws on the
core's heat**, since the convecting core that sustains the field is cooled by running it. The
dynamo is **not a second exit summed alongside surface loss** in the budget above; rather it is an
**internal partition of the core-to-surface heat flow** — the heat that powers core convection
ultimately leaves through the mantle and surface (only a tiny magnetic-energy fraction is
transiently stored and then dissipated back to heat), so running the dynamo draws on the **core's
share** of that throughflow and cools the core rather than opening a free passenger exit of its
own. The convecting core that sustains the field draws on **both thermal convection**
(direct secular cooling of the liquid core) and, on sufficiently large and slowly-cooling worlds,
**compositional convection** driven by inner-core crystallization (buoyant
light-element release as the inner core grows — the **gravitational/compositional** term of the
crystallization repartition above, distinct from the **latent heat** term that feeds thermal
convection; both are an **internal repartition of the interior-thermal reservoir**, not a fresh
external credit, see above);
both channels draw on the core's share of that core-to-surface flow. Thermal convection can cease as the core cools toward the adiabat, while
compositional convection persists as long as the inner core grows, giving larger worlds
longer-lived fields — the Earth-versus-Mars contrast in field *longevity*, not merely field
strength. The **inner-core-crystallization onset** — the core-adiabat crossing where the inner core
first nucleates, switching the dynamo's drive from thermal to compositional convection and stepping
the per-cell field — is itself a **stated tipping band the conservative step-refiner honors**,
alongside runaway, snowball, dynamo shutoff, and the tectonic-regime flip: a macro-step may not
straddle it, so the field does not jump discontinuously across an unrefined span but lands the
onset on a step boundary at fine resolution. Its strength **directly modulates the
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
**radiates heat back to space** at a rate that depends on **both its surface temperature and the
column water-vapor optical depth**, OLR(T, tau_vapor): for a fixed vapor column the dependence on
temperature is strongly super-linear — the fourth power of absolute temperature in the grey-body
limit — so a small temperature rise drives a substantially larger increase in outgoing radiation,
and the gap between energy **absorbed and energy radiated** is what drives the temperature up or
down. The atmosphere's composition sets the **greenhouse**, which enters not as a fixed damper on
outgoing flux but as an **effective reduction in the temperature at which the atmosphere radiates to
space**, lowering outgoing radiation at a given surface temperature and therefore warming the surface
until balance is restored at a higher temperature; so a thicker greenhouse warms the surface by
holding heat in. Crucially the radiating-temperature offset is **not fixed but grows with the vapor
column**, so as the surface warms and the column saturates with vapor the radiating level rises in
step with the surface and **dOLR/dT falls toward zero** — outgoing radiation asymptotes to a
**versioned runaway ceiling (the OLR limit)** that no further surface warming can lift, the
qualitative Komabayashi–Ingersoll limit, rather than climbing without bound. The surface does not jump to its
balance point but lags behind it through **thermal inertia** — the per-cell heat capacity of
whatever occupies each cell, tying the response to its contents: a deep-ocean cell buffers the
swing far more than a land or ice cell, so the **land-ocean partition is also the thermal-inertia
partition** that sets each cell's response time — so temperature is a slowly relaxing stock that
integrates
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
thermostat can warm it back. The converse closes the loop on the way out, but the trigger is **not** instantaneous outgassing or
stellar brightening pushing cells over the melting line directly: under global ice, **liquid runoff
stops, so the silicate-weathering CO2 sink shuts off** (the runoff-limited weathering arm below)
while outgassing continues, so atmospheric **CO2 accumulates as a rising greenhouse stock** over a
long interval (of order 1e6–1e7 yr, which also sets the exit timescale). Deglaciation triggers when
that **accumulated CO2 forcing** — not the instantaneous outgassing rate — together with insolation
crosses the ice-margin tipping band; once it does, warming melts ice back to darker ocean or land,
which absorbs more, which **warms further**, running the albedo feedback in reverse. Without this
accumulation arm a faint-star or low-outgassing world would be **captured in a permanent snowball**. Albedo is
also perturbed transiently by impacts and LIPs and, later, by life and land use (see Geology,
Life, Tools). The largest dynamic modifier, though, is **cloud cover**, and it carries **two opposed radiative
arms keyed to convective regime**, not a single cooling term. The first is a **shortwave-albedo
cooling**: high-humidity cells carry a higher cloud albedo that reflects insolation — folded into
the same per-cell albedo state Climate owns rather than held as a separate quantity. The second is
a **longwave-greenhouse warming** carried by **high, deep-convection cloud**, which radiates to
space at a cold cloud-top temperature and so adds to the greenhouse (entering as a further reduction
of the radiating temperature, like any greenhouse arm). Their net sign is therefore **regime-dependent
rather than fixed**: low, shallow-convection cells are net **shortwave-cooling**, while
**high-convection cells can carry net cloud warming** — so clouds do not uniformly stabilize the
temperate band and impose no Earth-like default. The shortwave-albedo arm is a **bounded negative
term that saturates**: cloud fraction cannot exceed a **versioned cloud-fraction ceiling**, so past
a forcing the cloud-albedo offset stops growing while the water-vapor greenhouse (the positive
feedback below) does not — which is precisely why, past that forcing, the **vapor feedback
necessarily wins and the runaway threshold is reached** rather than being held off indefinitely by
ever-more cloud. The composition near the OLR knee is therefore stated, not left open: bounded,
saturating cloud shortwave-cooling against unbounded vapor warming.

The atmosphere does not only set the greenhouse; its **summed gas reservoirs over the surface
gravity set the per-cell atmospheric pressure** — pressure is the weight of the air column above
each cell, derived from how much gas the carbon, nitrogen, oxygen, and other reservoirs hold
divided through by gravity, not an independent dial. Where a major atmospheric component is
**condensable** — CO2 near its frost point on a cold world, or solvent vapor near saturation — its
contribution to the gas-phase total reflects only the **non-condensed fraction**: gas that has
rained out or frosted onto the surface does not weigh on the column, so a cold world can lock a
large share of its CO2 reservoir onto the surface and carry **lower-than-reservoir pressure at the
poles**, the pressure thus spatially heterogeneous rather than a single column figure. The same
non-condensed fraction that governs pressure **also governs that species' greenhouse contribution**:
frosting out the principal greenhouse gas removes it from both the column weight **and** the
greenhouse at once, so cooling that condenses CO2 (or the solvent) **lowers the greenhouse and
accelerates further cooling** — a **cold-trap positive feedback** that can collapse the atmosphere,
stated generally here rather than only for the tide-locked antistellar side below. This is the
pressure the viability window,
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
staving off freeze-out, so the dark side can freeze its atmosphere and solvent out entirely. More
fundamentally, the primary driver is **cold-trapping, not the circulation failure itself**: if the
antistellar surface drops to the **condensation temperature of the dominant atmospheric gas**, that
gas freezes out directly onto the surface — **permanently removing it from the column, thinning the
atmosphere, lowering the greenhouse on the substellar side, and letting the dark side cool further
still**; the circulation collapse then **accelerates this cold-trapping rather than being its only
pathway** — a self-reinforcing collapse of the very flow that prevents it. The circulation reads the previous
step's committed temperature field, so this loop carries the standard one-step lag rather than a
same-step dependence.

The atmosphere's composition sets the greenhouse, and the **radiatively active species follow the
realized composition** rather than an assumed CO2-plus-water-vapor pair: methane and ethane warm a
methane world, ammonia vapor an ammonia world, drawing on **whatever greenhouse-active species the
atmosphere actually contains** so the greenhouse is not Earth-centred on non-water worlds. The
biosphere's methane greenhouse contribution is read off the **tracked biogenic-CH4 column** Life
maintains (an arm of the atmospheric carbon / reduced-gas reservoir — see Life and the redox ledger),
never an asserted term; its O2-driven collapse — the Huronian methane crisis — is therefore the
derived consequence of a conserved stock crossing, **gated on the oxic branch** and inert on
reducing-solvent worlds where O2 never accumulates. The
solvent stores volatiles and moves heat as above.

The **climate thermostat** is the central contingent feedback, and it runs on the mass-closed
carbon loop: weathering draws CO2 down, outgassing returns it. The negative feedback that makes
it *regulate* lives in the **rate of silicate weathering**, which is **not constant but rises
with temperature and with runoff** — a hotter, wetter surface weathers silicate faster and so
draws CO2 down faster, cooling the world, while a cold or dry surface weathers slowly and lets
outgassed CO2 build back up, warming it. That temperature-and-runoff dependence is the whole
mechanism by which the loop pushes back against a forcing. Where geology supports it — a
mobile-lid world with a working volatile cycle — this carbonate-silicate exchange can buffer
temperature against the brightening star and keep the world's solvent liquid for a long time. The
thermostat is a **relaxation process with a versioned relaxation timescale**, not an instantaneous
clamp: it buffers only forcings **slow compared to that timescale** (the stellar brightening of the
faint-young-sun problem) and cannot counter ones **fast compared to it** (Milankovitch / orbital
wobble) — which is precisely why ice ages still cycle through despite the thermostat while the
faint-young-sun forcing is buffered out.
But the thermostat is only as strong as the geology beneath it, and it can genuinely **stall or
saturate**, and the saturation has a stated mechanism too: weathering becomes **supply-limited**
when there is no fresh exposed silicate left to weather — though on a **mobile-lid** world weatherable
silicate is **replenished by tectonic uplift and arc volcanism** at a rate scaling with plate
recycling and interior heat (debiting subsurface crustal stock, crediting exposed-silicate area), so
supply-limitation there is **transient** while the interior runs hot, whereas on a **stagnant-lid**
world it is **permanent** once the surficial silicate is gone — or **runoff-limited** when the surface
freezes and liquid runoff vanishes, or when a hot world has lost enough of its solvent budget that
the **hydrological cycle is too weak to deliver significant runoff despite high temperatures** — so
aridity, not just freezing, can stall the drawdown side **even where carbon remains** — and if the
carbon loop runs down outright (most plainly on a stagnant-lid world where
subducted carbon never returns) the thermostat simply has nothing left to work with and the
feedback fails. The continental, runoff-and-aridity-limited drawdown is **not the only arm**,
though: the thermostat also carries a **seafloor / basalt-weathering CO2 drawdown arm**, distinct
from the continental one and limited by different things. It is keyed to **ocean-floor area** (read
from the land-ocean partition Climate already owns) and to **bottom-water temperature** rather than
to runoff and aridity, and its weatherable basalt is **replenished by the crustal production rate**
(debiting fresh crust, crediting weatherable seafloor). Because it does not need exposed continent or
liquid runoff, this arm **carries the thermostat on a near-landless waterworld** — where the
continental arm has almost no exposed silicate to work — so such worlds are **not all forced into
runaway or snowball** but can hold a regulated climate, preserving that class of alive outcomes. It
can also be overwhelmed.
The two great failure modes must both be reachable at honest rates: a **runaway greenhouse** and
a **global snowball** that freezes it over. The runaway turns on a second, amplifying feedback
that is **tracked alongside the carbon greenhouse**: as the surface warms, more **solvent
evaporates into the air**, and solvent vapor is **itself a greenhouse gas**, so the warming
drives more vapor, which warms the surface further — a positive loop that, **at moderate warming,
amplifies the greenhouse but still allows outgoing radiation to rise enough to re-establish
balance**; but as the vapor column saturates, outgoing radiation flattens against the **versioned
runaway ceiling** defined above (where no increase in surface temperature can raise outgoing
radiation further — the outgoing-radiation saturation that defines the true runaway). The runaway
condition is therefore stated as a flux comparison, **not a surface-temperature threshold**: when
**absorbed insolation exceeds that OLR ceiling**, no balance point exists at any surface
temperature, the solvent **boils away entirely**, and the vapor, once aloft in a steam atmosphere, is
**dissociated by XUV and the hydrogen fraction escapes, leaving the heavier residue behind** — an
oxidant for water, a reduced residue for a reducing solvent, credited to the matching redox arm per the
solvent's oxidant-per-H stoichiometry (see Conservation & contingency).
Habitable-zone drift, interior decline, and escape all push on this balance.

The same stellar activity that drives escape also reaches the ground, and Climate owns a
**per-cell surface radiation dose** that tracks **two distinct components**, since the radiation
that strips the top of the air is not the radiation that reaches the surface. The first is the
**lethal surface ultraviolet** (the biologically active UV-B/UV-C band), shielded by the cell's
**atmospheric column depth** and, decisively, by the **ozone column built from free oxygen once
the biosphere oxygenates** (see Geology and resources): an **anoxic world has largely unattenuated
surface UV regardless of its dynamo**, and the rise of O2 is therefore a planetary **UV-shielding
transition** as much as a biosignature, throttling surface UV only after oxygenation crosses. The
second is the **charged-particle dose** — stellar-wind ions and cosmic rays — shielded by the
**magnetic dynamo's field strength** together with column depth, the channel the dynamo actually
governs. The high-energy **XUV** is absorbed aloft and never reaches the surface; its surface role
is carried entirely by the UV component the column and ozone attenuate. These two components
**compose into the single per-cell surface radiation dose** delivered to biology as a habitability
gate (see Life): a harsh flare star, a dead dynamo, an anoxic or thinned atmosphere lets the dose
climb; a quiet star behind a strong field, thick air, and an oxygenated ozone column keeps it low,
so harsh-star, dead-dynamo, and pre-oxygenation branches can sterilize exposed surfaces while
sheltered or deep cells remain viable. Life reads the dose abstractly and is unchanged by this
two-component decomposition; Climate owns the corrected definition.

Volatiles and solvent are conserved and can be permanently lost. A world can dry out, suffocate,
or freeze depending on how its reservoirs and sinks play out.

The solvent is not a placeless store: its **budget sets a sea level**, and the sea level crossed
against the grid's elevation sets the **per-cell land-versus-ocean partition** — which cells are
submerged, which are dry, and where the coastline sits. Because the partition follows the budget,
**gaining, losing, or freezing solvent moves the coastline**: solvent lost to escape or locked
into ice in a glaciation drops sea level and **exposes land**, while gaining or melting it floods
land back to ocean. The crust beneath the ice also responds: the **lithosphere depresses under an
ice load and rebounds after the melt** on a mantle-viscosity timescale, so coastlines during and
after a glaciation reflect a **combined eustatic-and-isostatic signal** rather than sea-level change
alone — the per-cell elevation carries the rebound as a **closed-form leaky accumulator** (drain rate
λ set by the mantle relaxation rate), advanced by the same numerically-safe paired discipline as the
other accumulators in the world (see Conservation & contingency), **not a one-step-lagged read** of
the load — so the offset is **step-rate-independent** rather than tracking how finely the glaciation
happened to be stepped, and it is read with the standard previous-step lag. That moving partition feeds back through several channels, all read from the
previous step's committed state: it changes the **exposed silicate area** that drives the
continental weathering arm (together with the continental-area stock, not from sea level alone — see
Geology), it changes the **surface albedo** as cells switch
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

Geology also carries a slowly-growing **continental-area stock**, fed by the **felsic
differentiation flux** that mobile-lid crust-creation drives — buoyant continental crust separating
from the mantle and accreting over deep time. The **mantle/crust differentiation budget** is a
**named reservoir arm in the closure sum**, not a loose reference: continental-area growth **debits the
differentiation-budget arm and credits the continental-area stock as a paired transfer**, so the
continent grows by drawing on a ledgered counterparty rather than appearing from nowhere, and the
crustal-mass books close across the differentiation-budget and continental-area arms on the global sum. The
**exposed-silicate area that drives the continental weathering arm is therefore a function of both
continental growth and sea level**, `f(continental growth, sea level)`, not sea level alone: a young
or low-differentiation world exposes little silicate however low its seas stand, while a mature
continental world exposes much. (The seafloor-weathering arm above is keyed to ocean-floor area
instead, so the two arms partition the surface between them — see Climate.)

From this mineral and element inventory geology also maintains a **per-cell available-nutrient
stock** — the limiting biological elements (such as nitrogen and phosphorus), drawn from the
per-cell mineral inventory, from weathering and volcanism, and from the already-named nitrogen
reservoir. This stock is **mass-closed**: it is drawn down as life takes it up, returned on death
and recycling, transported between cells by the sediment flux above, and conserved on the global
sum except through proper sinks — and those sinks are named, not generic. **Nitrogen's terminal
sink is escape**; **phosphorus and the other non-volatile limiting elements have no escape route,
so their sink is long-term burial** in deep sedimentary and metamorphic sequences. Each such burial
is a **paired transfer** — a debit from the available-nutrient stock, a credit to a named **per-cell
buried-nutrient stock** — never a vanishing: on a **mobile-lid** world uplift and weathering return
buried phosphorus to circulation, while on a **stagnant-lid** world that uplift/recycling return is
weak or absent. The available phosphorus therefore declines only when **net burial flux exceeds the
recycling return** — it is the *imbalance* of the two named arms, not burial alone, that starves the
stock, since recycling returns buried P to the available stock losslessly. A low-sedimentation
stagnant-lid world can sit in a **long quasi-steady plateau** — burial and what little return it
musters in near-balance — before the fresh/uplift replenishment runs down and the deficit opens; the
starvation mechanism is the **lack of fresh-mineral and uplift replenishment**, not a guaranteed
monotone drain. Once replenishment can no longer match net burial the available phosphorus declines and
a stagnant world can genuinely starve its biosphere of a co-limiting nutrient. It is the geological handoff to the biosphere — the nutrient that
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
uptake-and-return cycling this is a genuine **net flux**, not a wash. The pivot of that net flux is
a named per-cell conserved carbon arm, the **standing organic/biomass carbon stock** — the
photoautotrophically-fixed CH2O-level carbon held between fixation and its exits — promoted here to an
explicit member of the carbon invariant alongside the atmospheric CO2, biogenic-CH4,
buried-organic-carbon, and crust/mantle carbonate arms, with **all of its fates booked as paired
transfers against it** rather than as atmosphere-to-crust shorthand. Photoautotrophy **fixes
atmospheric carbon into biomass** — the fixation leg **debits the atmospheric CO2 arm and credits the
standing-organic arm**. Most of that standing organic carbon is **respired or recycled back to the
air** — respiration **debits the standing-organic arm and credits atmospheric CO2**. On the redox/O2
ledger the fixed-then-respired fraction is **net O2-neutral**: the O2 that photoautotrophy liberated in
fixing that carbon is consumed again when the carbon is respired back, the two cancelling, so no O2 is
booked for carbon that is fixed and then respired — the O2 surplus is booked only for the fraction that
is buried instead of respired (below). A **fraction is buried** instead — carried down as
organic carbon and removed from circulation for the long term; burial **debits the standing-organic
arm and credits the buried-organic-carbon arm** (organic-to-buried), replacing the earlier
atmosphere-to-crust net phrasing, and **draws down atmospheric CO2** indirectly — the CO2 was already
debited at fixation, and burial simply diverts the fixed carbon from the respiratory return that would
have re-credited it — without creating or destroying carbon, the standing composition of
the air actually shifting where the pre-life uptake-and-return left it untouched. Riding on that named
standing-organic-to-buried debit is the redox pairing, and it is a genuine **conjugate pair**:
photoautotrophy split CO2 and solvent into reduced organic carbon and free O2 — redox partners of equal
electron-equivalents — so the buried organic carbon is itself the **negative-signed reductant
counterparty** of the **positive-signed O2** the burial leaves in the air. Burial therefore
**redistributes** the signed redox sum (reductant sequestered to the crust, oxidant left in the air)
rather than creating it: the global redox sum is conserved, and O2 accumulates relative to its pre-life
level **balanced by the growing buried-reduced-carbon pool** — which is exactly why the oxygenation
transition requires net burial to outpace the O2 sinks (there is no free oxidant). Life also
**enhances silicate weathering** (roots, soils, and biogenic acids accelerating the breakdown of
exposed rock), strengthening the drawdown side of the thermostat. Between burial and
weathering-enhancement, a biosphere can cool its world and pull down its greenhouse **long before
any civilization arises**, and on a mobile-lid world the buried carbon can still subduct and
eventually outgas, while on a stagnant-lid world it locks away for good. Either return path **retires
the conjugate redox pair that burial minted** — the symmetric inverse of the mint: re-oxidizing buried
organic carbon (reductant, −) back to atmospheric CO2 **debits the equal electron-equivalents of
atmospheric O2** (the conjugate oxidant is consumed), so buried(−) and O2(+) are retired together,
signed-sum-neutral per transfer; where the air is too anoxic to supply that O2, the carbon instead
returns in **reduced form** to the reduced-gas / biogenic-CH4 arm, staying negative-signed so the sign
is preserved either way. That stagnant-lid
locking is the dominant tendency but not absolutely irreversible: a thick, hot stagnant lid can
undergo **episodic partial resurfacing** (a LIP-class overturn pulse — see The interior, the
episodic regime), debiting per-cell crustal carbonate/organic stock and crediting atmospheric
carbon — its organic fraction re-oxidized against the same conjugate-O2 debit — resetting the drawdown
clock without reinstating the full mobile-lid recycling cycle.
This pulse is triggered deterministically from seed when the **sustained crustal heat flux exceeds
a threshold**, so the episodic-rebound branch stays in the outcome distribution rather than every
stagnant world cooling monotonically to a cold trap. Total carbon — summed across all its named arms
(atmospheric CO2, the standing organic/biomass carbon arm, biogenic-CH4, buried-organic-carbon, and
crust/mantle carbonate), minus whatever leaves through the escape sink, plus whatever exogenous
delivery brings in — is invariant on the global sum; fixation, respiration, burial, and
methanogenesis are **sequential paired debits and credits of these named arms** (fixation credits the
standing-organic arm; respiration, burial, and methanogenesis debit it — sequential draws on one
stock, never parallel double-counts of the same carbon), so biotic carbon never creates or
destroys it.

Life's other lasting mark on the air is a reservoir that did not exist before it: a biogenic
**free-oxygen (O2) atmospheric reservoir**, produced as the **net byproduct of photoautotrophic
primary production** — the oxygen left over once the carbon that photoautotrophy fixed is buried
rather than respired back. This is the redox partner of biotic carbon burial: only the **buried**
fraction leaves a net O2 surplus, so O2 is **credited to the O2 arm on the same
standing-organic-to-buried debit** that draws CO2 down (net positive, so O2 accumulates), while the
**fixed-then-respired fraction is O2-neutral** — its photosynthetic O2 and respiratory consumption
cancel, booking no O2 either way. The buried carbon and its freed O2 are thus mass-coupled (net O2 ==
buried carbon), and both the carbon loop and the O2 ledger stay closed. O2 does not build up the moment life starts. It is
first consumed by its **sinks — oxidative weathering of exposed rock and the buffering of reduced
volcanic gases** — and only **accumulates once net production outpaces those sinks**, a threshold
crossing that is a genuine **oxygenation transition** rather than a smooth ramp: while the sinks
dominate the air stays anoxic however long life has been fixing carbon, and once they are
saturated free oxygen climbs. Those sinks are not terminal: each is a **paired transfer**, debiting
atmospheric O2 and crediting a named **per-cell oxidized-mineral stock** (the oxidized crust the
oxygen is locked into), so oxidative weathering and reduced-gas buffering **move oxygen between
named reservoirs rather than destroying it** — only escape to space is terminal. The oxidative-
weathering sink has its own **named counterparty so oxidant is not over-credited**: each cell carries
a finite **per-cell reduced-crust stock** (the ferrous/reductant inventory the young crust holds), and
oxidative weathering is the **redox-neutralizing transfer in which the atmospheric-O2 oxidant and the
reduced-crust reductant are consumed in stoichiometric pair (both debited in electron-equivalents) and
the redox-neutral oxidized-mineral product is credited** — so the signed redox sum closes and it
consumes a real reduced reservoir rather than drawing on an inexhaustible one, the air's O2
draw bounded by the reductant actually present. This is the **real great-oxidation gating**: while
a cell's reduced-crust stock has capacity, incoming oxidant (biogenic O2 *and* the abiotic residue
below) is absorbed into the oxidized-mineral stock and the air stays anoxic; **once reduced-crust is
EXHAUSTED** (its sub-floor residual retired by the depletion-terminal rule **into the redox-escape sink
as escaped reduced-equivalents** — *not* into oxidized-mineral, since reduced-crust is negative-signed
and oxidized-mineral redox-neutral, so a unilateral transfer there would falsify the signed sum; see
Conservation & contingency) the cell can no longer buffer, and **excess oxidant accumulates in the
atmospheric O2 stock** instead. The oxygenation transition is thus the saturation of this named
reductant sink, not a tuned threshold. The reduced-gas
sink in particular has a **declared source** so its O2 draw is bounded by the conserved inventory
rather than unbounded: the reduced species (H2, H2S and the like) are a stated fraction of the
**same outgassing flux that supplies CO2**, debited from the **mantle volatile stock** and credited
as a **transient atmospheric reduced-gas reservoir**; their reaction with O2 then **debits both
stoichiometrically** and credits the oxidized product into the oxidized-mineral stock, closing the
pair. The reduced-gas arm has a **second declared source — biogenic methane**: methanogen and
anaerobic-primary-production lineage slots in Life credit a **tracked biogenic-CH4 stock** (an arm of
the atmospheric carbon reservoir carried alongside the transient reduced-gas reservoir), so its
greenhouse contribution reads off a named column rather than an asserted term. Production is itself a
**carbon-closing, redox-self-balancing transfer**: methanogenesis is a **carbon disproportionation,
2CH2O -> CH4 + CO2**, so it **debits the named standing organic/biomass carbon arm** (the explicit
per-cell conserved carbon arm of fixed CH2O-level carbon defined in Life — the same arm
respiration and the O2/burial leg draw on) by **two carbon** and **credits one carbon to the biogenic-CH4 arm and one carbon to the
atmospheric CO2 arm** (carbon closes: 2 in = 1 CH4 + 1 CO2 out; the produced CO2 is a **credit** to the
atmosphere, not a debit). In signed electron-equivalents the disproportionation is **internally
self-balancing**: one of the two carbons is reduced (C(0) -> C(-4), the **negative-signed CH4** credit) and
the other is oxidized (C(0) -> C(+4), the produced CO2, **positive-signed**), and those two internal half-credits
cancel within the reaction, so the **signed redox sum is neutral at production with no
out-of-set debit**. Unlike the burial leg (where the organic carbon's reduction relative to CO2 is the
conjugate of the freed O2, so burial redistributes the signed sum), methanogenesis **neither frees nor
consumes a net oxidant**: the positive-signed produced carbon carries the +balance that matches the
negative-signed CH4 **inside the disproportionation itself**, not via any external reductant. Its oxidation by free
O2 is the **stoichiometric paired transfer CH4 + O2 -> CO2 + H2O**: the atmospheric O2 stock and the
biogenic-CH4 stock are **both debited** (in electron-equivalents) and **CO2 is credited into the
atmospheric carbon reservoir**, conserving carbon and electron-equivalents and keeping the redox sum
closed — so the **Huronian methane-greenhouse collapse is a derived consequence of this conserved
stock crossing, not an asserted forcing**, and it is **conditional on the oxic branch** (inert where
O2 never accumulates, the reducing-solvent worlds). The oxidized-mineral stock is **not fed by biogenic O2 alone**: the **abiotic residue left
behind by hydrogen escape** has a reservoir to land in. The whole ledger is kept in **redox /
electron-equivalents** so the books close whatever the solvent is. When the solvent is photolysed and
its hydrogen fraction escapes to space — ordinary water photolysis on any world, and the wholesale
runaway-steam-atmosphere path where the boiled solvent is dissociated by XUV (see Climate) — the
abiotic credit is **the photolysed solvent's oxidant-per-H stoichiometry**: **positive for water**,
where the heavier oxidant left behind oxidizes the crust — debiting the **per-cell reduced-crust stock**
and crediting the **oxidized-mineral stock** while that reductant lasts, and accumulating in the
atmospheric O2 stock once reduced-crust is EXHAUSTED, exactly the gating the biogenic sink obeys —
paired against the solvent-hydrogen debited to the escape sink; and **zero for reducing solvents (CH4, NH3)**, where
H-escape instead leaves a **reduced residue** that credits the **reduced-gas ledger**, not the
oxidized-mineral stock, paired against the same escape debit. Either way the electron-equivalent books
balance. The redox books therefore close as a **balance — solvent-hydrogen escape against the
stoichiometric oxidized-mineral or reduced-gas credit** — not merely on the biogenic
arm: the water, reducing-solvent, boiled-world, and pre-biotic abiotic paths balance exactly, with the
residue accounted rather than vanishing, just as the biogenic path does. On a **mobile-lid**
world subduction then carries that oxidized crust into the mantle, a slow **return path** that can
release the bound oxygen over deep time; on a **stagnant-lid** world that return is zero and the
oxidized-mineral stock only grows. That standing O2 then **gates aerobic metabolism and the larger
body-energy budgets it permits** (read by Life and by the body/metabolism envelope — see Life,
Senses and minds), feeds the **ozone column that shields surface UV** once it accumulates (the
oxygenation-as-UV-shield transition Climate reads into the surface radiation dose — see Climate, air,
and ocean), and stands as a **biosignature** the air carries. The O2 reservoir set is thus
mass-closed: credited by net burial-coupled production **and by the abiotic residue (oxidant or
reduced gas, per the solvent's oxidant-per-H stoichiometry) paired with solvent-hydrogen escape**,
moved by its oxidative sinks into the oxidized-mineral stock (drawing down the per-cell reduced-crust
counterparty until it is EXHAUSTED, and partly returned by subduction on a
mobile-lid world), with escape to space the only terminal sink, so **total redox in
electron-equivalents across the atmospheric O2 stock (oxidant, +), the transient reduced-gas stock
(reductant, −, including its biogenic-CH4 arm), the per-cell reduced-crust stock (reductant, −), the
per-cell oxidized-mineral stock (0), and the **buried**-organic-carbon stock (reductant, −, carbon
sequestered below its CO2 oxidation level; standing organic carbon cycles **redox-neutral**, its
fix/respire O2 washing) — is invariant on the global sum**. Biogenic O2 production is **not a one-sided
credit**: photoautotrophy makes a **conjugate redox pair** — reduced organic carbon and free O2 in equal
electron-equivalents — and respiration recombines them, so carbon that is fixed and then respired is a
**wash** and its standing organic carbon is booked **redox-neutral** (no net O2 while it cycles). Only
the **buried** fraction leaves a lasting pair: at burial the sequestered carbon is booked as a
**reductant (−)** and its conjugate **O2 (+) credited to the air**, the two **minted together** so each
transfer is signed-sum-neutral. The global sum is therefore **unchanged** — atmospheric O2 accumulation
is exactly **balanced by the growing buried-reduced-carbon pool** (and other buried reductants), so "the
O2 arm rises" means O2 climbs relative to its pre-life level as a **redistribution** (oxidant to air,
reductant to crust), never a net creation — which is why the oxygenation transition requires net burial
to **outpace the O2 sinks** (oxidative weathering debiting O2 + reduced-crust, reduced-gas buffering),
not a free oxidant source.
Biogenic-CH4 production likewise conserves the signed sum by the carbon species' oxidation states (two
reductant organic carbons → one more-reduced CH4 plus one oxidized CO2, balanced within the
disproportionation). Together with abiotic photolysis (oxidant credit paired against solvent-H debited
to the escape sink — positive for water, zero-oxidant / reduced-gas for reducing solvents), minus
cumulative escape, plus exogenous delivery, the redox ledger **closes on the global sum** across the
water, reducing-solvent, boiled, and pre-biotic paths alike.

Nitrogen runs its own mass-closed loop with the same discipline but different fluxes: it sits
mostly in an **atmospheric stock**, is **fixed into the per-cell crustal and biological stock**
by **abiotic chemistry — lightning, impact-shock heating, and UV photochemistry trickling NOx into
the crustal stock even on a sterile world** (so a pre-life crust is not nitrogen-barren and the
abiogenesis bootstrap is not hardened by a missing nutrient) — by weathering, and, once life
appears, by **life's uptake**, and is **returned to the air** by outgassing and by the
decay-and-recycling of dead biomass — the same return path that releases the per-cell nutrient
stock back to the cell. As with carbon, the **mobile-lid vs stagnant-lid** fork governs whether
buried nitrogen recycles or is locked away: a **mobile-lid** world carries a **nitrogen mantle
stock** (subduction in, a fraction returned by arc and hot-spot outgassing), while a **stagnant-lid**
world accumulates buried nitrogen with no return. Atmospheric escape is its only terminal sink, so
**total nitrogen across the atmospheric stock, the per-cell biological stock, the per-cell
crustal stock, and the mantle stock — minus escape, plus exogenous delivery — is invariant on the global sum**. Because this same nitrogen
is a limiting nutrient (see below), its loop is what ties the air's composition to the fertility
of the ground.

Geology also acts in sudden, violent strokes. **Impacts and large igneous provinces (LIPs)**
are first-class geological and volatile agents, modeled as **seeded, deterministic events acting
on the cell grid**. They **resurface affected cells**, adding to their crustal and volcanic stock;
they **pulse the conserved carbon and nitrogen reservoirs**, injecting or releasing CO2 and
aerosols — a LIP delivers a transient outgassing surge followed by an enhanced-weathering rebound,
and an impact into carbonate target rock **outgasses shocked-carbonate CO2 as a paired credit to the
carbon reservoir**. The albedo and weathering perturbation is not left as a free-lifetime forcing:
the dust and ejecta loft a **transient atmospheric dust/ejecta aerosol stock**, credited at impact
and then **debited by settling and washout into the per-cell crustal stock over a settling timescale
derived from the column depth and gravity**, so the cooling interval closes by mass rather than
being a tuned parameter. The impactor's **kinetic and thermal energy** is accounted on the same
footing as its volatiles, now that interior-thermal energy is a conserved reservoir: the delivery
machinery carries a **paired energy credit from the declared external kinetic-energy source** — into
the **interior thermal-energy reservoir** for the buried fraction and into **Climate's per-cell
surface energy-balance stock** for the rest (whence it leaves through the super-linear OLR sink Climate
already owns) — so an impact warms the world by debiting an external source rather than creating heat,
and every credited arm has a stated path back to the radiate-to-space sink (see Conservation &
contingency). Impacts are also the channel
through which the **bounded exogenous volatile delivery** of Conservation & contingency physically
arrives: an infalling body carries a seeded, deterministic fraction of volatiles from outside the
system, credited **species by species into the named reservoirs** — water into the **solvent
stock**, CO2 and organics into the **atmospheric carbon reservoir**, N2 and N-organics into the
**atmospheric nitrogen reservoir**, and the remainder into a **residual volatile stock** — each
paired with a debit from the declared external source, so the five-species invariant is not broken
at the point of delivery — distinct from a LIP, which only redistributes the world's own mantle
store. So the volatile budget gains here as well as bleeding to escape, and the global sum still
closes because each delivery is a paired credit from the declared external source. Only after the grid and the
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
cross. That accumulation is **sub-linear in time and approaches a finite ceiling well below unity on
a marginal world** — the per-step increment diminishes as the unfavorable sub-conditions erode the
prebiotic intermediates as fast as they form — so a barely-marginal world does **not** drift toward
certainty merely by waiting out a long age; only a world comfortably in-band earns a near-certain
crossing over an epoch. Realized against the per-event, seed-addressed deterministic draw, each world
sees an exact reproducible yes-or-no while the ensemble sees a graded fraction of worlds catching —
the mechanism that widens the alive-middle from a knife-edge into a genuine basin.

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
budgets however rich its GPP. But oxygenation is **double-edged, not purely a benefit**. Free O2 is
also a **toxin and selective catastrophe for the anaerobic incumbents**: rising atmospheric O2 enters
the per-cell mortality field as a **trait-keyed oxygen-toxicity term weighted by an O2-tolerance trait
axis**, scouring the intolerant bins of the anaerobe slots exactly as the Great Oxidation was a mass
extinction, while the aerobic-tolerant minority radiates into the vacated reservoir. The biosphere's
methane greenhouse contribution is itself a **named, mass-closed reservoir, not an asserted forcing**:
**methanogen and anaerobic-primary-production lineage slots credit a tracked biogenic-CH4 stock** — an
arm of the atmospheric carbon reservoir carried alongside the transient reduced-gas reservoir. Production
is a **carbon-closing, redox-self-balancing transfer**, not a one-sided credit: because methanogenesis is a
carbon disproportionation (2CH2O -> CH4 + CO2), every two units of standing organic carbon consumed yield
**one CH4 and one CO2**, so production **debits the named standing organic/biomass carbon arm** — the
explicit per-cell conserved carbon arm of fixed CH2O-level carbon defined above, the same arm
respiration and the O2/burial leg draw on — by two carbon and **credits one carbon to the biogenic-CH4 arm and one carbon
to the atmospheric CO2 arm** (carbon closes: 2 in = 1 CH4 + 1 CO2 out; the produced CO2 is a **credit** to the
air, not a debit). The redox sum is **neutral at production** because the disproportionation is
**electron-self-balancing within itself**: one carbon is reduced to the negative-signed CH4 and the other
oxidized to the positive-signed produced CO2, the two internal half-credits cancelling. Unlike the
O2/burial leg (where the organic carbon's reduction is the conjugate of the freed O2, so burial
redistributes the signed sum), methanogenesis **neither frees nor consumes a net oxidant** — the
negative-signed CH4 is matched by the produced CO2 inside the reaction, not by any external reductant debit. The methane **greenhouse
forcing reads off that tracked column** rather than being asserted, consistent with the climate
section's rule that the greenhouse follows whatever species the atmosphere actually contains. And the
same rising O2 **oxidizes that biogenic-CH4 stock by a stoichiometric paired transfer** — CH4 + O2 ->
CO2 + H2O, debiting both the atmospheric O2 stock and the biogenic-CH4 stock and crediting CO2 into the
atmospheric carbon reservoir (carbon conserved, electron-equivalents conserved) inside the existing
redox ledger — so the **methane greenhouse term collapses as a derived consequence of a conserved stock
crossing**, not an asserted forcing, handing off to the climate section's greenhouse machinery, which
can drive the snowball arm (the Huronian glaciation). This methane-collapse crisis is **conditional on
the oxygenation transition actually occurring** (the oxic branch): on reducing-solvent worlds where O2
never accumulates it is inert. So oxygenation is simultaneously a metabolic gate, an anaerobe
mass-extinction, and a climate crisis. GPP is the gross figure, not the trophic base: an **autotrophic
respiratory fraction** is consumed by the producers themselves for their own
maintenance, leaving **net primary production (NPP)** as the energy actually available to anything
that eats them — so the trophic base, and the carrying capacity built on it, is denominated in NPP,
not GPP. That respiratory fraction is **not fixed at ~half but rises with the cell's thermal
regime**, exactly as heterotroph maintenance does: autotrophic respiration climbs with temperature
faster than gross photosynthesis, so carbon-use efficiency falls in warm cells and a hot biosphere is
**NPP-poor at equal GPP** — burning a larger share of its gross production on producer upkeep — rather
than respiration-pinned at one value across all worlds. Above that base, each higher trophic level draws from the level below it at a **bounded
per-level transfer efficiency applied to net production**, and that efficiency is **conditioned on
the medium and biochemistry, not a universal constant**: roughly **ten percent** is the qualitative
anchor for aquatic and solvent-immersed webs, but it floors near **one-to-five percent** for surface
and terrestrial webs whose producers lock energy into poorly-digestible structural biomass, the
exact value a bounded function of the medium's phase, the dominant biochemistry, and producer
digestibility. So total heterotroph biomass in a cell is **energetically anchored to its
NPP after this efficiency** rather than fabricated — but this figure is the **carrying-capacity
ceiling (the long-run attractor) that each consumer slot's flux/maintenance/mortality balance
relaxes toward, NOT a hard per-step renormalization or clamp of summed heterotroph biomass**. A
slot's consumption flux may **transiently overshoot its energetic share during a prey boom** and
the summed reservoir may transiently ride above the NPP-after-efficiency ceiling; that overshoot is
desirable — it is precisely what creates the predator-prey limit cycle the trophic oscillator below
needs, and a hard per-step clamp on the summed reservoir would suppress it. The dynamics therefore
oscillate **around** the ceiling rather than being pinned to it instant by instant. That transfer efficiency bounds the *ceiling*, but
the per-step transfer is not a one-way top-down energy allocation that fills consumer slots from the
producers down: it is a **bilateral consumption flux** that simultaneously **credits the consumer
slot's reservoir and debits the prey slot's reservoir**, conserved as a true predator-prey transfer.
The flux is a **saturating (Holling-type) functional response of prey density** — rising with prey
abundance but leveling off as the consumer saturates — so a thin prey reservoir limits offtake while an
abundant one is grazed near the consumer's handling ceiling, and the efficiency cap merely sets the
fraction of the debited prey biomass that survives as consumer biomass. The remainder — the 90-99%
lost per transfer, **respired and recycled** — is **not destroyed but a paired credit to the per-cell
available-nutrient (detrital) stock**, returning to the same nutrient loop that GPP and net production
draw from: so the consumption flux closes exactly as **prey-debit == consumer-credit +
nutrient-recycle-credit**, a true paired debit and credit of the same amount, with no mass created or
destroyed. The per-cell conserved population invariant accordingly **nets this consumption-respiration
debit** — the lost fraction leaves the lineage-slot sum and lands in the nutrient stock, summed for the
conservation assertion and the reservoir debit exactly as the mortality field's terms are. Because consumption **draws the prey level down rather than leaving it untouched**, the web
carries genuine **top-down control** — trophic cascades, keystone predation, and predator-prey limit
cycles — and the prey-debit/consumer-credit coupling is itself a **second structural, endogenous
boom-bust oscillator**, the trophic complement to the host-pathogen and maturation-lag cycles below.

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
rather than choosing freely, and in a constrained direction: **density-independent mortality**
(catastrophe, the early cells of a post-radiation recolonization) selects toward the **r** end, while
**sustained near-K density with resource stability** selects toward the **K** end. This r/K axis —
how reproductive investment is allocated — is distinct from pace-of-life, which the disease and
senescent terms already carry. The **birth inflow to the youngest cohort** is this fecundity acting on
the mature cohorts, and together with the environment-and-trait mortality field and the per-cell
carrying capacity it sets the population's **intrinsic growth rate** — whose ceiling (the maximum
rate of increase a cell's population can sustain) and whose **generation time** therefore follow
from biology, not from energy and density alone: larger, slower-metabolizing organisms approach a
cell's carrying capacity more slowly, smaller faster-metabolizing ones more quickly. Lifespan
mirrors this — larger, slower-metabolizing organisms in colder cells **live longer**, lengthening
cohort residence, and carry a correspondingly **lower background senescent mortality** beneath the
environment-and-trait mortality field, while small fast warm-cell organisms turn over fast under a
higher intrinsic death floor. The *shape* of that baseline is itself a function of complexity, not a
universal age-accelerating curve: for sub-complexity lineages (microbes, hydra-like organisms with
no differentiated soma) the senescent baseline collapses to a **constant, cohort-independent
attrition rate** — stochastic metabolic failure rather than aging — and the **age-accelerating
Gompertz-like term emerges only with complexity and a differentiated soma**, the baseline
transitioning smoothly from flat to age-structured across the complexity gradient. This realized fecundity is not fixed: it **reads the cell's per-cell
energy surplus** — the NPP-and-nutrient budget remaining after a **metabolic maintenance cost** is
paid. That maintenance cost, the upkeep per unit biomass, **scales with metabolic tempo and the cell's
thermal regime but falls with body size**, so warmer cells and higher-metabolism bodies spend a larger share
of the cell's energy/nutrient budget on upkeep and leave a smaller reproductive surplus, while
colder, slower-metabolism bodies bank more; the split merely partitions the existing budget into
upkeep versus reproductive surplus and creates nothing. Fecundity draws only on that surplus, so
births rise where a cell is energy-rich or under-occupied and fall under scarcity or crowding, and
they are gated down toward the edges of the recorded viability window (thermal, solvent, chemical,
pressure, light, or radiation stress). This completes a symmetric, environment-driven demography:
births up with surplus, deaths up with stress, all at the cohort and trait-frequency level with no
individuals.

Populations spread and persist according to **carrying capacity and dispersal expressed in
per-cell-area terms**: each cell can support only so much — its carrying capacity built from NPP
and the available-nutrient stock — and organisms move between cells as fluxes. Growth toward that
capacity is **density-dependent and S-shaped**: net growth slows as a cell fills, so a cell
approaches its carrying capacity on a logistic curve rather than jumping to it instantly or
climbing without bound. Nor is the climb smooth. **Disease is an explicit per-cell, density-
dependent process** carried as the **disease reservoir's own dynamical state** — an infected/recovered
prevalence stock, not a memoryless function of current density — with a **recovery-and-immunity lag**:
the infected stock builds, drains into a recovered/immune stock that **wanes back to susceptible only
slowly**, and so the host-pathogen system **cycles endogenously** without any external forcing. Its
likelihood and severity **rise with population density** as crowding makes transmission easy, joined
by a **frequency-dependent term proportional to prevalence** for contact and aerosol pathogens that
persist in a dense core and spread along the dispersal links even as density falls — the balance
between the density-dependent and frequency-dependent components being a **trait of the disease
reservoir, not a free parameter** — and the disease **propagates across the same cell-to-cell
dispersal links** that carry organisms, reading the same trait-distributions — resistance, dispersal
range, energy needs — that the catastrophe mortality term reads. Together with the **cohort
maturation / residence lag** (the delayed density dependence by which births entering today only
mature into competitors and breeders after the cohort-residence delay — see How it's modeled), this
gives the biosphere **at least one structural, endogenous boom-bust oscillator**: host-pathogen
cycles and maturation-lag overshoot arise from the dynamics themselves, so the required boom-bust
non-monotonicity is **satisfiable on a quiescent, catastrophe-free world**, not only on one shaken by
exogenous impacts and LIPs. Where a civilization exists it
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
reproduce the same boom-and-bust history. The **per-cell mortality field is a vector of named,
separately trait-weighted terms** — environmental, disease, senescent, catastrophe, and the social
terms below (war, famine, persecution) — **not a single pre-summed scalar**. Each term carries its
**own trait-keyed survival weighting** against the lineage's trait-distributions, and the terms are
**summed only for the conservation assertion and the reservoir debit** — never summed before that
per-trait weighting biases which bins survive. This is load-bearing: a **catastrophe and an epidemic
of equal total magnitude must leave different surviving trait-distributions** (the catastrophe
weighting on heat tolerance and dormancy, the epidemic weighting on resistance and density), which a
pre-summed scalar field could not represent. The social engines deposit their deaths into this same
vectored field: war, famine, and persecution enter as **additional named terms**, each with its own
trait weighting (see Civilizations), exactly as the catastrophe term does, and only the sum debits the
**single conserved population reservoir** — so the reservoir remains the single owner and sink of all
death in the world while the surviving distribution still reflects *which* terms did the killing. The
**conserved population invariant is the sum over all lineage-slot reservoirs in the cell** (the fixed-K
lineage-slot array below), not a single scalar stock: "single owner and sink" means **Life is the sole
engine that debits those slot reservoirs**, reconciling the conservation statement with the per-slot
model. The invariant **nets the consumption-respiration debit**: biomass lost to per-transfer
inefficiency leaves the lineage-slot sum but is conserved as the **paired nutrient-recycle credit**
to the per-cell available-nutrient stock (above), so the consumption flux moves mass between named
reservoirs rather than destroying it, exactly as the mortality terms debit the population reservoir
into their named counterparties. **Disease itself is owned
here, in Life, and computed once**: the civilization engine that treats plague as a collapse
pressure only *reads* this engine's per-cell disease mortality and never advances disease of its
own, mirroring how the surface radiation dose is produced by climate and read a second time by
biology.

The trait representation is fixed at the directive level. Each **trait axis is a fixed-bin frequency
distribution** — a histogram of **fixed dimension** over that axis's pre-enumerated bins — **not a
scalar mean**. Selection on an axis is **bin re-weighting by a trait-keyed survival function** (the
mortality field's per-trait weighting below picks which bins survive), and divergence is a
**distribution splitting**, never a drift of a single mean — so a population can carry a wide or
bimodal distribution and a catastrophe can hollow out its middle, which a mean cannot represent. The
trait axes themselves are a **fixed, versioned basis** — the emergent-trait axes whose corners a
slot may *happen* to occupy (information-integration capacity, sociality, manipulator capability) are
**pre-enumerated, never created at runtime** and carry **no privileged status as selection targets**; novelty is **bounded recombination of values within
that fixed basis**, the values radiating across the bins while the axis set stays closed. This is
sufficient precisely because the required outcome census is itself a **finite enumeration of target
corners**, each of which must map to a reachable region of the basis; there is no unbounded
axis-creation anywhere in the model.

The per-cell biosphere is a **fixed-K array of lineage slots** (K a versioned cap), each slot a
**trait-distribution over the basis plus its own population reservoir**, taggable **empty / wild /
domesticated**, with **trophic levels as explicit slots** (producer, herbivore, higher consumer)
rather than an implicit web. **Speciation splits a slot's distribution into two** when an
isolation-plus-divergence criterion fires (habitability-barrier isolation outpacing the residual
exchange floor below); **when K is full and a split must be honored, slot exhaustion resolves as
competitive exclusion, not fusion**: of the least-distinct pair of live slots, the **weaker — lower
fitness / smaller reservoir — goes extinct, returning to empty, and its biomass redistributes to the
competitors** that excluded it. Lineages are never merged into a chimeric trait-distribution (real
lineages do not fuse); the bounded operation is an **extinction** that frees the slot, mirroring the
notable-figures retire-and-reuse pattern, so the slot count is **hard-bounded
by K and never a growing set of discrete entities**. Because exclusion removes the *loser* rather than
collapsing the most-similar sisters, an adaptive radiation can fill K with close relatives without the
cap perversely erasing the youngest sisters first. That hard bound is exactly what satisfies the
bounded-growth requirement *while* admitting what the spec demands elsewhere: multiple coexisting
lineages, distinct biospheres in distinct cell bands, branching populations, horizontal gene transfer
between populations, explicit trophic structure, and land use driving some lineages locally extinct
or domesticated (see Tools). Distinct biospheres in distinct bands are distinct slot-arrays in
distinct cells; a branching lineage is a slot-split; an extinction is a slot returning to empty.

Over the long run, life **does not climb a ladder toward mind**. The simulation begins with simple,
broad microbial life, and any increase in maximal complexity is **passive diffusion against a left
wall** — a lineage can lose complexity or stay simple far more easily than it gains it, so the
*ceiling* of the distribution drifts upward over an age while the mode stays microbial, with **no axis
that pulls selection toward integration capacity or mind**. There is no privileged trajectory and no
narrowing toward a mind-bearing lineage; on the rare world where a slot does land in the mind-bearing
corner of the trait basis, that is **one emergent outcome among many, not the destination** the
dynamics were aiming at. This all
runs entirely at the population and lineage level, never the individual, and turns on three
contingent steps whose **product is what makes mind rare** — not any directional bias. Like abiogenesis, each is a **soft hazard integrated over alive-time** — a graded
slope across a band around the old threshold, not a cliff — so marginal worlds yield a real fraction
that cross rather than a clean line with nothing complexifying beside it. First, a **complexity
transition** toward multicellular or aggregate organization, **gated by sustained per-cell energy
surplus** and a suitable medium, with its energy cost modulated by the world's **surface gravity**
(the single mass-radius value used for escape and the interior, now read by biology too), and —
where the biochemistry depends on oxidative metabolism — **co-gated on sufficient accumulated free
oxidant**: a pre-oxygenation biosphere may sustain high chemoautotrophic GPP indefinitely without
ever crossing complexity absent an alternative oxidant, so the oxygenation transition (see Geology)
can be the rate-limiting step, not the energy surplus; where anaerobic routes exist (syntrophic
consortia, alternative electron acceptors) the oxidant gate is **replaced by the appropriate
biochemical co-condition** rather than dropped. Where the surplus never appears, the transition
never happens. The "sustained" in *sustained surplus* is a
**leaky accumulator, not a resettable clock**: it fills while surplus is present and drains slowly
when surplus lapses, so a single boom-bust dip **dents progress without erasing it** and a
post-catastrophe surplus spike can top it over the line — the requirement to sustain surplus and the
required boom-bust history stop being in tension. Second, **diversification as branching
populations** — a **slot-split** in the fixed-K lineage array (above): a slot's trait-distribution
**splits into two** once cell clusters are **isolated by habitability barriers** and the two halves
diverge past a criterion, the two daughter distributions each carrying their own population
reservoir. Microbial **horizontal gene transfer is modeled as cross-slot trait-distribution exchange
that tapers as complexity rises** — but tapering only to a **low residual floor** above a complexity
threshold (introgression and endogenous-element exchange, not prokaryotic-scale transfer), never to a
re-homogenizing flood: below that floor, habitability-barrier isolation produces **stable
distribution divergence**, the floor set low enough that isolation outpaces exchange so the slot-split
is not blocked. The exchange rate is **gated on inter-slot trait-distribution distance as well as
complexity**: real HGT falls steeply with divergence regardless of complexity, so **distant slots
exchange little and similar slots exchange more**. This keeps very divergent microbial slots from
freely re-homogenizing two independently diverging lineages — preserving microbial speciation even
among low-complexity slots where the complexity taper alone would leave exchange high. Third, ordinary **environment-keyed selection on the fixed trait basis** — the same neutral,
local bin re-weighting that runs everywhere, with **no axis that privileges
information-integration capacity, sociality, or manipulator capability as a selection target**. Those
emergent-trait corners of the basis are reachable like any other, and on a **rare** world this neutral
selection happens to land a slot in the mind-bearing corner as **one outcome among many** — never
because the dynamics steer toward it. The rarity is not a teleological narrowing but **falls out of the
gate-and-hazard product**: complexity, oxidant, isolation, and the soft mind-emergence hazard
multiplied together, exactly as abiogenesis is a soft hazard, so the mind-bearing corner is occupied on
only a thin fraction of worlds without any pull making it the goal. None of these is a single required spine: where the world allows alternatives —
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
**adaptive radiation**: the catastrophe does not raise a cell's intrinsic carrying capacity (which
is NPP times nutrient, and a catastrophe lowers, not lifts, NPP via GPP); instead emptied cells carry
**relaxed competition and a larger fraction of capacity available to the survivors** as
interspecific interference drops, together with an **effective near-term surplus** while the
producers recover ahead of the higher trophic levels, and the surviving lineages' trait-frequencies
**diverge to refill the vacated niches**. This
boom-after-bust, expressed entirely at the trait-frequency and per-cell-density level, is a
primary accelerant of the long biography — reshuffling which corners of the trait basis get explored,
without steering the exploration toward any particular one — and so it widens the diffusion that may,
on a rare world, happen to reach the mind-bearing corner, contingent, as always, on survivors existing
at all.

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
no type is structurally easier than the others. The mind-emergence **hazard-band centers are the
most-constrained, last-tuned degrees of freedom** in the calibration, so to keep rarity a property
of the world model rather than a tautology of the fit, the **rarity floor must hold even with the
upstream gates set at the loose end of their bands** — "intelligence is rare" is required to survive
the most permissive consistent upstream tuning, not manufactured by tightening it.

Before minds, bodies. **Body size, body plan, metabolic rate, and tolerances are not free
inventions but bounded functions of per-cell physical state**, carried as population and cohort
trait-frequencies. Characteristic achievable size scales against the world's **surface gravity** —
the same single value the mass-radius rule hands to escape and the interior, now consumed by
biology so one gravity drives all three layers rather than being computed for two and dropped by
the third; a heavy world bounds organisms small and stout, a light world permits the large and
slender. Locomotion, structural support, and sensory reach follow the **medium** — the cell's
solvent and atmosphere, their phase and density. Metabolic tempo tracks the **thermal regime** and
the **solvent's operating temperature** — the same per-cell climate temperature the viability
window reads — and the metabolic rate **per unit biomass falls with body size** (sub-linear
whole-organism scaling), so the **mass-specific cost is lowest in the largest organisms** — the
per-gram tempo of the largest, coldest-cell organisms runs slowest and the smallest, warmest
fastest — even though the **total whole-organism maintenance cost still rises with size**.
Demography reads both faces of this: the **per-gram rate** sets tempo, generation time, and cohort
residence, while the **whole-organism cost** sets maintenance and the reproductive surplus that
remains after it (see Life). Metabolic tempo also reads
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
Manipulator capability is one of the emergent-trait corners a lineage's slot may *happen* to occupy
(see Life) — carrying no privileged status as a selection target, no process steering toward it —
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
(hive or diffuse) over information concentrated in one body (solitary) — but that bandwidth is itself
**bounded by the lineage's realized sense set** (see Senses above), not free: a touch-and-thermo-only
lineage carries low signaling bandwidth and is biased toward solitary, while a **higher-bandwidth
signalling modality** permits the colony signaling a hive or diffuse mind needs. That high-bandwidth
signalling is **reachable without electro- or magnetoreception** — **chemoreception alone can carry
colony signalling** (pheromonal/chemical-trail bandwidth), as can mechano- or visual signalling — so
mind-type reachability is **not correlated with, and not starved by, a dead-dynamo world** the way it
would be if the bandwidth route ran only through field senses. The **diffuse-mind condition is a
parallel OR**, not a single extra AND stacked on the hive condition: a diffuse mind is reachable by
**direct physical connectivity OR dense electrochemical field overlap OR a chemical-syncytial route**
(diffusing shared chemistry across a connected body), so it sits in a **wider, independently-reachable
basin** rather than behind the hardest of those routes. And **reproductive strategy and kin
structure** shape how far sociality can go. Mind type is encoded as a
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
much **structured variation** each carries. "Structured variation" is defined **operationally and
strictly inside the gate**: **every perceivable (sense × phenomenon) pair produces a gated summary
regardless of whether it is admitted**, and the admission score is a function of **that summary's own
descriptors only — never the true field**. The score reads the post-gate summary's spread, trend,
and per-phase structure (a channel that is flat or pure noise after the gate scores low; one carrying
a clear level difference, trend, or phase pattern scores high), and the loop **admits the top-K** by
that score with a **stable-content-key tie-break** (below). Because admission never consults the true
variable — only the already-degraded summary — the omniscience concern is closed at admission as it
is at scoring. Each channel keeps a **fixed-size, low-order joint summary** keyed to the candidate's
own tuple, wide enough to express more than marginal laws: a **small fixed budget of qualitative
marginal descriptors** (typical level, spread, trend sign, typical level per perceived phase) **plus
a small fixed contingency grid** — banded level of one channel cross-tabulated against banded level
of another (bounded bands × bounded arity) — so **threshold and gated laws** are representable, **plus
a running banded summary of the derived quantity (A⊕B)** once a candidate proposes that combination,
so **conserved and trade-off laws** are representable — plus a tiny ring of recent exemplars for
anomaly detection. It is never a growing log: bands and arity are bounded by constants, so the summary
stays **fixed-size and per-step cost stays flat**, and the observation set a hypothesis is scored
against **does not grow with deep time**. Observations are held at the group level, per cell, as an
aggregate stock that spreads cell-to-cell along contact links like any other.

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
cannot run away. A published derived channel has a **defined lifecycle**: it is **live iff its
publishing node is confirmed**, and on **overturn or eviction of that parent node, the channel and
every candidate and node that depends on it are retracted in one deterministic pass, in canonical
node order** — so a phase channel does not outlive the periodicity that justified it, and the graph
cannot carry orphaned derived variables.

A confirmed relation does more than publish a channel: it also carries **prohibition semantics** — a
held form **publishes the observation regions its own grammar declares impossible**, stated strictly
in gated-channel terms (a confirmed threshold form declares "this channel never exceeds band X"; a
confirmed conserved form declares "A⊕B stays within band b"; a monotonic form forbids a reversed-sign
step beyond noise). These forbidden regions are not a new authored attribute but a deterministic
readout of the relation-type and its fitted bands, recomputed when the node is confirmed. They are
what give being-wrong a falsification edge rather than only a fit race (below). This graph is exactly the object that later fossilizes on
collapse (see Knowledge across the ages) — no separate knowledge representation is needed. So that the collapse
partition can be a genuine function of computed state, each confirmed node also carries **two
collapse-relevant scalar tags**, computed when it is confirmed and updated as its downstream graph
grows: an **institutional-breadth score** (how many cells and institution-types hold it, read from
the per-cell knowledge stock and the institution-frequency aggregates the civilization engine
already tracks) and an **infrastructure-dependence score** (how many of its dependency-ancestors
require a tool-capability that fails if the per-cell material stock drops). These two scalars are
what the inheritance partition consumes on collapse (see Knowledge across the ages); they are read
off aggregates the engines already keep, not a new authored attribute.

The civilization runs a deterministic loop over this model: it refreshes the bounded summaries
through the gate, then from the current variable set and the grammar **generates a bounded frontier
of candidate hypotheses** — restricted by the arity cap, by **graph-locality** (candidates form
among variables already linked or near in the graph and from newly-published channels, so the
search expands outward from what is known rather than rescanning the whole space), and by a fixed
candidates-per-step budget. Graph-locality would otherwise forbid the **first arity-2 candidate over
two *independent* raw observation channels** — exactly the candidate a conserved/trade-off law needs,
since its two arms start unlinked — so a **bootstrap-adjacency rule** is stated: **raw observation
channels co-resident in a cell are mutually adjacent for arity-2 candidate formation**, a complete
graph over the **capped admitted-channel set** (which stays within the **channel-cap²** bound and so
adds no unbounded cost). With this seed adjacency the **A⊕B band can populate** and conserved /
trade-off laws are **recoverable under the candidates-per-step budget** rather than being structurally
unreachable. It **scores** each surviving candidate by how well its form, read off
the bounded summaries, predicts the observations it claims to relate, and **penalizes complexity** —
a qualitative **Occam pressure** rising with arity, relation elaborateness, and graph depth, under
which a simpler account beats a needlessly elaborate one at equal fit. The candidate set carries a
**total order that is the lexicographic tuple of stable content keys — never allocation or admission
order**, so it is stable across channel eviction and readmission and the same world reaches the same
candidates in the same order every run; score ties break on this same content-key order. The key is
defined for **every arity**, not arity-1 alone: a candidate's key is the **lexicographic sort of its
per-channel (sense-id, phenomenon-id) keys, followed by the relation-type-id**, with an explicit
**ordered-vs-unordered convention keyed to the relation-type** — **ordered** (channel positions kept
as given) for **causal-precedence** forms, **symmetric / sorted** (the per-channel keys sorted before
the comparison) for **conserved and trade-off** forms — so an arity-1 key is just the degenerate case
`(sense-id, phenomenon-id)` then relation-type-id. This is exactly the order the **cross-impl parity
test** relies on. Every dimension that could blow up is bounded by a stated
constant — channels, arity, candidates per step, live hypotheses, and graph depth — so cost is flat
per step and per cell, never combinatorial and never growing with deep time. Eviction at the
live-hypothesis cap is **dependency-protected**: a node with **live descendants or a published,
in-use derived channel is ineligible**, and eviction selects the **lowest-scoring eligible leaf**, so
a deep dependency chain can assemble under the cap instead of thrashing its own foundations. For this
to work the **live-hypothesis cap H must be at least the longest dependency-chain length plus a
working-frontier margin**, a constraint the versioned constant H is set to honor. The loop
carries explicit guards, all of them now structural. **Anti-authoring**: only the grammar of forms
is ever written down. **Anti-omniscience**: scoring consumes only summaries, the lossy gate is the
sole one-way bridge from truth, and no model object can hold a quantity. **Anti-stall**: any channel
carrying structured variation always yields at least a low-arity candidate the loop will confirm,
and passive observation keeps refreshing anomaly pressure even for a lineage that cannot run
experiments, so a perceiving, surplus-bearing civilization is never frozen forever at zero
knowledge. This guarantees **non-zero confirmed knowledge, not monotonically growing knowledge** —
the two must not be conflated into a free progress ratchet. The anti-stall floor is "never frozen at
zero," **not** "always accruing": it **terminates at a gate-saturation fixed point**. Once every
above-floor candidate within the locality and arity caps is confirmed-or-falsified and **no new
structured variation arrives** (no new channel, no new published derived channel, no fresh anomaly),
the loop is **correctly idle, not stalled** — a confident, adequate-but-shallow community that
discovers nothing more is a legitimate terminal outcome. Different gates thus reach **different
terminal knowledge breadth**, and the design does not homogenize late outcomes toward a common
ceiling. The guarantee is **scoped to a civilization-threshold group whose loop is actually
active**: a sub-threshold or post-collapse perceiving group that lacks the surplus to run the loop
accumulates no confirmed hypotheses, which is **correct rather than a stall** — surplus is the gate
the loop sits behind, and the anti-stall guard covers only groups past that gate, not groups that
never reach it. The anti-stall guard and the dogmatism-raised **entertainment floor** (see Belief and
culture) would otherwise contend — a high enough floor could dismiss the very candidate anti-stall
promises. Anomaly-pressure relief on the floor's dogmatism term (the **entertainment floor's
dogmatism term is subject to the same anomaly-pressure relief that decays entrenchment**, see below —
mounting anomalies against a dogmatic consensus erode the dogmatism contribution to the floor) is
**necessary but not sufficient**: a candidate dismissed *below the floor is never tested*, casts zero
observations-against-consensus, and so mounts **zero anomaly pressure**, while the unease counter-force
is indexed only to nodes that *were* entertained and mythologized — so a worldview that suppresses a
whole relation-class manufactures a **blind spot the relief can never reach**, and for such classes
permanent lock-in *would* be an attractor. The resolution therefore adds a guard that **dominates the
entertainment floor for a rotating minimum quota**: each step a **bounded number of the
highest-structured-variation candidates currently below the floor are force-entertained** — tested but
down-weighted — on a deterministic rotation across the below-floor set, so a **suppressed-but-real
relation-class can accrue genuine anomaly pressure against the very worldview that suppresses it**. The
down-weight applies to the force-entertained candidate's **selection weight only** — so it cannot be
prematurely promoted to consensus on the strength of a quota slot — and **never to the anomaly pressure
it contributes against the incumbent**: that pressure is measured at **full strength**, undamped by the
floor. Otherwise a dogmatic-enough floor would scale the force-entertained candidate's pressure to
negligibility and re-open a merely softened blind spot, leaving the quota anti-lock-in in name only.
This force-entertained full-strength anomaly pressure writes to the **same anomaly-pressure state** the
fixed-point "no fresh anomaly" clause already inspects for above-floor observations — so the
gate-saturation clause and the force-entertainment-termination clause are **one condition, not two**: a
single fixed-point test over a single anomaly-pressure state, fed by both above-floor and force-entertained
below-floor observations.
The "deterministic rotation" is bound to the candidate set's **content-key total order** to stay
reproducible under churn: the rotation iterates the below-floor set in **content-key order using the
same tie-break** (structured-variation ties resolve on content key, exactly as score ties do above), and
the **rotation cursor is a content-key position, never an array index**. Because the cursor advances over
content keys rather than slots, **readmission and eviction churn in the below-floor set cannot perturb the
rotation** — a candidate dropping below or rising above the floor between steps shifts which keys are
present but never which key the cursor resumes from — closing the most likely determinism-regression
hiding spot.
This quota does **not** make the loop perpetually live: force-entertainment **also terminates** once
the rotation has **cycled the entire below-floor set with no candidate accruing anomaly pressure**.
That exhaustion-without-pressure is **part of the gate-saturation fixed-point condition itself** — the
fixed point requires the above-floor set resolved *and* the below-floor set rotated to exhaustion
without fresh pressure — so a force-entertained candidate that finds nothing cannot keep an otherwise
saturated loop accruing work forever; only a candidate that *does* mount pressure reopens the loop, and
that is exactly the "fresh anomaly" the fixed point already excludes from idleness. Because the cursor
advances over content keys, a candidate that drops below the floor *after* the cursor has passed its
content-key position is inserted **behind** the advancing cursor and would be skipped within the current
cycle; to avoid declaring exhaustion in a step where a genuinely untested suppressed candidate exists, the
exhaustion / gate-saturation test requires a full cycle across which **no key entered the below-floor set
behind the cursor** — i.e. below-floor membership was **stable** for the completed cycle — so any
mid-cycle (behind-cursor) arrival **defers idleness by one more cycle**. This is consistent with the
fixed point already treating a candidate crossing the floor as new structured variation that disqualifies
idleness; it just makes the behind-cursor-insertion case explicit.
With this quota in place, anti-stall holds for every active loop and **permanent dogmatic lock-in is
not an attractor, blind-spot classes included**. (The alternative,
scoping anti-stall to a dogmatism ceiling and admitting permanent stall as an intended outcome, is
**not** taken.) **Bounded cost**: the caps above. Between these guards, knowledge is neither handed
down as a fixed canon nor read off the world — it is searched for and selected.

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
global sum, never an off-book effect — alongside the observation it routes back. Crucially the
**debit is resolved by the physical act, not by the civilization naming the reservoir**: the
experiment proposes a manipulation of an **observed-variable channel** it holds, and the engine's
**physics layer — which alone owns the true-state mapping** — translates that channel to the
underlying reservoir for the paired debit, so the civilization never sees or names the reservoir,
only the observed variable it targeted, and no type-identity omniscience leaks through the
experiment. That map is **many-to-one, lossy, and gate-mediated, never injective**: many true
reservoirs project onto one channel and the translation runs through the same lossy gate, so the
civilization can recover only the channel's **observed-equivalence-class**, never the reservoir's true
identity — an injective map would let it behaviorally reconstruct reservoir identity from its own
intervention patterns, which is exactly what the lossy map forbids. The distinction is sharp and
intended: a civilization that **infers hidden structure from how the world answers its interventions**
is doing *science* (good, and the whole point of experiment); a civilization to which **the engine
hands reservoir identity** is committing omniscience (forbidden). The experiment delivers the first
and structurally cannot deliver the second. The footprint is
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
a **race**: accumulating **anomaly pressure** — read against the consensus — versus **entrenchment
plus the worldview floor**. Anomaly pressure runs in **two distinct channels, not one graded scalar
under two names**. The first is **graded residual pressure**: observations the consensus predicts
poorly, the same predictive-fit residual the candidate score reads with opposite sign, accumulating
slowly. The second is a **hard-violation counter**: it **accumulates** a count of gated observations
that land inside a region the **held form's prohibition semantics declared impossible** (see above),
each counted only when it exceeds the **gate noise floor**. The two are not
interchangeable — a residual is a rival merely out-fitting the incumbent (Bayesian out-bidding, a fit
race), whereas a hard violation is the held form being **caught making a claim the world contradicts**.
The firing rule is a **small accumulated count above the noise floor, not a single event**: a deterministic
banded gate will occasionally emit a legitimate above-band observation from gate lag or sign artifacts,
so a **lone gate artifact cannot retire an entrenched consensus**, but a **persistent contradiction —
the count crossing its small threshold — can force retirement-to-falsified of a node
independent of whether any rival yet out-scores it**. The **gate noise floor is a computed quantity**,
not an adjective: it is **derived from the banded gate's own resolution** (the band width that fixes how
finely that gate can place an observation), so what counts as "above noise" is fixed by the gate's
discrimination rather than tuned by hand. This produces a genuine **open problem**: a
consensus known to be wrong and not yet replaced, the held form retired while the search still carries
no adequate successor. This is the channel by which the design's "being wrong, then self-correcting"
claim is actually delivered, rather than collapsing into delayed confirmation of a better-fitting
rival. Both channels mount from **two sources, not one**:
experiment produces discriminating observations faster, but **passive natural-history observation
alone also mounts pressure** on a poorly-predicting consensus, just more slowly — so a lineage that
cannot run experiments (manipulator-poor, hive, or diffuse) still accumulates the counter-force and
is never structurally frozen into permanent dogma. A lightly entrenched belief under mounting
residual anomalies is overturned by a better rival; a persistent hard violation — the accumulated count
above the gate noise floor crossing its small threshold — can retire even a deeply
entrenched belief outright; a deeply entrenched belief behind a high floor, absent either, can be
carried for ages, or never fall at all. Entrenchment is not a one-way ratchet: beyond overturn it also carries a **slow
deterministic decay**, and that decay is not a free constant but **anchored to the same observational
state as anomaly pressure** — it runs **proportional to the currently accumulated anomaly pressure**
(a consensus that keeps predicting its observations poorly decays faster) plus a **baseline floor
decay even at zero anomaly**, so the rate is tied to the machinery already in play rather than tuned
independently. This gives the ossification ratchet a counter-force for every lineage, not
only for peoples rich enough in tools to experiment their way out — keeping the whole thing
deterministic while never letting lock-in become structurally permanent.

Being wrong is thus part of the story, not a failure of it, and "wrong-but-adequate" has an
operational, falsifiable meaning — but its comparator must be stated with care, because there is **no
privileged correct hypothesis over the observed channels** (the no-canon claim above). The harness's
comparator is defined **strictly over the true-state variables** the planted law relates, never over
channels; the harness then **pushes those true variables through the same lineage-specific gate** the
civilization sees through, and derives the **channel-level form a perfectly-informed agent with that
gate could hold**. This derived form is the **gate-consistent form** — the comparator — and it is
**gate-relative, not world-absolute**: because observed channels are lossy, biased, lineage-specific
projections, **two lineages with different gates have different correct answers for the same
underlying physics**, which strengthens rather than weakens the no-canon claim. Under **sparse
observation** the confirmed top node may **disagree with the gate-consistent form's shape or sign**
while still **exceeding the entertainment floor**, because the little that is actually seen
does not yet discriminate the wrong account from the right one; it then **persists** through
entrenchment until richer data overturns it, or until the civilization falls. Under **dense
observation the same seed converges toward the gate-consistent form** — the best relation any agent
with that gate could hold, not a world-absolute law — via mounting anomaly pressure. Wrongness is
therefore judged against an **out-of-gate comparator the engine itself cannot read** — the planted
true-state form, and the gate-pushed channel form derived from it, live only in the harness, never in
any model object — so this is a checkable property of the ensemble, not a self-report. On collapse, surviving fragments of the model stock can **fossilize into
myth**, handed down to whoever comes after (see Knowledge across the ages).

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

The two-speed structure is not a description but a **rate discipline**: worldview and religion are
**separate per-cell trait-frequency layers**, each drifting under its own **bounded leaky-accumulator
/ max-fraction-per-step cap**, and the two caps are **distinct versioned constants** —
`cap_worldview` and `cap_religion` — required to satisfy the ordering **invariant `cap_worldview <<
cap_religion`**. This invariant is a **checkable property**, asserted over the constants table the way
the other census floors are: a build may not ship with the two rates equal or inverted, so the
slowness of the worldview layer relative to the religion layer is guaranteed by construction rather
than left to prose. The two layers are read by **disjoint downstream consumers**: the **science prior
and its entertainment floor read only the worldview layer**, while the **cultural-and-belief-distance
term** that governs trade-or-war (and the war/trade-distance and **group-division** terms generally —
see Civilizations) **read the religion layer**, so a people's account of the world can hold steady
across the same generations in which its identity and the lines it draws against its neighbors shift.

How rigid that floor sits is governed by a derived **dogmatism** — a group-level trait-frequency,
not a flourish. Dogmatism **rises under rigidity-associated conditions** — prolonged stability or
isolation, repeated external threat, and the entrenching weight of past success — and **falls** in
two ways: under **discrediting shocks** that expose a belief as wrong, and under a **complacency
relief** tied to the success state itself — a **sustained surplus / low realized stress** slowly
**decays** dogmatism, the un-hardening of a people that faces no threat and feels no need to defend
its certainties. The past-success rise-driver also **saturates** rather than climbing without
bound. The complacency relief is itself **bounded in magnitude** so it **cannot overpower a
sustained-threat or sustained-past-success rise driver**: it decays dogmatism only in the **genuine
absence of active stress**, and a people under sustained external threat still hardens. This keeps
**ossification reachable under threat** — the zealotry-under-threat collapse mode stays a stated,
checkable outcome rather than being suppressed by an unconditional relief, exactly as the science-floor
guard's force-entertainment quota is bounded so it cannot abolish permanent stall (see Keep the full
range reachable). Together these keep a stable, isolated, successful world — which by construction
generates the fewest discrediting shocks and the least anomaly pressure — from climbing
**monotonically** into ossification: the **long-lived, stable, belief-flexible trajectory is a stated
non-attractor**, a checkable property paralleling the science-floor lock-in guard (see Keep the full
range reachable), so the very worlds that succeed most are not the ones structurally condemned to
zealotry collapse.
All of these are read from the same success, failure, and collapse state that drives the rest of
belief drift. This one quantity is read in two places at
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
creed leans toward war, an open or mercantile one toward trade) and shapes **how many children a
people raises** — but through the **realized birth-inflow term, not the heritable
reproductive-strategy trait-distribution**. The coupling is **explicitly not Lamarckian**: a pronatal
or ascetic worldview applies a **bounded multiplier within a stated band** to the realized births
entering the youngest cohort (a pronatal or expansionist creed lifting the inflow, an ascetic or
stability-prizing one damping it), and **never writes the heritable fecundity Life carries**, so
belief does not inscribe itself into the genome. The belief-drift response is tied to **per-capita
surplus**: a pronatal boom that erodes per-capita surplus **damps its own pronatalism** (the
worldview drifts back as surplus falls), an explicit **stabilizer against a famine runaway** rather
than an unbounded push. Its **rate** is bounded as well as its amplitude: the surplus-driven worldview
drift obeys the worldview layer's **bounded leaky-accumulator / smooth-drift discipline under
`cap_worldview`** (above), so the stabilizer cannot itself overshoot into oscillation across the
one-step lag. These are read from the previous step's committed belief state and act through
the encounter bias and the **realized birth-inflow and other demographic terms Life already owns** —
no new finer state — so "identity and belonging" is a stated driver of cooperation, conflict, and
demography, not merely a label feeding the distance term. All of this is carried as **group-level population trait-frequencies** held as
**per-cell stocks** that propagate cell-to-cell along the same contact and dispersal links that
carry knowledge — the distribution of belief across a people and across its territory — never as
the conviction of any individual, per the aggregate rule, and it unfolds deterministically from the
previous step's committed state.

## Civilizations

Civilizations arise not from crowding but from **plenty**. The trigger is a **sustained per-cell
energy/biomass surplus above maintenance** — the very surplus Life already computes after the
metabolic upkeep cost is paid (see Life) — accumulated over the **influence-weighted territory**,
which for a contiguous settled people is just its contiguous cell cluster but for a **low-density,
mobile, or network-organized people integrates surplus across the influence-weighted territory** it
holds rather than requiring in-cell contiguity. This lets a sparse or mobile expansion clear the same
emergence trigger as a dense one without inventing a new outcome class — it is a continuum parameter
on the existing accumulator, not a named "kind."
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
feed the growth and contracts when it cannot, rather than the influence stock drifting on its own.
The **sign and shape of that expansion-flux driver are mind-type- and mobility-conditioned**: a
sedentary high-density people pushes a dense advancing front, while a mobile or low-density people can
spread influence thinly and even hold a net-dispersive sign, so the flux expresses low-density and
network expansion as **continuum parameters, not a separate discrete kind**. A civilization's
**knowledge and belief** ride the same machinery: per-cell (or per-territory) trait-distributions that
propagate cell-to-cell along the same contact and dispersal links (see The science, Belief and
culture), and **influence and knowledge flux may also travel established trade-route links**, not only
grid-adjacent cells — so a trade network carries capability between non-adjacent territories. "Two
peoples touch" means **grid adjacency in the influence stock or an established trade-route link**.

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
continuous stance per pair, and the bands are drawn over it downstream of the record. These bands are
**pure narrative labels and nothing more** — the single monotone axis is all the kernel carries, and
**none of the four band names alters behavior beyond the existing trade/war tilt** already described.
In particular there is **no triadic coupling**: an "alliance" does not condition a third party's
encounter (the kernel reads only the two-party stance into a two-party encounter), and "rivalry" is
**not a separate active-hostility sign** distinct from a pair merely cooling back toward neutral — a
warm pair and a cold pair sit at two points on the **one** axis, and the renderer names the extremes.
The scalar is deliberately not asked to distinguish alliance from intense trade, or charged hostility
from lapsed contact; those distinctions are **labels in the telling**, not dynamics in the kernel.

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
a **surplus-gated re-founding** on cells that still carry such a deposit. The collapse writes two
named scalars, both derived from state already in play and carried for downstream readers. The
**collapse severity** is the **accumulated stress-versus-resilience ratio at the moment of
collapse** — the same compounding stresses (the named pressures above) over the same resilience
(surplus reserve, cohesion and complexity, and belief-flexibility, as defined above) that drove the
collapse, frozen at the collapse step. The **survivor fraction** is the **post-collapse per-cell
population remaining in the vacated cell-set relative to its pre-collapse population**, read from
the conserved Life population reservoir after the collapse has written its mortality terms. Because
collapse has **no single sufficient cause**, the record does not write one: it writes the
**ranked dominant-pressure vector** — the named pressures above (famine, war, stagnation, zealotry,
plague, resource exhaustion, disaster) **ordered by their accumulated stress contribution at the
collapse step**, with ties broken by the fixed pressure-enumeration order so the ranking is
**deterministic** — so a telling can name the **dominant pressure(s)** that brought a civilization
down without pretending to a singular cause. The collapse also carries the **final population** at
the collapse step. Severity, survivor fraction, the ranked dominant-pressure vector, and final
population are all
deterministic functions of stated collapse-time state, and the knowledge-inheritance partition reads
them rather than re-inventing any split (see Knowledge across the ages).

The pressures that drive collapse are read, never re-invented: **famine** when a cell's energy
surplus and NPP fail and the climate turns against them (see Life and Climate); **war**;
**stagnation** or **zealotry** when belief ossifies (see Belief and culture); **plague**;
**resource exhaustion** when the civilization's own draw-down has drained the per-cell mineral and
resource stocks it depends on (see Tools) below the level its institutions and population need — the
debit Tools already takes from the conserved stocks, now **read back as a named collapse pressure**
in its own right, so a people that mines the ground beneath it to nothing feels it as stress rather
than only indirectly through famine. This pressure — like the carrying-capacity ceilings and draw-down
debits — legitimately reads the **true** per-cell mineral stock, and that is **no contradiction** with
the observation-gated capability unlock (see Tools): the omniscience firewall is "**the model may not
read truth**," not "no engine may read truth." Only the model's unlock **condition** is
observation-gated; the physical and Life layers read true state for **consequences** — collapse stress,
carrying-capacity ceilings, draw-down debits — exactly as the experiment-debit resolution argues
elsewhere, so a civilization can be ground down by a resource it never learned to see. And **disaster** when an impact or large igneous province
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
absent) crossed with **per-cell resources** — but read **observation-mediated, not off the true
mineral stock**: the resource condition is satisfied not by the engine peeking at the cell's true
(possibly unobserved, subsurface) resource stock but by whether the civilization **holds a confirmed
hypothesis linking an observed channel to that resource class**, so an unobserved resource is
invisible to the unlock exactly as an unobserved phenomenon is invisible to the search — closing the
second omniscience leak (see Geology and resources, The science). All three are read from the
**previous step's committed knowledge graph and capability state**, never the freshly-updated
same-step graph: a hypothesis confirmed during the current step's science run is unavailable to the
unlock until the next step, the same one-step-lag discipline as the survival-feedback loop below, so
there is no same-step circularity. All three are read, never chosen. So **"combustion" is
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
permits. The relation grammar is **universal but not uniformly activatable**: it is the same closed
set of forms for every world, but a world that produces **no periodic observable phenomena activates
no periodicity-dependent branch** and forecloses the capabilities that branch would reach — the
correct consequence of that world, not a discovery failure. So the reachable capability space is
bounded **jointly by observable phenomena, realized senses, and which grammar branches those channels
activate**; that joint bound, not a missed rung on a shared ladder, is the mechanically correct
meaning of "a different road." "No single ladder" is therefore not left as assertion but made a
**checkable property** with four teeth. First, a **road-incomparability** requirement on the
ensemble: checked **across the seed ensemble on the shared path-agnostic yardstick**, the discovered
capability subgraphs must **cluster into at least k clusters whose terminal-capability sets are
pairwise no-dominance / non-subset** — an **antichain** under that yardstick — so that a late
capability on one road is genuinely **not** a later rung of another's ladder but a different terminus.
**k is not unbound**: it is a **versioned census constant** required to be **at least a floor tied to
the number of distinct realized technological foundations** in the ensemble (`k ≥ k_floor(N_foundations)`),
so the antichain cannot be satisfied trivially by a single foundation's spread but must witness the
incomparability of the foundations the worlds actually realized. Second,
**per-foundation parity**: each foundation carries **its own census band and rarity floor**, exactly
as chemistry and mind type do (see Keep the full range reachable), so no foundation can quietly vanish
or dominate. Third, a **grammar-symmetry** requirement on the relation lattice: **no relation-form may
be reachable by fewer dependency edges than its channel-relabeling rotations**, so the lattice depth
itself cannot encode a preferred road by making one form structurally cheaper to reach than its
symmetric peers. Fourth, a **path-divergence** requirement on the **formative phase**: the first three
teeth check terminal-capability incomparability and per-foundation parity, but many distinct terminal
foundations can still sit atop **one mandatory early subgraph** — a hidden single ladder for the first
N rungs that only fans out late. So across the ensemble's realized roads the **dependency-DAGs must
share no required ancestor beyond a bounded depth**: equivalently, the **set of minimal foundational
subgraphs must itself be an antichain** — no road's formative prerequisites are a subset of another's
within the bounded formative depth — so the early phase is **genuinely divergent**, not a universal
early trunk that all roads climb before branching. The **"required ancestor" relation here is computed
over confirmed relation-nodes** — the graph content a road actually built — and **explicitly excludes
the universal channel-adjacency seeding step** (the bootstrap-adjacency rule that makes co-resident raw
observation channels mutually adjacent for arity-2 candidate formation, see The science): that
seed-adjacency is **universal by construction** — every road's first arity-2 law passes through it — so
it is **not a road-distinguishing prerequisite** and **must not be counted as a shared required
ancestor**. Counting it would make the antichain trivially unsatisfiable, since every pair of roads
shares the seeding step by definition. Nothing here may privilege a **fire-and-industry
arc** as the real or default path;
that privileging is exactly the collapse the non-collapse requirement forbids (see Keep the full range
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
capacity** above what raw NPP and nutrient alone would set, medicine **lowers the disease term in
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
partition is a **deterministic function of stated collapse-time state**, not an arbitrary split — and
**corrupt and mythologize are decoupled operations on two separate axes, not adjacent bins on one
ranked scale**. Each node's fate is set by **two explicit, versioned, monotone thresholds** carried
in the header constants. **Mythologize is a function of breadth × severity**: high-breadth,
high-severity knowledge — the lore everyone held, lost in a hard fall — **survives AS myth** (the
flood-myth fold, where a real event is remembered only as a story), the breadth being why it is
remembered at all and the severity why its explanation is gone. **Corrupt is a function of
infrastructure-dependence**: knowledge whose dependency-ancestors needed a tool-capability that the
collapse broke is **misunderstood or semantically drifts** as the substrate that made it meaningful
vanishes, half-remembered and half-wrong, regardless of its breadth. The two thresholds are applied
**independently** — both reading the node's institutional-breadth and infrastructure-dependence
scores (see The science), the **collapse severity** and **survivor fraction** (both defined at
collapse — see Civilizations), and the **time since collapse** — so a node can be broadly mythologized
without being infrastructure-corrupted, or corrupted without becoming myth. Broadly-held,
low-dependency knowledge below both thresholds **survives intact and usable**. Because the stock is
per-cell, what survives and what is lost can differ cell to cell, and a collapse leaves an
**inheritance deposit** on the cells it vacates for a later succession to re-found upon (see
Civilizations). Because the stock is per-cell, what survives and what is lost can differ cell to cell, and a
collapse leaves an **inheritance deposit** on the cells it vacates for a later succession to re-found
upon (see Civilizations).

That myth does not merely sit; it is **injected into the successor's worldview trait-frequency** (see
Belief and culture) and so feeds back as a **prior over the next civilization's model space** (see
The science) — closing the cross-age loop in which myth becomes worldview becomes the bias on which
hypotheses the heirs will even entertain. The injection is a **bounded weighted blend, never a
replacement**: degraded myth-nodes enter the founding worldview weighted by the **inheritance-deposit
density against the founding group's own worldview stock**, and the blend is bounded so **no single
injection moves any trait-frequency by more than a stated maximum fraction per step**, preserving the
smooth-drift discipline rather than overwriting a worldview or manufacturing founding dogmatism in one
step. Where several per-cell deposits conflict, they are **resolved in canonical cell-index order** so
the outcome is deterministic.

The cross-age loop also carries a **correcting force, not only a lock-in pressure**. Alongside the
myth deposit, a **small fraction of the predecessor's accumulated anomaly pressure against
myth-relevant relation-types is carried into the successor**, surviving as a low-dependence
**"unease"** — a residual doubt attached to the inherited myth rather than a confirmed counter-account.
The selector is **operational, not nominal**: "myth-relevant relation-types" are exactly the
**relation-types of the nodes that were mythologized** — the same nodes the **breadth × severity
threshold** flagged for myth-survival above — so **which doubts ride along is determined by which myths
are inherited**, anomaly pressure indexed by the relation-types of the surviving myth-nodes and no
others.
This mirrors, across ages, the intra-civ **entrenchment-decay** that runs proportional to standing
anomaly pressure (see The science): where the within-civ anomaly counter-force otherwise **resets to
zero on collapse**, this inherited unease keeps a fraction of it alive, so the cross-age loop is not a
deterministic **mythic-lock-in attractor** — a myth that the predecessor was already straining against
arrives in the successor pre-loaded with the doubt that will help overturn it. The next civilization
builds its own knowledge atop that uncertain, mythologized foundation, seeded with figures and fears
it can no longer explain — but also with the unease that keeps the foundation correctable.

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
and never the live internal sim state. The live feed and the on-disk record are **outputs of one
shared projection function over the single canonical event-and-keyframe stream — never a dual-write**:
the live channel carries the **identical event objects the record stores**, so "the feed is the record
in motion" is a **structural guarantee, not an asserted invariant** — there is no second emission path
that could diverge from the durable one. The feed is therefore the record, in motion or at rest; it
is **strictly read-only**, and no renderer may ever write back into the world. This is the
pure-view invariant of the record (see above), restated for the interface layer: a telling is a
view, never a second source of truth, and a viewer can never perturb the history it is watching.

Because a telling must be re-renderable and verifiable, **any streamed or serialized form of the
feed carries the record header** — the seed, *all* the run-determining constants (among them the
grid's cell count and resolution, and the engine evaluation order and version), the
**version/build/platform fingerprint**, and the **constants-content fingerprint** (see What you get
out of it, How it's modeled). The header also carries a **feed/projection schema version**, a fourth
identity axis **distinct from the run-constants schema, the constants-content fingerprint, and the
build fingerprint**: it is bumped when **any event type's field shape or the keyframe payload layout
changes**, so a consumer can tell a feed-layout change from a run-determining change. A bare stream of
events with its header stripped is not a faithful projection. Carrying the header is what lets a
telling be re-rendered and cross-checked against a reproduce-run, and it scopes determinism per build,
platform, and version for the interface exactly as the rest of the spec scopes it.

The stream's **framing is normative NDJSON**: **one JSON object per newline-terminated UTF-8 line**,
the **header object leading**, **keyframes carried inline as a typed event** (not a side channel), and
**events in emit order** — so any consumer can parse the feed line by line without a length prefix or
out-of-band schema, and the live channel and the on-disk record share this one framing.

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
  gross characteristics** of its moons, and the **planet-card scalars** a framing telling reports:
  **rotation / day length, orbital period, obliquity / axial tilt, magnetosphere / dynamo state, and
  the top atmospheric constituents** — and the **species description**, the static framing a
  telling sets the scene with;
- the **per-cell aggregate map fields** a spatial view needs — surface phase and temperature, the
  **land-versus-ocean partition and coastline** the solvent budget's sea level sets, surface albedo,
  the **atmospheric composition including the biogenic free-oxygen level** (and the oxygenation
  transition as a beat), producer biomass and the **heterotroph biomass and trophic split** above it,
  population against carrying capacity, civilization influence and territory, nomadic presence, and the
  **per-cell mineral and resource-reservoir stocks** a tool-using people draws down — read as the same
  per-cell stocks the engines already own, not recomputed;
- the **per-cell biosphere composition** — the fixed-K lineage-slot array (see Life) read as aggregate
  state: each live slot's trophic level (producer / herbivore / higher consumer), its biomass and
  population, and the aggregate trait distribution over the versioned trait-axis basis, together with the
  **focal lineage** — the group-level life census a telling summarizes, never per-organism;
- the **per-civilization group-level scalars** a sidebar or summary reads each frame — **cohesion,
  surplus reserve, life expectancy, founding year, population, claimed-cell count, and tool count** —
  exposed as the same group aggregates the civilization engine already owns, never recomputed and
  never per-individual;
- the **significant timestamped events and beats** — civilization founding and collapse (the
  **collapse beat carrying its severity, survivor fraction, final population, and the ranked
  dominant-pressure vector** defined above, so a memorial can name the dominant pressure(s) rather
  than a singular cause), contact,
  war and peace, the **standing-relations stance between civilization pairs and its significant
  changes** (a pair warming into a durable trade partnership, or cooling into rivalry — over which a
  telling lays the renderer-side rivalry / neutral / trade-partner / alliance and "trade route"
  bands), catastrophes, technology and capability unlocks, the science-and-knowledge
  lifecycle (relations confirmed, overturned, transmitted, mythologized — each relation's
  **entrenchment** carried as part of the exposed knowledge-graph state), culture and worldview
  drift (including the group-level **dogmatism** trait), speciation and extinction, and the notable
  figures within the bounded cast;
- the **committed epoch class** — a RENDER-ONLY aggregate (sterile-quiescent / biospheric /
  civilizational / catastrophe-active) that is a **pure function of committed state**, carried so a
  clock can label the age it is showing; it is **not a reproduce restart input** and does NOT turn
  the keyframe into a checkpoint — it names what the committed state already is, never the scheduler
  state that produces the next step;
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
shows (including the per-cell lineage-slot biosphere composition, focal lineage, and resource-reservoir
stocks), the per-cell knowledge graph that is the civilizations' accumulated science and capability
state and its entrenchment, the standing-relations stances, the worldview / dogmatism cultural state,
the per-civilization group-level scalars (cohesion, surplus reserve, life expectancy, founding year,
population, claimed-cell count, tool count), the **committed epoch class** (the render-only aggregate
above), and the bounded notable-figures cast — so that seeking to a keyframe reconstructs not just the
map but the science, relations, biosphere, and cultural state of that moment.
Anything finer than this aggregate state is never required, since no telling renders below it. A
keyframe is **sufficient for re-render only, never a reproduce restart point**: it deliberately
**excludes scheduler state** — the pending discrete-event times, the macro/sub-step indices, the
epoch-scheduler stepping state, the hazard-**integral** values, and any accumulator state whose
**role is to drive the *next* step's timing/onset** (the scheduler's pending-integration cursor) — so
it cannot seed a re-run. The discriminator is **not** "is it a leaky accumulator" but the same axis
already drawn for the committed epoch class: **"drives the next step" is excluded; "committed
render-state the snapshot already IS" is carried**. Accordingly, the **committed value** of a leaky
accumulator that is itself committed render-state — the standing-relations stance, the per-civilization
surplus reserve, the worldview / dogmatism levels — **IS carried** by the keyframe, exactly as the
committed epoch class is: each is a **pure function of committed state** read by tellings, not a restart
input. What stays excluded is only the scheduler's pending-integration state proper (pending event
times, step indices, the hazard-integration cursor), never every leaky accumulator. (The **committed
epoch class** it does carry is, likewise, a render-only label over committed state, not scheduler
state: it names the age the snapshot already is in, and a reproduce run reconstructs it by re-deriving
it from the committed state it reaches, never by reading it back as a restart input.) **Reproduce
always runs from the header**, never from a keyframe; any future reproduce-from-keyframe capability
would need a **separate, versioned checkpoint format carrying the full scheduler state**, distinct
from this re-render keyframe. Excluding the scheduler's pending-integration state from the keyframe is
**safe precisely because reproduce re-runs from the header**: the hazard-integral and pending-onset
values are **reconstructed deterministically** by replaying from the seed and constants, and **no such
scheduler accumulator carries durable cross-keyframe state** that a from-header re-run would
reconstruct differently — every such value is a pure function of the committed trajectory the re-run
reproduces — which is exactly why a future reproduce-from-keyframe restart is correctly flagged as
needing the separate checkpoint format above rather than this re-render keyframe.

Finally, the simulation's progress and the record it writes are **independent of any live display's
pacing**, and the two output channels carry **distinct flow-control disciplines** precisely because
the record is lossless and the live UI need not be. The **canonical record writer applies backpressure
to the kernel when its sink is slow — it never drops or coalesces, because the record is lossless** —
and this is acceptable exactly because **wall-clock pace is not run-determining**: blocking the kernel
on a slow disk changes how fast the history is produced, never *what* history is produced. This is
**explicitly distinct from the live UI channel, which MAY coalesce or drop display frames** to keep up
with a viewer, since a dropped display frame loses nothing durable. So a slow viewer never corrupts the
run and never makes it buffer without bound, and the **written record is always complete and canonical**
regardless of who is watching or how fast. The kernel also emits, at the record edge before it exits, a
**terminal failure beat — `RunAborted`, carrying a cause (conservation-residual, admissibility-exhaustion,
or panic-unwind)** — distinct from the clean **`RunEnd`**, so a consumer of a truncated stream learns
**why** it ended rather than seeing it merely stop. Display and history are decoupled; the record is the
durable truth and the live feed is only its fastest telling.

## Tellings, feed & narrator contract

> These clauses were consolidated here from the former `REQUIREMENTS-TUI.md`. The interactive
> *terminal* dashboard that document specified was replaced by the browser UI (`ages serve`,
> `crates/server` streaming the shared feed to the React app under `web/`). What still holds — and
> what these clauses remain the contract for — is everything below the rendering layer: the shared
> NDJSON projection, the map projection rule, the narrator semantics (`narration.rs` / `narrate.py`),
> and the feed/projection-schema versioning. Clause IDs (M-1a, N-7…N-12, C-15, D-2…D-4) are
> preserved verbatim so existing citations in the code and `docs/` resolve.

### Map projection (M-1a)
```text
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
```

### Replay re-render entry (C-15)
```text
C-15 `--replay-narration <path>`  Skip the sim; re-render prose from a stored
                               record / NDJSON event feed without re-running.
                               Reads the leading header (C-15 in §11) for seed,
                               run constants, version/build/platform fingerprint,
                               and the keyframe index.
```

### Narrator & storyteller (N-7 … N-12)
```text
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
```

### Record, feed & display-state isolation (D-2 … D-4)
```text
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
```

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

Before any calibration is attempted, the build must clear a **constraint-versus-degrees-of-freedom
feasibility ledger**. Every census band and rarity floor is enumerated as a **scalar constraint**, and
every free constant the fit may turn — per-gate band centers and widths, per-fork band constants, the
seed-prior spreads — is enumerated as a **degree of freedom**; the ledger then **demonstrates on the
early stub that the feasible region is non-empty** before the full fit is committed to. Calibration is
thereby posed as a **constrained-feasibility problem — minimize the maximum band violation subject to
the rarity floors** — and the harness is required to **distinguish "did not converge" from "feasible
region empty"**: an empty region is a design fault (too many constraints for the free constants) to be
fixed by adding a lever, not by running the optimizer longer. The census is what makes the distribution
real rather than aspirational, and it rests on four mechanisms that together **defeat the
multiplicative collapse** that would otherwise drive every run to all-dead. First, the gate sensitivities (each soft hazard's band center and width, see Life and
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
standing test runs against a **frozen, versioned seed corpus — a distinct artifact from the
calibration ensemble** — so that pass/fail is **deterministic and does not float as more seeds are
run**: the corpus is fixed, and a constant change is judged against the same seeds every time. The
test is a **run-many-seeds census check**: the corpus of seed-addressed runs is executed, the realized
distribution over outcome classes is tabulated, and the test **fails if that distribution drifts
outside any target band or if any rarity floor — intelligence and each promised extreme, "≥ once per N
seeds" — goes unmet**. Each rarity floor must be **certified with margin**, not merely exceeded in
point estimate: the calibrated rate must clear the 1/N floor by enough that a **one-sided lower
confidence bound over the standing ensemble still clears it**, which implies the corpus size **M ≫ N**
(an expected count on the order of **20–30** per floored outcome, so the lower bound is meaningful).
Because many bands and floors are tested at once, the test applies a **family-wise correction** so the
aggregate false-fail rate stays controlled rather than growing with the number of checks. Any change to
the constants must re-pass it, so a drift toward an Earth-like default or a quietly vanishing extreme
is caught rather than shipped. The census is run over **seed-addressed runs**, so it adds **no runtime
randomness** and the underlying determinism stands: each run in the ensemble is the same exact,
reproducible history it would be on its own, and the census merely reads across many of them.

Two further checks are numbered census requirements, not prose hopes. **(a) Active OR-path count per
gate**: the harness reports, **per gate, the realized number of active OR-paths on the favorable
sub-ensemble**, and asserts it is **> 1 for every gate that carries a per-path floor** — so a gate's
redundancy is shown to be real rather than collapsing to a single load-bearing route. **(b) Alive-window
budget**: the alive-window-versus-gate-chain budget (see Conservation & contingency) is elevated to a
**quantified census check** — **expected alive-time must exceed the summed expected gate-crossing time,
with margin, on the favorable sub-ensemble** — so a gate that is "passable in principle but never in
time" is caught as a numbered failure rather than left implicit. No-privileged-path is part of what the test checks —
**per-path census parity** below means each named extreme and each mind type must independently clear
its own band and floor, so the ensemble cannot pass by funnelling worlds onto a single easy route.

No-privileged-path survives this widening because the widening is built to be **path-blind**, but
fairness across paths is ultimately **realized-share parity after conditioning — enforced by the
per-path census floor on the conditional distribution — not the shared yardstick alone**. The
shared-yardstick curve is a **necessary-not-sufficient** condition: every gate's hazard is shaped on
the **same family of curve** against a **shared, path-agnostic yardstick** (distance into the
favorable region, normalized identically for each branch), so no branch is handed an easier band by
hand — but a path can still end up starved by upstream conditioning even on an identical curve, which
is why the realized per-path share, not the curve, is what the test certifies. The census enforces
**per-path parity**: it lists each named extreme and each
mind type separately, each with its own small-but-nonzero target the calibration must hit, so the
overall intelligence budget cannot be satisfied by letting one easy route (solitary, water-based,
manipulator-rich) dominate — a "loosest gate wins" funnel shows up as a census miss and is corrected
at build time. Each chemistry, mind type, and foundation draws its hazard quantile from its **own**
seed-addressed coordinate, so no path inherits another's luck. And the seed prior's **straddle
requirement is symmetric about every boundary**: it must place non-trivial mass on *both* sides of
each gate's band, **including the un-Earth-like side** — low-mass harsh stars, high and low gravity,
non-water solvents, stagnant-lid heat endowments, eccentric resonance ladders — so a prior that
quietly concentrates toward the temperate-water-solitary corner is a defect the census catches. This
**marginal** straddle (mass on both sides of each boundary in the prior) is complemented by a
**conditional (joint) straddle check** to catch the correlated-corner funnel that a marginal check
cannot see: for each **late gate**, the test verifies that **among the survivors that cross it** there
is **non-trivial mass on the un-Earth-like side of the upstream scalars** — the straddle measured on
the **conditional distribution of crossers, not the prior** — so a late gate cannot be crossed only by
worlds that were Earth-like all the way up. A **time-to-cross straddle** is checked alongside: the
crossings must **not all concentrate in the longest-alive-window worlds**, so "reachable" does not
quietly mean "reachable only by the worlds that lived longest." The widening makes the basins wider
without making the Earth-like basin wider faster.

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
until its parity floor is met rather than having no constant to turn. The same own-band treatment
extends to **every physical extreme**: runaway, snowball, tide-locked, stagnant-lid, and **each
non-water chemistry** each carries **its own versioned hazard-band constant (center and width)**, the
way the late forks already do, so each extreme's realized share has a **near-private lever decoupled
from the shared priors** — its rate can be raised or lowered without dragging the others — rather than
being a fixed image of the shared yardstick. (The shared path-agnostic yardstick above sets the common
*shape*; the per-extreme band constant sets that extreme's *position* on it.) This own-band treatment
is required of **every path that is a deep conditional of the prior — the non-water chemistries
especially** — since those are the paths most easily starved by an upstream concentration. To keep the
levers legible, calibration carries a documented **coupling matrix: which seed primitive feeds which
gate**, so a fit that moves one constant can see which census rows it perturbs. The parity floors are
thereby **reachable by construction**, not asserted against a distribution the calibration cannot
reshape.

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
  models of any kind. This is a structural guarantee of the *kernel*: no LLM/AI crate is reachable
  in the simulation library's dependency graph (the G-2 firewall, now pinned on the kernel-drive
  seam `ages-cli` — see `crates/cli/tests/firewall.rs`).
- **A deterministic, offline kernel.** The simulation itself runs entirely offline — no services,
  no remote calls, no network or async runtime reachable in the kernel's dependency graph. The same
  G-2 firewall enforces this on the kernel crates. Worlds, histories, and narration remain a pure,
  reproducible function of a seed and the run constants. (Web reframe: the *interface* is now an
  out-of-process browser UI served by a thin `ages serve` web layer — `crates/server` — which
  deliberately sits OUTSIDE the firewall and adds the only network surface in the project. It
  forwards the kernel's one shared NDJSON projection to the browser verbatim; it never re-projects,
  mutates, or influences a run, so determinism and reproducibility are unchanged.)
- **One UI, one projection.** The browser dashboard, the non-interactive frame dump, and the
  rendered tellings are all the same deterministic projection over the same event stream — the live
  feed equals the re-projected record (no dual-write). The visual layer is HTML/canvas rather than a
  terminal; the data it draws is byte-identical to a headless `ages run` of the same seed.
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
