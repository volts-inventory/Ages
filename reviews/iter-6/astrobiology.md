# Ages — Astrobiology Review (iter-6): Growth-from-biology (life-history allometry)

## Summary
The doc now has a real biological *birth source* (heritable reproductive-strategy
trait-frequency — fecundity, age at maturity, r-/K position) scaled by per-cell energy
surplus, a density-dependent S-curve, and disease/famine/catastrophe dips, all resolved in
prior rounds. But the *rates and timescales of demography themselves are not derived from
the organism's biology*. The reproductive-strategy traits — fecundity/cadence, age at
maturity, and the r-/K position — are introduced as free-floating heritable values; nothing
states that body size, metabolic rate, and the thermal regime *set* them via life-history
allometry. Likewise the cohort machinery has no biologically-grounded lifespan / generation
time (cohort residence times), no senescence/background mortality baseline, and no
metabolic maintenance cost per unit biomass that fixes how much GPP goes to maintenance
versus reproduction. The doc already carries the upstream drivers — body size from
gravity/medium/thermal/solvent (lines 331–340) and "metabolic tempo tracks the thermal
regime and the solvent's operating temperature" (line 338) — but these feed only morphology
and sensing; they are never read by the demographic block (lines 269–298). As written, a
microbe and a large animal could carry identical fecundity, maturity, and cohort-advance
timescales and approach carrying capacity on the same curve, which violates the brief that
the growth curve's *shape and rate* (not just its ceiling and dips) must follow from
size/metabolism/thermal regime. Most of this is one-clause wiring of existing state into the
demographic rates, but it is currently absent. CHANGES_REQUESTED.

## Growth-from-biology (life-history) findings

### AB6-1 — r_max / generation time not set by body size and metabolic rate (P0)
**Issue.** Line 275 says fecundity × mature cohorts, with the mortality field and carrying
capacity, "sets the population's **intrinsic growth rate**." But fecundity/cadence, age at
maturity, and the r-/K position (lines 269–273) are presented purely as heritable
trait-frequencies free to take any value; the doc never states that the *attainable* values
— the ceiling on r_max and the floor on generation time — are bounded by the organism's body
size and metabolic rate. Nothing forces a small, fast-metabolizing organism toward a short
generation time and high r_max, or a large, slow-metabolizing one toward the opposite.
**Why it matters for a true run.** This is the heart of the user's focus: a microbe and a
large animal must approach K on very different timescales *because of their biology*. With
r_max free-floating, a planet's elephant-analogue could double its population as fast as a
bacterium, collapsing the timescale axis of the whole biography and erasing the slow-life /
fast-life distinction that should fall out of body plan and thermal regime.
**Fix.** Add one clause to the reproductive-strategy paragraph (≈line 275): the *attainable*
fecundity/cadence and age at maturity — hence the cell's maximum intrinsic rate of increase
r_max and the population's generation time — are **bounded by per-cell body size and
metabolic rate** (which themselves derive from gravity/medium/thermal regime/solvent, lines
331–340). State it qualitatively: smaller, faster-metabolizing organisms in warmer cells
mature earlier, breed faster, and carry a higher r_max (short generation time); larger,
slower-metabolizing organisms in colder cells mature later and breed slower (long generation
time). This wires the existing body-size/metabolic-tempo state into the demographic rate,
keeping it per-cell and at the trait-frequency level.

### AB6-2 — r-/K position itself is free, not biologically anchored to size/metabolism (P1)
**Issue.** The r-/K axis (lines 271–273) is described as a heritable trait-frequency selected
by the environment, but its *anchor* is missing: the doc does not say that body size and
metabolic rate bias where on the r-/K continuum a lineage can sit. A position should not be
arbitrary — "small, fast-metabolizing, many-cheap-offspring, short-lived" versus "large,
slow-metabolizing, few-expensive-offspring, long-lived" is itself an allometric consequence
of the body and its metabolism, not just of ecology.
**Why it matters for a true run.** Without the anchor, the r-/K position decouples from body
size, so a large-bodied lineage could drift to an r-selected many-cheap-offspring strategy
that its metabolism cannot pay for, breaking the coherence between the morphology block and
the demography block and letting fast/slow life-history strategies appear on the wrong bodies.
**Fix.** Add a clause to lines 271–273: the **baseline r-/K position is set by body size and
metabolic rate** (small/fast metabolism biases toward r — many cheap offspring matured early,
short cohort residence; large/slow metabolism biases toward K — few expensive offspring
matured late, long cohort residence), with selection then perturbing this biologically-set
anchor rather than choosing freely from scratch. One clause; reuses existing size/metabolism
state.

### AB6-3 — No biologically-grounded lifespan / longevity setting cohort residence times (P1)
**Issue.** Demography is cohort-based — "survivors advancing, deaths leaving" (line 30) — and
mortality is supplied entirely by the environment-and-trait mortality field, disease, famine,
and catastrophe (lines 274, 288–298, 316–321). There is **no lifespan / longevity** as a
biological property setting how long a cohort persists (its residence time) before
age-driven attrition removes it. The words lifespan, longevity, senescence, and generation
time do not appear in the doc. The rate at which survivors advance and exit — the clock of
the age structure — is therefore ungrounded.
**Why it matters for a true run.** Lifespan is the timescale that, with maturation age, sets
how fast the age structure turns over and thus the *shape* and tempo of the approach to K.
Without it, cohort residence times are arbitrary: a large slow animal's cohorts could cycle
as fast as a microbe's, again collapsing the fast-vs-slow-life distinction the brief
requires, independent of AB6-1.
**Fix.** Add to the cohort/demography text (lines 29–34, mirrored at 269–281): **lifespan /
longevity is a biological property scaling with body size and inversely with metabolic rate
and thermal regime** (larger, slower-metabolizing organisms in colder cells live longer →
longer cohort residence times; small, fast, warm organisms live shorter → faster turnover),
so the cohort-advance/exit timescale is set by the body, not free. Qualitative, per-cohort,
no per-individual ages.

