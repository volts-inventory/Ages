# Ages — SPEC.md

> **The single testable contract.** This distills the design docs
> (`README.md`, `REQUIREMENTS.md`, `REQUIREMENTS-TUI.md`, `docs/architecture-build-plan.md`,
> `docs/engine-diagram.md`); it never contradicts them. Where they are deliberately conceptual
> (the relation grammar, the foundations menu, the calibration constants), this SPEC says so and
> defers. Grade every milestone against §6 (acceptance criteria) and §7 (smoke path).
> Determinism is scoped **per build / platform / version** throughout — never absolute cross-machine.

---

## 1. Product summary & vision

Ages is a **deterministic, qualitative, single-world planetary simulation across deep time** —
from accretion through interior, climate, geology, the origin and evolution of life, senses,
minds, science, belief, and civilizations. It is **run-and-watched, not played**: a seed plus a
versioned constants header is expanded into a world, the engines advance it under a multi-rate
scheduler, and the resulting canonical record is told as a live dashboard and as prose. It is
**conceptual at planetary scale** — aggregate, per-cell, never per-individual — aiming at
plausibility and *range*, not numerical fidelity to any real planet. It is **terminal-only,
offline, and contains no machine learning, no language model, and no network**: every world and
every history is a reproducible function of `(seed, constants, build)`. The non-negotiable
property (D-104) is that **every seed expands into a habitable world that originates life and
develops at least one civilization**: the GUARANTEE is habitability + life + a developing civ on
every seed; the RANGE lives in the world's CHARACTER and the civilizations' TRAJECTORIES — geography,
timing, rise/fall, tech paths (the *how*), never in *whether* life/civ appears (they always do). This
guarantee is achieved by **deterministic lever/world-gen forcing**, NOT by weakening determinism
(NF-1) or conservation (NF-2), which are unchanged. The older rare-census property — most worlds die
or stay simple, with the spectacular extremes each at an honest, calibrated rate — is preserved as
the **opt-in `--realistic` mode**, not the default.

---

## 2. Domains detected

| Domain | Where it lives |
|---|---|
| Astrophysics (stellar evolution, orbits, XUV, tides, Milankovitch) | Star (1), Interior (2) |
| Geophysics (heat budget, tectonics, dynamo, differentiation) | Interior (2) |
| Climate science (energy balance, greenhouse, escape, radiation dose, sea level) | Climate (3) |
| Geochemistry (C/N/O2 redox loops, weathering, volatile delivery, nutrients) | Geology (4) |
| Evolutionary biology / ecology (cohort demography, traits, trophic webs, disease) | Life (5) |
| Cognition (senses, manipulators, mind types: solitary/hive/diffuse) | Senses & Minds (6) |
| Philosophy of science / epistemology (discovery, being wrong, anomaly) | Science (7) |
| Anthropology / culture (worldview, religion, dogmatism, cultural distance) | Belief (8) |
| Political economy of civilizations (influence, trade/war, collapse, succession) | Civilizations (9) |
| History of technology (capability = subgraph × manipulator × resource; back-action) | Technology (10) |
| Procedural narrative (inheritance, myth, archetype labels, tellings) | Knowledge (11), tellings |
| Deterministic-simulation architecture & numerics | Foundations (RNG, grid, conservation, scheduler) |
| Event-sourced record / streaming | Record (12), NDJSON feed |
| TUI / interaction | Dashboard, narrator (REQUIREMENTS-TUI) |

---

## 3. Core data models (conceptual)

### 3.1 Header — the complete & only run-determining input
A **schema-versioned struct** (no loose constant may escape it). Fields:

