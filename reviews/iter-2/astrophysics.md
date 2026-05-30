# Astrophysics Review — Ages (iter-2)

## Summary

The rewrite is a large, genuine improvement and the astrophysics is now correct
and complete enough at the project's qualitative, planetary-scale bar for a true
run. Every iteration-1 finding is materially addressed: insolation is explicitly
stated as a **per-cell, time-varying flux** that *is* the astronomy→climate
handoff (and is named the load-bearing coupling); the habitable zone is
explicitly demoted from a hard gate to a drifting guideline arbitrated by the
thermostat and the world's state; tide-locked worlds are decomposed into
substellar/terminator/antistellar regimes with cross-terminator transport;
stellar activity/XUV is tied to stellar type and age and linked to escape via
the dynamo; eclipses and the diurnal cycle are named as witnessable events;
internal consistency of gravity↔size↔mass↔orbit↔stellar-mass is required as a
hard rule; and tidal heating now has an explicit dissipation pathway into the
interior heat budget. The shared modeling assumptions (aggregate cohorts, the
area-based cell grid, conserved reservoirs with terminal sinks, contingent
feedbacks, reachable extremes, sacred determinism) are all now stated up front
and respected by the astrophysics sections. The remaining items are minor (P2):
two clean-ups left implicit by the prose — non-1:1 spin-orbit resonances, and
the gravity dependence of escape rate — neither of which blocks a true run.

## Status of prior findings

- **AP-1 (per-cell, per-area, time-varying insolation): Resolved.** Lines 72–74
  state insolation as "a per-cell, time-varying insolation flux ... this flux
  *is* the handoff from astronomy to climate," with geometry, axial tilt,
  rotation, and orbit setting day-to-day and seasonal variation per cell.
- **AP-2 (HZ drift coupled to thermostat, not a gate): Resolved.** Lines 76–79
  state the HZ "is not a hard gate," drifts as the star brightens, and that
  habitability is decided by the thermostat and world state, not a binary test;
  runaway/snowball remain reachable (lines 121–124).
- **AP-3 (tide-lock substellar/terminator/antistellar): Partially resolved.**
  Lines 81–86 model the three regimes and cross-terminator transport correctly;
  but non-1:1 spin-orbit resonances (e.g. 3:2 on eccentric orbits, a "slow day"
  rather than a fixed face) are still not mentioned. Downgraded to P2 (AP2-1).
- **AP-4 (activity/XUV scale with type & age, drive escape): Partially
  resolved.** Lines 71–72 scale XUV/activity with stellar type and age and drive
  escape; lines 108–109 tie dynamo loss to accelerated escape. The explicit
  dependence of escape *rate* on planetary gravity/escape velocity is left
  implicit. Downgraded to P2 (AP2-2).
- **AP-5 (eclipses + diurnal cycle): Resolved.** Lines 88–89 name a diurnal
  cycle and eclipses "where orbits and moons allow them" as real, witnessable
  events; the locked-world no-diurnal case is implied by AP-3's regimes.
- **AP-6 (internal consistency of gravity/size/stellar mass/orbit): Resolved.**
  Lines 64–67 require these to be internally consistent — "You cannot
  independently dial settings that contradict one another."
- **AP-7 (tidal heating needs a dissipation pathway): Resolved.** Lines 84–86
  give tidal interaction "a tidal-heating dissipation pathway that delivers heat
  into the interior — a heat source independent of the star and the planet's own
  decay," correctly distinct from insolation and feeding the interior budget.

## Findings

### AP2-1 — Spin-orbit resonances other than 1:1 are not represented
**Severity: P2**
The tide-locking section (lines 81–86) only describes the 1:1 case (fixed
substellar point, permanent day/night). Close-in worlds on eccentric orbits can
settle into higher spin-orbit resonances (e.g. Mercury's 3:2), producing a very
slow but real day rather than a permanently fixed face. **Why it matters for a
true run:** under a binary "locked vs. not" treatment, eccentric close-in worlds
get forced into either a fixed-face climate or a fast diurnal cycle, foreclosing
the slow-day regime and slightly narrowing the reachable outcome distribution —
a soft violation of the "extremes stay reachable" rule, though not blocking.
**Fix (per-cell/group level):** allow the rotation state to be a resonance ratio,
not just 0 (locked) or free. For a p:q resonance, advance the substellar
longitude across cells at the resonance rate so each cell's per-cell insolation
flux cycles on the (long) effective solar day instead of staying steady-state;
the 1:1 fixed-face case is then just the p=q special case already described.

### AP2-2 — Escape rate's dependence on planetary gravity is left implicit
**Severity: P2**
Atmospheric escape is correctly named as the master terminal sink (lines 50–52)
and is driven up by XUV (lines 71–72) and by dynamo loss (lines 108–109).
However, the document never states that escape *rate* also depends on the
planet's own gravity / escape velocity, which itself follows from the mass-and-
radius consistency rule (lines 64–67). **Why it matters for a true run:** with
escape driven only by stellar XUV and the magnetic shield, a low-gravity world
and a high-gravity world at the same orbit and stellar age would lose volatiles
at the same rate, which is physically wrong and weakens the desiccation/
suffocation pathways the outcome distribution depends on (low gravity + high XUV
→ fast loss; high gravity → retention). **Fix (per-cell/area & group level):**
state that the per-area escape flux at the top of the atmosphere scales with
incident XUV *and inversely with the planet's gravity/escape velocity*, so the
same conserved-reservoir loss term is modulated by both the star and the planet's
own internally-consistent gravity, then drawn down from the global volatile/
solvent reservoirs.

## Cell-grid & aggregation note

The astrophysics now reads cleanly against both shared assumptions. Insolation
(AP-1) is explicitly the per-cell, area-based, time-varying flux that hands off
to climate, which is exactly the right primary astronomy→grid coupling. The
remaining per-area energy inputs are consistently framed: tidal heating is an
interior heat source delivered to the heat budget (AP-7), XUV/activity is an
incident flux modulated by the dynamo and feeding the escape terminal sink
(AP-4). The two open P2 items are also naturally per-cell/per-area: AP2-1 is a
per-cell illumination-timing detail (substellar longitude advancing at a
resonance rate), and AP2-2 is a per-area flux at a global reservoir's terminal
sink. Group/aggregate framing is respected — sky phenomena (eclipses, diurnal
cycle, seasons) are environmental inputs consumed by cohorts/civilizations
occupying cell-regions, never by individuals. No astrophysical claim exceeds the
qualitative/planetary accuracy bar or demands engineering-grade precision, and
nothing in the astrophysics threatens determinism.
