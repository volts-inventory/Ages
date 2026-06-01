# Coupling gaps surfaced by the two interrogation questions (the "known nine")

These predate the round-3 sweeps and are referenced as "known #1..#9" inside
physical-coupling-gaps.md. Listed here so a fixer has all items on disk.

## Climate mechanism
- **K1 (SERIOUS) — energy balance unstated.** The per-cell temperature stock is
  sourced (insolation, greenhouse, ocean heat) but how insolation + albedo +
  greenhouse forcing combine into temperature (energy absorbed vs. radiated,
  thermal inertia) is never stated. Climate, air, and ocean.
- **K2 (SERIOUS) — ice-albedo feedback missing.** Snowball is a required outcome
  but there is no baseline albedo (land/ocean/ice) and no freeze→brighten→cool
  positive feedback (nor its deglaciation converse). Climate.
- **K3 (SERIOUS) — weathering temperature/runoff dependence unstated.** The
  carbonate-silicate "thermostat" is named but the mechanism that makes it
  regulate — silicate weathering rate rising with temperature and runoff — is
  only implied. Climate / Geology.

## Atmosphere composition
- **K5 (SERIOUS) — no oxygen, no oxygenation.** Composition is CO2 + N2 only.
  Add a biogenic O2 atmospheric reservoir produced by photoautotrophy, with an
  oxygenation transition, and let it gate what it should (aerobic metabolism,
  fire, biosignature). Climate / Geology / Life.
- **K6 (MINOR) — solvent vapor greenhouse not tracked.** Vapor's greenhouse role
  is implied by the runaway mode but never a tracked feedback component. Climate.
- **K7 (MINOR) — atmospheric pressure not derived.** Pressure is read by biology
  and senses but never stated to come from the gas reservoirs over gravity. Climate.

## Biosphere -> world feedback
- **K8 (SERIOUS) — pre-civ biosphere barely shapes the air.** No biotic carbon
  drawdown / organic-carbon burial as a NET flux into the mass-closed carbon
  loop, and no biological enhancement of silicate weathering. Life / Geology /
  Climate. (G10 in the physical sweep is the structural restatement: every stated
  life->chemistry coupling is a balanced uptake-and-return, hence net-neutral;
  fixing K5/K8 means adding genuine NET fluxes.)
- **K4 (MINOR) — heat transport ocean-only.** Add atmospheric advection/winds as
  a heat redistributor alongside the solvent. Climate. (Pairs with G6.)
- **K9 (MINOR) — life doesn't reshape the landscape outside civ land-use.** No
  soil formation, vegetation albedo, biogenic sediment/reefs, or bioturbation
  affecting weathering/surface. Life / Geology.

## Cross-cutting constraints any fix MUST honor (do not regress these)
- **Determinism / evaluation order.** New back-edges (surface->interior,
  life->atmosphere, civ->resources, trade->state, knowledge->survival,
  density->disease) must be framed as **previous-step reads** carrying an
  intrinsic one-step lag, exactly as the existing read-old/write-new discipline
  and the radiation->biology / disease->civ couplings already are. Do NOT
  introduce a same-step mutual dependence or reorder the fixed engine sequence.
- **Conservation.** Every new flux is a paired debit/credit on a mass-closed
  reservoir. New sources/sinks must be declared and folded into the relevant
  invariant (e.g. "total carbon minus escape PLUS exogenous delivery is invariant
  on the global sum"; biotic burial moves atmosphere->crustal stock, it does not
  create carbon). Volatile delivery (G8) is a **seeded, deterministic, bounded**
  external source so determinism holds.
- **Aggregate / cell-grid granularity.** Everything stays per-cell aggregate or
  once-per-run world description; no new per-individual state, no finer grain.
- **Voice.** Qualitative conceptual prose, no formulas/code/data structures; fold
  into existing sections; no "FIX:"/changelog markers.
- **Step-size independence.** Any new accumulator obeys the same paired/closed-form
  step discipline as the existing gates/hazards (the F1 rule).
