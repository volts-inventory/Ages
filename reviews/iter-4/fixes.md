# Ages — Iteration 4 Synthesis + Fixes

Consolidated findings from the three iter-4 reviews (astrobiology, astrophysics,
astrogeology) plus one new user requirement (UX4-1). Each entry gives the finding ID,
a one-line restatement, the surgical fix (honoring the shared framing and naming the
upstream variable + conserved quantity where applicable), and the target REQUIREMENTS.md
section.

**Unifying theme:** physical / stellar / geological quantities are already COMPUTED but
never DELIVERED to biology. Most fixes are one clause wiring an existing upstream output
to an existing downstream consumer. All stay at the aggregate cohort / group /
trait-frequency and per-cell-area level; none touch determinism, introduces formulas, or
adds per-individual state.

Findings flagged **[1-clause wire]** are pure handoffs between things the doc already has.

---

## AB4-1 (P1) — Birth inflow / fecundity not derived from a heritable reproductive strategy

**Restatement.** The youngest-cohort birth flow is named but has no biological source — no
fecundity, age at maturity, reproductive cadence, or r-/K-selection axis — so intrinsic
growth is undefined and the birth side of the cohort balance free-floats.

**Fix.** State that each population carries a **heritable reproductive-strategy
trait-frequency**: a per-cell-area **fecundity density** (offspring per parent-equivalent
per time = clutch/brood size × reproductive cadence), an **age at maturity** (the first
cohort that contributes to births), and a position on an **r-/K-selection axis**
(high-fecundity / early-maturity / cheap offspring vs. low-fecundity / late-maturity /
expensive offspring). The **birth inflow to the youngest cohort** = fecundity density ×
mature-cohort density; together with the environment×trait mortality field and the
GPP-derived per-cell carrying capacity `K`, this defines the **intrinsic per-capita growth
rate** that sets net population change per cell. The trait-frequency is heritable and under
selection; its realized value is modulated by per-cell environment (see AB4-2). Strictly
cohort / trait-frequency / per-cell-area; no individuals.

**Upstream coupling:** reproductive-strategy trait-frequency (heritable, selected). No new
conserved quantity (population is a derived stock, not a named reservoir).

**Where:** **Life** (insert after the cohort/GPP/carrying-capacity passage). Also reinforces
the cohort-flow language under **How it's modeled — scope & granularity**.

---

## AB4-2 (P1) — Demographic rates (fecundity/growth) don't read per-cell energy surplus

**Restatement.** Per-cell energy surplus is read only by the complexity transition; it never
modulates fecundity or growth, so births don't respond to whether a cell is energy-rich or
stressed (only mortality responds to environment).

**Fix.** State that the **realized birth inflow** = heritable fecundity trait-frequency ×
mature-cohort density × an **environmental modulation factor read from the cell's per-cell
energy surplus relative to its GPP-derived carrying capacity**, gated down toward the edges
of the recorded viability window (thermal / solvent / chemical / pressure / light / radiation
stress, per AB4-3/AP4-3). Growth rises in under-occupied or post-catastrophe high-`K` cells
and falls under crowding or stress — completing the symmetric environment-driven demography
(births up with surplus, deaths up with stress) that powers boom-after-bust radiation.

**Upstream coupling [1-clause wire]:** per-cell energy surplus / GPP-derived `K` and the
per-cell distance from the recorded viability window — both already maintained. No new
conserved quantity.

**Where:** **Life** (same passage as AB4-1; ties to the existing energy-surplus and
adaptive-radiation language).

---

## AB4-3 (P2) — Body plan / size / metabolism / extended viability not derived from physical state

**Restatement.** (a) Body plan, size, and metabolism are asserted emergent but never read
gravity, medium, thermal regime, or solvent; gravity is computed only for escape. (b) The
cell-viability gate names temperature, solvent, and chemistry but omits pressure, light /
energy-source availability, and radiation.

**Fix.** (a) State that **body size, body plan, metabolic rate, and tolerances are bounded
functions of per-cell physical variables**, carried as population/cohort trait-frequencies:
characteristic achievable size scales inversely with **surface gravity** (from the
mass-radius rule); locomotion/support and sensory reach follow the **medium** (cell solvent /
atmosphere phase and density); metabolic tempo tracks **thermal regime** and **solvent
operating temperature**. (b) Extend the recorded viability window so a cell is viable only
when its full realized physical state — temperature, solvent phase, chemistry, **pressure,
light/energy-source availability, and radiation** — lies inside the window, and so drift
along any of these axes can stress or extinguish the biosphere.

**Upstream coupling:** mass/radius → gravity (AP4-2); solvent/atmosphere phase & density
(medium); insolation/thermal regime; surface pressure; per-cell surface radiation dose
(AP4-3). No new conserved quantity.

