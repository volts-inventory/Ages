//! `ages-constants` — THE versioned constants table (DECISIONS D-007).
//!
//! Pure data plus the canonical-serialization and constants-content fingerprint.
//! NO logic, NO dependencies. CROSS-CUTTING: the table struct is single-owner and a
//! collision hazard — every constant addition touches it (ARCHITECTURE §2).
//!
//! # What this crate is
//!
//! All run-determining numeric constants live here in ONE versioned table
//! ([`ConstantsTable`]). The header serializes this table and records a
//! [`ConstantsTable::constants_content_fingerprint`] over its canonical byte
//! serialization (ARCHITECTURE §3.1 `constants_content_fp`, LEARNINGS L06). Changing a
//! value perturbs trajectories but NOT the draw-schema or build identity (the four
//! identity axes are kept separate — NF-6 split version gate).
//!
//! # Provisional values (DECISIONS D-006)
//!
//! The numeric *values* are PROVISIONAL placeholders to be frozen at P5 calibration. What
//! is load-bearing in P0 is the SHAPE of the table, that it is versioned, and that it is
//! deterministically fingerprintable. The SPEC grades band/floor *membership* and the
//! antichain property, never specific numbers.
//!
//! # Determinism
//!
//! The canonical serialization ([`ConstantsTable::canonical_bytes`]) writes the
//! run-determining values in a FIXED field order to bytes. The fingerprint is a pure
//! function of those bytes via a hand-rolled FNV-1a hash (std-only, no external crates —
//! DECISIONS D-003). Same values produce the same fingerprint; one changed value produces
//! a different one.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

/// Number of distinct simulation epochs that carry their own fine sub-step count
/// (`SterileQuiescent`, `BiosphericQuiescent`, `BiosphericActive`, `Civilizational`,
/// `CatastropheActive` — ARCHITECTURE §3.6 `EpochClass`). The per-epoch sub-step counts in
/// [`ConstantsTable::n_sub`] are indexed in this fixed order.
pub const N_EPOCHS: usize = 5;

/// Number of gate bands carried in the provisional calibration table. The exact membership
/// is frozen at P5; the array length is the versioned basis for P0 (DECISIONS D-006).
pub const N_GATE_BANDS: usize = 4;

/// Number of per-outcome-class census target bands (M7 census, DECISIONS D-070). The four
/// classes — `Dead`, `Frozen`, `Boiled`, `Microbial` — are graded as two-sided corpus-fraction
/// bands (center ± half-width). Indexed in this fixed order in
/// [`CensusConstants::class_target_bands`]. PROVISIONAL (D-006); value-frozen at T6 (D-075 OD-5).
pub const N_CENSUS_CLASSES: usize = 4;

/// Number of per-named-extreme rarity floors (M7 census, DECISIONS D-069/D-070). Each named
/// extreme is graded as a ONE-sided lower binomial bound `≥ 1/N` over the corpus. Indexed in the
/// fixed order documented on [`CensusConstants::rarity_floor_n`]. PROVISIONAL (D-006); value-frozen
/// at T6 (D-075 OD-5). The list (12 floors): Intelligence, Runaway(Boiled), Snowball(Frozen),
/// Tectonic-Mobile, Tectonic-Stagnant, Tectonic-Episodic, Mind-Solitary, Mind-Hive, Mind-Diffuse,
/// Chemistry-tempo-Slow, Chemistry-tempo-Moderate, Chemistry-tempo-Fast (D-070).
pub const N_RARITY_FLOORS: usize = 12;

/// FNV-1a 64-bit offset basis (canonical published constant).
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime (canonical published constant).
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A single gate band: a center and a half-width over its sensitivity axis (ARCHITECTURE
/// §3.1 calibration table; SPEC §3.1). Values are PROVISIONAL (D-006).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateBand {
    /// Band center on its sensitivity axis.
    pub center: f64,
    /// Band half-width (the hysteresis-free band radius).
    pub half_width: f64,
}

/// Bounded-growth ceilings, enforced at the type level downstream as array bounds, never
/// counters (ARCHITECTURE §6, LEARNINGS L05). These values size the fixed-capacity arenas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrowthCaps {
    /// `H` — live-hypothesis node capacity of the knowledge arena (`[Node; H]`).
    pub h_live_hypotheses: u32,
    /// `K` — fixed lineage-slot count per cell (`CellArena<LineageSlot, K>`).
    pub k_lineage_slots: u32,
    /// `MAX_NODES` — total knowledge-graph node capacity.
    pub max_nodes: u32,
    /// `MAX_EDGES` — knowledge-graph edge capacity (`[Edge; MAX_EDGES]`).
    pub max_edges: u32,
    /// `MAX_DERIVED_CHANNELS` — derived-channel slot capacity.
    pub max_derived_channels: u32,
    /// `FIGURE_CAP` — hard cap on the notable-figures cast (`FixedCap<FigureSlot, _>`).
    pub figure_cap: u32,
    /// `N_BINS` — fixed trait-frequency bin count over the versioned basis (`[f64; N_BINS]`).
    pub n_bins: u32,

    // --- Science-search caps (M4/P2, DECISIONS D-031). Type-level array bounds for the bounded
    //     generate-and-select science search so combinatorial blowup is UNCOMPILABLE (NF-3). These
    //     APPEND to `GrowthCaps` AFTER `n_bins` (existing fields are NOT reordered — the canonical
    //     serialization is FROZEN field-order). PROVISIONAL values (D-006): small, defensible
    //     pre-calibration bounds, frozen at P5. ---
    /// `MAX_CHANNELS` — cap on the number of distinct derived/relation channels the science search
    /// publishes and tracks per knowledge arena (a `[_; MAX_CHANNELS]` array bound, never a
    /// counter). PROVISIONAL (D-006): a small bound — a handful of live measurement channels per
    /// civ suffices to exercise the search; raised at P5 if calibration demands.
    pub max_channels: u32,
    /// `ARITY_CAP` — cap on a relation node's arity (the number of phenomenon operands a single
    /// relation may bind). Bounds the relation-grammar fan-out at the type level. PROVISIONAL
    /// (D-006): small — most physical relations are unary/binary/ternary; a tight cap keeps the
    /// grammar's candidate space finite and small.
    pub arity_cap: u32,
    /// `CANDIDATES_PER_STEP` — cap on the number of candidate hypotheses the bounded
    /// generate-and-select search materializes in ONE search step (a `[_; CANDIDATES_PER_STEP]`
    /// working-set bound). Caps the per-step combinatorial breadth (NF-3). PROVISIONAL (D-006):
    /// a small working set; raised at P5 calibration.
    pub candidates_per_step: u32,
    /// `GRAPH_DEPTH_CAP` — cap on the dependency-graph depth (longest chain / antichain layering)
    /// the knowledge graph admits. Bounds the recursive graph traversal depth at the type level
    /// (NF-3 — an unbounded-depth graph walk is uncompilable). PROVISIONAL (D-006): a small
    /// pre-calibration depth ceiling, frozen at P5.
    pub graph_depth_cap: u32,

    // --- P3 social-layer caps (M5/P3, M5-PLAN §3, DECISIONS D-039). Type-level array bounds for the
    //     Belief / Civilizations / Technology / Knowledge engine state, PLUS the two SYMBOLIC census
    //     constants AC-P3-04 reads (`k_floor` / `n_foundations`). They APPEND to `GrowthCaps` AFTER
    //     `graph_depth_cap` (existing fields are NOT reordered — the canonical serialization is FROZEN
    //     field-order; this append is the constants-content schema bump 2 → 3). PROVISIONAL values
    //     (D-006): small, defensible pre-calibration bounds; the census constants are P5-calibrated
    //     placeholders read SYMBOLICALLY (OQ-3 deferred). ---
    /// `BELIEF_DESCRIPTOR_WIDTH` — the fixed width of the per-(cell, civ) belief worldview descriptor
    /// vector (`[_; BELIEF_DESCRIPTOR_WIDTH]` array bound, never a counter). Bounds the worldview /
    /// dogmatism / cultural-distance / religion descriptor set at the type level (NF-3). PROVISIONAL.
    pub belief_descriptor_width: u32,
    /// `CIV_CEILING` — the GLOBAL hard cap on the number of civilizations (the per-civ civ-state
    /// arena's array bound AND the stable-civ-index ceiling). A `[_; CIV_CEILING]`-style bound, never
    /// a counter (NF-3). PROVISIONAL (D-006).
    ///
    /// M75-CIV-CEILING (D-100): raised 64 → 128. This is a VALUE-ONLY change — the `u32` field
    /// already exists, so `canonical_bytes` LENGTH and `constants_schema_version` layout are
    /// UNCHANGED; the new value MOVES `constants_content_fp` / `reproduce_key` (EXPECTED, NF-6 style).
    pub civ_ceiling: u32,
    /// `TECH_CAPABILITY_BASIS` — the fixed width of the per-(cell, civ) realized tech-capability set
    /// over the versioned capability basis (a `[_; TECH_CAPABILITY_BASIS]` / bitset bound, never a
    /// counter — NF-3). Bounds the capability-subgraph fan-out at the type level. PROVISIONAL (D-006).
    pub tech_capability_basis: u32,
    /// `MYTH_INHERITANCE_WIDTH` — the fixed width of the per-(cell, civ) inheritance / myth descriptor
    /// vector (`[_; MYTH_INHERITANCE_WIDTH]` array bound, never a counter — NF-3). Bounds the
    /// inheritance-partition + myth/folklore + cross-age-unease descriptor set. PROVISIONAL (D-006).
    pub myth_inheritance_width: u32,
    /// `K_FLOOR` — the SYMBOLIC minimum number of road-incomparability antichain clusters AC-P3-04
    /// grades the terminal-capability ensemble against (`k_clusters >= k_floor`). PROVISIONAL,
    /// P5-CALIBRATED (OQ-3 deferred): M5 reads it SYMBOLICALLY — the antichain oracle grades the
    /// PROPERTY against whatever this placeholder carries, NOT a fixed foundation list (M5-PLAN §0/§4).
    pub k_floor: u32,
    /// `N_FOUNDATIONS` — the SYMBOLIC size of the technological-foundation menu the `k_floor` census
    /// is a function of (AC-P3-04 `k_floor(N_foundations)`). PROVISIONAL, P5-CALIBRATED (OQ-3
    /// deferred): read SYMBOLICALLY in M5; the calibrated value is frozen at P5 (M5-PLAN §0/§4).
    pub n_foundations: u32,

    // --- P3-DEEPEN (M5-DEEPEN Wave 0) social-layer caps (M5-DEEPEN-PLAN §3, DECISIONS D-044/D-045).
    //     Type-level bounds for the deepened P3 substrate (per-(cell, civ) influence-intensity field,
    //     the collapse-scalar ranked-pressure vector width, and the dogmatism + per-civ-pair standing
    //     leaky-accumulator ceilings). They APPEND to `GrowthCaps` AFTER `n_foundations` (existing
    //     fields are NOT reordered — the canonical serialization is FROZEN field-order; this append is
    //     the constants-content schema bump 3 → 4). PROVISIONAL values (D-006): small, defensible
    //     pre-calibration bounds, frozen at P5. NF-6: the reproduce (constants) axis moves only; the
    //     draw-schema and feed-schema versions are untouched (WorldState-internal arena caps). ---
    /// `INFLUENCE_LEVEL_MAX` — the inclusive ceiling on the per-(cell, civ) NON-conserved influence
    /// intensity level (F-M5-3, D-044). The influence FIELD is a bounded `u8` intensity in
    /// `0..=INFLUENCE_LEVEL_MAX`, area-normalized and total-preserving under the Civ engine's gradient
    /// redistribution — NOT a conserved reservoir / `Stock`, NOT a registered `Invariant` (D-044).
    /// PROVISIONAL (D-006): a small coarse-band ceiling, frozen at P5.
    pub influence_level_max: u32,
    /// `N_PRESSURES` — the fixed width of the per-civ collapse-scalar **ranked dominant-pressure
    /// vector** (`[PressureKind; N_PRESSURES]`, an ordered array — F-M5-5). Bounds the collapse
    /// descriptor's pressure ranking at the type level (NF-3, an array bound never a counter).
    /// PROVISIONAL (D-006): a small fixed width covering the enumerated collapse-pressure kinds.
    pub n_pressures: u32,
    /// `STANDING_RELATIONS_MAX` — the inclusive ceiling on the per-civ-PAIR standing-relations
    /// leaky-accumulator level (F-M5-7). The standing-relations matrix is a fixed-capacity
    /// `CIV_CEILING * CIV_CEILING` bounded `u8` accumulator (genesis-NEUTRAL); a step-size-independent
    /// leaky accumulator the Civ engine advances (§C accumulator discipline). PROVISIONAL (D-006).
    pub standing_relations_max: u32,
    /// `DOGMATISM_ACCUMULATOR_MAX` — the inclusive ceiling on the belief-descriptor's NON-conserved
    /// dogmatism **leaky-accumulator** scalar (F-M5-7). The dogmatism dynamic state pairs a coarse
    /// band (the existing `BeliefDescriptor::dogmatism` enum) with this bounded `u8` accumulator the
    /// Belief engine advances as a step-size-independent leaky accumulator. PROVISIONAL (D-006).
    pub dogmatism_accumulator_max: u32,
}