### AB6-4 — No metabolic maintenance cost per unit biomass partitioning GPP (P1)
**Issue.** Line 276 references "its GPP-and-nutrient margin above maintenance" — so a
maintenance term is implied — but the doc never states that the **per-unit-biomass
maintenance cost is itself a biological quantity set by metabolic rate and thermal regime**.
The maintenance floor that decides how much of GPP is left over for reproduction (the energy
surplus that drives births, line 276) is asserted without being grounded in the organism's
metabolism and the cell's temperature.
**Why it matters for a true run.** Maintenance cost per unit biomass is the lever that
converts the same per-cell GPP into very different reproductive surpluses for different
bodies: a warm cell or a high-metabolism body burns more of its GPP just to stay alive,
leaving less for births; a cold cell or low-metabolism body banks more surplus. If
maintenance is a free or hidden constant, the energy-surplus → births coupling (already
present) operates on an ungrounded denominator and the warm-fast / cold-slow contrast in
realized fecundity never emerges.
**Fix.** Add a clause at line 276: the **maintenance cost per unit biomass scales with
metabolic rate and the cell's thermal regime** (warmer cells / higher-metabolism bodies pay
a larger maintenance fraction of GPP, leaving a smaller reproductive surplus), so the
energy-surplus margin that drives births is computed against a biologically-set maintenance
floor, not a constant. Reuses existing metabolic-tempo and thermal-regime state; one clause.

### AB6-5 — No senescence / background mortality baseline as a biological property (P2)
**Issue.** Every mortality channel in the doc is *environmental or event-driven*: the
environment-and-trait mortality field (line 274), density-dependent disease (lines 288–293),
energy-surplus famine, and discrete impact/LIP catastrophes (lines 293–298, 316–321). There
is **no baseline senescence / background death rate** that exists even in benign conditions
as a property of the organism's biology — the floor on mortality that a long-lived large
animal sits below and a short-lived microbe sits above.
**Why it matters for a true run.** Without a biological mortality baseline, a population in a
calm, uncrowded, low-stress cell has no intrinsic death floor, so cohorts would only ever die
from external stress; the curve toward K and the steady-state turnover lose the
size/metabolism-dependent death tempo that, together with lifespan (AB6-3), distinguishes a
fast-living from a slow-living lineage. It is the death-side mirror of AB6-1.
**Fix.** Add a clause to the mortality description (lines 33–34 / 274): a **background
senescent mortality baseline set by metabolic rate and the thermal regime** (high-metabolism,
warm-cell organisms carry a higher background death rate / shorter residence; low-metabolism,
cold-cell organisms a lower one) underlies the environmental and event-driven mortality, so
deaths-leaving has a biological floor as births-entering has a biological source. Per-cohort,
qualitative, no individuals.

## Coupling note: most of this is one-clause wiring of existing state
The upstream drivers all already exist in the doc and need no new machinery:
- **Body size** is already derived from gravity / medium / thermal regime / solvent
  operating temperature (lines 331–340, "Characteristic achievable size scales against the
  world's surface gravity ...").
- **Metabolic rate / tempo** already exists and is already tied to temperature: "Metabolic
  tempo tracks the **thermal regime** and the **solvent's operating temperature**" (line 338).
  (Note metabolism is tied to thermal regime but the *body-size* leg of the allometry — that
  metabolic rate per unit mass also scales with size — is implicit at best; a half-clause
  ("and falls per unit mass with body size") would make the allometry complete and is worth
  adding alongside AB6-1.)

What is missing is purely the **handoff from this morphology/metabolism block (lines
331–340) into the demographic block (lines 269–298)**. AB6-1 (r_max/generation time), AB6-2
(r-/K anchor), AB6-3 (lifespan/residence time), AB6-4 (maintenance cost), and AB6-5
(senescence baseline) are each one qualitative clause naming the biological driver (body
size, metabolic rate, thermal regime) and the demographic quantity it sets. No formulas, no
per-individual state, no new randomness, and determinism/conservation are untouched. The
brief's standard — "larger, slower-metabolizing organisms mature later, live longer, and
breed slower" — is exactly the qualitative wording these clauses should adopt.

## Verdict
The growth curve's *ceiling* (carrying capacity from GPP + nutrient) and its *dips* (disease,
famine, catastrophe) are grounded, but its *shape and rate* — r_max, generation time,
maturation age, lifespan/cohort-residence, maintenance partitioning of GPP, and the
senescence baseline — are not yet derived from the species' body size, metabolic rate, and
thermal regime. The reproductive-strategy traits and cohort timescales are currently
free-floating relative to the body and its metabolism. CHANGES_REQUESTED.
