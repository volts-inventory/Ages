# M7-EMERGENCE-PLAN — wiring the production emergence ladder

> **Planner sub-project (D-074 charter).** P5's real-run census proved production `ages run` is
> STERILE at any grid/step budget (D-074, L91/L92-corrected): 100% Dead, `n_civ:0` throughout,
> no life / mind / civ ever. ROOT CAUSE: the soft-hazard EMERGENCE LADDER REQUIREMENTS specifies
> (sterile→microbial→complex→focal-lineage→mind→civilization) was never wired into the production
> pipeline — it was only ever exercised via `#[cfg(testonly)]` seeding in P1/P3 unit tests. This
> plan decomposes the corrective wiring as a dependency-ordered M7 task family, conservation-correct
> (NF-2) and determinism-safe (NF-1), via the D-071/D-029 lever-promotion path. **This planner
> writes no feature code.** The census grid STAYS 64 (D-074 — grid was never the issue).

---

## 1. Re-derived intent — how the emergence ladder is SUPPOSED to work (the design contract)

The authoritative design is REQUIREMENTS §Life / §Senses and minds / §Civilizations, framed by the
"keep the full outcome range reachable" mandate (L14-18: *"most worlds should die or stay simple,
and the spectacular cases … must each occur at some honest rate rather than being smoothed away"*).
The ladder is a chain of **contingent soft hazards integrated over realized alive-time**, each gated
by physical preconditions, each instantiating the next rung on only a thin fraction of worlds. Each
rung in order, with anchors:

**R0 — Genesis: a contingent budget, no instantiated life.** A world begins lifeless. Nitrogen/redox
chemistry runs even on a sterile world so the *abiogenesis bootstrap is not hardened by a missing
nutrient* (L1325-1327). The pre-biotic capacity exists as chemistry/nutrient, not as standing
biomass.

**R1 — Abiogenesis (L1373-1407).** *"Life is contingent and may never appear. Its origin is gated by
an abiogenesis precondition … not a hard pass/fail line … a **soft hazard integrated over realized
alive-time**"* (L1373-1377). Key properties the contract must reproduce:
- The per-step chance rises **smoothly across a band around the old threshold** (no cliff) and
  **accumulates over every step the world spends in favorable conditions** (L1377-1380).
- Accumulation is **sub-linear in time, approaching a finite ceiling well below unity on a marginal
  world** — prebiotic intermediates erode as fast as they form, so a barely-marginal world does NOT
  drift to certainty by waiting (L1381-1385). This is the **leaky-accumulator** discipline (L462-471).
- Realized against a **per-event seed-addressed deterministic draw**: each world an exact reproducible
  yes/no, the ensemble a graded fraction (L1385-1387) — the determinism contract (NF-1).
- **Habitability gate** (the precondition): a cell is viable only when its **full realized physical
  state** lies inside the chosen chemistry's window — temperature, solvent phase, pressure, light /
  energy-source availability, **and per-cell surface radiation dose** (L1397-1404). A too-irradiated,
  too-hot, or solvent-mismatched cell is sterile. Where several chemistries qualify in different
  bands, **distinct biospheres may arise in distinct bands** (L1404).
- What it INSTANTIATES: a base microbial biosphere resting on **per-cell GPP** chosen from an explicit
  energy-source menu (L1409-1419) — the standing cohort Life already integrates.

**R2 — Complexity transition (L1640-1665).** Life *"does not climb a ladder toward mind"*; complexity
is **passive diffusion against a left wall** (L1640-1644). The complexity transition is *"like
abiogenesis, a **soft hazard integrated over alive-time**"* (L1649-1651), **gated by sustained
per-cell energy surplus** + a suitable medium, energy cost modulated by **surface gravity**, and —
for oxidative metabolism — **co-gated on accumulated free oxidant** (the oxygenation transition can be
rate-limiting; anaerobic routes replace the oxidant gate with the appropriate co-condition,
L1651-1660). "Sustained surplus" is a **leaky accumulator, not a resettable clock** — a boom-bust dip
dents but does not erase progress (L1661-1665). Parallel OR-paths, not a fragile AND-chain (L1686-1691).

**R3 — Focal lineage / diversification (L1665-1685, L622).** Diversification as branching populations —
a **slot-split in the fixed-K lineage array** once cell clusters are **isolated by habitability
barriers** and diverge past a criterion, each daughter carrying its own population reservoir
(L1665-1668). HGT (cross-slot trait exchange) tapers with complexity + trait distance to a low floor so
isolation outpaces exchange (L1669-1678). "Time to cross abiogenesis, complexity, **focal lineage**,
and mind is held by the versioned constants" (L622).

**R4 — Mind emergence (L1711-1726, L1640-1693).** *"When complexity does climb far enough, minds may
emerge — but rarely. Intelligence is the exception, not the trend."* Mind emergence is *"like
abiogenesis and the complexity transition before it, a **soft hazard integrated over alive-time**"*
(L1714-1717). Rarity is **the product of the gate-and-hazard chain** (complexity × oxidant × isolation
× the soft mind hazard, L1683-1685), NOT a directional bias. The three mind **types** (solitary / hive
/ diffuse) are **parallel paths with their own emergence route and their own draw** (L1719-1721,
L1783-1804): selected by group-level drivers (resource patchiness, communication bandwidth bounded by
the realized sense set, density). CRITICAL anti-tautology constraint: *"the rarity floor must hold even
with the upstream gates set at the loose end of their bands"* (L1722-1726).

**R5 — Civilization emergence (L2221-2239).** *"Civilizations arise not from crowding but from
**plenty**. The trigger is a **sustained per-cell energy/biomass surplus above maintenance** …
accumulated over the **influence-weighted territory**"* (L2223-2228). **Focal-species density is a
SECONDARY necessary condition, NOT the trigger** (density-at-capacity is the *famine/collapse*
condition — emergence and collapse read opposite cell states, so no run is funnelled into a
rise-and-immediate-fall arc, L2231-2234). Surplus → specialization → institutions / social complexity
/ cohesion, all group-level aggregates (L2234-2239). A mind-bearing, surplus-bearing focal lineage is
the precondition for a civilization (Senses-and-minds → Civilizations dependency).

**R6 — Capability / tool / knowledge progression (so Intelligence is DETECTABLE, P3).** A
threshold-group civilization with surplus runs the science/knowledge loop; *"a perceiving,
surplus-bearing civilization is never frozen forever at zero knowledge"* but it **terminates at a
gate-saturation fixed point** (L1956-1969). The census detects Intelligence via committed
`n_civ > 0` AND a capability popcount ≥ tool threshold OR confirmed-knowledge > 0 (D-070 item 1).

**The alive-window budget (L607-631).** The generic long-time trajectory is a slide toward death; the
alive-and-complexifying phase is a transient. *"For minds to appear at any honest rate, that transient
must stay open long enough for the chain of contingent steps to finish"* — the ratio of the alive-window
length to the **summed time-to-cross abiogenesis + complexity + focal lineage + mind** is held by the
versioned constants so the favorable sub-ensemble's window outlasts the gate chain (L617-631). This is
why each hazard is integrated **on the same clock as the engine that feeds it** (L626-627), why the
rates must be **calibratable levers** (this plan's lever design), and why the dead majority is the
intended outcome.

---

## 2. Gap analysis — what EXISTS vs what's MISSING, per rung (real file:line)

The Life/Senses/Civ engines were built and validated **only via `#[cfg(testonly)]` seeding**. The
production genesis path endows ZERO instantiable capacity, so every downstream rung is structurally
dead in `ages run`. Per rung:

### R0/R1 — Abiogenesis (the primary break)
- **EXISTS:** Life integrates a standing cohort with closed-form `accumulate`; births recruit
  `SEED_SLOT → LIVE_SLOT` via paired `transfer_population`; deaths `LIVE_SLOT → DEATH_SLOT`
  (`crates/engines/src/life.rs:127-133`, `:549-572`). An abiogenesis/complexity **beat** fires on the
  FIRST firing a cell's standing cohort crosses `ABIOGENESIS_THRESHOLD` from below
  (`life.rs:167`, `:628-634`). A GPP/habitability productivity map reads temp/radiation/nutrient
  (`life.rs:879-888`). A draw at `purpose_tag = LIFE_ABIOGENESIS = 3` is ALREADY issued — but
  **discarded** (`let _ = draw_unit(...)`, `life.rs:116`, `:630`).
- **MISSING (the root cause):** births DRAW from `SEED_SLOT`, but genesis sets **every** lineage slot
  to zero — `lineage_population: vec![CellArena::filled(zero); n_cells]`
  (`crates/world/src/state.rs:1374`; `seed_zero_stock` at `:1261`). Population is a **conserved**
  reservoir (`conserved_arm_magnitudes` sums all K slots, `state.rs:1438-1442`); Life only
  REDISTRIBUTES it (D-018/D-020). With `SEED_SLOT == 0`, `births = matured.min(reservoir) = 0`
  forever (`life.rs:789`), `standing` never rises, the beat never fires. **There is no abiogenesis
  HAZARD that injects the first live cohort** — the "beat" is a passive crossing detector, not an
  instantiator. The only seeder, `seed_lineage_population`, is `#[cfg(any(test, feature="testonly"))]`
  (`state.rs:1866-1873`) — off in production (D-074 verified: `ages run --seed 12345` → `n_civ:0`,
  sterile).

### R2 — Complexity transition
- **EXISTS:** the beat label channel (`ABIOGENESIS_BEAT_LABEL`, `life.rs:174`) and a `trophic` slot
  field (`state.rs` LineageSlot).
- **MISSING:** no committed **complexity** order parameter per slot/cohort; no sustained-surplus leaky
  accumulator gating a complexity hazard; no oxidant co-gate read from the Redox arm; no draw-modulated
  complexity transition. The "complexity threshold" today is a label on a population crossing, not a
  trait/complexity state transition.

### R3 — Focal lineage / slot-split
- **EXISTS:** the fixed-K per-cell `CellArena<Stock,K>` (`state.rs:1194`), `TraitVec`, dispersal
  (`life.rs:596-601`).
- **MISSING:** no slot-split transition (a complex cohort branching into two daughter distributions
  each with its own reservoir), no habitability-barrier isolation criterion, no HGT taper. No committed
  "focal lineage" marker the census/render reads.

### R4 — Mind emergence
- **EXISTS:** committed `mind_type: Vec<MindType>` per cell (`state.rs:1321`, genesis `MindType::None`);
  the Science engine (id 7/8) writes sense/body/metabolic descriptors when a biosphere exists
  (`crates/engines/src/science.rs`). The census reads `WorldState.mind_type` directly (census/lib.rs).
- **MISSING:** no production mind-emergence soft hazard that sets `mind_type` from `None` to
  {Solitary,Hive,Diffuse} on a complex focal cohort, gated by the group-level drivers + a per-type
  draw; no loose-end-of-band rarity-floor guard (L1722-1726). `mind_type` stays `None` because no
  upstream complex biosphere exists.

### R5 — Civilization emergence (the second hard break)
- **EXISTS — and this is the lever:** the civ engine ALREADY has a Dormant→Rising **activation**
  machine: a `CivPhase::Dormant` slot activates to `Rising` when `home_has_cohort(prev, civ)`
  (`crates/engines/src/civilizations.rs:960`, `:3450-3465`), stamping `founding_tick`
  (`:987-988`); `home_cell(civ) = civ % n_cells` (`:688-694`). Surplus drives Dormant→Rising→Mature
  (`:1003-1008`).
- **MISSING:** NO production path GROWS `n_civ` from 0. `n_civ` is set to 0 at genesis
  (`state.rs:1253`) and **no engine ever increments it** (verified: every civ-touching engine guards
  `if n_civ == 0 { return }` — `civilizations.rs:560`, `belief.rs:246`, `technology.rs:379/532`,
  `knowledge.rs:212`, `science.rs:307`). With `n_civ == 0` there are no Dormant slots to activate, so
  the entire P3 social layer is a no-op. **Civ-emergence = allocating a Dormant slot (growing `n_civ`)
  for a mind-bearing surplus cohort**, after which the existing activation machine takes over.
  Structural constraint: every per-(cell,civ) / per-civ SoA array is sized at genesis to
  `n_cells * n_civ` / `n_civ` (`state.rs:1327-1346`), all empty at `n_civ == 0`. Growing `n_civ`
  requires a single-owner WorldState method that resizes ALL these arrays coherently and is the SOLE
  `n_civ` mutator (encapsulation, §C analogue). `civ_ceiling = 64` (`constants/lib.rs:312`) is the cap.

### R6 — Capability / knowledge (Intelligence detectability)
- **EXISTS:** the full P3 capability/knowledge/belief loop runs WHEN `n_civ > 0` (validated via
  testonly). The classifier's Intelligence test reads `RenderState.global.n_civ > 0` + capability
  popcount / confirmed knowledge (`crates/classifier/src/lib.rs:228-238`).
- **MISSING:** only the upstream rungs. Once `n_civ` grows for a surplus mind-bearing cohort, this
  layer activates with no new wiring (the census Intelligence floor becomes meaningful — D-074 ACTION).

**Summary:** two structural genesis breaks (R1 zero SEED_SLOT, R5 zero `n_civ` with no grower) plus the
absent intermediate hazards (R2/R3/R4). The downstream P3 layers (R6) are wired and merely starved.

---

## 3. The conservation-correct design (NF-2) + determinism plan (NF-1)

The governing invariants (LEARNINGS §C, NF-2): **population is conserved**; the ONLY public mutator of a
conserved reservoir is a paired `transfer` (here `transfer_population`); reservoirs are established at
genesis; closure is checked per committed transition by the host; **NEVER clamp/rescale to pass**. Every
stochastic transition is **DRAW-modulated** (NF-1, no RNG) via a `DrawAddr` with a distinct frozen
`purpose_tag` (LEARNINGS §B / §G). The design below moves population between **reservoir roles** so the
Population global sum is invariant across every hazard, and instantiates non-conserved order parameters
(complexity, mind_type, n_civ slots) freely.

### 3.1 Reservoir topology (the conserved ledger)

Population already has three named slot roles per cell: `LIVE_SLOT=0`, `SEED_SLOT=1`, `DEATH_SLOT=K-1`
(`life.rs:127-133`). The conservation-correct injection is:

**Genesis endows a primordial uninstantiated capacity into `SEED_SLOT`** (the reproduction reservoir),
as a genesis CONSTRUCTOR (legitimate, D-010 — construction at t=0 is not a mid-run mutation). This is
the conserved genesis baseline (the "before" of the first closure check). Magnitude is a **lever**
(§4). No mid-run creation: every later rung MOVES quantity, never creates it.

Conserved transfers per rung (each a paired `transfer_population`, debits → credits, host closure-checked):

| Rung | Transfer (paired) | Debits | Credits | Gate | Draw `purpose_tag` |
|---|---|---|---|---|---|
| Genesis | `Stock::genesis` into `SEED_SLOT` | (external genesis source — t=0 baseline, no pair) | `SEED_SLOT` | n/a | n/a (constructor) |
| R1 Abiogenesis | `transfer_population((cell,SEED_SLOT),(cell,LIVE_SLOT), seed_amount)` | `SEED_SLOT` | `LIVE_SLOT` | habitability viable AND leaky-accumulator hazard fires vs draw | `LIFE_ABIOGENESIS` (existing, repurposed) |
| R1+ Growth | existing `SEED_SLOT → LIVE_SLOT` births (`life.rs:571`) | `SEED_SLOT` | `LIVE_SLOT` | productivity capacity | `LIFE_REPRO` (existing) |
| R2 Complexity | **non-conserved** order-parameter set (no population move) + optional `LIVE → COMPLEX_SLOT` if a distinct complex-cohort reservoir is adopted (see OD-1) | (—or `LIVE_SLOT`) | (—or `COMPLEX_SLOT`) | sustained-surplus accumulator + oxidant co-gate + hazard vs draw | `LIFE_COMPLEXITY` (new) |
| R3 Focal lineage | `transfer_population((cell,parent_slot),(cell,daughter_slot), split_fraction·standing)` | parent slot | daughter slot | isolation criterion + divergence + hazard vs draw | `LIFE_FOCAL` (new) |
| R4 Mind | **non-conserved** (`mind_type[cell] = …`) — sets an order parameter, no population move | — | — | complex focal cohort + group-drivers + per-type hazard vs draw | `LIFE_MIND_{SOL,HIVE,DIFF}` (new) |
| R5 Civ-emergence | **non-conserved** (grow `n_civ`, allocate a Dormant slot homed at `cell`) — no population move | — | — | mind-bearing + sustained territory-surplus accumulator + secondary density + hazard vs draw | `CIV_EMERGENCE` (new) |
| R6 Capability/knowledge | existing P3 (no new conserved arm — D-040) | — | — | `n_civ > 0` + surplus | existing P3 tags |

**Why this is conservation-correct:** R1/R1+/R3 are within-Population paired moves (sum invariant). R2
(if it adopts a complex reservoir) is a within-Population paired move; otherwise R2/R4 are purely
non-conserved order parameters. R5 grows `n_civ` (a count + non-conserved SoA), moving NO population —
the existing activation machine later moves population only through Life's existing routes. **No rung
adds a new `Invariant` or conserved arm** (D-018/D-040 — `conserved_arm_magnitudes()` stays the frozen
9, byte-identical; the audit gate at `state.rs:3152` must still pass). The genesis primordial charge
changes the Population genesis BASELINE but not the arm SET, so `conserved_arm_magnitudes` keys are
unchanged (the Population vector's genesis values differ — the byte-identity test for KEYS holds; any
test asserting genesis Population == 0 must be updated by the owning task).

### 3.2 The leaky-accumulator hazard discipline (NF-2 for non-conserved integrals)

The soft-hazard integrals (R1/R2/R4) and the sustained-surplus accumulators (R2/R5) are
**accumulated-over-time quantities** subject to the SAME paired, step-size-invariant discipline as a
conserved flux, **including the slow drain term** (L462-471). Concretely each is integrated by the
closed-form `accumulate` (`A(t+Δt)=A·exp(−λΔt)+r̄·(−expm1(−λΔt))/λ`, LEARNINGS §C) with:
- a SOURCE `r̄` = the per-step hazard rate while the precondition is favorable (the band-smoothed slope
  around the threshold — a rational sigmoid in the habitability margin, NOT a cliff);
- a DRAIN `λ` = the erosion rate (prebiotic intermediates erode as fast as they form — the sub-linear,
  finite-ceiling property L1381-1385, and the "dents but does not erase" property L1661-1665).
This makes the integral **sub-step-refinement invariant** (AC-MR-00): integrating at 1×/4×/16× sub-steps
agrees to ε_tol. The accumulator is a committed NON-conserved order parameter per cell (and per civ for
R5), genesis-zero. The hazard FIRES when the accumulated value crosses its band against the per-event
draw: `fired = accumulated_hazard > draw_unit(addr)` (or a CDF inversion — the existing belief-engine
pattern, `belief.rs:294/450`). Determinism: each accumulator is committed state advanced on the same
clock as Life/Civ; the draw is a pure function of the coordinate (NF-1).

### 3.3 Determinism / draw-address plan (NF-1, LEARNINGS §B/§G, L04)

Each new hazard gets its OWN frozen `purpose_tag` (non-overlapping, pinned forever). New tags needed:
`LIFE_COMPLEXITY`, `LIFE_FOCAL`, `LIFE_MIND_SOLITARY`, `LIFE_MIND_HIVE`, `LIFE_MIND_DIFFUSE` (per-type
own draw, L1719-1721), `CIV_EMERGENCE`. Each mind type having its own draw keeps the three paths
independent (a world reaches a mind by whichever its biology makes reachable; no type structurally
easier). `LIFE_ABIOGENESIS = 3` ALREADY exists as a reserved draw (`life.rs:116`) but is currently
DISCARDED — **repurposing it to actually GATE abiogenesis is a draw-schema change** (L04: adding/
removing/repurposing a draw bumps `draw_schema_version`). Adding the new hazard draws is likewise a
`draw_schema_version` bump (§5). The DrawAddr is built per (cell, purpose) exactly as `cell_addr`
(`life.rs:335-346`); R5's civ-emergence draw is keyed per (cell, civ_index) like the existing civ draws
(`DrawAddr.civ_index`). All draws are seed-addressed, no shared stream (AC-P0-04).

### 3.4 Single-writer ownership (D-018/D-040)

- **Life (id 6)** owns: the genesis primordial charge (the WorldState genesis ctor it calls is the
  world's, but Life is the sole RUNTIME mover of Population), abiogenesis (R1), complexity (R2), focal
  lineage (R3). All conserved moves ride the existing `transfer_population`. Life remains the SOLE
  Population mover (D-020).
- **Science/mind (id 7/8)** OR Life owns R4 mind_type — see OD-2. `mind_type` is currently a
  WorldState field the Science engine neighborhood writes; placing R4 there keeps Life focused on
  Population. Decision flagged.
- **Civilizations (id 10)** owns R5: it is the natural owner of `n_civ` growth (it already owns the
  Dormant→Rising activation). The `n_civ`-grow method is a single-owner WorldState method (§3.5) called
  ONLY by Civilizations.
- **No engine** adds a conserved arm; R6 is unchanged P3.

### 3.5 The `n_civ`-growth encapsulation (R5 structural requirement)

`n_civ` growth must NOT be an ad-hoc `next.n_civ += 1` (it would desync the per-(cell,civ) / per-civ SoA
arrays sized at genesis, `state.rs:1327-1346`). Add ONE single-owner WorldState method — e.g.
`WorldState::emerge_civilization(home_cell) -> Option<usize>` — that: (a) refuses past `civ_ceiling`
(returns `None`, NF-7); (b) increments `n_civ`; (c) **coherently resizes every per-(cell,civ) and
per-civ and per-pair SoA array** to the new dimensions, preserving existing entries and inserting the
new civ's genesis-EMPTY/Dormant defaults (`CivState::EMPTY` with `CivPhase::Dormant`,
`FOUNDING_TICK_UNFOUNDED`); (d) returns the new stable civ index. Because the new civ is **Dormant** and
homed at `home_cell` (the engine arranges `civ % n_cells == home_cell`, or the method records an
explicit home — see OD-4), the EXISTING activation machine (`civilizations.rs:960`) rises it next step
when its home cohort persists. This method moves NO conserved quantity (n_civ is a count; the SoA arrays
are non-conserved — D-044, `conserved_arm_magnitudes()` byte-identical). It is the SOLE `n_civ` mutator;
a guard test pins no other `n_civ =` write route exists in engines.

---

## 4. The levers (D-029 / D-071 lever-promotion)

Per D-071, the honest P5 fit tunes BANDS + LIVE substrate levers (`LiveTableField`) + symbolic
constants, and an unreachable band is resolved by **promoting a SourceConst → `LiveTableField`**
(D-029-style lever-promotion loop), NOT by widening the band. The emergence rates MUST be calibratable
so the census lands in the AC-P5 bands. Promote these from module-`const` SourceConst to
`LiveTableField` levers (each a new `ConstantsTable` field the engine READS — note: today engines
hardcode consts and do NOT read the table, D-028; **wiring the table read into the engine IS part of
each lever-promotion task** — this is the D-028 "wiring the table into engine physics is a P5
calibration task" debt being paid):

| Lever | What it controls | Why a lever (not fixed) |
|---|---|---|
| `genesis_primordial_charge` | the SEED_SLOT genesis endowment per cell | sets the ceiling of how much life a world CAN instantiate; directly scales the Microbial fraction |
| `abiogenesis_rate` (r̄) + `abiogenesis_drain` (λ) | R1 hazard source + erosion | tunes the Microbial onset fraction + the marginal-world finite ceiling (L1381) |
| `abiogenesis_band_center` / `_halfwidth` | the habitability-margin band the hazard smooths around | the smooth-band, no-cliff property (L1377-1378) |
| `complexity_rate` + `complexity_drain` + `oxidant_gate_level` | R2 | tunes the complex-biosphere fraction (rate-limiting oxygenation, L1656) |
| `focal_split_rate` / `isolation_criterion` | R3 | tunes focal-lineage incidence |
| `mind_rate_{solitary,hive,diffuse}` + `mind_band_center` | R4 (per-type) | **the most-constrained, last-tuned DoF** (L1722-1723); the AC-P5-03 per-path parity floors + the loose-end-of-band rarity guard (L1724-1726) |
| `civ_emergence_rate` + `civ_surplus_accumulator_drain` + `civ_density_secondary_threshold` | R5 | tunes the Intelligence floor (D-070 item 1, ≥1/512) |

**Fixed SourceConst (NOT levers)** — structural/qualitative, not rate-determining: the slot roles
(`LIVE/SEED/DEATH_SLOT`), the OR-path topology, the band-RANK maps, `civ_ceiling` (a cap, already a
table field), the senses/body-plan menus. Per D-071 a band proven unreachable in T-census triggers
promotion of the next SourceConst on the offending rung; this lever set is the initial promotion batch.

Each lever is registered in `crates/feasibility/src/ledger.rs` as `Actuation::LiveTableField(field)`
(the D-028 mechanism, `ledger.rs:239/276/993`) so the P5 solver can sweep it; the AC-P5-06
`EmptyRegion` arm (D-071 ACTION / T11) reports an unreachable band as a design fault to be fixed by the
next promotion, never a band relax.

---

## 5. Schema / version impact

Per the split-version gate (NF-6, D-072) there are three independent axes. Honest assessment:

- **`draw_schema_version` — MUST BUMP.** Repurposing the discarded `LIFE_ABIOGENESIS` draw to actually
  gate abiogenesis, and adding `LIFE_COMPLEXITY` / `LIFE_FOCAL` / `LIFE_MIND_*` / `CIV_EMERGENCE`
  draws, adds/repurposes draws (LEARNINGS L04, §B AC-P0-04). This is unavoidable — the ladder is
  inherently stochastic-deterministic and needs seed-addressed draws. The bump is a one-line const
  change + the version-pin test; it perturbs the reproduce identity (expected — a new mechanism), NOT
  the build identity. Owned by a single schema task (§6 M7E-SCHEMA), declared once, all hazard tasks
  consume the new tags.
- **`constants_content_fp` — MUST MOVE (constants_schema_version bump 6→7).** The new emergence levers
  (§4) are NEW `ConstantsTable` fields with no existing home (gate_bands is a fixed-length basis for the
  existing gate sensitivities; caps are integer caps). APPEND-only + bump per the §G/D-072 mechanical
  checklist: extend `canonical_bytes` in frozen field order, update the length-assert literal, the
  version-pin (`==6 → ==7` — note T6 of the parallel census effort bumps 5→6 first; M7E coordinates to
  bump AFTER, landing at 7, or batches with T6 — see OD-5), update `decode_canonical` mirror + the
  history block. PREFER batching all emergence levers into ONE append to minimize churn.
- **`feed_schema_version` — NO BUMP.** The committed fields the census reads for the new outcomes
  (`mind_type`, `n_civ`, capability via RenderState) ALREADY exist and are ALREADY projected (or read
  directly off WorldState by the census, census/lib.rs:30-38). The new complexity/accumulator order
  parameters are WorldState-INTERNAL (not emitted to the feed), exactly like the existing P3-deepen SoA
  (D-044). So `feed_schema_version` is UNCHANGED (NF-6). **Flag:** if R2/R3 need a committed
  complexity/focal marker the census must read AND it is not derivable from existing committed fields, a
  feed bump would be needed — prefer deriving from existing committed state (the D-073 pattern) to avoid
  it. Decision OD-6.

Net: `draw_schema_version` bumps once, `constants_schema_version` bumps once (6→7, batched). The genesis
primordial charge is a genesis-construction change, NOT a schema change (it reuses the existing
Population reservoir; the genesis baseline value changes via the new lever read — D-072 split gate:
constants axis moves, draw/feed handled above).

---

## 6. The task graph (milestone "M7", BACKLOG schema)

Collision hazards (single-owner / serialized, never two `parallel_safe` sharing a writable file):
`crates/engines/src/life.rs`, `crates/world/src/state.rs` (genesis + the n_civ-grow method),
`crates/engines/src/civilizations.rs`, `crates/feasibility/src/ledger.rs`,
`crates/constants/src/lib.rs`. The plan serializes all `state.rs` and all `life.rs` edits.

```json
[
  {
    "id": "M7E-SCHEMA",
    "milestone": "M7",
    "title": "Draw-schema + constants-table substrate for the emergence ladder",
    "job_to_be_done": "Bump draw_schema_version (repurpose LIFE_ABIOGENESIS + reserve the new hazard purpose_tags: LIFE_COMPLEXITY, LIFE_FOCAL, LIFE_MIND_SOLITARY/HIVE/DIFFUSE, CIV_EMERGENCE). APPEND the §4 emergence-lever fields to ConstantsTable (provisional values) + bump constants_schema_version (6->7 batched after the census T6 5->6, or coordinate a single 5->7) per the D-072 mechanical checklist; pre-declare the purpose_tag consts as a frozen block. Touches constants/src/lib.rs ONLY for the table; declares the tag consts that life.rs/civilizations.rs will consume. NO hazard LOGIC here.",
    "files_owned": ["crates/constants/src/lib.rs"],
    "dependencies": [],
    "role": "fixer",
    "required_experts": ["EX-RUST", "EX-CAL"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "draw_schema_version is bumped by exactly one; the version-pin test updated; build --all-targets green",
      "constants_schema_version bumped, canonical_bytes extended append-only, length-assert + decode_canonical mirror + history updated; the byte-length assert passes",
      "the new emergence-lever fields exist on ConstantsTable with documented PROVISIONAL values (D-006)",
      "feed_schema_version UNCHANGED; conserved_arm_magnitudes() unchanged (no arm added)",
      "determinism NF-1 + conservation NF-2 preserved (no logic added — substrate only)"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-GENESIS",
    "milestone": "M7",
    "title": "Genesis primordial SEED_SLOT charge + the n_civ-growth encapsulation method",
    "job_to_be_done": "In crates/world/src/state.rs: (a) endow each cell's SEED_SLOT with a genesis primordial charge (Stock::genesis) read from the new lever (default provisional), as a t=0 CONSTRUCTOR (D-010) — the conserved Population genesis baseline; (b) add WorldState::emerge_civilization(home_cell)->Option<usize>: the SOLE n_civ mutator, refuses past civ_ceiling, coherently resizes ALL per-(cell,civ)/per-civ/per-pair SoA arrays preserving entries + inserting Dormant/EMPTY defaults, returns the new stable index. Update genesis tests that assert Population==0 / n_civ-grow impossibility.",
    "files_owned": ["crates/world/src/state.rs"],
    "dependencies": ["M7E-SCHEMA"],
    "role": "fixer",
    "required_experts": ["EX-CONS", "EX-RUST", "EX-POL"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "genesis SEED_SLOT carries the lever-set primordial charge; conserved_arm_magnitudes() Population vector reflects it; the host per-transition closure check passes on a from_header world (NF-2)",
      "emerge_civilization is the ONLY route that mutates n_civ; a trybuild/guard test pins no other engine-reachable n_civ write; resizing keeps every SoA array length-coherent (n_cells*n_civ / n_civ / n_civ*n_civ) with existing entries preserved",
      "emerge_civilization past civ_ceiling returns None (NF-7); the new civ is Dormant + EMPTY + FOUNDING_TICK_UNFOUNDED",
      "seed_lineage_population stays #[cfg(testonly)]; no testonly symbol enters production (cargo tree -p ages-cli -e features | grep testonly empty)",
      "production ages run now genesis-endows instantiable capacity (SEED_SLOT > 0) non-vacuously; determinism NF-1 + conservation NF-2 preserved"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-ABIOGENESIS",
    "milestone": "M7",
    "title": "R1 abiogenesis soft hazard (the primary fix) in Life",
    "job_to_be_done": "In crates/engines/src/life.rs: add the habitability-gated, leaky-accumulator abiogenesis hazard. A committed per-cell hazard accumulator (genesis-zero, integrated by accumulate with source=abiogenesis_rate*habitability_margin, drain=abiogenesis_drain — sub-linear finite ceiling). When the accumulated hazard crosses its band vs draw_unit(LIFE_ABIOGENESIS) AND the cell is habitability-viable (temp/solvent/pressure/light/radiation_dose window, L1397-1404), MOVE a seed_amount SEED_SLOT->LIVE_SLOT (paired transfer_population) — instantiating the first cohort. Read the new levers. The existing growth/beat then takes over.",
    "files_owned": ["crates/engines/src/life.rs"],
    "dependencies": ["M7E-GENESIS", "M7E-SCHEMA"],
    "role": "fixer",
    "required_experts": ["EX-BIO", "EX-CONS"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "the hazard accumulator is integrated by closed-form accumulate (NOT Euler) and is sub-step-refinement invariant to eps_tol (AC-MR-00); a habitability-marginal world lingering near the band earns sub-linear, finite cumulative probability (L1381-1385)",
      "the abiogenesis instantiation is a paired SEED_SLOT->LIVE_SLOT transfer_population (Population closes per transition); a too-irradiated/too-hot/solvent-mismatched cell never instantiates (habitability gate)",
      "the LIFE_ABIOGENESIS draw genuinely GATES the transition (a different seed yields a different yes/no); ensemble over seeds yields a graded life-onset fraction (not 0%, not 100%)",
      "production ages run (no testonly) now reaches the Microbial rung non-vacuously: a real-seed sweep shows >0% and <100% life-onset (D-074 inversion of the 0% finding)",
      "determinism NF-1 + conservation NF-2 preserved (per-cell coordinate draw; per-transition closure)"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-COMPLEXITY",
    "milestone": "M7",
    "title": "R2 complexity transition + R3 focal-lineage slot-split in Life",
    "job_to_be_done": "In crates/engines/src/life.rs (serialized AFTER M7E-ABIOGENESIS): add the sustained-surplus leaky accumulator (fills on per-cell energy surplus above maintenance, drains on lapse, dents-not-erases L1661-1665), oxidant co-gate (read Redox arm READ-ONLY), and the complexity soft hazard vs draw_unit(LIFE_COMPLEXITY) setting a committed complexity order parameter; and the focal-lineage slot-split (a complex cohort branches into a daughter slot via paired transfer_population once an isolation criterion + divergence is met, vs draw_unit(LIFE_FOCAL)). OR-path topology (parallel routes, L1686-1691). Read the new levers.",
    "files_owned": ["crates/engines/src/life.rs"],
    "dependencies": ["M7E-ABIOGENESIS"],
    "role": "fixer",
    "required_experts": ["EX-BIO", "EX-CONS"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "the sustained-surplus + hazard accumulators are accumulate-integrated + sub-step invariant (AC-MR-00); a single boom-bust dip dents but does not zero progress (L1661-1665)",
      "complexity is co-gated on accumulated oxidant where oxidative (a pre-oxygenation world can hold high GPP without crossing — L1656); anaerobic OR-path reachable",
      "the focal slot-split is a paired within-Population transfer (parent->daughter slot), each daughter carrying its own reservoir; Population closes per transition",
      "production ages run reaches the complex/focal rung non-vacuously on a sub-ensemble (most worlds stay microbial — L1692); determinism NF-1 + conservation NF-2 preserved"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-MIND",
    "milestone": "M7",
    "title": "R4 mind-emergence soft hazard (per-type) setting mind_type",
    "job_to_be_done": "Add the mind-emergence soft hazard: on a complex focal cohort, integrate a per-type leaky-accumulator hazard and, vs the per-type draws (LIFE_MIND_SOLITARY/HIVE/DIFFUSE), set committed mind_type[cell] from None to {Solitary,Hive,Diffuse}. Type selected by group-level drivers (resource patchiness, communication bandwidth bounded by the realized sense set, density — L1783-1804); the diffuse condition is a parallel OR (L1795-1799). Owner = the Science/mind engine module (id 7/8) OR Life — resolve per OD-2; this task owns whichever single file. Read the mind_rate_* levers.",
    "files_owned": ["crates/engines/src/science.rs"],
    "dependencies": ["M7E-COMPLEXITY"],
    "role": "fixer",
    "required_experts": ["EX-COG", "EX-BIO"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "mind_type transitions None->{Solitary,Hive,Diffuse} only on a complex focal cohort, each type via its OWN draw + own emergence route (no type structurally easier — L1719-1721)",
      "the three types are each reachable (AC-P5-03 per-path parity); a touch/thermo-only lineage biases solitary, chemoreception alone can carry hive/diffuse (not starved by a dead dynamo — L1792-1794)",
      "mind emergence is a soft hazard integrated over alive-time + sub-step invariant; the rarity floor holds even with upstream gates at the LOOSE end of their bands (L1722-1726 anti-tautology)",
      "production ages run reaches a mind on only a thin fraction of worlds (intelligence is the exception — L1713); determinism NF-1 + conservation NF-2 preserved (mind_type is non-conserved; no population move)"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-CIV-EMERGENCE",
    "milestone": "M7",
    "title": "R5 civilization emergence — grow n_civ for a mind-bearing surplus cohort",
    "job_to_be_done": "In crates/engines/src/civilizations.rs: add the civ-emergence trigger — a sustained per-cell energy/biomass surplus-above-maintenance accumulator over the (proto-)influence territory (L2223-2228), with focal-species density as a SECONDARY necessary condition (NOT the trigger — L2231-2234), gated on a mind-bearing cohort (mind_type != None at the home cell). When it fires vs draw_unit(CIV_EMERGENCE) and n_civ < civ_ceiling, call WorldState::emerge_civilization(home_cell) to allocate a Dormant slot; the existing Dormant->Rising activation machine (civilizations.rs:960) rises it next step. Read the civ_emergence_* levers. NO population move (n_civ growth is non-conserved).",
    "files_owned": ["crates/engines/src/civilizations.rs"],
    "dependencies": ["M7E-MIND", "M7E-GENESIS"],
    "role": "fixer",
    "required_experts": ["EX-POL", "EX-CONS"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "the surplus accumulator is accumulate-integrated + sub-step invariant; emergence reads surplus (plenty), collapse reads density-at-capacity (famine) — opposite cell states, no rise-and-immediate-fall funnel (L2231-2234)",
      "civ-emergence fires ONLY on a mind-bearing surplus cohort and calls emerge_civilization (the sole n_civ grower); the new Dormant civ then activates via the EXISTING machine with no new activation code",
      "conserved_arm_magnitudes() stays byte-identical (n_civ growth + SoA resize are non-conserved — D-040/D-044); no new arm",
      "production ages run reaches n_civ>0 (and thence the P3 capability/knowledge loop) on a thin fraction of worlds — the Intelligence floor (D-070 item 1) becomes meaningful; determinism NF-1 + conservation NF-2 preserved"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-LEVERS",
    "milestone": "M7",
    "title": "Promote the emergence rates to LiveTableField levers in the ledger",
    "job_to_be_done": "In crates/feasibility/src/ledger.rs: register the §4 emergence levers as Actuation::LiveTableField(field) DoFs (the D-028 mechanism) so the P5 solver can sweep them, and wire the AC-P5-06 EmptyRegion arm (D-071) over the real census chain so an unreachable Microbial/Intelligence band triggers the lever-promotion loop, NOT a band relax. Confirm each engine actually READS the lever from ConstantsTable (the D-028 table-into-engine wiring is done in the hazard tasks; this task asserts the DoF<->field<->engine-read chain is live).",
    "files_owned": ["crates/feasibility/src/ledger.rs"],
    "dependencies": ["M7E-ABIOGENESIS", "M7E-COMPLEXITY", "M7E-MIND", "M7E-CIV-EMERGENCE"],
    "role": "fixer",
    "required_experts": ["EX-CAL"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "each emergence rate is a LiveTableField DoF the solver can perturb; perturbing it genuinely moves the realized census trajectory (non-inert — contra the D-028 7-inert-lever finding)",
      "the AC-P5-06 EmptyRegion arm is wired over the real chain; an unreachable band yields EmptyRegion (a design fault to fix by the next promotion), never an auto-widen",
      "determinism NF-1 + conservation NF-2 preserved (levers tune rates, not conservation)"
    ],
    "retries_remaining": 3,
    "status": "pending"
  },
  {
    "id": "M7E-INTEGRATION",
    "milestone": "M7",
    "title": "End-to-end ladder integration smoke + census re-run (non-vacuous distribution)",
    "job_to_be_done": "A no-testonly integration harness that runs production ages run / the census chain over a frozen seed sweep at grid 64 and asserts the FULL outcome range is now reachable: a graded Dead/Microbial split, complex/focal on a sub-ensemble, mind on a thin fraction, n_civ>0 + capability on a thinner fraction. Confirm 100%-Dead (D-074) is INVERTED. Report the realized fractions to the orchestrator so the W2 ledger/constants calibration (T6) can tune the levers into the AC-P5 bands. NO band freeze here.",
    "files_owned": ["harness/census/tests/ladder_integration.rs"],
    "dependencies": ["M7E-LEVERS"],
    "role": "verifier",
    "required_experts": ["EX-REC", "EX-CAL"],
    "parallel_safe": false,
    "acceptance_criteria": [
      "a frozen-seed sweep at grid 64 shows life-onset >0% and <100% (D-074 0%-Dead finding inverted) and at least one seed each reaching complex, mind, and n_civ>0",
      "the run is byte-reproducible across re-runs (NF-1); the census is a pure function of the corpus",
      "no testonly symbol in the production chain (cargo tree -p ages-cli -e features | grep testonly empty); conserved_arm_magnitudes() unchanged",
      "realized fractions reported for T6 lever calibration; determinism NF-1 + conservation NF-2 preserved"
    ],
    "retries_remaining": 3,
    "status": "pending"
  }
]
```

---

## 7. Wave grouping + integration with the rest of M7

The tasks are a near-linear dependency chain (each rung depends on the one below + the shared schema),
so parallelism is limited by the `life.rs` / `state.rs` single-owner serialization. Waves:

- **W-E0 (substrate):** `M7E-SCHEMA` → `M7E-GENESIS`. Serialized (different files, but GENESIS reads
  SCHEMA's new fields). Must land first — everything reads the new draws + levers + genesis charge.
- **W-E1 (Life rungs, serialized on life.rs):** `M7E-ABIOGENESIS` → `M7E-COMPLEXITY`. Strictly serial
  (same file, dependent logic).
- **W-E2 (mind):** `M7E-MIND` (owns science.rs — parallel-safe vs life.rs is moot since it depends on
  COMPLEXITY).
- **W-E3 (civ):** `M7E-CIV-EMERGENCE` (owns civilizations.rs; depends on MIND + GENESIS).
- **W-E4 (calibration substrate):** `M7E-LEVERS` (owns ledger.rs; depends on all hazard tasks).
- **W-E5 (integration):** `M7E-INTEGRATION` (owns a new harness test; depends on LEVERS).

**Integration with the broader M7/P5 effort (D-070/D-071/D-074):** the census MAJOR-fix + re-review
and the AC-P5 band/floor freeze come AFTER this ladder produces a real distribution. Sequencing:
1. THIS ladder family (W-E0..W-E5) lands → production runs now produce a non-vacuous Dead→…→Intelligence
   distribution.
2. THEN the census harness re-runs over the frozen corpus and the P5 fit (T2/T3/T4/T6) calibrates the
   §4 levers (W2 ledger/constants) so the realized census lands in the AC-P5-01 outcome bands +
   AC-P5-02 rarity floors. Per D-074, T6 must NOT freeze `census_grid_cells` "as the fix" and the
   Microbial/Intelligence floors stay DEFERRED-with-EmptyRegion until the abiogenesis lever exists —
   which this family delivers. The thermal/tectonic/transient-climate coordinates (already reachable)
   can be graded in parallel.
3. The lever-promotion loop (D-071 ACTION / `M7E-LEVERS`) handles any band that remains unreachable
   after calibration: promote the next SourceConst on the offending rung, never widen.

---

## 8. Risks / open decisions (propose defensible defaults)

- **OD-1 — Complexity reservoir topology.** Does R2 move population into a distinct `COMPLEX_SLOT`
  reservoir, or set a non-conserved per-cohort complexity order parameter alongside the existing
  LIVE/SEED/DEATH slots? **Default: a non-conserved committed complexity order parameter per slot/cell**
  (no extra reservoir slot — keeps K + the conservation ledger unchanged, simplest, conservation-safe;
  complexity is a TRAIT of the standing cohort, not a separate population). Adopt a complex reservoir
  only if the focal slot-split (R3) needs a distinct complex-cohort stock. RESOLVE before M7E-COMPLEXITY.

- **OD-2 — R4 mind ownership: Science (id 7/8) vs Life (id 6).** `mind_type` is a WorldState field the
  Science/mind engine neighborhood owns; placing R4 there keeps Life focused on Population and matches
  the §Senses-and-minds layering. **Default: Science engine owns R4** (M7E-MIND owns science.rs). If the
  mind hazard needs Population moves (it does not — mind_type is non-conserved), revisit. RESOLVE before
  M7E-MIND; if reassigned to Life, serialize M7E-MIND onto life.rs after M7E-COMPLEXITY.

- **OD-3 — Committed complexity/focal markers vs feed schema.** If the census must read a committed
  complexity/focal-lineage signal not derivable from existing committed fields, a `feed_schema_version`
  bump is forced. **Default: derive census readouts from existing committed fields** (mind_type, n_civ,
  capability, biomass/epoch-class) — the D-073 derive-in-the-reader pattern — to keep
  feed_schema_version UNCHANGED. RESOLVE before M7E-COMPLEXITY / the census re-run.

- **OD-4 — Civ home-cell binding.** `home_cell(civ) = civ % n_cells` (civilizations.rs:688) ties a civ's
  home to its index. To home a new civ at the cell where the mind-bearing surplus cohort is,
  `emerge_civilization` must either (a) allocate at an index `i` with `i % n_cells == home_cell` (may
  skip indices), or (b) record an explicit per-civ home cell (a new per-civ field). **Default: (b) an
  explicit per-civ home-cell field** (cleaner, no index gaps, no civ_ceiling waste); update
  `home_cell` to read it. RESOLVE in M7E-GENESIS (it owns state.rs).

- **OD-5 — Constants schema bump ordering vs the census T6 (5→6).** The parallel census effort's T6
  bumps `constants_schema_version` 5→6 (D-072). This emergence family also appends fields. **Default:
  M7E-SCHEMA coordinates to land its append AFTER T6 (landing at 7), OR — preferably — the orchestrator
  batches both appends into ONE 5→7 bump** to minimize canonical_bytes churn + version-pin edits. Flag
  to the orchestrator for sequencing. RESOLVE at scheduling time.

- **OD-6 — Calibration feasibility (the whole-game risk).** The alive-window budget (L607-631) requires
  the favorable sub-ensemble's window to outlast the SUMMED gate chain (abiogenesis + complexity + focal
  + mind). If the existing engine physics (hardcoded consts, D-028) closes the alive-window too fast,
  NO emergence-rate lever can clear the Intelligence floor (an EmptyRegion that lever-promotion on the
  EMERGENCE rungs alone cannot fix — it would require promoting a DEPLETION/re-injection const on the
  Life/Geology/Climate persistence side). **Default: M7E-INTEGRATION reports the realized alive-window
  vs summed gate-crossing time (the census already logs alive-time + per-gate crossing tick,
  census/lib.rs:18-20); if the Intelligence floor is unreachable, escalate a DECISION to promote a
  persistence-side lever (alive-window) — D-071 lever-promotion extended to the alive-window budget.**
  This is the highest-risk open item; surface it early.

- **OD-7 — Re-opening accepted P1/P3 engines (D-074 SCOPE FLAG).** This family edits accepted, tested
  engines (life.rs, civilizations.rs, science.rs) and the genesis (state.rs). Risk: regressing the
  accepted testonly-validated behavior. **Mitigation: every hazard is ADDITIVE behind its lever — a
  zero/neutral lever value must reproduce the pre-M7 byte-identical behavior** (the D-016/F-M5
  genesis-identity pattern: n_civ=0 / mind_type=None / zero-charge ⇒ byte-identical), so the accepted
  tests stay green at the neutral operating point and the new behavior is gated on the non-zero lever.
  Each task's AC includes the byte-identity-at-neutral check.

- **OD-8 — Determinism of `n_civ` growth + SoA resize.** Resizing per-(cell,civ) arrays mid-run on a
  growth event must be deterministic + preserve existing entries exactly (a reorder would perturb every
  downstream civ draw via `cell*n_civ+civ` re-indexing). **Default: emerge_civilization APPENDS the new
  civ at the highest index (stable indices never reorder); the re-index of per-(cell,civ) arrays is a
  deterministic re-pack preserving (cell,civ)->value.** Pin with a determinism test. RESOLVE in
  M7E-GENESIS.
