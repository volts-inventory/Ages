# Astrogeology Review — Iteration 4 (Cross-System Coupling)

**Reviewer role:** Senior astrogeologist / planetary geoscientist
**Document reviewed:** REQUIREMENTS.md (v4)
**Focus:** Cross-system coupling — does the geological layer connect cleanly up to
astrophysics/interior and down to climate/biology/populations, with no broken or missing
handoffs?
**Prior reviews:** reviews/iter-2/astrogeology.md, reviews/iter-3/astrogeology.md
**Verdict:** CHANGES_REQUESTED

---

## Summary

On geoscience correctness the document remains sound, and the iteration-3 wording gap is
fixed: the interior heat budget now explicitly reads "radiogenic decay plus primordial heat
plus any tidal heating, minus surface heat loss" (line 113), so the budget that drives
mantle temperature, tectonics, and the dynamo matches the tidal-heating source the star
section declares. Viewed as a *coupled* system, the vertical chain from astrophysics →
interior → tectonics → volcanism/outgassing → atmosphere/greenhouse → climate thermostat is
present, mass-closed, contingent, and conserved on the global sum; the dynamo→escape,
gravity-consistency, solvent-habitability, and impact/LIP→mortality-field handoffs are all
wired. The one structurally broken handoff is **geology → biology's nutrient budget**. The
framing (line 40) explicitly promises "nutrients" as a cell-to-cell flux, and the task's
full-sim intent is that geology feeds the air and the *nutrient* supply life draws on — but
no section ever produces, transports, or consumes a nutrient: per-cell minerals/resources
are described only as something a future biosphere "can reach" (scenery/technology), GPP is
set purely by available *energy source* with no nutrient-limitation term, erosion/sediment
transport moves rock and carbonate but not nutrients, and nitrogen is tracked only as a
climate-active volatile, never as the biological element it also is. So a downstream system
(biology) silently needs a geological output (per-cell nutrient availability and its
delivery) that the doc never produces, while the framing advertises the very flux that goes
unfulfilled. That is a genuine missing coupling, not a nitpick.

## Cross-system coupling

- **Interior heat budget → tectonic regime → volcanism/outgassing → atmosphere & volatile
  reservoirs — Present.** Lines 112-124 make the heat budget (now incl. tidal) the master
  driver of tectonics/volcanism/outgassing; outgassing moves carbon mantle→atmosphere
  (178-179), and the greenhouse runs on that atmospheric stock (148-151). Geology sets the
  air.
- **Carbonate–silicate thermostat geology↔climate, contingent, shared conserved reservoirs
  — Present.** Thermostat runs on the mass-closed carbon loop, can stall on stagnant-lid
  (no subduction return → cold trap), invariant on the global sum (148-159, 175-182). Same
  reservoirs as geology; conserved.
- **Per-cell minerals/elements → biology nutrient budget (GPP) and technology — Partial /
  Missing.** Technology side is covered ("a future biosphere or civilization can reach,"
  171-173). The biology-as-nutrient side is absent: GPP (216-225) has no nutrient term, so
  geology feeds biology only scenery, not the nutrient budget. See AG4-1.
- **Solvent/water cycle as geological agent → per-cell solvent state biochemistry is gated
  against — Present.** Solvent moves heat/stores volatiles and its per-cell liquid state is
  produced by climate (144-151); biochemistry viability is gated on the fraction of cells
  where the solvent is actually liquid (206-213). Coupling closed.
- **Erosion/weathering/sediment as conservative per-cell transport that also moves nutrients
  — Partial.** Transport is conservative and per-cell and drives the weathering side of the
  thermostat (166-169), but it carries rock/carbonate only; it is never the vehicle that
  delivers nutrients into cells where life uses them. See AG4-1 / AG4-2.
- **Dynamo/magnetic field → atmospheric escape — Present.** Field strength directly
  modulates the non-thermal stellar-wind escape term, composing with XUV and gravity over
  the shared reservoirs (135-140).
- **Impacts/LIPs as geological+volatile agents → biology mortality field — Present.** LIPs
  /impacts resurface cells, pulse the conserved carbon/N reservoirs, perturb albedo/
  weathering; only then does the per-cell mortality field read the resulting state
  (184-193, 241-249).