**Where:** **Senses and minds / Life** for body-plan-from-gravity (the morphology bounds);
**Life** (the biochemistry-viability passage) for the extended viability window.

---

## AP4-1 (P1) — Per-cell insolation flux never connected to photoautotrophic GPP; spectral quality dropped

**Restatement.** Climate consumes the named per-cell insolation flux; the GPP menu consumes a
bare unnamed "light." The energy path from star to food-web base is broken at the seam, and
stellar effective temperature / spectral band is never produced for biology.

**Fix.** State that **photoautotrophic GPP density in a cell is driven by the same per-cell,
time-varying insolation flux that climate consumes** — so photoautotrophic GPP inherits the
diurnal / seasonal / effective-solar-day structure — and that the **star's effective
temperature / spectral band** (derived from stellar type/mass) gates whether photoautotrophy
is on the per-cell GPP menu at all. (Add the spectral-band quantity where stellar properties
are derived.)

**Upstream coupling [mostly 1-clause wire]:** per-cell insolation flux already exists (the
astronomy→climate handoff); reuse it as the photoautotrophy driver. Stellar effective
temperature / spectral band is a small new derived stellar quantity. Conserved quantity:
energy (GPP energetically pinned to incident flux, as the heterotroph tower already is to
GPP).

**Where:** **Life** (the GPP passage — name the flux and the spectral gate); add the stellar
effective-temperature/spectral-band derivation under **The star and the world's place around
it**.

---

## AP4-2 (P1) — Gravity provided by astrophysics but never consumed by biology

**Restatement.** The single internally-consistent gravity (from mass/radius) feeds escape and
interior but never reaches biology's body plan/size.

**Fix.** State that **the same single gravity bounds per-cell viable body size / structural
body-plan limits and modulates the energy cost of the complexity transition**, so one value
drives escape, interior, and biology rather than being computed for two layers and dropped by
the third. (This is the gravity half of the AB4-3(a) morphology bound — keep them
consistent.)

**Upstream coupling [1-clause wire]:** gravity from the mass-radius consistency rule — already
computed and used elsewhere. No new conserved quantity.

**Where:** **Life / Senses and minds** (the body-plan/size and complexity-transition
passages); shares wording with AB4-3(a).

---

## AP4-3 (P1) — Stellar XUV / space weather never produces a per-cell surface radiation environment that gates life

**Restatement.** XUV/activity are fully wired into atmospheric escape, but the per-cell
surface radiation / UV / particle dose reaching the ground is never produced, and biochemistry
viability is gated only on solvent-liquidity and temperature.

**Fix.** State that **stellar XUV/activity, the magnetic dynamo field strength, and the
per-cell atmospheric column together set a per-cell surface radiation dose** (the three
compose as shielding), and that this dose **gates per-cell habitability and the
realized-environment biochemistry window** alongside the existing solvent and temperature
gates — so active-flare-star or dead-dynamo + thin-atmosphere worlds can sterilize the surface
or restrict viable biochemistry to shielded/deep cells, and the abiogenesis precondition and
biosphere persistence read radiation, not just temperature.

**Upstream coupling:** stellar XUV/activity (stellar type/age, already derived) + dynamo field
strength (already tracked) + per-cell atmospheric column (already tracked) → per-cell surface
radiation dose (new per-cell field, deterministic from existing terms). Folds into the
extended viability window of AB4-3(b). No new conserved quantity.

**Where:** **Climate, air, and ocean** (or **The star...**) to produce the per-cell surface
radiation dose from the existing XUV / dynamo / atmospheric-column terms; **Life** to add it
as a viability gate (shared with AB4-3(b)).

---

## AG4-1 (P1) — Geology→biology nutrient handoff missing; GPP draws no geological nutrient

**Restatement.** The framing promises "nutrients" as a first-class cell-to-cell flux, but no
system produces or consumes one: per-cell minerals are scenery/technology only, and GPP is
gated by energy source alone.

**Fix.** State that geology maintains a **per-cell available-nutrient stock** (at least the
limiting element set, e.g. N and P, drawn from the per-cell mineral/element inventory and from
the already-named nitrogen reservoir) and that this stock **co-limits per-cell GPP alongside
the energy source** (production limited by the lesser / a saturating function of available
energy *and* available nutrient). Wire the chain explicitly: weathering / outgassing / mineral
inventory → per-cell available-nutrient stock → GPP → uptake draws the stock down, returned on
death/recycling. This gives line-40's advertised "nutrients" flux a real producer and
consumer.

**Upstream coupling:** per-cell mineral/element inventory and the named nitrogen reservoir
(both already tracked). **Conserved quantity:** the nutrient stock is mass-closed — drawn down
by uptake, returned on death/recycling, conserved on the global sum minus proper sinks (e.g.
burial); nitrogen already lives in a mass-closed reservoir.

