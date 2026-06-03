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
     │  ─[ CLOSED INTERIOR THERMAL-ENERGY RESERVOIR (stock = primordial + latent
     │      differentiation + accumulated radiogenic; credit = radiogenic decay + TIDAL HEATING
     │      paired-transferred from orbital/spin energy; debit = surface heat loss; mantle temp =
     │      f(reservoir)) · DYNAMO = internal partition of core→surface flow — draws core's share,
     │      not a 2nd exit · TECTONIC REGIME (lithospheric-strength order parameter:
     │      mobile/stagnant fixed points) · DYNAMO per-cell FIELD · differentiation ]→
     ▼
   (3) CLIMATE, AIR & OCEAN
     │  ─[ per-cell SURFACE TEMPERATURE (energy balance, super-linear OLR) · ALBEDO (+cloud) ·
     │      greenhouse (realized-species) +vapor · per-cell PRESSURE (condensable-aware) ·
     │      SEA LEVEL / land-ocean partition (+glacio-isostatic rebound) · biogenic O2 · circulation ·
     │      per-cell SURFACE RADIATION DOSE owned here (two-component: surface UV shielded by
     │      column+ozone-from-O2 · charged-particle dose shielded by dynamo+column; XUV absorbed
     │      aloft) · ATMOSPHERIC ESCAPE flux ]→
     ▼
   (4) GEOLOGY & RESOURCES   (slow: deep volatiles / intermediate: surface)
     │  ─[ per-cell AVAILABLE-NUTRIENT STOCK (+ buried-nutrient sink, P-burial) · MINERALS/
     │      RESOURCES · CONTINENTAL-AREA STOCK (grown by felsic differentiation flux, paired against
     │      the mantle/crust budget) → EXPOSED-SILICATE AREA = f(continental growth, sea level) ·
     │      VOLATILE RESERVOIRS (mass-closed C/N/O2 loop: O2↔oxidized-mineral + reduced-gas stocks ·
     │      N↔atmospheric/biological/crustal/mantle stocks · escape sink + exogenous delivery) ·
     │      sediment transport · impacts/LIPs (deliver exogenous volatiles species-by-species;
     │      transient dust/ejecta aerosol; shocked-carbonate CO2) ]→
     ▼
   (5) LIFE
     │  ─[ per-cell GPP density · biotic CARBON BURIAL + free-O2 production (net fluxes) ·
     │      per-cell BIOSPHERE = FIXED-K ARRAY OF LINEAGE SLOTS (each = trait-DISTRIBUTION over the
     │      basis + own POPULATION RESERVOIR; trophic levels as explicit slots; speciation = slot
     │      SPLIT, merge-on-full) — the population reservoirs are the single owner of all death ·
     │      per-cell MORTALITY FIELD = VECTOR of named, separately trait-weighted terms (environmental
     │      · disease · senescent · catastrophe · social) summed ONLY for the debit · DISEASE
     │      (owned here, computed once; own dynamical state — infected/recovered prevalence with
     │      recovery/immunity lag → endogenous host-pathogen oscillator) · trait-frequencies ·
     │      BODY-SIZE/TEMPO envelope (reads pressure+O2) · focal lineage ]→
     ▼
   (6) SENSES & MINDS
     │  ─[ SENSE MODALITIES · MANIPULATOR CAPABILITY (cohort trait, may be absent) ·
     │      MIND TYPE (solitary/hive/diffuse — parallel paths); DIFFUSE condition = parallel OR
     │      (physical connectivity OR field overlap OR chemical-syncytial), reachable without
     │      electro/magnetoreception ]→
     ▼
   (7) THE SCIENCE
     │  ─[ OBSERVATION CHANNELS (lossy perceptual gate; each keeps a fixed-size LOW-ORDER JOINT
     │      summary — marginal descriptors + CONTINGENCY GRID + derived-quantity (A⊕B) band, not
     │      marginal-only) · per-cell KNOWLEDGE GRAPH (hypothesis nodes + dependency edges;
     │      DEPENDENCY-PROTECTED leaf eviction — node with live descendants / in-use derived channel
     │      ineligible) · published DERIVED CHANNELS (lifecycle: live iff parent confirmed; on
     │      overturn/eviction retract every dependent in CANONICAL node order) ]→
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
     │  ─[ INHERITANCE DEPOSIT (fossilized per-cell knowledge stock — same object Science built) ·
     │      MYTH/folklore · survive/corrupt/mythologize partition = TWO DECOUPLED, independently-
     │      applied versioned thresholds on SEPARATE axes (not adjacent bins on one ranked scale):
     │      MYTHOLOGIZE = f(institutional-BREADTH × collapse-SEVERITY) — broadly-held lore lost in a
     │      hard fall survives AS story; CORRUPT = f(INFRASTRUCTURE-DEPENDENCE) — knowledge whose
     │      dependency-ancestors needed a now-broken tool-capability semantically drifts, regardless
     │      of breadth; below both → survives intact. Per-cell, so fate differs cell-to-cell ]→
     ▼
  (12) THE RECORD
        ─[ EMITS the in-memory canonical event/keyframe VALUE from the committed transition
           (event/keyframe-sparse, not a dense per-step dump) — the after-the-fact development-
           character/archetype LABEL is a core-emitted record field (printed verbatim by
           renderers); persistence (NDJSON, backpressure) & tellings are pure views at the edge ]

   ── every engine (1–12) hands its committed transition to engine 12, which emits the
      in-memory event/keyframe value; persistence and renderers live at the edge as pure views ──
