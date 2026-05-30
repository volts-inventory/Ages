# Ages — Iteration 3 Consolidated Fixes (polish pass)

**Status going in:** All three domain experts (astrophysics, astrogeology, astrobiology)
have **APPROVED** REQUIREMENTS.md (v2). No P0/P1 defects remain. This document consolidates
the 11 remaining **minor P2/P3 specificity refinements** and proposes one small, surgical
fix for each, ready for a final rewrite pass.

**Framing every fix honors:** high-level aggregate sim (groups/cohorts, bounded notable
figures — never individuals); equal-real-area cell grid with per-cell area-based stocks and
cell-to-cell fluxes; determinism is sacred; qualitative/planetary accuracy bar (no formulas,
data structures, mechanics, code, or engineering precision — conceptual requirements only);
all extreme outcomes stay reachable; load-bearing feedbacks (thermostat, dynamo, existence
of life) stay contingent and able to fail. No LLM, no network, no per-individual tracking.

These are refinements *inside* existing sections, not a restructure. Wording below is
conceptual guidance for the rewriter, not literal paste-in text.

---

## Astrophysics

### AP2-1 — Non-1:1 spin-orbit resonances are not represented
*Restatement:* Tide locking is described only as the 1:1 fixed-face case; eccentric close-in
worlds that settle into higher resonances (e.g. 3:2) and have a slow-but-real day are absent.

**Fix.** State that a world's rotation state is a **spin-orbit resonance ratio**, not a binary
"locked vs. free." For a p:q resonance the substellar point migrates across the grid at the
resonance rate, so each cell's per-cell, time-varying insolation flux cycles on a long
**effective solar day** rather than sitting at a fixed steady state. The 1:1 fixed-face world
(permanent substellar/terminator/antistellar regimes) is simply the special case where the
day is infinite; a fast rotator is the opposite limit. This keeps the slow-day regime — and
the climates it permits — inside the reachable outcome distribution.
*Conserved quantity / contingency:* none added; this only shapes the timing of the existing
insolation flux. No privileged outcome is introduced.

**Where:** "The star and the world's place around it" — extend the existing **tide-locking
paragraph** (currently the 1:1-only description) to frame locking as one end of a resonance
continuum.

---

### AP2-2 — Escape rate's dependence on planetary gravity is left implicit
*Restatement:* Atmospheric escape is driven by stellar XUV and dynamo state, but the
document never says escape *rate* also depends on the planet's own gravity/escape velocity.

**Fix.** State that the **per-area escape flux** at the top of the atmosphere scales with
incident XUV **and inversely with the planet's gravity / escape velocity** (which itself
follows from the existing mass-and-radius internal-consistency rule). The same conserved-
reservoir loss term is therefore modulated by both the star (XUV, dynamo shielding) *and*
the planet's own gravity, then drawn down from the global volatile/solvent reservoirs. This
makes low-gravity + high-XUV worlds desiccate/suffocate fast while high-gravity worlds
retain their air — preserving both ends of that pathway.
*Conserved quantity / contingency:* reinforces the existing **atmospheric escape** terminal
sink; loss stays conservative (drawn from named reservoirs, never created).

**Where:** "Conservation & contingency" (the atmospheric-escape sink sentence) and/or "The
star and the world's place around it" (the XUV→escape sentence) — add gravity/escape-velocity
as a co-modulator of the escape flux.

---

## Astrogeology

### AG2-1 — Atmospheric / CO2 volatile budget not stated as a closed reservoir loop
*Restatement:* Sediment and solvent are conservative, but carbon/CO2 is not stated as a
mass-closed loop across atmosphere ↔ carbonate rock ↔ mantle, so a long run can silently drift.

