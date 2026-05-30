# Ages — Astrobiology Review (iter-2)

## Summary

The rewrite is a large, genuine improvement and closes the structural gaps that dominated
iteration 1. The document now states the aggregate framing up front (population/cohort/group
as the unit, individuals untracked, a bounded "notable figures" cast), defines the cell grid
as real area = surface/cell-count with per-cell stocks and cell-to-cell fluxes, and adds a
strong "Conservation & contingency" section that makes life itself a contingent feedback gated
by an explicit abiogenesis precondition. Primary production/GPP is now named as the food-web
base; carrying capacity and dispersal are in per-cell-area terms; the general sense-modality
rule (usable signal + medium + receiver cost/benefit) is stated correctly with the "no sound =
no audio output, not no hearing" clarification; the microbe→focal-species trajectory and the
three mind types with "distinct emergence criteria" both appear. Six of ten prior findings are
fully resolved and the rest are partially resolved. At the qualitative, planetary-scale
accuracy bar the biology now hangs together well enough that there are no P0/P1 defects left.
The remaining issues are P2 specificity gaps — the engine could still quietly Earth-default on
*which* primary producer, *which* mind type, and *how* extinctions reshape niches because the
selecting criteria are asserted but not enumerated, and trophic ~10%/level attenuation was
dropped from the text. These are correctness-of-range concerns worth fixing, not blockers.

## Status of prior findings

- **AB-1 (abiogenesis gate)** — **Resolved.** New "Life" + "Conservation & contingency"
  sections make life contingent ("may never appear," "many worlds stay sterile") behind an
  explicit "abiogenesis precondition"; the iter-1 "something always lives there" promise is gone.
- **AB-2 (primary energy source / GPP as food-web base)** — **Partially resolved.** GPP is now
  named as the base that "feeds the rest of the food web" (lines 156-161), but the energy-source
  *menu* (photo/chemo/thermo/radiolytic) and the "environment-selected, not photosynthesis by
  default" rule are not stated, and the ~10%/level trophic attenuation was dropped entirely.
- **AB-3 (per-cell-area carrying capacity & dispersal)** — **Resolved.** Cell grid = surface/N
  with area-scaled stocks/fluxes (lines 34-42); K and dispersal "expressed in per-cell-area
  terms" (lines 159-161).
- **AB-4 (microbe→focal-species bridge)** — **Partially resolved.** The trajectory is now
  asserted (lines 163-166) but the causal chain — complexity/multicellularity transition,
  lineage branching under isolation, the rule that selects *one* focal lineage — is not given.
- **AB-5 (mind-type emergence criteria)** — **Partially resolved.** Solitary/hive/diffuse are
  named with "distinct emergence criteria" decided by biology/ecology/senses (lines 181-184),
  but the actual drivers that pick one type over another are not enumerated.
- **AB-6 (general sense-modality rule)** — **Resolved.** Stated in full general form with the
  cost/benefit clause and the explicit "no sound" = no audio output, hearing still permitted
  (lines 173-179, 212-213).
- **AB-7 (biochemistry gated to realized state)** — **Partially resolved.** Solvent is no longer
  water-by-default and biochemistry is "gated by the chosen solvent" (lines 152-155), but the
  hard overlap check — chosen chemistry's stability/solvent-liquid window must actually overlap
  a non-trivial fraction of cells over the epoch — is implied, not required.
- **AB-8 (catastrophe-biased selection + radiation)** — **Partially resolved.** Impacts/LIPs now
  impose "catastrophe-biased selection" favoring survivors (lines 140-143), but post-event
  adaptive radiation into emptied niches (raised K, lineage re-diversification) is absent.
- **AB-9 (per-cell conserved stocks/flows)** — **Resolved.** Conserved reservoirs with named
  sources/terminal sinks (lines 44-52) plus per-cell biomass/nutrient stocks and cell-to-cell
  fluxes (lines 34-42).
- **AB-10 (cohort representation of demography)** — **Resolved.** Demography is explicitly
  cohort-based: age structure and flows between cohorts, no member lists (lines 29-32).

## Findings

### AB2-1 (P2) — Primary-producer type not enumerated as environment-selected; trophic attenuation dropped
**Severity:** P2.
**Issue.** GPP is named as the food-web base, but the document no longer states (a) that the
energy-capture mechanism is *selected by the cell's environment and the world's chemistry* from
a menu (photoautotrophy where light penetrates, chemoautotrophy at redox/vent interfaces,
thermosynthesis, radiolysis), nor (b) the ~10%/level trophic transfer attenuation that iter-1
relied on. As written, an implementer could default the base to photosynthesis and leave
heterotroph biomass uncapped.
**Why it matters.** A sunless ocean world, or any world whose realized chemistry/insolation
forbids photosynthesis, must still produce a base — but through chemo/thermo/radiolytic capture,
not light. And carrying capacity for every higher trophic level is only conservative if it is
pinned to GPP via a transfer efficiency; without it the web can fabricate biomass and boom/bust
loses its energetic basis. This is the main residual Earth-default risk.
**Fix.** State that each cell carries a **GPP density (energy or biomass per cell-area per
time)** set by its dominant *available* energy source, chosen per cell from an explicit menu and
never defaulted to photosynthesis; and that each higher trophic compartment draws from the level
below at a bounded per-level transfer efficiency (~10% as the qualitative anchor), capping total
heterotroph biomass density in the cell.