/// The M7 emergence-ladder levers (M7-EMERGENCE-PLAN §4, DECISIONS D-074/D-075). These are the
/// CALIBRATABLE rates / gate levels the production soft-hazard emergence ladder reads (abiogenesis →
/// complexity → focal lineage → mind → civilization). Each is a `f64` rate / band / level. They are
/// promoted from module-`const` `SourceConst` to `LiveTableField` levers (D-029 / D-071 lever-promotion)
/// so the P5 solver can sweep them into the AC-P5 census bands.
///
/// SUBSTRATE ONLY (M7E-SCHEMA): this struct adds the FIELDS at PROVISIONAL values (D-006) — NO hazard
/// logic lives here. The downstream hazard tasks (M7E-ABIOGENESIS / -COMPLEXITY / -MIND /
/// -CIV-EMERGENCE) read these fields in their own engine files. PROVISIONAL values are deliberately
/// CONSERVATIVE: the byte-identity-at-neutral discipline (D-075 OD-7) is the engine task's concern —
/// here the values are just distinct, non-zero placeholders so the fingerprint exercises every field,
/// frozen by VALUE (not schema) at T6 (D-075 OD-5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmergenceLevers {
    // --- Genesis (R0) ---
    /// Per-cell genesis endowment moved into the Population `SEED_SLOT` at t=0 (the primordial,
    /// uninstantiated reproduction reservoir — M7-PLAN §3.1). Sets the CEILING on how much life a
    /// world can instantiate; directly scales the Microbial fraction. A genesis-CONSTRUCTOR magnitude
    /// (D-010), not a mid-run mutation. PROVISIONAL (D-006).
    pub genesis_primordial_charge: f64,

    // --- R1 Abiogenesis (the primary fix) ---
    /// Abiogenesis soft-hazard SOURCE rate `r̄` (per unit alive-time) while the cell is habitability-
    /// viable. Tunes the Microbial onset fraction (M7-PLAN §4). PROVISIONAL (D-006).
    pub abiogenesis_rate: f64,
    /// Abiogenesis hazard-accumulator DRAIN rate `λ` (the leaky-accumulator erosion — prebiotic
    /// intermediates erode as fast as they form, giving the sub-linear finite ceiling on a marginal
    /// world, REQUIREMENTS L1381-1385). PROVISIONAL (D-006).
    pub abiogenesis_drain: f64,
    /// Center of the habitability-margin band the abiogenesis hazard smooths around (the smooth-band,
    /// no-cliff property, REQUIREMENTS L1377-1378). PROVISIONAL (D-006).
    pub abiogenesis_band_center: f64,
    /// Half-width of the habitability-margin band the abiogenesis hazard smooths around. PROVISIONAL.
    pub abiogenesis_band_halfwidth: f64,

    // --- R2 Complexity transition ---
    /// Complexity soft-hazard SOURCE rate (gated on sustained per-cell energy surplus). Tunes the
    /// complex-biosphere fraction (M7-PLAN §4). PROVISIONAL (D-006).
    pub complexity_rate: f64,
    /// Complexity sustained-surplus accumulator DRAIN rate (a boom-bust dip dents but does not erase
    /// progress, REQUIREMENTS L1661-1665). PROVISIONAL (D-006).
    pub complexity_drain: f64,
    /// Accumulated-free-oxidant gate LEVEL the oxidative complexity route is co-gated on (the
    /// oxygenation transition can be rate-limiting, REQUIREMENTS L1656; anaerobic OR-paths replace it).
    /// PROVISIONAL (D-006).
    pub oxidant_gate_level: f64,

    // --- R3 Focal lineage / slot-split ---
    /// Focal-lineage slot-split hazard rate (a complex cohort branches into a daughter slot). Tunes
    /// focal-lineage incidence (M7-PLAN §4). PROVISIONAL (D-006).
    pub focal_split_rate: f64,
    /// Isolation criterion (the habitability-barrier divergence threshold past which an isolated
    /// cluster splits off a focal daughter lineage, REQUIREMENTS L1665-1668). PROVISIONAL (D-006).
    pub isolation_criterion: f64,

    // --- R4 Mind emergence (per-type — the most-constrained, last-tuned DoF) ---
    /// Solitary-mind emergence soft-hazard rate (its OWN draw / path). PROVISIONAL (D-006).
    pub mind_rate_solitary: f64,
    /// Hive-mind emergence soft-hazard rate (its OWN draw / path). PROVISIONAL (D-006).
    pub mind_rate_hive: f64,
    /// Diffuse-mind emergence soft-hazard rate (its OWN draw / path). PROVISIONAL (D-006).
    pub mind_rate_diffuse: f64,
    /// RESERVED (D-080): the INTENDED center of the complexity band the R4 mind-emergence hazard WOULD
    /// smooth around (PLAN §R4, mirroring `abiogenesis_band_center`'s no-cliff property). M7E-MIND
    /// instead shipped a HARD-STEP onset (complexity >= `isolation_criterion`), so this lever is
    /// currently INERT — read by NO engine, not mirrored by `from_header`, excluded from the live
    /// feasibility `DoFs` (D-028). The L1722-1726 anti-tautology / loose-end rarity floor is held by the
    /// binding per-type `mind_rate_*` (~1e-6), NOT this band. Pinned inert; T6 band-smoothing wiring
    /// deferred. PROVISIONAL (D-006).
    pub mind_band_center: f64,

    // --- R5 Civilization emergence ---
    /// Civilization-emergence soft-hazard rate (fires on a sustained territory-surplus accumulator over
    /// a mind-bearing cohort — civilizations arise from plenty, REQUIREMENTS L2223-2228). Tunes the
    /// Intelligence floor (D-070 item 1, ≥ 1/512). PROVISIONAL (D-006).
    pub civ_emergence_rate: f64,
    /// Civ surplus-accumulator DRAIN rate (the leaky-accumulator erosion of the territory surplus).
    /// PROVISIONAL (D-006).
    pub civ_surplus_accumulator_drain: f64,
    /// Focal-species density SECONDARY-necessary-condition threshold (density is NOT the trigger —
    /// density-at-capacity is the famine/collapse condition; emergence and collapse read OPPOSITE cell
    /// states, REQUIREMENTS L2231-2234). PROVISIONAL (D-006).
    pub civ_density_secondary_threshold: f64,

    // --- Persistence damping (M7E-PERSISTENCE, D-082 — the OD-6 alive-window lever) ---
    /// Life-persistence DAMPING fraction `[0,1)` applied to the `integrate_cohort` host-pathogen
    /// MORTALITY AMPLITUDE (`disease_term *= (1 - persistence_damping)`, life.rs:949 — the SAME
    /// arithmetic shape as the F-M5-6 civ `survival_lift`/`disease_reduction`, but sourced from a
    /// GENESIS lever so it fires in the pre-civ window where no civ exists to lift). Damps ONLY the
    /// bust amplitude — NOT the pathogen/maturation dynamics — so the boom-bust RING shape (AC-P1-04,
    /// P5-BOOMBUST-DEPTH) is preserved while the survival FLOOR lifts, letting a RARE fraction of worlds
    /// (L1713) persist long enough for the census to reach Microbial-final / Intelligence (OD-6 ceiling,
    /// L101/D-082). At the NEUTRAL 0.0 the factor is `* 1.0` ⇒ byte-identical to pre-M7E-PERSISTENCE
    /// (OD-7); the neutral 0.0 lives in the `WorldState` `with_dims` mirror, NOT here — THIS
    /// `provisional()` carries a small production value (the calibration is `M7-CONSTANTS-FREEZE` / a
    /// solver `DoF`, D-082's flagged calibration-coupling risk). Registered as a bounded `[0,1)`
    /// feasibility `DoF`, NOT a drain. PROVISIONAL (D-006).
    pub persistence_damping: f64,

    // --- Senescence persistence (M7E-SENESCENCE-LEVER, D-083 Fix A — the 2nd-mortality-term lever) ---
    /// Senescence persistence DAMPING fraction `[0,1)` applied to the `integrate_cohort` SENESCENCE
    /// mortality term — the STRUCTURAL TWIN of `persistence_damping`, but on the SECOND of the two
    /// mortality terms (`mortality_rate = senescence + disease_term`, life.rs:994). D-082's
    /// `persistence_damping` damps ONLY `disease_term`; the UNTOUCHED senescence floor
    /// (`SENESCENCE_RATE·(0.9+0.2·draw)·(1-hazard_blunt)`, life.rs:975-976) still busts the cohort by
    /// ~tick 60, capping the alive-window at ~50-60/192 even at `persistence_damping → 1.0` ⇒
    /// Microbial-final + Intelligence STRUCTURALLY 0/N (D-083 GAP 1, L106 — a unit-proven disease lever
    /// is NOT a magnitude guarantee on the real chain). This lever closes that 2nd term:
    /// `senescence *= (1 - senescence_persistence)`. Senescence does NOT feed the pathogen oscillator,
    /// so this damps the bust AMPLITUDE ONLY — the ring stays un-flattenable at any value `<1` (SAFER
    /// than D-082; AC-P1-04/P5-BOOMBUST-DEPTH impose NO upper bound, D-083/L103). At the NEUTRAL 0.0 the
    /// factor is `* 1.0` ⇒ byte-identical (OD-7); the neutral 0.0 lives in the `WorldState` `with_dims`
    /// mirror, NOT here — THIS `provisional()` carries a production value (the real value is the
    /// `M7-CONSTANTS-FREEZE` re-run's job / a solver `DoF`). No new kernel draw (onset still draw-gates,
    /// rarity preserved). Registered as a bounded `[0,1)` feasibility `DoF`, NOT a drain. PROVISIONAL
    /// (D-006).
    pub senescence_persistence: f64,

    // --- Seed recycle (M7E-SEED-RECYCLE, D-085 — the conserved DEATH->SEED recruitment lever) ---
    /// SEED-reservoir RECYCLE fraction `[0,1)` applied each `LifeEngine::advance` firing to the
    /// THIS-FIRING endogenous deaths: `recycle = seed_recycle_fraction · deaths_this_firing`, moved
    /// DEATH->SEED via the existing paired `transfer_population` (D-085). This is NOT a damping factor
    /// (unlike `persistence_damping`/`senescence_persistence`, which slow the one-way LIVE->DEATH
    /// drain) — it is on the OTHER side of the ledger: it REPLENISHES the recruitable SEED reservoir.
    /// ROOT CAUSE it fixes (D-085): the alive-window EQUALS the SEED-exhaustion tick. SEED is a FINITE,
    /// NEVER-replenished reservoir; Population flows SEED->LIVE->DEATH monotonically (DEATH is a
    /// permanent one-way sink). After the ~1-tick initial recruitment, `births = matured.min(SEED=0) =
    /// 0` FOREVER and the permanent DEATH drain ratchets the cohort to extinction — which is exactly
    /// why the D-082/D-083 mortality DAMPING levers moved the cap only 51→66 (they were on the WRONG
    /// side of the ledger: drain, not recruitment, L106 humility). This lever closes the loop —
    /// biological decomposition / nutrient-remineralization recycling dead biomass back into the
    /// recruitable pool, so SEED is no longer a one-shot charge and a RARE high-productivity world can
    /// SUSTAIN a supra-threshold oscillating biosphere to the final keyframe. SOURCE = PER-FIRING
    /// deaths (NOT the cumulative DEATH stock — that over-replenishes + flattens the bust, D-085).
    /// CONSERVATION (NF-2): a paired within-Population DEATH->SEED transfer (debit==credit), Population
    /// sum invariant; no off-book population, no Carbon/Redox/Phosphorus touched (D-018/D-020).
    /// DETERMINISM (NF-1): no new kernel draw — the fraction multiplies a committed deterministic
    /// quantity. BOOM-BUST: does NOT touch the pathogen/maturation oscillator — only refills the
    /// reservoir `births` draws from, so the ring is preserved (the source is bounded per-firing
    /// deaths). At the NEUTRAL 0.0 the recycle is 0 and the paired move no-ops on `amount <= 0` ⇒
    /// byte-identical (OD-7); the neutral 0.0 lives in the `WorldState` `with_dims` mirror, NOT here —
    /// THIS `provisional()` carries a production value (the real value is the `M7-CONSTANTS-FREEZE`
    /// re-run's job / a solver `DoF`). Registered as a bounded `[0,1)` feasibility `DoF`, NOT a drain.
    /// PROVISIONAL (D-006).
    pub seed_recycle_fraction: f64,

    // --- Detrital decomposition (M7E-DETRITAL-LEAK, D-087 — the STANDING-DEATH-STOCK detrital leak) ---
    /// DETRITAL DECOMPOSITION fraction `[0,1)` applied each `LifeEngine::advance` firing to the STANDING
    /// (cumulative) DEATH STOCK: `detritus = detritus_decomposition_fraction · DEATH_stock`, moved
    /// DEATH->SEED via the existing paired `transfer_population` (D-087). A STRUCTURAL TWIN of
    /// `seed_recycle_fraction` (D-085) on the OTHER source: where seed-recycle returns a fraction of the
    /// THIS-FIRING death FLUX, this leak remineralizes a fraction of the SEQUESTERED death STOCK.
    /// ROOT CAUSE it fixes (D-087, the REAL-chain diagnosis — instrumented 64-cell/120-seed census, NOT a
    /// unit probe): on every real world SEED drains 64->~0 within ~3-7 ticks of onset, then
    /// `births = matured.min(reservoir=0) = 0` FOREVER (life.rs:1120) while the ENTIRE genesis Population
    /// charge ratchets PERMANENTLY into the standing DEATH sink (~63/cell). gpp/capacity/climate/mortality
    /// are ALL non-binding (falsified on the real chain) — the sole binding constraint is SEED exhaustion
    /// with the population sequestered in the standing DEATH stock. WHY D-085 (per-firing recycle) was
    /// insufficient: it returns only a fraction of each firing's death FLUX, never touching the bulk
    /// sequestered in the standing STOCK (the D-086 tripwire: 0.2->0.7 moved max-alive only 54->64). THIS
    /// leak drains the standing stock, so the sequestered population re-enters the recruitable SEED
    /// reservoir and the population LOOP closes (DEATH->SEED->LIVE->DEATH cycling around a supra-threshold
    /// attractor) — a RARE high-productivity world SUSTAINS a biosphere to the final keyframe.
    /// CONSERVATION (NF-2): a paired within-Population DEATH->SEED transfer (debit==credit), Population
    /// sum invariant; no off-book population, no Carbon/Redox/Phosphorus touched (D-018/D-020). The clamp
    /// `[0,1-EPS]` keeps `detritus < DEATH_stock`, so the move never over-debits.
    /// DETERMINISM (NF-1): no new kernel draw — the fraction multiplies a committed deterministic
    /// quantity. BOOM-BUST: does NOT touch the pathogen/maturation oscillator (the bust still fires) —
    /// it only refills the reservoir `births` draw from, so the cohort RE-BLOOMS from the refilled SEED
    /// instead of going extinct. At the NEUTRAL 0.0 the leak is 0 and the paired move no-ops on
    /// `amount <= 0` ⇒ byte-identical (OD-7); the neutral 0.0 lives in the `WorldState` `with_dims`
    /// mirror, NOT here — THIS `provisional()` carries a production value (the real value is the
    /// `M7-CONSTANTS-FREEZE` re-run's job / a solver `DoF`, tuned jointly with abiogenesis for RARE
    /// preservation, D-087). Registered as a bounded `[0,1)` feasibility `DoF`, NOT a drain.
    /// PROVISIONAL (D-006).
    pub detritus_decomposition_fraction: f64,

    // --- World-ensemble thermal diversity (M7-WORLD-LUMINOSITY-SPREAD, D-096 — the per-world
    //     genesis luminosity spread) ---
    /// PER-WORLD genesis BASELINE-LUMINOSITY SPREAD `[0,1)` (D-096 — the world-ensemble thermal-diversity
    /// SOURCE fix). The Star engine draws a per-world unit value ONCE at a TICK-INVARIANT cell-0
    /// coordinate and maps it to a baseline multiplier `world_lum = 1 + spread·(2·draw − 1)` ∈
    /// `[1−spread, 1+spread]`, applied as `luminosity · world_lum` BEFORE the per-cell `INSOLATION_JITTER`
    /// (star.rs `write_owned_fields`). This is the missing per-world (seed-addressed) luminosity term:
    /// `main_sequence_luminosity(age)` is a PURE function of age, and the ±5% per-cell jitter AVERAGES OUT
    /// over 64 cells (measured final-insolation spread ~1.8%), so the un-spread ensemble is uniformly
    /// temperate (Microbial 0.97, Frozen/Boiled 0 — D-095/D-096 AUDIT). A non-zero spread WIDENS the
    /// final-temp distribution: a cold-draw world (`world_lum < 1`) ends below `freezing_mean` → Frozen, a
    /// hot-draw world (`world_lum > 1`) above `boiling_mean` → Boiled, the viable middle nucleates +
    /// sustains → Microbial, the marginal-lifeless shoulder → Dead. The classifier thermal split +
    /// the Life temp-viability hard-sterile cutoff ALREADY carve the bands (no classifier/Life change —
    /// D-096). ★ The draw is TICK-INVARIANT (the `DrawAddr` pins `macro_tick`/`sub_step` to 0): a stellar
    /// baseline is a PERSISTENT property, NOT re-randomized each step — else the world thermal-walks back
    /// to the mean and the spread collapses (D-096 #1 RISK).
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor): at `0.0` the Star engine does NOT issue the
    /// new `STAR_WORLD_LUMINOSITY` draw and uses `world_lum ≡ 1.0`, so `luminosity · 1.0` is BIT-IDENTICAL
    /// to pre-D-096 + NO draw is consumed (gated behind `spread > 0.0`, the `abiogenesis_rate > 0` inert-
    /// at-neutral pattern — D-096 / P0-P4 byte-identity). UNLIKE the other M7 levers this carries `0.0` in
    /// `provisional()` ITSELF (NOT a production value): the REAL spread is the `M7-CONSTANTS-FREEZE` census
    /// sweep's job (the D-096 tripwire). Registered as a bounded `[0,1)` feasibility `DoF`, NOT a drain.
    /// PROVISIONAL (D-006).
    pub luminosity_spread: f64,

    /// SEEDED SOLVENT-IDENTITY spread `[0,1)` (M7-WORLD-SOLVENT). NEUTRAL default `0.0` (the OD-7 byte-
    /// identity anchor, mirroring `luminosity_spread`): at `0.0` a world's liquid solvent is TEMPERATURE-
    /// derived exactly as pre-M7-WORLD-SOLVENT (`world_solvent_band`/`world_solvent_greenhouse` look up the
    /// band containing the world's mean temp), NO new draw is issued (gated behind `spread > 0.0`, the
    /// `luminosity_spread > 0` inert-at-neutral pattern), so every field is BIT-IDENTICAL. At `> 0.0` each
    /// world draws a solvent IDENTITY from its seed ONCE at a TICK-INVARIANT cell-0 coordinate
    /// (`CLIMATE_WORLD_SOLVENT`), independent of its realized temperature — so a world seeded `methane` but
    /// running warm has NO liquid-methane cells ⇒ no habitable window ⇒ lifeless (the census-diversity
    /// driver: solvent identity decouples from temperature). UNLIKE the other levers this carries `0.0` in
    /// `provisional()` ITSELF (NOT a production value); enabling it is a census-calibration job.
    ///
    /// SCOPE (honest, per review): today this is effectively an ON/OFF ENABLE, not a graded spread — the
    /// draw is `floor(u · N_SOLVENTS)` UNIFORM over all 8 solvents whenever `spread > 0`, so the MAGNITUDE
    /// is not read (0.01 and 0.99 produce byte-identical worlds). A true graded spread — biasing the
    /// seeded identity toward the temperature-implied solvent by `(1 - spread)`, so low spread stays
    /// near-Earth-like and high spread is fully decoupled — is a RESERVED future `DoF`, not yet wired. Do not
    /// read the name as a sweepable knob until that lands. PROVISIONAL (D-006).
    pub solvent_menu_spread: f64,

    /// GEOTHERMAL CHEMOSYNTHESIS strength (CHEMOSYNTHESIS route). NEUTRAL default `0.0` (the OD-7 byte-
    /// identity anchor, mirroring `luminosity_spread` / `solvent_menu_spread`): at `0.0` the chemo GPP term
    /// is EXACTLY `0.0` (`0.0 · geothermal · nutrient`), so `productivity` returns the photo-only value ⇒
    /// every field is BIT-IDENTICAL to the pre-CHEMOSYNTHESIS photosynthesis-only map + NO new draw is
    /// issued (the route reads the committed per-cell `heat_flux`, a pure deterministic fn — NF-1, no RNG).
    /// At `> 0.0` life gains a LIGHT-INDEPENDENT energy route powered by geothermal chemical disequilibrium
    /// (`chemo = strength · heat_flux/(1+heat_flux) · nutrient`): a DARK, COLD cell with abundant interior
    /// `heat_flux` and nutrients produces GPP via chemo where photosynthesis (warmth · `radiation_penalty`)
    /// yields ~0 — so hydrothermal-style life is reachable where photosynthesis fails. Chemo still needs
    /// NUTRIENT (the shared `nutrient` term) but NOT light/warmth. SHIPPED ON: `provisional()` carries the
    /// census-calibrated production value `1.5` (a genuine mid-range strength — above the ~0.5 margin-ramp
    /// threshold, below the ~2.0 saturation point), so a default run bears geothermal life on cold/dark
    /// worlds photosynthesis cannot reach (measured: Dead 0.297→0.250, Microbial 0.172→0.219, `LifeOnset`
    /// 0.203→0.266 at N=64; life stays rare and Intelligence unchanged at 2/64). The OD-7 byte-identity
    /// anchor is `with_dims`'s neutral `0.0`, NOT this production value. Registered as a bounded feasibility
    /// `DoF`. PROVISIONAL (D-006).
    pub chemosynthesis_strength: f64,

    // --- Bistable climate feedbacks (M7-CLIMATE-BISTABILITY, D-097 — the AMPLIFIER that pairs with the
    //     D-096 luminosity-spread DRIVER) ---
    /// CLIMATE-FEEDBACK GAIN `[0,1)` (D-097 — the bistable-feedback strength knob). The D-096 luminosity
    /// spread is the necessary DRIVER (it widens the per-world final-temp distribution), but the climate
    /// ATTRACTOR over-regulates the tails into `~[0.94, 1.76]` (greenhouse base floors the cold-final mean
    /// at ~0.94 > `census.freezing_mean` 0.6; `INSOLATION_GAIN` caps the hot tail at ~1.76 <
    /// `census.boiling_mean` 2.2), so a spread ALONE never reaches the lethal edges → Frozen/Boiled stay 0
    /// (D-097 ROOT). This lever scales two POSITIVE feedbacks (climate.rs `bistable_feedback`) that AMPLIFY
    /// DEVIATIONS from the temperate baseline past a threshold into PERMANENT extremes: an ICE-ALBEDO cold
    /// latch (below `CLIMATE_COLD_THRESHOLD` more ice ⇒ less absorbed ⇒ colder ⇒ snowball, temp < 0.6 →
    /// Frozen) + a RUNAWAY-GREENHOUSE hot latch (above `CLIMATE_HOT_THRESHOLD` more vapor/CO₂ ⇒ more forcing
    /// ⇒ hotter ⇒ runaway, temp > 2.2 → Boiled). ★ TRUE BISTABILITY: the feedback is EXACTLY 0 BETWEEN the
    /// thresholds, so the temperate MAJORITY (baseline ~1.4) is a STABLE fixed point UNAFFECTED by the gain
    /// — only the spread-driven tails (driven past a threshold) latch.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor, mirroring `luminosity_spread`): at `0.0` the
    /// feedback contributes EXACTLY 0 forcing (the gain multiplies it), so the climate computation is
    /// BIT-IDENTICAL to pre-D-097 AND no new draw is consumed (the feedback is a deterministic function of
    /// the committed `prev` temperature — NF-1, no RNG). Doubly OD-7-safe: at `luminosity_spread == 0` every
    /// world sits at the identical sub-threshold baseline so the feedback is dormant REGARDLESS of this gain.
    /// UNLIKE the other M7 levers it carries `0.0` in `provisional()` ITSELF (NOT a production value): the
    /// REAL gain is the `M7-CONSTANTS-FREEZE` census sweep's job (the D-097 tripwire — Frozen AND Boiled off
    /// 0, Microbial dialing from 0.97 toward 0.18). Registered as a bounded `[0,1)` feasibility `DoF`, NOT a
    /// drain. Owned by `Owner::Climate` (the Climate engine reads it). PROVISIONAL (D-006).
    pub climate_feedback_gain: f64,

    // --- Civ-emergence surplus proxy re-scale (M7-CIV-SURPLUS-GPP, D-094 GAP A — the Intelligence-
    //     tripwire structural fix) ---
    /// Civ-emergence MAINTENANCE FLOOR on the GPP scale (D-094 GAP A — the surplus-proxy re-wire). The R5
    /// civ-emergence surplus drive (civilizations.rs `civ_emergence_surplus_gain`) was keyed off the
    /// per-cell Phosphorus `nutrient()` against a HARDCODED 50.0 floor (== `SURPLUS_THRESHOLD`); but
    /// `nutrient()` is IDENTICALLY ~0 across the real 64-cell census (genesis-zero, never rises), so
    /// `s = max(0, nutrient − 50.0) ≡ 0 ⇒ surplus_gain ≡ 0 ⇒ r̄ ≡ 0` and NO civ ever emerged at ANY
    /// `civ_emergence_rate` (the D-093 Intelligence tripwire: a FLAT census across 1e-4 → 4.0). D-094
    /// GAP A re-wires the EMERGENCE-keyed read to the POPULATED `prev.gpp[cell]` (~0.2 on a sustained
    /// biosphere) and PROMOTES this floor (formerly the engine const `CIV_EMERGENCE_MAINTENANCE_FLOOR`)
    /// to a sanctioned GPP-scale lever. Default `0.19` sits just UNDER the productive-sustained gpp band
    /// (audited `gpp_mean` p10≈0.198/p90≈0.205, D-094) so ONLY the MOST productive cells clear it — a
    /// natural rarity amplifier (the Intelligence floor stays RARE, L1713; the binding scarcity is still
    /// the `civ_emergence_rate` lever + the mind gate). NOTE: only the EMERGENCE read moves to gpp; the
    /// civ-ADDRESSED `home_resource` (collapse/trade physics) STAYS on `nutrient()` against the
    /// engine-local `SURPLUS_THRESHOLD` (no-funnel distinctness — UNCHANGED). This is NOT a hazard rate
    /// (so NO zero-drain floor + NOT the OD-7 inert anchor — the OD-7 neutral is the `civ_emergence_rate
    /// == 0` early-return; this threshold is read ONLY inside the rate>0 hazard). PROVISIONAL (D-006).
    pub civ_emergence_maintenance_floor: f64,
    /// Civ-emergence surplus saturation SCALE on the GPP scale (M7-CIV-SURPLUS-GPP, D-094 GAP A — the
    /// twin of `civ_emergence_maintenance_floor`). The R5 source gain is the bounded rational saturation
    /// `s / (s + SCALE) ∈ [0, 1)` of the surplus `s = max(0, gpp − floor)` above the maintenance floor
    /// (no transcendental — NF-1; a richer sustained surplus drives faster emergence, asymptotically
    /// bounded by 1). Re-scaled from the former engine const `CIV_EMERGENCE_SURPLUS_SCALE` (50.0, the
    /// Phosphorus scale) to a GPP-scale `0.05` (so on the productive tail `gpp ≈ 0.2`, `s ≈ 0.01`,
    /// `gain ≈ 0.01/0.06 ≈ 0.17` — a healthy positive drive, not a vanishing one). Must be STRICTLY
    /// positive so the denominator is positive even at `s = 0` (gain 0). NOT a hazard rate (NO zero-drain
    /// floor; NOT the OD-7 anchor — read only inside the rate>0 hazard). PROVISIONAL (D-006).
    pub civ_emergence_surplus_scale: f64,
    /// Civ-COLLAPSE resource GPP-scale (M75-CIV-PERSISTENCE, D-101 — the A2 completion of the D-094 GAP-A
    /// re-wire). The civ-ADDRESSED `home_resource(prev, civ)` (the collapse/trade physics input to
    /// `resource_status`) is `nutrient()[home] + civ_collapse_resource_gpp_scale · gpp[home]`. The
    /// always-empty `nutrient()` reservoir (genesis-zero, never rises — the SAME empty reservoir D-094
    /// found) left `home_resource ≡ 0 ≤ EXHAUSTION_FLOOR` ⇒ `resource_status ≡ Exhausted` ⇒ every
    /// just-risen civ collapses at founding+2 (~2-3 tick lifespan). D-094 GAP A re-wired ONLY the
    /// EMERGENCE read to gpp; THIS lever completes the symmetric re-wire on the COLLAPSE side.
    /// At the **NEUTRAL/default `0.0`** the gpp term vanishes ⇒ `home_resource` returns EXACTLY the
    /// `nutrient()` value ⇒ collapse behavior is BYTE-IDENTICAL to pre-M75-CIV-PERSISTENCE (the AC-P5
    /// census + standing band tests are unchanged — civs still collapse fast at the default). The
    /// civ-rich profile sets it to a value (~100) that lifts the populated gpp (~0.2) into the survivable
    /// `Stable` band (`gpp·scale ≈ 20` ∈ [`DEFICIT_THRESHOLD` 10, `SURPLUS_THRESHOLD` 50)). NOT a hazard
    /// rate; its OD-7 inert anchor is the `0.0` neutral (the gpp term is multiplicatively suppressed).
    /// PROVISIONAL (D-006).
    pub civ_collapse_resource_gpp_scale: f64,
    /// Technology RESOURCE-realization floor (M75-TECH-PREREQ, D-101 — the 3rd GAP-A leg). The Technology
    /// engine realizes a capability bit iff `manipulator >= form_manipulator_floor(form) &&
    /// source_balance(arm) >= tech_resource_floor`. The four `source_balance` arms (Carbon-biomass / Redox
    /// / Volatile / Phosphorus) sit at ~0-0.1 on the sparse biosphere, so the historical hardcoded floor of
    /// `1.0` made `source_balance(arm) >= 1.0` FALSE for every node every tick ⇒ a persisting civ realized
    /// **0 tools** despite 1000+ confirmed knowledge nodes (the resource leg of the three-way coincidence
    /// was UNFED — the SAME sparse-biosphere mismatch the civ A1/A2 levers found). At the **NEUTRAL/default
    /// `1.0`** this reproduces the historical hardcoded `RESOURCE_FLOOR` EXACTLY ⇒ tool realization is
    /// BYTE-IDENTICAL to pre-M75-TECH-PREREQ (no tools at the default; AC-P5 untouched). The civ-rich
    /// profile lowers it to a small EARNED value (~0.05) so the populated census arm band (~0.05-0.1)
    /// crosses — a civ still needs real, nonzero resource + confirmed knowledge + a satisfied manipulator
    /// (NOT 0.0, which would let every cell pass trivially). NOT a hazard rate; its OD-7 inert anchor is
    /// the `1.0` neutral (the historical hardcoded floor). PROVISIONAL (D-006).
    pub tech_resource_floor: f64,

    /// Technology ANTHROPOGENIC-EMISSION SCALE (TECH-CLIMATE, the industrialization → climate coupling).
    /// Technology's conserved Carbon back-action moves `BACK_ACTION_FRACTION · biomass-throughput` from
    /// biomass into atmospheric CO2 each step — a FIXED 5% regardless of how advanced the civilizations
    /// are, so a steam-age empire emitted no more CO2 than a fledgling village. This lever scales that
    /// Carbon emission by the world's INDUSTRIALIZATION intensity (a bounded rational ramp of the peak
    /// realized capability breadth across civs — `mult = 1 + tech_emission_scale · breadth/(breadth+K)`),
    /// so an industrialized world (deep combustion / thermodynamics capabilities) genuinely warms its
    /// planet: tech → CO2 → climate → habitability → Life. The SAME pure-`prev` multiplier is applied in
    /// BOTH `advance` (the live move) and `worst_back_action` (the admissibility projection), so the
    /// positivity bound is preserved (the move never exceeds the proposed shrink).
    ///
    /// At the **NEUTRAL/default `0.0`** the multiplier is EXACTLY `1.0` for every world (the ramp term
    /// vanishes), so the Carbon emission reproduces the historical `BACK_ACTION_FRACTION · throughput`
    /// BYTE-IDENTICALLY ⇒ the provisional census + OD-7 anchor are unchanged (OD-7 is civ-less, so the
    /// whole engine is inert there regardless). The `civ_rich` profile sets it > 0 so the every-world-civ
    /// runs the web serves get real anthropogenic forcing. Bounded so `BACK_ACTION_FRACTION · mult < 1`
    /// (the move stays sub-throughput, self-limiting — no negative, no greenhouse runaway). NOT a hazard
    /// rate; its OD-7 inert anchor is the `0.0` neutral. PROVISIONAL (D-006).
    pub tech_emission_scale: f64,

    /// Technology WAR-STRENGTH gain (TECH-WAR, the guns-germs-&-steel coupling). On a war encounter the
    /// raider always annexed a FIXED one influence level from its victim regardless of either side's
    /// technology. This lever makes the seized territory scale with the raider's TECH ADVANTAGE over the
    /// defender — `step = clamp(1 + floor(tech_war_strength · (raider_breadth − defender_breadth)), 0,
    /// MAX_CONQUEST_STEP)`, where breadth is each civ's peak realized capability count. A technologically
    /// dominant attacker overruns more land; an attacker that is the weaker party is REPELLED (step 0, and
    /// the defender's cohesion is then spared the casualty erosion). At the **NEUTRAL/default `0.0`** the
    /// floor term vanishes ⇒ `step ≡ 1` for every war ⇒ the conquest + casualty outcome is BYTE-IDENTICAL
    /// to pre-TECH-WAR (provisional + OD-7 unchanged; OD-7 is civ-less, so no war ever fires there). The
    /// `civ_rich` profile sets it > 0 so technology decides battles in the every-world-civ web runs.
    /// NON-conserved (influence is a clamped field transfer, D-044); no new draw (a pure integer/floor fn
    /// of the committed capability bitsets — NF-1). PROVISIONAL (D-006).
    pub tech_war_strength: f64,

    /// Technology EXPANSION lift (TECH-EXPAND, the territory-&-trade coupling). A civilization's
    /// influence-field SEED (how fast a surplus home projects territory) and its cross-civ TRADE volume
    /// were both independent of technology — a stone-age village expanded and traded like a steam-age
    /// empire. This lever lifts BOTH by the civ's realized capability breadth: the surplus influence-seed
    /// step becomes `clamp(1 + floor(tech_expansion_lift · breadth), 1, MAX_SEED_STEP)` (advanced civs
    /// claim ground faster) and the trade fraction is multiplied by `1 + tech_expansion_lift ·
    /// breadth/(breadth+K)` (advanced civs move more along their routes). At the **NEUTRAL/default `0.0`**
    /// the seed step is EXACTLY 1 and the trade multiplier is EXACTLY 1.0 ⇒ both are BYTE-IDENTICAL to
    /// pre-TECH-EXPAND (provisional + OD-7 unchanged; OD-7 is civ-less). The `civ_rich` profile sets it > 0
    /// so technology drives expansion in the every-world-civ web runs. The trade multiplier is bounded so
    /// `TRADE_FRACTION · mult < 1` (the move stays sub-stock — positivity holds without a clamp); influence
    /// is a clamped NON-conserved field (D-044). No new draw (pure integer/floor + rational fn of the
    /// committed capability bitsets — NF-1). PROVISIONAL (D-006).
    pub tech_expansion_lift: f64,

    // --- Civ stochastic-seam strength (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL richness lever) ---
    /// Civ STOCHASTIC-SEAM STRENGTH `[0,1]` (M75-STOCHASTIC-SEAMS, D-101 — the RESERVED-draw richness
    /// lever). The Civilizations engine RESERVED per-purpose draw tags (`CIV_TRADE_WAR`, `CIV_COLLAPSE`,
    /// …) at `draw_schema_version == 2` but the trade-vs-war and collapse decisions are DETERMINISTIC in
    /// committed state today (a pure cohesion/resource cutoff), so 100 civs at the same cohesion band all
    /// trade-or-war IDENTICALLY (a uniform deterministic cutoff). This lever MODULATES those decisions with
    /// the pre-reserved SEED-ADDRESSED draws so a BORDERLINE civ sometimes trades, sometimes wars (and its
    /// collapse fires a little earlier/later) — adding per-civ VARIETY so the population feels distinct.
    /// SEED-ADDRESSED (NF-1): the draw is `draw_unit(cell_addr/civ_addr(ctx, .., TAG))`, a pure function of
    /// the run seed + coordinate, so the SAME seed reproduces the SAME outcomes (deterministic, not
    /// random-each-run); only the per-civ COORDINATE differs, giving variety ACROSS civs.
    ///
    /// At the **NEUTRAL/default `0.0`** the engine does NOT consume the seam draws (gated behind
    /// `strength > 0.0`, the `abiogenesis_rate > 0` inert-at-neutral pattern — D-101 / NF-1): the
    /// trade-vs-war and collapse decisions stay EXACTLY the deterministic cutoff, NO draw is consumed (so
    /// the `DrawAddr` stream is unchanged) ⇒ the run is BYTE-IDENTICAL to pre-M75-STOCHASTIC-SEAMS (AC-P5
    /// baseline preserved). The `civ_rich` profile sets it to `0.5` (a moderate modulation — borderline
    /// civs split trade/war, the clear-cut bands stay deterministic). A strength > 0 needs NO draw-schema
    /// bump: the consumed tags are PRE-RESERVED at `draw_schema_version == 2` (consuming a pre-reserved tag
    /// adds no new coordinate — NF-1 / the reserved-seam discipline). NOT a hazard rate; its OD-7 inert
    /// anchor is the `0.0` neutral (the draw is multiplicatively suppressed AND not issued). Bounded
    /// `[0,1]`, NOT a drain. PROVISIONAL (D-006).
    pub civ_stochastic_seam_strength: f64,

    // --- Genesis geochemical endowment (M7.6, D-111 — the resource-arm origination charge) ---
    /// Per-world GENESIS GEOCHEMICAL ENDOWMENT (M7.6, D-111 — the tech-blocker fix). Worlds spawn
    /// resource-EMPTY: every conserved reservoir arm seeds to the genesis-zero balance (`with_dims`
    /// `vec![zero; *_ARM_COUNT]`), so photosynthesis (`geology_surface.rs`:284, atm-CO2 → biomass) has NO
    /// carbon to fix ⇒ the `CARBON_ARM_BIOMASS` arm stays EXACTLY 0.0, and Technology's resource gate
    /// (technology.rs:1059 `source_balance_via_arms`, which reads `CARBON_ARM_BIOMASS` /
    /// `REDOX_ARM_REDUCED_GAS` / `VOLATILE_ARM_ATMOSPHERE` + the Phosphorus nutrient cell) reads 0.0 on
    /// EVERY confirmed node ⇒ tools never realize (D-111: `res = 0.0000 < floor` on all 8.9M gate
    /// records — the resource is ABSENT, not merely sparse, so lowering `tech_resource_floor` cannot
    /// help). This lever endows the genesis reservoir arms with an initial inventory so the biosphere
    /// has source material: Carbon atm-CO2 (photosynthesis fixes it into biomass), Volatile atmosphere,
    /// Redox reduced-gas, and the Phosphorus nutrient cell. A t=0 CONSTRUCTOR magnitude (D-010), read
    /// by `from_header` — NOT a mid-run mutation.
    ///
    /// At the **NEUTRAL/default `0.0`** the genesis application is GUARDED (`res_charge > 0.0`) so NO
    /// arm is touched ⇒ the reservoirs stay genesis-zero EXACTLY as today ⇒ a neutral `from_header`
    /// world is BYTE-IDENTICAL to a neutral `with_dims` world (D-075 OD-7). The `civ_rich` profile sets
    /// it > 0 (D-111) so worlds are resource-RICH and the Technology source arms clear the floor.
    /// CONSERVATION (NF-2): this is an INITIAL CONDITION, not a transfer — genesis DEFINES the conserved
    /// total at `res_charge` per endowed reservoir (exactly like `genesis_primordial_charge` defines the
    /// initial Population total); all subsequent paired moves preserve it. NO paired debit (there is no
    /// source to debit at genesis). NO new draw (NF-1 — a pure genesis read). PROVISIONAL (D-006).
    pub genesis_resource_charge: f64,

    // --- Orbital pacemaker / Milankovitch cycles (M7.6, DEPTH-STAR-MILANKOVITCH, D-113 — the climate
    //     pacemaker the constant-rate `orbital_phase` counter was missing) ---
    /// MILANKOVITCH ORBITAL-FORCING AMPLITUDE `[0,1)` (M7.6, D-113 — the deterministic glacial-
    /// interglacial pacemaker). The Star engine's `orbital_phase` was a CONSTANT-RATE counter: it advanced
    /// `ORBITAL_RATE·dt` each firing and wrapped, with NO eccentricity / obliquity / precession envelope, so
    /// per-cell `insolation` got per-firing JITTER but NEVER the slow, deterministic glacial-interglacial
    /// PACING real climates ride (the orbital pacemaker — D-113 STAR gap). This lever scales a deterministic
    /// Milankovitch OSCILLATOR (star.rs: three committed orbital descriptors `milankovitch_eccentricity` /
    /// `_obliquity` / `_precession` advanced at DISTINCT slow periods — eccentricity slowest, obliquity ~an
    /// order faster, precession faster still — via a RATIONAL triangle wave, NO transcendental, NF-1) that
    /// MODULATES per-cell insolation: eccentricity scales the GLOBAL forcing amplitude, obliquity scales the
    /// LATITUDINAL (polar-vs-equatorial) distribution. So insolation WALKS through deterministic warm/cold
    /// epochs instead of a flat counter.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor, mirroring `luminosity_spread` /
    /// `climate_feedback_gain`): at `0.0` the oscillator contributes EXACTLY 0 to insolation (the amplitude
    /// multiplies the whole Milankovitch term, gated behind `amplitude > 0.0`), so the per-cell `insolation`
    /// is BIT-IDENTICAL to pre-D-113 AND no new draw is consumed (the oscillator advances from committed
    /// descriptors — a pure deterministic fn, NF-1, no RNG). The `civ_rich` profile sets it to `0.3` (a
    /// moderate forcing — visible glacial-interglacial pacing over deep time without pushing any cell past
    /// the clamped insolation band). NON-conserved (the oscillator descriptors are orbital descriptors like
    /// `orbital_phase`, NOT reservoir arms — they do NOT participate in any conservation invariant, NF-2).
    /// Owned by `Owner::Star` (the Star engine reads it). PROVISIONAL (D-006).
    pub milankovitch_amplitude: f64,

    // --- Tide-lock cold-trap (M7.6, DEPTH-CLIMATE, D-113 — the missing tide-lock regime) ---
    /// TIDE-LOCK COLD-TRAP STRENGTH `[0,1)` (M7.6, D-113 — the missing tide-lock climate regime). A
    /// rotationally LOCKED world (one whose committed spin energy has been despun toward 0 by tidal
    /// braking, with a tidal companion present) no longer circulates heat around its surface: the
    /// antistellar hemisphere becomes a permanent COLD-TRAP and the substellar hemisphere bakes. This
    /// lever scales a deterministic per-cell COLD-TRAP GRADIENT (climate.rs `tide_lock_coldtrap`) the
    /// Climate engine subtracts from the equilibrium temperature as a function of the cell's position in
    /// the canonical ordering (a stand-in for the substellar→antistellar angle, since the grid carries no
    /// committed sub-stellar longitude) — substellar cells stay warm, antistellar cells cold-trap toward
    /// the snowball floor. The regime is GATED on the committed spin signal being below a despun
    /// threshold (a genuinely locked world), so it is a DETERMINISTIC CONSEQUENCE of the committed Star
    /// spin state, scaled by this lever.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor, mirroring `luminosity_spread` /
    /// `climate_feedback_gain` / `milankovitch_amplitude`): at `0.0` the cold-trap gradient is multiplied
    /// by 0 and contributes EXACTLY 0 to the per-cell temperature (gated behind `tide_lock_strength >
    /// 0.0`), so `surface_temp`/`climate_mode`/the escape flux are BIT-IDENTICAL to pre-D-113 AND no new
    /// draw is consumed (the gradient is a pure deterministic fn of the committed spin energy + the cell
    /// index — NF-1, no RNG). The `civ_rich` profile sets it to `0.4` (a strong-enough cold-trap that a
    /// despun world develops a permanent frozen antistellar face without sterilizing the substellar
    /// terminator). NON-conserved (temperature is a non-conserved field — the cold-trap touches NO
    /// reservoir arm, so conservation NF-2 is untouched). Owned by `Owner::Climate`. PROVISIONAL (D-006).
    pub tide_lock_strength: f64,

    // --- Felsic differentiation (M7.6, DEPTH-INTERIOR — continental-crust growth) ---
    /// FELSIC-DIFFERENTIATION RATE `[0,1)` (M7.6, DEPTH-INTERIOR — continental-crust growth). Each
    /// macro step the INTERIOR engine transfers `differentiation_rate · mantle_silicate_budget` of
    /// silicate mass from the MANTLE-silicate budget into the CONTINENTAL-CRUST stock — a PAIRED
    /// `transfer_arm(Silicate, MANTLE_BUDGET → CONTINENTAL_CRUST, amount)` so the conserved Silicate
    /// total stays constant (the felsic flux REDISTRIBUTES the genesis budget mantle→crust, it never
    /// creates crust — NF-2). The continental-crust stock GROWS over deep time; `continental_area`
    /// reads through it (Geology-surface), so the continents EXPAND as differentiation proceeds instead
    /// of being a bare `1 - sea_level` diagnostic. The Interior engine carries no `&ConstantsTable`
    /// (frozen `advance` signature); the lever reaches it through the committed genesis-mirror field
    /// `WorldState::differentiation_rate`, exactly like `milankovitch_amplitude` / `tide_lock_strength`.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor): at `0.0` the felsic amount is
    /// `0 · budget = 0`, so the paired mantle→crust transfer no-ops on `amount <= 0` ⇒ NO silicate
    /// moves, the continental-crust stock stays its genesis value (0), `continental_area` is unchanged
    /// (bit-identical to `1 - sea_level`), and NO new draw is consumed (the amount is a pure rational
    /// fn of the committed mantle budget + this lever — NF-1, no RNG). The `civ_rich` profile sets it to
    /// `0.01` (a SMALL per-step rate so the crust grows gradually over deep time without exhausting the
    /// mantle budget). NON-conserved scalar (a rate lever; the conserved mass lives in the Silicate
    /// arms). Owned by `Owner::Interior`. PROVISIONAL (D-006).
    pub differentiation_rate: f64,

    // --- Tech-tree DEPTH (M7.6, D-114 — every-world-civ RICH tech) ---
    /// PHASE-DISCRIMINATION PRIMARY WINDOW HI (M7.6, D-114 — the band-1 depth fix). The Science engine's
    /// cross-field phase-lock (`science.rs` `CrossFieldPhase`) confirms a DEPTH-1 co-periodic only when
    /// the PRIMARY field (INSOLATION, perceived by VISION) and the SECONDARY field (SURFACE TEMPERATURE,
    /// THERMO) occupy the SAME RELATIVE position in their respective gate windows (within
    /// `PHASE_TRACK_MARGIN`). The primary window is `(VISION_WINDOW.0, phase_primary_window_hi)`. The hi
    /// edge sets the relative-position SCALE of insolation: at the historical `8.0` a temperate world's
    /// insolation (~1.0 = `INSOLATION_BASE`) lands at relpos `(1.0−0.1)/7.9 ≈ 0.11` while its temperature
    /// (~1.0) lands at `1.0/2.0 = 0.50` (`THERMO_WINDOW=(0,2)`) ⇒ gap ≈ 0.39 ≫ 0.166 ⇒ the lock can NEVER
    /// fire ⇒ depth-1 never confirms ⇒ the deep tech tree (bands 1+2) is dark. This is a WINDOW-SCALE
    /// MISMATCH, NOT a missing relationship. Lowering the hi edge to the `civ_rich` OPERATING range
    /// (~`2.0`) puts insolation at relpos `(1.0−0.1)/1.9 ≈ 0.47`, MATCHING temperature's `0.50` ⇒ the
    /// lock recognizes the REAL "warm tracks bright" relation and the depth-1 co-periodic confirms ON
    /// MERIT (this CORRECTS the window calibration — it does NOT widen `PHASE_TRACK_MARGIN`, so the
    /// anti-vacuity discrimination, D-035, is fully preserved). The Science engine reads
    /// `&ConstantsTable` directly (`StepInput.constants`), so NO committed mirror is needed.
    ///
    /// NEUTRAL default `8.0` (the OD-7 byte-identity anchor): at `8.0` the primary window is EXACTLY the
    /// historical `VISION_WINDOW=(0.1, 8.0)`, so every relative position + phase-lock verdict is
    /// bit-identical to pre-D-114 ⇒ provisional/Default census byte-identical. The `civ_rich` profile
    /// sets it to `2.0`. NON-conserved scalar (a gate-window edge; reads only OBSERVABLE fields, never a
    /// Stock — NF-2 untouched). Owned by `Owner::Science`. PROVISIONAL (D-006).
    pub phase_primary_window_hi: f64,

    /// DEEP-CHAIN PUBLISH flag (M7.6, D-114 — the band-2 depth fix, "1A"). A flag in `[0,1]`: when
    /// `> 0.0`, a confirmed `Periodic` node at depth ≥ 1 ALSO publishes a derived phase channel (today
    /// only a depth-0 base Periodic publishes — `search.rs` `commit_best`), so a depth-1 co-periodic
    /// becomes a derived operand for a DEPTH-2 co-periodic next step (the dependency chain extends one
    /// more edge). `publish_channel` is already depth-agnostic and the reinjection self-clamps at
    /// `graph_depth_cap` (16), so this only REMOVES the depth==0 restriction. Without it, depth-2 (the
    /// `capability_bit` depth-band-2 third of the tech tree) is STRUCTURALLY unreachable regardless of
    /// resource or phase-lock. Threaded into `commit_best` via `StepInput.constants`.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor): at `0.0` ONLY a depth-0 Periodic publishes
    /// — EXACTLY the pre-D-114 rule ⇒ no extra derived channel is ever published ⇒ the reinjected operand
    /// set, search frontier, and every committed arena are bit-identical to pre-D-114 ⇒ provisional/
    /// Default census byte-identical. The `civ_rich` profile sets it to `1.0`. NON-conserved scalar (a
    /// publish-rule flag; knowledge is never summed — NF-2 untouched). Owned by `Owner::Science`.
    /// PROVISIONAL (D-006).
    pub deep_chain_publish: f64,

    /// ORBITAL-DISTANCE INSOLATION STRENGTH `[0,1]` (#45 — the missing L/d² first-order law). The Star
    /// engine's per-cell insolation was `luminosity · world_lum · …` with the orbital DISTANCE implicit
    /// (d ≡ reference), so a world's distance from its star never modulated the stellar flux it receives.
    /// This lever blends in the inverse-square law `insolation ∝ L / d²`, with the orbital distance
    /// derived from the committed orbital angular-momentum arm by Kepler (`a ∝ L_orb²` for a fixed central
    /// mass ⇒ `1/d² ∝ (L_ref / L_orb)⁴`), normalized to the genesis-MEAN orbital AM so the mean-distance
    /// world is unchanged. At strength `s` the factor is `lerp(1, (L_ref/L_orb)⁴, s)`.
    ///
    /// NEUTRAL default `0.0` (the OD-7 byte-identity anchor, mirroring `luminosity_spread` /
    /// `milankovitch_amplitude`): at `0.0` the factor is EXACTLY `1.0` and the Star engine reads NO new
    /// committed quantity into insolation ⇒ `insolation` is BIT-IDENTICAL to pre-#45 ⇒ provisional /
    /// Default / `civ_rich` census byte-identical (the faithful inverse-square law on the ~5×-spread orbital
    /// arm would otherwise spread insolation far past the habitable band — so, exactly like
    /// `luminosity_spread`, the production strength is a P5 census-sweep calibration job, not set here).
    /// The committed mirror lives in `WorldState::orbital_insolation_strength` (seeded in `from_header`).
    /// NON-conserved (insolation is a diagnostic `SoA` field, NF-2 untouched). PROVISIONAL (D-006).
    pub orbital_insolation_strength: f64,

    // --- V1 civ-detail port (D-136): cohesion, wars, alliance stance, breakaway, named collapse
    //     reasons, nomads. ON in `provisional()`; the OD-7 neutral (0) lives in the `WorldState`
    //     `with_dims` mirror. Every `*_years` lever converts to ticks via `civ_years_per_tick`. ---
    /// Per-year rate at which `civ_cohesion` drifts toward its target (V1: 1/200 per month).
    pub cohesion_drift_rate: f64,
    /// Claimed-cell count that costs a full unit of cohesion target (the V1 sprawl penalty `cells / 90`).
    pub cohesion_size_penalty_cells: f64,
    /// Years between per-pair war checks (V1 `CONFLICT_CHECK_TICKS` = 75 months).
    pub war_period_years: f64,
    /// War drive at/above which a pair at peace declares war.
    pub war_declare_threshold: f64,
    /// War drive below which a pair at war makes peace (hysteresis with the declare threshold).
    pub war_end_threshold: f64,
    /// Ceiling on the fraction of a war's casualties one battle can inflict.
    pub war_loss_max: f64,
    /// Fraction of the defeat floor a loser's losses must reach before a contested cell flips.
    pub war_cell_flip_floor_frac: f64,
    /// Belief gap below which standing relations warm toward alliance.
    pub alliance_warm_gap: f64,
    /// Belief gap above which standing relations cool (alliance dissolution).
    pub alliance_cool_gap: f64,
    /// Global cooldown in years between breakaways.
    pub breakaway_cooldown_years: f64,
    /// Years a civ must stay in the breakaway cohesion band before it splits.
    pub breakaway_window_years: f64,
    /// Territory-population share the breakaway child claims.
    pub breakaway_share: f64,
    /// Territory-population share the child claims when the parent is dogmatic.
    pub breakaway_dogmatic_share: f64,
    /// Food-crisis streak (years) that names the food-crisis collapse reason.
    pub collapse_food_crisis_years: f64,
    /// Years without discovery or refinement that name the knowledge-plateau collapse reason.
    pub collapse_plateau_years: f64,
    /// Cultural-lock streak (years) that names the cultural-lock collapse reason.
    pub collapse_cultural_lock_years: f64,
    /// Civil-war streak (years) that names the civil-war collapse reason.
    pub collapse_civil_war_years: f64,
    /// Tiny-territory streak (years) that names the territory-too-small collapse reason.
    pub collapse_small_territory_years: f64,
    /// Depopulation streak (years) that names the depopulation collapse reason.
    pub collapse_depopulation_years: f64,
    /// Civ-calendar years one macro tick spans; converts every `*_years` lever to ticks.
    pub civ_years_per_tick: f64,
    /// Nomad (FOCAL) carrying cap as a fraction of cell capacity; `0.0` disables nomads entirely.
    pub nomad_cap_fraction: f64,
    /// Nomad dispersal distance per generation (km) driving the Fisher-Skellam diffusion.
    pub nomad_dispersal_km: f64,
    /// Fraction of the nomad cap a cell must sustain to be a founding candidate.
    pub nomad_found_cap_frac: f64,
    /// Fraction of the nomad cap a neighbour must hold to count toward the founding cluster.
    pub nomad_found_neighbour_frac: f64,
    /// Minimum hop distance from any existing civ for a nomad founding.
    pub nomad_found_min_hops: u32,
    /// Years the founding conditions must hold before a nomad founding.
    pub nomad_found_sustain_years: f64,
    /// Fraction of absorbed nomads lost (FOCAL to DEATH) when a civ claims their cell.
    pub nomad_absorb_loss: f64,
}