**Fix.** Name a **conserved volatile (carbon, and likewise nitrogen) reservoir set**:
an atmospheric stock, a **per-cell carbonate/crustal stock**, and a deep mantle stock.
Weathering moves area-scaled carbon **atmosphere → cell-carbonate**; outgassing moves
**mantle → atmosphere**; in **mobile-lid**, subduction returns **cell-carbonate → mantle**
for re-outgassing; in **stagnant-lid**, that return flux is ~0, so carbon accumulates in the
crust (the "no return path → CO2 sink → cold trap" extreme). Total carbon, minus what leaves
via the escape sink, is **invariant** — checked on the global sum across all cells each step.
*Conserved quantity / contingency:* adds carbon (and N) as named, mass-closed reservoirs;
makes the carbonate-silicate **thermostat genuinely contingent** (it can saturate or stall
when the loop runs down), reinforcing that load-bearing feedback's ability to fail.

**Where:** "Conservation & contingency" (add carbon/N to the named-reservoir list) with the
loop mechanics in "Geology and resources" and the thermostat tie-in noted in "Climate, air,
and ocean."

---

### AG2-2 — Surface heat loss not tied to tectonic regime / crustal area
*Restatement:* The interior heat budget subtracts "surface heat loss," but that loss is
unparameterized, so the mobile/stagnant fork has no thermal consequence and can't lock in.

**Fix.** Make **surface heat loss a regime-dependent, area-summed quantity**: a **mobile-lid**
world sheds heat efficiently (loss scales with crust-creation/recycling rate summed across
cells), while a **stagnant-lid** world sheds heat slowly (conduction through a thick lid).
Feed this regime-dependent loss back into the **same mantle-temperature state that selects
the regime**, closing the loop so the tectonic fork is self-reinforcing and bistable — and so
deep-time mantle cooling (and thus outgassing and dynamo decline) is qualitatively right.
*Conserved quantity / contingency:* keeps the existing energy budget closed; makes the
tectonic-regime fork (which gates the thermostat and resource cycles) causally load-bearing
and able to lock either way.

**Where:** "The interior and deep time" — extend the **heat-budget paragraph** to make the
surface-loss term depend on the tectonic regime and close it back into mantle temperature.

---

### AG2-3 — Dynamo on/off not linked to atmospheric escape
*Restatement:* The dynamo can shut off and escape is tracked, but the two are not connected,
so a dead dynamo has no consequence. (Note: line 107–109 already gestures at this; this
finding asks that the coupling be made an explicit modulation of the escape term.)

**Fix.** State explicitly that the **non-thermal (stellar-wind) escape term is modulated by
field strength**: field present → stellar-wind stripping suppressed; field weak/off → stripping
enhanced. This is the Mars-vs-Earth contrast and a deterministic route to the thin-atmosphere
extreme as the interior cools and the dynamo dies. It composes with AP2-2 (gravity) and the
XUV driver, all drawing from the same conserved volatile/solvent reservoirs.
*Conserved quantity / contingency:* no new reservoir; ties the contingent **dynamo** feedback
to the **atmospheric escape** sink, so dynamo failure has real consequences.

**Where:** "The interior and deep time" (the dynamo/escape sentence) and/or "Conservation &
contingency" — sharpen "escape accelerates" into "the stellar-wind escape term is modulated by
field strength."

---

### AG2-4 — Impacts/LIPs are an extinction trigger only, not geological/volatile agents
*Restatement:* Impacts and LIPs are framed as catastrophe-selection (biology) events but are
not represented as geophysical events that resurface cells and perturb volatile budgets.

**Fix.** Represent large **impacts and LIPs as seeded, deterministic events acting on the cell
grid**: they add to affected cells' crustal/volcanic stock (resurfacing), **pulse the conserved
volatile reservoirs** of AG2-1 (inject/release CO2 and aerosols; LIPs deliver a transient
outgassing-then-enhanced-weathering pulse), and perturb albedo/weathering for a **bounded
interval**. The catastrophe-biased selection in the Life flow then reads the *resulting*
climate/cell state rather than acting as a standalone biology switch — so these events are
first-class geological and volatile agents, and a determinism-friendly source of punctuated
change.
*Conserved quantity / contingency:* volatile pulses are drawn from / returned to the AG2-1
reservoirs (mass-closed); events are seeded so they stay deterministic.

