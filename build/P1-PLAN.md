# P1-PLAN — Milestone 2 (P1: the lower-half world engines)

> **Status: PLANNING ARTIFACT (Architect pass).** This is the verified, honestly-scoped P1 plan —
> the task graph + the frozen P1 interface contracts the orchestrator executes wave-by-wave with the
> fresh-implementer → fresh-critic loop. It does NOT implement engine logic. It is grounded in
> `build/SPEC.md` (every AC-P1-* / AC-MR-* gate), the FROZEN P0 contracts in `build/ARCHITECTURE.md`
> §3 (now extended by the new §4), the P0 substrate as it actually exists in `crates/**`, and
> DECISIONS D-001 (honest scope), D-008 (f64 reservoir + per-reservoir integer hatch), D-011
> (transfer-only reservoir encapsulation), D-012 (deferred pre-shrink band + exact positivity
> landing). Read it WITH ARCHITECTURE §4 (the frozen `advance` step-context + per-engine contracts).

---

## 0. What P1 IS (confirmed against SPEC)

P1 = engines **1 Star, 2 Interior, 3 Climate, 4 Geology, 5 Life** (the lower / physical half), built
on the frozen P0 substrate, plus the seven-arm multi-rate stepping harness. The headline P1 gates
(SPEC §6) are:

| AC | What it tests | P1 owner |
|---|---|---|
| AC-P1-01 | Conservation **closes across the full lower-half run at all step sizes**; coarse==fine on quiescent spans | the full engine set + the per-invariant closure registry (P1-SUBSTRATE-AMEND + every engine) |
| AC-P1-02 (+02a/b/c/d) | Positivity admissibility: scheduler **shrinks the step** (rΔt ceiling, integrated-mortality, depletion-terminal-at-floor, floor-conflict canonical ordering) — never a negative reservoir | scheduler (already built) + the engines that emit the relevant `Flux`/boundary; the floor-conflict ordering is a host/scheduler amendment |
| AC-P1-03 | Range smoke: **tectonic fork, runaway, snowball** each occur on hand-picked seeds (pre-calibration) | Interior (tectonic order parameter) + Climate (runaway/snowball tipping) |
| AC-P1-04 | A microbial biosphere shows **boom-bust non-monotonic** population on a quiescent catastrophe-free world (endogenous host-pathogen / maturation-lag oscillator) | Life |
| AC-P1-05 | Golden-seed byte-identity still holds end-to-end | every engine (determinism discipline) + harness |
| AC-MR-00 / 0a..0f / 01 | The seven-arm multi-rate harness (accumulator non-linearity, λ→0 cancellation, adversarial admissibility audit, Lie-Trotter coupled source, geology cross-rate closure, cycle-average accumulator, coarse==fine) | P1-MR-HARNESS, consuming the engines as the worlds-under-test |

**Seeded in P0 (not headline P1):** AC-MR-00 and AC-MR-01 already have a P0 seed in `harness/multirate`;
the `accumulate` closed form, `admissible`, `depletion_plan`, coupling-CFL, `plan_step_with_boundary`,
`canonical_sum`/`canonical_sum_int` all EXIST. P1 **consumes** them through real engines — it does not
re-derive the numerics.

**Deferred out of P1 (honest scope, see §4 risk register):** AC-P1-06 (feasibility ledger) belongs to
P1.5 (M3) — P1 seeds the per-engine DoF/constraint metadata but does not run the ledger. AC-MR-0f's
**cycle-average accumulator** is BORDERLINE (see risk register). Anything requiring the P2 science
engine, P3 social-death terms, or P5 calibration bands is OUT of P1.

---

## 1. Wave grouping + task list (one line each)

Dependency-ordered. Each wave's tasks may run in parallel where `parallel_safe` and file-disjoint; a
wave starts only after the prior wave's tasks are accepted. IDs match `build/BACKLOG.json`.

### Wave 0 — substrate amendment (single-owner, BLOCKS everything)
- **P1-SUBSTRATE-AMEND** — the deliberate, single-owner P0-contract amendments P1 needs: thread a
  `StepCtx { macro_tick, sub_step_coord, dt }` into `Engine::advance` (time-addressed draws);
  generalize `Reservoirs` + the host closure check from nutrient-only to a **per-invariant closure
  registry** over the conserved arrays P1 adds; add the committed **activity scalar + catastrophe
  flag + tectonic/climate-mode** fields the classifier reads; add the **canonical floor-conflict
  event ordering** hook (AC-P1-02d). See ARCHITECTURE §4.1. (engine + world + schedule, single-owner.)

### Wave 1 — slow tier (physical pacemakers)
- **P1-STAR** — Engine 1 (Slow). Stellar luminosity/insolation/spectrum/XUV; orbital pacemaker;
  **owns the orbital/spin-energy reservoir** (Energy arm) + per-companion angular-momentum arms.
- **P1-INTERIOR** — Engine 2 (Slow). Heat budget (radiogenic + primordial + tidal − loss); **tectonic
  order parameter** (mobile/stagnant/episodic — AC-P1-03 fork); dynamo; executes the **once-per-macro
  tidal paired transfer** (Star→Interior, Energy). Depends on Star (reads insolation/tidal forcing).

