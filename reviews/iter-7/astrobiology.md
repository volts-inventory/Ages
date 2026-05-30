# Ages — Astrobiology Review (iter-7): Final verification of growth-from-biology (life-history allometry)

## Summary
The iteration-6 edits genuinely close the gap. The demography block now reads the existing
body-size / metabolic-tempo state and uses it to set the *rates and timescales* of demography,
not just its ceiling and dips. Reproductive tempo (attainable fecundity/cadence, age at maturity,
hence r_max and generation time), the r-/K baseline, lifespan / cohort residence time, the
metabolic maintenance cost that partitions the per-cell energy budget, and a senescent background
mortality floor are each now bounded by body size, metabolic tempo, and the thermal regime — all
derived once from gravity/medium/thermal/solvent in Senses and minds (lines 362–375) and explicitly
handed to Life (line 373–375). The morphology block was also completed with the missing size leg of
the allometry ("metabolic rate per unit biomass also falls with body size," line 371). The edits are
qualitative single clauses, conserve the energy/nutrient budget (the maintenance split "merely
partitions the existing budget … and creates nothing," line 306–307), introduce no per-individual
state, no formulas, and no new randomness; determinism and conservation are untouched. The full
"grows according to biology" chain now holds: a microbe and a large animal approach carrying
capacity on different timescales because of their biology (lines 296–297). Zero remaining findings.

## Status of prior findings
- **AB6-1 (P0) — r_max / generation time set by body size and metabolism: RESOLVED.** Lines 284–297:
  attainable fecundity/cadence and age at maturity are bounded by body size and metabolic tempo, and
  the intrinsic growth rate's ceiling and generation time "follow from biology, not from energy and
  density alone," with larger/slower organisms approaching K more slowly, smaller/faster ones quickly.
- **AB6-2 (P1) — r-/K position biologically anchored: RESOLVED.** Lines 288–292: the r-/K position is
  "anchored to body size and metabolic tempo" (small/fast → r end, large/slow → K end) with selection
  "perturbing this biological anchor rather than choosing freely."
- **AB6-3 (P1) — lifespan/longevity sets cohort residence times: RESOLVED.** Lines 297–299 (Life) and
  34–37 (scope): lifespan/longevity scales with body size and inversely with metabolic tempo, setting
  cohort residence times — larger/slower/colder live longer, small/fast/warm turn over quickly.
- **AB6-4 (P1) — metabolic maintenance cost partitions the budget: RESOLVED.** Lines 301–307: a
  "metabolic maintenance cost," upkeep per unit biomass scaling with metabolic tempo, thermal regime,
  and body size, is paid first; the split partitions the existing GPP-and-nutrient budget into upkeep
  vs reproductive surplus and "creates nothing." Maintenance is now defined and the budget conserved.
- **AB6-5 (P2) — senescence / background mortality baseline: RESOLVED.** Lines 297–300 (Life) and
  38–41 (scope): a "background senescent mortality baseline," tied to lifespan and set by metabolism/
  thermal regime, drains every cohort even in benign cells, explicitly distinct from environmental,
  disease, and catastrophe mortality.

## Full-chain confirmation
The chain is complete and internally consistent:
gravity / medium / thermal regime / solvent → **body size** (lines 364–368) and **metabolic tempo**
(from per-cell climate temperature and, now, inversely from body size, lines 369–372) → these feed
demography via the explicit handoff at lines 373–375 → **intrinsic growth rate / r_max ceiling,
generation time, maturation age** (284–297), **lifespan → cohort residence time** (297–299),
**maintenance cost → reproductive surplus** (301–307), **r/K baseline** (288–292), **senescent death
floor** (297–300) → these combine with energy surplus (301–308), density-dependent S-curve (317–318),
disease (319–323), famine, and impact/LIP catastrophes (323–325) to produce a non-monotonic boom/bust/
recovery trajectory whose **rate and shape** (not merely its ceiling and dips) are set by the organism's
biology. The direction conventions agree across blocks (small/fast/warm = high r_max, high maintenance
fraction, short lifespan, high senescent floor, r-biased; large/slow/cold = the inverse). The
warm-fast organism legitimately carries both a higher reproductive tempo and a higher per-biomass
upkeep — independent levers, not a contradiction. A microbe and a large animal now necessarily
approach K on different timescales because of their biology (lines 296–297). No per-individual leakage:
all clauses stay at the cohort / trait-frequency level (scope lines 29–45, reaffirmed at 311–312); the
maintenance/reproduction split is mass-conserving; no formulas, exponents, or new randomness.

## Remaining findings
None.

## Verdict
APPROVE. All five prior findings (AB6-1 through AB6-5) are genuinely resolved, the growth curve's
rate and shape are now fully grounded in body size, metabolic tempo, and thermal regime, and the
edits introduce no regression, conservation break, per-individual leakage, or terminological conflict.