/// The M7 census constants (M7 census effort, DECISIONS D-069/D-070/D-072, AMENDED by D-075 OD-5).
/// The reduced-grid census harness reads these to grade the realized outcome distribution against the
/// AC-P5-01 per-class target bands + the AC-P5-02 per-named-extreme rarity floors. All values are
/// PROVISIONAL (D-006); T6 becomes a VALUE-ONLY freeze (D-075 OD-5 — this M7E-SCHEMA append is the
/// SINGLE schema bump for all of M7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CensusConstants {
    /// `census_grid_cells` — the REDUCED census grid (D-069: 64 cells, ~1.55 s/run; the full
    /// production grid is intractable as a standing `cargo test`). NOT frozen "as the fix" — the grid
    /// was never the issue (D-074). PROVISIONAL (D-069 ratified value 64).
    pub census_grid_cells: u32,
    /// `corpus_size_smoke` — always-on smoke corpus M (sizes the COMMON-class bands + non-vacuity
    /// spread, NOT the rarest floor; D-069 ratified value 256). PROVISIONAL.
    pub census_corpus_size_smoke: u32,
    /// `corpus_size_deep` — opt-in deep corpus M (behind `#[ignore]` + a `census-deep` feature gate;
    /// sizes the rarest one-sided floors; D-069 ratified value 4096). PROVISIONAL.
    pub census_corpus_size_deep: u32,
    /// `family_wise_alpha` — the family-wise significance level for the multiple rarity-floor checks
    /// (Bonferroni `α/K` per check; D-069 ratified value 0.05). PROVISIONAL (D-006).
    pub family_wise_alpha: f64,

    /// Per-outcome-class two-sided target bands (corpus fractions), indexed `Dead`, `Frozen`, `Boiled`,
    /// `Microbial` (D-070). RESERVED schema slot: the stored provisional centers (Dead 0.55±0.15, …)
    /// predate the fix-2 climate-thermostat removal and are NOT read by any grader — the LIVE AC-P5-01
    /// authority is `ages_feasibility`'s ledger (`census_class_band_constraints`), re-centered to the
    /// honest post-thermostat distribution (Dead 0.30 / Frozen 0.28 / Boiled 0.25 / Microbial 0.18).
    /// The stored values are held here only to keep the constants schema byte-frozen (D-075 OD-5); a
    /// value refresh here is deferred to a schema-version bump since nothing consumes them.
    pub class_target_bands: [GateBand; N_CENSUS_CLASSES],

    /// `freezing_mean` — the thermal FREEZING mean threshold (a cell-weighted-mean `surface_temp`
    /// below this ⇒ `Frozen`/Snowball, D-073). Promoted here from the T1 module const
    /// `FREEZING_MEAN = 0.6` (D-072). PROVISIONAL (D-006).
    pub freezing_mean: f64,
    /// `boiling_mean` — the thermal BOILING mean threshold (a cell-weighted-mean `surface_temp` above
    /// this ⇒ `Boiled`/runaway-greenhouse, D-073). Promoted here from the T1 module const
    /// `BOILING_MEAN = 2.2` (D-072). PROVISIONAL (D-006).
    pub boiling_mean: f64,

    /// Per-named-extreme rarity floor `N` (the extreme must occur `≥ 1/N` over the corpus), indexed in
    /// the fixed order documented on [`N_RARITY_FLOORS`] (D-069/D-070): Intelligence, Runaway(Boiled),
    /// Snowball(Frozen), Tectonic-Mobile, Tectonic-Stagnant, Tectonic-Episodic, Mind-Solitary,
    /// Mind-Hive, Mind-Diffuse, Chemistry-tempo-Slow, Chemistry-tempo-Moderate, Chemistry-tempo-Fast.
    /// PROVISIONAL (D-006): the D-069/D-070 ratified floor-N's; value-frozen at T6 (D-075 OD-5).
    pub rarity_floor_n: [u32; N_RARITY_FLOORS],
}

/// A named constants PROFILE — the run-path selector that maps to a [`ConstantsTable`] constructor
/// (M75-RECALIBRATE, D-103). Header-encoded (as a small integer tag) so `reproduce` reconstructs the
/// SAME table a `run` used. The DEFAULT is the shipped, AC-P5-calibrated `provisional()`; `CivRich` is
/// the opt-in ABUNDANT mode (`ages run --civ-rich`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ConstantsProfile {
    /// The shipped default: `provisional()` (rare emergence + flourish-once-emerged — AC-P5-calibrated).
    #[default]
    Default,
    /// The opt-in abundant mode: `civ_rich()` (elevated emergence rate + density threshold + seams).
    CivRich,
    /// The opt-in NON-EARTH-SOLVENT mode: `non_earth_solvents()` (the shipped default + a seeded
    /// per-world non-water solvent identity). Lets the web / CLI show life under alien solvent chemistry.
    NonEarthSolvents,
}

impl ConstantsProfile {
    /// The header-encoded integer tag for this profile (stable, append-only). `0` = default.
    #[must_use]
    pub fn as_tag(self) -> u16 {
        match self {
            ConstantsProfile::Default => 0,
            ConstantsProfile::CivRich => 1,
            ConstantsProfile::NonEarthSolvents => 2,
        }
    }

    /// Recover a profile from its header-encoded tag. An UNKNOWN tag falls back to the
    /// [`Default`](ConstantsProfile::Default) profile (forward-compat: an old reader of a newer record
    /// still picks a valid table; the `constants_content_fp` reproduce gate then catches the mismatch
    /// rather than silently producing wrong bytes).
    #[must_use]
    pub fn from_tag(tag: u16) -> Self {
        match tag {
            1 => ConstantsProfile::CivRich,
            2 => ConstantsProfile::NonEarthSolvents,
            _ => ConstantsProfile::Default,
        }
    }
}

/// THE single versioned constants table (DECISIONS D-007). All run-determining numeric
/// constants live here; the header serializes it and fingerprints its canonical bytes.
///
/// Field values are PROVISIONAL (D-006); the SHAPE and versioning are FROZEN for P0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstantsTable {
    // --- Schema versions (three independent identity / layout axes) ---
    /// RNG draw-schema version (bump iff a draw is added/removed/repurposed — LEARNINGS L04).
    ///
    /// Bumped 1 → 2 at M7 (M7E-SCHEMA, DECISIONS D-074/D-075): the emergence ladder introduces new
    /// seed-addressed hazard draws AND repurposes the previously-DISCARDED `LIFE_ABIOGENESIS` draw to
    /// actually GATE abiogenesis (LEARNINGS L04 — adding/repurposing a draw bumps this axis). The
    /// actual per-engine `purpose_tag` consts are NOT defined here — each lives in its own engine file
    /// (e.g. `life.rs` `LIFE_* = 0..` in the Life engine's namespace, `civilizations.rs`
    /// `CIV_EMERGENCE` in the Civ engine's namespace), each picking the next free number in its OWN
    /// engine namespace, added by the downstream hazard tasks. The reserved emergence draw purposes,
    /// for the downstream tasks' reference:
    ///   - `LIFE_ABIOGENESIS` = 3 (EXISTING in `life.rs`, REPURPOSED — was discarded, now gates R1);
    ///   - `LIFE_COMPLEXITY` (NEW, Life namespace — R2 complexity transition);
    ///   - `LIFE_FOCAL` (NEW, Life namespace — R3 focal-lineage slot-split);
    ///   - `LIFE_MIND_SOLITARY` / `LIFE_MIND_HIVE` / `LIFE_MIND_DIFFUSE` (NEW — R4, a per-type draw so
    ///     no mind type is structurally easier, REQUIREMENTS L1719-1721);
    ///   - `CIV_EMERGENCE` (NEW, Civ namespace — R5 civilization emergence).
    ///
    /// Bumped 2 → 3 at M7-WORLD-LUMINOSITY-SPREAD (D-096): the Star engine (`star.rs`) adds a NEW
    /// per-world draw purpose `STAR_WORLD_LUMINOSITY` (the tick-invariant baseline-luminosity factor for
    /// the world-ensemble thermal-diversity fix). A new draw purpose is a VERSIONED schema change (L04 —
    /// it must NOT silently reorder existing draws), so this axis bumps.
    ///
    /// This bump moves `constants_content_fp` / `reproduce_key` (the draw-schema version IS folded into
    /// `canonical_bytes` below) — EXPECTED for a new mechanism, NOT a build-identity change (NF-6).
    pub draw_schema_version: u16,
    /// Event-field / keyframe-layout version (layout only — NF-6 split gate).
    pub feed_schema_version: u16,
    /// Versions THIS table's field layout (bump when fields are added/removed/reordered).
    pub constants_schema_version: u16,

    // --- Calibration table (PROVISIONAL — frozen at P5) ---
    /// Gate sensitivity bands (center + half-width), fixed-length versioned basis.
    pub gate_bands: [GateBand; N_GATE_BANDS],
    /// Seed-prior spread (quantile-expansion spread placeholder).
    pub prior_spread: f64,

    // --- Scheduler / accumulator ---
    /// Accumulator decay rate(s) `λ` (ARCHITECTURE §3.3 `accumulate`). One per epoch tier.
    pub lambda: [f64; N_EPOCHS],
    /// `ε_depletion` — depletion floor below which a reservoir arm is treated as exhausted.
    pub epsilon_depletion: f64,
    /// Step-floor — the minimum admissible `Δt` before the run aborts (AC-P1-02).
    pub step_floor: f64,
    /// Per-epoch fine sub-step counts `N_sub`, indexed by `EpochClass` order (ARCHITECTURE §3.6).
    pub n_sub: [u32; N_EPOCHS],
    /// Epoch-classifier hysteresis half-widths (incl. outer/pre-shrink band — AC-P0-03),
    /// one per gate band, preventing classification chatter.
    pub hysteresis_widths: [f64; N_GATE_BANDS],

    // --- Reduction / grid ---
    /// Fixed parallel-reduction partition count (header-recorded, NOT CPU-detected — L02).
    pub partition_count: u32,
    /// Default grid cell count `N_cells` (the grid is the only geography — SPEC §3.2).
    pub n_cells_default: u32,

    // --- Bounded-growth caps (ARCHITECTURE §6) ---
    /// Type-level ceilings for the fixed-capacity arenas.
    pub caps: GrowthCaps,

    // --- M7 emergence ladder (M7-EMERGENCE-PLAN §4, D-074/D-075 — schema bump 5 → 6) ---
    /// The CALIBRATABLE emergence-ladder levers (abiogenesis → complexity → focal → mind → civ).
    /// APPENDED at the M7E-SCHEMA bump; substrate only (no hazard logic here). PROVISIONAL (D-006).
    pub emergence: EmergenceLevers,
    /// The M7 census constants (grid / corpus sizes / α / per-class target bands / thermal thresholds /
    /// per-extreme rarity floors). APPENDED at the M7E-SCHEMA bump (D-075 OD-5 — ONE schema bump for
    /// all of M7; T6 is a value-only freeze). PROVISIONAL (D-006).
    pub census: CensusConstants,
}

impl ConstantsTable {
    /// The current schema version of [`ConstantsTable`]'s layout. Bump on ANY layout change —
    /// reordering/adding/removing a field, AND a change to `N_EPOCHS` or `N_GATE_BANDS`, which
    /// silently alters `canonical_bytes` length/offsets with no compiler signal (the length-assert
    /// test recomputes from the same consts, so it would still pass while old fingerprints diverge).
    ///
    /// Bumped 1 → 2 at M4/P2 (DECISIONS D-031, P2-SCHEMA): the four science-search caps
    /// (`max_channels`, `arity_cap`, `candidates_per_step`, `graph_depth_cap`) were APPENDED to
    /// `GrowthCaps`, extending `canonical_bytes` by 16 bytes (4 × u32) and moving the
    /// `constants_content_fp`. This is the EXPECTED, correct constants-content schema bump — it
    /// perturbs the reproduce identity (constants axis), NOT the draw-schema or feed/render axis
    /// (the split version gate, NF-6 / §I). The constants fingerprint MUST move; the draw-schema
    /// and feed-schema versions are untouched.
    ///
    /// Bumped 2 → 3 at M5/P3 (DECISIONS D-039, P3-SCHEMA): the six P3 social-layer caps
    /// (`belief_descriptor_width`, `civ_ceiling`, `tech_capability_basis`, `myth_inheritance_width`,
    /// `k_floor`, `n_foundations`) were APPENDED to `GrowthCaps`, extending `canonical_bytes` by 24
    /// bytes (6 × u32 = 238 → 262) and moving the `constants_content_fp`. Same split-gate reasoning:
    /// the constants (reproduce) axis moves; the draw-schema and feed-schema versions are untouched
    /// (the draw/feed schema is NOT changed by a WorldState-internal arena cap append — NF-6 / §I).
    ///
    /// Bumped 3 → 4 at M5-DEEPEN Wave 0 (DECISIONS D-044/D-045, P3D-SCHEMA): the four P3-deepening
    /// social-layer caps (`influence_level_max`, `n_pressures`, `standing_relations_max`,
    /// `dogmatism_accumulator_max`) were APPENDED to `GrowthCaps`, extending `canonical_bytes` by
    /// 16 bytes (4 × u32 = 262 → 278) and moving the `constants_content_fp`. Same split-gate
    /// reasoning: the constants (reproduce) axis moves; the draw-schema and feed-schema versions are
    /// untouched (a WorldState-internal arena cap append does not change the draw/feed schema —
    /// NF-6 / §I). NO new `Invariant` / conserved arm is added (D-044): the influence field is a
    /// NON-conserved transported field, so `conserved_arm_magnitudes()` stays byte-identical.
    ///
    /// Bumped 4 → 5 at M6/P4 (DECISIONS D-054, P4-FEED-SCHEMA): `feed_schema_version` was REMOVED from
    /// `canonical_bytes` (it is a PROJECTION-layer axis carried separately on the header, NOT a
    /// run-determining constant — REQUIREMENTS L2628-2630 / the NF-6 split gate), shrinking the
    /// canonical buffer by one u16 (278 → 276) and moving the `constants_content_fp`. Removing a field
    /// from `canonical_bytes` is a byte-LAYOUT change the contract below mandates a schema bump for.
    /// This decouples a feed-only bump (1 → 2 in P4) from `reproduce_key`: a feed bump now moves
    /// `render_key` ONLY (D-054 / `AC-D054-01..03`), never the constants-content fingerprint.
    ///
    /// Bumped 5 → 6 at M7 (M7E-SCHEMA, DECISIONS D-074/D-075 OD-5): the SINGLE M7 constants append —
    /// BOTH the emergence-ladder levers ([`EmergenceLevers`], 17 × f64 = 136 bytes) AND the census
    /// constants ([`CensusConstants`]: 3 × u32 grid/corpus + 1 × f64 α + 4 × `GateBand` class target
    /// bands + 2 × f64 thermal thresholds + 12 × u32 rarity floors = 12 + 8 + 64 + 16 + 48 = 148
    /// bytes) were APPENDED to `ConstantsTable` AFTER `caps`, extending `canonical_bytes` by 136 + 148
    /// = 284 bytes (276 → 560) and moving the `constants_content_fp`. D-075 OD-5 AMENDS D-072: ONE
    /// schema bump for ALL of M7 (emergence levers AND census constants), so M7-CONSTANTS-FREEZE (T6)
    /// becomes a VALUE-ONLY freeze (set the calibrated numbers; `constants_content_fp` moves via
    /// `canonical_bytes`; NO further schema bump). Existing fields are NOT reordered (FROZEN
    /// field-order). Split-gate (NF-6): `feed_schema_version` is UNCHANGED; `draw_schema_version`
    /// bumps SEPARATELY 1 → 2 (above) for the new hazard draws; NO new `Invariant` / conserved arm is
    /// added (M7-PLAN §3.1 — `conserved_arm_magnitudes()` stays byte-identical, owned by `ages-world`).
    ///
    /// Bumped 6 → 7 at M7E-PERSISTENCE (DECISIONS D-082): the OD-6 persistence bottleneck (L101) is not
    /// reachable by the emergence-RATE levers (they gate ONSET, never enter `integrate_cohort`), so a
    /// SINGLE new emergence lever (`persistence_damping`, 1 × f64 = 8 bytes) was APPENDED at the END of
    /// `EmergenceLevers` (17 → 18 × f64, FROZEN field-order — existing fields NOT reordered), extending
    /// `canonical_bytes` by 8 (560 → 568) and MOVING the `constants_content_fp` (EXPECTED for a new
    /// mechanism, NF-6). This is a LAYOUT change distinct from the D-075 OD-5 M7 single-append (which
    /// budgeted 17 levers); a NEW field is a new schema. Split-gate (NF-6): NO new kernel draw
    /// (`draw_schema_version` stays 2 — the lever damps the existing pre-clamped paired transfer,
    /// seed-deterministic); `feed_schema_version` UNCHANGED; NO new `Invariant` / conserved arm
    /// (`conserved_arm_magnitudes()` byte-identical). The neutral 0.0 lives in the `WorldState`
    /// `with_dims` mirror (OD-7), so every `with_dims` world stays byte-identical to pre-M7E-PERSISTENCE.
    ///
    /// Bumped 7 → 8 at M7E-SENESCENCE-LEVER (DECISIONS D-083 Fix A): `persistence_damping` damps ONLY the
    /// disease mortality term, so the UNTOUCHED senescence floor (life.rs:975-976) still caps the
    /// alive-window at ~50-60/192 (D-083 GAP 1, L106). A SECOND emergence lever
    /// (`senescence_persistence`, 1 × f64 = 8 bytes) was APPENDED at the END of `EmergenceLevers`
    /// (18 → 19 × f64, FROZEN field-order — existing fields NOT reordered), extending `canonical_bytes`
    /// by 8 (568 → 576) and MOVING the `constants_content_fp` (EXPECTED for a new mechanism, NF-6). A NEW
    /// field is a new schema (NOT folded into the frozen v7, L103). Split-gate (NF-6): NO new kernel draw
    /// (`draw_schema_version` stays 2 — the lever damps the existing pre-clamped paired transfer, no new
    /// draw; onset still draw-gates, rarity preserved); `feed_schema_version` UNCHANGED; NO new
    /// `Invariant` / conserved arm (`conserved_arm_magnitudes()` byte-identical). The neutral 0.0 lives in
    /// the `WorldState` `with_dims` mirror (OD-7), so every `with_dims` world stays byte-identical to
    /// pre-M7E-SENESCENCE-LEVER.
    ///
    /// Bumped 8 → 9 at M7E-SEED-RECYCLE (DECISIONS D-085): the D-082/D-083 mortality DAMPING levers moved
    /// the alive-window cap only 51 → 66 (D-084 tripwire) because the cap is NOT mortality but SEED-
    /// reservoir EXHAUSTION (the alive-window == the SEED-empty tick; D-085 root cause). The fix is on the
    /// recruitment side: a THIRD emergence lever (`seed_recycle_fraction`, 1 × f64 = 8 bytes) was APPENDED
    /// at the END of `EmergenceLevers` (19 → 20 × f64, FROZEN field-order — existing fields NOT reordered),
    /// extending `canonical_bytes` by 8 (576 → 584) and MOVING the `constants_content_fp` (EXPECTED for a
    /// new mechanism, NF-6). A NEW field is a new schema (NOT folded into the frozen v8). Split-gate
    /// (NF-6): NO new kernel draw (`draw_schema_version` stays 2 — the lever multiplies a committed
    /// deterministic per-firing deaths quantity, no new draw; onset still draw-gates, rarity preserved);
    /// `feed_schema_version` UNCHANGED; the recycle is a paired within-Population DEATH->SEED transfer, so
    /// NO new `Invariant` / conserved arm (`conserved_arm_magnitudes()` byte-identical). The neutral 0.0
    /// lives in the `WorldState` `with_dims` mirror (OD-7), so every `with_dims` world stays byte-identical
    /// to pre-M7E-SEED-RECYCLE.
    ///
    /// Bumped 9 → 10 at M7E-DETRITAL-LEAK (DECISIONS D-087): the D-085 per-firing seed-recycle moved the
    /// REAL-census alive-window cap only 54 → 64 (D-086 tripwire) because it returns only the death FLUX,
    /// while the bulk of the population is sequestered in the standing DEATH STOCK it never touches (D-087
    /// real-chain diagnosis). The fix recycles a fraction of the STANDING DEATH STOCK: a FOURTH emergence
    /// lever (`detritus_decomposition_fraction`, 1 × f64 = 8 bytes) was APPENDED at the END of
    /// `EmergenceLevers` (20 → 21 × f64, FROZEN field-order — existing fields NOT reordered), extending
    /// `canonical_bytes` by 8 (584 → 592) and MOVING the `constants_content_fp` (EXPECTED for a new
    /// mechanism, NF-6). A NEW field is a new schema (NOT folded into the frozen v9). Split-gate (NF-6):
    /// NO new kernel draw (`draw_schema_version` stays 2 — the lever multiplies a committed deterministic
    /// standing-DEATH-stock quantity, no new draw; onset still draw-gates, rarity preserved);
    /// `feed_schema_version` UNCHANGED; the leak is a paired within-Population DEATH->SEED transfer, so NO
    /// new `Invariant` / conserved arm (`conserved_arm_magnitudes()` byte-identical). The neutral 0.0
    /// lives in the `WorldState` `with_dims` mirror (OD-7), so every `with_dims` world stays byte-identical
    /// to pre-M7E-DETRITAL-LEAK.
    ///
    /// Bumped 13 → 14 at M75-CIV-PERSISTENCE (DECISIONS D-101 — A2): the collapse-side `home_resource`
    /// read was symmetrically re-wired off the always-empty `nutrient()` (the A2 completion of the D-094
    /// GAP-A emergence re-wire) behind a NEUTRAL-DEFAULT lever (`civ_collapse_resource_gpp_scale`, 1 × f64
    /// = 8 bytes), APPENDED at the END of `EmergenceLevers` (FROZEN field-order — existing fields NOT
    /// reordered), extending `canonical_bytes` by 8 (624 → 632) and MOVING the `constants_content_fp`
    /// (EXPECTED for a new lever, NF-6). Split-gate (NF-6): NO new kernel draw (`draw_schema_version`
    /// stays 2 — the lever scales a committed `gpp[home]` read added to the committed `nutrient()[home]`
    /// read, no new draw, NF-1); `feed_schema_version` UNCHANGED; NO new `Invariant` / conserved arm
    /// (`conserved_arm_magnitudes()` byte-identical). At the NEUTRAL/default `0.0` the gpp term vanishes ⇒
    /// `home_resource` returns the `nutrient()` value verbatim ⇒ every world's collapse trajectory stays
    /// byte-identical to pre-M75-CIV-PERSISTENCE (the OD-7 inert anchor is the 0.0 neutral itself — the
    /// gpp term is multiplicatively suppressed; the `civ_rich` profile activates the gpp read).
    ///
    /// Bumped 14 → 15 at M75-TECH-PREREQ (DECISIONS D-101 — the 3rd GAP-A leg): the Technology engine's
    /// hardcoded `RESOURCE_FLOOR` (1.0) was promoted to a NEUTRAL-DEFAULT lever (`tech_resource_floor`,
    /// 1 × f64 = 8 bytes), APPENDED at the END of `EmergenceLevers` (FROZEN field-order — existing fields
    /// NOT reordered), extending `canonical_bytes` by 8 (632 → 640) and MOVING the `constants_content_fp`
    /// (EXPECTED for a new lever, NF-6). Split-gate (NF-6): NO new kernel draw (`draw_schema_version`
    /// stays 3 — the lever is a pure THRESHOLD change on a committed `source_balance` read, no new draw,
    /// NF-1); `feed_schema_version` UNCHANGED; NO new `Invariant` / conserved arm
    /// (`conserved_arm_magnitudes()` byte-identical — tool realization is a capability-bitset write, NOT a
    /// population/arm move, NF-2). At the NEUTRAL/default `1.0` the floor reproduces the historical
    /// hardcoded `RESOURCE_FLOOR` EXACTLY ⇒ every world's tool-realization trajectory stays byte-identical
    /// to pre-M75-TECH-PREREQ (the OD-7 inert anchor is the 1.0 neutral itself; the `civ_rich` profile
    /// lowers it so the populated census arm band crosses).
    ///
    /// Bumped 15 → 16 at M75-STOCHASTIC-SEAMS (DECISIONS D-101 — the OPTIONAL richness lever): the
    /// Civilizations engine's RESERVED draw seams (`CIV_TRADE_WAR` / `CIV_COLLAPSE`) were wired
    /// deterministic→draw-MODULATED behind a NEUTRAL-DEFAULT lever (`civ_stochastic_seam_strength`,
    /// 1 × f64 = 8 bytes), APPENDED at the END of `EmergenceLevers` (FROZEN field-order — existing fields
    /// NOT reordered), extending `canonical_bytes` by 8 (640 → 648) and MOVING the `constants_content_fp`
    /// (EXPECTED for a new lever, NF-6). Split-gate (NF-6): NO new kernel draw (`draw_schema_version` stays
    /// 3 — the consumed `CIV_TRADE_WAR`/`CIV_COLLAPSE` tags are PRE-RESERVED at draw-schema v2; consuming a
    /// pre-reserved tag adds no new coordinate, NF-1 / the reserved-seam discipline); `feed_schema_version`
    /// UNCHANGED; NO new `Invariant` / conserved arm (a different trade-vs-war CHOICE changes WHICH paired
    /// `transfer_*` happens, still conserved — `conserved_arm_magnitudes()` closes either way, NF-2). At the
    /// NEUTRAL/default `0.0` the engine does NOT issue the seam draws ⇒ the decisions stay the deterministic
    /// cutoff AND the `DrawAddr` stream is unchanged ⇒ every world is BYTE-IDENTICAL to pre-M75-STOCHASTIC-SEAMS
    /// (the OD-7 inert anchor is the 0.0 neutral itself; the `civ_rich` profile sets 0.5 to activate variety).
    ///
    /// Bumped 16 → 17 at M7.6 (DECISIONS D-111 — the genesis geochemical endowment): worlds spawned
    /// resource-EMPTY (every reservoir arm genesis-zero), so photosynthesis had no carbon to fix and the
    /// Technology resource gate read 0.0 on every confirmed node ⇒ tools never realized (D-111). The
    /// per-world genesis resource-charge lever (`genesis_resource_charge`, 1 × f64 = 8 bytes) was
    /// APPENDED at the END of `EmergenceLevers` (FROZEN field-order — existing fields NOT reordered),
    /// extending `canonical_bytes` by 8 (648 → 656) and MOVING the `constants_content_fp` (EXPECTED for a
    /// new lever, NF-6). Split-gate (NF-6): NO new kernel draw (`draw_schema_version` stays 3 — the
    /// endowment is a pure t=0 genesis CONSTRUCTOR read in `from_header`, NF-1); `feed_schema_version`
    /// UNCHANGED; NO new `Invariant` / conserved arm (it CREDITS existing arms' genesis balance — genesis
    /// DEFINES the conserved total, no paired debit, conservation-correct by construction, NF-2). At the
    /// NEUTRAL/default `0.0` the genesis application is guarded (`res_charge > 0.0`) so NO arm is touched
    /// ⇒ the reservoirs stay genesis-zero ⇒ every world is BYTE-IDENTICAL to pre-M7.6 (the OD-7 inert
    /// anchor is the 0.0 neutral itself; the `civ_rich` profile sets it > 0 so the resource arms fill).
    ///
    /// Bumped 17 → 18 at M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): the constant-rate
    /// `orbital_phase` counter had NO eccentricity/obliquity/precession envelope, so per-cell insolation got
    /// per-firing jitter but never deterministic glacial-interglacial PACING. The Milankovitch orbital-
    /// forcing amplitude lever (`milankovitch_amplitude`, 1 × f64 = 8 bytes) was APPENDED at the END of
    /// `EmergenceLevers` (FROZEN field-order — existing fields NOT reordered), extending `canonical_bytes`
    /// by 8 (656 → 664) and MOVING the `constants_content_fp` (EXPECTED for a new lever, NF-6). Split-gate
    /// (NF-6): NO new kernel draw (`draw_schema_version` stays 3 — the oscillator advances deterministically
    /// from committed orbital descriptors, a pure fn of committed state, NF-1); `feed_schema_version`
    /// UNCHANGED; NO new `Invariant` / conserved arm (the oscillator descriptors are NON-conserved orbital
    /// descriptors like `orbital_phase`, NF-2). At the NEUTRAL/default `0.0` the oscillator contributes
    /// EXACTLY 0 to insolation (gated behind `amplitude > 0.0`) ⇒ every world is BYTE-IDENTICAL to pre-M7.6
    /// (the OD-7 inert anchor is the 0.0 neutral itself; the `civ_rich` profile sets it to 0.3).
    ///
    /// Bumped 19 → 20 at M7.6 (DEPTH-INTERIOR — felsic differentiation / continental-crust growth):
    /// continental crust was a bare `1 - sea_level` diagnostic with NO felsic flux, NO crustal budget,
    /// NO conserved silicate reservoir. A NEW conserved `Invariant::Silicate` (mantle-silicate budget ↔
    /// continental-crust stock) lets the Interior engine GROW the crust via a paired
    /// mantle→crust `transfer_arm`, gated by the felsic-differentiation rate lever
    /// (`differentiation_rate`, 1 × f64 = 8 bytes), APPENDED at the END of `EmergenceLevers` (FROZEN
    /// field-order — existing fields NOT reordered), extending `canonical_bytes` by 8 (672 → 680) and
    /// MOVING the `constants_content_fp` (EXPECTED for a new lever, NF-6). NO draw-schema bump (the
    /// felsic amount is a pure rational fn of the committed mantle budget + the lever — NO new draw,
    /// NF-1); `feed_schema_version` UNCHANGED. A NEW conserved arm IS added (the Silicate invariant —
    /// `conserved_arm_magnitudes()` grows 9 → 10), but the felsic flux is a PAIRED transfer so every
    /// invariant still closes per transition (NF-2). At the NEUTRAL/default `0.0` the felsic flux is
    /// `0 · budget = 0` ⇒ NO silicate moves, the crust stays genesis-zero, `continental_area` is
    /// bit-identical to `1 - sea_level` ⇒ every world is BYTE-IDENTICAL to pre-M7.6 (the OD-7 inert
    /// anchor is the 0.0 neutral itself; the `civ_rich` profile sets it to 0.01).
    ///
    /// Bumped 25 → 26 at M7-WORLD-SOLVENT (the SEEDED solvent-identity primitive): the seeded solvent-
    /// identity spread lever (`solvent_menu_spread`, 1 × f64 = 8 bytes) was APPENDED to `EmergenceLevers`,
    /// serialized immediately after `luminosity_spread` in `canonical_bytes`, extending it by 8
    /// (728 → 736) and MOVING the `constants_content_fp` (EXPECTED for a new lever, NF-6). This DOES bump
    /// `draw_schema_version` (3 → 4): the Climate engine gains a NEW seed-addressed per-world draw purpose
    /// `CLIMATE_WORLD_SOLVENT` (gated behind `solvent_menu_spread > 0`; LEARNINGS L04 — a new draw purpose
    /// bumps the draw axis). At the NEUTRAL/default `0.0` the solvent is temperature-derived and NO draw is
    /// issued ⇒ every world is BYTE-IDENTICAL to pre-M7-WORLD-SOLVENT.
    ///
    /// Bumped 26 → 27 at CHEMOSYNTHESIS (the geothermal chemosynthesis route): the chemosynthesis strength
    /// lever (`chemosynthesis_strength`, 1 × f64 = 8 bytes) was APPENDED to `EmergenceLevers`, serialized
    /// immediately after `solvent_menu_spread` in `canonical_bytes`, extending it by 8 (736 → 744) and
    /// MOVING the `constants_content_fp` (EXPECTED for a new lever, NF-6). This does NOT bump
    /// `draw_schema_version` (it stays 4): the chemo route reads the committed per-cell `heat_flux` the
    /// Interior engine writes — a pure deterministic fn, NO new seed-addressed draw purpose (NF-1). At the
    /// NEUTRAL/default `0.0` the chemo GPP term is EXACTLY 0 ⇒ every world is BYTE-IDENTICAL to the
    /// pre-CHEMOSYNTHESIS photosynthesis-only map (OD-7).
    ///
    /// Bumped 27 → 28 at the V1 civ-detail port (D-136): 26 f64 + 1 u32 civ-detail levers (cohesion,
    /// wars, alliance stance, breakaway, collapse-reason streaks, `civ_years_per_tick`, nomads) were
    /// APPENDED to `EmergenceLevers` and serialized LAST in `canonical_bytes` (744 → 956). NO
    /// `draw_schema_version` bump (stays 4): every new mechanism is deterministic, no new draw purpose.
    pub const CURRENT_SCHEMA_VERSION: u16 = 28;