### Wave 2 — intermediate tier (surface fluid/chem state)
- **P1-CLIMATE** — Engine 3 (Intermediate). Surface temperature (super-linear OLR); albedo+cloud;
  greenhouse+vapor; pressure; sea level; **two-component radiation dose**; escape flux (terminal
  Volatile arm); **runaway / snowball / tide-lock tipping** (AC-P1-03). Owns surface-temp + the
  climate-mode field. Depends on Star + Interior.
- **P1-GEOLOGY** — Engine 4 (Slow deep-volatile sub-component + Intermediate surface sub-component).
  Nutrient/mineral stocks; continental→exposed-silicate area; **mass-closed C/N/O2 loop**; weathering
  (continental + seafloor arms); sediment; impacts/LIPs + species delivery. Owns Carbon/Nitrogen/Redox
  reservoir arms + the **deep-volatile cross-rate deferred transfer** (AC-MR-0d). Depends on Climate +
  Interior. **Split into P1-GEOLOGY-DEEP (slow) and P1-GEOLOGY-SURFACE (intermediate)** sub-tasks.

### Wave 3 — fast tier (biosphere)
- **P1-LIFE** — Engine 5 (Fast). Cohort demography; GPP/trophic cap; reproductive traits; dispersal;
  **disease / host-pathogen oscillator** (AC-P1-04 boom-bust); abiogenesis/complexity soft hazards;
  **the one mortality field — sole death owner** (Population reservoir, transfer_population only).
  Consumes the closed-form `accumulate` for cohort integration. Depends on Climate + Geology.

### Wave 4 — multi-rate harness + range/conservation/smoke gates
- **P1-MR-HARNESS** — the seven-arm multi-rate harness (AC-MR-00/0a/0b/0c/0d/0e/0f/01) driving the
  real engines as worlds-under-test; the adversarial admissibility audit (re-run quiescent spans at
  fine resolution); the geology cross-rate closure check; the cycle-average accumulator arm (BORDERLINE
  — see risk register).
- **P1-RANGE-CONSERVE** — AC-P1-01 (full lower-half closure at all step sizes), AC-P1-02 family
  (positivity-admissibility stress incl. depletion-terminal-at-floor + floor-conflict ordering),
  AC-P1-03 (tectonic-fork / runaway / snowball hand-picked seeds), AC-P1-04 (microbial boom-bust),
  AC-P1-05 (golden-seed byte-identity end-to-end). Hand-picks the seeds; integrates the classifier's
  thermal split (deferred from P0 — see CODEMAP classifier note).
- **P1-FEASIBILITY-SEED** — collect each engine's tunable-constant DoF list + the census-relevant
  scalar each gate produces, as the metadata input to the P1.5 feasibility ledger (AC-P1-06 runs in
  M3, NOT here). Pure documentation/metadata task; no engine logic.

---

## 2. Engine → ID → tier → reservoir(s) → DrawAddr purpose-tags → ACs

All conserved reservoirs MUST be **private + transfer-mediated** per D-011 + AC-P0-06: each engine that
introduces a conserved arm adds it to `WorldState` as a PRIVATE array reached only through the
generalized `Reservoirs` registry (paired `transfer`), never a `pub Vec<Stock>`. Non-conserved scalar
fields (insolation, surface_temp, tectonic mode) are plain `pub Vec<f64>`/enum SoA growth (single-owner
edit to `ages-world`).

