# ARCHITECTURE — Ages

> **Purpose.** The structure + **frozen interface contracts** fresh parallel agents build against.
> Distilled from `docs/architecture-build-plan.md` (§1 shape, §2 modules, §4 verification, §5.2
> FP-determinism, §5.3 bounded growth) and `docs/engine-diagram.md`; governed by SPEC.md and
> DECISIONS D-002/D-003/D-005/D-007/D-008. The science *grammar* and *numeric constant values* are
> deliberately conceptual — deferred to SPEC + the versioned `constants` table (D-006/D-007).
> Where a contract is stable for parallel work it is marked **FROZEN**; where it will move under
> later phases it is **PROVISIONAL**.

---

## 1. Stack & rationale

**Rust, edition 2021, toolchain pinned 1.94.1** via `rust-toolchain.toml` (channel = `1.94.1`,
components = `clippy, rustfmt, llvm-tools-preview`, profile = `minimal`). Doc-mandated, not
discretionary (build-plan §1.1, DECISIONS D-002): the spec's hard constraints — per-build FP
determinism with controllable FMA/`fast-math`/`libm`, no-GC deep-time performance, type-enforceable
paired-flux conservation, stateless coordinate RNG, single static terminal-only binary — select the
runtime. Rust makes the spec's invariants *mechanically enforceable* (newtypes + borrow checker give
encapsulation + non-aliasing for free; closure stays the one runtime-checked invariant). Durable
state is **`f64`** (D-008); fixed-point cross-machine identity is a documented future hatch localized
to the numerics layer, **not** a P0 task.

**Dependency posture (D-003):** the P0/P1 kernel is **std-only**. The coordinate RNG is a hand-rolled
counter/hash; grid/conservation/scheduler are pure arithmetic; the record is a plain typed value.
External crates enter only at the layer that needs them (NDJSON serialization at the edge; a TUI crate
at P4) and only with justification. Dev-deps for testing (`proptest`) are admissible.

---

## 2. Cargo workspace layout

A workspace splits the four foundation disciplines + record + classifier + engine-host + cli into
separate crates, plus a single `constants` crate (D-007) and test/harness crates. Foundation crates
are dependency-light and have **no dependency on any engine** (§7 DAG).

```
Ages_V2/
  rust-toolchain.toml          # CROSS-CUTTING (single-owner) — pins 1.94.1 + components
  Cargo.toml                   # CROSS-CUTTING (single-owner) — [workspace] members + shared [profile.*]
  Cargo.lock                   # CROSS-CUTTING (single-owner) — committed; deny gate reads it
  deny.toml                    # CROSS-CUTTING (single-owner) — cargo-deny policy (§5)
  rustfmt.toml                 # CROSS-CUTTING (single-owner) — fmt config (§5)
  .cargo/config.toml           # CROSS-CUTTING (single-owner) — codegen/profile FP flags (§4)
  crates/
    constants/        # ages-constants : THE versioned constants table (D-007). Pure data + the
                      #   canonical-serialization + constants-content fingerprint. NO logic, NO deps.
                      #   CROSS-CUTTING: the table struct is single-owner / collision-hazard.
    numerics/         # ages-numerics : coordinate RNG (counter-hash), seed->prior quantile
                      #   expansion, pinned-FP conventions, canonical reductions (N_cells pairwise
                      #   tree / integer), FP-env set+assert helper. std-only.
    grid/             # ages-grid : equal-area tessellation, stable cell index, fixed neighbor
                      #   order, per-cell area. std-only.
    conserve/         # ages-conserve : named reservoirs, Stock newtype, the ONLY pub `transfer`,
                      #   terminal sinks, read-only assert_closure, positivity-admissibility probe.
    schedule/         # ages-schedule : master clock, macro/fine nesting, epoch classifier +
                      #   hysteresis, step-size policy + coupling-CFL ceiling.
    world/            # ages-world : Header (schema-versioned), WorldState SoA + bounded arenas,
                      #   Event/keyframe value, StepError. The shared schema/registry of state types.
                      #   CROSS-CUTTING: WorldState field registry + Header are single-owner.
    engine/           # ages-engine : the `Engine` trait + the pure `step()` kernel host that drives
                      #   the fixed engine order under read-old/write-new. Engines crates plug in here.
    engines/          # ages-engines : engine impls (placeholder in P0; Star..Knowledge P1+).
                      #   One module per engine; collision-managed per-engine, not per-file.
    record/           # ages-record : in-memory event/keyframe value + the record Header projection
                      #   (engine 12's value type). NO I/O.
    classifier/       # ages-classifier : trivial pure record -> outcome-class reader (P0/P1).
    edge/             # ages-edge : NDJSON writer, backpressure, catch_unwind boundary, FP-owning
                      #   dedicated kernel thread spawn. The ONLY crate that does I/O. (serde_json here.)
    cli/              # ages-cli : `ages run` / reproduce / re-render. Binary crate. TUI deferred to P4.
  harness/
    determinism/      # golden-seed byte-identity, thread-count invariance, RNG perturbation (AC-P0-*)
    conservation/     # closure + positivity-admissibility stress (AC-P0-02, AC-P1-02*)
    multirate/        # seven-arm multi-rate stepping harness (AC-MR-00..0f)
    oracle/           # P2 known-law oracle worlds (language-agnostic; outlives the prototype)
```