    /// The provisional P0 constants table (DECISIONS D-006: placeholder values, frozen at
    /// P5). The values are deliberately distinct, non-zero symbolic placeholders so the
    /// fingerprint and round-trip tests exercise every field.
    #[must_use]
    // The flat one-field-per-line constructor crosses the pedantic `too_many_lines` ceiling once the M7
    // emergence ladder + census + the M7E-PERSISTENCE lever land; a scoped allow keeps the single
    // field-by-field narrative readable rather than splitting the one provisional table (L93/L96).
    #[allow(clippy::too_many_lines)]
    pub const fn provisional() -> Self {
        Self {
            // Bumped 1 → 2 at M7 (M7E-SCHEMA, D-074/D-075): the emergence ladder introduces new
            // seed-addressed hazard draws and repurposes the discarded `LIFE_ABIOGENESIS` draw to
            // GATE abiogenesis (LEARNINGS L04). The per-engine `purpose_tag` consts are defined in
            // each engine file, not here (see the field doc on `draw_schema_version`).
            // Bumped 2 → 3 at M7-WORLD-LUMINOSITY-SPREAD (D-096): the Star engine adds a NEW seed-
            // addressed per-world draw `STAR_WORLD_LUMINOSITY` (the tick-invariant baseline-luminosity
            // factor). Adding a draw purpose is a VERSIONED schema change (LEARNINGS L04 — a new draw
            // must NOT silently reorder existing draws), so this axis bumps. The new draw is GATED behind
            // `luminosity_spread > 0` ⇒ NOT consumed at the neutral default (OD-7); the bump itself moves
            // every DrawAddr coordinate, but all golden/determinism tests are RELATIVE (run-twice /
            // parallel-vs-serial byte-identity, NOT pinned hex — L307), so they stay green.
            // Bumped 3 → 4 at M7-WORLD-SOLVENT: the Climate engine adds a NEW seed-addressed per-world draw
            // `CLIMATE_WORLD_SOLVENT` (the tick-invariant solvent-identity index). Adding a draw purpose is a
            // VERSIONED schema change (L04 — a new draw must NOT silently reorder existing draws), so this
            // axis bumps. This RESERVES the world-solvent draw coordinate. The new draw is GATED behind
            // `solvent_menu_spread > 0` ⇒ NOT consumed at the neutral default (OD-7); the bump moves every
            // DrawAddr coordinate, but the golden/determinism tests are RELATIVE, so they stay green.
            draw_schema_version: 4,
            // Bumped 1 → 2 at M6/P4 (P4-FEED-SCHEMA): the keyframe `RenderState` payload LAYOUT grew
            // (the tellings render-feed payload — REQUIREMENTS L2655-2719). Bumped 2 → 3 at M7
            // (PLANET-CARD-SCALARS, D-056/D-062): the `RenderState` planet-card payload grew — the 4
            // once-per-run framing scalars (moon count / axial obliquity / day length / orbital period)
            // replaced the NOT-MODELED placeholder. Bumped 3 → 4 at M7.5 (M75-SPARSE-BIOSPHERE): the
            // per-cell lineage census is now SPARSE — the edge projection emits ONLY non-empty lineage
            // slots (skipping `LineageRender::EMPTY`), each carrying its original fixed-`K` index in a
            // new `slot` field, instead of densely serializing all `K` slots (~97% empty). This shrinks
            // civ-bearing keyframes ~33×. A feed-layout change bumps this axis and gates RE-RENDER only
            // (NF-6); it does NOT move `constants_content_fp` / `reproduce_key` (D-054 removed
            // feed_schema_version from `canonical_bytes` below). Bumped 4 → 5 at M7.6
            // (PROJ-KNOWLEDGE-GRAPH, DEAD-CODE §E / D-108): the knowledge-graph render summary grew the
            // previously-DEAD topology — edge-kind counts (DependsOn/Refines/Contradicts), derived
            // channels, max dependency depth, confirmed-derived (depth>=1) node count, and a
            // fixed-width per-node (band, sign, confirmation) identity sample. Re-render axis ONLY
            // (NF-6 split gate); reproduce/constants/draw schema UNCHANGED. Bumped 5 → 6: the per-cell
            // map render grew `influence_owner` (the dominant civ per cell) beside `influence_peak`,
            // so a renderer can colour each civilization's territory by owner. Re-render axis ONLY.
            // Bumped 6 → 7: the global render grew `hydrosphere` (the world's liquid surface-water
            // budget) so the map renders oceans/coastlines — water is a represented world quantity, not a
            // pinned-zero reservoir. Re-render axis ONLY (NF-6 split gate); reproduce/constants/draw same.
            // Bumped 7 → 8: the global render grew `world_era` (the planet's peak developmental stage on the
            // civs-over-ages arc) so the UI can surface the current age. Re-render axis ONLY (NF-6 split
            // gate); reproduce/constants/draw unchanged.
            // Bumped 9 → 10 (TRUTHFUL-MAP): the per-cell map render grew `orography` (surface elevation /
            // mountain ranges, a tectonic-uplift-minus-erosion field Geology-surface now owns), so the web
            // map renders relief from a REAL kernel quantity instead of client noise. Re-render axis ONLY
            // (NF-6 split gate); reproduce/constants/draw unchanged (a NON-conserved diagnostic SoA field).
            // Bumped 8 → 9 (P3-CIV-32): every `Beat` line grew a who/why/when payload — `subject_civ`
            // (the civ the beat concerns, or `NO_SUBJECT_CIV` for planet-scale beats), `tick` (the
            // committed macro-tick at emit), and `cause` (a `CAUSE_*` secondary classifier). The
            // narrator can now say "Civ 3 fell at year 80 to a cohesion fracture" from data the core
            // already computes. Re-render axis ONLY (NF-6 split gate); reproduce/constants/draw unchanged.
            // Bumped 10 → 11 (roadmap #10, ORGANISM-DESCRIPTORS): every per-cell biosphere line grew the
            // focal lineage's gated organism form — `body_plan`, `body_size`, `metabolic_tempo`,
            // `sense_modalities` (16-bit bitset), `mind_type`, and a banded `manipulator` tag — surfacing
            // WHY a civ walks a tech road (its senses ARE the road-determining input). Small enums / a
            // bitset only (anti-omniscience AC-P2-04). Re-render axis ONLY (NF-6 split gate);
            // reproduce/constants/draw unchanged (the descriptors are non-conserved WorldState SoA already).
            // Bumped 11 → 12 (D-136 civ detail): each civ line grew `cohesion` (the continuous scalar),
            // `parent` (breakaway origin or null) and `at_war_with`; the map grew per-cell `nomads`; every
            // `Beat` line grew `object_civ` (the second civ of a pair beat). Re-render axis ONLY.
            feed_schema_version: 12,
            constants_schema_version: Self::CURRENT_SCHEMA_VERSION,

            gate_bands: [
                GateBand {
                    center: 0.25,
                    half_width: 0.05,
                },
                GateBand {
                    center: 0.50,
                    half_width: 0.08,
                },
                GateBand {
                    center: 0.75,
                    half_width: 0.10,
                },
                GateBand {
                    center: 0.90,
                    half_width: 0.04,
                },
            ],
            prior_spread: 1.5,

            lambda: [0.0, 0.10, 0.25, 0.40, 1.20],
            epsilon_depletion: 1.0e-9,
            step_floor: 1.0e-6,
            n_sub: [1, 2, 4, 8, 16],
            hysteresis_widths: [0.01, 0.02, 0.02, 0.015],

            partition_count: 8,
            n_cells_default: 10_242,

            caps: GrowthCaps {
                h_live_hypotheses: 256,
                k_lineage_slots: 64,
                max_nodes: 1024,
                max_edges: 4096,
                max_derived_channels: 128,
                figure_cap: 512,
                n_bins: 32,
                // Science-search caps (M4/P2, D-031). PROVISIONAL (D-006) small bounds.
                max_channels: 64,
                arity_cap: 4,
                candidates_per_step: 32,
                graph_depth_cap: 16,
                // P3 social-layer caps (M5/P3, D-039). PROVISIONAL (D-006) small bounds; the two
                // census constants are P5-calibrated placeholders read symbolically (OQ-3).
                belief_descriptor_width: 16,
                civ_ceiling: 128, // M75-CIV-CEILING (D-100): raised 64 → 128 (value-only, fp moves).
                // M7.6 (D-116 — tech-tree DEPTH): RAISED 32 → 64 to MATCH the const generic
                // `TECH_CAPABILITY_BASIS` (the `caps_match` runtime pin) now that deep-Periodic bits
                // 32-35 realize. VALUE-only (the field is u32 either way — NO canonical_bytes LENGTH
                // change); the constants content-fp MOVES (expected, folded into the D-114/D-116 schema
                // bump). The SIMULATION stays byte-identical for provisional (which never produces a bit
                // ≥ 32), so OD-7 simulation byte-identity holds; only the fingerprint shifts.
                tech_capability_basis: 64,
                myth_inheritance_width: 16,
                k_floor: 2,
                n_foundations: 8,
                // P3-DEEPEN social-layer caps (M5-DEEPEN, D-044/D-045). PROVISIONAL (D-006) small
                // bounds: influence is a coarse `0..=8` intensity band; the collapse-pressure vector
                // ranks 4 kinds; the standing + dogmatism leaky accumulators saturate at 16.
                influence_level_max: 8,
                n_pressures: 4,
                standing_relations_max: 16,
                dogmatism_accumulator_max: 16,
            },

            // M7 emergence-ladder levers (M7-EMERGENCE-PLAN §4, D-074/D-075 — schema bump 5 → 6).
            // PROVISIONAL (D-006): deliberately CONSERVATIVE, distinct, non-zero placeholders so the
            // fingerprint exercises every field; VALUE-frozen (not schema) at T6 (D-075 OD-5). The
            // byte-identity-at-neutral discipline (OD-7) is the engine task's concern.
            emergence: EmergenceLevers {
                // ★ M7-CONSTANTS-FREEZE (D-075 OD-5) RE-RUN — CONVERGED. VALUE-ONLY empirical calibration of
                // the M7 levers; the realized 64-cell census now lands ALL FOUR AC-P5-01 bands + clears the
                // AC-P5-02 Intelligence floor SIMULTANEOUSLY. The earlier NON-CONVERGENCE note (gaps #1 civ-
                // structural / #2 Frozen-Boiled-uncarvable / #3 Microbial-un-dial-downable) is SUPERSEDED —
                // all three were resolved by the mechanisms that landed after that note: D-094 GAP A re-wired
                // the civ surplus proxy off the empty nutrient() reservoir onto the populated gpp (civ FIRES);
                // D-096 luminosity-spread + D-097 bistable-climate-feedback gave the world ensemble real
                // thermal diversity (Frozen/Boiled now carvable from genuinely thermally-extreme lifeless
                // worlds); and abiogenesis_rate became a clean ONSET-RARITY dial for the Microbial fraction
                // (the sustain loop closed by D-085/D-087 carries the few onsetting worlds to final-Microbial,
                // so the ONSET rate sets HOW MANY — no sustain-side extinction lever was needed after all).
                //
                // ★ REALIZED CENSUS at these values (N=64, census grid, measured POST fixes 1-6 +
                //   recalibration + honest post-thermostat bands + chemosynthesis SHIPPED ON at 1.5) vs the
                //   AC-P5-01/02 targets:
                //     Dead      0.250  (target 0.30 ± 0.15  → IN)  — chemo converts some marginal Dead worlds
                //     Frozen    0.281  (target 0.28 ± 0.15  → IN)
                //     Boiled    0.250  (target 0.25 ± 0.15  → IN)
                //     Microbial 0.219  (target 0.18 ± 0.10  → IN)  — up from 0.172 (chemo-off) via geothermal life
                //     Intelligence 2/64 ≈ 0.031  (AC-P5-02 floor ≥ 1/512 → CLEARED, RARE per L1713)
                //   The old Dead-heavy targets (Dead 0.55 / extremes 0.12) were fitted to the pre-fix
                //   census the removed climate thermostat had RIGGED toward temperate-Dead; with the
                //   thermostat gone the honest luminosity spread carries ~half the worlds to Frozen/Boiled,
                //   and chemosynthesis (1.5) lifts the life-bearing fraction on cold/dark worlds.
                //   The dominant dials: luminosity_spread (0.40) + climate_feedback_gain (0.95) carve the
                //   thermal Frozen/Boiled tails; freezing_mean (0.35) / boiling_mean (2.10) edges classify
                //   them WITHOUT mis-catching the temperate-lifeless shoulder (boiling_mean kept > the ~1.76
                //   temperate baseline); abiogenesis_rate (1.2e-6) dials the Microbial-vs-Dead split via onset
                //   rarity; civ_emergence_rate (5e-8) keeps Intelligence rare + the census fast (O(n_civ²)).
                //
                // Genesis (R0): per-cell primordial SEED_SLOT charge — sets the life ceiling. 1.0 so the LIVE
                // biomass after abiogenesis can exceed the sterile↔biospheric gate (gate_bands[0].center =
                // 0.25) and a world that onsets SUSTAINS to final-Microbial; at 1e-3 NO world ever became
                // life-bearing. The onset RARITY (which/how-many worlds onset) is set by abiogenesis_rate.
                genesis_primordial_charge: 1.0,
                // R1 Abiogenesis: M7-CONSTANTS-FREEZE (D-075 OD-5) CONVERGED value 1.2e-6 — the
                // ONSET-RARITY dial. Genesis (1.0) sustains those few worlds that DO onset to the final
                // keyframe (Microbial), so abiogenesis_rate sets HOW MANY worlds onset at all: it dials the
                // sustained-Microbial-final fraction cleanly (measured at the 64-cell census grid, spread
                // 0.40/gain 0.95: rate 1e-6→Micro 0.156, 1.2e-6→0.188, 1.5e-6→0.266, 1e-5→0.375 — a clean
                // rarity dial). 1.2e-6 lands Microbial 0.188 (target 0.18). The leaky-accumulator finite
                // ceiling holds (drain 1e-2 ≫ source — validate() floor), the habitability-margin band
                // centered at the threshold. The onset stays RARE (L1713). Drain UNCHANGED (validate() floor).
                abiogenesis_rate: 1.2e-6,
                abiogenesis_drain: 1.0e-2,
                abiogenesis_band_center: 0.5,
                abiogenesis_band_halfwidth: 0.15,
                // R2 Complexity: ELEVATED source 1e-5 → 1e-3 (drive the complex-focal order parameter so
                // the MindDiffuse rung is reachable); a leaky drain (UNCHANGED — validate() floor), an
                // oxidant co-gate.
                complexity_rate: 1.0e-3,
                complexity_drain: 1.0e-2,
                oxidant_gate_level: 0.3,
                // R3 Focal lineage / slot-split: ELEVATED 1e-5 → 1e-3 (feed the R4 mind gate); an
                // isolation-divergence criterion (UNCHANGED).
                focal_split_rate: 1.0e-3,
                isolation_criterion: 0.6,
                // R4 Mind (per-type — the most-constrained DoF). RE-CALIBRATED for R4-as-sole-onset: the
                // instantaneous incumbent route was removed, so R4 now mints ALL THREE mind types (not just
                // Diffuse), and the old 1e-4 — sized when the incumbent carried Solitary/Hive and R4 only
                // rarely minted Diffuse — over-produced minds (MindDiffuse ~0.375, Intelligence ~0.25 ≫ the
                // rare target). Lowered to 1e-6 so minds stay the EXCEPTION with R4 as the only route while
                // each per-type gate stays reachable (AC-P5-03). NOTE: the R2/R3 complex-focal gate is
                // SATURATED at the shipped rates, so this rate barely moves the census (MindDiffuse ~0.33
                // at both 5e-6 and 1e-6) — Intelligence rarity is actually bound by `civ_emergence_rate`
                // below, not this lever. PROVISIONAL — a census-sweep dial.
                mind_rate_solitary: 1.0e-6,
                mind_rate_hive: 1.0e-6,
                mind_rate_diffuse: 1.0e-6,
                mind_band_center: 0.7,
                // R5 Civilization emergence: M7-CONSTANTS-FREEZE CONVERGED value 1e-6 (the binding
                // Intelligence-floor rate, kept LOW). Post D-094 GAP A the surplus proxy reads the
                // populated `gpp`, so civ FIRES readily on the sustained-Microbial productive tail even at
                // 1e-6 — measured Intelligence 2/64 ≈ 0.031 ≫ the AC-P5-02 floor 1/512 (RARE per L1713). The
                // rate is held LOW deliberately: the civ engine is O(n_civ²), so a higher rate saturates
                // n_civ and blows a census run to ~27 min (L115); at 1e-6 only ~2 civs emerge and the
                // 64-world census stays ~30 s/run. Leaky surplus drain UNCHANGED (validate() floor); a
                // secondary density gate.
                // RE-CALIBRATED down 1e-6 → 2e-7: fix-1 (R4 as sole mind onset) un-suppressed Diffuse, so
                // ~0.33 of worlds now grow a mind (the R2/R3 complex-focal gate is saturated — the R4 rate
                // no longer binds), lifting the civ substrate and Intelligence to ~0.156 ≫ the rare target.
                // Since civ needs a mind AND this rate to fire, lowering it pulls Intelligence back toward
                // rare without touching the coupled R2/R3 gate. PROVISIONAL — a census-sweep dial.
                // RE-CALIBRATED 2e-7 → 5e-8 (D-136 S7): nomads carry mind onto every habitable cell, so ~4×
                // more cells accumulate hazard; at 2e-7 Intelligence rose to ~0.19, over the 0.08 bound.
                civ_emergence_rate: 5.0e-8,
                civ_surplus_accumulator_drain: 1.0e-2,
                civ_density_secondary_threshold: 0.4,
                // Persistence damping (M7E-PERSISTENCE, D-082): RAISED 0.05 → 0.9 (the MAX-ladder value
                // below the ceiling — the boom-bust ring is preserved at all damping < 1.0, L103, so
                // AC-P1-04 holds). This LENGTHENS the alive-window (max ~4 ticks at 0.05 → ~35 at 0.9)
                // but CANNOT carry life to the final keyframe (ceiling #1 above — the untouched senescence
                // mortality still busts the cohort by ~tick 60). NOT 0 — the OD-7 neutral is carried by
                // the with_dims mirror, not here.
                persistence_damping: 0.9,
                // Senescence persistence (M7E-SENESCENCE-LEVER, D-083 Fix A): the SECOND-mortality-term
                // twin of persistence_damping. Carries a production value (same magnitude as
                // persistence_damping, 0.9) so the lever is non-trivial; the real value is the
                // M7-CONSTANTS-FREEZE re-run's job (a solver DoF over the FULL life-axis basis —
                // persistence_damping + senescence_persistence). This damps the UNTOUCHED senescence
                // floor (life.rs:975-976) that caps the alive-window at ~50-60/192 even at
                // persistence_damping → 1.0 (D-083 GAP 1, L106). Senescence does NOT feed the pathogen
                // oscillator ⇒ amplitude-only ⇒ ring un-flattenable at any value < 1 (L103). NOT 0 — the
                // OD-7 neutral is carried by the with_dims mirror, not here.
                senescence_persistence: 0.9,
                // Seed recycle (M7E-SEED-RECYCLE, D-085): a MODEST fraction of this-firing endogenous
                // deaths recycled DEATH->SEED so the recruitable reservoir is no longer a one-shot
                // charge. NOT a damping factor — it attacks the actual binding constraint (SEED
                // exhaustion, the alive-window == seed_empty_at; D-085 root cause) that the D-082/D-083
                // mortality levers could not (they damp the drain, not the recruitment). 0.2 is a
                // modest non-trivial value (> 0 so the lever is exercised); the real value is the
                // M7-CONSTANTS-FREEZE re-run's job (a solver DoF over the life-axis basis). Source =
                // per-firing deaths (NOT cumulative DEATH stock — that over-replenishes + flattens the
                // bust). NOT 0 — the OD-7 neutral is carried by the with_dims mirror, not here.
                seed_recycle_fraction: 0.2,
                // Detrital decomposition (M7E-DETRITAL-LEAK, D-087): a fraction of the STANDING
                // (cumulative) DEATH STOCK recycled DEATH->SEED each firing, remineralizing the
                // sequestered dead pool back into the recruitable reservoir so the population LOOP
                // closes. This attacks the REAL-chain binding constraint (SEED exhaustion with the
                // population locked in the standing DEATH stock; D-087 instrumented diagnosis) that the
                // D-085 per-firing recycle could NOT (it returns only the death flux, not the stock).
                // The provisional value below is set from the REAL 64-cell census sweep (D-086 mandate)
                // to the leak fraction that yields a RARE-tunable Microbial-final (~0.18, NOT
                // all-or-nothing); the canonical value is the M7-CONSTANTS-FREEZE re-run's job (a solver
                // DoF, tuned jointly with abiogenesis_rate). NOT 0 — the OD-7 neutral is carried by the
                // with_dims mirror, not here.
                detritus_decomposition_fraction: 0.03,
                // World-ensemble thermal diversity (M7-WORLD-LUMINOSITY-SPREAD, D-096): the per-world
                // genesis baseline-luminosity spread. M7-CONSTANTS-FREEZE CONVERGED value 0.40 (was the
                // OD-7 neutral 0.0). This is the DRIVER that widens the per-world final-temp distribution so
                // the cold tail (world_lum < CLIMATE_COLD_LUM_THRESHOLD 0.9) and hot tail (> HOT 1.1) exist
                // for the bistable feedback to latch into Frozen/Boiled. 0.40 puts ~12% of worlds in each
                // latching tail (measured Frozen 0.188 / Boiled 0.125 at the 64-cell census grid, paired
                // with gain 0.95 + the lowered freezing/boiling edges below). The draw is TICK-INVARIANT (a
                // persistent stellar baseline — D-096 #1 risk). At the WITH_DIMS neutral 0.0 the Star engine
                // issues NO draw ⇒ OD-7 byte-identity is preserved by that mirror, NOT by this production
                // value (the OD-7 anchor lives in `with_dims`, D-096). VALUE-ONLY freeze (D-075 OD-5).
                luminosity_spread: 0.40,
                // SEEDED SOLVENT-IDENTITY spread (M7-WORLD-SOLVENT): carries the OD-7 NEUTRAL 0.0 in
                // `provisional()` ITSELF (NOT a production value) — like `luminosity_spread` at genesis, the
                // real spread is a census-calibration sweep's job. At 0.0 the solvent is temperature-derived
                // and NO `CLIMATE_WORLD_SOLVENT` draw is issued ⇒ byte-identical to pre-M7-WORLD-SOLVENT.
                solvent_menu_spread: 0.0,
                // CHEMOSYNTHESIS route: SHIPPED ON at the census-calibrated production value 1.5. This is
                // the geothermal, LIGHT-INDEPENDENT energy route (`chemo = 1.5 · heat_flux/(1+heat_flux) ·
                // nutrient`): a dark/cold cell with abundant interior heat_flux + nutrients now bears life
                // where photosynthesis yields ~0. 1.5 is mid-range — above the ~0.5 margin-ramp threshold
                // (below which the sweep saw NO census movement), below the ~2.0 saturation point (2.0 and
                // 3.0 measured identical) — so it is a genuine strength, not a maxed clamp. At N=64 it lifts
                // Microbial 0.172→0.219 and LifeOnset 0.203→0.266 while keeping life rare (Microbial < 0.30)
                // and Intelligence unchanged at 2/64. The OD-7 byte anchor is `with_dims`'s neutral 0.0
                // (which issues no chemo term), NOT this production value.
                chemosynthesis_strength: 1.5,
                // Bistable climate feedbacks (M7-CLIMATE-BISTABILITY, D-097): the feedback gain. M7-
                // CONSTANTS-FREEZE CONVERGED value 0.95 (was the OD-7 neutral 0.0). The AMPLIFIER that pairs
                // with the D-096 luminosity-spread DRIVER: it scales the ice-albedo cold latch + runaway-
                // greenhouse hot latch (climate.rs `bistable_feedback`) hard enough to drive the spread-
                // displaced tails PAST the lethal edges (cold → temp 0 ≪ freezing_mean, hot → temp >
                // boiling_mean) into PERMANENT Frozen/Boiled extremes, while the temperate basin between the
                // world_lum thresholds stays EXACTLY 0 forcing (true bistability — the temperate majority is
                // unaffected at any gain). 0.95 is near the top of the bounded [0,1) DoF for a hard latch.
                // At the WITH_DIMS neutral 0.0 the feedback contributes EXACTLY 0 forcing ⇒ OD-7 byte-
                // identity (preserved by that mirror + by spread==0 dormancy). VALUE-ONLY freeze (D-075 OD-5).
                climate_feedback_gain: 0.95,
                // Civ-emergence surplus proxy re-scale (M7-CIV-SURPLUS-GPP, D-094 GAP A): the GPP-scale
                // maintenance floor + saturation scale the re-wired surplus proxy keys on. UNLIKE the
                // OD-7-anchored levers above these are NOT 0 — they are a THRESHOLD + a SCALE, whose
                // "neutral" is the calibrated value (the OD-7 inert anchor is the `civ_emergence_rate ==
                // 0` early-return, which suppresses the whole hazard REGARDLESS of these). Floor 0.19 sits
                // just under the audited productive-sustained gpp band (p90≈0.205) so only the MOST
                // productive cells clear it (natural rarity, L1713); scale 0.05 makes `s/(s+SCALE)` a
                // healthy ~0.17 on the productive tail. The real values are the M7-CONSTANTS-FREEZE
                // re-run's job (solver DoFs). PROVISIONAL (D-006).
                civ_emergence_maintenance_floor: 0.19,
                civ_emergence_surplus_scale: 0.05,
                // Civ-COLLAPSE resource GPP-scale (M75-CIV-PERSISTENCE, D-101 — A2). GRADUATED to the
                // flourish value `100.0` at M75-RECALIBRATE (D-103). The collapse-side `home_resource`
                // now reads the populated gpp (~0.2) as `gpp·100 ≈ 20`, landing in the survivable
                // `Stable` band (∈ [`DEFICIT_THRESHOLD` 10, `SURPLUS_THRESHOLD` 50)) instead of
                // `Exhausted` ⇒ when the RARE intelligence emerges it now PERSISTS instead of collapsing
                // at founding+2. RARITY UNCHANGED: this is a DOWNSTREAM lever (post-emergence fate), not
                // an emergence-RATE knob — the AC-P5-01 climate/life bands + the AC-P5-02 Intelligence
                // rarity floor are EMPIRICALLY UNCHANGED by this flip (measured: the 64-world census is
                // BYTE-IDENTICAL across the four common-class fractions Dead 0.50 / Frozen 0.19 /
                // Boiled 0.125 / Microbial 0.19 + Intelligence 0.031, M75-RECALIBRATE STEP 2). The
                // `--civ-rich` abundant profile (`ConstantsTable::civ_rich`) keeps this value and adds
                // the abundance knobs (density threshold 0.05 + seams 0.5).
                civ_collapse_resource_gpp_scale: 100.0,
                // Technology RESOURCE-realization floor (M75-TECH-PREREQ, D-101 — the 3rd GAP-A leg).
                // GRADUATED to the flourish value `0.05` at M75-RECALIBRATE (D-103). At the historical
                // hardcoded `1.0` the four sparse `source_balance` arms (~0.05-0.1) never cleared the
                // floor, so a persisting civ realized 0 tools despite 1000+ confirmed-knowledge nodes;
                // at `0.05` the populated arm band crosses, so a persisting civ that ALSO clears the
                // confirmed-knowledge + manipulator legs FLOURISHES through tech ages (tools > 0).
                // EARNED, not authored (0.05 ≠ 0.0, which would pass every cell trivially). RARITY
                // UNCHANGED: downstream of emergence — the AC-P5 census bands are byte-identical with
                // this graduated (measured at M75-RECALIBRATE STEP 2). `civ_rich` keeps this value.
                tech_resource_floor: 0.05,
                // NEUTRAL: multiplier ≡ 1.0 ⇒ Carbon emission byte-identical to the historical fixed 5%.
                tech_emission_scale: 0.0,
                // NEUTRAL: conquest step ≡ 1 ⇒ war/conquest outcome byte-identical to pre-TECH-WAR.
                tech_war_strength: 0.0,
                // NEUTRAL: seed step ≡ 1, trade mult ≡ 1.0 ⇒ territory/trade byte-identical to pre-TECH-EXPAND.
                tech_expansion_lift: 0.0,
                // Civ stochastic-seam strength (M75-STOCHASTIC-SEAMS, D-101 — the OPTIONAL richness
                // lever). NEUTRAL `0.0`: the Civilizations engine does NOT issue the reserved
                // `CIV_TRADE_WAR`/`CIV_COLLAPSE` seam draws, so the trade-vs-war + collapse decisions stay
                // the deterministic cutoff AND the `DrawAddr` stream is unchanged ⇒ the AC-P5 census is
                // BYTE-IDENTICAL to pre-M75-STOCHASTIC-SEAMS. The civ-rich profile
                // (`ConstantsTable::civ_rich`) sets it to 0.5 to activate per-civ variety; the
                // default-vs-opt-in flip is the M75-RECALIBRATE decision (D-101).
                civ_stochastic_seam_strength: 0.0,
                // Genesis geochemical endowment (M7.6, D-111 — the resource-arm origination charge).
                // NEUTRAL `0.0` (the OD-7 byte-identity anchor): the genesis application is guarded
                // behind `res_charge > 0.0`, so at the default NO reservoir arm is touched ⇒ the
                // worlds stay resource-EMPTY exactly as today ⇒ the AC-P5 census is BYTE-IDENTICAL to
                // pre-M7.6 (the realistic goldens untouched). The `civ_rich` profile sets it > 0 so
                // photosynthesis has carbon to fix and Technology's source arms clear the floor (D-111).
                // PARITY (PROFILE-PARITY): the realistic + civ-rich profiles now run the SAME planet
                // physics; only the life/civ EMERGENCE-RATE levers differ. So this depth lever is enabled
                // here too (matching `civ_rich`), trading the OD-7 realistic-golden anchor for parity.
                genesis_resource_charge: 5.0,
                // Milankovitch orbital-forcing amplitude (M7.6, DEPTH-STAR-MILANKOVITCH, D-113). NEUTRAL
                // `0.0` (the OD-7 byte-identity anchor): the Star engine's oscillator contributes EXACTLY 0
                // to per-cell insolation (the amplitude multiplies the whole Milankovitch term, gated
                // behind `amplitude > 0.0`) AND consumes NO new draw ⇒ the AC-P5 census + the realistic
                // goldens are BYTE-IDENTICAL to pre-D-113. The `civ_rich` profile sets it to 0.3 so
                // insolation walks through deterministic glacial-interglacial pacing over deep time.
                // PARITY (PROFILE-PARITY): enabled here too (same physics as civ_rich; only emergence rate differs).
                milankovitch_amplitude: 0.3,
                // Tide-lock cold-trap strength (M7.6, DEPTH-CLIMATE, D-113). NEUTRAL `0.0` (the OD-7
                // byte-identity anchor): the Climate engine's cold-trap gradient is multiplied by 0 ⇒
                // contributes EXACTLY 0 to per-cell temperature (gated behind `tide_lock_strength > 0.0`)
                // AND consumes NO new draw ⇒ the AC-P5 census + the realistic goldens are BYTE-IDENTICAL
                // to pre-D-113. The `civ_rich` profile sets it to 0.4 so a tidally despun world develops a
                // permanent frozen antistellar face (a genuine tide-lock regime, not a flat counter).
                // PARITY (PROFILE-PARITY): enabled here too — so the realistic profile also gets per-world
                // rotation (gated on this lever in WorldState::from_header) + the despun-tail tide-lock.
                tide_lock_strength: 0.4,
                // Felsic-differentiation rate (M7.6, DEPTH-INTERIOR — continental-crust growth). NEUTRAL
                // `0.0` (the OD-7 byte-identity anchor): the Interior engine's felsic flux is
                // `0 · mantle_budget = 0` ⇒ the paired mantle→crust transfer no-ops ⇒ NO silicate moves,
                // the continental-crust stock stays genesis-zero, `continental_area` is bit-identical to
                // `1 - sea_level`, and NO new draw is consumed ⇒ the AC-P5 census + the realistic goldens
                // are BYTE-IDENTICAL to pre-M7.6. The `civ_rich` profile sets it to 0.01 so the crust
                // grows gradually over deep time (a conserved Silicate redistribution, mantle→crust).
                // PARITY (PROFILE-PARITY): enabled here too (same physics as civ_rich; only emergence rate differs).
                differentiation_rate: 0.01,
                // Phase-discrimination primary-window hi edge (M7.6, D-114 — band-1 depth fix). NEUTRAL
                // `8.0` (the OD-7 byte-identity anchor): the primary window is EXACTLY the historical
                // `VISION_WINDOW=(0.1, 8.0)`, so every cross-field relative position + phase-lock verdict
                // is bit-identical to pre-D-114 ⇒ the AC-P5 census + the realistic goldens are
                // BYTE-IDENTICAL. The `civ_rich` profile sets it to 2.0 so a temperate world's insolation
                // and temperature land at matching relative positions and the depth-1 co-periodic confirms.
                phase_primary_window_hi: 8.0,
                // Deep-chain publish flag (M7.6, D-114 — band-2 depth fix, "1A"). NEUTRAL `0.0` (the OD-7
                // byte-identity anchor): ONLY a depth-0 Periodic publishes a derived channel — EXACTLY the
                // pre-D-114 rule ⇒ no extra derived operand is ever reinjected ⇒ the search frontier + every
                // committed arena are bit-identical ⇒ the AC-P5 census + the realistic goldens are
                // BYTE-IDENTICAL. The `civ_rich` profile sets it to 1.0 so depth≥1 Periodic nodes also
                // publish and the dependency chain extends to depth-2 (the band-2 third of the tech tree).
                deep_chain_publish: 0.0,
                // Orbital-distance L/d² insolation strength (#45). NEUTRAL `0.0` (the OD-7 byte-identity
                // anchor): the inverse-square factor is EXACTLY 1.0 ⇒ insolation is bit-identical to
                // pre-#45 ⇒ the AC-P5 census + the realistic goldens are BYTE-IDENTICAL. Like
                // `luminosity_spread`, the production strength is a P5 census-sweep calibration job (the
                // faithful law on the ~5×-spread orbital arm would otherwise push insolation past the
                // habitable band), so it is left NEUTRAL in every shipped profile for now.
                orbital_insolation_strength: 0.0,
                // V1 civ-detail port (D-136): V1 values, ON by default. `civ_years_per_tick` = 10 makes a
                // default 192-tick run ~2000 civ-years, so V1's longest streaks (500 y plateau, 500 y
                // breakaway cooldown = 50 ticks) can fire within a run. S7 calibration (D-136 addendum):
                // war period = one tick (shorter inflates the per-tick casualty rate past the loss cap);
                // 2-year streaks are sub-tick, so 30 y (3 ticks); nomad cap 0.025 because V2 capacity
                // (gpp·30) sits ~100x above realized standing — at 0.5 nomads starve the producers.
                // Breakaway window 10 y (one tick): a founded civ claims the whole census grid within ~3
                // ticks, leaving no border seed, so any longer age/sustain gate eliminates breakaways.
                cohesion_drift_rate: 0.06,
                cohesion_size_penalty_cells: 90.0,
                war_period_years: 10.0,
                war_declare_threshold: 0.25,
                war_end_threshold: 0.15,
                war_loss_max: 0.6,
                war_cell_flip_floor_frac: 0.5,
                alliance_warm_gap: 0.4,
                alliance_cool_gap: 0.6,
                breakaway_cooldown_years: 500.0,
                breakaway_window_years: 10.0,
                breakaway_share: 0.30,
                breakaway_dogmatic_share: 0.50,
                collapse_food_crisis_years: 100.0,
                collapse_plateau_years: 500.0,
                collapse_cultural_lock_years: 250.0,
                collapse_civil_war_years: 75.0,
                collapse_small_territory_years: 30.0,
                collapse_depopulation_years: 30.0,
                civ_years_per_tick: 10.0,
                nomad_cap_fraction: 0.025,
                nomad_dispersal_km: 30.0,
                nomad_found_cap_frac: 0.8,
                nomad_found_neighbour_frac: 0.3,
                nomad_found_min_hops: 4,
                nomad_found_sustain_years: 5.0,
                nomad_absorb_loss: 0.15,
            },

            // M7 census constants (D-069/D-070/D-072, AMENDED by D-075 OD-5). PROVISIONAL (D-006):
            // the D-069/D-070 ratified values; VALUE-frozen at T6. APPENDED at the same schema bump.
            census: CensusConstants {
                census_grid_cells: 64,
                census_corpus_size_smoke: 256,
                census_corpus_size_deep: 4096,
                family_wise_alpha: 0.05,
                // Per-outcome-class two-sided target bands (D-070): Dead, Frozen, Boiled, Microbial.
                class_target_bands: [
                    GateBand {
                        center: 0.55,
                        half_width: 0.15,
                    },
                    GateBand {
                        center: 0.12,
                        half_width: 0.08,
                    },
                    GateBand {
                        center: 0.12,
                        half_width: 0.08,
                    },
                    GateBand {
                        center: 0.18,
                        half_width: 0.10,
                    },
                ],
                // Thermal MEAN thresholds promoted from the T1 module consts (D-072/D-073). M7-CONSTANTS-
                // FREEZE CONVERGED edges (D-075 OD-5): freezing 0.6 → 0.35, boiling 2.2 → 2.10. These are
                // the classifier's lifeless-thermal split edges (classifier/lib.rs `classify_lifeless_thermal`
                // — caller-supplied, NOT read by the kernel, so VALUE-ONLY / OD-7-irrelevant). Tuned with the
                // D-096/D-097 spread+gain so the bistable-latched cold tail (final temp → ~0) clears
                // freezing_mean and the hot tail (latched > boiling_mean) clears boiling_mean, WITHOUT
                // catching the temperate-LIFELESS shoulder: boiling_mean 2.10 stays ABOVE the temperate
                // attractor baseline (~1.76) so a lifeless-temperate world is classified Dead, NOT Boiled
                // (the 2.0/1.7 sub-baseline values mis-flooded Boiled — measured). Realized Frozen 0.188 /
                // Boiled 0.125 at the 64-cell census grid.
                freezing_mean: 0.35,
                boiling_mean: 2.10,
                // Per-named-extreme rarity floor N (≥ 1/N), in the fixed order on `N_RARITY_FLOORS`:
                // Intelligence, Runaway(Boiled), Snowball(Frozen), Tectonic-Mobile/Stagnant/Episodic,
                // Mind-Solitary/Hive/Diffuse, Chemistry-tempo-Slow/Moderate/Fast (D-069/D-070).
                // D-070 ratified floors (PROVISIONAL until T6 value-freeze): Intelligence 1/512;
                // Runaway 1/64; Snowball 1/64; Tectonic Mobile 1/64, Stagnant 1/64, Episodic 1/256;
                // Mind Solitary/Hive/Diffuse 1/512 each; Chemistry Slow/Moderate/Fast 1/256 each.
                rarity_floor_n: [512, 64, 64, 64, 64, 256, 512, 512, 512, 256, 256, 256],
            },
        }
    }

