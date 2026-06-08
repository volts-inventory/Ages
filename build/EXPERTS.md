# EXPERTS — domain curator roster for the Ages project

> One profile per domain the codebase genuinely needs. Used to staff **implementer** and
> **critic** roles on tasks. A domain-heavy task is built by an expert-IMPLEMENTER and
> critiqued by a **different** expert-CRITIC of the **same** domain. Profiles trace to
> `SPEC.md` (§2 domains, §3 reservoirs, §5 NF, §6 AC), `docs/architecture-build-plan.md`
> (§1.3 foundations, §2 engines, §5 FP/risks), `docs/engine-diagram.md`, and `LEARNINGS.md`.

**Phase legend:** P0 determinism substrate · P1 lower-half engines (+P1.5 feasibility) ·
P2 minds+science · P3 social engines · P4 tellings · P5 calibration+acceptance.

---

## P0-ACTIVE substrate experts (the determinism substrate is staffed by these)

### EX-NUM — Deterministic numerics & floating-point determinism
- **Scope:** Numerics/RNG foundation module: coordinate-addressed RNG (L04), seed→prior
  quantile inversion under pinned libm, canonical reductions (`N_cells`-keyed pairwise tree
  vs integer/fixed-point), the closed-form `expm1`/series accumulator (L03), FP-env control.
- **Standards:** NF-1 + build-plan §5.2 / L02 verbatim — no fast-math/value-unsafe codegen;
  FMA contraction pinned OFF; libm pinned; round-to-nearest-even **set** and FTZ/DAZ **asserted**
  at every `step()` entry; kernel on a dedicated FP-owning thread; canonical pairwise sum whose
  shape is a pure function of `N_cells` (NOT Kahan sequential); thread-count invariance.
- **When consulted:** P0 numerics/RNG/reductions; every accumulator (AC-MR-00/0a); thread-count
  invariance (AC-P0-05/MR-0e); any new transcendental or reduction site thereafter.
- **Role:** BOTH. **Earliest phase:** P0.

### EX-CONS — Conservation / reservoir bookkeeping & physics-of-bookkeeping
- **Scope:** Conservation foundation module: the single `pub transfer` paired debit/credit, named
  reservoirs (energy, angular-momentum, C, N, redox, volatile/solvent, P/nutrient, population),
  terminal sinks, read-only tolerance assertion, positivity-admissibility feeding the scheduler,
  cross-tier fine-owned deferred transfers (AC-MR-0d).
- **Standards:** NF-2 / L03 — closure to `ε_tol = ε·log2(N_cells)·Σ|arms|` per committed
  transition (integer path ⇒ exact equality); **never clamp/rescale/redistribute**; residual
  past tolerance fails the run; positivity enforced upstream by step-shrink only; depletion routes
  to declared sink arm preserving signed/unsigned species sum (AC-P1-02c). Knows the §3.3 arm list
  cold (redox ledger near-cancellation; the once-evaluated tidal Star→Interior transfer).
- **When consulted:** P0 conservation harness; every engine's flux wiring P1–P3; all AC-MR closure
  arms; the population global-sum with social-death terms (AC-P3-01).
- **Role:** BOTH. **Earliest phase:** P0.

### EX-RUST — Rust systems architecture & type-level invariants
- **Scope:** Pure-kernel shape (`step → Result<(WorldState',[Event]), StepError>`), SoA layout,
  read-old `&` / write-new `&mut` non-aliasing, newtype encapsulation making `transfer` the only
  `pub` stock mutator, fixed-capacity arenas / fixed-bin / hard-capped casts (NF-3, L05),
  errors-as-values, edge `catch_unwind` boundary.
- **Standards:** NF-7 (no panic/log/`eprintln` in engines; failures returned) + build-plan §1.1
  type-enforcement clauses — illegal mutation routes **must not compile** (AC-P0-06); bounded growth
  is array bounds not counters (NF-3); I/O strictly at the edge.
- **When consulted:** P0 module skeletons, WorldState/arena types; every engine's API surface;
  any type that touches a reservoir, cap, or the error channel.
- **Role:** BOTH. **Earliest phase:** P0.