**Where:** "Geology and resources" — expand the **impacts/LIPs paragraph** so they act on the
grid and the volatile reservoirs first, with the catastrophe-selection consequence (already
present, and see AB2-4) reading from that result.

---

## Astrobiology

### AB2-1 — Primary-producer type not enumerated as environment-selected; trophic attenuation dropped
*Restatement:* GPP is named as the food-web base, but the energy-capture menu (photo / chemo /
thermo / radiolytic) and the "not photosynthesis by default" rule are missing, and the
~10%/level trophic transfer was dropped — letting the web Earth-default and fabricate biomass.

**Fix.** State that each cell carries a **GPP density (energy or biomass per cell-area per time)**
set by its **dominant *available* energy source, chosen per cell from an explicit menu**
(photoautotrophy where light penetrates, chemoautotrophy at redox/vent interfaces,
thermosynthesis, radiolysis) and **never defaulted to photosynthesis** — a sunless or
light-forbidding world still produces a base, by other means. Each higher trophic compartment
draws from the level below at a **bounded per-level transfer efficiency (~10% as the qualitative
anchor)**, capping total heterotroph biomass density in the cell so the food web is
energetically pinned to GPP.
*Conserved quantity / contingency:* energy attenuation makes biomass conservative (pinned to a
per-cell energy budget, not fabricated); keeps sunless/chemo worlds reachable.

**Where:** "Life" — extend the **primary-production / carrying-capacity paragraph** with the
per-cell energy-source menu and the per-level transfer efficiency.

---

### AB2-2 — Microbe→focal-species trajectory has no complexity transition, branching, or focal-selection rule
*Restatement:* The trajectory is asserted but its mechanism is missing — no complexity
transition, no lineage branching, no rule for selecting the single focal lineage.

**Fix.** At the population/lineage (not individual) level, add three things:
(a) a **complexity transition** (toward multicellular/aggregate organization) **gated by
sustained per-cell energy surplus** and a suitable medium;
(b) **diversification as branching populations** whose trait-frequencies diverge once
cell clusters are **isolated by habitability barriers**, with microbial **HGT modeled as
cross-population trait/allele-frequency exchange that tapers as complexity rises**;
(c) **focal-lineage selection keyed on emergent traits** (information-integration capacity,
sociality, manipulator capability) **rather than a preset body plan**.
*Conserved quantity / contingency:* the transition is gated (energy surplus) so it can simply
never happen — most biospheres stay microbial; no privileged path to a default body plan.

**Where:** "Life" — extend the **microbe→focal-species trajectory paragraph** with the
complexity gate, isolation-driven branching/HGT taper, and emergent-trait focal selection.

---

### AB2-3 — Mind-type drivers asserted but not enumerated; solitary remains a silent default
*Restatement:* Solitary/hive/diffuse minds have "distinct emergence criteria" but the drivers
that pick one over another are unspecified, so the engine has no reason to ever choose non-solitary.

**Fix.** Enumerate the **group-level drivers** that select mind type: **resource patchiness and
predation pressure** favoring coloniality; **communication-medium bandwidth and population
density** favoring information integrated across many bodies (hive/diffuse) versus one body
(solitary); **reproductive strategy and kin-structure** shaping sociality. Encode mind type as
a **group-level attribute of the population/cohort** — consistent with no-individual tracking
(a diffuse mind is naturally a population-level entity). Solitary is then one outcome among
three, not a default.
*Conserved quantity / contingency:* none added; explicitly keeps hive and diffuse minds
reachable at honest rates per the non-collapse requirement.

**Where:** "Senses and minds" — extend the **mind-types paragraph** with the enumerated drivers
and the "mind type is a group-level population attribute" framing.

---

### AB2-4 — Catastrophe selection lacks post-event adaptive radiation
*Restatement:* Catastrophe-biased *killing* is present, but the rebound — emptied niches,
relaxed competition, surviving lineages re-diversifying to refill them — is absent.