    /// The M7.5 CIV-RICH constants profile (M75-CIV-PERSISTENCE, D-101; rebased at M75-RECALIBRATE, D-103):
    /// the [`provisional`](Self::provisional) table with the ABUNDANCE knobs RAISED so civilizations emerge
    /// at an elevated RATE (the opt-in "abundant" mode for exploration/demos/the continuous sim). Post
    /// M75-RECALIBRATE the FLOURISH-once-emerged levers (`civ_collapse_resource_gpp_scale` 100.0 /
    /// `tech_resource_floor` 0.05) GRADUATED to the shipped `provisional` default (D-103 — verified the
    /// AC-P5 census bands hold), so `civ_rich` no longer re-sets them: it is now distinguished from the
    /// flourishing default ONLY by the emergence-RATE/abundance knobs. This profile MOVES the
    /// `constants_content_fp` relative to the default (it changes lever values) — that is fine, it is an
    /// opt-in table the header records via the `constants_profile` selector so `reproduce` reconstructs it.
    /// Overrides exactly:
    ///
    /// - `civ_emergence_rate`: raised off the binding-rarity neutral (1e-6) to a SMALL `5e-3` (the ≤0.005
    ///   ceiling, L115 — the civ engine is `O(n_civ²)`, so a higher rate saturates `n_civ` and blows a run
    ///   to minutes). Above the neutral the `advance_civ_emergence` early-return opens. THIS is the
    ///   rarity-vs-abundance knob: the SHIPPED default keeps `1e-6` (RARE, the SPEC property); `civ_rich`
    ///   raises it so civs are abundant.
    /// - `civ_density_secondary_threshold` (A1): lowered 0.4 → `0.05`, the realized sustained `LIVE_SLOT`
    ///   standing band (~0.05-0.1/cell). At 0.4 (scaled to the OLD dense biosphere) the density cofactor
    ///   was ≡ 0 ⇒ hazard ≡ 0 ⇒ NO civ emerged at any rate (the multiplicative-zero, D-101 A1). This is an
    ///   abundance gate — kept at 0.4 in the default (rarity), lowered here.
    ///
    /// The GRADUATED-to-default flourish levers (inherited from `provisional`, NOT re-set here):
    /// - `civ_collapse_resource_gpp_scale` = `100.0`: the collapse-side `home_resource` reads the populated
    ///   gpp (~0.2) as `gpp·100 ≈ 20`, landing in the survivable `Stable` band (∈ [`DEFICIT_THRESHOLD` 10,
    ///   `SURPLUS_THRESHOLD` 50)) instead of `Exhausted` ⇒ an emerged civ no longer collapses at founding+2.
    /// - `tech_resource_floor` = `0.05`: the realized
    ///   `source_balance` arm band (~0.05-0.1 on the sparse biosphere). At the historical hardcoded `1.0`
    ///   `source_balance(arm) >= 1.0` was FALSE for every node every tick ⇒ a persisting civ realized **0
    ///   tools** despite 1000+ confirmed knowledge nodes (the resource leg of the three-way coincidence
    ///   UNFED). At `0.05` the populated arm band crosses, so a persisting civ that ALSO clears the
    ///   confirmed-knowledge + manipulator legs realizes tools — EARNED (NOT 0.0, which would pass every
    ///   cell trivially regardless of resource).
    ///
    /// The emergence floor/scale (`civ_emergence_maintenance_floor` 0.19 / `civ_emergence_surplus_scale`
    /// 0.05) are KEPT from `provisional` (they already read the populated gpp post-D-094 GAP A, so the
    /// emergence source OPENS on the productive sustained tail once the rate is raised).
    #[must_use]
    pub fn civ_rich() -> Self {
        let mut table = Self::provisional();
        // ABUNDANCE knobs — the civ_rich distinction post-M75-RECALIBRATE (D-103). The flourish levers
        // (civ_collapse_resource_gpp_scale 100.0 / tech_resource_floor 0.05) GRADUATED to the shipped
        // default in provisional(), so they are now INHERITED here, not re-set — civ_rich differs ONLY
        // by raising the emergence RATE/abundance: a higher civ_emergence_rate + the density threshold.
        table.emergence.civ_emergence_rate = 5.0e-3;
        table.emergence.civ_density_secondary_threshold = 0.05;
        // M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): activate the reserved trade-vs-war /
        // collapse seam draws at a MODERATE 0.5 so borderline civs split trade/war (and collapse timing
        // gains per-civ variety) while clear-cut cohesion/resource bands stay deterministic. Raised off the
        // 0.0 neutral (which issues NO seam draw — byte-identical). SEED-ADDRESSED ⇒ same seed reproduces.
        table.emergence.civ_stochastic_seam_strength = 0.5;
        // M76-CIV-GUARANTEE (D-104 / D-110, AC-CIV-03 "develops") — TERRITORY: emerged civs had ZERO
        // influence (claimed=0 everywhere -> population & tool_count also project 0). Root cause: influence
        // grows ONLY via the surplus-driven SEED (civilizations.rs:2091), which needs resource_status ==
        // Surplus, i.e. home_resource = nutrient + civ_collapse_resource_gpp_scale*gpp >= SURPLUS_THRESHOLD
        // (50.0). In civ_rich nutrient~0 (genesis-zero) and gpp~0.2, so at scale 100 home_resource~20 < 50
        // -> Stable -> NO seed -> influence stays 0 forever. PRINCIPLED FIX (not threshold-fudging): make
        // civs genuinely more resource-PRODUCTIVE so they EARN surplus and claim territory — raise the scale
        // so home_resource clears 50 even at a modest gpp (500*0.2 = 100 >> 50; robust to the gpp boom-bust
        // down to ~0.1 -> 50). The SEED accumulates + transports, so once seeded the civ spreads its
        // footprint. civ_rich-only lever (provisional/Default keep 100.0 -> byte-identical). This same lever
        // also governs collapse resistance, consistent with the flourishing-civ thesis.
        table.emergence.civ_collapse_resource_gpp_scale = 500.0;
        // TECH-CLIMATE — anthropogenic forcing: scale Technology's Carbon (biomass → atm-CO2) back-action
        // by the world's industrialization intensity so advanced civs genuinely warm their planet (tech →
        // CO2 → climate → habitability → Life). At a fully-industrialized breadth the Carbon emission rises
        // up to ~(1 + tech_emission_scale)×; 2.0 keeps the move sub-throughput (0.05·3 = 0.15 < 1, still
        // self-limiting) and modest enough to stay inside the M76 habitability basin. provisional()/Default
        // keep 0.0 (multiplier ≡ 1.0) ⇒ census + OD-7 byte-identical. PROVISIONAL (D-006).
        table.emergence.tech_emission_scale = 2.0;
        // TECH-WAR — guns, germs & steel: let a raider's technological advantage over its victim decide how
        // much territory a war seizes (a dominant attacker overruns more; the weaker attacker is repelled).
        // 1.0 means each capability of advantage adds one annexed influence level (capped at
        // MAX_CONQUEST_STEP). provisional()/Default keep 0.0 (step ≡ 1) ⇒ byte-identical. PROVISIONAL.
        table.emergence.tech_war_strength = 1.0;
        // TECH-EXPAND — territory & trade: let realized capability lift how fast a civ claims ground (the
        // surplus influence-seed step) and how much it trades (the trade fraction). 1.0 means each
        // capability adds one seed level (capped) and ramps trade toward double. provisional()/Default keep
        // 0.0 (seed ≡ 1, mult ≡ 1.0) ⇒ byte-identical. PROVISIONAL.
        table.emergence.tech_expansion_lift = 1.0;
        // M76-ABIOGENESIS-GUARANTEE (D-104 / D-106, AC-CIV-02): "every seed ORIGINATES LIFE." The
        // abiogenesis hazard accumulator has steady-state ceiling `rate*margin/drain`; at the provisional
        // rate 1.2e-6 (drain 1e-2) the ceiling is ~1.2e-4*margin — so tiny that nucleation is RARE (the old
        // census design), and ~2 in 8 habitable worlds never cross within the run. Raise the rate so the
        // ceiling reaches order-1 even for a MARGINAL world (margin~0.3): rate*0.3/1e-2 >= 1 needs
        // rate >= ~0.033; 1e-1 gives a comfortable saturating ceiling so life ALWAYS originates on a
        // habitable cell, deterministically. Self-limited by the conserved primordial reservoir (NF-2 —
        // abiogenesis draws from it, never creates), so over-firing cannot violate conservation. The temp/
        // GPP viability gates (abiogenesis_temp_viability x habitability_margin) still scope WHERE life can
        // nucleate (a sterile/too-hot cell stays margin 0) — we raise only the RATE on viable cells.
        table.emergence.abiogenesis_rate = 1.0e-1;
        // M76-HABITABILITY-GUARANTEE (D-104 / D-106): "any seed -> a UNIQUE habitable world." The
        // bistable climate latch (D-097) AMPLIFIES luminosity-spread deviations into PERMANENT
        // snowball (temp < census.freezing_mean) / runaway (temp > boiling_mean) DEAD-ENDS — but ONLY
        // once a world's per-world `world_lum` leaves the temperate BASIN [COLD=0.9, HOT=1.1]
        // (climate.rs: feedback is EXACTLY 0 for 0.9 ≤ w ≤ 1.1). So we DO NOT disable the physics
        // (no gain=0 flattening — D-106 rejects "accept flatter diversity"): we CONSTRAIN genesis
        // luminosity into that basin and KEEP the latch ON (`climate_feedback_gain` stays at the
        // provisional default 0.95 — real, just dormant). luminosity_spread = 0.10 maps
        // `world_lum ∈ [1−spread, 1+spread) = [0.90, 1.10)`, strictly inside the basin (jitter is
        // half-open [-1, 1) so 1.10 is never reached) ⇒ EVERY world is temperate (latch never fires)
        // yet each world's luminosity VARIES across the window ⇒ a genuinely DIFFERENT, UNIQUE climate
        // per seed. Per D-097's own measurements the attractor floors committed temp ~0.94 at w=0.90
        // and caps ~1.76 at w→1.10 — both well inside the viable band (freezing 0.35 / boiling 2.10)
        // ⇒ NO world ever final-classifies Frozen / Boiled / Dead. LEVER VALUE in the civ_rich table
        // ONLY — provisional()/Default keep luminosity_spread 0.40 + gain 0.95 and stay byte-identical
        // (realistic goldens untouched). NF-1/NF-2 intact (no new draw, no new field). Uniqueness also
        // rides geography (per-cell jitter), orbit/tilt, civ_stochastic_seam_strength, emergence
        // timing + civ trajectory — luminosity is one of several distinctness axes (AC-CIV-04).
        table.emergence.luminosity_spread = 0.10;
        // M7.6 / D-111 — GENESIS RESOURCE ENDOWMENT: worlds spawned resource-EMPTY (every reservoir arm
        // genesis-zero), so photosynthesis (atm-CO2 → biomass) had NO carbon to fix ⇒ CARBON_ARM_BIOMASS
        // stayed EXACTLY 0.0 ⇒ Technology's resource gate (source_balance_via_arms reads
        // CARBON_ARM_BIOMASS / REDOX_ARM_REDUCED_GAS / VOLATILE_ARM_ATMOSPHERE / Phosphorus-nutrient)
        // failed `res >= floor` on ALL confirmed nodes (D-111: res = 0.0000 < floor 0.05 on 8.9M
        // records — the resource is ABSENT, not sparse). Endow the genesis Carbon-atm-CO2 / Volatile-
        // atmosphere / Redox-reduced-gas / Phosphorus-nutrient arms with 100.0 (a generous inventory so
        // atm-CO2 has ample carbon for photosynthesis to build biomass past the floor; the orchestrator
        // tunes against the biomass-arm-vs-floor=0.05 target). civ_rich-ONLY (provisional/Default keep
        // 0.0 → resource-EMPTY → byte-identical). Conservation-correct: genesis DEFINES the conserved
        // total, no paired debit (NF-2 — an initial condition, exactly like genesis_primordial_charge).
        // M7.6 / D-114: the genesis endowment is BIOMASS-direct (organic, non-greenhouse — see
        // state.rs:1858), so raising it does NOT drive the runaway greenhouse that an atm-CO2 endowment
        // did (D-112). RAISED 0.5 → 5.0: measured (civ_tuning_sweep N=4) the biomass-arm at the develop
        // window sits just above the 0.05 tech_resource_floor at 0.5 (tools 4) but clears it comfortably
        // at 5.0 (peak tools 9) while EVERY seed stays Microbial (habitable) + life=1.0 (Dead=0). The
        // resource leg of the tech gate (technology.rs:795 res ≥ floor) is now non-binding on the seeds
        // tested; the remaining tool ceiling is DEPTH (phase_primary_window_hi + deep_chain_publish).
        table.emergence.genesis_resource_charge = 5.0;
        // M7.6 / D-113 — MILANKOVITCH ORBITAL PACEMAKER: the constant-rate `orbital_phase` counter gave
        // per-cell insolation per-firing JITTER but NO deterministic glacial-interglacial PACING (the
        // D-113 STAR depth gap). Activate the Milankovitch oscillator at a MODERATE 0.3 so insolation
        // walks through warm/cold epochs over deep time (eccentricity scales the global forcing amplitude;
        // obliquity scales the polar-vs-equatorial latitudinal distribution). civ_rich-ONLY
        // (provisional/Default keep 0.0 → the oscillator contributes EXACTLY 0 → byte-identical, OD-7).
        // The oscillator advances from committed orbital descriptors via a rational triangle wave (no
        // transcendental, NF-1 — same seed reproduces); the descriptors are NON-conserved (like
        // `orbital_phase`), so conservation is untouched (NF-2). Insolation stays in the existing clamp.
        table.emergence.milankovitch_amplitude = 0.3;
        // M7.6 / D-113 — TIDE-LOCK COLD-TRAP: the Climate engine had a `ClimateMode::TideLocked` variant
        // but NO mechanism ever reached it (classify_mode only forked Snowball/Temperate/Runaway on
        // temperature). Activate the tide-lock cold-trap at a strong 0.4 so a tidally despun world (spin
        // energy braked toward 0, with a tidal companion) develops a permanent COLD-TRAP on its
        // antistellar hemisphere — substellar cells stay warm, antistellar cells latch toward the
        // snowball floor and the world's representative cell tips to TideLocked. civ_rich-ONLY
        // (provisional/Default keep 0.0 → the cold-trap contributes EXACTLY 0 → byte-identical, OD-7).
        // The gradient is a pure deterministic fn of the committed spin energy + the cell index (NO
        // transcendental, NO new draw — NF-1, same seed reproduces); temperature is NON-conserved, so the
        // cold-trap touches no reservoir arm (conservation NF-2 untouched).
        table.emergence.tide_lock_strength = 0.4;
        // M7.6 / DEPTH-INTERIOR — FELSIC DIFFERENTIATION: continental crust was a bare `1 - sea_level`
        // diagnostic with NO felsic flux, NO crustal budget, NO conserved silicate reservoir, so the
        // continents could never GROW over deep time. Activate felsic differentiation at a SMALL 0.01
        // per macro step: the Interior engine moves `0.01 · mantle_silicate_budget` of silicate mass
        // mantle→continental-crust each step (a paired `transfer_arm`, so the conserved Silicate total
        // stays constant — the flux REDISTRIBUTES, it never creates), and `continental_area` reads
        // through the growing crust stock. civ_rich-ONLY (provisional/Default keep 0.0 → the felsic
        // flux is 0 → the crust stays genesis-zero → continental_area bit-identical to `1 - sea_level`
        // → byte-identical, OD-7). The felsic amount is a pure rational fn of the committed mantle
        // budget + this lever (NO transcendental, NO new draw — NF-1, same seed reproduces); the
        // genesis mantle budget is endowed by `genesis_resource_charge` (the silicate source mass).
        table.emergence.differentiation_rate = 0.01;
        // M7.6 / D-114 — TECH-TREE DEPTH (every-world-civ RICH tech, "a bunch of tools"). At charge=5.0
        // tools cap ~9 because confirmed knowledge realizes ONLY at depth-band 0 (measured bands="0--"):
        // band 1 is dark because the cross-field phase-lock NEVER fires (a WINDOW-SCALE mismatch, not a
        // missing relation — insolation~1 lands at relpos 0.11 in VISION_WINDOW=(0.1,8.0) while temp~1
        // lands at 0.50 in THERMO_WINDOW=(0,2) ⇒ gap 0.39 ≫ margin 0.166), and band 2 is dark because
        // only depth-0 nodes publish derived operands. (1) CORRECT the window calibration: set the primary
        // window hi to the civ_rich operating range so insolation's relpos MATCHES temperature's and the
        // lock recognizes the REAL "warm tracks bright" relation, so the depth-1 co-periodic confirms ON
        // MERIT (this does NOT widen PHASE_TRACK_MARGIN — the anti-vacuity discrimination D-035 is
        // preserved; it fixes a miscalibrated window, not the gate). (2) Let depth≥1 Periodic nodes ALSO
        // publish so the chain extends to depth-2 (the band-2 third of the tree). Both civ_rich-ONLY
        // (provisional/Default keep 8.0 / 0.0 → byte-identical, OD-7). NF-1/NF-2 intact (gate windows +
        // publish rule read only OBSERVABLE state; knowledge is non-conserved). See D-114.
        //
        // window-hi VALUE (MEASURED via D-114 phase-debug, not guessed): at charge=5.0 the civ_rich worlds
        // run WARM (the biomass-respiration greenhouse pushes committed temp to ~1.2–1.85, so temp's
        // THERMO_WINDOW relpos `ps = temp/2 ≈ 0.6–0.92`). To phase-LOCK the TYPICAL warm world (temp~1.5 ⇒
        // ps~0.75) the insolation relpos `pa = (insol−0.1)/(hi−0.1)` must match ~0.75 at insol~1.0 ⇒
        // `hi ≈ 1.3` (a window hi of 2.0 only reaches pa~0.46, locking just the coolest ticks). civ_rich
        // mirrors 1.3. NOTE these levers reach the SCIENCE engine through the committed WorldState mirror
        // (`prev.phase_primary_window_hi` / `prev.deep_chain_publish`), NOT the engine's reconstructed
        // provisional table (which is profile-invariant) — see state.rs from_header + science.rs advance.
        table.emergence.phase_primary_window_hi = 1.3;
        table.emergence.deep_chain_publish = 1.0;
        table
    }