| Engine | ID | Tier | Conserved reservoir arms introduced (PRIVATE, transfer-only — D-011) | Non-conserved SoA fields added | DrawAddr purpose-tags (engine_id = ID) | Satisfies |
|---|---|---|---|---|---|---|
| **Star** | 1 | Slow | **Energy**: orbital/spin-energy arm; radiogenic-inventory arm seed. **AngularMomentum**: spin-L arm + orbital-L arm + per-companion source/sink arms | `insolation` (exists), `spectrum_xuv`, `orbital_phase` | `STAR_LUMINOSITY`, `STAR_XUV`, `STAR_ORBITAL_PHASE`, `STAR_COMPANION` | AC-P1-01, AC-P1-05; feeds AC-MR-0c (Star↔Interior tidal coupling) |
| **Interior** | 2 | Slow | **Energy**: interior-thermal arm; executes the **tidal Star→Interior paired transfer** (once/macro). (No new invariant — reuses Energy.) | `tectonic_mode` (enum: Mobile/Stagnant/Episodic), `heat_flux`, `dynamo_state` | `INTERIOR_TECTONIC`, `INTERIOR_DYNAMO`, `INTERIOR_RADIOGENIC` | AC-P1-01, AC-P1-03 (tectonic fork), AC-P1-05; AC-MR-0c |
| **Climate** | 3 | Intermediate | **Volatile(species)**: per-species escape (TERMINAL arm) — H/H2O/etc. escape to space. (Reads Carbon/Nitrogen owned by Geology; does not own them.) | `surface_temp` (exists), `albedo`, `pressure`, `sea_level`, `radiation_dose`, `climate_mode` (enum: Temperate/Runaway/Snowball/TideLocked) | `CLIMATE_CLOUD`, `CLIMATE_ESCAPE`, `CLIMATE_DOSE` | AC-P1-01, AC-P1-02 (rΔt on greenhouse feedback), AC-P1-03 (runaway/snowball), AC-P1-05; AC-MR-0c (climate↔biology, climate↔geology coupling) |
| **Geology (deep)** | 4 | Slow | **Carbon**: crust/mantle-carbonate arm. **Nitrogen**: crustal + mantle arms. **Volatile**: deep-mantle volatile arm (the AC-MR-0d **deferred cross-rate** debit). | (deep volatile inventory scalars) | `GEO_DEEP_VOLATILE`, `GEO_LIP`, `GEO_IMPACT` | AC-P1-01, AC-MR-0d (deep-volatile cross-rate closure), AC-P1-05 |
| **Geology (surface)** | 4 | Intermediate | **Carbon**: atmospheric-CO2 ↔ buried-organic-carbon ↔ standing-biomass arms; **Redox**: atm-O2(+), reduced-gas, per-cell reduced-crust(−), oxidized-mineral(0), buried-organic-carbon(−) arms; **Phosphorus**: per-cell available + buried-nutrient (the EXISTING `nutrient` array maps here). Weathering = continental + seafloor arms. | `exposed_silicate_area`, `continental_area`, `sediment`, `mineral_stocks` | `GEO_WEATHER`, `GEO_SEDIMENT`, `GEO_DELIVERY` | AC-P1-01, AC-P1-02c (depletion-terminal: reduced-crust→redox-escape arm, NOT oxidized-mineral), AC-P1-05; AC-MR-0d |
| **Life** | 5 | Fast | **Population**: the per-cell lineage-slot population reservoir (the EXISTING `lineage_population` array — **sole sink for ALL death**, transfer_population only). Couples Carbon (biomass↔organic), Redox (biogenic O2), Phosphorus (nutrient uptake) via paired transfers it does NOT own. | `mortality` (the one mortality field), `gpp`, per-slot demographic state in `biosphere` | `LIFE_REPRO`, `LIFE_DISPERSAL`, `LIFE_DISEASE`, `LIFE_ABIOGENESIS`, `LIFE_MORTALITY` | AC-P1-01, AC-P1-02b (integrated-mortality shrink), AC-P1-04 (boom-bust), AC-P1-05; AC-MR-00/0a (sigmoid source), AC-MR-0f (cycle-average — borderline) |

**Reservoir ownership rule (single-writer, AC-P0-06 + D-011):** an arm is OWNED by exactly one engine
(it is the sole emitter of `transfer`s that debit/credit it as a source). Cross-tier shared arms (atm
carbon, biogenic O2 + oxidized-mineral, reduced-gas, deep-mantle volatile/N) are **fine-tier owned**
per ARCHITECTURE §3.6.4: the fast/intermediate tier accumulates the integrated amount over `N_sub`;
the slow tier (Geology-deep) applies the **bit-identical** matching debit/credit at macro-commit
(deferred paired transfer — AC-MR-0d). This is why Geology is split deep(slow)/surface(intermediate).

**DrawAddr discipline:** every engine's draws use `engine_id == Engine::ID`, `cell_index`, `civ_index`,
and a per-engine `purpose_tag` from a small **frozen enum** (added to that engine's module, NOT to a
shared crate — keeps perturbation-independence, AC-P0-04). The `macro_tick` / `sub_step_coord` come
from the new `StepCtx` (ARCHITECTURE §4.1), so draws are correctly time-addressed (slow tier uses
`SLOW_TIER_SENTINEL` for `sub_step_coord`; fast/intermediate use the sim-time fraction).

---

## 3. Substrate-interface amendments P1 needs (the decision + rationale)

See ARCHITECTURE §4.1 for the frozen contract text. Summary of each P0 "frozen" contract P1 must
extend, why, and that it is a deliberate single-owner amendment (NOT a silent break):

1. **`Engine::advance` gains a `&StepCtx` parameter** (the central amendment — D-014).
   - *P0 state:* `advance(prev, next, arms, sched, evs)` passes NO `macro_tick` / `sub_step_coord`.
     The placeholder ENGINE had to HOLD the seed and pin `macro_tick=0`, `sub_step_coord=SLOW_TIER_SENTINEL`
     (see `crates/engines/src/placeholder.rs` module doc, which explicitly flags this as the P1 enrichment).
   - *Why P1 needs it:* every real engine makes **time-addressed draws** (a Star draw at macro_tick 5
     must differ from macro_tick 6; a Life draw at sub-step fraction 1/4 must differ from 3/4). Without
     the tick/sub-step coordinate the engine cannot reach a distinct `DrawAddr` per transition →
     determinism would be correct but the world would be FROZEN in time per coordinate. The seed +
     draw_schema_version still come from the `Header`, threaded via the host (engines stop holding them).
   - *Single-owner amendment:* `StepCtx` is a new `ages-schedule` value the host builds from the
     `MacroStepPlan` walk and passes by `&`. The `Engine` trait signature changes in `ages-engine`
     (single-owner). The placeholder engine + its tests update in lockstep (mechanical). FROZEN going
     forward. Rationale recorded as **D-014**.