**Fix.** Model catastrophes as **per-cell mortality fields whose intensity interacts with
population trait-frequencies** (heat tolerance, dormancy, dispersal range, energy needs) so
survivors are a **biased sample**, then drive **adaptive radiation**: emptied cells have
**raised carrying capacity / relaxed competition**, and surviving lineages' trait-frequencies
**diverge to refill the niches** — all expressed at the trait-frequency / per-cell-density
level. This restores mass-extinction-then-radiation as a primary accelerant of the long
biography and of the trajectory toward a focal species.
*Conserved quantity / contingency:* operates on per-cell K and trait-frequencies (no new
reservoir); reads the geophysical catastrophe state from AG2-4; radiation is contingent on
survivors existing.

**Where:** "Geology and resources" (impacts/LIPs / catastrophe-selection) and/or "Life" — add
the post-event radiation half to the existing catastrophe-selection description.

---

### AB2-5 — Biochemistry not required to overlap the realized per-cell liquid-solvent window
*Restatement:* Biochemistry is gated by the *chosen* solvent, but nothing requires the chosen
chemistry's operating window to overlap the planet's *realized* surface state (solvent actually
liquid over a non-trivial fraction of cells across the epoch).

**Fix.** Require biochemistry selection to be **conditioned on the realized environment**:
admit only chemistries whose **solvent is genuinely liquid and whose stability/operating window
overlaps a non-trivial fraction of cells over the relevant epoch**; exclude mismatched
chemistries (no water-life on a 600 K world, no hydrocarbon-life where the hydrocarbon is
gaseous). Allow **distinct biospheres in distinct cell bands** where several chemistries qualify,
and **record the chosen window** so later climate drift can push a biosphere out of viability
(stress or extinguish it).
*Conserved quantity / contingency:* ties biochemistry to the conserved **solvent budget** and
the realized per-cell climate; makes life's persistence contingent on the world staying inside
the recorded window — a clean way for a biosphere to die when climate drifts.

**Where:** "Life" — extend the **non-water-solvent / biochemistry-gating paragraph** with the
realized-window overlap requirement and the recorded-window-for-later-stress clause.

---

## Cross-cutting note (carried from the reviewers, optional polish)

The astrogeology review asks that all conservation assertions (sediment, solvent, and the new
AG2-1 carbon/N volatile budget) be **checked on the global sum across all cells each step with
a documented tolerance**, and that cell-to-cell transport move **area-normalized stocks** so
conservation is exact regardless of cell count. This is already in the spirit of the
"Conservation & contingency" and cell-grid sections; a one-line reinforcement there keeps
results deterministic and resolution-robust. Not required for approval.

---

## Coverage check

All 11 findings have a proposed fix:

| ID | Domain | REQUIREMENTS.md section(s) touched |
|----|--------|-----------------------------------|
| AP2-1 | Astrophysics | The star and the world's place around it (tide-locking paragraph) |
| AP2-2 | Astrophysics | Conservation & contingency (escape sink); The star and the world's place around it (XUV→escape) |
| AG2-1 | Astrogeology | Conservation & contingency (reservoir list); Geology and resources; Climate, air, and ocean |
| AG2-2 | Astrogeology | The interior and deep time (heat-budget paragraph) |
| AG2-3 | Astrogeology | The interior and deep time (dynamo/escape); Conservation & contingency |
| AG2-4 | Astrogeology | Geology and resources (impacts/LIPs paragraph) |
| AB2-1 | Astrobiology | Life (primary-production / carrying-capacity paragraph) |
| AB2-2 | Astrobiology | Life (microbe→focal-species trajectory paragraph) |
| AB2-3 | Astrobiology | Senses and minds (mind-types paragraph) |
| AB2-4 | Astrobiology | Geology and resources (catastrophe selection); Life |
| AB2-5 | Astrobiology | Life (non-water-solvent / biochemistry paragraph) |
