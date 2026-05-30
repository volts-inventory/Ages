# Ages — Iteration 6 Synthesis + Fixes: Demographic rates/timescales grounded in life-history allometry

## Status of upstream reviews
- **Astrophysics — APPROVED.** The two physics inputs the new rates read are present and derived once: the single gravity value (mass-radius rule, line 74; explicitly shared by escape, interior, and biology body-size bounds, lines 333–336) and the per-cell climate temperature that metabolic tempo tracks (per-cell stock line 41 → climate chain lines 88, 148–150, 155; read by metabolism lines 338–339, same field the viability window reads at 240). No regression. Zero findings.
- **Astrogeology — APPROVED.** The mass-closed per-cell available-nutrient + GPP energy budget that the maintenance-vs-reproduction split partitions exists and is conserved (nutrient co-limits GPP, lines 194–201, 261–263; drawn down by uptake, returned on death/recycling, transported by conservative sediment flux, 185–188; the "GPP-and-nutrient margin above maintenance" is already what demography reads, 276–278). Gravity for allometry present and single-valued. No regression. Zero findings.
- **Astrobiology — CHANGES_REQUESTED.** Five findings (AB6-1..AB6-5), all addressed below.

## Core diagnosis (shared by all five findings)
The doc grounds the growth curve's **ceiling** (carrying capacity from GPP + nutrient) and its **dips** (disease, famine, catastrophe), but not its **shape and rate** — r_max, generation time, maturation age, lifespan/cohort-residence, the maintenance partition of GPP, and the senescence baseline. The reproductive-strategy traits (lines 269–273) and the cohort timescales (lines 29–34) float free of the body. Meanwhile the morphology/metabolism block (lines 331–340) already derives **body size** (from gravity/medium/thermal/solvent) and **metabolic tempo** (tracks thermal regime + solvent temperature) — but those drivers feed only morphology and sensing, never the demographic block. **Every fix below is a single qualitative clause that hands the existing body-size / metabolic-rate / thermal-regime state into a demographic quantity.** No new machinery, no formulas/exponents, no per-individual state, no new randomness; determinism and conservation untouched. These are coordinated edits — they share one biological vocabulary ("larger, slower-metabolizing organisms in colder cells mature later, live longer, and breed slower") and should read consistently across the two blocks. Do **not** restructure.

A complementary half-clause is worth adding alongside AB6-1 to complete the allometry: at line 338, metabolic tempo currently tracks only the thermal regime/solvent temperature; add that metabolic rate **per unit mass also falls with body size**, so the size leg (not just the temperature leg) of the allometry is explicit and AB6-1..AB6-5 have a complete driver to read.

---

## AB6-1 (P0) — r_max and generation time not set by body size and metabolic rate
**Restated.** The speed at which a population approaches K (its r_max and generation time) is currently ungrounded: fecundity/cadence and age at maturity are free heritable values, so a microbe and an elephant-analogue could grow at the same rate.

**Fix.** Add one clause to the reproductive-strategy paragraph stating that the *attainable* fecundity/cadence and age at maturity — hence the cell's maximum intrinsic rate of increase **r_max** and the population's **generation time** — are bounded by per-cell **body size** and **metabolic rate** (themselves derived from gravity/medium/thermal regime/solvent, 331–340). Qualitatively: smaller, faster-metabolizing organisms in warmer cells mature earlier, breed faster, and carry a higher r_max / shorter generation time; larger, slower-metabolizing organisms in colder cells mature later and breed slower (long generation time). Driver: body size + metabolic rate + thermal regime. Quantity set: r_max, generation time, maturation age.

**Where.** **Life** section, reproductive-strategy paragraph at ~line 275 (the sentence that currently says fecundity × mature cohorts "sets the population's intrinsic growth rate"). Reinforce in **How it's modeled — scope & granularity** cohort-demography paragraph (lines 29–34) so the cohort-advance clock is named as biologically set, not free.

---

## AB6-2 (P1) — r-/K position is a free trait, not anchored to size/metabolism
**Restated.** The r-/K axis (lines 271–273) is selected by environment but has no biological anchor, so a large-bodied lineage could drift to an r-selected many-cheap-offspring strategy its metabolism cannot pay for.

**Fix.** Add a clause to the r-/K sentence: the **baseline r-/K position is set by body size and metabolic rate** — small/fast-metabolism biases toward r (many cheap offspring matured early, short cohort residence); large/slow-metabolism biases toward K (few expensive offspring matured late, long cohort residence) — with environmental selection then **perturbing this biologically-set anchor** rather than choosing freely. Driver: body size + metabolic rate. Quantity set: position on the r-/K continuum (the anchor selection perturbs).

**Where.** **Life** section, lines 271–273 (the r- versus K-selection axis clause).

---