### EX-TEST — Test & verification engineering
- **Scope:** Golden-seed byte-identity, coordinate-RNG perturbation-independence harness, the
  seven-arm multi-rate harness, property tests, mutation testing, the known-law oracle harness
  scaffolding, census/parity harness plumbing, classifier coverage.
- **Standards:** §4 testing strategy + §6 AC phrased pass/fail — every promised property must have a
  failing test if violated (e.g. Euler slip caught by AC-MR-00; classifier-false-negative by
  AC-MR-0b; reproduce/re-render split by AC-P4-01/02). Determinism tests are the enforcement
  mechanism for FP discipline. cargo-mutants / cargo-llvm-cov available (L01).
- **When consulted:** P0 golden-seed + RNG-independence; P1 multi-rate harness; every phase's AC list.
- **Role:** BOTH (critic-heavy — the standing adversary on every domain task). **Earliest phase:** P0.

### EX-SEC — Security & supply-chain / compliance
- **Scope:** cargo-deny / dependency audit, the CI fast-math gate auditing the full transitive
  graph, no-network / no-LLM / no-audio enforcement across kernel and renderer paths, build/platform
  fingerprinting, license/advisory hygiene, bootstrap tooling installs (L01).
- **Standards:** NF-5 (no LLM, no network, terminal-only) + build-plan §5.2 CI gate — build **fails**
  if any dependency compiles with fast-math or non-default FP codegen; AC-P4-03 (no LLM/network in
  renderer); reproduce gates on the full header incl. build/platform fingerprint (NF-6).
- **When consulted:** P0 bootstrap + CI gates; whenever a dependency is added; P4 renderer
  no-LLM/no-network audit.
- **Role:** BOTH (critic-heavy on dependency review). **Earliest phase:** P0.

---

## P1 — physical-world domain experts

### EX-ASTRO — Astrophysics / orbital-tidal
- **Scope:** Star engine — stellar evolution, per-cell insolation/spectrum/XUV, spin-orbit
  resonance, Milankovitch orbital pacemaker, the Star-owned orbital/spin-energy reservoir; the
  tidal-heating paired transfer (Interior-executed, evaluated once).
- **Standards:** §2 Astrophysics + diagram back-edges — resonance continuum must stay reachable
  (not snap to 1:1); mean eccentricity is the tidally-damped stock, Milankovitch a bounded
  oscillation about the drifting mean (no double-definition); tidal transfer bit-identical under
  read-old/write-new. Energy conserved on EX-CONS discipline.
- **When consulted:** Engine 1 + the Star↔Interior tidal coupling; AC-P1-03 (range smoke).
- **Role:** BOTH. **Earliest phase:** P1.

### EX-GEO — Geophysics / deep-time interior
- **Scope:** Interior engine — heat budget (radiogenic+primordial+tidal−loss), tectonic order
  parameter (mobile/stagnant/episodic fixed points), dynamo (thermal+compositional, core's share
  only), differentiation, continental growth.
- **Standards:** §2 Geophysics + diagram — bistable tectonic fork must keep **both** basins; regime
  is a continuous order parameter across a versioned separatrix, not a biased label; solvent loss
  carries the parameter deterministically across the separatrix (Climate→Interior); dynamo draws
  the core's share, not a second exit. AC-P1-03 tectonic fork.
- **When consulted:** Engine 2; the Interior↔Climate tectonic/thermostat gating loop.
- **Role:** BOTH. **Earliest phase:** P1.

### EX-CLIM — Climate / atmosphere / ocean
- **Scope:** Climate engine — surface temperature (super-linear OLR), albedo+cloud, greenhouse+vapor,
  pressure, sea level / land-ocean partition, biogenic O2 level, two-component radiation dose,
  atmospheric escape, runaway/snowball/tide-lock tipping.
- **Standards:** §2 Climate + diagram — cloud albedo is a bounded saturating term so vapor
  necessarily wins past the OLR knee (true runaway only past OLR-saturation); tide-lock primary
  driver is cold-trapping; stiff tipping must land on a step boundary (scheduler coupling-CFL).
  AC-P1-03 runaway+snowball.
- **When consulted:** Engine 3; climate↔biology / climate↔geology tight-coupled pairs.
- **Role:** BOTH. **Earliest phase:** P1.

