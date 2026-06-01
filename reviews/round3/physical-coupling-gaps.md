# Physical-half coupling-completeness audit — round 3

**Bottom line: 9 NEW coupling gaps found — 5 SERIOUS, 4 MINOR.** All live in the six physical-half sections; all deduped against the nine known gaps (new facets are flagged as such). A "Checked and OK" list at the end records couplings I verified ARE present so they are not re-flagged.

Rubric: REACT (B should respond to physical state A but is never wired to it), FEEDBACK (B is shaped by A but never feeds back into A where a real planet's would — special attention to missing *upstream* feedback), MECHANISM (a named regulator/buffer/feedback whose actual mechanism is never stated). Severity SERIOUS = breaks a required outcome or first-order planetary behavior; MINOR = realism polish.

---

## The star and the world's place around it (~265–318)

### G1. Orbital elements are fixed for the run — no Milankovitch-like climate pacemaker — SERIOUS
- **Kind:** REACT (climate should respond to slowly varying orbital geometry; it can't, because the geometry never varies).
- **Lines:** 286–287 ("Geometry, axial tilt, rotation, and orbit determine how much energy each cell receives and how it varies through the day and the year"); eccentricity/spacing/tilt are drawn once as primitives (55, 60) and are part of the "once-per-run world description" (268).
- **What's missing:** Insolation is derived from tilt/orbit, but those orbital elements are set at seed time and never said to evolve. A real planet's obliquity, eccentricity, and precession oscillate on long cycles and pace glacial/interglacial swings by walking the climate through its tipping bands. The doc gives the *instantaneous* diurnal/seasonal pattern but no secular variation of the elements, so deep-time climate has no internal oscillatory forcing — only the monotone brightening star and the carbon loop. Snowball glaciations and their deglaciation are a required extreme (367, 1167–1170); on Earth that cycling is paced precisely by orbital variation. Distinct from known gaps #1/#2 (energy balance, ice-albedo): this is the missing *forcing oscillation* that walks the balance across its thresholds.

### G2. Tidal heating never depletes the orbital/spin energy it draws from — MINOR
- **Kind:** FEEDBACK (a heat source asserted with no back-reaction on its reservoir).
- **Lines:** 304–306 ("Tidal interaction also feeds a tidal-heating dissipation pathway that delivers heat into the interior — a heat source independent of the star and the planet's own decay"); 322–324 (tidal heating "can dominate and sustain the engine ... long after radiogenic heat wanes").
- **What's missing:** Tidal dissipation is powered by orbital and rotational energy; physically it damps eccentricity and drives the spin toward resonance, so the tap runs down as the orbit circularizes unless a third body re-pumps it. The doc treats tidal heat as open-ended and "independent of ... decay," with no statement that the eccentricity/resonance feeding it evolves as a consequence. Given the conservation ethos that every world slides toward a dead state via depleting sources (247–253), an effectively non-depleting interior heat tap is an unguarded exception. Also couples to G1 (eccentricity is the shared driver). MINOR: realism/conservation tidiness, not a required-outcome breaker.

---

## The interior and deep time (~319–350)

### G3. Interior↔surface coupling is strictly one-way down — surface state never feeds back into the interior/tectonic regime — SERIOUS
- **Kind:** FEEDBACK (missing upstream feedback from surface to interior).
- **Lines:** 321–333. The interior is the "master driver" of tectonics/volcanism/outgassing/dynamo (325); the only feedback named is internal — regime-dependent heat loss feeding the mantle temperature that selects the regime (329–333). 326–329 makes heat loss depend on tectonic regime and crustal area only.
- **What's missing:** On a real planet the surface conditions help *set* the tectonic regime, not just receive it: surface water/solvent lubricates and hydrates the lithosphere and is widely held to be what enables plate mobility at all; sediment loading and ocean mass bear on subduction; surface temperature affects lithospheric strength. Here the bistable mobile-vs-stagnant fork (330–342) — which gates the entire climate thermostat and resource cycles, and is a required extreme (1168) — is decided purely from below, with no path by which losing the ocean to escape (a stated outcome, 381) or piling up sediment could tip or lock the regime. A first-order planetary coupling (the "water lubricates subduction" link) is absent. Not a facet of any known gap (those concern climate/atmosphere, not the tectonic fork).

### G4. Dynamo decline feeds back only into escape/radiation, not into the heat budget it lives on, and its field is consumed as a per-cell sense without being emitted per cell — MINOR
- **Kind:** REACT (a downstream consumer reading a quantity the producer is not stated to deliver in the form consumed).
- **Lines:** 344–349 (dynamo strength modulates stellar-wind escape; "lives or dies on the same interior heat"); 638 (electroreception/magnetoreception "read the dynamo's field and bio-electric gradients").
- **What's missing:** Two small facets. (a) The dynamo is driven by core convection / heat extraction from the core; its operation removes heat from the core, so it is part of the interior heat budget, yet 321–322's budget lists "radiogenic + primordial + tidal − surface loss" with no dynamo/core term — the dynamo is treated as a pure passenger of mantle cooling. (b) Senses read "the dynamo's field" *per cell* (638), but the dynamo is described only as a global on/strong/weak/off interior product (344–347); the field's per-cell spatial structure (the variation a magnetoreceptive lineage would actually navigate by) is never an emitted per-cell quantity, so the sense consumes a cell-resolved signal the physics doesn't state it produces. MINOR on both counts.

---

## Climate, air, and ocean (~351–383)

### G5. The solvent/ocean has no volume, sea level, or land-vs-ocean cell fraction — so gaining/losing/freezing solvent feeds back into nothing — SERIOUS
- **Kind:** FEEDBACK (missing upstream feedback: solvent budget changes never reshape the surface that drives weathering, albedo, and habitat).
- **Lines:** 355 ("the solvent moves heat around the grid and stores volatiles"); 381 ("A world can dry out..."); 458 (life gated by "fraction of cells where its solvent is actually liquid"); weathering/nutrient flux run on "uplands ... downstream and coastal cells" (391).
- **What's missing:** The solvent is modeled as a heat-mover and volatile store, and its *phase* is read by viability, but its *volume / depth per cell* and the resulting land-vs-ocean partition are never state. On a real planet the solvent budget sets sea level: as solvent is lost to escape (200, 366) or locked into ice in a glaciation, ocean retreats and exposes land, which changes exposed silicate area (hence weathering, hence the thermostat — 358, 389), changes albedo (ocean vs land vs ice), and changes habitable cell count. The doc even leans on "coastal cells" (391) and "fraction of cells where solvent is liquid" (458) as if a coastline exists, but never says the coastline *moves* with the budget. This is a first-order feedback (sea-level → weathering → climate; sea-level → habitat) entirely absent. Distinct from known gap #9 (life reshaping landscape) and #3 (weathering temperature dependence): this is the *solvent budget* reshaping land area.

### G6. Ocean/atmosphere heat transport is asserted but its mechanism (circulation) is never stated, and there is no ocean circulation feedback on climate — SERIOUS
- **Kind:** MECHANISM (a named transport/regulator whose actual mechanism is unstated) with a FEEDBACK facet.
- **Lines:** 355 ("the solvent moves heat around the grid"); 302–303 (on a 1:1 world "the atmosphere and solvent attempting to transport heat across" substellar→antistellar); the climate thermostat (357–364).
- **What's missing:** Heat transport across the grid is named but no mechanism is given for what *drives* the solvent to move heat (no overturning/circulation, no temperature-or-density-gradient-driven flow), and there is no statement that this circulation responds to the climate state it serves. On a 1:1 tide-locked world (a required extreme, 1168) whether the antistellar side freezes out the entire atmosphere/ocean hinges entirely on circulation vigour vs. radiative loss — yet "attempting to transport heat" (302) is asserted with no driver and no feedback (e.g. freeze-out shutting down the very transport that prevents it). Related to known gap #4 (that one is "transport names only ocean, not winds"); this is a NEW facet: even the *named* solvent transport has no stated mechanism or feedback, and the tide-locked-world collapse-of-transport loop is missing.

### G7. The carbon-loop thermostat reacts to the carbon reservoir but its rate dependence on temperature/runoff (the actual regulating mechanism) is only implied — partial overlap with known #3, but a NEW facet on the *failure* side — MINOR
- **Kind:** MECHANISM.
- **Lines:** 357–364. "weathering draws CO2 down, outgassing returns it ... can buffer temperature against the brightening star"; "it can genuinely stall or saturate."
- **What's missing:** Known gap #3 already covers that weathering's temperature/runoff dependence is unstated on the *stabilizing* side. The NEW facet here: the doc asserts the thermostat can "saturate" / be "overwhelmed" (363–365) but never states the mechanism of saturation either — e.g. weathering becoming supply-limited (all exposed silicate consumed) or runoff vanishing when the surface freezes. As written, both the regulating response AND its breakdown are behaviors asserted without the rate law behind them. I flag only the saturation/breakdown facet here since the stabilizing side is gap #3. MINOR (it sharpens an already-known gap rather than opening a wholly new subsystem).

---

## Geology and resources (~384–437)

### G8. No volatile *delivery* source — only escape loss; the volatile budget can shrink but never grow — SERIOUS
- **Kind:** REACT/FEEDBACK (a conserved reservoir with a terminal sink but no replenishing source from the same physical regime).
- **Lines:** 199–204 (escape is "the most important terminal sink"; volatiles "lost to space do not come back"); 427–432 (impacts/LIPs "pulse the conserved carbon and nitrogen reservoirs, injecting or releasing CO2 and aerosols" — but these *redistribute among the world's own named reservoirs*, not deliver new volatiles from space).
- **What's missing:** Real planets gain volatiles, not only lose them: late accretion and cometary/asteroidal delivery add water and volatiles from outside the system, and impacts (modeled here, 427) physically deliver exogenous volatiles, not merely outgas existing ones. The doc has a one-way bleed (escape) with no exogenous source, so over deep time every world's volatile/solvent budget is monotone non-increasing except for internal shuffling. The alive-window budget explicitly counts "impact and LIP outgassing pulses" as re-injection (253) — but outgassing is the planet's *own* mantle carbon, a finite internal store, not a true external source; the budget therefore has no genuine volatile gain term to lean on. This bears directly on the required dried-out / suffocated outcomes vs. the alive-window staying open (252–256). The asymmetry (sink, no source) is a first-order conservation-structure gap. (Known gap #6 concerns solvent vapor as greenhouse; this is about external delivery, a different reservoir question.)

### G9. Escape rate doesn't depend on the size of the reservoir it erodes, and composition never feeds back into escape (no diffusion-limited / blow-off loop) — MINOR
- **Kind:** FEEDBACK (missing loop between atmospheric column/composition and escape).
- **Lines:** 200–202, 281–284, 344–349. Escape is modulated by XUV, dynamo-field, and gravity only. The atmospheric column feeds the *surface radiation dose* (370–378) but not back into the escape rate.
- **What's missing:** On a real planet escape rate depends on the atmosphere itself, not just the external forcing: a thicker column self-shields against XUV-driven loss; loss is species-selective (light gases go first), so composition *and* escape co-evolve as a loop; and as the column thins the dose-driven and thermal regimes change. The doc reads the column for surface dose but never closes the column→escape loop, so escape behaves as an external tap on a reservoir whose own depth/composition doesn't modulate it. Borderline because 281 ("two co-modulators") is explicitly XUV and gravity; I report it because the reservoir-state→escape-rate dependence is a real first-order loop and is simply absent, but mark it MINOR since the headline escape behaviors (Mars-vs-Earth, dry-out) are reachable without it.

---

## Life (~438–587)

### G10. Pre-civilization life takes up and returns nutrient/carbon/nitrogen but is never stated to *net-alter* the atmospheric or redox stocks — partial new facet of known #5/#8, scoped to the redox/respiration channel — MINOR
- **Kind:** FEEDBACK.
- **Lines:** 419–421 (nitrogen "fixed ... by life's uptake" and "returned to the air by ... decay-and-recycling of dead biomass"); 484–485 (nutrient "uptake draws the stock down, and death and recycling return it"). Note these are *balanced* uptake-then-return cycles.
- **What's missing:** Known gaps #5 and #8 already cover the absence of a biogenic O2 reservoir / oxygenation event and biotic carbon drawdown / organic burial. The NEW facet worth recording precisely: every life→chemistry coupling the doc *does* state is a closed uptake-and-return cycle (419–421, 484–485) that returns to the source what it took, so by construction the biosphere is net-neutral on every atmospheric/crustal stock — there is no *net* flux (burial, respiration imbalance, fixation surplus) by which life durably shifts a reservoir. Until civilization "emissions" appear (999), life cannot move the atmosphere's standing composition at all. This is the structural reason #5/#8 hold; I record it as the mechanism, marked MINOR and explicitly as a facet of the known pair rather than a wholly new gap.

---

## Senses and minds (~588–655)

### G11. Body/metabolism reads thermal regime but not the atmospheric/solvent *pressure* the same physics is supposed to emit — REACT gap on the body side — MINOR
- **Kind:** REACT (a stated environmental driver that biology should consume but the body-envelope model omits, while the viability gate consumes it).
- **Lines:** 603–614. Body size scales with gravity (603); locomotion/support/sensing follow the medium's "phase and density" (607–608); metabolic tempo tracks thermal regime and solvent operating temperature (608–610). Pressure is *not* among the body-envelope drivers, though the viability window (462) and fecundity gating (520–521) both read pressure.
- **What's missing:** Pressure is consumed by the viability window and by demography, but the body/metabolism envelope (603–614) — which derives size, plan, tempo, tolerances — reads gravity, medium density, and temperature and is silent on pressure, even though pressure governs gas exchange, respiratory cost, and achievable metabolic rate on a real organism. So body-tempo reacts to temperature but not to the pressure regime the same cells carry. (Known gap #7 is that pressure is consumed but never *derived* from gas reservoirs/gravity; this is a different point: even taking pressure as given, the body model doesn't consume it where metabolism plainly should.) MINOR.

---

## Checked and OK — couplings I verified ARE present (not flagged)

- **Insolation handoff to climate and to photoautotrophic GPP** — explicitly the same per-cell time-varying flux read by both (285–287, 477–479). Wired.
- **XUV + dynamo + column → surface radiation dose → biology viability** — fully stated and read a second time by Life (370–379, 462–466). Wired.
- **Single gravity value → escape, interior, AND biology** — explicitly called out as one value feeding all three (282–284, 559, 603–605). Wired (this is the inverse of a gap — they were careful here).
- **Interior heat → tectonic regime → carbon loop / thermostat / dynamo / escape** — the master-driver chain is stated, including the regime↔mantle-temperature self-reinforcing feedback (325–349, 358–364). The internal feedback exists; the *missing* one (surface→interior) is G3.
- **Carbon and nitrogen mass-closed loops with mobile/stagnant-lid gating** — explicit, with subduction return flux and escape sink (408–425). Reservoir bookkeeping is sound; the gaps are net-flux (G10) and delivery (G8), not the loop structure.
- **Nutrient stock co-limiting GPP, transported by sediment flux, returned on death** — stated (399–406, 484–485). Wired.
- **Impacts/LIPs → carbon/nitrogen pulse + albedo/weathering perturbation → catastrophe-biased selection** — the physics-before-biology ordering is explicit (427–436). Wired (the delivery-vs-redistribution distinction is the G8 caveat).
- **Metabolic tempo ← thermal regime + solvent operating temperature; size ← gravity; medium → locomotion/senses** — stated (603–614). Wired except the pressure omission (G11).
- **Sense modalities each keyed to an upstream-emitted signal** — vision↔insolation/spectral band, mechanoreception↔medium pressure/vibration, chemoreception↔gradients, thermoreception↔thermal regime (628–642). Wired, except the per-cell field-structure caveat for magnetoreception (G4b).