**Collision hazards (serialize or single-owner, per orchestration rules).** Edits to these must be
owned by one agent at a time: workspace `Cargo.toml` / `Cargo.lock`, `rust-toolchain.toml`,
`.cargo/config.toml`, `deny.toml`, `rustfmt.toml`; the `ages-constants` table struct (every constant
addition touches it); `ages-world`'s `Header` and the `WorldState` field registry (every engine that
owns a new quantity edits it). Everything else (one engine module, one harness arm) is independently
buildable.

---

## 3. FROZEN INTERFACE CONTRACTS for P0

These signatures are what P0 implementer agents code against. Symbolic constants (`H`, `K`, `λ`,
`N_SUB`, caps) live in `ages-constants`; numeric *values* are PROVISIONAL (D-006), the *shapes* below
are FROZEN.

### 3.1 Header — schema-versioned, the complete & only run-determining input — **FROZEN**

```rust
/// ages-world. The complete & only run-determining input (build-plan §2.3, LEARNINGS L06).
/// Four non-seed identity axes, each keyed to exactly ONE perturbation (NF-6 split gate).
#[derive(Clone, PartialEq)]
pub struct Header {
    pub header_schema_version: u16,        // versions THIS struct's layout
    pub seed: u64,

    // --- run-determining values (perturb trajectories, not identity axes) ---
    pub constants: ConstantsTable,         // ages-constants: gate bands, λ, ε_depletion, caps, ...
    pub grid: GridParams,                  // cell count N_cells (+ planet radius from prior)
    pub schedule: ScheduleParams,          // epoch thresholds + hysteresis widths, λ, step-floor,
                                           //   per-epoch N_sub, coupling-CFL caps
    pub reduction_partition_count: u32,    // FIXED, header-recorded — NOT detected CPU count
    pub engine_order: EngineOrder,         // fixed 1->12 + intra-macro-step nesting order

    // --- four identity axes ---
    pub draw_schema_version: u16,          // bump iff a draw is added/removed/repurposed
    pub constants_content_fp: u64,         // hash over canonical serialization of constant VALUES
    pub build_platform_fp: u64,            // binary/machine fingerprint
    pub feed_schema_version: u16,          // event-field / keyframe-layout version (layout only)
}

/// Reproduce gates on the FULL header (draw-schema + constants-content + build/platform).
/// Re-render gates on feed_schema_version ONLY. Conflating them is a defect (NF-6).
impl Header {
    pub fn reproduce_key(&self) -> (u16, u64, u64);   // (draw_schema, constants_content, build)
    pub fn render_key(&self) -> u16;                  // feed_schema_version
}
```

### 3.2 WorldState — per-cell SoA + bounded-entity arenas — **FROZEN (shape) / PROVISIONAL (field set)**