### AB2-2 (P2) — Microbe→focal-species trajectory has no complexity transition, branching, or focal-selection rule
**Severity:** P2.
**Issue.** The trajectory is asserted but the mechanism is not: there is no complexity /
multicellular (or aggregate) transition gated by energy surplus, no lineage branching tracked as
diverging trait-frequency populations under cell-cluster isolation, and no rule for selecting the
single focal lineage (it should key on emergent traits — information-integration capacity,
sociality, manipulator capability — not a fixed body plan).
**Why it matters.** Without the chain, the engine can stamp a default body plan onto the focal
species regardless of world, collapsing the promised range and divorcing intelligence from any
causal energetic basis. Speciation-by-isolation is also the natural place HGT should taper as
complexity rises.
**Fix.** At the population/lineage level: (a) a complexity transition gated by sustained per-cell
energy surplus and a suitable medium; (b) diversification as branching populations whose
trait-frequencies diverge once cell clusters are isolated by habitability barriers, with
microbial HGT modeled as cross-population allele-frequency exchange that tapers with complexity;
(c) focal-lineage selection on emergent traits rather than a preset plan.

### AB2-3 (P2) — Mind-type drivers asserted but not enumerated; default to solitary still reachable
**Severity:** P2.
**Issue.** "Distinct emergence criteria" are promised but not specified, so the engine has no
concrete reason to ever pick hive or diffuse over the human-familiar solitary case.
**Why it matters.** The non-collapse requirement (lines 186-200) explicitly lists hive and
diffuse minds as outcomes that must occur at honest rates; absent drivers, they will not.
**Fix.** Specify group-level drivers: resource patchiness and predation pressure favoring
coloniality; communication-medium bandwidth and population density favoring information integrated
across many bodies in a cell (hive/diffuse) vs. one body (solitary); reproductive strategy and
kin-structure shaping sociality. Encode mind type as a **group-level attribute of the
population/cohort** — consistent with no-individual tracking; a diffuse mind is naturally a
population-level entity.

### AB2-4 (P2) — Catastrophe selection lacks post-event adaptive radiation
**Severity:** P2.
**Issue.** Catastrophe-biased *killing* is present, but the rebound — emptied niches, relaxed
competition raising per-cell K, surviving lineages re-diversifying to refill them — is not.
**Why it matters.** Mass-extinction-then-radiation is a primary engine of the multi-millennia
biography; without the radiation half, the biosphere looks static between catastrophes and the
trajectory toward a focal species loses its biggest accelerant.
**Fix.** Model catastrophes as per-cell mortality fields whose intensity interacts with population
**trait frequencies** (heat tolerance, dormancy, dispersal range, energy needs) so survivors are
a biased sample; then drive radiation by raised K in emptied cells, letting surviving lineages'
trait-frequencies diverge and refill niches — all at trait-frequency/density level.

### AB2-5 (P2) — Biochemistry not required to overlap the realized per-cell liquid-solvent window
**Severity:** P2.
**Issue.** Biochemistry is gated by the *chosen* solvent, but nothing requires that the chosen
chemistry's stability/operating window actually overlaps the planet's *realized* surface state —
i.e., that the solvent is genuinely liquid over a non-trivial fraction of cells across the
relevant epoch — nor that mismatched chemistries are excluded.
**Why it matters.** Without the overlap check you can get water-life on a 600 K world or
hydrocarbon-life where the hydrocarbon is gaseous — a hard plausibility break — and later climate
shifts won't correctly stress or extinguish a biosphere whose window the world has left.
**Fix.** Require biochemistry selection to be conditioned on realized environment: admit only
chemistries whose solvent is liquid and whose stability window overlaps a non-trivial fraction of
cells over the epoch; allow distinct biospheres in distinct cell bands where several qualify; and
record the chosen window so climate drift can push a biosphere out of viability.

## Cell-grid & aggregation note

The document now affirmatively adopts both shared modeling assumptions: the aggregate
population/cohort/group unit (lines 20-32) and the equal-real-area cell grid with per-cell stocks
and cell-to-cell fluxes (lines 34-42), with conservation enforced through named reservoirs and
terminal sinks (lines 44-52). This removes the iter-1 risk of the implementer reading the biology
as per-organism or as a global lumped model. The five remaining P2 fixes are all expressible
inside this framing without strain: GPP and trophic caps as per-cell-area densities and per-level
efficiencies (AB2-1); speciation, HGT, and catastrophe selection/radiation as trait-frequency
divergence across cell clusters and per-cell mortality/K fields (AB2-2, AB2-4); mind type as a
group-level population attribute (AB2-3); biochemistry gated on the realized per-cell liquid-solvent
window (AB2-5). Determinism is unaffected as long as every population quantity stays area-normalized,
so grid resolution does not change qualitative outcomes for a given seed.
