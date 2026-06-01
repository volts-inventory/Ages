# Ages — Engine Dependency Diagram

One-page view of the twelve engines in canonical per-tick evaluation order, the single
quantity each engine **owns** and hands downstream, the **feedback loops** (back-edges),
and the **four cross-cutting disciplines** that bind every engine. Derived strictly from
`REQUIREMENTS.md`. Read top-to-bottom; arrows carry the produced quantity.

## Forward flow (canonical order)

```
                         ┌──────────────────────────────────────────────┐
                         │  CROSS-CUTTING (apply to every engine below): │
                         │  aggregate · cell-grid · conservation ·       │
                         │  determinism + epoch-stepping                 │
                         └──────────────────────────────────────────────┘

   (1) STAR
     │  ─[ per-cell time-varying INSOLATION FLUX · spectral band/eff.temp ·
     │      XUV/activity · spin-orbit resonance · ORBITAL PACEMAKER (slow-varying
     │      obliquity/eccentricity/precession) · sky phenomena ]→
     ▼
   (2) INTERIOR & HEAT BUDGET
     │  ─[ HEAT BUDGET (radiogenic+primordial+tidal − DYNAMO core-heat − loss) ·
     │      TECTONIC REGIME (mobile/stagnant) · DYNAMO per-cell FIELD · differentiation ]→
     ▼
   (3) CLIMATE, AIR & OCEAN
     │  ─[ per-cell SURFACE TEMPERATURE (energy balance) · ALBEDO · greenhouse+vapor ·
     │      per-cell PRESSURE · SEA LEVEL / land-ocean partition · biogenic O2 · circulation ·
     │      per-cell SURFACE RADIATION DOSE (owned here) · ATMOSPHERIC ESCAPE flux ]→
     ▼
   (4) GEOLOGY & RESOURCES
     │  ─[ per-cell AVAILABLE-NUTRIENT STOCK · MINERALS/RESOURCES · VOLATILE
     │      RESERVOIRS (mass-closed C/N/O2 loop · escape sink + exogenous delivery) ·
     │      sediment transport · impacts/LIPs (deliver exogenous volatiles) ]→
     ▼
   (5) LIFE
     │  ─[ per-cell GPP density · biotic CARBON BURIAL + free-O2 production (net fluxes) ·
     │      POPULATION & COHORT RESERVOIR (single owner of all death) · per-cell MORTALITY
     │      FIELD · DISEASE (owned here, computed once) · trait-frequencies ·
     │      BODY-SIZE/TEMPO envelope (reads pressure+O2) · focal lineage ]→
     ▼
   (6) SENSES & MINDS
     │  ─[ SENSE MODALITIES · MANIPULATOR CAPABILITY (cohort trait, may be absent) ·
     │      MIND TYPE (solitary/hive/diffuse) ]→
     ▼
   (7) THE SCIENCE
     │  ─[ OBSERVATION CHANNELS (lossy perceptual gate) · per-cell KNOWLEDGE GRAPH
     │      (hypothesis nodes + dependency edges) · published derived channels ]→
     ▼
   (8) BELIEF & CULTURE
     │  ─[ WORLDVIEW prior (+ entertainment FLOOR) · RELIGION · DOGMATISM ·
     │      cultural/belief DISTANCE ]→
     ▼
   (9) CIVILIZATIONS
     │  ─[ per-cell INFLUENCE/CONTROL STOCK (surplus-driven expansion) · institutions/
     │      cohesion/complexity · trade-or-war + realized TRADE FLUX (resources+knowledge) ·
     │      SOCIAL MORTALITY terms · collapse (incl. RESOURCE-EXHAUSTION pressure) · succession ·
     │      supplies density/contact inputs to Life disease ]→
     ▼
  (10) TECHNOLOGY (Tools)
     │  ─[ CAPABILITIES (graph-node × manipulator × resources) · experiments (small conserved
     │      physical perturbation) · KNOWLEDGE→SURVIVAL (carrying-cap up / mortality down /
     │      hazard mitigated) · back-action: resource draw-down · emissions · land-use
     │      (biomass+albedo, lineage extinction/domestication) ]→
     ▼
  (11) KNOWLEDGE / INHERITANCE
     │  ─[ INHERITANCE DEPOSIT (fossilized knowledge stock) · MYTH/folklore ·
     │      three-way survive/corrupt/mythologize partition ]→
     ▼
  (12) THE RECORD
        ─[ canonical RECORD of every stock & flux; tellings are views only ]

   ── every engine (1–12) also writes →→ THE RECORD each committed step ──
```