| Group | Contents |
|---|---|
| Seed | the single `u64` (or addressing primitive) |
| Calibration table | P5 gate-sensitivity band centers/widths; per-extreme & per-late-fork own-band constants; seed-prior spreads |
| Scheduler | epoch-classifier thresholds + hysteresis widths (incl. outer/pre-shrink band); accumulator λ values; step-floor; per-epoch sub-step counts |
| RNG | **draw-schema version** |
| Grid | cell count `N_cells` |
| Reduction | fixed parallel-reduction **partition count** (header-recorded, not CPU-detected) |
| Order | fixed engine order (1→12) + intra-macro-step nesting order |
| Fingerprints | **constants-content fingerprint** (hash over canonical serialization of constant *values*); **build/platform fingerprint** |
| Feed | **record/feed/projection schema version** (separate identity axis — layout only) |

Four non-seed identity axes, each keyed to exactly one perturbation: **draw-schema** (draw add/remove/repurpose), **constants-content** (a constant value), **build/platform** (binary/machine), **feed-projection** (event-field or keyframe-layout change). See §5 split version gate.

### 3.2 WorldState — per-cell structure-of-arrays + bounded entities
- **Per-cell SoA** keyed by stable cell index (the equal-area grid is the only geography; no resolution below the cell). Per-civ arrays keyed by stable civ index.
- **Traits** = fixed-bin frequency vectors over a pre-enumerated versioned basis (never a growing discrete set; no runtime-created axis).
- **Biosphere** = per-cell **fixed-K lineage-slot array** (each slot = trait-distribution + its own population reservoir + trophic level; speciation = slot split, merge-least-distinct-pair when full).
- **Knowledge graph** = per-(cell, civ) **fixed-capacity arena**: node array (len = live-hypothesis cap H) + edge array + derived-channel slots; refs are small-int indices, never pointers. Memory product `N_cells × N_civ × (MAX_NODES + MAX_EDGES + MAX_DERIVED_CHANNELS)` is a real sizing constraint.
- **Notable figures** = hard-capped array, length = global concurrent ceiling; each slot `Live(state) | Retired(record_ref)`; per-civ + global ceilings enforced by array bounds, not counters; full ⇒ promotion blocked → `promotion-deferred` event.

### 3.3 Conserved reservoirs (named; paired debit/credit only)
| Invariant | Named arms (summed across all) |
|---|---|
| Energy | interior thermal-energy reservoir (Interior); orbital/spin-energy reservoir (Star); radiogenic-inventory reservoir; tidal heat = paired Star→Interior transfer (Interior-owned, evaluated once) |
| Angular momentum | spin-L arm + orbital-L arm + per-companion source/sink arms |
| Carbon | atmospheric CO2 + standing organic/biomass + biogenic-CH4 + buried-organic-carbon + crust/mantle carbonate |
| Nitrogen | atmospheric + biological + crustal + mantle |
| Redox (electron-equivalents, signed) | atm O2 (+) + reduced-gas + per-cell reduced-crust (−) + per-cell oxidized-mineral (0) + **buried-organic-carbon arm** (−), minus escape + delivery |
| Volatile / solvent | named per-species stocks − escape (terminal) + exogenous delivery (paired credit) |
| Phosphorus / nutrient | per-cell available + buried-nutrient stocks (share a sign; depletion routes to buried-nutrient, never terminal) |
| Population | sum over per-cell lineage-slot population reservoirs (sole sink for ALL death) |

Cross-tier shared reservoirs (atm carbon, biogenic O2 + oxidized-mineral, reduced-gas, deep mantle volatile/N) are **fine-tier owned**: fast tier accumulates integrated amount over N_sub; slow tier applies the **bit-identical** matching debit/credit at macro-step commit (deferred paired transfer).

### 3.4 Record / feed
Canonical **event-and-keyframe stream**, **sparse** (not a dense per-step dump). Normative **NDJSON**: one JSON object per newline-terminated UTF-8 line, header object leading, keyframes inline as a typed event, events in emit order. Live feed and on-disk record are **one shared projection function** (no dual-write). Keyframes carry committed render-state (incl. committed epoch class) but **exclude scheduler/pending-integration state** → re-render only, never a reproduce restart point. Engine 12 emits the in-memory value (incl. the **development-character/archetype label** field); persistence + backpressure + tellings live at the edge.