The SoA *shape* and arena discipline are FROZEN; the concrete field set grows per engine in P1+
(PROVISIONAL, single-owner edits to `ages-world`).

```rust
/// ages-world. Structure-of-arrays keyed by stable indices; bounded entities as arenas (NF-3).
pub struct WorldState {
    pub n_cells: usize,                    // == Header.grid cell count
    pub n_civ: usize,

    // Per-cell SoA (one Vec per scalar field, len == n_cells, stable cell index):
    pub insolation:  Vec<f64>,
    pub surface_temp: Vec<f64>,
    pub nutrient:    Vec<Stock>,           // reservoirs are Stock (see 3.3), never bare f64
    // ... (one array per owned per-cell quantity; grows in P1, single-owner)

    // Bounded-entity arenas (fixed capacity, integer-index refs, never pointers — §6):
    pub biosphere:  CellArena<LineageSlot, K>,          // per-cell fixed-K lineage slots
    pub knowledge:  CivCellArena<KnowledgeArena>,       // per-(cell,civ) fixed-capacity graph
    pub figures:    FixedCap<FigureSlot, FIGURE_CAP>,   // hard-capped notable-figures cast
}

/// A reservoir cell holds a Stock newtype — NOT a bare f64 — so the only way to change it is transfer.
pub struct LineageSlot { pub traits: TraitVec, pub population: Stock, pub trophic: u8 }
pub enum FigureSlot { Live(FigureState), Retired(RecordRef) }   // ceiling = array bound, not a counter
```

### 3.3 Conservation: reservoirs + the SINGLE `transfer` + read-only closure — **FROZEN**

The single `pub transfer` is the **only** public stock mutator. `Stock`'s inner `f64` is **private**
and there is **no** `pub` setter / `DerefMut` / `+=` — any other mutation route does not compile
(AC-P0-06). D-008: durable state is `f64` + canonical pairwise-tree reduction; a *specific* reservoir
may adopt an exact integer accumulator, where closure degenerates to equality.

```rust
/// ages-conserve. The conserved quantity. Inner value is PRIVATE — no pub mutator outside transfer.
#[derive(Clone, Copy, PartialEq)]
pub struct Stock(f64);                     // private field; constructed only via Reservoirs::seed
impl Stock { pub fn value(&self) -> f64 { self.0 } }   // read-only accessor; NO pub write path

/// The named reservoir set (build-plan §2.1 / SPEC §3.3). Each invariant = sum over its arms.
pub enum Invariant {
    Energy, AngularMomentum, Carbon, Nitrogen, Redox,
    Volatile(SpeciesId), Phosphorus, Population,
}

/// THE ONLY public stock mutator: paired debit/credit of the identical amount (LEARNINGS L03).
/// `from`/`to` are typed reservoir-arm handles; amount is the integrated quantity (non-negative).
/// A terminal sink is an arm flagged terminal (escape/buried); positivity is enforced UPSTREAM by
/// the scheduler (shrink the step), never here. Returns the move for the record; closure is asserted
/// separately after the committed transition.
pub fn transfer(arms: &mut Reservoirs, from: ArmId, to: ArmId, amount: f64)
    -> Result<TransferReceipt, ConserveError>;

/// Canonical reduction: fixed-shape N_cells-keyed pairwise (binary) tree — pure fn of arms.len().
/// NOT Kahan-sequential (order-dependent). Integer/fixed-point arms reduce exactly. (LEARNINGS L02)
pub fn canonical_sum(arms: &[f64], n_cells: usize) -> f64;

/// Read-only closure check after EVERY committed transition. NEVER clamps/rescales/redistributes.
/// ε_tol = ε · log2(N_cells) · Σ|arms|  (ε≈2.2e-16; Σ|arms| = sum of absolute arm magnitudes,
/// NOT a net |R_max|). Integer path ⇒ exact equality (tol == 0). Applied PER committed transition
/// (N_sub is not a multiplier). A residual past tolerance => Err, which FAILS the run. (NF-2)
pub fn assert_closure(inv: Invariant, arms: &[f64], n_cells: usize) -> Result<(), ClosureResidual>;

/// Positivity admissibility probe — feeds the scheduler, does not mutate. True iff the proposed
/// fluxes keep every arm >= 0 over the step (else the scheduler shrinks Δt). (AC-P1-02)
pub fn admissible(arms: &[f64], proposed: &[Flux], dt: f64) -> Admissibility;
```

