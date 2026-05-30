# Astrogeology Review — Iteration 3 (Final Verification)

**Reviewer role:** Senior astrogeologist / planetary geoscientist
**Document reviewed:** REQUIREMENTS.md (v3)
**Prior verdict:** APPROVE with four minor items remaining (AG2-1..AG2-4)
**Verdict:** CHANGES_REQUESTED (one Low-severity consistency finding)

---

## Summary

All four iteration-2 follow-up items are resolved, and resolved well. Carbon (CO2) and
nitrogen are now named as mass-closed reservoir sets split across an atmospheric stock, a
per-cell crustal stock, and a deep mantle stock, with weathering / outgassing / subduction
as the inter-reservoir fluxes and an explicit invariant ("total carbon, minus whatever
leaves through the escape sink, is invariant on the global sum"); the thermostat is
genuinely able to stall, with the stagnant-lid no-return path spelled out (subducted carbon
never returns, carbon piles up in crust, world drifts to a cold trap). Surface/interior heat
loss is now regime-dependent and crustal-area-summed (mobile-lid sheds efficiently via
crust creation/recycling; stagnant-lid conducts through a thick lid) and feeds back into the
mantle temperature that selects the regime, making the tectonic fork explicitly
self-reinforcing and bistable. Dynamo strength now directly modulates the non-thermal,
stellar-wind component of escape, composing with the XUV and gravity terms over the same
conserved reservoirs. Impacts and LIPs are now first-class geological/volatile agents that
resurface cells, pulse the conserved carbon/nitrogen reservoirs, and perturb albedo and
weathering for a bounded interval, with the biological (catastrophe-biased) consequence
strictly downstream of the geophysical change. Both iteration-2 cell-grid reinforcements
(global-sum conservation each step within a documented tolerance; area-normalized transport)
also landed. The shared framing — aggregate granularity, equal-area cell grid, determinism,
qualitative planetary-scale bar, reachable extremes, terminal sinks, contingent/failable
feedbacks — is intact throughout. One minor internal inconsistency remains: the interior
heat-budget enumeration omits tidal heating, which the document elsewhere asserts as an
independent interior heat source. Nothing else regressed.

## Status of prior items

- **AG2-1 (close carbon/CO2 volatile budget as a reservoir loop) — Resolved.**
  Conservation section (carbon and nitrogen as named, mass-closed reservoir sets across
  atmosphere / per-cell crust / deep mantle) plus the Geology section's full loop
  (weathering atmosphere→cell-carbonate, outgassing mantle→atmosphere, subduction
  cell-carbonate→mantle only on mobile-lid, ~0 return on stagnant-lid) with the explicit
  global-sum invariant. Thermostat stall and the stagnant-lid cold-trap extreme are stated.
- **AG2-2 (tie surface heat loss to tectonic regime / crustal area) — Resolved.**
  Heat-loss rate is "set by the tectonic regime and summed over crustal area," with
  mobile-lid scaling on crust creation/recycling and stagnant-lid on conduction through a
  thick lid, and the regime-dependent loss feeds back into the mantle temperature that
  selects the regime (self-reinforcing, bistable). Closed-loop as requested.
- **AG2-3 (link dynamo on/off to atmospheric escape) — Resolved.**
  Field strength "directly modulates the non-thermal, stellar-wind component of atmospheric
  escape" (present → suppressed; off → enhanced), the Mars-vs-Earth contrast, composing with
  gravity and XUV over the shared conserved volatile/solvent reservoirs.
- **AG2-4 (impacts/LIPs as geological/volatile agents) — Resolved.**
  Impacts/LIPs are seeded deterministic events on the cell grid that resurface affected
  cells, pulse the conserved carbon/nitrogen reservoirs (LIP = transient outgassing surge
  then enhanced-weathering rebound), and perturb albedo/weathering for a bounded interval;
  catastrophe-biased selection follows only after the grid and volatile budget have shifted.

## Remaining findings

### AG3-1 (Low): Interior heat-budget enumeration omits the tidal-heating source it names elsewhere
**Issue.** The interior section defines the master heat budget as "radiogenic decay plus
primordial heat, minus surface heat loss." The star section separately asserts that tidal
interaction "feeds a tidal-heating dissipation pathway that delivers heat into the
interior — a heat source independent of the star and the planet's own decay." The budget
enumeration therefore omits a heat source the document explicitly claims is delivered into
the interior.
**Why it matters.** For close-in / high-resonance worlds (the Io-like regime the
spin-orbit continuum is meant to keep reachable) tidal heating can dominate the interior
energy balance and is exactly what would keep tectonics, outgassing, and the dynamo alive
after radiogenic decay has waned. As written, a literal reader of the budget line could
treat that pathway as not entering the mantle-temperature state that drives tectonics and
the dynamo. This is a wording/consistency gap, not a missing mechanism, and stays within
the qualitative bar.
**Fix.** Add tidal heating as a term in the interior heat-budget enumeration (e.g.
"radiogenic decay plus primordial heat plus tidal heating where applicable, minus surface
heat loss"), so the budget that drives the mantle-temperature state matches the source the
star section already declares.

## Cell-grid / aggregation note (iteration 3)

The two iteration-2 reinforcements are now in the text: conservation is asserted on the
global sum across all cells each step within a documented tolerance, and cell-to-cell
transport moves area-normalized stocks so the balance holds regardless of cell count. The
equal-area cell grid (cell = surface area / cell count) and the aggregate stocks-and-fluxes
framing remain consistent across the climate, geology, and life sections. No regressions.