2. **Generalize `Reservoirs` + the host closure check to a per-invariant registry** (D-015).
   - *P0 state:* `Reservoirs` wraps ONLY the `nutrient` (Phosphorus) array; the host runs
     `assert_closure` on Phosphorus alone (`P0_NUTRIENT_INVARIANT`). Population moves via
     `WorldState::transfer_population`. Energy/AngularMomentum/Carbon/Nitrogen/Redox/Volatile have NO
     reservoir arrays.
   - *Why P1 needs it:* AC-P1-01 requires **every** conserved invariant to close per committed
     transition. Each new engine adds private reservoir arrays; the host must check closure on each.
   - *Amendment:* `Reservoirs` becomes a registry of `(Invariant, &mut [Stock])` arms (still PRIVATE
     arrays, still built solely inside `with_reservoirs`, still the sole paired-`transfer` route — D-011
     preserved). The host iterates the registered invariants and calls `assert_closure` per invariant
     after the committed transition. The deferred cross-tier arms (fine-tier accumulated, slow-tier
     committed) close at macro-commit bit-identically (AC-MR-0d). Single-owner `ages-world` +
     `ages-engine`. Rationale recorded as **D-015**.

3. **Add committed activity / catastrophe / mode fields to `WorldState`** for the classifier (D-016).
   - *P0 state:* `committed_aggregates` hardcodes `activity = 0.0`, `catastrophe_open = false` because
     the P0 world has no such field (see `crates/schedule/src/classify.rs`). The classifier SHAPE is
     frozen but the inputs are stubbed.
   - *Why P1 needs it:* AC-P1-03 (catastrophe-active during a runaway/impact) and AC-P1-04 (biospheric-
     active during boom-bust) require the classifier to actually see activity/catastrophe. The
     scheduler's pre-shrink band (D-012, deferred to P1) needs a real tipping signal.
   - *Amendment:* add committed `activity: f64`, `catastrophe_open: bool` (or a small bitset of open
     catastrophes), `tectonic_mode`, `climate_mode` to `WorldState`; `committed_aggregates` reads them.
     Single-owner `ages-world`; the classifier read path is already frozen. Rationale **D-016**.

4. **Canonical floor-conflict event ordering** (AC-P1-02d) — host/scheduler hook (D-017).
   - *P0 state:* `plan_step_with_boundary` lands a single known boundary on a step edge; there is no
     handling for MULTIPLE boundary constraints closer than one step-floor width.
   - *Why P1 needs it:* AC-P1-02d requires that boundary constraints closer than a step-floor land on
     the EARLIEST, with all enclosed events processed at that single boundary in **canonical event
     order (event kind, then cell-index, then civ-index)**, plus a diagnostic — never a sub-floor step.
   - *Amendment:* the host collects per-engine boundary requests, the scheduler picks the earliest and
     the host processes enclosed events in the canonical sort order, emitting a `Diagnostic`. This is a
     host orchestration addition + a scheduler `plan_step` extension (collect a `&[BoundaryRequest]`),
     single-owner each. Rationale **D-017**.

5. **(No-op confirmation) `Invariant` set is sufficient.** The frozen `Invariant` enum already names
   Energy / AngularMomentum / Carbon / Nitrogen / Redox / Volatile(SpeciesId) / Phosphorus / Population
   — every P1 arm maps onto an EXISTING variant (no new invariant). `ArmId` already carries
   `ArmKind::Terminal` for escape/buried sinks. The depletion-terminal API (`depletion_plan`) and the
   `accumulate` closed form already exist. P1 introduces NO new conservation primitive — it only
   populates arrays + registers arms. Recorded for the orchestrator as **D-018** (the per-engine
   reservoir-arm assignment + engine-ID table above is the frozen ownership map).

---

## 4. Risk register + honest-scope deferrals (D-001)

### Highest-risk engines (2–3)
1. **Geology (Engine 4) — HIGHEST RISK.** It is the only engine spanning **two rate tiers** (deep =
   slow, surface = intermediate), it owns the **most conserved arms** (Carbon, Nitrogen, Redox,
   Phosphorus, plus the deep-volatile), and it is the engine that must make AC-MR-0d (the cross-rate
   deferred-transfer bit-identity) close. The mass-closed C/N/O2 redox loop with signed Redox arms is
   where a conservation residual is most likely. Mitigation: split into P1-GEOLOGY-DEEP /
   P1-GEOLOGY-SURFACE; land the deep-volatile deferred transfer FIRST against a synthetic surface
   accumulator before the real surface loop; lean on the existing signed-Redox ε_tol (Σ|arms|, L15).
2. **Climate (Engine 3) — HIGH RISK.** The super-linear OLR + greenhouse/vapor feedback is the
   stiffest term in the lower half (the rΔt-ceiling shrink, AC-P1-02a, exists precisely for it), and
   the runaway/snowball/tide-lock tipping (AC-P1-03) is a bifurcation the classifier + pre-shrink band
   must catch without chatter. Coupled to BOTH biology and geology (AC-MR-0c Lie-Trotter). Mitigation:
   land the tipping detector + climate_mode field behind the classifier amendment (D-016) early; prove
   the coupling-CFL ceiling holds the Lie-Trotter residual first-order before wiring Life.
3. **Life (Engine 5) — HIGH RISK on AC-P1-04 + AC-MR-0f.** The endogenous host-pathogen / maturation-
   lag oscillator must produce **non-monotonic boom-bust on a QUIESCENT, catastrophe-free** world
   (purely endogenous — not an exogenous impact). Tuning an oscillator to be both non-monotonic AND
   conservative AND admissible (integrated-mortality shrink) pre-calibration is delicate. AC-MR-0f's
   cycle-average accumulator on a "certified bounded attractor" is the borderline piece (below).

