# Physical-half coupling-completeness audit — round 3

**Bottom line: 8 NEW coupling gaps found — 4 SERIOUS, 4 MINOR.** (Deduped against the nine known gaps; all live in the six physical-half sections. Two near-misses are noted under "Checked and OK" with the line that cleared them.)

Scope of rubric: REACT (B should respond to A, never wired), FEEDBACK (B shaped by A but never feeds back to A — especially missing *upstream* feedback), MECHANISM (a named regulator/buffer whose actual mechanism is never stated). Severity SERIOUS = breaks a required outcome or a first-order planetary behavior; MINOR = realism polish.

---

## The star and the world's place around it (~265–318)

### G1. Orbital/obliquity variation (Milankovitch-like) never drives climate cycles — SERIOUS
- **Kind:** REACT (climate should respond to slowly-varying orbital geometry; it never does).
- **Lines:** 286–287 ("Geometry, axial tilt, rotation, and orbit determine how much energy each cell receives and how it varies through the day and the year"); the seed draws eccentricity (55, 60) but nothing varies it.
- **What's missing:** Insolation is computed from tilt/orbit/geometry, but those orbital elements are fixed once-per-run. A real planet's obliquity and eccentricity oscillate on long cycles, pacing glacial/interglacial swings, and on close-in worlds eccentricity is precisely what sets tidal heating (323). The doc states the *instantaneous* diurnal/seasonal pattern but never a slow secular variation of the orbital elements themselves, so deep-time climate has no internal pacemaker beyond the carbon loop and the monotonically brightening star. Snowball/deglaciation cycling — a required extreme (367, 1167) — on Earth is paced by exactly this. NEW facet relative to known gap #1/#2 (those are about energy balance and ice-albedo; this is about the *forcing oscillation* that drives the balance through its tipping bands).

### G2. Tidal heating's driver (eccentricity/spin state) never decays or feeds back — MINOR
- **Kind:** FEEDBACK (tidal dissipation is asserted as a heat source but its back-reaction on the orbit it draws from is absent).
- **Lines:** 304–306 ("Tidal interaction also feeds a tidal-heating dissipation pathway that delivers heat into the interior"); 322–324 (tidal heating sustains the interior engine "long after radiogenic heat wanes").
- **What's missing:** Tidal heating is sourced from orbital/rotational energy — it damps eccentricity and drives spin toward resonance over time. The doc treats it as an open-ended heat source with no statement that the eccentricity/resonance feeding it evolves (decays) as a consequence. On the "Io-like worlds long after radiogenic heat wanes" case this matters: the heat tap should run down as the orbit circularizes unless a third body pumps it. As written it can be an effectively free, non-depleting energy injection into the alive-window budget (252–253), which the conservation ethos (247) otherwise forbids. MINOR because it is a realism/conservation-tidiness issue rather than a required outcome.

## The interior and deep time (~319–350)

### G3. Interior↔surface coupling is one-way down: surface state never feeds the tectonic regime — SERIOUS
- **Kind:** FEEDBACK (missing UPSTREAM feedback — surface should feed the interior, not only the reverse).
- **Lines:** 321–333. The heat budget and tectonic regime drive the surface ("master driver of tectonics, volcanism, outgassing"), and the regime's heat-loss feeds back into mantle temperature (330–331) — but only *interior-internal*. Nothing from the surface enters.
- **What's missing:** On a real planet the surface modulates the interior strongly and is part of what selects/maintains the tectonic fork: surface water lubricates subduction and is widely thought necessary to initiate/sustain mobile-lid plate tectonics; sediment loading and a present ocean alter the very regime the doc calls bistable (330–333). The doc has the dynamo and tectonics respond to interior cooling, and even closes an interior-internal loop, but the solvent/ocean — a conserved reservoir the world can lose (199, 381) — never feeds back to whether the world *stays* mobile-lid. So a world that dries out should be able to lose its plate tectonics; here the tectonic regime cannot hear that the ocean is gone. This breaks a first-order coupling and interacts with the required stagnant-lid extreme (1169).

