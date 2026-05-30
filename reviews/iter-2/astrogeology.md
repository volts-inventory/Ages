# Astrogeology Review — Iteration 2

**Reviewer role:** Senior astrogeologist / planetary geoscientist
**Document reviewed:** REQUIREMENTS.md (v2)
**Verdict:** APPROVE

---

## Summary

The v2 rewrite is a substantial improvement and clears the structural geoscience gaps that blocked a TRUE RUN. The interior is no longer static: there is now an explicit internal heat budget (accretion/differentiation + radiogenic − surface loss), real-half-life decay of the four dominant heat-producing isotopes, an evolving mantle-temperature state variable, a mobile-lid vs stagnant-lid tectonic fork that can switch on a threshold, and a core-flux-driven dynamo that can weaken/shut off with seeded reversals. The carbonate–silicate thermostat is now causally tied to exposed silicate area, temperature, and runoff and can saturate or stall, so the load-bearing climate feedback can genuinely fail (Venus/snowball/stagnant-lid extremes are reachable). The aggregate granularity and equal-area cell grid (each cell = surface area / cell count) are stated up front, and sediment and solvent are declared conservative reservoirs. All five P1 concerns from iteration 1 are resolved. The remaining items are P2/P3 refinements that do not block the run but should be tightened before or during implementation.

## Status of prior findings

- **AG-1 (heat budget) — Resolved.** Section 5.1 maintains an internal heat budget (initial heat + radiogenic − surface loss) with mantle temperature as an evolving state variable.
- **AG-2 (radiogenic decay) — Resolved.** U-238, U-235, Th-232, K-40 now decay at real half-lives, so heat production declines over deep time as a reproducible curve.
- **AG-3 (tectonic regime) — Resolved.** Explicit MOBILE-LID vs STAGNANT-LID selection from interior state, with threshold-driven switching.
- **AG-4 (thermostat tied to land/weathering) — Resolved.** Carbonate–silicate consumption now scales with weathering rate, exposed silicate area, temperature, and runoff, and can saturate (supply-limited) or stall (cold/dry).
- **AG-5 (conservation of volatiles/sediment) — Partially resolved.** Sediment ("rock+sediment mass conserved") and solvent (mass conserved, space exchange only via escape/outgassing) are now closed. Atmospheric volatiles (CO2/N2/etc.) are still not stated as a closed budget with named crustal/mantle sinks and outgassing sources — see AG2-1.
- **AG-6 (dynamo from core state) — Resolved.** Field strength derives from core heat flux, can shut off as the core cools, and reversals are seeded/stochastic.
- **AG-7 (minerals per cell) — Resolved.** Per-cell availability tracked by broad classes (silicates, carbonates, metals/ores, evaporites), seeded and modified by igneous/sedimentary processes.

## Findings (remaining / new)

### AG2-1 (P2): Atmospheric/CO2 volatile budget not stated as a closed reservoir loop
**Issue.** Sediment and solvent are explicitly conservative, but the volatile (especially carbon/CO2) budget is not. Section 5.3 has weathering *consuming* atmospheric CO2 and Section 5.1 has outgassing *producing* volatiles, but nothing states that consumed CO2 lands in a named carbonate/crustal/mantle reservoir, that subduction (mobile-lid) returns it to the mantle for re-outgassing, or that the loop is mass-closed.
**Why it matters.** The carbonate–silicate thermostat is only a thermostat if carbon is conserved across atmosphere ↔ carbonate-rock ↔ mantle. Without a closed loop, a long deterministic run will silently drift (CO2 created or destroyed), which is exactly the kind of nondeterministic-looking artifact a TRUE RUN must avoid, and it breaks the stagnant-lid "no return path → CO2 sink → cold trap" extreme.
**Fix (per-cell/area).** Add a conserved carbon (and N) reservoir set: atmospheric stock, per-cell carbonate-sediment stock, and a mantle/deep stock. Weathering moves area-scaled carbon atmosphere→cell-carbonate; outgassing moves mantle→atmosphere; in mobile-lid, subduction at consuming margins moves cell-carbonate→mantle; in stagnant-lid, that return flux is ~0 (carbon accumulates in crust). Assert total carbon (minus escape) is invariant each step.

### AG2-2 (P2): Surface heat loss not tied to tectonic regime / crustal area
**Issue.** 5.1 says heat budget = sources − "surface heat loss," but surface loss is left unparameterized. In reality mobile-lid loses heat far more efficiently (seafloor creation/subduction) than stagnant-lid (conduction through a thick lid), and this is what makes the regime self-reinforcing and bistable.
**Why it matters.** If surface loss is regime-independent, the mobile/stagnant fork has no thermal consequence and cannot realistically lock in or switch; mantle thermal evolution (and thus outgassing/dynamo over deep time) will be qualitatively wrong.
**Fix (per-cell/area).** Make surface heat flux an area-summed, regime-dependent quantity: mobile-lid loss scales with crust-creation/recycling rate across cells; stagnant-lid loss is conductive through lid thickness. Feed the regime-dependent loss back into the same mantle-temperature state that selects the regime, so the threshold switch in 5.1 is closed-loop.

### AG2-3 (P3): Dynamo on/off not linked to atmospheric escape, despite both being modeled
**Issue.** 5.1 generates a magnetic field from core flux (can shut off); Section 4 tracks thermal/non-thermal escape. The two are not connected, so a dead dynamo has no consequence.
**Why it matters.** Loss of the field is a primary qualitative driver of atmosphere stripping (the textbook Mars-vs-Earth contrast) and a key way a world reaches a thin-atmosphere extreme deterministically. Leaving it decoupled wastes state you already track.
**Fix.** Let the non-thermal (stellar-wind) escape term in Section 4 be modulated by the field strength from 5.1 (field present → escape suppressed; field off → escape enhanced), still conserving the volatile reservoirs of AG2-1.

### AG2-4 (P3): Impacts/LIPs are an extinction trigger only, not geological/volatile agents
**Issue.** Section 7 lists impacts and LIPs as extinction triggers, but they are not represented in Section 5 as geological events that resurface cells, inject volatiles/aerosols, or (for LIPs) deliver a transient outgassing/weathering pulse.
**Why it matters.** LIPs and large impacts are first-order qualitative shapers of crust, volatile budgets, and thermostat excursions; modeling them only as a biology switch loses their geophysical role and a determinism-friendly source of punctuated events.
**Fix (per-cell/area).** Represent large impacts/LIPs as seeded events that act on the cell grid: add to the affected cells' crustal/volcanic stock, pulse the conserved volatile reservoirs (AG2-1), and perturb albedo/weathering for a bounded interval — then let Section 7 read the resulting climate/cell state.

## Cell-grid / aggregation note (iteration 2)

The equal-area cell grid (cell = planet surface area / cell count) and the aggregate stocks-and-fluxes framing are now stated explicitly and are appropriate. Two reinforcements for implementation: (1) state that all conservation assertions (sediment, solvent, and the AG2-1 volatile budget) are checked on the global sum across all cells each step, with a documented numerical tolerance, since per-cell transport will otherwise mask drift; and (2) cell-to-cell crustal/sediment transport should move area-normalized stocks so that conservation is exact regardless of cell count, keeping results deterministic and resolution-robust. None of these block the TRUE RUN.