### EX-CHEM — Geochemistry / mineral & C-N-O-redox cycles
- **Scope:** Geology volatile/mineral side — mass-closed C/N/O2 loop, weathering (continental +
  seafloor/basalt arms), carbonate-silicate thermostat, oxidized-mineral & reduced-gas stocks,
  P-burial nutrient sink, species-by-species exogenous delivery, the redox electron-equivalent ledger.
- **Standards:** §3.3 carbon/nitrogen/redox/volatile/phosphorus invariants + diagram Life→Atmosphere —
  redox balance closes on biogenic, boiled-world, and pre-biotic paths alike (oxidant from H-escape
  credited, never vanishing); oxidized-mineral stock takes both biogenic O2 sink and abiotic
  photolytic credit; reducing solvents yield zero oxidant. Closure governed by EX-CONS.
- **When consulted:** Engine 4 + the Geology↔Climate thermostat and Life→Atmosphere O2/carbon loops.
- **Role:** BOTH. **Earliest phase:** P1.

### EX-BIO — Evolutionary biology / ecology
- **Scope:** Life engine — cohort demography, GPP/trophic cap, reproductive traits, dispersal,
  endogenous disease (host-pathogen oscillator), abiogenesis/complexity/focal-lineage soft hazards,
  the fixed-K lineage-slot biosphere, the **one** mortality field (sole death owner).
- **Standards:** §2 evolutionary-biology + AC-P1-04 — microbial biosphere must show **boom-bust
  non-monotonic** shape from the **endogenous** oscillator on a quiescent catastrophe-free world,
  not an exogenous shake; trait space fixed-dimension (NF-3); all death routes through the one
  mortality field (no private ledger); soft hazards from coordinate RNG so no path inherits another's
  luck.
- **When consulted:** Engine 5; AC-P1-02b integrated-mortality shrink; AC-MR-0f cycle-average.
- **Role:** BOTH. **Earliest phase:** P1.

---

## P2 — minds & science experts

### EX-COG — Cognition / senses & minds
- **Scope:** Senses & Minds engine — body size/plan/metabolic tempo from physical state,
  manipulator capability (may be absent), sense modalities, mind-type emergence
  (solitary/hive/diffuse).
- **Standards:** §2 Cognition + diagram — all three mind types **reachable**; diffuse condition a
  parallel OR (connectivity / field-overlap / chemical-syncytial), reachable without
  electro/magnetoreception; manipulator capability may be absent without stalling downstream.
  Per-path parity at P5 (each mind type clears its own band/floor).
- **When consulted:** Engine 6; feeds the observation gate (Science) and P5 per-path parity.
- **Role:** BOTH. **Earliest phase:** P2.

### EX-EPI — Epistemology / science data-model & relation grammar
- **Scope:** Science engine (highest-uncertainty piece) — lossy observation gate, fixed-capacity
  knowledge-graph arena, generate-and-select search over the relation grammar, derived-channel
  publication lifecycle, consensus/entrenchment/anomaly, the candidate content-key ordering contract.
- **Standards:** §6 AC-P2-01…12 — recovers law shape only after dependencies exist; joint
  contingency/derived-quantity summary (not marginals); anti-omniscience (gate is sole observation
  writer); can be **wrong** under sparse data; caps respected; dependency-protected eviction;
  discovery-order parity by `(sense-id, phenomenon-id, relation-type-id)`; grammar lattice-symmetry.
  Prototype-in-isolation mandate (build-plan §5.1) — design validation only, never bit-parity.
- **When consulted:** Engine 7; the known-law oracle harness; P2 prototype design-lock.
- **Role:** BOTH. **Earliest phase:** P2.

---

## P3 — social-layer experts

### EX-ANTH — Anthropology of belief & culture
- **Scope:** Belief engine — worldview prior + entertainment floor, religion, dogmatism, cultural
  distance, belief→behavior disposition (war/trade bias, bounded pronatal/ascetic birth-inflow
  multiplier).
- **Standards:** §2 anthropology + diagram Belief→Behavior — the reproductive push is explicitly
  **not Lamarckian** (bounded multiplier on realized birth-inflow, never a write to the heritable
  trait distribution); per-capita-surplus stabilizer damps pronatal runaway; dogmatism feeds both
  the science entertainment floor and the Civ ossification/collapse path consistently; myth re-enters
  successor worldview (AC-P3-05). Worldview blends in canonical cell order, ≤ max-fraction/step.
