# Ages — Astrobiology Review (iter-4): Demography/Fecundity + Cross-System Coupling

## Summary
This pass targets two questions the prior iterations did not stress-test: whether the birth side
of demography is grounded in species biology, and whether biology as a whole is genuinely derived
from planet variables rather than asserted. On Focus A the user's intuition is correct: the
document grounds **mortality** in environment × trait-frequencies and **carrying capacity** in
per-cell GPP, but the **birth inflow into the youngest cohort is never derived from a heritable
reproductive strategy**. There is no clutch/brood size, fecundity, r-/K-selection axis, age at
maturity, or reproductive cadence feeding the cohort birth flow. The single mention of
"reproductive strategy" (line 270) is pointed only at sociality/mind type, not at population
growth. The demographic chain therefore holds on death and capacity but breaks on birth and
intrinsic growth rate — the ~75% the user estimated. On Focus B, the most important couplings are
present and clean (K←GPP←energy source←star/atmosphere/geology; biochemistry←realized
temp/solvent/chemistry with a recorded viability window; senses←signal/medium/receiver; mortality
←per-cell stress and catastrophe fields). Two couplings are genuinely weak: **body plan / size /
metabolism / tolerances are not derived from gravity, thermal regime, medium, or solvent** (gravity
is computed for escape physics but never reaches morphology), and **fecundity/growth does not read
per-cell energy surplus** (the surplus drives only the complexity transition, not the birth rate).
Both Focus A and Focus B-3 point at the same missing link. Net: CHANGES_REQUESTED, two P1 and one
P2, all expressible inside the existing cohort/trait-frequency, per-cell-area framing without
touching determinism.

## Demography & fecundity (Focus A)

The cohort machinery names three flows — "births entering, survivors advancing, deaths leaving"
(lines 30-31). Two of the three are causally grounded:

- **Deaths leaving** — grounded. Catastrophes are a "per-cell mortality field whose intensity
  interacts with population trait-frequencies" (heat tolerance, dormancy, dispersal range, energy
  needs; lines 242-245), and background stress/extremes implicitly raise mortality. Death rate is
  a function of per-cell environment × heritable traits.
- **Survivors advancing / total population** — grounded against capacity. Per-cell carrying
  capacity is pinned to GPP via bounded trophic transfer (lines 216-225); population "spread and
  persist according to carrying capacity and dispersal expressed in per-cell-area terms."
- **Births entering** — **not grounded.** The birth flow is named as a flow but its magnitude is
  never tied to any species trait. There is no fecundity, clutch/brood size, age at maturity, or
  reproductive cadence; no r-/K-selection axis; no heritable reproductive-strategy trait carried at
  the trait-frequency level; and no intrinsic growth rate `r` derived from those. "Reproductive
  strategy and kin structure" appears once (line 270) and is wired only to sociality/mind type, not
  to the birth inflow.

Consequences: the youngest cohort's inflow has no stated source, so an implementer is free to
default it (e.g., birth = whatever closes the gap to K), which silently makes every lineage a
generic logistic grower and erases the r- vs K-strategy axis. That axis is load-bearing for the
non-collapse distribution: r-strategists (high fecundity, fast maturity, cheap offspring) and
K-strategists (low fecundity, late maturity, expensive offspring) recover from catastrophes
differently, and which one a lineage carries should itself be a heritable trait-frequency under
selection. Without it, adaptive radiation (lines 245-249) refills emptied cells at an
undifferentiated rate, and the focal-lineage trajectory loses its reproductive driver.

