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
     │      XUV/activity · spin-orbit resonance · sky phenomena ]→
     ▼
   (2) INTERIOR & HEAT BUDGET
     │  ─[ HEAT BUDGET (radiogenic+primordial+tidal − loss) · TECTONIC REGIME
     │      (mobile/stagnant) · DYNAMO field strength · differentiation ]→
     ▼
   (3) CLIMATE, AIR & OCEAN
     │  ─[ per-cell SURFACE TEMPERATURE · greenhouse/atm column · solvent phase ·
     │      per-cell SURFACE RADIATION DOSE (owned here) · ATMOSPHERIC ESCAPE flux ]→
     ▼
   (4) GEOLOGY & RESOURCES
     │  ─[ per-cell AVAILABLE-NUTRIENT STOCK · MINERALS/RESOURCES · VOLATILE
     │      RESERVOIRS (mass-closed C/N loop) · sediment transport · impacts/LIPs ]→
     ▼
   (5) LIFE
     │  ─[ per-cell GPP density · POPULATION & COHORT RESERVOIR (single owner of all
     │      death) · per-cell MORTALITY FIELD · DISEASE (owned here, computed once) ·
     │      trait-frequencies · BODY-SIZE envelope · focal lineage ]→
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
     │  ─[ per-cell INFLUENCE/CONTROL STOCK · institutions/cohesion/complexity ·
     │      trade-or-war outcome · SOCIAL MORTALITY terms · fracture/collapse/succession ]→
     ▼
  (10) TECHNOLOGY (Tools)
     │  ─[ CAPABILITIES (graph-node × manipulator × resources) · experiments ·
     │      back-action fluxes: resource draw-down · emissions · land-use ]→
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
                             (Clim). Stagnant-lid → carbon loop runs down → thermostat
                             fails. (carbonate–silicate loop)

  Interior → Climate/Geol    Tectonic regime GATES the thermostat & resource cycles;
                             dynamo + XUV + gravity → atmospheric escape (volatile loss).

  Climate → Life             Per-cell radiation dose / viability window sterilizes or
                             gates cells; drift along any axis pushes life out of window.

  Civilizations → Life       SOCIAL DEATH (war, zealotry/persecution, famine, plague)
                             returns as named terms in Life's ONE per-cell mortality
                             field → drains the single POPULATION RESERVOIR. Displacement
                             = conserved cell-to-cell flux. (population→civ→population loop)

  Civilizations → Life       Plague & disaster READ owned quantities, never re-compute:
   (read-only)               plague reads Life's DISEASE; disaster reads Geology's impact/LIP.

  Technology → Geol/Clim/Life  BACK-ACTION: resource draw-down (depletes minerals/nutrient),
                             emissions (pulse conserved C/N reservoirs, like a LIP), land-use
                             (alters per-cell biomass & albedo). Conserving consumer.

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
| 2 | Interior | heat budget; tectonic regime (mobile/stagnant); dynamo field strength; differentiation | stellar XUV/age (tidal coupling), seed heat endowment, gravity |
| 3 | Climate | per-cell surface temperature; greenhouse state; **surface radiation dose**; atmospheric escape flux | insolation+spectrum (Star), dynamo+regime (Interior), volatile/solvent reservoirs |
| 4 | Geology | per-cell available-nutrient stock; minerals/resources; volatile reservoirs (mass-closed C/N loop); sediment transport; impacts/LIPs | tectonic regime + heat (Interior), weathering driven by climate temp/water |
| 5 | Life | per-cell GPP density; **population & cohort reservoir** (single owner of all death); per-cell **mortality field**; **disease**; trait-frequencies; body-size envelope; focal lineage | insolation+spectrum (Star), nutrient/resources (Geol), temp+radiation dose+pressure+light (Clim), gravity |
| 6 | Senses & Minds | sense modalities; manipulator capability (may be absent); mind type (solitary/hive/diffuse) | body-size/tempo envelope & trait-frequencies (Life), per-cell physical state, group-level drivers |
| 7 | Science | observation channels (lossy gate); per-cell knowledge graph (nodes+edges); published derived channels | observations from true state via senses (S&M), worldview prior (Belief), manipulators/tools (Tech) |
| 8 | Belief & Culture | worldview prior + entertainment floor; religion; dogmatism; cultural/belief distance | success/failure/collapse state (Civ), injected myth (Knowledge), science outcomes |
| 9 | Civilizations | per-cell influence/control stock; institutions/cohesion/complexity; trade-or-war; social-mortality terms; fracture/collapse/succession | sustained surplus (Life), mind-type (S&M), belief distance + dogmatism (Belief), resources (Geol); reads Life disease & Geol impacts |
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