---

## 4. Features / flows by engine and phase

Each engine is a pure transform invoked by the scheduler; it reads prev-committed state via `&`, writes disjoint new arrays via `&mut`, draws from coordinate RNG, and moves quantity only via the paired `transfer` primitive.

### P0 — Determinism substrate
| Module | Job-to-be-done |
|---|---|
| Numerics / RNG | Stateless coordinate-addressed draws; seed→prior quantile expansion under pinned libm/FP; canonical reductions (N_cells-keyed pairwise tree / integer) |
| Cell grid | Equal-area tessellation; stable cell index; fixed neighbor order; per-cell area |
| Conservation | Single `pub transfer` (only stock mutator); terminal sinks; read-only tolerance assertion; positivity-admissibility test feeding scheduler |
| Scheduler | Master clock; macro/fine nesting; epoch classifier + hysteresis; step-size policy + coupling-CFL ceiling; drives fixed order under read-old/write-new |
| Record format + classifier | Sparse event/keyframe format with header; trivial record→outcome-class classifier |
| Placeholder engine | Move a quantity by paired flux so the substrate can be exercised end-to-end |

### P1 — Lower-half world engines (slow→intermediate→fast)
| Engine | Rate | Job-to-be-done |
|---|---|---|
| 1 Star | slow | Stellar evolution; per-cell insolation/spectrum/XUV; orbital pacemaker; own the orbital/spin-energy reservoir |
| 2 Interior | slow | Heat budget (radiogenic+primordial+tidal−loss); tectonic order parameter (mobile/stagnant/episodic); dynamo; execute the once-per-macro-step tidal paired transfer |
| 3 Climate | intermediate | Surface temperature (super-linear OLR); albedo+cloud; greenhouse+vapor; pressure; sea level; biogenic O2; two-component radiation dose; escape flux; runaway/snowball/tide-lock tipping |
| 4 Geology | slow+intermediate | Nutrient/mineral stocks; continental→exposed-silicate area; mass-closed C/N/O2 loop; weathering (continental + seafloor arms); sediment; impacts/LIPs + species-by-species delivery |
| 5 Life | fast | Cohort demography; GPP/trophic cap; reproductive traits; dispersal; disease oscillator; abiogenesis/complexity/focal-lineage soft hazards; the one mortality field (sole death owner) |

### P2 — Senses/Minds + Science (hardest; prototype in isolation)
| Engine | Job-to-be-done |
|---|---|
| 6 Senses & Minds | Body/sense/manipulator/tempo from physical state; mind-type emergence (solitary/hive/diffuse — all reachable) |
| 7 Science | Lossy observation gate (marginal + contingency grid + derived-quantity summary); fixed-capacity knowledge graph; generate-and-select over relation grammar; derived-channel publication; consensus/entrenchment/anomaly; can be wrong under sparse data |

### P3 — Belief / Civilizations / Technology / Knowledge
| Engine | Job-to-be-done |
|---|---|
| 8 Belief | Worldview prior + entertainment floor; religion; dogmatism; cultural distance; belief→behavior disposition |
| 9 Civilizations | Surplus-triggered influence flux; institutions/cohesion; trade/war + realized trade flux; social-mortality terms into Life; collapse (incl. resource-exhaustion) + succession |
| 10 Technology | Capability = subgraph × manipulator × resources; experiments (small conserved perturbation); knowledge→survival; back-action (draw-down/emissions/land-use) |
| 11 Knowledge | Inheritance deposit; myth/folklore; two decoupled thresholds (mythologize = breadth×severity; corrupt = infrastructure-dependence); cross-age inherited "unease" |

### P4 — Tellings (pure views)
Written history + maps + highlight reel; live view; template/grammar prose. Archetype label printed **verbatim** from the core-emitted field (no renderer-side classifier).

