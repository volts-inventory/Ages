# Fix (structural) — How the promised outcome distribution actually emerges

Reviewer/designer lens: dynamical-systems / complex-systems designer.
Answering: `reviews/sanity-check/emergence.md` — "the doc REQUIRES a distribution
but specifies no MECHANISM that produces one; serial multiplicative hard gates
multiply to near-zero, so the generic attractor is *all-dead* and intelligence
may never appear in a feasible number of runs."

This document specifies, conceptually and precisely enough to build (no code, no
formulas), the machinery that turns "rare but reachable" from a hope into a
property. It changes **no** load-bearing rule: determinism, conservation,
aggregate-only bookkeeping, the cell grid, no-privileged-path, and the
qualitative bar all survive intact. What it adds is *width-generating* and
*calibration* machinery the doc was missing.

---

## The core idea (3 sentences)

Width in outcomes is manufactured **on purpose** by specifying the seed→world
prior as named distributions whose spread is chosen so that, across the seed
ensemble, the realized deciding scalars actually **straddle** each gate's
decision boundary — so a real fraction of worlds lands on each side rather than
all piling onto the loosest branch. Each hard pass/fail gate is replaced by a
**soft per-tick hazard** that rises smoothly from zero to near-one across a
band around the old threshold and is **integrated over the world's realized
alive-time**, so a marginal world that lingers near a boundary accumulates real
(small) probability of crossing — the variation being a deterministic function
of the world's realized state crossed with **seed-addressed draws**, not new
global randomness. The multiplicative-collapse problem is then defeated three
ways at once — later hazards are **conditioned only on the worlds that already
passed earlier ones** (so the product is taken over a surviving sub-ensemble,
not the full one), gate sensitivities are fixed **once, as versioned
constants**, against a **target outcome census** that the project runs many
seeds to check, and the **alive-window is budgeted to stay commensurate with the
gate-crossing times** so minds can finish before the world dies — making
"intelligence is rare but appears across runs" a *checkable*, *tunable* property
rather than an emergent accident.

---

## 1. The seed prior — width in outputs from width in inputs

### The principle the doc is missing

