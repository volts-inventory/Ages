# Physics + Geology No-Regression Verification — Ages (iter-7)

**Scope:** Combined ASTROPHYSICS + ASTROGEOLOGY no-regression check after the iter-6/7
biology edit that wired qualitative life-history allometry (body size, per-cell temperature,
per-cell energy/nutrient budget) into demographic rates — intrinsic growth rate, generation
time, lifespan, metabolic maintenance cost, senescent mortality floor. The edit lives entirely
in the Life and Senses-and-minds sections (lines 30-45, 280-312, 358-375). It must not have
touched physics or geology, and the inputs it consumes must still be consistently provided.

## Summary

The iter-7 biology edit is confined to demography and life-history; it adds no physical or
geological mechanism and re-derives nothing in those domains. Both inputs the new rates read
are still supplied once and consumed consistently. Gravity is derived once from the mass-radius
consistency rule (line 86) and is explicitly the single value used by escape, the interior, and
now biology body-size allometry — "one gravity drives all three layers rather than being computed
for two and dropped by the third" (lines 364-366; complexity transition line 338). The per-cell
temperature that the new metabolic-maintenance cost reads is a genuine per-cell climate stock
(line 47) produced by the insolation→climate chain (lines 99-101, 159-161) and buffered by the
thermostat; it is the *same* per-cell temperature the viability window reads (line 248, 371), not
a parallel biology temperature. On the geology side, the per-cell available-nutrient stock that
the new maintenance-vs-reproduction split partitions still co-limits GPP (lines 271-274) and is
mass-closed — drawn down by uptake, returned on death/recycling, transported by the conservative
sediment flux, conserved on the global sum minus proper sinks (lines 193-212). Crucially, the new
split is explicitly conservative: "the split merely partitions the existing budget into upkeep
versus reproductive surplus and creates nothing" (lines 306-307), and fecundity "draws only on
that surplus" (line 308). No reservoir is created or destroyed. All named astrophysical and
geological couplings remain intact. **No regressions; conservation preserved.**

## Astrophysics checklist

- Single mass-radius GRAVITY provided once, consumed consistently (escape, interior, biology
  body-size): **Present/Intact** — derived once (86), shared by escape (95-98), interior
  (master driver, 127-139), and biology body-size with the "one value, three consumers" invariant
  stated explicitly (364-366, 338).
- Per-cell TEMPERATURE that biology's metabolic rate reads is genuinely produced by the climate
  chain from per-cell insolation: **Present/Intact** — per-cell stock (47) produced from per-cell
  insolation through the greenhouse/solvent chain (99-101, 159-161), same temperature read by the
  viability window and metabolic tempo (248, 371); the new maintenance cost reads "the cell's
  thermal regime" (305), i.e. this same field.
- No regression in insolation→climate→GPP handoff: **Intact** (99-101, 159-161, 264-267).
- Stellar spectral band gating photoautotrophy: **Intact** (88-90, 268-270).
- Gravity-modulated escape: **Intact** (95-98).
- Dynamo→escape: **Intact** (150-155).
- Per-cell surface radiation dose: **Intact** (176-185).
- Spin-orbit resonance continuum: **Intact** (108-120).
- Tidal heating→interior: **Intact** (119-120, 127-130).
- HZ soft-coupling: **Intact** (103-106).

## Astrogeology checklist

- Per-cell available-NUTRIENT stock co-limits GPP and is mass-closed/conserved (so the budget
  biology partitions genuinely exists per cell): **Present/Intact** — produced from mineral
  inventory, weathering, volcanism, named N reservoir (205-212); mass-closed via uptake/return/
  transport conserved on global sum minus burial (193-199, 207-212); co-limits GPP as "the lesser
  of available energy and available nutrient" (271-274).
- No regression in geology→atmosphere→climate→biology chain: **Intact** (159-185).
- Carbon/nitrogen reservoirs: **Intact** (61-64, 214-221).
- Nutrient production + conservative sediment transport: **Intact** (193-199, 205-212).
- Thermostat contingency/stall: **Intact** (163-174, stagnant-lid stall 169-174, 216-221).
- Dynamo→escape: **Intact** (150-155).

## Conservation of the maintenance-vs-reproduction split

**Not broken.** The new split partitions an existing per-cell energy/nutrient budget rather than
creating a reservoir. Line 306-307 states the split "merely partitions the existing budget into
upkeep versus reproductive surplus and creates nothing"; fecundity "draws only on that surplus"
(308). The maintenance cost scales with metabolic tempo, thermal regime, and body size (304-305)
but is a redistribution of GPP-and-nutrient flow already accounted for, not a new source or sink.
Reservoir/sink discipline (57-73) is untouched.

## Findings

None.