### P5 — Calibration + acceptance
Full build-time outcome-census fit over the real gate chain; freeze versioned constants against a frozen seed corpus; standing acceptance test.

### P1.5 — Parallel feasibility track
Reduced grid + real P1 engines + crude P2/P3 stubs + abstract late-gate stand-ins; prove the constraint-vs-DoF feasible region is non-empty with the FULL constraint vector before P5 commits.

---

## 5. Non-functional / compliance

| # | Requirement |
|---|---|
| NF-1 | **Bit-determinism per build/platform/version**: same seed+constants+build ⇒ byte-identical state, record, tellings. FP reassociation off; FMA contraction pinned; libm pinned; round-to-nearest-even set + FTZ/DAZ asserted at every `step()` entry; kernel on a dedicated FP-owning thread; CI fails on any fast-math dependency. |
| NF-2 | **Conservation closure** to `ε_tol = ε · log2(N_cells) · Σ|arms|` (ε≈2.2e-16; Σ\|arms\| = sum of absolute arm magnitudes, NOT a net \|R_max\|), applied **per committed transition** (N_sub is not a multiplier). Integer/fixed-point path ⇒ exact equality. **Never clamp/rescale/redistribute** — a residual past tolerance fails the run. Positivity is enforced upstream by the scheduler (shrink the step), never by the assertion. |
| NF-3 | **Bounded growth at the type level**: fixed-bin traits, fixed-K lineage slots, fixed-capacity knowledge arena (int-indexed), hard-capped figures cast — ceilings are array bounds, not counters. Enforced in P0/P1 so it cannot regress. |
| NF-4 | **Record sparsity**: event/keyframe-based, never a dense per-step dump; deep-time runs must not exhaust disk. |
| NF-5 | **No LLM, no network, terminal-only**; all prose from templates + grammars; no audio. |
| NF-6 | **Split version gate**: re-render gates on the **feed/projection schema version ONLY**; reproduce gates on the **FULL header** (draw-schema + constants-content + build/platform). A layout-only feed bump must not block reproduce; a draw-schema/constants bump must not block re-render. |
| NF-7 | Pure kernel; failures are **returned values** (`StepError`), never panics/logs/`eprintln` inside engines; I/O at the edges; `RunAborted` (cause: conservation-residual / admissibility-exhaustion / panic-unwind) vs clean `RunEnd`. |
| NF-8 | **Outcome census** stays inside every target band and meets every rarity floor with margin (standing acceptance) **(under `--realistic` mode)**. In the default mode the non-functional bar is the every-world-civ guarantee graded by AC-CIV-01..04 (P7.6). |

---

## 6. EXPLICIT TESTABLE ACCEPTANCE CRITERIA

Each is phrased to pass/fail a test. Grouped by phase.

### P0 — Determinism substrate
- **AC-P0-01** A fixed seed produces **byte-identical state and record** across two runs of the same build.
- **AC-P0-02** The conservation tolerance assertion **passes** on the placeholder paired fluxes (residual ≤ ε_tol; integer path ⇒ exact).
- **AC-P0-03** The step-size policy + epoch classifier produce a **reproducible schedule** from a synthetic state trace; **hysteresis prevents chatter** on a marginal trace.
- **AC-P0-04** **Coordinate-RNG perturbation independence**: insert/remove/reorder a dummy draw in the placeholder engine ⇒ **no other draw changes**.
- **AC-P0-05** **Thread-count invariance**: same seed at 1, 2, N threads ⇒ **byte-identical record**; parallel reductions reconstruct the fixed `N_cells`-keyed pairwise-tree shape (or exact integer sum) under the **header-recorded partition count** (not detected CPU count).
- **AC-P0-06** The `transfer` primitive is the **only `pub` stock mutator**; any other mutation route does not compile.
- **AC-P0-07** Record is **event/keyframe-sparse** (no dense per-step dump); header leads; framing is normative NDJSON.