- **Gravity consistency (geology = astrophysics = biology) — Present.** Gravity is derived
  once from mass-and-radius (72-73, 81-82) and used by escape; geology never re-derives a
  conflicting value. One consistent value.
- **No geological assertion without upstream driver / no downstream silent dependency —
  Partial.** Upstream drivers are all present. The one silent downstream dependency is the
  nutrient flux promised in the framing but never produced (AG4-1).

## Findings

### AG4-1 (P1): Geology→biology nutrient handoff is missing; GPP draws no geological nutrient
**Issue.** The framing names "nutrients" as a first-class cell-to-cell flux (line 40), but
no system produces or consumes them. Per-cell minerals/resources (171-173) are framed only
as reachable wealth for a "future biosphere or civilization" — scenery and a technology
input, not a biological input. GPP density (216-225) is set entirely by the dominant
*available energy source* (photo-/chemo-autotrophy, thermosynthesis, radiolysis) with no
nutrient-limitation term. Nitrogen, the one biolimiting element actually tracked, lives only
as a climate-active volatile reservoir (50-51, 175, 187) and is never handed to biology as a
nutrient.
**Why it matters for a true run.** In a real full-planet sim, primary production is
co-limited by energy *and* by the supply of nutrient elements (N, P, key metals) that
geology liberates by weathering and redistributes by sediment transport. With GPP gated by
energy alone, geology cannot regulate the biosphere's productivity, nutrient-poor vs
nutrient-rich worlds collapse to the same biomass given equal light/redox, and the carbon
the biosphere fixes is decoupled from the elements it needs — exactly the kind of "geology
is only scenery" decoupling this pass is meant to catch. It also wastes the per-cell mineral
state and the nitrogen reservoir the doc already maintains, and leaves the advertised
nutrient flux (line 40) unbacked.
**Fix (upstream→downstream link).** State that geology maintains a **per-cell available-
nutrient stock** (at least the limiting element set, e.g. N and P, drawn from the per-cell
mineral/element inventory and from the named nitrogen reservoir) and that this stock
**co-limits per-cell GPP alongside the energy source** (production = min/saturating function
of available energy *and* available nutrient). Link it explicitly:
weathering/outgassing/mineral inventory (geology) → per-cell available-nutrient stock →
GPP (biology) → uptake draws the stock down, returned on death/recycling. This closes
geology→biology's nutrient budget and gives line 40's "nutrients" flux a real producer and
consumer.

### AG4-2 (P2): Conservative sediment transport doesn't carry the biological nutrient it should
**Issue.** Erosion/weathering/sediment transport is correctly conservative and per-cell
(166-169), but it moves only the rock/carbonate budget. Once AG4-1 introduces a per-cell
nutrient stock, the doc still needs to say that the *same* conservative transport relocates
nutrients between cells — otherwise nutrients would be produced in place with no spatial
redistribution, and the framing's claim that nutrients are a cell-to-cell flux (line 40)
stays only half-true.
**Why it matters for a true run.** Nutrient delivery is spatial: weathering on uplands,
deposition (and elevated productivity) downstream/coastal. Without conservative nutrient
transport, the geology→biology coupling can't reproduce the basic pattern that life
concentrates where geology delivers nutrients, and a deterministic long run risks
non-conservative nutrient bookkeeping.
**Fix (upstream→downstream link).** Extend the existing conservative per-cell sediment/
erosion transport to carry the per-cell available-nutrient stock as an area-normalized
cell-to-cell flux, conserved on the global sum (minus proper sinks, e.g. burial), so
weathering→transport→deposition delivers nutrients into the cells where GPP (biology) draws
on them.

## Cell-grid / aggregation note (iteration 4)

The proposed fixes stay inside the established framing: a per-cell available-nutrient stock
is an area-based stock like the per-cell carbon/mineral stocks already specified, its
transport is an area-normalized cell-to-cell flux like sediment, and its conservation is
checked on the global sum each step within the documented tolerance. No new resolution,
formula precision, or per-individual bookkeeping is required — this is qualitative,
planetary-scale, and determinism-preserving. The species↔planet chain otherwise checks out
from the geology end: per-cell chemistry (carbon/nitrogen reservoirs), solvent liquidity,
and the surface/volatile state a chemistry is gated against are all produced by the stated
geology and climate; the single gap is the nutrient input to production.