### G4. Dynamo loss feeds back only into escape/radiation, not into the volatile-loss → composition loop — MINOR
- **Kind:** FEEDBACK (the dynamo→escape link is one-shot; the loop back to atmospheric column/pressure that re-modulates escape is never closed).
- **Lines:** 344–349 (dynamo strength modulates stellar-wind escape) and 370–379 (dynamo + atmospheric column set surface dose). Escape is modulated by XUV, dynamo, gravity (200–202, 281–284).
- **What's missing:** Escape rate depends on the atmospheric column/composition (a thin atmosphere escapes differently than a thick one), and escape in turn thins the column — a genuine runaway/stabilizing loop. The doc lists the *drivers* of escape (XUV, field, gravity) but never states that the **shrinking reservoir feeds back to the escape rate**, so blow-off can't self-accelerate or self-limit as the column changes. This is the loop-closure facet of known gap #7 (pressure never derived) but distinct: here it is the escape *rate's* dependence on the very reservoir it drains. MINOR — affects the rate of approach to the thin-atmosphere extreme rather than its reachability.

## Climate, air, and ocean (~351–383)

### G5. Solvent volume / sea level never changes the land-vs-ocean cell partition — SERIOUS
- **Kind:** FEEDBACK (a conserved stock changes, but the geometry that weathering/albedo/habitat depend on never moves with it).
- **Lines:** 355 ("the solvent moves heat around the grid and stores volatiles"); 366 (runaway "boils the solvent away"); 381–382 (a world "can dry out"); weathering/habitat live on land vs coastal cells (388–393).
- **What's missing:** The solvent is a conserved reservoir that is gained back? no — lost over time and can boil/freeze. On a real planet, changing solvent volume changes *which cells are ocean vs land* — sea level rises and falls, flooding or exposing continental shelf. That land fraction is the lever for silicate weathering (more exposed rock → more drawdown), planetary albedo (ocean vs land/ice), and habitable area. The doc treats the solvent as a heat-mover and volatile store but never as a body whose **volume sets the wet/dry cell fraction**, so neither weathering, albedo, nor habitat responds to the ocean shrinking or growing. This is upstream of the thermostat (357–364) and directly weakens the snowball/runaway boundaries. Distinct from known gaps #2/#3/#9 (ice-albedo, weathering temperature-dependence, life reshaping landscape): this is the *solvent-volume → exposed-land geometry* coupling.