### P1 — Lower-half world engines
- **AC-P1-01** Conservation **closes across the full lower-half run at all step sizes** (coarse and fine agree to ε_tol on quiescent spans).
- **AC-P1-02** **Positivity admissibility**: a deliberately near-depletion seed makes the scheduler **shrink the step** (never let a reservoir go negative).
  - **AC-P1-02a** **rΔt-ceiling shrink**: a logistic growth term forces the step below the rΔt ceiling rather than overshooting.
  - **AC-P1-02b** **Integrated-mortality shrink**: summed mortality over a step that would exceed the cohort's standing stock forces a shrink.
  - **AC-P1-02c** **Depletion-terminal at floor**: a reservoir below `ε_depletion·R_max` is retired to its **declared sink arm** by a paired transfer **at the step-floor** (never clamped); the global sum still closes, **preserving the species' signed/unsigned sum** (reduced-crust → redox-escape arm, not oxidized-mineral).
  - **AC-P1-02d** **Non-depletion floor conflict**: boundary constraints closer than one step-floor width land on the **earliest**, all enclosed events processed at that single boundary in **canonical event order** (event kind, then cell-index, then civ-index), with a **diagnostic emitted** — never a sub-floor step nor an interior enclosure.
- **AC-P1-03** **Range smoke-test**: the **tectonic fork, runaway, and snowball** each occur on hand-picked seeds (pre-calibration).
- **AC-P1-04** A microbial biosphere shows **boom-bust, non-monotonic** population shape on a **quiescent, catastrophe-free** world — driven by the endogenous host-pathogen / maturation-lag oscillator, not an exogenous impact.
- **AC-P1-05** **Golden-seed byte-identity** still holds end-to-end.
- **AC-P1-06** The **constraint-vs-DoF feasibility ledger** is produced (every census band/floor a scalar constraint; every tunable constant a DoF).

