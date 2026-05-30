# Ages — Astrobiology Review (iter-5): Final Verification

## Summary
All four astrobiology-domain items raised against the prior draft are genuinely resolved in
the current REQUIREMENTS.md, not merely gestured at. The birth side of demography now has a
real biological source — a heritable reproductive-strategy trait-frequency (fecundity =
clutch/brood × cadence, age at maturity, r-/K axis) that sets the youngest-cohort inflow and
the intrinsic growth rate (AB4-1); that fecundity is no longer a fixed trait but reads the
cell's per-cell energy surplus and is gated down toward the viability-window edges, giving the
symmetric "births up with surplus, deaths up with stress" demography (AB4-2); body size, body
plan, metabolic tempo and tolerances are now bounded functions of gravity / medium / thermal
regime / solvent operating temperature, and the viability gate now reads pressure, light, and
the per-cell surface radiation dose alongside temperature and solvent (AB4-3); and population
growth is now an explicit density-dependent S-curve broken by an epidemiologically sound,
density-dependent, dispersal-transmissible disease process plus discrete events, giving an
explicit non-monotonic boom/bust/recovery trajectory (UX4-1). The end-to-end coupling chain
from planet variables to the population trajectory holds at every seam, with each downstream
consumer reading a quantity an upstream system actually produces. Everything stays inside the
aggregate cohort / trait-frequency / per-cell-area framing, introduces no per-individual state
and no new randomness, and preserves determinism. No remaining findings; APPROVE.

## Status of prior findings
- **AB4-1 (births from heritable reproductive strategy)** — **Resolved.** Lines 269–274 give a
  heritable reproductive-strategy trait-frequency (fecundity = clutch/brood × cadence, age at
  maturity, r-/K axis); birth inflow = fecundity × mature cohorts and sets the intrinsic growth
  rate; reinforced at the scope/granularity level (lines 31–33).
- **AB4-2 (fecundity/growth reads per-cell energy surplus)** — **Resolved.** Lines 275–279:
  realized fecundity reads the cell's GPP-and-nutrient energy-surplus margin above maintenance
  (rises when energy-rich/under-occupied, falls under scarcity/crowding) and is gated down at the
  viability-window edges.
- **AB4-3 (body plan/size/metabolism from physical state; pressure/light/radiation in viability
  gate)** — **Resolved.** Morphology bounds at lines 331–340 (size↔gravity, locomotion/support/
  sensory reach↔medium, metabolic tempo↔thermal regime + solvent operating temp); extended
  viability gate at lines 238–248 (temperature, solvent phase, chemistry, **pressure, light/
  energy-source availability, surface radiation dose**), with the window recorded so drift on any
  axis can extinguish life.
- **UX4-1 (density-dependent S-curve, non-monotonic, disease)** — **Resolved.** Lines 283–298 plus
  reinforcement at 374–378: logistic/density-dependent approach to K (no instant fill, no unbounded
  climb); disease as an explicit per-cell process whose likelihood/severity rise with density and
  which propagates across the cell-to-cell dispersal links, reading the same trait-frequencies
  (resistance, dispersal range, energy needs); combined with discrete impact/LIP catastrophes and
  energy-surplus famine to yield explicit boom/bust/recovery. Biologically sound: density-dependent
  transmission (more contacts at higher density) is correct epidemiology, and spatial spread along
  dispersal links is the right metapopulation transmission mechanism; expressed at the cohort /
  trait-frequency / per-cell-density level with no individuals, and deterministic.

## End-to-end coupling-chain confirmation
The chain holds with no broken or dangling seam:

1. **Planet variables → per-cell viability.** Lines 238–248: a cell is viable only when its full
   realized physical state (temperature, solvent phase, chemistry, pressure, light, radiation
   dose) lies inside the chemistry's window; the window is recorded so later drift along any axis
   stresses or extinguishes the biosphere — i.e. life is extinguished when a cell leaves the window.
2. **Biochemistry & body plan from physical state.** Biochemistry conditioned on realized
   environment, not nominal solvent (lines 233–245); body size/plan/metabolism/tolerances bounded
   by gravity / medium / thermal regime / solvent operating temperature (lines 331–340).
3. **GPP from per-cell insolation (usable spectrum), co-limited by geological nutrients.**
   Photoautotrophic GPP driven by the same per-cell insolation flux climate consumes and gated by
   the star's effective temperature/spectral band (lines 250–259); never defaulted to
   photosynthesis; co-limited by the per-cell available-nutrient stock geology produces and
   transports (lines 194–201, 260–263). Upstream producers (insolation handoff 88–90; nutrient
   stock 194–201; surface radiation dose 165–174) all exist for the consumers that read them.
4. **Carrying capacity.** K built from GPP and the available-nutrient stock (lines 283–285);
   heterotroph biomass energetically pinned to GPP by bounded ~10% transfer (lines 264–267).
5. **Cohort demography.** Births = fecundity strategy × mature cohorts × energy-surplus modulation,
   gated at viability edges (lines 269–279); mortality = environment × trait-frequencies via the
   catastrophe mortality field plus the density-dependent disease process (lines 288–293, 316–321).
6. **Realistic non-monotonic trajectory.** Density-dependent S-curve broken by disease, famine,
   and discrete catastrophes → boom/bust/recovery (lines 283–298, 374–378), feeding
   catastrophe-biased selection and adaptive radiation (lines 316–324) and the microbe→focal-species
   narrowing (lines 300–314). Determinism and conservation preserved throughout.

## Remaining findings
None.