### Genuinely achievable in this P1 run
- AC-P1-01, AC-P1-02 (+02a/b/c/d), AC-P1-03, AC-P1-04, AC-P1-05, AC-MR-00, AC-MR-0a, AC-MR-0b,
  AC-MR-0c, AC-MR-0d, AC-MR-0e, AC-MR-01. All depend only on the lower-half engines + the existing
  numerics/scheduler/conserve substrate. These are the M2 acceptance set.

### Deferred (NOT planned for P1 — cannot be verified here)
- **AC-P1-06 (constraint-vs-DoF feasibility ledger)** → **P1.5 / M3.** It needs the crude P2/P3 stubs +
  abstract late-gate stand-ins (SPEC §P1.5) to be a real ledger. P1 only emits the per-engine DoF +
  per-gate scalar metadata (P1-FEASIBILITY-SEED) as the ledger's input. Marking AC-P1-06 as a P1 gate
  would be dishonest (D-001).
- **AC-MR-0f cycle-average accumulator** → **PLANNED but FLAGGED BORDERLINE.** It requires a *certified
  bounded attractor* for the biosphere — i.e. the Life oscillator must be proven to sit on a bounded
  limit cycle before the cycle-average fast-forward is conservative. Pre-calibration (no P5 bands) a
  certified attractor may not exist for a given seed. **Plan:** attempt AC-MR-0f against a synthetic
  bounded-oscillator world (not necessarily the full Life engine); if the full-engine attractor cannot
  be certified pre-calibration, AC-MR-0f's *full-engine* arm DEFERS to P5 and the harness asserts the
  synthetic-attractor version (which IS verifiable). The orchestrator must accept the synthetic arm as
  the P1 deliverable and record the full-engine deferral. (This is the single most likely P1 partial.)
- **Anything gated on the P2 science engine** (the docs' "borderline-fatal" engine 7), **P3 social-
  death terms into Life's mortality field (AC-P3-01)**, **P5 calibration bands / rarity floors** → out
  of P1 entirely. Life's mortality field is BUILT in P1 as the sole death owner, but the *social-death
  named terms* that enter it are a P3 concern; P1 only proves the field exists + closes the Population
  invariant with endogenous terms.

### Open questions for the orchestrator (no defensible default)
- **OQ-P1-A:** Should the `StepCtx` carry the absolute committed sim-time `t` in addition to
  `macro_tick`? The spec addresses draws by `macro_tick` + `sub_step_coord` (a fraction), which is
  sufficient for determinism; absolute `t` is convenient for rate integration but is derivable from
  `macro_tick × dt_macro`. Default proposed in D-014: carry `macro_tick`, `sub_step_coord`, and
  `dt` (the current step size); derive `t` if needed. Confirm at P1-SUBSTRATE-AMEND.
- **OQ-P1-B:** Is Geology's surface sub-component a SEPARATE `Engine` impl (its own ID slot) or one
  engine with two tier-phased `advance` calls? ARCHITECTURE §3.6 says "Geology's deep-volatile
  sub-component fires once per macro-step (slow), not per fine sub-step" — implying ONE engine ID (4)
  with the host firing its slow part once and its surface part per sub-step. But the frozen `Engine`
  trait has ONE `const RATE`. **This needs an orchestrator decision** (see D-018 note): either (a) two
  engine impls sharing ID-space (breaks the unique-ID `register` contract), or (b) a `RATE` that the
  host special-cases for Geology, or (c) the cleanest: Geology registers as TWO trait impls with
  distinct internal phase tags but the SAME engine number recorded in the record — requires a small
  `register` amendment to allow a declared dual-tier engine. Flagged; do NOT guess.

---

## §5 — DoF / constraint feasibility-ledger seed (input to AC-P1-06, runs in M3)

> **Honest scope (D-001 — CRITICAL).** This section is a PURE METADATA ARTIFACT. It does NOT run the
> feasibility ledger and **does NOT claim AC-P1-06**. AC-P1-06 (the constraint-vs-DoF feasibility ledger)
> runs in **M3 (P1.5)** against the crude P2/P3 stubs + abstract late-gate stand-ins (SPEC §P1.5);
> claiming it here would be dishonest. P1-FEASIBILITY-SEED ONLY enumerates, from the ACCEPTED P1 code,
> each engine's provisional tunable-constant DoF and the census-relevant deciding scalar its gate
> produces. The M3 ledger CONSUMES this table; its `acceptance_criteria` is empty (a metadata artifact).
>
> **Provenance / accuracy.** Every const name + value + deciding scalar below was read DIRECTLY from the
> accepted code: `crates/engines/src/{star,interior,climate,geology_deep,geology_surface,life}.rs` and
> `crates/constants/src/lib.rs`. All values are PROVISIONAL (D-006), frozen at P5 calibration. The
> non-`pub` module-scope consts are the engines' provisional physics knobs (D-006 pattern: engines hold
> physics consts at module scope, distinct from the versioned `ConstantsTable`).
>
> **Table format (chosen — noted per task).** The ledger-input format is not pinned by SPEC, so this seed
> uses one DoF↔constraint table per engine: columns = **Tunable const (DoF)** | **Provisional value** |
> **What it gates** | **Deciding scalar (constraint axis the ledger reads)**. The deciding-scalar column
> names the census-relevant gate output (mode tip / order parameter / catastrophe probability / boom-bust
> amplitude / conserved-arm balance) the M3 ledger will vary the DoF against.