```

## Feedback / back-edges (the loops, not the forward chain)

```
  Geology ↔ Climate          CLIMATE THERMOSTAT: weathering draws CO2 down (Geol),
                             outgassing returns it (Geol); thermostat buffers temp
                             (Clim). TWO drawdown arms, partitioning the surface:
                             (a) CONTINENTAL arm — silicate-weathering rate RISES with temp &
                             runoff (the negative feedback) on exposed-silicate area
                             [= f(continental growth, sea level)], STALLS supply-/runoff-/aridity-
                             limited; supply-limit is TRANSIENT on mobile-lid (uplift+arc volcanism
                             replenish exposed silicate), PERMANENT on stagnant-lid; aridity stalls
                             it even where carbon remains;
                             (b) SEAFLOOR/BASALT-weathering arm — CO2 drawdown keyed to OCEAN-FLOOR
                             area + BOTTOM-WATER temp (not runoff/aridity), weatherable basalt
                             replenished by the CRUSTAL-PRODUCTION rate. This arm CARRIES THE
                             THERMOSTAT on near-landless waterworlds, so they are not all forced to
                             runaway/snowball. Stagnant-lid → carbon loop runs down → thermostat
                             fails. (carbonate–silicate loop)

  Star → Climate             ORBITAL PACEMAKER: obliquity/eccentricity/precession vary
   (Milankovitch)            slowly & deterministically (seeded) → re-parcel per-cell
                             insolation → walk the energy balance through glacial /
                             interglacial tipping bands. ECCENTRICITY is NOT defined twice:
                             the MEAN is the tidally-damped STOCK (orbital/spin energy bleeding
                             into the interior thermal reservoir), and the seeded Milankovitch
                             oscillator is a bounded oscillation ABOUT that drifting mean
                             (same precedence for obliquity/precession). Tidal heating is an
                             INTERIOR-OWNED paired transfer out of the Star-owned ORBITAL/SPIN
                             ENERGY reservoir into the Interior-owned interior-thermal reservoir
                             (mean eccentricity damps, spin → resonance). The SINGLE OWNER of the
                             transfer is INTERIOR, which evaluates it ONCE from prior-committed
                             state — so the debit arm (orbital/spin) and the credit arm (interior
                             thermal) are BIT-IDENTICAL under read-old/write-new.

  Climate → Climate          ICE-ALBEDO: freeze → higher albedo → more cooling → snowball
   (intra-engine loops)      (warming/deglaciation converse). CLOUD ALBEDO is a BOUNDED SATURATING
                             negative term — cloud fraction capped at a versioned CEILING — so past
                             a forcing the cloud-cooling offset stops growing while VAPOR greenhouse
                             (positive feedback) does not, so vapor NECESSARILY WINS past the OLR
                             knee. VAPOR greenhouse amplifies
                             warming; TRUE runaway only past OLR-saturation (steam atm optically
                             thick, no T raises OLR → balance ceases → solvent boils, H escapes
                             via XUV photolysis, oxidant left behind). TIDE-LOCK collapse: PRIMARY
                             driver = cold-trapping (dominant gas freezes onto antistellar
                             surface, leaves column); CIRCULATION collapse (temp-gradient-driven
                             winds+currents) ACCELERATES it, not the sole pathway.

  Climate → Interior         SURFACE → INTERIOR (prev-step read): standing ocean / solvent
   (surface lubrication)     loading enters as a TERM in the effective-lithospheric-strength
                             ORDER PARAMETER — hydrates & lubricates the lithosphere, holding the
                             parameter in the MOBILE-lid basin; losing the solvent to escape moves
                             the continuous parameter DETERMINISTICALLY ACROSS THE SEPARATRIX into
                             the STAGNANT-lid basin (not merely biasing a committed label).
                             (one-way-down no longer)

  Climate ↔ Climate/Geol/Life  SEA LEVEL: solvent budget → sea level → per-cell land-vs-
   (sea level)               ocean partition; gaining/losing/freezing solvent moves the
                             coastline → changes exposed silicate area (→ weathering →
                             thermostat), surface albedo, and habitable-cell count.

  Interior → Climate/Geol    Tectonic regime GATES the thermostat & resource cycles. It is a
                             CONTINUOUS ORDER PARAMETER (effective lithospheric strength =
                             f(mantle temp, solvent loading, sediment)), NOT a biased discrete
                             label: mobile-lid & stagnant-lid are its two STABLE FIXED POINTS and
                             EPISODIC (overturn) is the TRANSIENT between them — periodic foundering/
                             resurfacing, the mechanical home for LIP pulses on a stagnant world
                             (→ Geol stagnant-lid carbon-rebound). Self-reinforcing (regime-set heat
                             loss feeds back into the mantle temp that enters the parameter); the
                             SEPARATRIX is a versioned calibration target, and solvent loss carries
                             the parameter across it deterministically (see Climate→Interior).
                             DYNAMO draws on the CORE'S SHARE
                             of the core→surface heat flow (not a 2nd exit) via BOTH thermal convection
                             AND compositional convection (inner-core crystallization → larger worlds keep fields
                             longer: Earth-vs-Mars LONGEVITY); emits a PER-CELL field magneto-
                             reception reads. Escape: XUV-driven thermal channel (rises w/ XUV,
                             falls w/ gravity) + stellar-wind ion stripping (XUV-independent,
                             dynamo-suppressed). ESCAPE self-shields on column depth+COMPOSITION
                             & is species-selective (light gases first) → composition ↔ escape
                             co-evolve.

  Geology ↔ Conservation     VOLATILE DELIVERY: a seeded, bounded exogenous source (late
   (delivery vs escape)      accretion / cometary-asteroidal infall, carried by impacts)
                             CREDITS the named per-species reservoirs SPECIES-BY-SPECIES (water→
                             solvent, CO2/organics→carbon, N2→nitrogen, rest→residual volatile)
                             — never a generic pool, so the 5-species invariant holds at delivery.
                             The budget can grow as well as bleed. Invariant: total − escape +
                             delivery. Impact dust/ejecta = transient aerosol stock (settles to
                             crustal over column/gravity timescale); shocked-carbonate CO2 paired.
                             CROSS-TIER CLOSURE (DEFERRED PAIRED TRANSFER): the C/N/O loop's shared
                             reservoirs (atmospheric carbon, biogenic O2 + per-cell oxidized-mineral,
                             reduced-gas, deep mantle volatile/N) straddle the Geology SLOW deep-
                             volatile tier and the Life/Climate FAST tier — so they are declared
                             FINE-TIER OWNED: the fast tier ACCUMULATES the integrated amount moved
                             across all N_sub sub-steps, and the slow component applies the BIT-
                             IDENTICAL matching debit/credit at MACRO-STEP COMMIT (a single
                             once-per-macro-step flux into the fine accumulator, never a direct
                             write), so the pair closes EXACTLY across the rate boundary and no
                             quantity is integrated twice on two clocks.

  Life → Atmosphere          BIOTIC NET FLUXES (new, not balanced uptake-return): photo-
   (O2 + carbon drawdown)    autotrophy fixes C; a buried FRACTION draws atmospheric CO2
                             down (atm→crustal/organic stock) + biological enhancement of
                             silicate weathering → life shifts climate pre-civ. Net free
                             OXYGEN accumulates once it outpaces its sinks — oxidative
                             weathering & reduced-gas buffer are PAIRED transfers (atm O2 →
                             per-cell OXIDIZED-MINERAL stock; reduced-gas from mantle volatile
                             stock; subduction returns oxidized crust on mobile-lid, 0 on
                             stagnant), NOT terminal — only escape is. The OXIDIZED-MINERAL stock is
                             NOT fed by biogenic O2 alone: the ABIOTIC OXIDANT from HYDROGEN ESCAPE
                             (ordinary water photolysis + the wholesale RUNAWAY-STEAM-ATMOSPHERE path
                             where the boiled solvent is XUV-dissociated — see Climate→Climate) is
                             CREDITED to the oxidized-mineral stock, PAIRED against the solvent-
                             hydrogen DEBITED to the escape sink — this is the water/oxidizing case; a
                             REDUCING solvent (CH4/NH3) yields ZERO oxidant on H-escape and instead
                             leaves a REDUCED RESIDUE crediting the reduced-gas ledger (the solvent's
                             oxidant-per-H stoichiometry, in redox/electron-equivalents). OXYGENATION transition →
                             gates aerobic metabolism & larger bodies, BUILDS the ozone column
                             that shields surface UV (→ Climate dose), a biosignature. Invariant
                             restated as a REDOX BALANCE (in redox/electron-equivalents, oxidant +,
                             reduced residue −): atm O2 + reduced-gas + oxidized-mineral
                             − escape + delivery = const, where the oxidized-mineral arm is credited
                             by BOTH biogenic production AND abiotic photolytic oxidation, so the
                             ledger CLOSES on the biogenic, BOILED-WORLD, and PRE-BIOTIC paths alike
                             (oxidant accounted, never vanishing). Mass-closed, carbon-loop-consistent.

  Life → Geol/Clim           LIFE RESHAPES LANDSCAPE (outside civ land-use): soil formation,
   (landscape)               biogenic albedo, biogenic sediment/reefs, bioturbation → alter
                             weathering & surface (prev-step read; existing transport/albedo).

  Climate → Life             Per-cell TWO-COMPONENT radiation dose (surface UV shielded by
                             column+ozone-from-O2 → anoxic world unshielded regardless of dynamo,
                             oxygenation = UV-shield transition; charged-particle dose shielded by
                             dynamo+column; XUV absorbed aloft) / viability window sterilizes or
                             gates cells; drift along any axis pushes life out of window. Life
                             reads the dose ABSTRACTLY — unchanged by the decomposition.

  Civilizations → Life       SOCIAL DEATH (war, zealotry/persecution, famine, plague)
                             returns as named terms in Life's ONE per-cell mortality
                             field → drains the per-slot POPULATION RESERVOIRS (their sum is the
                             conserved invariant). Displacement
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
                             Reshapes Life-owned quantities only; the per-slot population
                             reservoirs stay the single sink. Knowledge no longer only begets knowledge.

  Belief → Civ/Life          BELIEF → BEHAVIOR (beyond cultural-distance term): worldview
   (disposition)             carries a cooperation/conflict disposition tilting war-vs-trade
                             bias and a reproductive-strategy push (pronatal/ascetic). The push is
                             EXPLICITLY NOT Lamarckian: a bounded multiplier within a stated band on
                             the REALIZED BIRTH-INFLOW to the youngest cohort (the term Life already
                             owns), NEVER a write to the heritable reproductive-strategy trait-
                             distribution. PER-CAPITA-SURPLUS STABILIZER: a pronatal boom that erodes
                             per-capita surplus DAMPS its own pronatalism (worldview drifts back as
                             surplus falls), bounding it against a famine runaway; the drift RATE is
                             also bounded (same max-fraction/step leaky-accumulator discipline), so it
                             cannot overshoot across the one-step lag. Prev-step read.

  Civilizations → Civ        RESOURCE EXHAUSTION (new collapse pressure): Tools' draw-down
   (collapse pressure)       debit on per-cell mineral/resource stocks is READ BACK as a named
                             collapse pressure alongside famine/war/stagnation/plague/disaster.

  Knowledge → Belief → Science  CROSS-AGE LOOP on collapse: knowledge fossilizes → MYTH
                             injected into successor's WORLDVIEW trait-frequency (Belief; bounded
                             weighted blend, ≤ stated max-fraction/step, conflicts resolved in
                             canonical cell order) → worldview is the PRIOR over Science's model
                             space → biases which hypotheses heirs will even entertain. NOT a
                             pure lock-in attractor: alongside the myth, a fraction of the
                             predecessor's accumulated ANOMALY PRESSURE against myth-relevant
                             relation-types carries forward as a low-dependence inherited
                             "UNEASE" — a residual doubt pre-loaded on the inherited myth that
                             helps overturn it (mirrors intra-civ entrenchment-decay across ages,
                             where the within-civ counter-force would otherwise reset on collapse),
                             so mythic lock-in is correctable rather than deterministic.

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
| 1 | Star | per-cell insolation flux; spectral band / eff. temp; XUV & activity; spin-orbit resonance; sky phenomena; **ORBITAL/SPIN ENERGY reservoir** (orbital + rotational mechanical energy — the source side of tidal heating; the paired transfer OUT of it into Interior's thermal reservoir is INTERIOR-OWNED, draining the mean eccentricity / spin → resonance) | seed primitives (stellar mass, orbit), consistency rules; **interior tidal coupling (Q, mantle state) on the paired transfer** |
| 2 | Interior | **CLOSED INTERIOR THERMAL-ENERGY reservoir** (stock = primordial + latent-differentiation + accumulated radiogenic; credit = radiogenic decay + **INTERIOR-OWNED tidal heating** (the single owner of the transfer; evaluated ONCE from prior-committed state, paired-transferred from Star's orbital/spin energy — both arms bit-identical under read-old/write-new); debit = surface heat loss; **mantle temp = f(reservoir)**; **dynamo draws the core's share of the core→surface throughflow, thermal + compositional convection, not a separate exit**); tectonic regime (**lithospheric-strength order parameter: mobile/stagnant fixed points + transient episodic-overturn**); dynamo **per-cell** field; differentiation | stellar XUV/age + orbital/spin energy (tidal coupling), seed heat endowment, gravity, **prev-step surface solvent/loading (Clim)** |
| 3 | Climate | per-cell surface temperature (super-linear OLR); albedo (**incl. cloud**); greenhouse (**realized-species**) + vapor feedback; per-cell pressure (gas reservoirs / gravity, **condensable-aware**); **sea level / land-ocean partition (+ glacio-isostatic rebound)**; biogenic **O2** level; circulation; **two-component surface radiation dose** (UV ↔ column+ozone; charged-particle ↔ dynamo+column); atmospheric escape flux (column-self-shielded **on depth+composition**, species-selective) | insolation+spectrum+orbital pacemaker (Star), dynamo+regime (Interior), volatile/solvent/C/N/O2 reservoirs (Geol) |
| 4 | Geology | per-cell available-nutrient stock (**+ buried-nutrient P-sink**); minerals/resources; **CONTINENTAL-AREA stock (grown by felsic differentiation, paired against the mantle/crust budget) → exposed-silicate area = f(continental growth, sea level)**; volatile reservoirs (mass-closed C/N **and O2** loop — **O2↔oxidized-mineral (biogenic + abiotic-photolytic credit) + reduced-gas stocks; N↔mantle/biological/crustal stocks**, **exogenous delivery** credit **species-by-species**); sediment transport; impacts/LIPs (deliver exogenous volatiles, **transient dust aerosol, shocked-carbonate CO2**) | tectonic regime + heat (Interior), weathering driven by climate temp/water + ocean-floor area/bottom-water temp, **biotic burial + biotic weathering enhancement + landscape reshaping (Life)** |
| 5 | Life | per-cell GPP density; biotic carbon burial + free-O2 production (net fluxes); **per-cell BIOSPHERE = FIXED-K ARRAY of LINEAGE SLOTS** (each = trait-DISTRIBUTION over the basis + own POPULATION RESERVOIR; trophic levels = explicit slots; speciation = slot split, merge-on-full) — the population reservoirs are the **single owner of all death**; per-cell **MORTALITY FIELD = VECTOR of named, separately trait-weighted terms** (summed only for the debit); **DISEASE** (own dynamical state: infected/recovered prevalence + recovery/immunity lag → endogenous oscillator); trait-frequencies; body-size/tempo envelope; focal lineage | insolation+spectrum (Star), nutrient/resources (Geol), temp+radiation dose+pressure+light+**O2** (Clim), gravity, **civ density/contact (disease inputs), knowledge→carrying-cap/mortality (Tech), belief→realized-births, land-use→trait-freq (Civ/Tech)** |
| 6 | Senses & Minds | sense modalities; manipulator capability (may be absent); mind type (solitary/hive/diffuse) | body-size/tempo envelope & trait-frequencies (Life), per-cell physical state, group-level drivers |
| 7 | Science | observation channels (lossy gate); per-cell knowledge graph (nodes+edges); published derived channels | observations from true state via senses (S&M), worldview prior (Belief), manipulators/tools (Tech) |
| 8 | Belief & Culture | worldview prior + entertainment floor; religion; dogmatism; cultural/belief distance | success/failure/collapse state (Civ), injected myth (Knowledge), science outcomes |
| 9 | Civilizations | per-cell influence/control stock (surplus-driven expansion flux); institutions/cohesion/complexity; trade-or-war + **realized trade resource/knowledge flux**; social-mortality terms; fracture/collapse/succession (incl. **resource-exhaustion** pressure) | sustained surplus (Life), mind-type (S&M), belief distance + dogmatism + disposition (Belief), resources (Geol); reads Life disease & Geol impacts; supplies density/contact inputs to Life disease |
| 10 | Technology | capabilities (graph-node × manipulator × resources); experiments; back-action fluxes (draw-down, emissions, land-use) | knowledge graph (Science), manipulator/body/mind (S&M), per-cell resources (Geol) |
| 11 | Knowledge/Inheritance | inheritance deposit; myth/folklore; survive/corrupt/mythologize partition (**two DECOUPLED thresholds: mythologize = breadth×severity, corrupt = infrastructure-dependence**); cross-age inherited-anomaly **"unease"** | knowledge stock + per-node breadth/infrastructure-dependence tags (Science), collapse severity & survivor fraction (Civ) |
| 12 | Record | EMITS the in-memory canonical event/keyframe VALUE from the committed transition (event/keyframe-sparse, not a dense per-step dump; carries the core-emitted development-character/archetype label field) — the EDGE writer persists it (NDJSON, backpressure) and renderers/tellings re-render from it as pure views; **engine 12 does no I/O** | the committed transition each engine (1–11) hands it; its own prior-committed record state |

> Single-owner property: **disease** is owned by Life (Civ only reads it); **surface
> radiation dose** is owned by Climate (Life reads it); the **population reservoirs** of the
> lineage slots are the one sink for all death — environmental, disease, senescent, catastrophe,
> *and* social (war/famine/plague/persecution) — so no engine keeps a private death ledger.
> Every energy/matter reservoir has exactly one owning engine and no dangling producer/consumer:
> **interior thermal energy** → Interior; **orbital/spin energy** → Star (tidal heating is the
> one paired Star→Interior transfer, OWNED & evaluated once by Interior from prior-committed
> state so both arms are bit-identical); **continental area** → Geology; the **oxidized-mineral
> stock** (taking both the biogenic O2 sink *and* the abiotic photolytic-oxidant credit) → Geology;
> the **lineage slots** (each with its population reservoir) → Life.

## The four cross-cutting disciplines (every engine, every tick)

```
  ┌─────────────────────────────────────────────────────────────────────────┐
  │ 1. AGGREGATE      Unit = population / cohort / reservoir / group, never │
  │                   the individual (bounded "notable figures" exception). │
  │ 2. CELL-GRID      Stocks per cell (area-normalized); change only via    │
  │                   conservative cell-to-cell fluxes. Grid is the only    │
  │                   geography; no resolution below the cell.              │
  │ 3. CONSERVATION   Named reservoirs + terminal sinks; each flux a paired │
  │                   debit/credit of the same amount → global sum closes   │
  │                   exactly, invariant to cell count AND step size. The   │
  │                   tolerance check is read-only (never clamps/rescales), │
  │                   bound ε·log2(N_cells)·Σ|arms|. ENERGY too is conserved│
  │                   on this discipline, not a free scalar: the INTERIOR   │
  │                   THERMAL-ENERGY reservoir (Interior) + the ORBITAL/SPIN│
  │                   ENERGY reservoir (Star) join the volatile/solvent/CNO │
  │                   reservoirs in the invariant list & tolerance treatment│
  │                   too; tidal heating is the paired Star→Interior flux.  │
  │ 4. DETERMINISM &  Stateless coordinate-addressed RNG (counter-based     │
  │    EPOCH-STEPPING  hash, collision-free struct); the RNG SUB-STEP       │
  │                   COORDINATE is HIERARCHICAL, addressed by the sub-step │
  │                   SIM-TIME FRACTION in the macro-step (schedule-        │
  │                   invariant), NEVER by ordinal index — so the classifier│
  │                   changing N_sub does NOT re-index draws or couple the  │
  │                   stream to the schedule (slow/macro tier + Geology's   │
  │                   two sub-components carry reserved sentinels). FOUR    │
  │                   non-seed identity axes: draw-schema version /         │
  │                   constants-content fingerprint / build fingerprint /   │
  │                   FEED-PROJECTION SCHEMA version (bumped on event-field │
  │                   or keyframe-layout change), each keyed to exactly one │
  │                   perturbation. Per-tick rule: FIXED ORDER (1→12),      │
  │                   READ-OLD / WRITE-NEW (no same-step partials),         │
  │                   canonical-order reductions + stable ties.             │
  │                   MULTI-RATE epochs (sterile-quiescent / biospheric-    │
  │                   quiescent / biospheric-active / civilizational /      │
  │                   catastrophe-active): SLOW engine once at macro-step   │
  │                   start (incl. Geology deep-volatile sub-              │
  │                   component); then N_sub FINE sub-steps, each firing    │
  │                   INTERMEDIATE (Climate, Geology-surface) then FAST     │
  │                   engines in canonical order, reading prev sub-step     │
  │                   commit; record sees final sub-step. Sterile ⇒ N_sub=1 │
  │                   and intermediates ride coarse step. Nesting order is a│
  │                   header run-constant. Order + read-old/write-new recur │
  │                   into sub-steps. Fixed-order read-old/write-new ACROSS │
  │                   engines = FIRST-ORDER (Lie–Trotter) SPLITTING → O(Δt) │
  │                   inter-engine lag, bounded by a COUPLING-CFL ceiling   │
  │                   (macro-Δt × coupling-rate < versioned cap, parallel   │
  │                   to rΔt) per tightly-coupled pair; tightest pairs      │
  │                   (climate↔biology, climate↔geology thermostat) may use │
  │                   Strang / predictor–corrector for O(Δt²).              │
  │                   Same seed + constants + build ⇒ same                  │
  │                   history.                                              │
  └─────────────────────────────────────────────────────────────────────────┘
```
