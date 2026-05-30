# Astrophysics Review — Ages (iter-5, final verification)

## Summary

This pass verifies that the three iter-4 astrophysics→biology coupling gaps were
genuinely closed by the edits and that no astrophysics regression was introduced.
All three are resolved with the exact upstream→downstream wiring the fixes called
for, and — critically — each consumes the *same* once-derived quantity rather than
introducing a parallel value. Gravity is derived once from the mass-radius rule
(line 74) and is now explicitly read by escape, the interior, and biology, with the
text repeatedly naming it "the single mass-radius value used for escape and the
interior, now read by biology too" (lines 306, 333–336), so the one-value invariant
is stated, not merely implied. The per-cell time-varying insolation flux remains the
named astronomy→climate handoff (line 88) and is now also the explicit driver of
photoautotrophic GPP — "the same per-cell, time-varying insolation flux that climate
consumes" (lines 255–256) — carrying the diurnal/seasonal/effective-solar-day
structure into biology, while a newly derived stellar effective temperature /
spectral band (lines 76–79) gates whether photoautotrophy is on a cell's menu at all
(line 258). The XUV/activity term that drives escape is now "read a second time"
(line 169) to produce a per-cell surface radiation dose from XUV + dynamo field +
atmospheric column (lines 165–174), and that dose is folded into the per-cell
viability window and abiogenesis precondition (lines 241–244). The astronomy→climate
→biology chain is coherent end to end, gravity/insolation/spectral-band/XUV are each
computed once and consumed consistently downstream, and no previously resolved
in-domain item regressed. Zero remaining findings.

## Status of prior findings

- **AP4-1 — insolation→photoautotrophic GPP + stellar spectral quality:** **Resolved.**
  GPP photoautotrophy is now driven by the same per-cell insolation flux climate
  consumes (255–256) and gated by the derived effective-temperature/spectral band
  (76–79, 258); the energy path from star to food-web base is wired, not implied.
- **AP4-2 — gravity consumed by biology (one value everywhere):** **Resolved.**
  The single mass-radius gravity now bounds body size (333–336) and modulates the
  complexity-transition energy cost (305–307), explicitly the same value used for
  escape and interior — no separate biology gravity.
- **AP4-3 — per-cell surface radiation dose gating life:** **Resolved.**
  XUV + dynamo field + per-cell atmospheric column compose into a per-cell surface
  radiation dose (165–174), delivered to biology as a habitability/biochemistry gate
  in the recorded viability window and read by abiogenesis and persistence (241–244).

## Remaining findings

None.

## Cell-grid, aggregation & determinism note

The three fixes hold the shared framing. Photoautotrophic GPP keyed to per-cell
insolation and the per-cell surface radiation dose are both per-cell fields derived
from per-cell stocks (insolation, atmospheric column) plus global stellar/dynamo
scalars; gravity is a single global scalar applied to per-cell biology trait-
frequencies. The spectral band is a derived stellar property consistent with the
"internally consistent initial conditions" rule. No formulas, no per-individual
state, no new randomness — every coupling is a deterministic function of existing
state, so determinism is untouched. No regression in the insolation handoff,
HZ-as-guideline, spin-orbit resonance continuum, gravity-modulated escape, dynamo→
stellar-wind escape, tidal-heating pathway, or eclipses/diurnal cycle.