### AB4-1 (P1) — Birth inflow / fecundity not derived from a heritable reproductive strategy
**Issue.** The youngest-cohort birth flow (line 30) has no biological source. There is no
fecundity (clutch/brood size), no age at maturity, no reproductive cadence, and no r-/K-selection
trait, so intrinsic growth rate is undefined and the birth side of the cohort balance is
free-floating.
**Why it matters for a true run.** With births undefined, the implementer will default them
(typically births = deficit-to-K), collapsing every lineage to the same logistic curve and
deleting the r-/K axis that the non-collapse requirement (lines 277-290) depends on — fast-breeding
weeds and slow-breeding specialists must both be reachable, and post-catastrophe recovery speed and
the narrowing-toward-a-focal-species trajectory both turn on it. It also leaves intrinsic growth
rate disconnected from death rate and carrying capacity, so the three cannot jointly determine
population as the user expects.
**Fix.** In the Life section, after the cohort/GPP text, state that each population carries a
**heritable reproductive-strategy trait-frequency** — a per-cell-area **fecundity density**
(expected offspring per parent-equivalent per time, i.e. clutch/brood size × reproductive cadence),
an **age at maturity** (which cohort first contributes to births), and a position on an
**r-/K-selection axis** (high-fecundity/early-maturity/low-investment vs.
low-fecundity/late-maturity/high-investment). The **birth inflow to the youngest cohort** is this
fecundity density × the mature-cohort density, and these define the **intrinsic per-capita growth
rate `r`** that, jointly with the environment×trait mortality field and the GPP-derived per-cell
carrying capacity `K`, sets net population change per cell. Keep it strictly at the
cohort/trait-frequency/per-cell-area level (no individuals). Upstream coupling: the trait-frequency
is heritable and under selection; its *realized* value is modulated by per-cell environment (see
AB4-2).

### AB4-2 (P1) — Demographic rates (fecundity/growth) do not read per-cell energy surplus
**Issue.** Per-cell energy surplus is read only by the **complexity transition** (line 230); it
never modulates fecundity or growth rate. So even after AB4-1 adds a fecundity trait, its
*realized* expression would not respond to whether a cell is energy-rich or energy-stressed.
Mortality responds to environment (catastrophe/stress fields) but the birth side does not.
**Why it matters for a true run.** In real biospheres energy surplus is the primary lever on
reproductive output: a cell near its GPP-set capacity, or under thermal/solvent stress, must
suppress births, while an energy-rich, under-occupied cell breeds fast (this is exactly what drives
boom-after-bust radiation). Without this coupling, fecundity is a fixed trait disconnected from the
cell's realized state, breaking the "energy surplus → fecundity/growth; stress/extremes →
mortality" symmetry the sim needs and weakening the recovery dynamics in emptied, high-K cells.
**Fix.** State that the **realized birth inflow** = heritable fecundity trait-frequency ×
mature-cohort density × an **environmental modulation factor read from the cell's per-cell energy
surplus relative to its GPP-derived carrying capacity** (and gated down by thermal/solvent/chemical
stress toward the edges of the recorded viability window). This makes growth rate rise where energy
surplus is available (under-occupied or post-catastrophe high-K cells) and fall under crowding or
stress — completing the symmetric environment-driven demography (births up with surplus, deaths up
with stress). Upstream variables: per-cell GPP / carrying capacity and the per-cell physical-state
distance from the viability window.

## Cross-system coupling (Focus B) — does biology read planet variables?

Coupling-by-coupling status against the doc:

- **Cell viability gated by realized physical state, tracked over drift** — **Partial.** Lines
  204-213 condition biochemistry on realized **temperature** (the 600 K example), **solvent
  phase/availability** (solvent actually liquid over a non-trivial cell fraction), and **chemistry**
  (stability/operating-window overlap), and explicitly **record the viability window so climate
  drift can extinguish life**. Strong. But **pressure**, **light/energy source**, and **radiation**
  are not named as viability gates: light/energy enters only via the GPP menu (lines 216-218), and
  radiation appears only in the atmospheric-escape context (lines 54-56, 136-140), never as a
  per-cell life-gate. See AB4-3.