A deterministic decision rule produces a *distribution* over outcomes **only if
its inputs are spread across the relevant decision boundary** over the seed
ensemble (emergence.md risk #2). The doc states every fork as a deterministic
"decides/selects" — correct for determinism, useless for width — and never says
what the inputs' spread is. So the fix is to specify the **seed prior**: the
named distributions a seed is expanded into, chosen so their support brackets
the gate boundaries.

### What is sampled vs. derived (the sampled/derived split, made explicit)

The seed addresses a **small set of independent primitive draws** — the *only*
things that are sampled. Everything else is **derived** by the existing
internal-consistency rules (gravity from mass-and-radius, luminosity/lifetime/
XUV from stellar mass, insolation from orbit/geometry, etc. — already in "The
star and the world's place around it"). The sampled primitives are:

- **Stellar mass** — drawn from a stated **stellar mass function** weighted so
  that the low-mass (cool, harsh-XUV, long-lived, tide-lock-prone) end and the
  higher-mass (brighter, shorter-lived) end are *both* present at non-trivial
  weight. This single draw straddles the tide-lock boundary, the XUV-driven
  escape boundary, and the world-lifetime budget at once.
- **Orbital semi-major axis / spacing** — drawn relative to the star's
  derived habitable-zone center on a **spacing distribution** wide enough that a
  real fraction of worlds land inside, inside-and-drifting-out, and outside the
  instantaneous zone. This straddles the runaway boundary (too-close), the
  snowball boundary (too-far), and the thermostat-relevant middle.
- **Orbital eccentricity** — straddles the spin-orbit resonance ladder (1:1
  tide-locked ↔ 3:2 ↔ fast rotator), so the whole resonance continuum the doc
  insists on is realized at honest weight rather than only "reachable in
  principle."
- **Planet size/mass** (one mass-radius point) — straddles the surface-gravity
  boundaries that the doc already reads in *three* places (escape, interior,
  biology): a low-gravity tail that desiccates, a high-gravity tail that holds
  its air and bounds organisms small.
- **Total volatile + solvent budget** (and its initial partition across
  reservoirs) — straddles the "dries out / suffocates / freezes" boundaries and
  the carbon-loop-runs-down boundary.
- **Solvent identity** — drawn from an explicit menu (water and several
  non-water working fluids) at stated weights, so non-water chemistries are
  present in the ensemble by construction, not as a rounding error.
- **Radiogenic/primordial heat endowment + initial mantle temperature** — the
  draw that straddles the **bistable tectonic fork** (mobile-lid ↔ stagnant-lid,
  emergence.md risk #7). Because the fork is self-reinforcing, this draw must be
  positioned so the basin boundary sits *inside* the support, giving both
  branches honest weight rather than letting whichever basin is larger swallow
  the ensemble.

### The straddle requirement (the load-bearing clause)

For **every** named gate, the seed prior must be specified so that the
distribution of that gate's realized deciding scalar, taken over the seed
ensemble, places **non-trivial mass on both sides of the gate's boundary band**.
This is the formal content of "width in outputs comes from width in inputs." It
is a property of the *prior*, stated as a versioned constant, not left to an
implementer's default — which is exactly the gap emergence.md #2 names. A prior
that concentrates a scalar on one side of a boundary is a **defect**, detected by
the census in §3.

### Determinism note

The seed prior is a **deterministic expansion of the seed**: the seed addresses
each primitive draw at a fixed coordinate, the named distributions and their
parameters are versioned constants, and the same seed yields the same world
parameters every time. "Sampling" here means *quantile-addressing a fixed
distribution at a seed-derived coordinate*, never live randomness.

---

## 2. Soft gates vs. hard gates — widening the alive-middle into a basin

### The defect

Abiogenesis, the complexity transition, mind emergence (and the lesser
thresholds: chemistry-window overlap, civilization-surplus trigger, the
entertainment floor, the collapse stress/resilience balance) are written as
**hard pass/fail thresholds**. A chain of hard ANDs makes the interesting middle
a **knife-edge** of near-zero measure (emergence.md risk #1).

### The reframing: every hard gate becomes a soft hazard

Replace each hard threshold with a **soft hazard rate**: a per-tick crossing
probability that is a **smooth, monotone function of how far the world's realized
state sits inside the favorable region**. Far below the band the hazard is
effectively zero; far above it, effectively one-per-relevant-time; **across the
band around the old threshold it varies continuously**. The gate's outcome is no
longer a cliff but a graded slope, which is precisely what **widens the
alive-middle from a knife-edge into a real basin**: worlds that are *marginal*
now have a *fraction* that cross, instead of a clean line with nothing alive next
to it.

Two integration disciplines make this generate measure rather than just blur the
line:

- **Integrate the hazard over realized alive-time.** A marginal world does not
  get one coin-flip; its small per-tick hazard **accumulates** over every tick it
  spends in conditions that keep the hazard nonzero. Long-lived marginal worlds
  therefore earn real cumulative probability of crossing — turning duration into
  opportunity, which is how a world that is never *comfortably* over a threshold
  can still cross it. (This is the conceptual content of "soft hazard integrated
  over time" from emergence.md's fix direction.)
- **Hold-over-a-window triggers get a leaky accumulator, not a hard clock.**
  "Sustained surplus" (complexity transition, civilization onset) must not be a
  clock that a single boom-bust dip **resets to zero** — that is the deadband
  that fights the *required* non-monotonic history (emergence.md risk #8).
  Instead, sustained-ness is a **decaying reservoir** that fills while surplus is
  present and drains slowly when it lapses, so a bust dips it without erasing it
  and a post-catastrophe surplus spike can top it over the line. Boom-bust and
  "sustained surplus to advance" stop being in tension.

### The determinism-preserving trick (this is the crux)

The hazard must produce a *graded fraction of crossings across the ensemble*
**without** introducing any new global randomness and **without** making a single
world's history non-reproducible. The trick:

> A hazard is realized by comparing its accumulated value against a
> **per-event, seed-addressed deterministic draw** — a fixed quantile pulled from
> the seed at a coordinate **addressed by the identity of the event** (which
> world, which gate, which cell-cluster, which epoch index). The draw is fixed
> the instant the world is seeded; the hazard's accumulation is a deterministic
> function of the world's realized state. The crossing fires when the
> accumulation overtakes the pre-addressed draw.

Consequences:

- **Per world: fully deterministic and reproducible.** Same seed → same draws →
  same accumulation → same crossings → same history, exactly. No global RNG
  stream, no order-dependence; the draw is content-addressed, so it is immune to
  evaluation order (consistent with read-old/write-new and the fixed per-tick
  order in "How it's modeled").
- **Across the ensemble: a smooth fraction crosses.** Because different seeds
  carry different draws *and* different realized accumulations, a marginal hazard
  band yields a *graded share* of crossings over many seeds — the width we
  wanted. The single world sees a deterministic yes/no; the ensemble sees a rate.

This is the reconciliation emergence.md asks for: **soft at the population level,
hard-deterministic at the trajectory level.**

### No privileged path inside the soft gates

The smoothing must not secretly favor one branch. Two rules (elaborated in §6):
every gate's hazard is shaped on the **same family of curve** with a **shared
yardstick** (distance-into-favorable-region, normalized the same way for each
path), and each *path* (water vs. non-water chemistry; solitary vs. hive vs.
diffuse mind; each technological foundation) gets its **own** seed-addressed draw
coordinate, so no path inherits another's luck and none is handed a structurally
lower band.

---

## 3. The rarity budget / census / calibration — defeating multiplicative collapse

### Make the target an artifact, not a hope

Introduce a **target outcome census**: an explicit, versioned table of the
fractions the ensemble is *required* to produce — the distribution the Vision and
"Keep the full range reachable" already name, now written as numbers-with-
tolerances rather than adjectives. It lists the dead/simple majority, each named
extreme (runaway, snowball, tide-locked, stagnant-lid, non-water biochemistry,
hive mind, diffuse mind), and the **rarity budget for intelligence** — a
small-but-nonzero target share (and a companion "must appear at least once per N
seeds" floor) for each rare endpoint, including human-like solitary intelligence
as *one* of several.

### The calibration loop (run once, freeze the constants)

The gate sensitivities (each hazard's band center and width) and the seed-prior
parameters are **fit, one time, as part of producing the versioned constants**,
so that running a large batch of seeds reproduces the census within tolerance.
After fitting they are **frozen versioned constants** — calibration is a
build-time activity, never a per-run knob, so determinism and "no per-run tuning"
are untouched. The census then doubles as a **standing acceptance test**: any
change to constants must re-pass it, making "honest rates" *falsifiable* and
*tunable* instead of unfalsifiable (emergence.md #2, #3).

### How this defeats multiplicative collapse (head-on)

The naive failure is: joint pass-rate to minds = product of independent per-gate
pass-rates ≈ astronomically tiny. Four mechanisms break the product:

1. **Condition later gates on the survivors, not the full ensemble.** Each gate's
   target rate, and each gate's calibration, is defined **conditional on the
   worlds that already passed the previous gate** — i.e. on the surviving
   sub-ensemble. The seed prior is *correlated*: a world drawn with a good
   volatile budget, a mobile-lid heat endowment, and a habitable-zone orbit is
   one world, and those favorable draws **travel together** through the chain. So
   the worlds reaching the complexity gate are already the ones with sustained
   surplus available; the worlds reaching mind emergence are already
   complexity-bearing. The chain's joint rate is **not** the product of
   marginal rates over random worlds — it is the product of *conditional* rates
   over a pre-selected, favorable sub-ensemble, which is many orders of magnitude
   larger. The census is specified in these conditional terms.

2. **Calibrate the joint rate, not the per-gate rates in isolation.** Because the
   target is the *census* (which includes the end-to-end intelligence share), the
   fit is free to loosen early gates and tighten late ones (or vice versa) so the
   **joint** pass-rate hits the small-but-nonzero rarity budget. The product is a
   *designed* quantity, not an accident of eight independently chosen thresholds.

3. **Parallel paths, not one fragile chain.** Where the doc allows alternatives
   — multiple energy-source menus, multiple qualifying chemistries in distinct
   cell bands, three mind types, multiple technological foundations — these are
   **OR-branches**, not a single required AND-spine. A world can reach the next
   stage by *any* qualifying route, so the chain is a *network with redundancy*
   rather than one knife-edge thread. Redundant parallel routes raise the joint
   reach-rate and simultaneously serve no-privileged-path (no single route is
   load-bearing).

4. **Time-to-cross budgets vs. world lifetime (the §4 link).** Each gate carries
   a **typical time-to-cross** under favorable conditions, and the calibration
   guarantees the *sum* of those times fits inside the alive-window the world
   actually has. A gate that is "passable in principle but never in time" is a
   silent multiplicative zero; budgeting time-to-cross against lifetime removes
   it.

### The rarity budget, stated plainly

"Intelligence is rare" = its census target is a small share. "But reachable" =
that share is **bounded away from zero** by construction, and the
"≥ once per N seeds" floor is an acceptance test. The two together convert
emergence.md's central charge ("rare trivial, reliably-non-zero unfunded") into a
funded, checkable promise.

---

## 4. Timescale coherence — keep the alive-window commensurate with the gate-crossing times

### The defect

Conservation plus terminal sinks make every world's generic long-time trajectory
**monotone depletion toward a dead absorbing state**; the alive-and-complexifying
phase is a **transient, not an attractor** (emergence.md risk #5). If depletion
is generically faster than the gate chain, intelligence is not rare — it is
**effectively never**, because the alive-transient closes before the chain
finishes. The depletion clock and the gate-chain clock are set by *independent*
constants with no stated relationship.

### The fix: an explicit alive-window-vs-gate-chain budget

Make the **ratio** of (alive-window duration) to (summed gate-crossing time under
favorable conditions) a **designed, versioned quantity**, not an emergent
coincidence:

- **Alive-window** = the span over which the world's realized state keeps the
  ongoing-persistence hazards low (solvent liquid in a non-trivial cell fraction,
  radiation dose survivable, volatile/nutrient reservoirs not yet drained to the
  sterilizing floor). Its length is set by the depletion rates *and* by the
  re-injection sources the doc already has (tidal heating, LIP/impact outgassing
  pulses, post-catastrophe carrying-capacity boosts) — which are the doc's real
  brake on monotone depletion and must be tuned so that, on the favorable
  sub-ensemble, the window stays open long enough.
- **Gate-chain time** = the summed time-to-cross of abiogenesis → complexity →
  focal lineage → mind, each under the conditions the surviving worlds actually
  present.
- **The budget rule:** calibration must keep the alive-window **stochastically
  longer than the gate-chain time on the favorable sub-ensemble**, so the rare
  worlds that pass the early gates have realistic time left to finish the late
  ones. On the *unfavorable* majority the window closes early and the world dies —
  that is the intended dead majority, untouched.

### Tie to multi-rate stepping (the feasibility review's ask)

This budget is **inoperable on a single global tick** (emergence.md risk #4;
feasibility.md risk #1). A geological tick under-resolves the fast loops and
**snaps population to carrying capacity** (a named defect) and over-steps the
delayed-negative-feedback thermostat into flatline/limit-cycle; a demographic
tick needs astronomically many ticks to cross deep time (a stall). So
timescale coherence requires the **multi-rate stepping** the feasibility review
wanted:

- **Per-engine natural step.** Deep-time engines (star, interior) advance on a
  coarse step; the thermostat on its own intermediate step; demography, disease,
  and the science/belief loop on a fine step — each within its **stable regime**
  (the logistic and the delayed thermostat in particular must be stepped fine
  enough to stay S-shaped and over-damped rather than oscillating).
- **Fast-forward dead epochs, sub-step active eras.** Sterile or quiescent spans
  advance on the coarse clock; once life and especially a focal lineage and
  civilization appear, the active region sub-steps so boom-bust, disease, war/
  trade, and the knowledge search are resolved at their own tempo.
- **Determinism preserved.** Multi-rate stepping keeps the fixed per-tick
  evaluation order and read-old/write-new at each rate; the substructure (which
  engine advances on which clock, and how the clocks nest) is itself part of the
  versioned constants, so the same seed still yields the same history exactly.

Crucially, the hazard *accumulation* of §2 is integrated on the **same clock as
the engine that feeds it**, so a gate's time-to-cross is measured in real world
time, and the §3 time budgets and the §4 alive-window are denominated in the same
units — closing the loop between "rare-but-reachable in probability" and
"reachable in *time*."

---

## 5–6. How no-privileged-path is preserved (and why widening basins does not favor Earth-like)

Widening basins is exactly where a privileged path could sneak back in: if the
smoothing or the calibration quietly hands the water / mobile-lid / solitary /
fire-and-industry route a wider band or a lower threshold, "no privileged path"
becomes aspiration (emergence.md #3, #6). Guards:

- **Shared yardstick across paths.** Every gate's hazard curve is the same
  functional family, parameterized by a **path-agnostic "distance into the
  favorable region,"** normalized identically for each branch. No branch gets a
  hand-set easier band; relative ease is a *consequence* of the world's realized
  state, never a built-in bias.
- **Per-path census parity is an explicit target.** The census in §3 lists each
  named extreme and each mind type *separately*, each with its own
  small-but-nonzero target. Calibration must hit **all** of them — so it cannot
  satisfy the overall intelligence budget by letting one easy path (e.g.
  solitary, water-based, manipulator-rich) dominate. The "loosest gate wins"
  failure (emergence.md #3) is detected as a census miss and corrected at
  build-time. This is the **parity-calibration mechanism** the review said was
  absent.
- **Independent per-path seed-addressed draws.** Each chemistry, each mind type,
  each technological foundation draws its hazard quantile from its **own**
  coordinate in the seed expansion, so no path inherits another's luck; an
  ensemble cannot collapse onto one branch through shared randomness.
- **The non-experimental anomaly channel (protects manipulator-poor minds).**
  The science loop's anomaly pressure must not be reachable **only** through
  experiment (which is gated on tools + manipulator capability), or hive/diffuse/
  manipulator-poor lineages are funneled into permanent dogmatic stall and the
  upper half quietly privileges the fire-and-industry arc (emergence.md #6). Add
  a **passive-observation anomaly channel** so accumulating natural-history
  observation alone can mount anomaly pressure, and an **entrenchment decay term
  that is not solely overturn-gated**, so the ossification ratchet has a
  counter-force for every lineage. Both are deterministic functions of held
  observations and realized state; neither manufactures a sense the lineage
  lacks (the perceptual gate stands).
- **The straddle requirement is symmetric.** The §1 prior is required to put mass
  on **both** sides of every boundary — including the *un*-Earth-like side
  (low-mass harsh stars, high/low gravity, non-water solvents, stagnant-lid heat
  endowments, eccentric resonance ladders). A prior that quietly concentrates
  toward the temperate-water-solitary corner is a defect the census catches.

Net: the widening is **path-blind**, the calibration is **per-path parity-
enforcing**, and the prior is **symmetric about every boundary** — so basins get
wider without the Earth-like basin getting wider *faster*.

---

## What new prose `REQUIREMENTS.md` needs (by section)

- **How it's modeled — scope & granularity**
  - State the **seed-prior / sampled-vs-derived split**: name the small set of
    primitive sampled draws and assert everything else is derived by the
    internal-consistency rules.
  - Add the **deterministic-draw mechanism for soft gates**: hazards are realized
    by comparison against **per-event, seed-addressed deterministic draws**
    (content-addressed by world/gate/cluster/epoch), so gate outcomes are graded
    across the ensemble yet exact and order-independent per run.
  - Add **multi-rate stepping** as a third determinism-compatible discipline:
    per-engine natural steps, fast-forward of quiescent epochs, sub-stepping of
    active eras, with the nesting fixed as versioned constants — preserving fixed
    order and read-old/write-new at every rate.

- **Conservation & contingency**
  - Add the **alive-window-vs-gate-chain timescale budget**: the re-injection
    sources (tidal heating, LIP/impact pulses, post-catastrophe boosts) must be
    tuned so the alive-transient stays stochastically longer than the summed
    gate-crossing time on the favorable sub-ensemble; depletion-vs-gate-chain
    timing is a *designed* quantity, not an emergent coincidence.

- **Life** (and Senses & minds)
  - Reframe **abiogenesis, complexity transition, and mind emergence** as **soft
    hazards integrated over realized alive-time**, varying smoothly across a band
    around the old threshold, widening the alive-middle into a basin.
  - State that **"sustained surplus" triggers are leaky accumulators**, not
    resettable clocks, so boom-bust dips do not erase progress.
  - State **parallel/OR paths** (energy-source menus, multiple chemistries, three
    mind types) as redundancy that raises joint reach-rate and serves
    no-privileged-path.
  - Add the **non-experimental (passive-observation) anomaly channel** and an
    **entrenchment-decay term not solely overturn-gated** so manipulator-poor /
    hive / diffuse lineages are not structurally frozen.

- **Keep the full range reachable — the non-collapse requirement**
  - Promote the outcome list into a **target outcome census**: a versioned table
    of required fractions-with-tolerances per named outcome, plus a **rarity
    budget** (small-but-nonzero target share and a "≥ once per N seeds" floor) for
    each rare endpoint, intelligence included.
  - State the **calibration loop**: gate sensitivities and prior parameters are
    fit **once, at build-time**, to reproduce the census, then **frozen as
    versioned constants**; the census is a **standing acceptance test**.
  - State the **conditional-on-survivors** definition of the chain rates and the
    **per-path parity** requirement, naming both as the mechanisms that defeat
    multiplicative collapse and enforce no-privileged-path.
  - State the **straddle requirement** on the seed prior: every gate's deciding
    scalar must, over the ensemble, place non-trivial mass on both sides of its
    boundary band (symmetric about the Earth-like / non-Earth-like divide).