Closed-form accumulator (numerically safe, NOT Euler — LEARNINGS L03 / AC-MR-00/0a) lives in
`ages-numerics`:

```rust
/// A(t+Δt) = A(t)·exp(−λΔt) + r̄·(−expm1(−λΔt))/λ ; below a versioned λΔt threshold use the series
/// r̄·Δt·(1 − λΔt/2 + (λΔt)²/6) which carries to the λ=0 limit A + r̄·Δt. r̄ held at committed value.
pub fn accumulate(a0: f64, lambda: f64, r_bar: f64, dt: f64) -> f64;
```

### 3.4 Coordinate-RNG address + stateless draw — **FROZEN**

```rust
/// ages-numerics. Stateless counter-addressed RNG (build-plan §1.3, LEARNINGS L04). No shared stream.
/// Pinned, NON-OVERLAPPING field widths — adding/removing/reordering a draw perturbs no other (AC-P0-04).
/// The sub-step coordinate is the sim-time FRACTION in the macro-step (schedule-invariant), NOT an
/// ordinal index, so changing N_sub does not re-index draws (engine-diagram cross-cutting box).
#[derive(Clone, Copy)]
pub struct DrawAddr {
    pub seed: u64,
    pub draw_schema_version: u16,
    pub macro_tick: u64,
    pub sub_step_coord: u32,     // hierarchical sim-time fraction (reserved sentinel for slow tier)
    pub engine_id: u8,
    pub cell_index: u32,
    pub civ_index: u16,
    pub purpose_tag: u16,        // disambiguates multiple draws at one address
}

pub fn draw_u64(addr: DrawAddr) -> u64;     // stateless counter-hash; pure fn of the address
pub fn draw_unit(addr: DrawAddr) -> f64;    // u64 -> [0,1) via the pinned, deterministic conversion

/// Seed -> prior quantile expansion under pinned libm (named seed prior), pure inverse-CDF path.
pub fn quantile(prior: PriorId, u: f64) -> f64;
```

### 3.5 Cell grid — **FROZEN**

```rust
/// ages-grid. Equal-area tessellation; stable cell index; fixed neighbor order; per-cell area.
pub struct Grid { /* opaque topology */ }
impl Grid {
    pub fn new(n_cells: usize, planet_radius: f64) -> Grid;
    pub fn n_cells(&self) -> usize;
    pub fn area(&self, cell: u32) -> f64;            // rescales when planet size changes
    pub fn neighbors(&self, cell: u32) -> &[u32];    // FIXED order, stable at all grid sizes
}
```

### 3.6 Scheduler: step policy + epoch classifier + nesting — **FROZEN (interface) / PROVISIONAL (thresholds)**

```rust
/// ages-schedule. Pure fn of committed state + constants. (build-plan §1.3 / §2.1)
#[derive(Clone, Copy, PartialEq)]
pub enum EpochClass {
    SterileQuiescent, BiosphericQuiescent, BiosphericActive, Civilizational, CatastropheActive,
}

pub struct Schedule {
    pub dt_macro: f64,
    pub n_sub: u32,                 // fine sub-steps this macro-step (1 on sterile-quiescent)
    pub epoch: EpochClass,
}

/// Epoch classification with HYSTERESIS (prevents chatter, incl. outer/pre-shrink band). (AC-P0-03)
pub fn classify(prev: &WorldState, prev_epoch: EpochClass, c: &ConstantsTable) -> EpochClass;

/// Step-size policy: shrinks Δt for positivity (AC-P1-02), the rΔt ceiling (AC-P1-02a),
/// integrated-mortality (AC-P1-02b), and the COUPLING-CFL ceiling
/// (macro-Δt × coupling-rate < versioned cap per tight pair — climate↔biology, climate↔geology).
pub fn plan_step(prev: &WorldState, epoch: EpochClass, c: &ConstantsTable) -> Schedule;
```