### §5.0 Shared substrate DoF — `ConstantsTable::provisional()` (`crates/constants/src/lib.rs`)

These versioned consts gate ALL engines via the scheduler/classifier (not owned by any single engine).

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `gate_bands[0..4]` (center, half_width) | (0.25,0.05),(0.50,0.08),(0.75,0.10),(0.90,0.04) | gate sensitivity bands (membership, antichain) | per-gate band membership |
| `prior_spread` | 1.5 | seed-prior quantile spread | prior dispersion |
| `lambda[5]` | [0.0,0.10,0.25,0.40,1.20] | per-epoch accumulator decay `λ` | `accumulate` relaxation rate |
| `epsilon_depletion` | 1.0e-9 | reservoir depletion floor | depletion-terminal trigger (AC-P1-02c) |
| `step_floor` | 1.0e-6 | minimum admissible Δt (abort below) | floor-conflict / abort axis (AC-P1-02) |
| `n_sub[5]` | [1,2,4,8,16] | per-epoch fine sub-step counts | coarse==fine resolution |
| `hysteresis_widths[4]` | [0.01,0.02,0.02,0.015] | epoch-classifier hysteresis | classification-chatter band |
| `caps.*` (h/k/nodes/edges/derived/figure/bins) | 256/64/1024/4096/128/512/32 | bounded-growth arena ceilings | capacity saturation |

### §5.1 Star (Engine 1, Slow) — `star.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `INSOLATION_BASE` | 1.0 | genesis insolation floor | committed `insolation` (drives Climate) |
| `BRIGHTENING_RATE` | 0.01 | main-sequence brightening rate (saturating) | insolation vs stellar age |
| `INSOLATION_JITTER` | 0.05 | per-cell insolation jitter amplitude | insolation dispersion |
| `XUV_BASE` | 1.0 | young-star XUV flux baseline | `spectrum_xuv` (radiation dose input) |
| `XUV_DECAY_RATE` | 0.02 | XUV decay with age | XUV vs age |
| `XUV_JITTER` | 0.05 | per-cell XUV jitter amplitude | XUV dispersion |
| `ORBITAL_RATE` | 0.25 | orbital-phase advance / unit time | `orbital_phase` pacemaker rate |
| `ORBITAL_JITTER` | 0.01 | orbital-phase jitter amplitude | phase dispersion |
| `TIDAL_ENERGY_FRACTION` | 0.001 | orbital→spin Energy drained / firing | Energy-arm balance (orbital vs spin) |
| `TIDAL_ANGMOM_FRACTION` | 0.001 | orbital→spin AngularMomentum / firing | AngularMomentum-arm balance |
| `TIDAL_STAGE_FRACTION` | 0.0005 | orbital Energy STAGED for Interior commit | staged tidal forcing (Star→Interior, AC-MR-0d) |
| `BEAT_LABELS` | 256 | pacemaker beat label band | beat-label span |

**Census-relevant deciding scalar(s):** the conserved Energy + AngularMomentum arm balances (the
orbital/spin/companion arm sums the closure registry reads); the staged tidal-forcing amount handed to
Interior; committed `insolation` / `spectrum_xuv` / `orbital_phase` SoA fields downstream engines read.

### §5.2 Interior (Engine 2, Slow) — `interior.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `PRIMORDIAL_HEAT` | 0.2 | constant interior heat baseline | heat budget |
| `RADIOGENIC_DECAY_FRACTION` | 0.01 | radiogenic→interior-thermal / firing | Energy-arm balance (radiogenic decay) |
| `SURFACE_LOSS_FRACTION` | 0.3 | surface heat-loss share (shapes `heat_flux`) | committed `heat_flux` (Climate input) |
| `STAGNANT_CEIL` | 0.49 | vigor `<` ⇒ Stagnant lid (lower fork edge) | **`tectonic_mode`** order parameter (AC-P1-03) |
| `MOBILE_FLOOR` | 0.51 | vigor `>=` ⇒ Mobile lid; `[CEIL,FLOOR)` = Episodic | **`tectonic_mode`** fork; Episodic ⇒ `catastrophe_open` |
| `VIGOR_HEAT_BIAS` | 0.15 | max heat-budget bias on vigor draw | vigor signal (fork band reachability) |
| `DYNAMO_ON_THRESHOLD` | 0.5 | dynamo-on threshold on dynamo vigor | `dynamo_state` order parameter |
| `DYNAMO_ON_CODE` / `DYNAMO_OFF_CODE` | 0x0D01 / 0x0D00 | dynamo on/off diagnostic codes | dynamo-transition diagnostic |
| `TECTONIC_BEAT_BASE` | 0x7E00 | tectonic mode-change beat label base | mode-change beat |