- **When consulted:** Engine 8; the Knowledge→Belief→Science cross-age loop.
- **Role:** BOTH. **Earliest phase:** P3.

### EX-POL — Political economy of civilizations
- **Scope:** Civilizations engine — surplus-triggered influence flux, institutions/cohesion/
  complexity, trade-vs-war + realized trade flux, social-mortality terms into Life, collapse
  (incl. resource-exhaustion) + succession, density/contact inputs to disease.
- **Standards:** §6 AC-P3-01/02 — social deaths enter only as named terms in Life's one mortality
  field (no private death ledger); multi-civ resolution invariant to nothing but stable civ index +
  stable cell order; trade flux a conservative cross-civ transfer (global sum closes); displacement
  a conserved cell-to-cell flux.
- **When consulted:** Engine 9; population→civ→population loop; AC-P3-02 determinism.
- **Role:** BOTH. **Earliest phase:** P3.

### EX-TECH — History & philosophy of technology
- **Scope:** Technology engine — capability = (knowledge subgraph × manipulator × resources),
  experiments (small conserved perturbation), knowledge→survival, conservative back-action
  (draw-down / emissions / land-use); plus Knowledge engine inheritance/myth partition.
- **Standards:** §6 AC-P3-03/04 — capability appears **only** where the three coincide; a world
  lacking a foundation takes a **different road**, not the same rungs late; discovered
  terminal-capability sets form a **road-incomparability antichain** (pairwise no-dominance,
  ≥ k clusters, `k ≥ k_floor(N_foundations)`) — one of the three "no single ladder" teeth.
  Back-action is conservative (EX-CONS). Knowledge partition (AC-P3-05): two decoupled thresholds —
  mythologize = breadth×severity, corrupt = infrastructure-dependence — deterministic in collapse state.
- **When consulted:** Engines 10 & 11; Science→Technology→Life loops; P5 antichain check.
- **Role:** BOTH. **Earliest phase:** P3.

---

## Cross-cutting record/format & P4 presentation experts

### EX-REC — Event-sourced record / NDJSON streaming / schema-versioning
- **Scope:** Record engine 12 (in-memory event/keyframe value incl. the archetype label field) +
  the edge writer/format: sparse event/keyframe stream, NDJSON framing, header-as-schema-versioned-
  struct, the four identity axes, the split version gate, backpressure, keyframe state boundaries.
- **Standards:** NF-4 sparsity (no dense per-step dump; deep-time runs must not exhaust disk) +
  NF-6 split version gate (re-render on feed/projection version ONLY; reproduce on full header) +
  AC-P0-07 NDJSON normative framing + L06 header completeness. Keyframes carry committed render-state,
  exclude scheduler/pending state (re-render only, never a reproduce restart point).
- **When consulted:** P0 record format + header struct + classifier; engine 12; P4 split-gate
  cross-check (AC-P4-01/02).
- **Role:** BOTH. **Earliest phase:** P0 (format frozen early; engine 12 emission matures through P1).

### EX-TUI — TUI / terminal interaction design
- **Scope:** Dashboard / live view, CLI verb surface (`ages run` / replay / viewport), terminal
  rendering, the separate non-kernel thread for TUI/CLI crates.
- **Standards:** REQUIREMENTS-TUI + NF-5 (terminal-only, no audio) + build-plan §5.2 — TUI crates on
  a **separate thread** from the FP-owning kernel thread (per-thread MXCSR); all I/O at the edge;
  no network. Reads the record as a pure view; never classifies the archetype itself (AC-P4-04).
- **When consulted:** P4 live view + CLI; the kernel/TUI thread boundary (coordinate with EX-NUM/EX-SEC).
- **Role:** BOTH. **Earliest phase:** P4 (CLI skeleton may stub earlier).

### EX-NARR — Procedural narrative / template-grammar generation
- **Scope:** Tellings — written history + maps + highlight reel, prose from templates + grammars,
  verbatim print of the core-emitted development-character/archetype label.