## Feedback / back-edges (the loops, not the forward chain)

```
  Geology ↔ Climate          CLIMATE THERMOSTAT: weathering draws CO2 down (Geol),
                             outgassing returns it (Geol); thermostat buffers temp
                             (Clim). Silicate-weathering rate RISES with temp & runoff
                             (the negative feedback) and STALLS supply-/runoff-limited.
                             Stagnant-lid → carbon loop runs down → thermostat
                             fails. (carbonate–silicate loop)

  Star → Climate             ORBITAL PACEMAKER: obliquity/eccentricity/precession vary
   (Milankovitch)            slowly & deterministically (seeded) → re-parcel per-cell
                             insolation → walk the energy balance through glacial /
                             interglacial tipping bands. Tidal heating DEPLETES its
                             orbital/spin energy (eccentricity damps, spin → resonance).

  Climate → Climate          ICE-ALBEDO: freeze → higher albedo → more cooling → snowball
   (intra-engine loops)      (warming/deglaciation converse). VAPOR greenhouse amplifies
                             warming → runaway. CIRCULATION driven by temp gradient
                             (winds + currents); on a tide-locked world strong cooling can
                             COLLAPSE the transport staving off antistellar freeze-out.

  Climate → Interior         SURFACE → INTERIOR (new back-edge, prev-step read): standing
   (surface lubrication)     ocean / solvent loading hydrates & lubricates the lithosphere
                             → biases MOBILE-lid; losing the solvent to escape pushes toward
                             / locks the STAGNANT-lid regime. (one-way-down no longer)

  Climate ↔ Climate/Geol/Life  SEA LEVEL: solvent budget → sea level → per-cell land-vs-
   (sea level)               ocean partition; gaining/losing/freezing solvent moves the
                             coastline → changes exposed silicate area (→ weathering →
                             thermostat), surface albedo, and habitable-cell count.

  Interior → Climate/Geol    Tectonic regime GATES the thermostat & resource cycles;
                             dynamo + XUV + gravity → atmospheric escape (volatile loss).
                             DYNAMO draws core heat (a term in the interior budget) and
                             emits a PER-CELL field magnetoreception reads. ESCAPE self-
                             shields on column depth & is species-selective (light gases
                             first) → composition ↔ escape co-evolve.

  Geology ↔ Conservation     VOLATILE DELIVERY: a seeded, bounded exogenous source (late
   (delivery vs escape)      accretion / cometary-asteroidal infall, carried by impacts)
                             CREDITS the volatile/solvent budget — the budget can grow as
                             well as bleed. Invariant restated: total − escape + delivery.

  Life → Atmosphere          BIOTIC NET FLUXES (new, not balanced uptake-return): photo-
   (O2 + carbon drawdown)    autotrophy fixes C; a buried FRACTION draws atmospheric CO2
                             down (atm→crustal/organic stock) + biological enhancement of
                             silicate weathering → life shifts climate pre-civ. Net free
                             OXYGEN accumulates once it outpaces its sinks (oxidative
                             weathering / reduced-gas buffer) — OXYGENATION transition →
                             gates aerobic metabolism & larger bodies; a biosignature.
                             Mass-closed, carbon-loop-consistent.

  Life → Geol/Clim           LIFE RESHAPES LANDSCAPE (outside civ land-use): soil formation,
   (landscape)               biogenic albedo, biogenic sediment/reefs, bioturbation → alter
                             weathering & surface (prev-step read; existing transport/albedo).

  Climate → Life             Per-cell radiation dose / viability window sterilizes or
                             gates cells; drift along any axis pushes life out of window.

  Civilizations → Life       SOCIAL DEATH (war, zealotry/persecution, famine, plague)
                             returns as named terms in Life's ONE per-cell mortality
                             field → drains the single POPULATION RESERVOIR. Displacement
                             = conserved cell-to-cell flux. (population→civ→population loop)

  Civilizations → Life       Plague & disaster READ owned quantities, never re-compute:
   (read-only)               plague reads Life's DISEASE; disaster reads Geology's impact/LIP.

  Civilizations → Life       DENSITY/TRADE → DISEASE (new, prev-step read): civ concentrated
   (disease inputs)          density RAISES transmission and long-range trade links OPEN
                             propagation paths. Life still SINGLE OWNER of disease (computes
                             once); civ only supplies the density/contact inputs Life reads
                             — the reverse of the plague-mortality read above.

  Civilizations ↔ Civilizations  TRADE FLUX (new): a trade outcome MOVES per-cell resources
   (trade realized)          (conservative cross-civ transfer, global sum closes) and
                             KNOWLEDGE-graph nodes between the two peoples — realizing the
                             complementarity that motivated it, feeding back into resource /
                             population / knowledge state. War side already closed; trade no
                             longer a dead-end stance record. Expansion influence flux is
                             DRIVEN by surplus behind the frontier, checked by scarcity ahead.

  Technology → Geol/Clim/Life  BACK-ACTION: resource draw-down (depletes minerals/nutrient),
                             emissions (pulse conserved C/N reservoirs, like a LIP), land-use
                             (alters per-cell biomass & albedo, AND drives other lineages
                             locally extinct / domesticates them in Life's trait-frequency
                             biosphere). Experiments leave a small conserved physical
                             perturbation, not epistemics-only. Conserving consumer.

  Technology/Science → Life  KNOWLEDGE → SURVIVAL (new, closes surplus→knowledge loop, prev-
   (knowledge → carrying cap) step read): held capability RAISES per-cell carrying capacity
                             (agriculture/husbandry), LOWERS Life's disease/mortality term
                             (medicine), and MITIGATES a named hazard (defense/engineering).
                             Reshapes Life-owned quantities only; population reservoir stays
                             the single sink. Knowledge no longer only begets knowledge.

  Belief → Civ/Life          BELIEF → BEHAVIOR (new, beyond cultural-distance term): worldview
   (disposition)             carries a cooperation/conflict disposition tilting war-vs-trade
                             bias and a reproductive-strategy push (pronatal/ascetic) into
                             Life's heritable fecundity. Prev-step read; existing terms.

  Civilizations → Civ        RESOURCE EXHAUSTION (new collapse pressure): Tools' draw-down
   (collapse pressure)       debit on per-cell mineral/resource stocks is READ BACK as a named
                             collapse pressure alongside famine/war/stagnation/plague/disaster.

  Knowledge → Belief → Science  CROSS-AGE LOOP on collapse: knowledge fossilizes → MYTH
                             injected into successor's WORLDVIEW trait-frequency (Belief)
                             → worldview is the PRIOR over Science's model space → biases
                             which hypotheses heirs will even entertain.

  Belief ↔ Science           Two-way: Science names worldview as input; Belief names the
                             entertainment FLOOR (dogmatism raises it) it sets. Dogmatism
                             also feeds the ossification/zealotry collapse path in Civ.

  Science → Technology       Knowledge-graph node × manipulator × resources unlocks a
                             capability (read, never chosen) → tools enable experiments
                             → experiments raise anomaly pressure → feeds Science back.
```