**Census-relevant deciding scalar(s):** the **`tectonic_mode`** three-way fork (Stagnant/Episodic/Mobile)
— the AC-P1-03 tectonic order parameter — plus the catastrophe probability of a flip INTO Episodic
(`catastrophe_open` + `activity += 0.5`); the `dynamo_state` order parameter; the Energy-arm balance
(radiogenic + committed tidal forcing into interior-thermal).

### §5.3 Climate (Engine 3, Intermediate) — `climate.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `CARBON_BASELINE` / `NITROGEN_BASELINE` | 1.0 / 1.0 | defensive greenhouse baseline (unreg. arms) | greenhouse forcing floor |
| `TEMP_MAX` | 4.0 | surface-temp band ceiling (OLR `T⁴`) | `surface_temp` band / net-`T⁴` `[0,256]` |
| `RELAX_FRACTION` | 1.0 | temp relaxation fraction / firing | temp relaxation |
| `INSOLATION_GAIN` | 6.0 | insolation→absorbed-flux scale | net forcing |
| `GREENHOUSE_FORCING_GAIN` | 40.0 | greenhouse→net-forcing scale | net forcing |
| `HEATFLUX_GAIN` | 4.0 | interior `heat_flux`→surface scale | net forcing |
| `ALBEDO_BASE` / `ALBEDO_ICE` / `ALBEDO_CLOUD` | 0.15 / 0.6 / 0.2 | bare-rock / ice-albedo / cloud albedo | albedo (ice-albedo feedback) |
| `GREENHOUSE_GAIN` | 1.0 | greenhouse saturation ceiling | greenhouse forcing |
| `VAPOR_FEEDBACK_GAIN` | 1.5 | water-vapor STIFF feedback gain | **greenhouse growth rate `r`** (rΔt ceiling, AC-P1-02a) |
| `GREENHOUSE_SAT_SCALE` | 100.0 | greenhouse saturation scale | greenhouse stiffness band |
| `ESCAPE_FRACTION_MAX` | 0.02 | max atmospheric-volatile escape / firing | Volatile-arm balance (terminal escape) |
| `RUNAWAY_TEMP` | 2.2 | runaway tip threshold (TUNED ↓ from 3.0, D-022) | **`climate_mode`** tip (hot) ⇒ `catastrophe_open` |
| `SNOWBALL_TEMP` | 0.6 | snowball tip threshold | **`climate_mode`** tip (cold) ⇒ `catastrophe_open` |
| `FORCING_SWING` | 5.0 | per-firing forcing swing (TUNED ↓ from 130, D-022) | tip reachability / quiescent-span probability |
| `COUPLING_RATE` | 1.0 | climate↔bio/geo coupling rate (`dt·rate`) | coupling-CFL magnitude (AC-MR-0c) |
| `CLIMATE_BEAT_BASE` / `COUPLING_CFL_CODE` | 0x7C00 / 0x0C0F | mode-tip beat base / CFL diag code | mode-tip beat / CFL diagnostic |

**Census-relevant deciding scalar(s):** the **`climate_mode`** tip (Temperate/Runaway/Snowball, with
TideLocked reserved) — the AC-P1-03 runaway/snowball fork at `RUNAWAY_TEMP` / `SNOWBALL_TEMP` — and the
catastrophe probability of a tip (`catastrophe_open` + `activity`); the STIFF greenhouse growth rate `r =
2·VAPOR_FEEDBACK_GAIN·t·v/(1+v)` (`greenhouse_growth_rate`, reported via `propose_fluxes` as the rΔt-ceiling
`Flux::growth` — AC-P1-02a); the Volatile-arm balance (terminal escape).

### §5.4 Geology-deep (Engine 4, Slow) — `geology_deep.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `LIP_THRESHOLD` | 0.993 | LIP/large-impact draw threshold (TUNED ↑ from 0.85, D-022) | **LIP catastrophe probability** ⇒ `catastrophe_open` |
| `LIP_TECTONIC_BIAS` | 0.005 | active-interior threshold bias (TUNED ↓ from 0.15, D-022) | LIP probability vs `tectonic_mode` |
| `OUTGAS_SHAPE_FRACTION` | 0.25 | outgassing draw shaping of deep-volatile inventory | `deep_volatile_inventory` (diagnostic) |
| `LIP_BEAT_BASE` / `LIP_BEAT_LABELS` | 0x7D00 / 16 | LIP beat label base / span | LIP catastrophe beat |
| `LIP_ACTIVITY_BUMP` | 0.5 | activity bump on a LIP | `activity` axis |

**Census-relevant deciding scalar(s):** the **LIP / large-impact catastrophe probability** (draw `>=`
tectonically-biased `LIP_THRESHOLD`) ⇒ `catastrophe_open` + `activity += LIP_ACTIVITY_BUMP`; the
conserved Carbon / Nitrogen / deep-Volatile (`SpeciesId(1)`) cross-tier arm balances closed bit-identically
at macro-commit (AC-MR-0d). Geology-deep moves conserved quantity ONLY via `commit_deferred` (no
independent flux this wave).