- **Body plan / size / metabolism / senses / tolerances from planet variables** — **Partial /
  Missing.** Senses are well coupled (sense-modality rule: usable signal + medium + receiver
  cost/benefit, lines 256-262) and tolerances are implicit in the recorded viability window and
  trait-frequencies. But **body plan, body size, and metabolism are not derived from gravity,
  thermal regime, or medium**. Gravity is computed (lines 72-75) only for heat/escape physics and
  never reaches morphology; the focal-lineage rule deliberately avoids a "preset body plan" (line
  236) but provides nothing in its place tying size/plan/metabolism to gravity/medium/thermal
  regime/solvent. See AB4-3.
- **Demographic rates respond to per-cell environment** — **Partial.** Mortality: **Present**
  (catastrophe/stress fields × traits). Fecundity/growth: **Missing** — see AB4-1/AB4-2.
- **Carrying capacity ← GPP ← available energy source ← star/atmosphere/geology** — **Present.**
  Clean chain: GPP density set per cell by dominant *available* energy source from an explicit menu,
  never defaulted to photosynthesis (lines 216-218); insolation is the per-cell handoff from
  astronomy (lines 84-86); chemo/thermo/radiolytic sources tie to geology/redox; heterotroph
  biomass energetically pinned to GPP via bounded transfer (lines 218-221); K/dispersal in
  per-cell-area terms (lines 221-225). No defect.
- **Nothing free-floating / no Earth defaults** — **Partial.** Mostly enforced, but the two
  free-floating spots are exactly the gaps above: the birth/fecundity rate (AB4-1/AB4-2) and body
  plan/size/metabolism vs. gravity/medium/thermal regime (AB4-3).

### AB4-3 (P2) — Body plan / size / metabolism / viability-pressure-light-radiation not derived from physical state
**Issue.** Two related under-couplings. (a) **Body plan, body size, and metabolism are asserted as
emergent but never read gravity, medium, thermal regime, or solvent** — gravity is computed only
for escape physics and does not reach morphology. (b) The cell-viability gate names temperature,
solvent, and chemistry but **omits pressure, light/energy-source availability, and radiation** as
explicit per-cell life-gates.
**Why it matters for a true run.** "It's a full sim, it should all work together": if morphology is
not bounded by gravity (achievable size/support), by the medium (locomotion, sensing, scaling), by
thermal regime (metabolic rate), and by solvent (biochemical tempo), the engine can stamp
Earth-default sizes and plans regardless of world — a non-collapse violation. And without pressure,
light, and radiation in the viability gate, a high-pressure, dark, or high-radiation cell could be
declared habitable when its realized physical state forbids the chosen biochemistry, and climate
drift along those axes could not extinguish life.
**Fix.** (a) State that **body size, body plan, metabolic rate, and tolerances are bounded
functions of per-cell physical variables**: characteristic achievable size scales inversely with
**surface gravity** (from mass/radius, lines 72-75); locomotion/support and sensory reach follow the
**medium** (the cell's solvent/atmosphere phase and density); metabolic rate tracks **thermal
regime** and **solvent operating temperature** — all carried as population/cohort trait-frequencies,
not per-individual. (b) Extend the cell-viability gate (lines 204-213) so the recorded window
includes **pressure, light/energy-source availability, and radiation** alongside temperature and
solvent phase, so a cell is viable only when its full realized physical state lies inside the
window and drift along any of these axes can stress or extinguish the biosphere. Upstream variables:
mass/radius (gravity), solvent/atmosphere phase & density (medium), insolation/thermal regime,
surface pressure, and stellar XUV/cosmic radiation reaching the cell.

## Cell-grid, aggregation & determinism note
All three fixes live inside the existing framing. Fecundity, r-/K position, and age at maturity are
**trait-frequencies** carried per population; the birth inflow is a **per-cell-area density**
(offspring per parent-equivalent per time) feeding the youngest cohort; the environmental modulation
reads the same per-cell GPP/K and viability-window-distance fields the doc already maintains; and
the morphology bounds are deterministic functions of per-cell physical stocks (gravity, medium,
thermal regime, pressure, light, radiation) the doc already tracks. No per-individual state and no
new randomness are introduced, so determinism and area-normalized scaling are preserved: the same
world and seed still produce the same history regardless of grid resolution.