## Legend — single owner, no dangling links

| # | Engine | OWNS (sole producer) | Main INPUTS (consumes) |
|---|--------|----------------------|------------------------|
| 1 | Star | per-cell insolation flux; spectral band / eff. temp; XUV & activity; spin-orbit resonance; sky phenomena | seed primitives (stellar mass, orbit), consistency rules |
| 2 | Interior | heat budget (incl. dynamo core-heat term); tectonic regime (mobile/stagnant); dynamo **per-cell** field; differentiation | stellar XUV/age (tidal coupling), seed heat endowment, gravity, **prev-step surface solvent/loading (Clim)** |
| 3 | Climate | per-cell surface temperature; albedo; greenhouse + vapor feedback; per-cell pressure (gas reservoirs / gravity); **sea level / land-ocean partition**; biogenic **O2** level; circulation; **surface radiation dose**; atmospheric escape flux (column-self-shielded, species-selective) | insolation+spectrum+orbital pacemaker (Star), dynamo+regime (Interior), volatile/solvent/C/N/O2 reservoirs (Geol) |
| 4 | Geology | per-cell available-nutrient stock; minerals/resources; volatile reservoirs (mass-closed C/N **and O2** loop, **exogenous delivery** credit); sediment transport; impacts/LIPs (deliver exogenous volatiles) | tectonic regime + heat (Interior), weathering driven by climate temp/water, **biotic burial + biotic weathering enhancement + landscape reshaping (Life)** |
| 5 | Life | per-cell GPP density; biotic carbon burial + free-O2 production (net fluxes); **population & cohort reservoir** (single owner of all death); per-cell **mortality field**; **disease**; trait-frequencies; body-size envelope; focal lineage | insolation+spectrum (Star), nutrient/resources (Geol), temp+radiation dose+pressure+light+**O2** (Clim), gravity, **civ density/contact (disease inputs), knowledge→carrying-cap/mortality (Tech), belief→fecundity, land-use→trait-freq (Civ/Tech)** |
| 6 | Senses & Minds | sense modalities; manipulator capability (may be absent); mind type (solitary/hive/diffuse) | body-size/tempo envelope & trait-frequencies (Life), per-cell physical state, group-level drivers |
| 7 | Science | observation channels (lossy gate); per-cell knowledge graph (nodes+edges); published derived channels | observations from true state via senses (S&M), worldview prior (Belief), manipulators/tools (Tech) |
| 8 | Belief & Culture | worldview prior + entertainment floor; religion; dogmatism; cultural/belief distance | success/failure/collapse state (Civ), injected myth (Knowledge), science outcomes |
| 9 | Civilizations | per-cell influence/control stock (surplus-driven expansion flux); institutions/cohesion/complexity; trade-or-war + **realized trade resource/knowledge flux**; social-mortality terms; fracture/collapse/succession (incl. **resource-exhaustion** pressure) | sustained surplus (Life), mind-type (S&M), belief distance + dogmatism + disposition (Belief), resources (Geol); reads Life disease & Geol impacts; supplies density/contact inputs to Life disease |
| 10 | Technology | capabilities (graph-node × manipulator × resources); experiments; back-action fluxes (draw-down, emissions, land-use) | knowledge graph (Science), manipulator/body/mind (S&M), per-cell resources (Geol) |
| 11 | Knowledge/Inheritance | inheritance deposit; myth/folklore; survive/corrupt/mythologize partition | knowledge stock at collapse (Science), collapse severity & survivor fraction (Civ) |
| 12 | Record | canonical record of every stock & flux | committed state of all engines each step |