### §5.5 Geology-surface (Engine 5, Intermediate) — `geology_surface.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `EPSILON_DEPLETION` | 1.0e-9 | depletion floor coeff (mirrors table) | reduced-crust depletion-terminal (AC-P1-02c) |
| `R_MAX` | 1.0e6 | reference reduced-crust max (floor = ε·R_MAX) | depletion floor scale |
| `WEATHERING_FRACTION_MAX` | 0.02 | max silicate-weathering CO2 drawdown / firing | Carbon-arm balance (atm-CO2 drawdown) |
| `PHOTOSYNTHESIS_FRACTION_MAX` | 0.03 | max photosynthetic CO2→biomass fix / firing | Carbon-arm balance (drawdown) + Redox O2 |
| `RESPIRATION_FRACTION` | 0.4 | biomass→atm-CO2 respired / firing | Carbon-arm balance (return leg) |
| `BURIAL_FRACTION` | 0.1 | biomass→buried-organic / firing | Carbon + Redox buried-organic arm |
| `PHOSPHORUS_FRACTION_MAX` | 0.02 | available↔buried Phosphorus / firing (never terminal) | Phosphorus-arm balance |
| `SUBDUCTION_FRACTION` | 0.005 | cross-tier subduction accrual share | deferred Carbon/deep-Volatile accrual (AC-MR-0d) |
| `O2_PER_CARBON` | 1.0 | Redox electron-equiv yield / carbon fixed | **signed Redox-arm balance** (Σ|arms|) |
| `DEPLETION_TERMINAL_CODE` | 0x0DEC | depletion-terminal landing diagnostic | depletion-terminal diagnostic (AC-P1-02c) |

**Census-relevant deciding scalar(s):** the conserved **mass-closed C/N/O2 loop arm balances** — the
signed Redox-arm sum (Σ|arms| tolerance, L15), the Carbon atm-CO2↔biomass↔buried-organic balance, the
Phosphorus available↔buried (never-terminal) balance — plus the reduced-crust depletion-terminal landing
to the redox-escape sink (AC-P1-02c); the cross-tier subduction accrual feeding Geology-deep's commit.

### §5.6 Life (Engine 6, Fast) — `life.rs`

| Tunable const (DoF) | Provisional value | What it gates | Deciding scalar (constraint axis) |
|---|---|---|---|
| `GROWTH_RATE` | 1.3 | cohort growth rate toward capacity | boom rise rate |
| `SENESCENCE_RATE` | 0.02 | baseline senescence mortality | mortality floor |
| `DISEASE_MORTALITY_GAIN` | 1.4 | pathogen-driven mortality gain | **boom-bust bust depth** (mortality ≫ births) |
| `PATHOGEN_TRANSMISSION` | 0.9 | pathogen growth scaled by host crowding | pathogen wave amplitude |
| `PATHOGEN_RECOVERY` | 0.25 | pathogen clearance/decay `λ` (low ⇒ lag) | **oscillation lag / period** |
| `MATURATION_FRACTION` | 0.6 | fraction of births maturing this firing | overshoot / ringing (lagged recruitment) |
| `CAPACITY_SCALE` | 30.0 | productivity→carrying-capacity scale | boom ceiling (capacity) |
| `ABIOGENESIS_THRESHOLD` | 1.0 | complexity-threshold crossing on cohort | abiogenesis beat (first crossing) |
| `DISPERSAL_FRACTION` | 0.05 | inter-cell dispersal fraction | spatial population spread |
| `ABIOGENESIS_BEAT_LABEL` | 0x11FE | abiogenesis beat channel | abiogenesis beat |

**Census-relevant deciding scalar(s):** the **endogenous boom-bust amplitude / non-monotonicity** of the
standing Population — the host-pathogen + maturation-lag oscillator (AC-P1-04, non-monotonic on a
quiescent catastrophe-free world); the boom-bust transient's `activity` contribution; the conserved
Population-arm balance (the one mortality field — sole death owner, `transfer_population` only), reported
to the scheduler via `propose_fluxes` as a negative-`rate` `Flux::additive` mortality term for the
integrated-mortality positivity shrink (AC-P1-02b).

### §5.7 Summary + handoff to M3

- **Engines covered:** 6 (Star, Interior, Climate, Geology-deep, Geology-surface, Life) + the shared
  `ConstantsTable` substrate DoF (§5.0).
- **Tunable consts enumerated:** 12 (Star) + 9 (Interior) + 17 (Climate) + 5 (Geology-deep) + 10
  (Geology-surface) + 10 (Life) + 8 substrate rows = **71 DoF rows** across the seven tables.
- **Deciding scalars (constraint axes the M3 ledger reads):** `tectonic_mode` fork (Interior, AC-P1-03);
  `climate_mode` tip + greenhouse growth rate `r` (Climate, AC-P1-03 / AC-P1-02a); LIP catastrophe
  probability (Geology-deep); mass-closed C/N/O2 + signed-Redox + Phosphorus arm balances + depletion-
  terminal (Geology-surface, AC-P1-02c); endogenous boom-bust amplitude + Population balance (Life,
  AC-P1-04 / AC-P1-02b); plus the conserved Energy / AngularMomentum / Volatile arm balances and the
  scheduler's step-floor / rΔt / coupling-CFL axes.
- **Status:** metadata seed ONLY. **AC-P1-06 is DEFERRED to M3 (P1.5)** and is NOT claimed in P1 (D-001).
  The M3 feasibility ledger consumes this table; it cannot run in P1 because it requires the crude P2/P3
  stubs + abstract late-gate stand-ins that do not exist until P1.5.