**Where:** **Geology and resources** (produce/transport the per-cell available-nutrient stock);
**Life** (GPP passage — add the nutrient co-limitation term).

---

## AG4-2 (P2) — Conservative sediment transport doesn't carry the biological nutrient

**Restatement.** Erosion/weathering/sediment transport is conservative and per-cell but moves
only rock/carbonate; once AG4-1 adds a nutrient stock it must also be relocated, or nutrients
are produced in place with no spatial redistribution.

**Fix.** Extend the existing conservative per-cell sediment/erosion transport to **also carry
the per-cell available-nutrient stock as an area-normalized cell-to-cell flux**, conserved on
the global sum (minus proper sinks, e.g. burial), so weathering→transport→deposition delivers
nutrients into the cells where GPP draws on them (uplands weather, downstream/coastal cells
concentrate productivity).

**Upstream coupling [1-clause wire]:** the existing conservative sediment/erosion transport —
add the nutrient stock to what it carries. **Conserved quantity:** nutrient stock, same closure
as AG4-1.

**Where:** **Geology and resources** (the erosion/weathering/sediment-transport passage).

---

## UX4-1 (P1, NEW) — Population/species growth must follow a realistic, non-monotonic S-curve with disease

**Restatement.** Growth must be density-dependent / S-shaped toward carrying capacity (not
unbounded, not instantly filled) and **non-monotonic** — dipping with disease/epidemics and
discrete events (catastrophes, famines, upheavals) — showing realistic boom / bust / recovery
rather than a smooth climb. Disease must exist as an explicit per-cell, density-dependent
mortality/event process, more likely/severe at high density and transmissible across dispersal
links between cells.

**Fix.** State that per-cell population growth is **density-dependent / logistic in form**: net
growth slows as a cell approaches its GPP-and-nutrient-derived carrying capacity `K` (built
from the AB4-1 intrinsic growth rate and the AB4-2 surplus modulation), so cells fill on an
S-shaped approach rather than jumping to `K`. Add **disease as an explicit per-cell,
density-dependent mortality/event process**: epidemic likelihood and severity **rise with
per-cell population density** (crowding) and the disease **propagates across the existing
cell-to-cell dispersal links** as a transmissible flux, drawing on the same trait-frequencies
(resistance, dispersal range, energy needs) the catastrophe mortality field already reads.
Combined with the existing discrete catastrophe/LIP/impact events and famine (energy-surplus
collapse), the trajectory is explicitly **boom / bust / recovery** — non-monotonic dips
followed by trait-frequency-biased rebound — expressed at the population / cohort /
trait-frequency and per-cell-area level. **Deterministic and qualitative**: density-dependence
and epidemic onset are deterministic functions of per-cell density, dispersal links, and
trait-frequencies (seeded events, no new randomness), so the same world and seed reproduce the
same boom/bust history.

**Upstream coupling:** per-cell population density and carrying capacity `K` (AB4-1/AB4-2,
GPP+nutrient); existing cell-to-cell dispersal flux (disease transmission vehicle); existing
discrete catastrophe events and trait-frequency mortality machinery. No new conserved quantity
(disease is a mortality outflow from the population stock).

**Where:** **Life** (extend the carrying-capacity/dispersal and adaptive-radiation passages
with the explicit density-dependent S-curve and the disease/epidemic process). Reinforce the
non-monotonic boom/bust intent under **Keep the full range reachable** so smooth-climb growth
is treated as a defect.

---

## Coverage summary

| ID | Severity | REQUIREMENTS.md section(s) touched | 1-clause wire? |
|------|----------|-------------------------------------|----------------|
| AB4-1 | P1 | Life (+ How it's modeled — scope & granularity) | No (new trait) |
| AB4-2 | P1 | Life | Yes |
| AB4-3 | P2 | Senses and minds / Life | Partial |
| AP4-1 | P1 | Life (+ The star and the world's place around it) | Mostly |
| AP4-2 | P1 | Life / Senses and minds | Yes |
| AP4-3 | P1 | Climate, air, and ocean (or The star...) + Life | No (new per-cell field) |
| AG4-1 | P1 | Geology and resources + Life | No (new stock) |
| AG4-2 | P2 | Geology and resources | Yes |
| UX4-1 | P1 | Life (+ Keep the full range reachable) | Partial |

All 9 findings have a concrete, surgical fix. AB4-3(a)/AP4-2 share the gravity→morphology
clause; AB4-3(b)/AP4-3 share the extended viability window; AB4-2/UX4-1 share the
energy-surplus growth modulation; AG4-1/AG4-2 share the per-cell nutrient stock — so several
fixes can be authored as single coordinated edits.