> Single-owner property: **disease** is owned by Life (Civ only reads it); **surface
> radiation dose** is owned by Climate (Life reads it); the **population/cohort reservoir**
> is the one sink for all death — environmental, disease, senescent, catastrophe, *and*
> social (war/famine/plague/persecution) — so no engine keeps a private death ledger.

## The four cross-cutting disciplines (every engine, every tick)

```
  ┌─────────────────────────────────────────────────────────────────────────┐
  │ 1. AGGREGATE      Unit = population / cohort / reservoir / group, never   │
  │                   the individual (bounded "notable figures" exception).   │
  │ 2. CELL-GRID      Stocks per cell (area-normalized); change only via      │
  │                   conservative cell-to-cell fluxes. Grid is the only      │
  │                   geography; no resolution below the cell.                │
  │ 3. CONSERVATION   Named reservoirs + terminal sinks; each flux a paired   │
  │                   debit/credit of the same amount → global sum closes     │
  │                   exactly, invariant to cell count AND step size. The     │
  │                   tolerance check is read-only (never clamps/rescales).   │
  │ 4. DETERMINISM &  Stateless coordinate-addressed RNG; per-tick rule:      │
  │    EPOCH-STEPPING  FIXED ORDER (1→12), READ-OLD / WRITE-NEW (no same-step │
  │                   partials), canonical-order reductions + stable ties.    │
  │                   MULTI-RATE epochs (sterile-quiescent / biospheric /     │
  │                   civilizational / catastrophe-active): slow engines once │
  │                   per macro-step, fast engines on nested fine sub-steps;  │
  │                   order + read-old/write-new recurse into sub-steps. Same │
  │                   seed + constants + build ⇒ same history.                │
  └─────────────────────────────────────────────────────────────────────────┘
```