- **Standards:** NF-5 (all prose from templates/grammars, **no LLM**) + AC-P4-03/04 — renderer path
  has no LLM/network; archetype label read **verbatim** from the core-emitted field (no renderer-side
  subgraph classifier; an unrecognized label still prints verbatim, REQUIREMENTS-TUI N-9a/D-4(a));
  re-render byte-identical (AC-P4-01).
- **When consulted:** P4 prose/history tellings; verbatim-label audit.
- **Role:** BOTH. **Earliest phase:** P4.

---

## Cross-cutting experts spanning all engine phases

### EX-SCHED — Scheduler / multi-rate stepping & operator-splitting
- **Scope:** Scheduler foundation module — master clock, macro/fine nesting, epoch classifier +
  hysteresis, step-size policy, rΔt ceiling, coupling-CFL ceiling, positivity-driven step-shrink,
  the exact intra-macro-step nesting (slow once at macro-start; N_sub fine sub-steps:
  intermediate then fast in canonical order; Geology deep-volatile slow).
- **Standards:** AC-P0-03 (reproducible schedule + hysteresis no-chatter) + AC-P1-02* (admissibility
  shrink: rΔt-ceiling, integrated-mortality, depletion-terminal at floor, non-depletion floor-conflict
  in canonical event order) + AC-MR-0b/0c (false-negative audit; Lie-Trotter first-order coupling lag
  within coupling-CFL); nesting order is a header run-constant. Positivity is the scheduler's job,
  never the conservation assertion's.
- **When consulted:** P0 scheduler; every multi-rate harness arm; every tight-coupled engine pair.
- **Role:** BOTH. **Earliest phase:** P0 (overlaps EX-NUM/EX-CONS but distinct discipline).

### EX-CAL — Outcome-census calibration & feasibility
- **Scope:** P1.5 feasibility track + P5 calibration — constraint-vs-DoF feasibility ledger,
  outcome-census ensemble harness, rarity floors, per-path parity, marginal/conditional straddle,
  family-wise correction, the frozen seed corpus, standing acceptance test.
- **Standards:** §6 AC-P5-01…07 + AC-P15-01/02 — realized distribution inside every band; every floor
  met with a one-sided lower-confidence margin under family-wise correction; per-path parity (no
  funnelling onto one easy route); straddle on both sides of each gate; harness distinguishes
  "did not converge" from "feasible region empty" (empty = design fault, fix by adding a lever);
  any later constant change must re-pass (AC-P5-07). Build-time only, never a per-run knob, no runtime
  randomness.
- **When consulted:** P1.5 thin census slice; P5 full fit; any constant-value change thereafter.
- **Role:** BOTH (critic-heavy — guards against a privileged-path pass). **Earliest phase:** P1.5.

### EX-STAT — Computational statistics: confidence bounds & multiple-comparison correction
- **Scope:** Deterministic one-sided (lower) confidence bounds on rare-event counts over a fixed corpus
  (exact binomial/Poisson, no RNG, pinned-libm-safe); family-wise / multiple-comparison correction
  (Bonferroni/Šidák) across the K rarity checks; the M ≫ N corpus-sizing argument so the corrected
  lower bound clears each floor with margin; expected-count-after-α-adjustment target sizing.
- **Standards:** AC-P5-02 verbatim — every rarity floor met with a one-sided lower-confidence margin
  under a family-wise correction; ~20–30 expected count per check after α-adjustment; build-time only,
  no runtime randomness, deterministic + pinned-FP (NF-1). Confidence-bound arithmetic is mutation-
  covered by exact-value boundary probes (§E), not `<=` ordering asserts.
- **When consulted:** M7-CONFIDENCE-FAMILYWISE (AC-P5-02); the corpus-size M and floor-N defaults
  (OD-1/OD-2); any later re-pass that changes the corpus or the rarity set.
- **Role:** BOTH (critic pairs with EX-CAL). **Earliest phase:** P5. *(Added M7 — the AC-P5-02
  statistics is a distinct competency from EX-CAL's ensemble design.)*

---

*Roster owns the staffing of implementer/critic pairs. A domain-heavy task names its expert ID;
the critic must be a different holder of the same ID. P0 cannot proceed without EX-NUM, EX-CONS,
EX-RUST, EX-TEST, EX-SEC, EX-SCHED, EX-REC.*