## AB6-3 (P1) — No biologically-grounded lifespan/longevity setting cohort residence times
**Restated.** Cohort demography ("survivors advancing, deaths leaving") has no lifespan/longevity property, so cohort residence times — the clock of the age structure — are arbitrary; a large slow animal's cohorts could cycle as fast as a microbe's.

**Fix.** Add that **lifespan / longevity is a biological property scaling with body size and inversely with metabolic rate and thermal regime**: larger, slower-metabolizing organisms in colder cells live longer → longer cohort residence times before senescent attrition; small, fast, warm organisms live shorter → faster turnover. This sets the cohort-advance/exit timescale from the body. Per-cohort, qualitative, no per-individual ages. Driver: body size + metabolic rate + thermal regime. Quantity set: lifespan/longevity → cohort residence time.

**Where.** **How it's modeled — scope & granularity** cohort-demography paragraph (lines 29–34, where "survivors advancing, deaths leaving" defines the cohort clock), mirrored by a clause in the **Life** demography text (~lines 269–281). Pairs with AB6-1 (maturation) to fix both ends of the age-structure clock.

---

## AB6-4 (P1) — No metabolic maintenance cost per unit biomass partitioning the energy budget
**Restated.** Line 276 references "its GPP-and-nutrient margin above maintenance," so a maintenance term is implied, but the maintenance floor is never grounded in biology — the denominator the energy-surplus → births coupling runs on is a hidden constant.

**Fix.** Add a clause that the **maintenance cost per unit biomass scales with metabolic rate and the cell's thermal regime** (and body size): warmer cells / higher-metabolism bodies pay a larger maintenance fraction of GPP, leaving a smaller reproductive surplus; colder / lower-metabolism bodies bank more. The energy-surplus margin that drives births is thus computed against a **biologically-set maintenance floor**, not a constant — partitioning the per-cell energy/nutrient budget into **upkeep vs reproductive surplus**. Must conserve the budget (the split allocates the existing GPP-and-nutrient budget; nothing created). Driver: metabolic rate + thermal regime + body size. Quantity set: maintenance cost per unit biomass → reproductive surplus available for births.

**Where.** **Life** section, line 276 (the realized-fecundity / energy-surplus sentence — "its GPP-and-nutrient margin above maintenance"). Reads the geology-supplied, mass-closed budget astrogeology confirmed.

---

## AB6-5 (P2) — No senescence / background mortality baseline as a biological property
**Restated.** Every mortality channel is environmental or event-driven (mortality field, disease, famine, catastrophe); there is no intrinsic death floor present even in benign, uncrowded, low-stress cells. It is the death-side mirror of AB6-1.

**Fix.** Add a clause that a **background senescent (intrinsic) mortality baseline is set by metabolic rate and the thermal regime** (and inversely by body size / lifespan): high-metabolism, warm-cell organisms carry a higher background death rate / shorter residence; low-metabolism, cold-cell, larger organisms a lower one. This baseline **underlies** the environmental and event-driven mortality, distinct from it — so deaths-leaving has a biological floor just as births-entering has a biological source. Per-cohort, qualitative, no individuals. Driver: metabolic rate + thermal regime + body size. Quantity set: background/senescent mortality baseline (the death-side floor). Coheres with AB6-3 lifespan.

**Where.** **How it's modeled — scope & granularity** cohort-demography paragraph (lines 33–34, the deaths-leaving / mortality clause), mirrored by a clause in the **Life** demography text near the environment-and-trait mortality field (~line 274).

---

## Summary table

| ID | Priority | Biological driver | Demographic quantity set | REQUIREMENTS.md section |
|----|----------|-------------------|--------------------------|--------------------------|
| AB6-1 | P0 | body size + metabolic rate + thermal regime | r_max, generation time, maturation age | **Life** (~L275), reinforced in cohort-demography (L29–34) |
| AB6-2 | P1 | body size + metabolic rate | r-/K baseline position (anchor) | **Life** (L271–273) |
| AB6-3 | P1 | body size + metabolic rate + thermal regime | lifespan/longevity → cohort residence time | cohort-demography (L29–34), mirrored in **Life** (L269–281) |
| AB6-4 | P1 | metabolic rate + thermal regime + body size | maintenance cost/biomass → reproductive surplus | **Life** (L276) |
| AB6-5 | P2 | metabolic rate + thermal regime + body size | senescent/background mortality baseline | cohort-demography (L33–34), mirrored in **Life** (~L274) |

**Plus (allometry-completing half-clause):** at **Life** line 338, add that metabolic rate per unit mass also falls with body size, so the size leg of the allometry (not just the temperature leg) is explicit for AB6-1..AB6-5 to read.

All edits are surgical single clauses binding the existing body/metabolism block (331–340) to the demography block (269–298) and the cohort paragraph (29–34). No restructuring, no formulas, no per-individual state, determinism and energy/matter conservation preserved.
