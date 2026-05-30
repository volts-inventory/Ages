# Astrophysics Review — Ages (iter-3, final verification)

## Summary

This is a final verification pass against the two minor P2 items left open in
iter-2, plus a full re-scan for regressions. Both P2 items are cleanly resolved
in the polished doc, and they were fixed exactly as prescribed rather than
papered over: rotation is now framed as a continuous **spin-orbit resonance
ratio** with 1:1 tide-lock and fast rotation as the two limits and the 3:2
slow-day case explicitly reachable (lines 93–103), and atmospheric escape now
explicitly depends on the planet's own **gravity / escape velocity** alongside
stellar XUV and the dynamo, stated consistently in all three places escape is
discussed (lines 54–56, 79–83, 133–138). The per-cell, time-varying insolation
flux remains the named astronomy→climate handoff (lines 83–86), the
gravity↔size↔mass↔stellar-mass internal-consistency rule still holds and is now
load-bearing for the escape term (lines 71–75, 81–82), and the new prose is
internally consistent with the conservation, cell-grid, contingency, and
determinism framing. No regressions or newly introduced astrophysical
inconsistencies were found. The astrophysics is fully ready at the project's
qualitative, planetary-scale bar.

## Status of prior P2 items

- **AP2-1 (non-1:1 spin-orbit resonances): Resolved.** Lines 93–103 replace the
  binary "locked or free" treatment with a spin-orbit **resonance ratio**: the
  1:1 tide-locked world is the infinite-day limit, a fast rotator is the
  opposite limit, and an eccentric close-in world can settle into a **higher
  resonance (such as 3:2), giving it a slow but genuine day.** The fix mechanism
  matches the iter-2 prescription exactly — "the substellar point migrates
  across the grid at the resonance rate, so each cell's insolation flux cycles on
  a long **effective solar day** instead of sitting at a fixed steady state."
  The fixed-face 1:1 substellar/terminator/antistellar regimes and
  cross-terminator transport are retained as the p=q special case (lines 99–102),
  and the doc explicitly notes that keeping "the whole resonance continuum
  reachable keeps the slow-day climates it permits inside the outcome
  distribution" (lines 102–103), satisfying the extremes-reachable rule.

- **AP2-2 (escape's dependence on planetary gravity): Resolved.** The gravity /
  escape-velocity dependence is now stated explicitly and consistently in three
  places: the conservation section (lines 54–56: escape "modulated by the star
  (XUV), by the magnetic dynamo, and by the planet's own gravity … a strong
  field and high gravity suppress it"); the star section (lines 79–83: "the
  escape flux rises with incident XUV but falls with the planet's own gravity
  (escape velocity), which itself follows from the mass-and-radius consistency
  rule," with the low-gravity-desiccates / high-gravity-retains contrast spelled
  out); and the dynamo section (lines 133–138: the stellar-wind term "composing
  with the gravity and XUV terms that draw on the same conserved volatile and
  solvent reservoirs"). This is the exact iter-2 fix — escape is now co-modulated
  by star, dynamo, and the planet's own internally-consistent gravity, drawn from
  the global volatile/solvent reservoirs.

## Remaining findings

None. No P0/P1/P2 issues remain in the astrophysics domain.

## Regression scan (full doc)

- **Insolation handoff (unchanged, intact):** the per-cell, time-varying
  insolation flux is still named as the astronomy→climate handoff (lines 83–86)
  and consumed as such by the climate section (lines 142–144). The new resonance
  prose reinforces it rather than competing with it — non-1:1 worlds modulate the
  same per-cell flux over the effective solar day.
- **Internal consistency (unchanged, strengthened):** the
  gravity-from-mass-and-size and luminosity/lifetime/activity-from-stellar-mass
  rules (lines 71–75) are unchanged and now actively load-bearing for the escape
  term, which improves rather than weakens coherence.
- **Tidal heating, eclipses, diurnal cycle, HZ-as-guideline:** all prior
  Resolved items remain intact (tidal-heating dissipation pathway lines 103–105;
  diurnal cycle and eclipses lines 107–108; HZ-not-a-gate lines 88–91). No
  Resolved item regressed.
- **Cell-grid & aggregation:** new prose stays per-cell/per-area (substellar
  longitude advancing across the grid; escape as a per-area top-of-atmosphere
  flux on global reservoirs) and group-level (sky phenomena are environmental
  inputs, never per-individual). Determinism is untouched — the resonance ratio
  and the gravity-modulated escape term are both deterministic functions of the
  internally-consistent initial conditions.
- **Accuracy bar:** no claim exceeds the qualitative planetary-scale bar; no
  formulas, code, or engineering precision were introduced.