**Exact intra-macro-step nesting (run-determining header constant — build-plan §1.3):**

1. **Slow engines fire once at macro-step start**, in canonical order (incl. Geology's
   **deep-volatile sub-component** — once per macro-step, *not* per fine sub-step).
2. Then **`N_sub` fine sub-steps**; each sub-step fires **intermediate engines (Climate,
   Geology-surface) in canonical order, then fast engines in canonical order**, every engine reading
   the **previous sub-step's committed** state (read-old/write-new recurses into sub-steps).
3. The record sees the **final sub-step as the macro-step transition**.
4. Cross-tier shared reservoirs are **fine-tier owned**: the fast tier accumulates the integrated
   amount over `N_sub`; the slow tier applies the **bit-identical** matching debit/credit at
   macro-commit (deferred paired transfer — AC-MR-0d).

### 3.7 The pure step kernel + Engine trait — **FROZEN**

```rust
/// ages-engine. The pure deterministic kernel (build-plan §1.2). Reads committed prev state via &,
/// writes disjoint new arrays via &mut, draws ONLY from coordinate RNG, moves quantity ONLY via
/// transfer. NO I/O, NO logging, NO clock, NO global mutable state. Failures are VALUES. (NF-7)
pub fn step(prev: &WorldState, schedule: &Schedule)
    -> Result<(WorldState, Vec<Event>), StepError>;

/// Every engine is a pure transform the kernel host invokes in fixed order.
pub trait Engine {
    const ID: u8;                                  // engine number 1..=12
    const RATE: RateClass;                         // Slow | Intermediate | Fast
    /// Reads prev-committed via &; writes its OWNED disjoint arrays of `next` via &mut; emits events.
    /// May call transfer(...) on `arms`; may draw via DrawAddr. Never panics — errors are returned.
    fn advance(
        &self,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError>;
}
```

### 3.8 Event / keyframe value + StepError — **FROZEN**

```rust
/// ages-record. Engine 12's in-memory value (sparse — NOT a dense per-step dump, NF-4).
pub enum Event {
    Keyframe(Keyframe),                 // committed render-state incl. committed epoch class;
                                        //   EXCLUDES scheduler/pending-integration => re-render only
    Beat(BeatKind),                     // typed event; carries the core-emitted archetype LABEL field
    PromotionDeferred { civ: u16 },     // figures cast full (§6)
    Diagnostic(Diagnostic),             // structured channel the edge consumes (no in-kernel logging)
    RunEnd,                             // clean end
    RunAborted(AbortCause),             // edge renders this from a returned StepError
}

pub enum AbortCause { ConservationResidual, AdmissibilityExhaustion, PanicUnwind }

/// Failures-as-values (NF-7). Engines NEVER panic / log / eprintln.
pub enum StepError {
    ConservationResidual { inv: Invariant, residual: f64, tol: f64 },
    AdmissibilityExhausted { arm: ArmId },   // step-floor reached, still inadmissible
    Schema(SchemaError),
}
```

### 3.9 Record header + NDJSON edge boundary — **FROZEN (boundary) / PROVISIONAL (payload layout)**

```rust
/// ages-edge — the ONLY crate that does I/O. The kernel emits Vec<Event>; the edge serializes.
/// Normative NDJSON: one JSON object per newline-terminated UTF-8 line, header object LEADING,
/// keyframes inline as a typed event, events in emit order. Live feed and on-disk record are ONE
/// shared projection function (no dual-write). (SPEC §3.4 / AC-P0-07)
pub trait FeedWriter {
    fn write_header(&mut self, h: &Header) -> io::Result<()>;     // leads the stream
    fn write_event(&mut self, e: &Event) -> io::Result<()>;      // emit order, sparse
}
/// The edge owns the catch_unwind boundary (panic -> RunAborted(PanicUnwind), best-effort flush)
/// and spawns the dedicated FP-owning kernel thread (§4). Backpressure lives here, not in the kernel.
```