    /// Build the constants table for a named [`ConstantsProfile`] (M75-RECALIBRATE, D-103).
    ///
    /// The DEFAULT profile is [`provisional`](Self::provisional) (the shipped, AC-P5-calibrated table —
    /// rare-emergence + flourish-once-emerged); the CIV-RICH profile is [`civ_rich`](Self::civ_rich)
    /// (the opt-in ABUNDANT mode, `--civ-rich`). This is the SINGLE place the run path maps a header-
    /// encoded profile selector back to a table, so `run` and `reproduce` agree by construction: a run
    /// records its profile in the header, and reproduce reconstructs the SAME table from that tag (the
    /// `constants_content_fp` gate is the safety net — a wrong selection mismatches the fingerprint).
    #[must_use]
    pub fn from_profile(profile: ConstantsProfile) -> Self {
        match profile {
            ConstantsProfile::Default => Self::provisional(),
            ConstantsProfile::CivRich => Self::civ_rich(),
            ConstantsProfile::NonEarthSolvents => Self::non_earth_solvents(),
        }
    }

    /// The NON-EARTH-SOLVENT opt-in table: the shipped `provisional()` default plus a seeded per-world
    /// non-water solvent identity (`solvent_menu_spread = 0.4`). Every other value — including the
    /// shipped `chemosynthesis_strength = 1.5` — is inherited, so this is "the default world, but its
    /// liquid solvent is drawn from the 8-solvent menu instead of temperature-derived water". Recorded
    /// via the `constants_profile` header selector so `reproduce` reconstructs it (D-103). The seeded
    /// solvent re-shapes the per-cell habitability + chemo-viability window (measurably less hospitable
    /// than water at the shipped abiogenesis rate — a genuinely different biology, not a relabel).
    #[must_use]
    pub fn non_earth_solvents() -> Self {
        let mut table = Self::provisional();
        table.emergence.solvent_menu_spread = 0.4;
        table
    }

    /// Canonical, deterministic serialization of the run-determining values: every field in
    /// a FIXED order, appended big-endian to a byte buffer. `f64` fields are serialized via
    /// their IEEE-754 bit pattern ([`f64::to_bits`]) so the bytes are an exact, reproducible
    /// function of the value (no formatting, no locale, no rounding). The byte order here is
    /// the contract the fingerprint is taken over — appending or reordering a field is a
    /// schema change and MUST bump `constants_schema_version`.
    ///
    /// `feed_schema_version` is DELIBERATELY NOT serialized here (DECISIONS D-054): it is a
    /// PROJECTION-layer identity axis carried SEPARATELY on the header (`Header::render_key`), distinct
    /// from the run-constants schema, the constants-content fingerprint, and the build fingerprint
    /// (REQUIREMENTS L2628-2630). It never affects kernel arithmetic (the feed is read-only and never
    /// writes back), so folding it into the content fingerprint would spuriously move `reproduce_key`
    /// on a feed-only bump — the exact NF-6 split-gate defect. Only `draw_schema_version` (pins kernel
    /// draws) and `constants_schema_version` (versions the run-determining constant LAYOUT) are
    /// serialized. REMOVING `feed_schema_version` from this buffer at P4 is itself a byte-LAYOUT change
    /// → it bumped `constants_schema_version` 4 → 5 (above).
    #[must_use]
    // The flat field-by-field byte append (one line per scalar `.to_be_bytes()`) crosses the
    // pedantic `too_many_lines` ceiling once the M7 emergence+census fields land; a scoped allow
    // keeps the 1:1 correspondence with `decode_canonical` readable rather than splitting it (L93).
    #[allow(clippy::too_many_lines)]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        // Buffer sized for the current field set; over-allocation is harmless.
        let mut out = Vec::with_capacity(256);

        // Schema versions. `feed_schema_version` is DELIBERATELY EXCLUDED (D-054 — a projection-layer
        // axis carried separately on the header; see the contract doc above). Only the draw-schema
        // and constants-schema versions are run-determining content.
        out.extend_from_slice(&self.draw_schema_version.to_be_bytes());
        out.extend_from_slice(&self.constants_schema_version.to_be_bytes());

        // Calibration table.
        for band in &self.gate_bands {
            out.extend_from_slice(&band.center.to_bits().to_be_bytes());
            out.extend_from_slice(&band.half_width.to_bits().to_be_bytes());
        }
        out.extend_from_slice(&self.prior_spread.to_bits().to_be_bytes());

        // Scheduler / accumulator.
        for l in &self.lambda {
            out.extend_from_slice(&l.to_bits().to_be_bytes());
        }
        out.extend_from_slice(&self.epsilon_depletion.to_bits().to_be_bytes());
        out.extend_from_slice(&self.step_floor.to_bits().to_be_bytes());
        for n in &self.n_sub {
            out.extend_from_slice(&n.to_be_bytes());
        }
        for w in &self.hysteresis_widths {
            out.extend_from_slice(&w.to_bits().to_be_bytes());
        }

        // Reduction / grid.
        out.extend_from_slice(&self.partition_count.to_be_bytes());
        out.extend_from_slice(&self.n_cells_default.to_be_bytes());

        // Bounded-growth caps.
        out.extend_from_slice(&self.caps.h_live_hypotheses.to_be_bytes());
        out.extend_from_slice(&self.caps.k_lineage_slots.to_be_bytes());
        out.extend_from_slice(&self.caps.max_nodes.to_be_bytes());
        out.extend_from_slice(&self.caps.max_edges.to_be_bytes());
        out.extend_from_slice(&self.caps.max_derived_channels.to_be_bytes());
        out.extend_from_slice(&self.caps.figure_cap.to_be_bytes());
        out.extend_from_slice(&self.caps.n_bins.to_be_bytes());
        // Science-search caps (M4/P2, D-031) — APPENDED after `n_bins`, big-endian, in this fixed
        // field order. Existing fields above are NOT reordered (the serialization is FROZEN); this
        // append is the constants-content schema bump (CURRENT_SCHEMA_VERSION 1 → 2).
        out.extend_from_slice(&self.caps.max_channels.to_be_bytes());
        out.extend_from_slice(&self.caps.arity_cap.to_be_bytes());
        out.extend_from_slice(&self.caps.candidates_per_step.to_be_bytes());
        out.extend_from_slice(&self.caps.graph_depth_cap.to_be_bytes());
        // P3 social-layer caps (M5/P3, D-039) — APPENDED after `graph_depth_cap`, big-endian, in this
        // fixed field order. Existing fields above are NOT reordered (the serialization is FROZEN);
        // this append is the constants-content schema bump (CURRENT_SCHEMA_VERSION 2 → 3).
        out.extend_from_slice(&self.caps.belief_descriptor_width.to_be_bytes());
        out.extend_from_slice(&self.caps.civ_ceiling.to_be_bytes());
        out.extend_from_slice(&self.caps.tech_capability_basis.to_be_bytes());
        out.extend_from_slice(&self.caps.myth_inheritance_width.to_be_bytes());
        out.extend_from_slice(&self.caps.k_floor.to_be_bytes());
        out.extend_from_slice(&self.caps.n_foundations.to_be_bytes());
        // P3-DEEPEN social-layer caps (M5-DEEPEN, D-044/D-045) — APPENDED after `n_foundations`,
        // big-endian, in this fixed field order. Existing fields above are NOT reordered (the
        // serialization is FROZEN); this append is the constants-content schema bump (3 → 4).
        out.extend_from_slice(&self.caps.influence_level_max.to_be_bytes());
        out.extend_from_slice(&self.caps.n_pressures.to_be_bytes());
        out.extend_from_slice(&self.caps.standing_relations_max.to_be_bytes());
        out.extend_from_slice(&self.caps.dogmatism_accumulator_max.to_be_bytes());

        // M7 emergence-ladder levers (M7-EMERGENCE-PLAN §4, D-074/D-075) — APPENDED after the caps
        // block, big-endian (f64 via `to_bits`), in this fixed field order. Existing fields above are
        // NOT reordered (the serialization is FROZEN); this append (with the census block below) is
        // the SINGLE M7 constants-content schema bump (CURRENT_SCHEMA_VERSION 5 → 6, D-075 OD-5).
        out.extend_from_slice(
            &self
                .emergence
                .genesis_primordial_charge
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.abiogenesis_rate.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.abiogenesis_drain.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .abiogenesis_band_center
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .abiogenesis_band_halfwidth
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.complexity_rate.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.complexity_drain.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.oxidant_gate_level.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.focal_split_rate.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.isolation_criterion.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.mind_rate_solitary.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.mind_rate_hive.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.mind_rate_diffuse.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.mind_band_center.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.civ_emergence_rate.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .civ_surplus_accumulator_drain
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .civ_density_secondary_threshold
                .to_bits()
                .to_be_bytes(),
        );
        // M7E-PERSISTENCE (D-082): the persistence-damping lever, appended LAST in the emergence block
        // (NEVER reorder — the byte layout is the fingerprint contract, §G).
        out.extend_from_slice(&self.emergence.persistence_damping.to_bits().to_be_bytes());
        // M7E-SENESCENCE-LEVER (D-083 Fix A): the senescence-persistence lever, appended AFTER
        // persistence_damping (the new field is the LAST in the emergence block; NEVER reorder — the
        // byte layout is the fingerprint contract, §G). 568 → 576 (one f64).
        out.extend_from_slice(
            &self
                .emergence
                .senescence_persistence
                .to_bits()
                .to_be_bytes(),
        );
        // M7E-SEED-RECYCLE (D-085): the seed-recycle-fraction lever, appended AFTER
        // senescence_persistence (the new LAST field in the emergence block; NEVER reorder — the byte
        // layout is the fingerprint contract, §G). 576 → 584 (one f64).
        out.extend_from_slice(&self.emergence.seed_recycle_fraction.to_bits().to_be_bytes());
        // M7E-DETRITAL-LEAK (D-087): the detritus-decomposition-fraction lever, appended AFTER
        // seed_recycle_fraction (the new LAST field in the emergence block; NEVER reorder — the byte
        // layout is the fingerprint contract, §G). 584 → 592 (one f64).
        out.extend_from_slice(
            &self
                .emergence
                .detritus_decomposition_fraction
                .to_bits()
                .to_be_bytes(),
        );

        // M7 census constants (D-069/D-070/D-072, AMENDED by D-075 OD-5) — APPENDED after the
        // emergence levers, big-endian, in this fixed field order. Part of the SAME single M7 bump.
        out.extend_from_slice(&self.census.census_grid_cells.to_be_bytes());
        out.extend_from_slice(&self.census.census_corpus_size_smoke.to_be_bytes());
        out.extend_from_slice(&self.census.census_corpus_size_deep.to_be_bytes());
        out.extend_from_slice(&self.census.family_wise_alpha.to_bits().to_be_bytes());
        for band in &self.census.class_target_bands {
            out.extend_from_slice(&band.center.to_bits().to_be_bytes());
            out.extend_from_slice(&band.half_width.to_bits().to_be_bytes());
        }
        out.extend_from_slice(&self.census.freezing_mean.to_bits().to_be_bytes());
        out.extend_from_slice(&self.census.boiling_mean.to_bits().to_be_bytes());
        for n in &self.census.rarity_floor_n {
            out.extend_from_slice(&n.to_be_bytes());
        }

        // M7-WORLD-LUMINOSITY-SPREAD (D-096): the per-world genesis luminosity-spread lever, APPENDED
        // LAST in the canonical bytes (after the census block; NEVER reorder — the byte layout is the
        // fingerprint contract, §G). 592 → 600 (one f64). The constants-content schema bumps 10 → 11.
        out.extend_from_slice(&self.emergence.luminosity_spread.to_bits().to_be_bytes());

        // M7-WORLD-SOLVENT: the seeded solvent-identity spread lever, serialized immediately after
        // `luminosity_spread` (the decode reads it in the same position; NEVER reorder — the byte layout is
        // the fingerprint contract, §G). One f64. The constants-content schema bumps for this new field.
        out.extend_from_slice(&self.emergence.solvent_menu_spread.to_bits().to_be_bytes());

        // CHEMOSYNTHESIS route: the geothermal chemosynthesis strength lever, serialized immediately after
        // `solvent_menu_spread` (the decode reads it in the same position; NEVER reorder — the byte layout
        // is the fingerprint contract, §G). One f64. The constants-content schema bumps for this new field.
        out.extend_from_slice(
            &self
                .emergence
                .chemosynthesis_strength
                .to_bits()
                .to_be_bytes(),
        );

        // M7-CLIMATE-BISTABILITY (D-097): the bistable climate-feedback gain, APPENDED LAST in the
        // canonical bytes (after the luminosity-spread lever; NEVER reorder — the byte layout is the
        // fingerprint contract, §G). 600 → 608 (one f64). The constants-content schema bumps 11 → 12.
        out.extend_from_slice(&self.emergence.climate_feedback_gain.to_bits().to_be_bytes());

        // M7-CIV-SURPLUS-GPP (D-094 GAP A): the civ-emergence GPP-scale maintenance floor + saturation
        // scale (the surplus-proxy re-wire promotion), APPENDED LAST in the canonical bytes (after the
        // climate-feedback gain; NEVER reorder — the byte layout is the fingerprint contract, §G).
        // 608 → 624 (two f64). The constants-content schema bumps 12 → 13. NO draw-schema bump (the
        // re-wire is a committed-state read swap nutrient()->gpp[cell]; no new draw, NF-1).
        out.extend_from_slice(
            &self
                .emergence
                .civ_emergence_maintenance_floor
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .civ_emergence_surplus_scale
                .to_bits()
                .to_be_bytes(),
        );

        // M75-CIV-PERSISTENCE (D-101 — A2): the civ-COLLAPSE resource GPP-scale lever, APPENDED LAST in
        // the canonical bytes (after the civ-emergence surplus scale; NEVER reorder — the byte layout is
        // the fingerprint contract, §G). 624 → 632 (one f64). The constants-content schema bumps 13 →
        // 14. NO draw-schema bump (the re-wire is a committed-state read swap nutrient()+gpp[cell]; no
        // new draw, NF-1). At the neutral 0.0 the appended byte is the same f64 0.0 bits regardless, but
        // the LENGTH grows ⇒ this is the established M7 APPEND pattern (a versioned content-fp move).
        out.extend_from_slice(
            &self
                .emergence
                .civ_collapse_resource_gpp_scale
                .to_bits()
                .to_be_bytes(),
        );

        // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the Technology RESOURCE-realization floor lever,
        // APPENDED LAST in the canonical bytes (after the civ-collapse resource gpp scale; NEVER reorder —
        // the byte layout is the fingerprint contract, §G). 632 → 640 (one f64). The constants-content
        // schema bumps 14 → 15. NO draw-schema bump (the lever is a pure THRESHOLD change on a committed
        // `source_balance` read; no new draw, NF-1). At the neutral 1.0 the appended bytes are the f64 1.0
        // bits, but the LENGTH grows ⇒ this is the established M7 APPEND pattern (a versioned content-fp
        // move).
        out.extend_from_slice(&self.emergence.tech_resource_floor.to_bits().to_be_bytes());

        // M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): the civ stochastic-seam strength
        // lever, APPENDED LAST in the canonical bytes (after the tech resource floor; NEVER reorder — the
        // byte layout is the fingerprint contract, §G). 640 → 648 (one f64). The constants-content schema
        // bumps 15 → 16. NO draw-schema bump (the consumed `CIV_TRADE_WAR`/`CIV_COLLAPSE` tags are
        // PRE-RESERVED at draw-schema v2 — consuming a pre-reserved tag adds no new draw coordinate, NF-1).
        // At the neutral 0.0 the appended bytes are the f64 0.0 bits, but the LENGTH grows ⇒ this is the
        // established M7 APPEND pattern (a versioned content-fp move).
        out.extend_from_slice(
            &self
                .emergence
                .civ_stochastic_seam_strength
                .to_bits()
                .to_be_bytes(),
        );

        // M7.6 (D-111 — the genesis geochemical endowment): the per-world genesis resource charge,
        // APPENDED LAST in the canonical bytes (after the civ stochastic-seam strength; NEVER reorder —
        // the byte layout is the fingerprint contract, §G). 648 → 656 (one f64). The constants-content
        // schema bumps 16 → 17. NO draw-schema bump (the endowment is a pure t=0 genesis CONSTRUCTOR read
        // in `from_header`; no new draw, NF-1). At the neutral 0.0 the appended bytes are the f64 0.0 bits,
        // but the LENGTH grows ⇒ this is the established M7 APPEND pattern (a versioned content-fp move).
        out.extend_from_slice(
            &self
                .emergence
                .genesis_resource_charge
                .to_bits()
                .to_be_bytes(),
        );

        // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): the Milankovitch orbital-forcing
        // amplitude, APPENDED LAST in the canonical bytes (after the genesis resource charge; NEVER reorder
        // — the byte layout is the fingerprint contract, §G). 656 → 664 (one f64). The constants-content
        // schema bumps 17 → 18. NO draw-schema bump (the oscillator advances deterministically from
        // committed orbital descriptors — a pure fn of committed state, NO new draw, NF-1). At the neutral
        // 0.0 the appended bytes are the f64 0.0 bits, but the LENGTH grows ⇒ this is the established M7
        // APPEND pattern (a versioned content-fp move).
        out.extend_from_slice(
            &self
                .emergence
                .milankovitch_amplitude
                .to_bits()
                .to_be_bytes(),
        );

        // M7.6 (DEPTH-CLIMATE, D-113 — the tide-lock cold-trap): the tide-lock cold-trap strength,
        // APPENDED LAST in the canonical bytes (after the Milankovitch amplitude; NEVER reorder — the
        // byte layout is the fingerprint contract, §G). 664 → 672 (one f64). The constants-content schema
        // bumps 18 → 19. NO draw-schema bump (the cold-trap gradient is a pure fn of the committed spin
        // energy + the cell index — NO new draw, NF-1). At the neutral 0.0 the appended bytes are the f64
        // 0.0 bits, but the LENGTH grows ⇒ this is the established M7 APPEND pattern (a versioned
        // content-fp move).
        out.extend_from_slice(&self.emergence.tide_lock_strength.to_bits().to_be_bytes());

        // M7.6 (DEPTH-INTERIOR — felsic differentiation): the felsic-differentiation rate, APPENDED LAST
        // in the canonical bytes (after the tide-lock strength; NEVER reorder — the byte layout is the
        // fingerprint contract, §G). 672 → 680 (one f64). The constants-content schema bumps 19 → 20. NO
        // draw-schema bump (the felsic amount is a pure rational fn of the committed mantle budget + the
        // lever — NO new draw, NF-1). At the neutral 0.0 the appended bytes are the f64 0.0 bits, but the
        // LENGTH grows ⇒ this is the established M7 APPEND pattern (a versioned content-fp move).
        out.extend_from_slice(&self.emergence.differentiation_rate.to_bits().to_be_bytes());

        // M7.6 (D-114 — tech-tree DEPTH): the phase-discrimination primary-window hi edge then the
        // deep-chain publish flag, APPENDED LAST in canonical-byte order (after differentiation_rate;
        // NEVER reorder — the byte layout is the fingerprint contract, §G). 680 → 696 (two f64s). The
        // constants-content schema bumps 20 → 21. NO draw-schema bump (both levers gate gate-window /
        // publish-rule logic over OBSERVABLE state — NO new draw, NF-1). At the neutral 8.0 / 0.0 the
        // appended bytes are those f64 bits, but the LENGTH grows ⇒ the established M7 APPEND pattern.
        out.extend_from_slice(
            &self
                .emergence
                .phase_primary_window_hi
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.deep_chain_publish.to_bits().to_be_bytes());
        // (#45) The orbital-distance insolation-strength lever, APPENDED at the END of the emergence
        // block (FROZEN field-order — existing fields NOT reordered). Extends `canonical_bytes` by 8.
        out.extend_from_slice(
            &self
                .emergence
                .orbital_insolation_strength
                .to_bits()
                .to_be_bytes(),
        );
        // (TECH-CLIMATE) The anthropogenic-emission scale lever, APPENDED at the END of the emergence
        // block (FROZEN field-order — existing fields NOT reordered). Extends `canonical_bytes` by 8;
        // the constants-content schema bump is CURRENT_SCHEMA_VERSION 22 → 23.
        out.extend_from_slice(&self.emergence.tech_emission_scale.to_bits().to_be_bytes());
        // (TECH-WAR) The war-strength gain lever, APPENDED at the END of the emergence block (FROZEN
        // field-order). Extends `canonical_bytes` by 8; the constants-content schema bump is 23 → 24.
        out.extend_from_slice(&self.emergence.tech_war_strength.to_bits().to_be_bytes());
        // (TECH-EXPAND) The expansion-lift lever, APPENDED at the END of the emergence block (FROZEN
        // field-order). Extends `canonical_bytes` by 8; the constants-content schema bump is 24 → 25.
        out.extend_from_slice(&self.emergence.tech_expansion_lift.to_bits().to_be_bytes());

        // V1 civ-detail port (D-136): the civ-detail levers, APPENDED at the END in declaration order
        // (NEVER reorder — §G). 26 × f64 + 1 × u32 = 212 bytes (744 → 956); schema 27 → 28.
        out.extend_from_slice(&self.emergence.cohesion_drift_rate.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .cohesion_size_penalty_cells
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.war_period_years.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.war_declare_threshold.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.war_end_threshold.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.war_loss_max.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .war_cell_flip_floor_frac
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.alliance_warm_gap.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.alliance_cool_gap.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .breakaway_cooldown_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .breakaway_window_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.breakaway_share.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .breakaway_dogmatic_share
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_food_crisis_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_plateau_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_cultural_lock_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_civil_war_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_small_territory_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(
            &self
                .emergence
                .collapse_depopulation_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.civ_years_per_tick.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.nomad_cap_fraction.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.nomad_dispersal_km.to_bits().to_be_bytes());
        out.extend_from_slice(&self.emergence.nomad_found_cap_frac.to_bits().to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .nomad_found_neighbour_frac
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.nomad_found_min_hops.to_be_bytes());
        out.extend_from_slice(
            &self
                .emergence
                .nomad_found_sustain_years
                .to_bits()
                .to_be_bytes(),
        );
        out.extend_from_slice(&self.emergence.nomad_absorb_loss.to_bits().to_be_bytes());

        out
    }

    /// The constants-content fingerprint: a hand-rolled deterministic FNV-1a 64-bit hash
    /// over [`canonical_bytes`](Self::canonical_bytes) (std-only, no external crates —
    /// DECISIONS D-003). This is the `constants_content_fp` the header records (ARCHITECTURE
    /// §3.1). It is a PURE function of the constant values: same values ⇒ same fingerprint,
    /// any changed value ⇒ a different fingerprint with overwhelming probability.
    #[must_use]
    pub fn constants_content_fingerprint(&self) -> u64 {
        fnv1a_64(&self.canonical_bytes())
    }

    /// Construction-time validation of the calibration table (D-077 / D-079, M7-CONSTANTS-FREEZE).
    ///
    /// Forbids a ZERO (or negative) erosion DRAIN on any leaky-accumulator emergence lever. A leaky
    /// hazard accumulator has a finite ceiling `source / drain` (L95) — but a `drain == 0` makes that
    /// ceiling UNBOUNDED (`a0 + r̄·t` grows without limit), so the accumulator eventually crosses ANY
    /// unit draw and the rung fires with certainty by merely waiting (the anti-tautology / rarity
    /// guarantee collapses). The three drains guarded — `abiogenesis_drain` (R1), `complexity_drain`
    /// (R2/R3, also the reused focal drain — D-077) and `civ_surplus_accumulator_drain` (R5 — D-079) —
    /// are the erosion λ of every leaky accumulator in the emergence ladder. This is the construction-
    /// time twin of the feasibility `Band::floor(DRAIN_FLOOR)` constraint (L99): the feasibility floor
    /// grades the committed drain MIRROR on a `from_header` state; this fails FAST on a malformed table
    /// before any world is built. Returns the FIRST violation (NF-7 totality — no panic).
    ///
    /// `persistence_damping` (D-082) and `senescence_persistence` (D-083 Fix A) are NOT drains (a
    /// damping of 0.0 is the valid OD-7 neutral) and are deliberately NOT floored here.
    ///
    /// # Errors
    ///
    /// Returns `Err(message)` naming the offending field if any guarded drain is not strictly positive
    /// (`<= 0.0`, including a non-finite NaN/∞ which fails the `> 0.0` test). `Ok(())` otherwise.
    pub fn validate(&self) -> Result<(), String> {
        let e = &self.emergence;
        for (name, drain) in [
            ("abiogenesis_drain", e.abiogenesis_drain),
            ("complexity_drain", e.complexity_drain),
            (
                "civ_surplus_accumulator_drain",
                e.civ_surplus_accumulator_drain,
            ),
        ] {
            // Strictly positive AND finite (a NaN/∞ drain is equally non-physical — `<= 0.0` alone
            // would let a NaN slip through, so test finiteness explicitly rather than `!(drain > 0.0)`
            // which clippy::neg_cmp_op_on_partial_ord flags).
            if !drain.is_finite() || drain <= 0.0 {
                return Err(format!(
                    "emergence.{name} must be a strictly-positive finite value (a zero/negative/\
                     non-finite erosion drain unbounds the leaky-accumulator ceiling — D-077/D-079); \
                     got {drain}"
                ));
            }
        }
        Ok(())
    }
}

impl Default for ConstantsTable {
    /// The provisional P0 table (DECISIONS D-006).
    fn default() -> Self {
        Self::provisional()
    }
}