### Multi-rate stepping harness (seven arms; validated P1+)
- **AC-MR-00** **Accumulator non-linearity regression**: a sigmoid-source biospheric world at 1×/4×/16× sub-step resolution agrees to ε_tol (closed-form `expm1` passes; Euler fails).
- **AC-MR-0a** **λ→0 cancellation regression**: at tiny λΔt the integrator matches the series limit `r̄·Δt·(1 − λΔt/2 + (λΔt)²/6)` to ε_tol (the `(1−exp)` form's catastrophic cancellation is rejected).
- **AC-MR-0b** **Adversarial admissibility audit**: every span the classifier labelled quiescent, re-run at fine resolution, agrees with the coarse trajectory to tolerance (catches classifier false-negatives).
- **AC-MR-0c** **Coupled-source (Lie-Trotter)**: decoupled source ⇒ ε_tol step-size invariance; coupled source ⇒ same committed-source integral agreeing at the gate to ε_tol, residual converging **first-order ~Δt** within the scheduler's **coupling-CFL ceiling**; coupled-hazard gate realized only under the **value-margin-aware bound** or by **bisection on a fine boundary**. No ε_tol claim for an intra-step-re-read source.
- **AC-MR-0d** **Geology cross-rate closure**: a slow-tier deep-volatile debit paired to a credit consumed across N fine sub-steps closes at macro-commit — the debit **equals the fine accumulator's stored amount bit-identically**, while per-reservoir closure across the boundary is to ε_tol.
- **AC-MR-0e** **Thread-count invariance** (as AC-P0-05) under the multi-rate harness.
- **AC-MR-0f** **Cycle-average accumulator**: a biospheric-quiescent world on a certified bounded attractor fast-forwarded via the cycle-average accumulator (i) reproduces the fine-resolution aggregates to ε_tol incl. the **partial-period boundary residual** of a non-integer-period span, and (ii) **closes the population/nutrient invariant** as a paired transfer (prey-debit == consumer-credit + nutrient-recycle-credit). A non-conservative shortcut fails.
- **AC-MR-01** **Coarse == fine where it matters**: quiescent near-linear span — coarse matches fine to tolerance; active/tipping span — policy **refuses coarse** and the two agree at fine resolution.

### P2 — Senses/Minds + Science (known-law oracle harness)
- **AC-P2-01** On synthetic **known-law** worlds the engine recovers the law's **shape and not before its dependencies exist** — composes a wave only after a periodicity node publishes a phase channel.
- **AC-P2-02** The **joint (contingency-grid / derived-quantity) summary** recovers a threshold/gated or conserved/trade-off law — **not marginals alone**.
- **AC-P2-03** **Flat per-step cost**: stepping a synthetic world far forward keeps search cost bounded (does not grow with deep time).
- **AC-P2-04** **Anti-omniscience audit**: no model-side stage reads a true quantity; the gate is the **sole writer of observations**; admission scores only the post-gate summary.
- **AC-P2-05** **Anti-stall**: a structured channel always yields a confirmable node, including for a manipulator-poor lineage via the passive-observation anomaly channel.
- **AC-P2-06** **Caps respected**: channels, arity, candidates/step, live hypotheses, graph depth all stay within their versioned caps.
- **AC-P2-07** **Wrong-under-sparse-data**: under sparse data the engine can be **wrong** (not omnisciently correct).
- **AC-P2-08** **Determinism of search** incl. stable candidate-tie-break order.
- **AC-P2-09** **Dependency-protected eviction**: at the live-hypothesis cap, a node with live descendants or an in-use derived channel is **never evicted**; a deep dependency chain assembles under the cap instead of thrashing its foundations.
- **AC-P2-10** **Discovery-recovery under a bounded candidates-per-step budget** (distinct from AC-P2-03): the planted law is still recovered with a tight per-step budget.
- **AC-P2-11** **Discovery-order parity**: prototype and Rust agree on candidate **ordering** by the canonical content-key tuple `(sense-id, phenomenon-id, relation-type-id)` — **not** on numeric scores.
- **AC-P2-12** **Grammar-symmetry (lattice-symmetry)**: no relation-form is reachable by fewer dependency edges than its channel-relabeling rotations (asserted at grammar-lock).

### P3 — Belief / Civilizations / Technology / Knowledge
- **AC-P3-01** Population global-sum **closes with social deaths entered only as named terms** in Life's one mortality field — **no private death ledger**.
- **AC-P3-02** Multi-civ resolution is **invariant to nothing but** the stable civilization index and stable cell order.
- **AC-P3-03** Technology capability appears **only where (subgraph × manipulator × resources) coincide** — a world lacking a foundation takes a **different road**, not the same rungs late.
- **AC-P3-04** **Road-incomparability antichain**: discovered terminal-capability sets across the ensemble are pairwise **no-dominance / non-subset**, clustering into **≥ k clusters** with `k ≥ k_floor(N_foundations)`.
- **AC-P3-05** Inheritance partition is a **deterministic function of collapse-time state**, and **myth re-enters the successor worldview**.

### P4 — Tellings (split gate)
- **AC-P4-01** **Re-render is byte-identical** across runs (fixed-order pass over the stored record, no FP-chaos exposure) and gates **only on the feed/projection schema version** — a draw-schema bump leaves re-render of old records working.
- **AC-P4-02** **Reproduce vs re-render cross-check**: re-running from the **full header** on the same build yields a record **bit-identical** to the stored one; both produce identical tellings.
- **AC-P4-03** **No LLM/network** anywhere in the renderer path.
- **AC-P4-04** The **development-character/archetype label is read verbatim** from the core-emitted record field — asserted by the **absence of any renderer-side subgraph classifier** and by an **unrecognized label still printing verbatim** (N-9a / D-4(a)).

### P5 — Outcome-census calibration + acceptance
> **Scope note (D-104):** this block now defines acceptance for the **optional `--realistic` (census) mode**, not the default. The default mode is graded by **AC-CIV-01..04 (P7.6)** below. AC-P5-01..07 are demoted, not deleted — they still gate `--realistic`.
- **AC-P5-01** Realized distribution falls **inside every target band**.
- **AC-P5-02** **Every rarity floor met with margin**: intelligence and each named extreme clear "≥ once per N seeds" so a **one-sided lower confidence bound** over the standing corpus still clears the floor (M ≫ N), under a **family-wise correction** (the ~20–30 expected-count target is per-check *after* α-adjustment).
- **AC-P5-03** **Per-path parity**: each chemistry, each mind type, each foundation **independently** clears its band and floor (own coordinate, own band lever) — the ensemble cannot pass by funnelling onto one easy route. Includes the road-incomparability antichain (AC-P3-04).
- **AC-P5-04** **Marginal straddle**: each gate's deciding scalar has non-trivial mass on **both sides** incl. the un-Earth-like side. **Conditional (joint) straddle**: among survivors crossing each late gate, non-trivial mass on the un-Earth-like side of upstream scalars, plus a **time-to-cross straddle**.
- **AC-P5-05** The two numbered census checks: **active OR-path count > 1 per floored gate**, and **expected alive-time > summed expected gate-crossing time** (with margin) on the favorable sub-ensemble.
- **AC-P5-06** The harness reports **"did not converge" vs "feasible region empty"** distinctly (an empty region is a design fault, fixed by adding a lever).
- **AC-P5-07** **Any later constant change must re-pass** this standing test against the frozen seed corpus.

### P1.5 — Feasibility probe
- **AC-P15-01** The feasible region is **demonstrated non-empty** on the **full constraint vector** (real P1 engines + crude P2/P3 stubs + abstract late-gate stand-ins, each its own band + coordinate).
- **AC-P15-02** The harness **distinguishes "did not converge" from "feasible region empty"**.

### P7.6 — Every-world civilization (D-104; supersedes AC-P5 as the default)
Graded against a **frozen deterministic seed corpus** (the same corpus reproduces byte-identically per NF-1). AC-CIV-01..03 must hold for **EVERY** seed in the corpus; AC-CIV-04 grades variation across it.
- **AC-CIV-01** **Every seed is habitable.** Every seed in the corpus reaches a **habitable committed state** — its climate settles into the liquid-water/temperate band — and **never** ends in a permanent snowball / runaway-greenhouse / sterile dead-end. Test: classify each seed's committed end-state; the count of non-habitable end-states is **0**.
- **AC-CIV-02** **Every seed originates life.** On every seed, **abiogenesis fires** and a microbial-or-higher biosphere **persists** (life is present at the committed end-state; it never goes permanently sterile). Test: per seed, assert an abiogenesis event occurred **and** biosphere presence holds through the end-state; sterile count is **0**.
- **AC-CIV-03** **Every seed develops a civilization.** Every seed **spawns ≥ 1 civilization** that **persists a normal span** and **develops** — `tool_count > 0` and it climbs the tech subgraph (≥ 1 capability acquired). Test: per seed, assert civ_count ≥ 1 with a persisting civ whose `tool_count > 0`; the count of seeds with no developing civ is **0**.
- **AC-CIV-04** **Range, not rarity.** Across the corpus, world **character** and civ **trajectories VARY by seed** — runs are **not** all identical; the diversity is in the *how*, not *whether*. Test: measurable **variance across seeds in ≥ 2 character/trajectory dimensions** (e.g. geography, abiogenesis/emergence timing, peak tech reached, rise-fall shape) — each dimension exhibits ≥ 2 distinct realized values over the corpus — **while AC-CIV-01..03 hold for ALL seeds**.

---

## 7. THE SMOKE-TEST CORE PATH

### 7.1 Primary end-to-end flow (P1+)
```
ages run --seed <S> [--cells <N>] [--out record.ndjson]
   1. expand <S> through the named seed prior (quantile-inversion, pinned libm) into a world header+initial WorldState
   2. run engines (1→12) under the scheduler across deep time
        - slow once at macro-start; N_sub fine sub-steps (intermediate then fast, canonical order, read-old/write-new)
        - every flux a paired transfer; conservation asserted per committed transition
   3. engine 12 emits the canonical event/keyframe stream; the edge persists it as NDJSON (header leading)
ages render <record>   (== --replay-narration / --cli viewport, a pure view)
   4. re-render the stored record into the planetary history (written history + maps, live view, or prose) — no re-run
```
**Pass condition:** for a **hand-picked seed**, the world reaches a **defined outcome class**
(`dead` / `frozen` / `boiled` / `microbial`), the trivial classifier labels it, and its history
**renders** (and re-renders byte-identically per AC-P4-01).

### 7.2 P0 sub-smoke (ships before any real engine)
A **placeholder engine** moves a quantity by a single **paired flux** under the scheduler. Run twice on the same build ⇒ **byte-identical record** (AC-P0-01) **and** the conservation tolerance assertion closes (AC-P0-02). This is the substrate gate that everything else is built on.

---

## 8. Open questions / ambiguities (feed DECISIONS.md)

| # | Ambiguity | Proposed default resolution |
|---|---|---|
| OQ-1 | CLI verb surface: docs use `ages run --seed` and `--out`, but render is reached via `--cli viewport` / `--replay-narration <path>` / `--narration`, not a literal `ages render`. | Adopt `ages run` as the canonical run verb; treat `ages render <record>` as shorthand for the replay/viewport paths over a stored feed. Confirm exact subcommand naming at CLI design. |
| OQ-2 | The **relation grammar** and the **generate-and-select search** are deliberately conceptual in REQUIREMENTS §"The science". | **Defer to the spec**; lock the grammar against the known-law oracle harness in P2. SPEC asserts only the testable caps/parity/symmetry properties, not the grammar's contents. |
| OQ-3 | The **technological foundations menu** (`N_foundations`) and `k_floor(N_foundations)` are not enumerated. | **Defer**; treat as versioned census constants set in P5. AC-P3-04/AC-P5-03 grade the antichain property, not a fixed list. |
| OQ-4 | Exact **target outcome census** fractions, band widths, and rarity-floor `N` are not numerically fixed in the docs. | **Defer to the versioned census table** (build-time artifact, P5). SPEC grades band/floor *membership*, not specific numbers. |
| OQ-5 | The **four foundation modules** (RNG/grid/conservation/scheduler) are spec'd as disciplines but their concrete API boundaries are implementation choices. | Adopt the build-plan §1.3 module split; defer signatures to P0 implementation. SPEC fixes only the observable behaviors (AC-P0-*). |
| OQ-6 | Numeric **constants** (λ values, ε_depletion, step-floor, hysteresis widths, sub-step counts, H, K, MAX_NODES/EDGES/CHANNELS) are versioned but unvalued in the docs. | **Defer to the header's versioned constants table**; SPEC references them symbolically. Pin during P0/P1/P5 and fingerprint via constants-content hash. |
| OQ-7 | Whether conserved reservoirs use **f64 pairwise-tree** or **integer/fixed-point** representation. | **Recommend integer/fixed-point** (exact closure, unconditional partition-invariance) per LEARNINGS L02/L03; allow f64 pairwise-tree where integer is impractical, with ε_tol then non-degenerate. Decide per-reservoir at P0. |
| OQ-8 | "Foundations" of the science engine (the authored phenomenon/sense/relation primitives) are conceptual. | **Defer to spec**; they enter the header as versioned constants and are exercised, not enumerated, by the oracle harness. |