---

## 4. FP-determinism build configuration (build-plan §5.2, NF-1)

**Profile / codegen (`Cargo.toml` + `.cargo/config.toml`, single-owner):**

```toml
# Cargo.toml — shared workspace profiles
[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1          # deterministic codegen; no cross-unit reordering surprises
panic = "unwind"           # the edge's catch_unwind boundary needs unwinding
overflow-checks = true     # arithmetic bugs fail loudly, never wrap silently

[profile.dev]
overflow-checks = true
```

```toml
# .cargo/config.toml — NO fast-math, FMA contraction OFF
[build]
rustflags = [
  "-Cllvm-args=-fp-contract=off",   # a*b+c rounds the same every build (FMA contraction off)
  "-Ctarget-cpu=x86-64-v2",         # PINNED ISA baseline — no host-specific FP codegen
]
# Forbidden everywhere: -ffast-math, -Cllvm-args=-enable-unsafe-fp-math, value-unsafe reassociation.
```

**Kernel-entry FP-env discipline (`ages-numerics`, called at every `step()` entry):**

```rust
/// SET (not merely assert) round-to-nearest-even, and ASSERT FTZ/DAZ are OFF, at every step() entry.
/// MXCSR/FPCR is per-thread, so this is robust only because the kernel runs on its own thread.
pub fn enter_kernel_fp_env() -> FpGuard;   // sets RNE; debug-asserts FTZ==0 && DAZ==0; restores on drop
```

The **edge spawns a dedicated kernel thread that owns its FP env**; TUI/CLI run on a separate thread
so no third-party crate can flip the kernel thread's control bits mid-run.

**CI fast-math dependency gate (BLOCKING):** a CI step audits the **full transitive** dependency
graph and **fails the build if any dependency is compiled with fast-math or any non-default FP codegen
flag** (value-unsafe reassociation, contraction defaults, FTZ-by-default targets). The golden-seed +
same-build cross-check tests (§4.1 of the build-plan) are the backstop enforcement.

---

## 5. Quality bars (ratifies + tightens DECISIONS D-005)

| Gate | Tool | Bar | Blocking? |
|---|---|---|---|
| Build | `cargo build --release` | clean | **yes** |
| Type-check | `cargo check --all-targets` | clean | **yes** |
| Lint | `cargo clippy --all-targets -- -D warnings` | clean, `-D warnings` + `-D clippy::all -D clippy::pedantic` (allow-list narrow, per-crate `#![deny]`); deny `clippy::float_cmp` outside conservation tests, `clippy::unwrap_used`/`expect_used`/`panic`/`todo` in kernel crates (engines never panic) | **yes** |
| Format | `cargo fmt --check` | clean; `rustfmt.toml`: `edition=2021`, `max_width=100`, `imports_granularity="Crate"`, `group_imports="StdExternalCrate"` | **yes** |
| Supply chain | `cargo deny check` | `deny.toml`: advisories=deny, **bans** (deny multiple-versions + a known-fast-math/value-unsafe ban list), licenses allow-list (MIT/Apache-2.0/BSD/Unicode/Zlib), sources=crates.io-only | **yes** |
| Coverage | `cargo llvm-cov` | **≥ 90% line coverage** on kernel crates (numerics, grid, conserve, schedule, world, engine, record, classifier); `transfer`/`assert_closure`/`accumulate`/reductions **100%** (single trusted mutators) | **yes** |
| Mutation | `cargo mutants` | **≥ 80% caught on changed code** per milestone; **conserve + numerics reduction/accumulator paths ≥ 90%** | **yes (per milestone)** |
| Determinism + conservation harnesses | `harness/*` | **zero** failures (golden-seed byte-identity, thread-count invariance, RNG perturbation, closure, admissibility) | **yes** |
| Smoke | `ages run` placeholder sub-smoke | byte-identical twice + closure (SPEC §7.2) | **yes** |