/// Hand-rolled FNV-1a 64-bit hash over a byte slice (std-only, deterministic — D-003).
///
/// FNV-1a: start from the offset basis; for each byte, XOR it in then multiply by the FNV
/// prime (wrapping). Pure function of the input bytes.
#[must_use]
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_empty_is_offset_basis() {
        // FNV-1a of the empty input is the offset basis by definition.
        assert_eq!(fnv1a_64(&[]), FNV_OFFSET_BASIS);
    }

    // --- D-077/D-079 zero-drain validate() guard (M7-CONSTANTS-FREEZE) -------------------------

    #[test]
    fn provisional_validates_ok() {
        // The calibrated provisional table has strictly-positive erosion drains ⇒ Ok.
        assert!(ConstantsTable::provisional().validate().is_ok());
    }

    #[test]
    fn zeroed_drain_is_rejected() {
        // Each of the three guarded drains, zeroed in isolation, must be rejected (D-077/D-079) — a
        // zero drain unbounds the leaky-accumulator ceiling.
        for mutate in [
            (|c: &mut ConstantsTable| c.emergence.abiogenesis_drain = 0.0)
                as fn(&mut ConstantsTable),
            |c: &mut ConstantsTable| c.emergence.complexity_drain = 0.0,
            |c: &mut ConstantsTable| c.emergence.civ_surplus_accumulator_drain = 0.0,
        ] {
            let mut t = ConstantsTable::provisional();
            mutate(&mut t);
            assert!(
                t.validate().is_err(),
                "a zeroed erosion drain must be rejected by validate()"
            );
        }
    }

    #[test]
    fn negative_drain_is_rejected() {
        // A negative drain is also non-physical (and equally unbounding) — rejected.
        let mut t = ConstantsTable::provisional();
        t.emergence.complexity_drain = -1.0e-3;
        assert!(t.validate().is_err());
    }

    #[test]
    fn non_finite_drain_is_rejected() {
        // A NaN / ∞ drain is non-physical and equally unbounding — rejected (the finiteness branch).
        for bad in [f64::NAN, f64::INFINITY] {
            let mut t = ConstantsTable::provisional();
            t.emergence.abiogenesis_drain = bad;
            assert!(
                t.validate().is_err(),
                "non-finite drain {bad} must be rejected"
            );
        }
    }

    #[test]
    fn validate_does_not_floor_persistence_damping() {
        // persistence_damping is NOT a drain (a 0.0 damping is the valid OD-7 neutral, D-082) — a table
        // with damping 0.0 (and positive drains) still validates Ok.
        let mut t = ConstantsTable::provisional();
        t.emergence.persistence_damping = 0.0;
        assert!(t.validate().is_ok());
    }

    #[test]
    fn validate_does_not_floor_senescence_persistence() {
        // senescence_persistence is NOT a drain (a 0.0 damping is the valid OD-7 neutral, D-083 Fix A) —
        // the SECOND-mortality-term twin of persistence_damping; a table with it 0.0 (and positive
        // drains) still validates Ok.
        let mut t = ConstantsTable::provisional();
        t.emergence.senescence_persistence = 0.0;
        assert!(t.validate().is_ok());
    }

    #[test]
    fn validate_does_not_floor_seed_recycle_fraction() {
        // seed_recycle_fraction is NOT a drain (a 0.0 recycle is the valid OD-7 neutral, D-085) — it is a
        // RECRUITMENT-side lever (replenishes the SEED reservoir), the inverse of the mortality damping
        // levers; a table with it 0.0 (and positive drains) still validates Ok.
        let mut t = ConstantsTable::provisional();
        t.emergence.seed_recycle_fraction = 0.0;
        assert!(t.validate().is_ok());
    }

    #[test]
    fn fnv1a_known_vector() {
        // Canonical FNV-1a/64 test vector: hash of ASCII "a" == 0xaf63dc4c8601ec8c.
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn fnv1a_is_deterministic_and_order_sensitive() {
        assert_eq!(fnv1a_64(b"abc"), fnv1a_64(b"abc"));
        assert_ne!(fnv1a_64(b"abc"), fnv1a_64(b"cba"));
    }

    #[test]
    fn provisional_and_default_agree() {
        assert_eq!(ConstantsTable::provisional(), ConstantsTable::default());
    }

    #[test]
    fn schema_version_is_current() {
        let c = ConstantsTable::provisional();
        assert_eq!(
            c.constants_schema_version,
            ConstantsTable::CURRENT_SCHEMA_VERSION
        );
    }

    #[test]
    fn fingerprint_is_deterministic_same_values_same_hash() {
        let a = ConstantsTable::provisional();
        let b = ConstantsTable::provisional();
        assert_eq!(
            a.constants_content_fingerprint(),
            b.constants_content_fingerprint()
        );
    }

    #[test]
    fn fingerprint_changes_when_a_float_value_changes() {
        let base = ConstantsTable::provisional();
        let mut changed = base;
        changed.epsilon_depletion *= 2.0;
        assert_ne!(
            base.constants_content_fingerprint(),
            changed.constants_content_fingerprint()
        );
    }

    #[test]
    fn fingerprint_changes_when_an_integer_cap_changes() {
        let base = ConstantsTable::provisional();
        let mut changed = base;
        changed.caps.max_edges += 1;
        assert_ne!(
            base.constants_content_fingerprint(),
            changed.constants_content_fingerprint()
        );
    }

    #[test]
    fn fingerprint_changes_when_a_science_search_cap_changes() {
        // M4/P2 (D-031): each appended science-search cap perturbs the fingerprint independently,
        // proving it is serialized as its own field in the canonical bytes.
        let base = ConstantsTable::provisional();
        for mutate in [
            |c: &mut ConstantsTable| c.caps.max_channels += 1,
            |c: &mut ConstantsTable| c.caps.arity_cap += 1,
            |c: &mut ConstantsTable| c.caps.candidates_per_step += 1,
            |c: &mut ConstantsTable| c.caps.graph_depth_cap += 1,
        ] {
            let mut changed = base;
            mutate(&mut changed);
            assert_ne!(
                base.constants_content_fingerprint(),
                changed.constants_content_fingerprint()
            );
        }
    }

    #[test]
    fn fingerprint_changes_when_a_p3_social_cap_changes() {
        // M5/P3 (D-039): each appended P3 social-layer cap (incl. the two SYMBOLIC census constants)
        // perturbs the fingerprint independently, proving it is serialized as its own field in the
        // canonical bytes (the reproduce axis moves — NF-6 / §I).
        let base = ConstantsTable::provisional();
        for mutate in [
            |c: &mut ConstantsTable| c.caps.belief_descriptor_width += 1,
            |c: &mut ConstantsTable| c.caps.civ_ceiling += 1,
            |c: &mut ConstantsTable| c.caps.tech_capability_basis += 1,
            |c: &mut ConstantsTable| c.caps.myth_inheritance_width += 1,
            |c: &mut ConstantsTable| c.caps.k_floor += 1,
            |c: &mut ConstantsTable| c.caps.n_foundations += 1,
        ] {
            let mut changed = base;
            mutate(&mut changed);
            assert_ne!(
                base.constants_content_fingerprint(),
                changed.constants_content_fingerprint()
            );
        }
    }

    #[test]
    fn fingerprint_changes_when_a_p3_deepen_cap_changes() {
        // M5-DEEPEN Wave 0 (D-044/D-045): each appended P3-deepening cap (influence ceiling, the
        // collapse-pressure vector width, and the standing + dogmatism leaky-accumulator ceilings)
        // perturbs the fingerprint independently, proving it is serialized as its own field in the
        // canonical bytes (the reproduce axis moves — NF-6 / §I; no new Invariant / arm — D-044).
        let base = ConstantsTable::provisional();
        for mutate in [
            |c: &mut ConstantsTable| c.caps.influence_level_max += 1,
            |c: &mut ConstantsTable| c.caps.n_pressures += 1,
            |c: &mut ConstantsTable| c.caps.standing_relations_max += 1,
            |c: &mut ConstantsTable| c.caps.dogmatism_accumulator_max += 1,
        ] {
            let mut changed = base;
            mutate(&mut changed);
            assert_ne!(
                base.constants_content_fingerprint(),
                changed.constants_content_fingerprint()
            );
        }
    }

    #[test]
    fn fingerprint_changes_when_an_emergence_lever_changes() {
        // M7 (M7E-SCHEMA, D-074/D-075): each appended emergence-ladder lever perturbs the fingerprint
        // independently, proving it is serialized as its own field in the canonical bytes (the
        // reproduce axis moves — NF-6 / §I).
        let base = ConstantsTable::provisional();
        for mutate in [
            |c: &mut ConstantsTable| c.emergence.genesis_primordial_charge *= 2.0,
            // V1 civ-detail port (D-136): each civ-detail lever is its own serialized field.
            |c: &mut ConstantsTable| c.emergence.cohesion_drift_rate += 0.01,
            |c: &mut ConstantsTable| c.emergence.cohesion_size_penalty_cells += 0.01,
            |c: &mut ConstantsTable| c.emergence.war_period_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.war_declare_threshold += 0.01,
            |c: &mut ConstantsTable| c.emergence.war_end_threshold += 0.01,
            |c: &mut ConstantsTable| c.emergence.war_loss_max += 0.01,
            |c: &mut ConstantsTable| c.emergence.war_cell_flip_floor_frac += 0.01,
            |c: &mut ConstantsTable| c.emergence.alliance_warm_gap += 0.01,
            |c: &mut ConstantsTable| c.emergence.alliance_cool_gap += 0.01,
            |c: &mut ConstantsTable| c.emergence.breakaway_cooldown_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.breakaway_window_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.breakaway_share += 0.01,
            |c: &mut ConstantsTable| c.emergence.breakaway_dogmatic_share += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_food_crisis_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_plateau_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_cultural_lock_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_civil_war_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_small_territory_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.collapse_depopulation_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.civ_years_per_tick += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_cap_fraction += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_dispersal_km += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_found_cap_frac += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_found_neighbour_frac += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_found_min_hops += 1,
            |c: &mut ConstantsTable| c.emergence.nomad_found_sustain_years += 0.01,
            |c: &mut ConstantsTable| c.emergence.nomad_absorb_loss += 0.01,
            |c: &mut ConstantsTable| c.emergence.abiogenesis_rate *= 2.0,
            |c: &mut ConstantsTable| c.emergence.abiogenesis_drain *= 2.0,
            |c: &mut ConstantsTable| c.emergence.abiogenesis_band_center += 0.01,
            |c: &mut ConstantsTable| c.emergence.abiogenesis_band_halfwidth += 0.01,
            |c: &mut ConstantsTable| c.emergence.complexity_rate *= 2.0,
            |c: &mut ConstantsTable| c.emergence.complexity_drain *= 2.0,
            |c: &mut ConstantsTable| c.emergence.oxidant_gate_level += 0.01,
            |c: &mut ConstantsTable| c.emergence.focal_split_rate *= 2.0,
            |c: &mut ConstantsTable| c.emergence.isolation_criterion += 0.01,
            |c: &mut ConstantsTable| c.emergence.mind_rate_solitary *= 2.0,
            |c: &mut ConstantsTable| c.emergence.mind_rate_hive *= 2.0,
            |c: &mut ConstantsTable| c.emergence.mind_rate_diffuse *= 2.0,
            |c: &mut ConstantsTable| c.emergence.mind_band_center += 0.01,
            |c: &mut ConstantsTable| c.emergence.civ_emergence_rate *= 2.0,
            |c: &mut ConstantsTable| c.emergence.civ_surplus_accumulator_drain *= 2.0,
            |c: &mut ConstantsTable| c.emergence.civ_density_secondary_threshold += 0.01,
            // M7E-PERSISTENCE (D-082): the new persistence-damping lever perturbs the fingerprint
            // independently (its own appended field in the canonical bytes — the reproduce axis moves,
            // EXPECTED for a new lever, NF-6).
            |c: &mut ConstantsTable| c.emergence.persistence_damping += 0.01,
            // M7E-SENESCENCE-LEVER (D-083 Fix A): the senescence-persistence lever (the SECOND
            // mortality-term twin) perturbs the fingerprint independently (its own appended field).
            |c: &mut ConstantsTable| c.emergence.senescence_persistence += 0.01,
            // M7E-SEED-RECYCLE (D-085): the seed-recycle-fraction lever (the recruitment-side
            // DEATH->SEED recycle) perturbs the fingerprint independently (its own appended field).
            |c: &mut ConstantsTable| c.emergence.seed_recycle_fraction += 0.01,
            // M7E-DETRITAL-LEAK (D-087): the detritus-decomposition-fraction lever (the standing-DEATH-
            // stock detrital leak) perturbs the fingerprint independently (its own appended field).
            |c: &mut ConstantsTable| c.emergence.detritus_decomposition_fraction += 0.01,
            // M7.6 (D-111): the genesis resource-charge lever perturbs the fingerprint independently
            // (its own appended field, the LAST emergence f64 in the canonical bytes). `+= 0.01` (NOT
            // `*= 2.0`) because the provisional default is 0.0 (the OD-7 neutral) — a multiply would
            // stay 0.0 and not move the fingerprint.
            |c: &mut ConstantsTable| c.emergence.genesis_resource_charge += 0.01,
            // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113): the Milankovitch orbital-forcing amplitude lever
            // perturbs the fingerprint independently (its own appended field, the LAST emergence f64 in
            // the canonical bytes). `+= 0.01` (NOT `*= 2.0`) because the provisional default is 0.0 (the
            // OD-7 neutral) — a multiply would stay 0.0 and not move the fingerprint.
            |c: &mut ConstantsTable| c.emergence.milankovitch_amplitude += 0.01,
            // M7.6 (DEPTH-CLIMATE, D-113): the tide-lock cold-trap strength lever perturbs the fingerprint
            // independently (its own appended field, the LAST emergence f64 in the canonical bytes).
            // `+= 0.01` (NOT `*= 2.0`) because the provisional default is 0.0 (the OD-7 neutral) — a
            // multiply would stay 0.0 and not move the fingerprint.
            |c: &mut ConstantsTable| c.emergence.tide_lock_strength += 0.01,
            // M7.6 (DEPTH-INTERIOR — felsic differentiation): the felsic-differentiation rate lever
            // perturbs the fingerprint independently (its own appended field, the LAST emergence f64 in
            // the canonical bytes). `+= 0.01` (NOT `*= 2.0`) because the provisional default is 0.0 (the
            // OD-7 neutral) — a multiply would stay 0.0 and not move the fingerprint.
            |c: &mut ConstantsTable| c.emergence.differentiation_rate += 0.01,
            // M7.6 (D-114 — tech-tree DEPTH): the phase-discrimination primary-window hi edge perturbs the
            // fingerprint independently (its own appended f64). `+= 0.01` moves it off the provisional 8.0.
            |c: &mut ConstantsTable| c.emergence.phase_primary_window_hi += 0.01,
            // M7.6 (D-114 — tech-tree DEPTH): the deep-chain publish flag perturbs the fingerprint
            // independently (its own appended f64). `+= 0.01` moves it off the provisional 0.0 (the OD-7
            // neutral) — a multiply would stay 0.0 and not move the fingerprint.
            |c: &mut ConstantsTable| c.emergence.deep_chain_publish += 0.01,
        ] {
            let mut changed = base;
            mutate(&mut changed);
            assert_ne!(
                base.constants_content_fingerprint(),
                changed.constants_content_fingerprint()
            );
        }
    }

    #[test]
    fn fingerprint_changes_when_a_census_constant_changes() {
        // M7 (M7E-SCHEMA, D-069/D-070/D-075): each appended census constant (grid / corpus sizes / α /
        // per-class target band / thermal threshold / per-extreme rarity floor) perturbs the
        // fingerprint independently, proving it is serialized as its own field in the canonical bytes.
        let base = ConstantsTable::provisional();
        for mutate in [
            (|c: &mut ConstantsTable| c.census.census_grid_cells += 1) as fn(&mut ConstantsTable),
            |c: &mut ConstantsTable| c.census.census_corpus_size_smoke += 1,
            |c: &mut ConstantsTable| c.census.census_corpus_size_deep += 1,
            |c: &mut ConstantsTable| c.census.family_wise_alpha += 0.01,
            |c: &mut ConstantsTable| c.census.class_target_bands[0].center += 0.01,
            |c: &mut ConstantsTable| c.census.class_target_bands[3].half_width += 0.01,
            |c: &mut ConstantsTable| c.census.freezing_mean += 0.01,
            |c: &mut ConstantsTable| c.census.boiling_mean += 0.01,
            |c: &mut ConstantsTable| c.census.rarity_floor_n[0] += 1,
            |c: &mut ConstantsTable| c.census.rarity_floor_n[N_RARITY_FLOORS - 1] += 1,
        ] {
            let mut changed = base;
            mutate(&mut changed);
            assert_ne!(
                base.constants_content_fingerprint(),
                changed.constants_content_fingerprint()
            );
        }
    }

    #[test]
    fn draw_schema_version_is_v4_at_m7_world_solvent() {
        // M7 (M7E-SCHEMA, D-074/D-075, LEARNINGS L04): the draw-schema bumped 1 → 2 for the new
        // seed-addressed emergence hazard draws + the repurposed `LIFE_ABIOGENESIS` draw. Bumped 2 → 3 at
        // M7-WORLD-LUMINOSITY-SPREAD (D-096): the Star engine adds a NEW per-world draw purpose
        // STAR_WORLD_LUMINOSITY (the tick-invariant baseline-luminosity factor). Bumped 3 → 4 at
        // M7-WORLD-SOLVENT: the Climate engine adds a NEW per-world draw purpose CLIMATE_WORLD_SOLVENT (the
        // tick-invariant solvent-identity index). A new draw purpose is a VERSIONED schema change (L04 — it
        // must NOT silently reorder existing draws).
        assert_eq!(ConstantsTable::provisional().draw_schema_version, 4);
    }

    #[test]
    fn schema_version_is_v15_at_m75_tech_prereq() {
        // The constants-content schema is at v12 after M7-CLIMATE-BISTABILITY (D-097) APPENDED the
        // `climate_feedback_gain` emergence lever to `canonical_bytes` (a new field = a new layout), atop
        // v11 = M7-WORLD-LUMINOSITY-SPREAD (D-096) `luminosity_spread`. Prior milestones: v10 =
        // M7E-DETRITAL-LEAK `detritus_decomposition_fraction` (D-087); v9 =
        // M7E-SEED-RECYCLE `seed_recycle_fraction` (D-085); v8 = M7E-SENESCENCE-LEVER
        // `senescence_persistence` (D-083 Fix A); v7 = M7E-PERSISTENCE `persistence_damping` (D-082);
        // v6 = M7 emergence+census append (D-074/D-075 OD-5); v5 = M6/P4 REMOVAL of `feed_schema_version`
        // (D-054). UNLIKE the D-096 append, the D-097 gain append does NOT bump draw_schema_version (the
        // feedback is a pure deterministic fn of the committed temperature — NO new draw, NF-1); the
        // draw schema stays at v3 (the STAR_WORLD_LUMINOSITY purpose D-096 added). feed_schema_version
        // UNCHANGED.
        // v13 = M7-CIV-SURPLUS-GPP (D-094 GAP A): the civ-emergence GPP-scale maintenance floor +
        // surplus scale appended to `canonical_bytes` (two new f64 fields = a new layout), atop v12 =
        // M7-CLIMATE-BISTABILITY (D-097) `climate_feedback_gain`.
        // v14 = M75-CIV-PERSISTENCE (D-101 — A2): the civ-COLLAPSE resource GPP-scale lever
        // (`civ_collapse_resource_gpp_scale`) appended to `canonical_bytes` (one new f64 field = a new
        // layout), atop v13.
        // v15 = M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the Technology RESOURCE-realization floor
        // lever (`tech_resource_floor`) appended to `canonical_bytes` (one new f64 field = a new layout),
        // atop v14.
        // v16 = M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): the civ stochastic-seam
        // strength lever (`civ_stochastic_seam_strength`) appended to `canonical_bytes` (one new f64 field
        // = a new layout), atop v15.
        // v17 = M7.6 (D-111 — the genesis geochemical endowment): the per-world genesis resource-charge
        // lever (`genesis_resource_charge`) appended to `canonical_bytes` (one new f64 field = a new
        // layout), atop v16. NO draw bump (a pure t=0 genesis CONSTRUCTOR read in `from_header`, NF-1).
        // v18 = M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): the Milankovitch orbital-
        // forcing amplitude lever (`milankovitch_amplitude`) appended to `canonical_bytes` (one new f64
        // field = a new layout), atop v17. NO draw bump (the oscillator advances deterministically from
        // committed orbital descriptors — a pure fn of committed state, NF-1).
        // v20 = M7.6 (DEPTH-INTERIOR — felsic differentiation): the felsic-differentiation rate lever
        // (`differentiation_rate`) appended to `canonical_bytes` (one new f64 field = a new layout), atop
        // v19. NO draw bump (the felsic amount is a pure rational fn of the committed mantle budget + the
        // lever — NO new draw, NF-1).
        // v23 = TECH-CLIMATE (the industrialization → climate coupling): the anthropogenic-emission scale
        // lever (`tech_emission_scale`) appended to `canonical_bytes` (one new f64 field = a new layout),
        // atop v22. NO draw bump (the emission multiplier is a pure rational fn of the committed capability
        // bitset + the lever, NF-1); NO feed bump (the lever changes no projection payload).
        // v24 = TECH-WAR (the guns-germs-&-steel coupling): the war-strength gain lever (`tech_war_strength`)
        // appended to `canonical_bytes` (one new f64 field = a new layout), atop v23. NO draw bump (the
        // conquest step is a pure integer/floor fn of the committed capability bitsets + the lever, NF-1);
        // NO feed bump.
        // v25 = TECH-EXPAND (the territory-&-trade coupling): the expansion-lift lever (`tech_expansion_lift`)
        // appended to `canonical_bytes` (one new f64 field = a new layout), atop v24. NO draw bump (the seed
        // step + trade multiplier are pure integer/floor + rational fns of the committed capability bitsets,
        // NF-1); NO feed bump.
        // v26 = M7-WORLD-SOLVENT (the seeded solvent-identity primitive): the `solvent_menu_spread` lever
        // serialized into `canonical_bytes` (one new f64 field = a new layout), atop v25. This DOES bump
        // draw_schema_version (3 → 4): the Climate engine adds a NEW seed-addressed per-world draw purpose
        // CLIMATE_WORLD_SOLVENT (gated behind the lever). NO feed bump.
        // v27 = CHEMOSYNTHESIS (the geothermal chemosynthesis route): the `chemosynthesis_strength` lever
        // serialized into `canonical_bytes` (one new f64 field = a new layout), atop v26. This does NOT bump
        // draw_schema_version (stays 4): the chemo route reads the committed per-cell `heat_flux` — a pure
        // deterministic fn, NO new draw purpose (NF-1). NO feed bump.
        // v28 = V1 civ-detail port (D-136): 27 civ-detail levers appended to `canonical_bytes`, atop v27.
        // NO draw bump (all deterministic, NF-1). NO feed bump.
        assert_eq!(ConstantsTable::CURRENT_SCHEMA_VERSION, 28);
        // The CONTENT layout moved (the new lever); the draw axis is UNCHANGED (no new draw purpose — the
        // chemo route reads committed `heat_flux`) and the feed axis is untouched (NF-6 split gate — the new
        // lever changes no projection payload).
        assert_eq!(ConstantsTable::provisional().draw_schema_version, 4);
    }

    #[test]
    fn fingerprint_changes_when_a_nested_band_value_changes() {
        let base = ConstantsTable::provisional();
        let mut changed = base;
        changed.gate_bands[2].half_width += 1.0e-3;
        assert_ne!(
            base.constants_content_fingerprint(),
            changed.constants_content_fingerprint()
        );
    }

    #[test]
    fn fingerprint_changes_when_an_n_sub_count_changes() {
        let base = ConstantsTable::provisional();
        let mut changed = base;
        changed.n_sub[N_EPOCHS - 1] += 1;
        assert_ne!(
            base.constants_content_fingerprint(),
            changed.constants_content_fingerprint()
        );
    }

    #[test]
    fn schema_versions_are_distinct_axes() {
        // The content fingerprint folds the DRAW-schema and CONSTANTS-schema versions ONLY (D-054).
        // Bumping each of those two axes independently changes the fingerprint, proving they are
        // serialized as distinct fields (NF-6 split gate). The FEED-schema version is DELIBERATELY
        // NOT folded into the fingerprint (D-054 — it is a projection-layer axis carried separately
        // on the header); a feed bump must NOT move the content fingerprint (asserted below + in
        // `feed_schema_version_is_not_in_the_content_fingerprint`).
        let base = ConstantsTable::provisional();

        let mut draw = base;
        draw.draw_schema_version += 1;
        let mut sch = base;
        sch.constants_schema_version += 1;

        let fp_base = base.constants_content_fingerprint();
        let fp_draw = draw.constants_content_fingerprint();
        let fp_sch = sch.constants_content_fingerprint();

        assert_ne!(fp_base, fp_draw);
        assert_ne!(fp_base, fp_sch);
        // The two perturbations land at different field offsets, so they differ too.
        assert_ne!(fp_draw, fp_sch);
    }

    #[test]
    fn feed_schema_version_is_not_in_the_content_fingerprint() {
        // D-054: `feed_schema_version` is a PROJECTION-layer axis (REQUIREMENTS L2628-2630) and is
        // DELIBERATELY excluded from `canonical_bytes` — so a feed-only bump leaves the content
        // fingerprint (and therefore `reproduce_key`) UNCHANGED. This is the constants-crate half of
        // AC-D054-01..03 (the header-level halves live in `ages-world` header.rs).
        let base = ConstantsTable::provisional();
        let mut feed = base;
        feed.feed_schema_version = feed.feed_schema_version.wrapping_add(1);
        assert_eq!(
            base.constants_content_fingerprint(),
            feed.constants_content_fingerprint(),
            "a feed-only bump MUST NOT move the constants-content fingerprint (D-054)"
        );
        // The canonical bytes are byte-IDENTICAL across the feed bump (it is not serialized at all).
        assert_eq!(base.canonical_bytes(), feed.canonical_bytes());
    }

    #[test]
    fn canonical_bytes_is_deterministic() {
        let a = ConstantsTable::provisional();
        let b = ConstantsTable::provisional();
        assert_eq!(a.canonical_bytes(), b.canonical_bytes());
    }

    #[test]
    fn canonical_bytes_length_matches_field_layout() {
        // Exact serialized size of the current field set (the fingerprint contract):
        //   2 * u16 (schema versions: DRAW + CONSTANTS only — feed EXCLUDED, D-054)  =  4
        //   N_GATE_BANDS * 2 * u64 (gate bands: center + half_width)   = 64
        //   1 * u64 (prior_spread)                                      =  8
        //   N_EPOCHS * u64 (lambda)                                     = 40
        //   2 * u64 (epsilon_depletion, step_floor)                    = 16
        //   N_EPOCHS * u32 (n_sub)                                      = 20
        //   N_GATE_BANDS * u64 (hysteresis_widths)                     = 32
        //   2 * u32 (partition_count, n_cells_default)                 =  8
        //   21 * u32 (caps: 7 orig + 4 science + 6 P3 + 4 P3-deepen)   = 84
        //
        // Total was 222 bytes at constants schema v1 (LEARNINGS §G). The M4/P2 append of the four
        // science-search caps (max_channels, arity_cap, candidates_per_step, graph_depth_cap =
        // 4 × u32 = 16 bytes) made it 238 bytes at schema v2 (DECISIONS D-031). The M5/P3 append of
        // the SIX social-layer caps (belief_descriptor_width, civ_ceiling, tech_capability_basis,
        // myth_inheritance_width, k_floor, n_foundations = 6 × u32 = 24 bytes) made it 262 bytes at
        // schema v3 (DECISIONS D-039). The M5-DEEPEN Wave-0 append of the FOUR P3-deepening caps
        // (influence_level_max, n_pressures, standing_relations_max, dogmatism_accumulator_max =
        // 4 × u32 = 16 bytes) made it 278 bytes at schema v4 (DECISIONS D-044/D-045). The M6/P4
        // REMOVAL of `feed_schema_version` from `canonical_bytes` (one u16 = 2 bytes) made it 276
        // bytes at schema v5 (DECISIONS D-054 — feed is a projection-layer axis, not content). The
        // M7 (M7E-SCHEMA, D-074/D-075 OD-5) SINGLE append of:
        //   EmergenceLevers: 17 × f64                                  = 136
        //   CensusConstants:
        //     3 × u32 (grid + 2 corpus sizes)                          =  12
        //     1 × f64 (family_wise_alpha)                              =   8
        //     N_CENSUS_CLASSES × GateBand (center+half_width = 2 × f64) =  64
        //     2 × f64 (freezing_mean, boiling_mean)                    =  16
        //     N_RARITY_FLOORS × u32 (rarity_floor_n)                   =  48
        //   subtotal append                                            = 284
        // made it 560 bytes at schema v6. M7E-PERSISTENCE (D-082) then APPENDED one emergence lever
        // (`persistence_damping`, 1 × f64 = 8 — EmergenceLevers 17 → 18 × f64) at the END of the
        // emergence block (FROZEN field-order: existing fields NOT reordered), making it 568 bytes at
        // schema v7 (the constants_content_fp MOVES — EXPECTED for a new lever; no new draw, so
        // draw_schema_version stays 2; no new conserved arm). M7E-SENESCENCE-LEVER (D-083 Fix A) then
        // APPENDED a SECOND emergence lever (`senescence_persistence`, 1 × f64 = 8 — EmergenceLevers
        // 18 → 19 × f64) at the END of the emergence block (FROZEN field-order: existing fields NOT
        // reordered), making it 576 bytes at schema v8 (the constants_content_fp MOVES — EXPECTED for a
        // new lever; no new draw, so draw_schema_version stays 2; no new conserved arm). M7E-SEED-RECYCLE
        // (D-085) then APPENDED a THIRD emergence lever (`seed_recycle_fraction`, 1 × f64 = 8 —
        // EmergenceLevers 19 → 20 × f64) at the END of the emergence block (FROZEN field-order: existing
        // fields NOT reordered), making it 584 bytes at schema v9 (the constants_content_fp MOVES —
        // EXPECTED for a new lever; no new draw — the fraction multiplies a committed deterministic
        // quantity, so draw_schema_version stays 2; the recycle is a paired DEATH->SEED transfer, no new
        // conserved arm). M7E-DETRITAL-LEAK (D-087) then APPENDED a FOURTH emergence lever
        // (`detritus_decomposition_fraction`, 1 × f64 = 8 — EmergenceLevers 20 → 21 × f64) at the END of
        // the emergence block (FROZEN field-order: existing fields NOT reordered), making it 592 bytes at
        // schema v10 (the constants_content_fp MOVES — EXPECTED for a new lever; no new draw — the
        // fraction multiplies a committed deterministic quantity, so draw_schema_version stays 2; the
        // detrital leak is a paired DEATH->SEED transfer, no new conserved arm). M7-WORLD-LUMINOSITY-SPREAD
        // (D-096) then APPENDED the `luminosity_spread` emergence lever (1 × f64 = 8 — EmergenceLevers
        // 21 → 22 × f64) LAST in the byte stream (after the census block; FROZEN field-order: existing
        // fields NOT reordered), making it 600 bytes at schema v11 (the constants_content_fp MOVES —
        // EXPECTED for a new lever). UNLIKE the prior emergence-lever appends, this one DOES bump
        // draw_schema_version (2 → 3): the Star engine adds a NEW seed-addressed per-world draw
        // STAR_WORLD_LUMINOSITY (gated behind spread > 0; LEARNINGS L04 — a new draw purpose bumps the
        // draw axis). M7-CLIMATE-BISTABILITY (D-097) then APPENDED the `climate_feedback_gain` emergence
        // lever (1 × f64 = 8 — EmergenceLevers 22 → 23 × f64) LAST in the byte stream (after the
        // luminosity-spread lever; FROZEN field-order: existing fields NOT reordered), making it 608 bytes
        // at schema v12 (the constants_content_fp MOVES — EXPECTED for a new lever). UNLIKE the D-096
        // append, this one does NOT bump draw_schema_version (the feedback is a pure deterministic fn of
        // the committed temperature — NO new draw, NF-1; draw schema stays v3). M7-CIV-SURPLUS-GPP
        // (D-094 GAP A) then APPENDED TWO emergence levers (`civ_emergence_maintenance_floor` +
        // `civ_emergence_surplus_scale`, 2 × f64 = 16 — EmergenceLevers 23 → 25 × f64) LAST in the byte
        // stream (after the climate-feedback gain; FROZEN field-order: existing fields NOT reordered),
        // making it 624 bytes at schema v13 (the constants_content_fp MOVES — EXPECTED for the surplus-
        // proxy re-scale promotion). Like the D-097 append it does NOT bump draw_schema_version (the
        // surplus-proxy re-wire is a committed-state read swap nutrient()->gpp[cell] — NO new draw, NF-1;
        // draw schema stays v3). M75-CIV-PERSISTENCE (D-101 — A2) then APPENDED ONE emergence lever
        // (`civ_collapse_resource_gpp_scale`, 1 × f64 = 8 — EmergenceLevers 25 → 26 × f64) LAST in the
        // byte stream (after the civ-emergence surplus scale; FROZEN field-order: existing fields NOT
        // reordered), making it 632 bytes at schema v14 (the constants_content_fp MOVES — EXPECTED for the
        // collapse-resource re-wire lever). Like the D-094 GAP-A append it does NOT bump
        // draw_schema_version (the collapse-resource re-wire is a committed-state read swap
        // nutrient()->nutrient()+gpp[home] — NO new draw, NF-1; draw schema stays v3). M75-TECH-PREREQ
        // (D-101 — the 3rd GAP-A leg) then APPENDED ONE emergence lever (`tech_resource_floor`, 1 × f64 =
        // 8 — EmergenceLevers 26 → 27 × f64) LAST in the byte stream (after the civ-collapse resource gpp
        // scale; FROZEN field-order: existing fields NOT reordered), making it 640 bytes at schema v15 (the
        // constants_content_fp MOVES — EXPECTED for the resource-floor promotion). Like the D-097 append it
        // does NOT bump draw_schema_version (the floor is a pure THRESHOLD change on a committed
        // `source_balance` read — NO new draw, NF-1; draw schema stays v3). M75-STOCHASTIC-SEAMS (D-101 —
        // the OPTIONAL richness lever) then APPENDED ONE emergence lever (`civ_stochastic_seam_strength`,
        // 1 × f64 = 8 — EmergenceLevers 27 → 28 × f64) LAST in the byte stream (after the tech resource
        // floor; FROZEN field-order: existing fields NOT reordered), making it 648 bytes at schema v16 (the
        // constants_content_fp MOVES — EXPECTED for the richness lever). It does NOT bump draw_schema_version
        // (the wired `CIV_TRADE_WAR`/`CIV_COLLAPSE` tags are PRE-RESERVED at draw-schema v2 — consuming a
        // pre-reserved tag adds NO new draw coordinate, NF-1; draw schema stays v3). M7.6 (D-111 — the
        // genesis geochemical endowment) then APPENDED ONE emergence lever (`genesis_resource_charge`,
        // 1 × f64 = 8 — EmergenceLevers 28 → 29 × f64) LAST in the byte stream (after the civ stochastic-
        // seam strength; FROZEN field-order: existing fields NOT reordered), making it 656 bytes at schema
        // v17 (the constants_content_fp MOVES — EXPECTED for the genesis-endowment lever). It does NOT bump
        // draw_schema_version (the endowment is a pure t=0 genesis CONSTRUCTOR read in `from_header` — NO
        // new draw, NF-1; draw schema stays v3). M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital
        // pacemaker) then APPENDED ONE emergence lever (`milankovitch_amplitude`, 1 × f64 = 8 —
        // EmergenceLevers 29 → 30 × f64) LAST in the byte stream (after the genesis resource charge; FROZEN
        // field-order: existing fields NOT reordered), making it 664 bytes at schema v18 (the
        // constants_content_fp MOVES — EXPECTED for the Milankovitch lever). It does NOT bump
        // draw_schema_version (the oscillator advances deterministically from committed orbital descriptors
        // — NO new draw, NF-1; draw schema stays v3). M7.6 (DEPTH-CLIMATE, D-113 — the tide-lock cold-trap)
        // then APPENDED ONE emergence lever (`tide_lock_strength`, 1 × f64 = 8 — EmergenceLevers 30 → 31 ×
        // f64) LAST in the byte stream (after the Milankovitch amplitude; FROZEN field-order: existing
        // fields NOT reordered), making it 672 bytes at schema v19 (the constants_content_fp MOVES —
        // EXPECTED for the tide-lock lever). It does NOT bump draw_schema_version (the cold-trap gradient
        // is a pure fn of the committed spin energy + the cell index — NO new draw, NF-1; draw schema stays
        // v3). M7.6 (DEPTH-INTERIOR — felsic differentiation) then APPENDED ONE emergence lever
        // (`differentiation_rate`, 1 × f64 = 8 — EmergenceLevers 31 → 32 × f64) LAST in the byte stream
        // (after the tide-lock strength; FROZEN field-order: existing fields NOT reordered), making it 680
        // bytes at schema v20 (the constants_content_fp MOVES — EXPECTED for the differentiation lever). It
        // does NOT bump draw_schema_version (the felsic amount is a pure rational fn of the committed
        // mantle budget + the lever — NO new draw, NF-1; draw schema stays v3). M7.6 (D-114 — tech-tree
        // DEPTH) then APPENDED TWO emergence levers (`phase_primary_window_hi` + `deep_chain_publish`,
        // 2 × f64 = 16 — EmergenceLevers 32 → 34 × f64) LAST in the byte stream (after the felsic rate;
        // FROZEN field-order), making it 696 bytes at schema v21 (the constants_content_fp MOVES —
        // EXPECTED). It does NOT bump draw_schema_version (both levers gate gate-window / publish-rule
        // logic over committed observable state — NO new draw, NF-1; draw schema stays v3). This
        // length-assert and the round-trip decoder move TOGETHER with the serialization and the
        // schema-version bump in ONE coherent edit (the atomic byte-layout change, LEARNINGS §G).
        let expected = 4
            + N_GATE_BANDS * 2 * 8
            + 8
            + N_EPOCHS * 8
            + 16
            + N_EPOCHS * 4
            + N_GATE_BANDS * 8
            + 8
            + 21 * 4
            + 22 * 8
            + 3 * 4
            + 8
            + N_CENSUS_CLASSES * 2 * 8
            + 16
            + N_RARITY_FLOORS * 4
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8
            + 8 // M7-WORLD-SOLVENT: the `solvent_menu_spread` lever (one f64, 728 → 736).
            + 8 // CHEMOSYNTHESIS: the `chemosynthesis_strength` lever (one f64, 736 → 744).
            + 26 * 8 // V1 civ-detail port (D-136): 26 f64 civ-detail levers.
            + 4; // V1 civ-detail port (D-136): `nomad_found_min_hops` (one u32, 744 → 956).
        assert_eq!(
            expected, 956,
            "constants schema v28 canonical length (V1 civ-detail port — 26 f64 + 1 u32 lever append; \
             744 → 956)"
        );
        assert_eq!(
            ConstantsTable::provisional().canonical_bytes().len(),
            expected
        );
    }

    #[test]
    fn round_trips_its_canonical_serialization() {
        // The canonical bytes fully determine the table: decoding them back yields an
        // identical table (the serialization is lossless and order-fixed).
        let original = ConstantsTable::provisional();
        let bytes = original.canonical_bytes();
        let decoded = decode_canonical(&bytes);
        assert_eq!(original, decoded);
    }

    #[test]
    fn round_trip_survives_a_value_change() {
        let mut table = ConstantsTable::provisional();
        table.prior_spread = 3.333_25;
        table.partition_count = 13;
        table.caps.n_bins = 64;
        // M75-CIV-PERSISTENCE / M75-RECALIBRATE: pin the collapse-gpp lever serialization position at a
        // distinct value (the provisional default GRADUATED to 100.0 at D-103, so use a different probe
        // value here to keep the position pinned independently of the default).
        table.emergence.civ_collapse_resource_gpp_scale = 42.0;
        // M75-TECH-PREREQ / M75-RECALIBRATE: pin the resource-floor lever position at a distinct value
        // (provisional GRADUATED to 0.05 at D-103; use a different probe value here).
        table.emergence.tech_resource_floor = 0.5;
        // M75-STOCHASTIC-SEAMS: round-trip a NON-zero value of the seam-strength lever (≠ the provisional
        // 0.0) so its serialization position is pinned directly (the LAST appended emergence f64).
        table.emergence.civ_stochastic_seam_strength = 0.5;
        // M7.6 (D-111): round-trip a NON-zero value of the genesis resource-charge lever (≠ the
        // provisional 0.0) so its serialization position is pinned directly (the LAST appended emergence
        // f64, after the seam-strength lever).
        table.emergence.genesis_resource_charge = 123.5;
        // M7.6 (DEPTH-INTERIOR — felsic differentiation): round-trip a NON-zero value of the
        // felsic-differentiation rate lever (≠ the provisional 0.0) so its serialization position is
        // pinned directly (the LAST appended emergence f64, after the tide-lock strength).
        table.emergence.differentiation_rate = 0.0125;
        let decoded = decode_canonical(&table.canonical_bytes());
        assert_eq!(table, decoded);
    }

    // --- test-only canonical decoder (mirror of `canonical_bytes`, fixed field order) ---

    fn take_u16(bytes: &[u8], at: &mut usize) -> u16 {
        let v = u16::from_be_bytes([bytes[*at], bytes[*at + 1]]);
        *at += 2;
        v
    }

    fn take_u32(bytes: &[u8], at: &mut usize) -> u32 {
        let v = u32::from_be_bytes([bytes[*at], bytes[*at + 1], bytes[*at + 2], bytes[*at + 3]]);
        *at += 4;
        v
    }

    fn take_f64(bytes: &[u8], at: &mut usize) -> f64 {
        let v = f64::from_bits(u64::from_be_bytes([
            bytes[*at],
            bytes[*at + 1],
            bytes[*at + 2],
            bytes[*at + 3],
            bytes[*at + 4],
            bytes[*at + 5],
            bytes[*at + 6],
            bytes[*at + 7],
        ]));
        *at += 8;
        v
    }

    // The decoder mirrors every serialized field one-for-one; the M7 append (emergence + census)
    // pushed it past 100 lines. It is a flat, test-only field-by-field mirror — splitting it would
    // obscure the 1:1 correspondence with `canonical_bytes`, so allow the length here.
    #[allow(clippy::too_many_lines)]
    fn decode_canonical(bytes: &[u8]) -> ConstantsTable {
        let mut at = 0usize;

        let draw_schema_version = take_u16(bytes, &mut at);
        // D-054: `feed_schema_version` is NOT serialized in `canonical_bytes` (a projection-layer
        // axis), so it is NOT read here. The decoder is `#[cfg(test)]`-only (no production impact);
        // to round-trip the table we supply it from the fixed `provisional()` default — the
        // round-trip equals the original because the original's feed version IS that default.
        let feed_schema_version = ConstantsTable::provisional().feed_schema_version;
        let constants_schema_version = take_u16(bytes, &mut at);

        let mut gate_bands = [GateBand {
            center: 0.0,
            half_width: 0.0,
        }; N_GATE_BANDS];
        for band in &mut gate_bands {
            band.center = take_f64(bytes, &mut at);
            band.half_width = take_f64(bytes, &mut at);
        }
        let prior_spread = take_f64(bytes, &mut at);

        let mut lambda = [0.0; N_EPOCHS];
        for l in &mut lambda {
            *l = take_f64(bytes, &mut at);
        }
        let epsilon_depletion = take_f64(bytes, &mut at);
        let step_floor = take_f64(bytes, &mut at);
        let mut n_sub = [0u32; N_EPOCHS];
        for n in &mut n_sub {
            *n = take_u32(bytes, &mut at);
        }
        let mut hysteresis_widths = [0.0; N_GATE_BANDS];
        for w in &mut hysteresis_widths {
            *w = take_f64(bytes, &mut at);
        }

        let partition_count = take_u32(bytes, &mut at);
        let n_cells_default = take_u32(bytes, &mut at);

        let caps = GrowthCaps {
            h_live_hypotheses: take_u32(bytes, &mut at),
            k_lineage_slots: take_u32(bytes, &mut at),
            max_nodes: take_u32(bytes, &mut at),
            max_edges: take_u32(bytes, &mut at),
            max_derived_channels: take_u32(bytes, &mut at),
            figure_cap: take_u32(bytes, &mut at),
            n_bins: take_u32(bytes, &mut at),
            // Science-search caps (M4/P2, D-031) — mirror the canonical_bytes append order.
            max_channels: take_u32(bytes, &mut at),
            arity_cap: take_u32(bytes, &mut at),
            candidates_per_step: take_u32(bytes, &mut at),
            graph_depth_cap: take_u32(bytes, &mut at),
            // P3 social-layer caps (M5/P3, D-039) — mirror the canonical_bytes append order.
            belief_descriptor_width: take_u32(bytes, &mut at),
            civ_ceiling: take_u32(bytes, &mut at),
            tech_capability_basis: take_u32(bytes, &mut at),
            myth_inheritance_width: take_u32(bytes, &mut at),
            k_floor: take_u32(bytes, &mut at),
            n_foundations: take_u32(bytes, &mut at),
            // P3-DEEPEN social-layer caps (M5-DEEPEN, D-044/D-045) — mirror the canonical_bytes
            // append order (after `n_foundations`).
            influence_level_max: take_u32(bytes, &mut at),
            n_pressures: take_u32(bytes, &mut at),
            standing_relations_max: take_u32(bytes, &mut at),
            dogmatism_accumulator_max: take_u32(bytes, &mut at),
        };

        // M7 emergence-ladder levers (D-074/D-075) — mirror the canonical_bytes append order.
        // `mut` because M7-WORLD-LUMINOSITY-SPREAD (D-096) appends `luminosity_spread` to the byte
        // stream AFTER the census block (it is serialized LAST, §G), so it is read + set below.
        let mut emergence = EmergenceLevers {
            genesis_primordial_charge: take_f64(bytes, &mut at),
            abiogenesis_rate: take_f64(bytes, &mut at),
            abiogenesis_drain: take_f64(bytes, &mut at),
            abiogenesis_band_center: take_f64(bytes, &mut at),
            abiogenesis_band_halfwidth: take_f64(bytes, &mut at),
            complexity_rate: take_f64(bytes, &mut at),
            complexity_drain: take_f64(bytes, &mut at),
            oxidant_gate_level: take_f64(bytes, &mut at),
            focal_split_rate: take_f64(bytes, &mut at),
            isolation_criterion: take_f64(bytes, &mut at),
            mind_rate_solitary: take_f64(bytes, &mut at),
            mind_rate_hive: take_f64(bytes, &mut at),
            mind_rate_diffuse: take_f64(bytes, &mut at),
            mind_band_center: take_f64(bytes, &mut at),
            civ_emergence_rate: take_f64(bytes, &mut at),
            civ_surplus_accumulator_drain: take_f64(bytes, &mut at),
            civ_density_secondary_threshold: take_f64(bytes, &mut at),
            // M7E-PERSISTENCE (D-082) — mirror the canonical_bytes append order (appended LAST).
            persistence_damping: take_f64(bytes, &mut at),
            // M7E-SENESCENCE-LEVER (D-083 Fix A) — mirror the canonical_bytes append order (after
            // persistence_damping; the new LAST field in the emergence block).
            senescence_persistence: take_f64(bytes, &mut at),
            // M7E-SEED-RECYCLE (D-085) — mirror the canonical_bytes append order (after
            // senescence_persistence; the new LAST field in the emergence block).
            seed_recycle_fraction: take_f64(bytes, &mut at),
            // M7E-DETRITAL-LEAK (D-087) — mirror the canonical_bytes append order (after
            // seed_recycle_fraction; the new LAST field in the emergence block).
            detritus_decomposition_fraction: take_f64(bytes, &mut at),
            // M7-WORLD-LUMINOSITY-SPREAD (D-096): placeholder — the byte is serialized LAST (after the
            // census block, §G), so it is read + set AFTER the census decode below, not here.
            luminosity_spread: 0.0,
            // M7-WORLD-SOLVENT: placeholder — the byte is serialized immediately after luminosity_spread, so
            // it is read + set right after that field in the decode sequence below, not here.
            solvent_menu_spread: 0.0,
            // CHEMOSYNTHESIS route: placeholder — the byte is serialized immediately after
            // solvent_menu_spread, so it is read + set right after that field in the decode sequence below.
            chemosynthesis_strength: 0.0,
            // M7-CLIMATE-BISTABILITY (D-097): placeholder — the byte is serialized LAST (after the
            // luminosity-spread lever, §G), so it is read + set AFTER the census decode below, not here.
            climate_feedback_gain: 0.0,
            // M7-CIV-SURPLUS-GPP (D-094 GAP A): placeholders — the bytes are serialized LAST (after the
            // climate-feedback gain, §G), so they are read + set AFTER the census decode below, not here.
            civ_emergence_maintenance_floor: 0.0,
            civ_emergence_surplus_scale: 0.0,
            // M75-CIV-PERSISTENCE (D-101 — A2): placeholder — the byte is serialized LAST (after the
            // civ-emergence surplus scale, §G), so it is read + set AFTER the census decode below.
            civ_collapse_resource_gpp_scale: 0.0,
            // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): placeholder — the byte is serialized LAST
            // (after the civ-collapse resource gpp scale, §G), so it is read + set AFTER the census decode.
            tech_resource_floor: 0.0,
            tech_emission_scale: 0.0,
            tech_war_strength: 0.0,
            tech_expansion_lift: 0.0,
            civ_stochastic_seam_strength: 0.0,
            // M7.6 (D-111 — the genesis geochemical endowment): placeholder — the byte is serialized
            // LAST (after the civ stochastic-seam strength, §G), so it is read + set AFTER the census
            // decode below, not here.
            genesis_resource_charge: 0.0,
            // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113): placeholder — the byte is serialized LAST (after the
            // genesis resource charge, §G), so it is read + set AFTER the census decode below, not here.
            milankovitch_amplitude: 0.0,
            // M7.6 (DEPTH-CLIMATE, D-113): placeholder — the byte is serialized LAST (after the
            // Milankovitch amplitude, §G), so it is read + set AFTER the census decode below, not here.
            tide_lock_strength: 0.0,
            // M7.6 (DEPTH-INTERIOR — felsic differentiation): placeholder — the byte is serialized LAST
            // (after the tide-lock strength, §G), so it is read + set AFTER the census decode below.
            differentiation_rate: 0.0,
            // M7.6 (D-114 — tech-tree DEPTH): placeholders — the bytes are serialized LAST (after the
            // felsic rate, §G), so they are read + set AFTER the census decode below, not here.
            phase_primary_window_hi: 8.0,
            deep_chain_publish: 0.0,
            // (#45) placeholder — serialized LAST (after deep_chain_publish, §G), read + set AFTER the
            // census decode below, not here.
            orbital_insolation_strength: 0.0,
            // V1 civ-detail port (D-136): placeholders — decoded LAST, after tech_expansion_lift.
            cohesion_drift_rate: 0.0,
            cohesion_size_penalty_cells: 0.0,
            war_period_years: 0.0,
            war_declare_threshold: 0.0,
            war_end_threshold: 0.0,
            war_loss_max: 0.0,
            war_cell_flip_floor_frac: 0.0,
            alliance_warm_gap: 0.0,
            alliance_cool_gap: 0.0,
            breakaway_cooldown_years: 0.0,
            breakaway_window_years: 0.0,
            breakaway_share: 0.0,
            breakaway_dogmatic_share: 0.0,
            collapse_food_crisis_years: 0.0,
            collapse_plateau_years: 0.0,
            collapse_cultural_lock_years: 0.0,
            collapse_civil_war_years: 0.0,
            collapse_small_territory_years: 0.0,
            collapse_depopulation_years: 0.0,
            civ_years_per_tick: 0.0,
            nomad_cap_fraction: 0.0,
            nomad_dispersal_km: 0.0,
            nomad_found_cap_frac: 0.0,
            nomad_found_neighbour_frac: 0.0,
            nomad_found_min_hops: 0,
            nomad_found_sustain_years: 0.0,
            nomad_absorb_loss: 0.0,
        };

        // M7 census constants (D-069/D-070/D-072) — mirror the canonical_bytes append order.
        let census_grid_cells = take_u32(bytes, &mut at);
        let census_corpus_size_smoke = take_u32(bytes, &mut at);
        let census_corpus_size_deep = take_u32(bytes, &mut at);
        let family_wise_alpha = take_f64(bytes, &mut at);
        let mut class_target_bands = [GateBand {
            center: 0.0,
            half_width: 0.0,
        }; N_CENSUS_CLASSES];
        for band in &mut class_target_bands {
            band.center = take_f64(bytes, &mut at);
            band.half_width = take_f64(bytes, &mut at);
        }
        let freezing_mean = take_f64(bytes, &mut at);
        let boiling_mean = take_f64(bytes, &mut at);
        let mut rarity_floor_n = [0u32; N_RARITY_FLOORS];
        for n in &mut rarity_floor_n {
            *n = take_u32(bytes, &mut at);
        }
        let census = CensusConstants {
            census_grid_cells,
            census_corpus_size_smoke,
            census_corpus_size_deep,
            family_wise_alpha,
            class_target_bands,
            freezing_mean,
            boiling_mean,
            rarity_floor_n,
        };

        // M7-WORLD-LUMINOSITY-SPREAD (D-096): the per-world luminosity-spread lever is serialized LAST
        // (after the census block, §G), so it is decoded HERE and set onto the emergence struct.
        emergence.luminosity_spread = take_f64(bytes, &mut at);

        // M7-WORLD-SOLVENT: the seeded solvent-identity spread lever is serialized immediately after
        // luminosity_spread (§G), so it is decoded HERE, right after it, and set onto the emergence struct.
        emergence.solvent_menu_spread = take_f64(bytes, &mut at);

        // CHEMOSYNTHESIS route: the geothermal chemosynthesis strength lever is serialized immediately after
        // solvent_menu_spread (§G), so it is decoded HERE, right after it, and set onto the emergence struct.
        emergence.chemosynthesis_strength = take_f64(bytes, &mut at);

        // M7-CLIMATE-BISTABILITY (D-097): the bistable climate-feedback gain is serialized LAST (after
        // the luminosity-spread lever, §G), so it is decoded HERE and set onto the emergence struct.
        emergence.climate_feedback_gain = take_f64(bytes, &mut at);

        // M7-CIV-SURPLUS-GPP (D-094 GAP A): the civ-emergence GPP-scale maintenance floor + saturation
        // scale are serialized LAST (after the climate-feedback gain, §G), in this fixed order, so they
        // are decoded HERE and set onto the emergence struct.
        emergence.civ_emergence_maintenance_floor = take_f64(bytes, &mut at);
        emergence.civ_emergence_surplus_scale = take_f64(bytes, &mut at);

        // M75-CIV-PERSISTENCE (D-101 — A2): the civ-COLLAPSE resource GPP-scale lever is serialized LAST
        // (after the civ-emergence surplus scale, §G), so it is decoded HERE and set onto the emergence
        // struct. PAIRS with the matching `canonical_bytes` append (schema 13 → 14, NO draw bump).
        emergence.civ_collapse_resource_gpp_scale = take_f64(bytes, &mut at);

        // M75-TECH-PREREQ (D-101 — the 3rd GAP-A leg): the Technology RESOURCE-realization floor lever is
        // serialized LAST (after the civ-collapse resource gpp scale, §G), so it is decoded HERE and set
        // onto the emergence struct. PAIRS with the matching `canonical_bytes` append (schema 14 → 15, NO
        // draw bump).
        emergence.tech_resource_floor = take_f64(bytes, &mut at);

        // M75-STOCHASTIC-SEAMS (D-101 — the OPTIONAL richness lever): the civ stochastic-seam strength
        // lever is serialized LAST (after the tech resource floor, §G), so it is decoded HERE and set onto
        // the emergence struct. PAIRS with the matching `canonical_bytes` append (schema 15 → 16, NO draw
        // bump — the consumed tags are pre-reserved at draw-schema v2).
        emergence.civ_stochastic_seam_strength = take_f64(bytes, &mut at);

        // M7.6 (D-111 — the genesis geochemical endowment): the per-world genesis resource charge is
        // serialized LAST (after the civ stochastic-seam strength, §G), so it is decoded HERE and set
        // onto the emergence struct. PAIRS with the matching `canonical_bytes` append (schema 16 → 17,
        // NO draw bump — the endowment is a pure t=0 genesis CONSTRUCTOR read, NF-1).
        emergence.genesis_resource_charge = take_f64(bytes, &mut at);

        // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113 — the orbital pacemaker): the Milankovitch orbital-forcing
        // amplitude is serialized LAST (after the genesis resource charge, §G), so it is decoded HERE and
        // set onto the emergence struct. PAIRS with the matching `canonical_bytes` append (schema 17 → 18,
        // NO draw bump — the oscillator advances deterministically from committed orbital descriptors, NF-1).
        emergence.milankovitch_amplitude = take_f64(bytes, &mut at);

        // M7.6 (DEPTH-CLIMATE, D-113 — the tide-lock cold-trap): the tide-lock cold-trap strength is
        // serialized LAST (after the Milankovitch amplitude, §G), so it is decoded HERE and set onto the
        // emergence struct. PAIRS with the matching `canonical_bytes` append (schema 18 → 19, NO draw bump
        // — the cold-trap gradient is a pure deterministic fn of committed state, NF-1).
        emergence.tide_lock_strength = take_f64(bytes, &mut at);

        // M7.6 (DEPTH-INTERIOR — felsic differentiation): the felsic-differentiation rate is serialized
        // LAST (after the tide-lock strength, §G), so it is decoded HERE and set onto the emergence
        // struct. PAIRS with the matching `canonical_bytes` append (schema 19 → 20, NO draw bump — the
        // felsic amount is a pure rational fn of the committed mantle budget + the lever, NF-1).
        emergence.differentiation_rate = take_f64(bytes, &mut at);

        // M7.6 (D-114 — tech-tree DEPTH): the phase-discrimination primary-window hi edge then the
        // deep-chain publish flag, decoded LAST in the SAME order they were appended (after the felsic
        // rate, §G). PAIRS with the matching `canonical_bytes` append (schema 20 → 21, NO draw bump —
        // both gate gate-window / publish-rule logic over committed observable state, NF-1).
        emergence.phase_primary_window_hi = take_f64(bytes, &mut at);
        emergence.deep_chain_publish = take_f64(bytes, &mut at);

        // (#45) The orbital-distance L/d² insolation-strength lever, decoded LAST (after deep_chain_publish,
        // §G). PAIRS with the matching `canonical_bytes` append (schema 21 → 22, NO draw bump — the
        // inverse-square factor is a pure rational fn of the committed orbital-AM arm + the lever, NF-1).
        emergence.orbital_insolation_strength = take_f64(bytes, &mut at);

        // (TECH-CLIMATE) The anthropogenic-emission scale lever, decoded LAST (after
        // orbital_insolation_strength, §G). PAIRS with the matching `canonical_bytes` append (schema
        // 22 → 23, NO draw bump — the emission multiplier is a pure rational fn of the committed
        // capability bitset + the lever, NF-1).
        emergence.tech_emission_scale = take_f64(bytes, &mut at);

        // (TECH-WAR) The war-strength gain lever, decoded LAST (after tech_emission_scale, §G). PAIRS with
        // the matching `canonical_bytes` append (schema 23 → 24, NO draw bump — the conquest step is a pure
        // integer/floor fn of the committed capability bitsets + the lever, NF-1).
        emergence.tech_war_strength = take_f64(bytes, &mut at);

        // (TECH-EXPAND) The expansion-lift lever, decoded LAST (after tech_war_strength, §G). PAIRS with
        // the matching `canonical_bytes` append (schema 24 → 25, NO draw bump — the seed step + trade
        // multiplier are pure integer/floor + rational fns of the committed capability bitsets, NF-1).
        emergence.tech_expansion_lift = take_f64(bytes, &mut at);

        // V1 civ-detail port (D-136): decoded LAST in append order (after tech_expansion_lift, §G).
        emergence.cohesion_drift_rate = take_f64(bytes, &mut at);
        emergence.cohesion_size_penalty_cells = take_f64(bytes, &mut at);
        emergence.war_period_years = take_f64(bytes, &mut at);
        emergence.war_declare_threshold = take_f64(bytes, &mut at);
        emergence.war_end_threshold = take_f64(bytes, &mut at);
        emergence.war_loss_max = take_f64(bytes, &mut at);
        emergence.war_cell_flip_floor_frac = take_f64(bytes, &mut at);
        emergence.alliance_warm_gap = take_f64(bytes, &mut at);
        emergence.alliance_cool_gap = take_f64(bytes, &mut at);
        emergence.breakaway_cooldown_years = take_f64(bytes, &mut at);
        emergence.breakaway_window_years = take_f64(bytes, &mut at);
        emergence.breakaway_share = take_f64(bytes, &mut at);
        emergence.breakaway_dogmatic_share = take_f64(bytes, &mut at);
        emergence.collapse_food_crisis_years = take_f64(bytes, &mut at);
        emergence.collapse_plateau_years = take_f64(bytes, &mut at);
        emergence.collapse_cultural_lock_years = take_f64(bytes, &mut at);
        emergence.collapse_civil_war_years = take_f64(bytes, &mut at);
        emergence.collapse_small_territory_years = take_f64(bytes, &mut at);
        emergence.collapse_depopulation_years = take_f64(bytes, &mut at);
        emergence.civ_years_per_tick = take_f64(bytes, &mut at);
        emergence.nomad_cap_fraction = take_f64(bytes, &mut at);
        emergence.nomad_dispersal_km = take_f64(bytes, &mut at);
        emergence.nomad_found_cap_frac = take_f64(bytes, &mut at);
        emergence.nomad_found_neighbour_frac = take_f64(bytes, &mut at);
        emergence.nomad_found_min_hops = take_u32(bytes, &mut at);
        emergence.nomad_found_sustain_years = take_f64(bytes, &mut at);
        emergence.nomad_absorb_loss = take_f64(bytes, &mut at);

        assert_eq!(
            at,
            bytes.len(),
            "decoder must consume exactly all canonical bytes"
        );

        ConstantsTable {
            draw_schema_version,
            feed_schema_version,
            constants_schema_version,
            gate_bands,
            prior_spread,
            lambda,
            epsilon_depletion,
            step_floor,
            n_sub,
            hysteresis_widths,
            partition_count,
            n_cells_default,
            caps,
            emergence,
            census,
        }
    }
}