### G6. Ocean has no circulation/overturning of its own — heat-transport mechanism is asserted but not mechanized — MINOR
- **Kind:** MECHANISM (the solvent is named as the heat-mover, but the mechanism that moves the heat is never stated).
- **Lines:** 355 ("the solvent moves heat around the grid"); 302–303 (on a 1:1 world "the atmosphere and solvent attempting to transport heat across" the regimes).
- **What's missing:** The doc asserts the solvent transports heat cell-to-cell but states no mechanism (overturning circulation, density/temperature-driven currents, equator-to-pole gyres) and no dependence of that transport on anything — temperature gradient, rotation rate / Coriolis from the spin state, or the solvent's phase. As written, ocean heat transport is a bare assertion attached to a reservoir. (This compounds known gap #4, which is about the *atmospheric* advection being absent; this one says even the *named* solvent transport is un-mechanized and state-independent. Reported as a NEW facet, not a re-report of #4.) MINOR — realism of heat redistribution, especially for the tide-locked terminator regime.

## Geology and resources (~384–437)

### G7. Volatile/solvent budget has loss sinks but no delivery source — late accretion / cometary gain absent — SERIOUS
- **Kind:** FEEDBACK / source-sink asymmetry (a conserved stock with a terminal sink but no replenishing source).
- **Lines:** 199–202 ("the most important terminal sink is atmospheric escape; volatiles and solvent lost to space do not come back"); 427–432 (impacts/LIPs "pulse the conserved carbon and nitrogen reservoirs" but by **redistributing** crustal/mantle volatiles, not by net delivery from outside).
- **What's missing:** The volatile-and-solvent budget is set once at seeding (55, 60) and thereafter can only leave (escape) or move among internal reservoirs. Real planets *gain* volatiles after formation — late accretion, cometary/asteroidal delivery — which is a primary way a world replenishes water and CO2 and can reset a desiccating trajectory. The impact path is explicitly modeled as resurfacing + reservoir *pulse*, not as exogenous mass injection (430 "pulse the conserved carbon and nitrogen reservoirs"; conservation is global, 415, 423). So the only direction the total budget can move is down. This makes every world's volatile story monotonic-loss by construction and removes a real re-injection source the alive-window budget (252–253) could otherwise draw on. SERIOUS: a one-directional volatile budget biases the outcome census toward dry-out and forecloses recovery trajectories a real ensemble shows.

### G8. Crustal/sediment loading and ocean presence never feed back to volcanism/outgassing or subsidence — MINOR
- **Kind:** FEEDBACK (sediment transport is conservative on the surface but never couples back down into the interior/geology that produced the relief).
- **Lines:** 386–393 (erosion/weathering/sediment as conservative per-cell transport — "material removed from one cell is carried to and deposited in others"); 408–415 (carbon subduction only on mobile-lid).
- **What's missing:** Sediment is moved cell-to-cell and buried, but the **load** of that sediment/water never acts on the interior or surface elevation: no isostatic adjustment, no enhanced subduction or arc volcanism from a loaded margin, no sediment-carbon being the thing subduction returns. Deposition is a pure surface bookkeeping flux with no downward consequence, so the carbon that weathering buries into crustal stock (409–410) and the sediment that buries it (393) are tracked separately rather than the burial *being* the subduction feedstock. MINOR — realism of the geology↔interior handshake; the carbon loop's headline behavior still works without it.

## Life (~438–587)

No NEW gaps beyond the known set. Known gaps #5 (no O2 reservoir/oxygenation), #6 (solvent-vapor greenhouse), #8 (pre-civ biosphere barely shapes atmosphere/climate), and #9 (life doesn't reshape landscape) cover this section's missing upstream feedbacks; I confirmed they are real here and did not find an additional distinct one. See "Checked and OK" for the per-cell nutrient and disease couplings that *are* properly wired.

## Senses and minds (~588–655)

No NEW REACT gap. I checked each modality's "usable signal" against what the physics actually emits (626–642): vision↔insolation+spectral band (632–633), hearing↔pressure/vibration in medium (634–635), chemoreception↔chemical/redox gradients (636), thermoreception↔thermal regime (637), electro/magnetoreception↔dynamo field (638), touch↔contact (638). Every one reads a quantity an upstream engine produces — **no sense reads a variable the physics doesn't emit**, which is the obvious REACT trap and it is avoided. One borderline item (pressure) is noted under "Checked and OK" because it folds into known gap #7. Body/metabolism couplings to environment are all stated (gravity, medium, thermal regime, solvent operating temperature — 604–614).

---

## Checked and OK — couplings verified present (so the reader knows these were examined, not missed)

- **Insolation handoff astronomy→climate and astronomy→GPP** — stated twice and explicitly the same flux (286 "this flux *is* the handoff"; 477–479 photoautotrophy "driven by the same per-cell insolation flux that climate consumes"). Good.
- **Spin-orbit resonance → per-cell insolation cycling** and the 1:1 substellar/terminator/antistellar regimes (294–304). Present and detailed.
- **Escape modulated by XUV × dynamo × gravity** with the gravity term shared across escape/interior/biology (200–202, 281–284, 604) — the multi-consumer coupling is explicit; the *missing* piece is only the back-reaction (G4), not the forward links.
- **Dynamo + atmospheric column → per-cell surface radiation dose → biology habitability gate** (370–379, 461–466). Fully wired both directions of *reading*.
- **Tectonic regime → carbon loop → thermostat → climate**, with stagnant-lid explicitly breaking the return flux (336–342, 357–364, 408–415). The fork is wired into the thermostat as required. (The thermostat's *temperature-dependence* mechanism is the known gap #3, not re-reported here.)
- **Per-cell nutrient stock: geology → co-limits GPP → drawn down by uptake → returned on death/decay → transported by sediment flux** (390–393, 399–406, 483–485). A complete mass-closed source/sink loop — the model the other reservoirs should imitate.
- **Nitrogen loop closes air↔ground fertility** (417–425), and the mobile/stagnant fork governs its recycling — properly bidirectional.
- **Impacts/LIPs → reservoir pulse + albedo/weathering perturbation → catastrophe-biased selection → radiation/rebound** (427–436, 578–586). The downstream chain is well wired (the gap is only that it's redistribution, not delivery — G7).
- **Senses read only emitted physical quantities** (626–642) — no react gap; verified each modality.
- **Pressure consumed by viability and by hearing/medium** (461–462, 634–635) but never *derived* from gas reservoirs × gravity — this is the already-known gap #7, flagged there, not re-reported.