**Per-milestone gate order (must pass in sequence):**
`build → type-check → clippy → fmt → deny → test+coverage → (milestone) mutation → smoke`.

Tools `cargo-deny`, `cargo-llvm-cov`, `cargo-mutants` are `cargo install`ed in bootstrap (LEARNINGS
L01). If a tool genuinely cannot install, substitute the best mechanism (raw `-C instrument-coverage`
+ `llvm-profdata`/`llvm-cov`) and record it in DECISIONS rather than dropping the gate (D-004).

---

## 6. Bounded-growth type enforcement (build-plan §5.3, NF-3)

Made un-regressable at the **type level** in P0/P1 — ceilings are array bounds, not counters:

- **Knowledge arena** — `KnowledgeArena { nodes: [Node; H], edges: [Edge; MAX_EDGES],
  derived: [DerivedChannel; MAX_DERIVED] }` with refs as `NodeId(u16)` integer indices, **never
  pointers** (determinism/serialization-safe by construction). Eviction overwrites the lowest-scoring
  *eligible leaf*; **dependency-protected** (a node with live descendants or in-use derived channel is
  ineligible); ties broken on the canonical content-key tuple. Memory product
  `N_cells × N_civ × (H + MAX_EDGES + MAX_DERIVED)` is a real budgeted sizing constraint.
- **Fixed-K lineage slots** — `CellArena<LineageSlot, K>` per cell; speciation = slot split,
  least-distinct-pair merge when full. K versioned.
- **Fixed-bin trait vectors** — `TraitVec([f64; N_BINS])` over a pre-enumerated versioned basis; **no
  runtime-created axis** — the array length *is* the basis.
- **Hard-capped figures cast** — `FixedCap<FigureSlot, FIGURE_CAP>`, `FigureSlot = Live | Retired`;
  per-civ + global ceilings are array bounds. Full ⇒ promotion blocked → `PromotionDeferred` event
  (deferral recorded, never silent).

The enabling rule: these are **fixed-size arrays / const-generic arenas** with no `push` that
reallocates — the only way to exceed a cap is a type error. A `cargo mutants` arm + a compile-fail
test (`trybuild`) lock that a `Vec`-backed regression does not compile.

---

## 7. Module dependency graph (DAG — foundation crates have no engine deps)

```
                         ages-constants  (leaf: pure data, no deps)
                               │
        ┌──────────┬───────────┼───────────┬───────────┐
        ▼          ▼           ▼            ▼            ▼
   ages-numerics ages-grid  (constants)  (constants)  (constants)
        │          │
        └────┬─────┘
             ▼
        ages-conserve ◄─── ages-numerics (reductions/accumulator), ages-constants
             │
             ▼
        ages-world  ◄─── ages-grid, ages-conserve, ages-numerics, ages-constants
             │
        ┌────┴────┐
        ▼         ▼
  ages-schedule  ages-record   (both depend on ages-world; ages-schedule also ages-constants)
        │         │
        └────┬────┘
             ▼
        ages-engine  ◄─── ages-world, ages-schedule, ages-conserve, ages-numerics
             │
             ▼
        ages-engines ◄─── ages-engine (+ all foundations)   ← engines depend DOWN only
             │
             ▼
        ages-classifier ◄─── ages-record, ages-world
             │
             ▼
        ages-edge  ◄─── ages-record, ages-world, ages-engine   (the only I/O crate; serde_json)
             │
             ▼
        ages-cli   ◄─── ages-edge, ages-engine, ages-engines, ages-classifier
```

Invariants of this DAG: **no cycles**; **foundation crates (constants, numerics, grid, conserve,
world, schedule) depend on no engine**; engines depend only *downward* on foundations + the host;
only `ages-edge` does I/O; `ages-cli` is the single binary. This is what lets the §1.2 pure-kernel /
edge-I/O split be a structural property rather than a convention.

---

*End of ARCHITECTURE.md. P0 implementers build against §3 (FROZEN). All decisions trace to
SPEC.md, DECISIONS.md, and `docs/architecture-build-plan.md`.*
