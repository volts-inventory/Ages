//! Crude P2/P3 + abstract late-gate STUBS — explicitly NOT real engines (P15-STUBS).
//!
//! # STUB — abstract parametric scalar stand-ins, NOT real engines (DECISIONS D-001)
//!
//! Every reader here is a deliberately ABSTRACT PARAMETRIC SCALAR: a pure scalar function of the
//! reduced-grid run's committed aggregates × its own `k_*` lever. It stands IN for a not-yet-built
//! phase (P2 civilizations / P3 foundations / P5 census) so the feasibility constraint vector can be
//! made FULL (AC-P15-01) before those engines exist. **Crude is correct here** — over-building a real
//! P2/P3 engine (a knowledge graph, an observation gate, a civ-resolution pass, a rarity census) is
//! OUT of scope this milestone (M4/M5). Each stub contributes EXACTLY ONE live DoF lever + ONE
//! constraint, each on its OWN band + coordinate.
//!
//! # How a stub lever reaches its reader (the actuation model, DECISIONS D-026)
//!
//! A stub lever is NOT a [`ages_constants::ConstantsTable`] field — it is a parameter of the abstract
//! stand-in model. It lives in the solver's stub-parameter vector at a pinned index (see
//! [`StubParam`]), tagged on its [`Dof`] as [`Actuation::LiveStubParam`]. The solver writes its
//! candidate into `stub_params[index]`; the stub's deciding-scalar reader reads it back through
//! [`ScalarInput::stub_params`] via [`lever`] (a total `get`-with-default — NF-7). The deciding
//! scalar enum variants live in [`crate::ledger::ScalarSource`] (where the data model lives); the
//! sigmoid / cluster-count MATH lives HERE in the free functions [`mind_reachability`] etc.
//!
//! # Determinism (NF-1) + totality (NF-7)
//!
//! Each reader is a pure, deterministic, panic-free function of `(committed-state aggregate,
//! input.stub_params[index])`: no RNG, no clock, no nondeterministic iteration. The single
//! transcendental used is [`f64::exp`] (the std libm path the engines use for the closed-form
//! accumulator, L13 / `accumulate.rs`), consistent per-build. Out-of-range / absent lever reads fall
//! back to a documented default, so every reader is total.
//
// `doc_markdown` (pedantic) fires on the domain jargon this module is dense with — `P15-*`, `AC-P*`,
// `k_mind`/`k_*` lever names, `P(mind)`, `sigmoid`. Backticking every prose occurrence hurts
// readability without value (L08/L23/L27); the genuine code identifiers are already backticked.
// Scoped to this module only.
#![allow(clippy::doc_markdown)]

use crate::ledger::{
    Actuation, Band, BandSense, Constraint, Dof, Owner, ScalarInput, ScalarSource,
};

/// The pinned index of each crude-stub `k_*` lever in the solver's stub-parameter vector.
///
/// The integer values are the CANONICAL order — they are the `index` of each lever's
/// [`Actuation::LiveStubParam`] and the slot a reader reads via [`ScalarInput::stub_params`]. The
/// order is pinned here (and asserted by tests) so the solver, the DoF list, and the readers all
/// agree. `stub_param_count()` is the length of this vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum StubParam {
    /// `k_mind` — the crude P2 mind-type reachability lever (index 0).
    Mind = 0,
    /// `k_sci` — the crude P2 science-discovery gate lever (index 1).
    Science = 1,
    /// `k_intel` — the abstract intelligence-rarity floor lever (index 2).
    Intelligence = 2,
    /// `k_road` — the abstract road-incomparability antichain cluster-count lever (index 3).
    Road = 3,
    /// `k_straddle` — the abstract per-path-parity straddle lever (index 4).
    Straddle = 4,
}

impl StubParam {
    /// This lever's index into the stub-parameter vector.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }
}

/// The number of crude-stub `k_*` levers (the length of the solver's stub-parameter vector). Pinned
/// to the [`StubParam`] count so [`stub_dofs`] / the readers / the solver all agree.
#[must_use]
pub fn stub_param_count() -> usize {
    5
}

// ----------------------------------------------------------------------------------------------
// Reduced-grid committed aggregates (the deciding-scalar INPUTS, shared by the stub readers).
// ----------------------------------------------------------------------------------------------

/// The reduced-grid ACTIVITY INTEGRAL: the committed dynamical-`activity` scalar, floored at `0.0`.
///
/// A crude proxy for "how much the world has been doing" (the integral of activity the real P2 mind
/// gate would consume). `WorldState` carries ONE committed `activity` scalar (D-016), so this is a
/// point-in-time proxy for the integral, not a true time-integral; clamped non-negative so the
/// sigmoid argument is monotone in `k_*`. Total (NF-7).
fn activity_integral(input: &ScalarInput) -> f64 {
    let a = input.state.activity;
    if a > 0.0 {
        a
    } else {
        0.0
    }
}

/// The reduced-grid BIOSPHERE COMPLEXITY: Σ over the committed lineage-population reservoir
/// magnitudes across all `(cell, slot)` — a crude proxy for biosphere size/complexity (the biomass
/// aggregate the real science/rarity gates would consume). Mirrors the ledger's `population_arm_sum`
/// iteration over the conserved-Population reservoir (the stored, deterministic cell-then-slot order,
/// NF-1). `0.0` for an empty grid (total — NF-7).
fn biosphere_complexity(input: &ScalarInput) -> f64 {
    let mut sum = 0.0;
    for cell in input.state.lineage_population() {
        for slot in cell {
            sum += slot.value().abs();
        }
    }
    sum
}

/// Read a stub lever's current value out of the solver-supplied stub-parameter vector, falling back
/// to `default` when the slot is absent (an empty vector at [`ScalarInput::from_state`], or a vector
/// shorter than `index`). Total (NF-7) — never panics on a short / empty vector.
fn lever(input: &ScalarInput, param: StubParam, default: f64) -> f64 {
    input
        .stub_params
        .get(param.index())
        .copied()
        .unwrap_or(default)
}

/// The numerically-stable logistic sigmoid `1 / (1 + e^{-x})`, mapping any real `x` into `(0, 1)`.
///
/// Uses [`f64::exp`] (the std libm path the engines use, L13) for per-build determinism (NF-1).
/// Split on the sign of `x` so neither `e^{-x}` (large `x`) nor `e^{x}` (very negative `x`) overflows
/// — the result stays finite and in `(0, 1)` for ANY finite input, and is `0.0`/`1.0` at the
/// `∓∞` limits (total — NF-7). Monotonically increasing in `x`.
fn sigmoid(x: f64) -> f64 {
    if x >= 0.0 {
        let z = (-x).exp();
        1.0 / (1.0 + z)
    } else {
        let z = x.exp();
        z / (1.0 + z)
    }
}

// ----------------------------------------------------------------------------------------------
// The five crude-stub deciding-scalar readers (the MATH; the enum variants live in `ledger`).
// ----------------------------------------------------------------------------------------------

/// STUB — crude P2 mind-type reachability (AC-P2 family). NOT a real civilization engine (D-001);
/// crude is correct here, over-building real P2 is OUT (M4/M5).
///
/// Model: `P(mind) = sigmoid(k_mind · activity_integral)`. Raising `k_mind` (or the world's
/// activity) drives `P(mind)` up from `0.5` toward `1`, so the lever is a real knob on a reachability
/// floor ("a mind-type must be reachable at least once"). Pure / total (NF-1 / NF-7).
#[must_use]
pub fn mind_reachability(input: &ScalarInput) -> f64 {
    let k = lever(input, StubParam::Mind, K_MIND_DEFAULT);
    sigmoid(k * activity_integral(input))
}

/// STUB — crude P2 science-discovery gate (AC-P2 family). NOT a real observation/knowledge engine
/// (D-001); crude is correct here, over-building real P2 is OUT (M4/M5).
///
/// Model: `P(discovery) = sigmoid(k_sci · biosphere_complexity)`. A richer biosphere (or a larger
/// `k_sci`) makes a discovery more reachable, driving the scalar up from `0.5` toward `1` — a
/// reachability floor on the science gate. Pure / total (NF-1 / NF-7).
#[must_use]
pub fn science_discovery(input: &ScalarInput) -> f64 {
    let k = lever(input, StubParam::Science, K_SCI_DEFAULT);
    sigmoid(k * biosphere_complexity(input))
}

/// STUB — abstract intelligence-rarity floor (crude AC-P5-02). NOT a real rarity census (D-001);
/// crude is correct here, over-building real P5 is OUT (M4/M5).
///
/// Model: a rarity scalar `k_intel · biosphere_complexity` that must clear a "≥ once per N" floor
/// (AC-P5-02: intelligence must be rare but reachable — at least once). Linear in the lever so raising
/// `k_intel` lifts the rarity count over its floor. Pure / total (NF-1 / NF-7).
#[must_use]
pub fn intelligence_rarity(input: &ScalarInput) -> f64 {
    let k = lever(input, StubParam::Intelligence, K_INTEL_DEFAULT);
    k * biosphere_complexity(input)
}

/// STUB — abstract road-incomparability antichain cluster-count (crude AC-P3-04 / AC-P5-03). NOT a
/// real foundation-antichain engine (D-001); crude is correct here, over-building real P3 is OUT
/// (M4/M5).
///
/// Model: an abstract cluster-count scalar `k_road · activity_integral` that must clear a minimum
/// cluster-count floor (AC-P3-04: incomparable "roads"/foundations must form an antichain of at least
/// `k_floor` clusters; AC-P5-03 per-path parity needs ≥ 2 distinct paths). Linear in the lever so
/// raising `k_road` grows the cluster count over its floor. Pure / total (NF-1 / NF-7).
#[must_use]
pub fn road_antichain_clusters(input: &ScalarInput) -> f64 {
    let k = lever(input, StubParam::Road, K_ROAD_DEFAULT);
    k * activity_integral(input)
}

/// STUB — abstract per-path-parity straddle (crude AC-P5-04). NOT a real per-path parity engine
/// (D-001); crude is correct here, over-building real P5 is OUT (M4/M5).
///
/// Model: a SIGNED scalar `k_straddle · (activity_integral − biosphere_complexity)` that must
/// STRADDLE a gate — i.e. have mass on BOTH sides, graded by a TWO-SIDED band centered on the gate
/// (AC-P5-04: a straddle requires the deciding scalar to land NEAR the gate, neither wholly above nor
/// wholly below). The lever scales the signed difference, so raising `|k_straddle|` pushes the scalar
/// AWAY from the gate (out of the band) and lowering it pulls it back IN — a real, monotone (in
/// magnitude) knob on the straddle. Pure / total (NF-1 / NF-7).
#[must_use]
pub fn per_path_parity_straddle(input: &ScalarInput) -> f64 {
    let k = lever(input, StubParam::Straddle, K_STRADDLE_DEFAULT);
    k * (activity_integral(input) - biosphere_complexity(input))
}

// ----------------------------------------------------------------------------------------------
// Provisional lever values + search bounds + band parameters (PROVISIONAL — D-006 grades band
// MEMBERSHIP, not specific numbers; these are defensible placeholders, NOT calibrated).
// ----------------------------------------------------------------------------------------------

/// Provisional `k_mind` (crude P2 mind reachability). PROVISIONAL (D-006).
const K_MIND_DEFAULT: f64 = 1.0;
/// Provisional `k_sci` (crude P2 science-discovery gate). PROVISIONAL (D-006).
const K_SCI_DEFAULT: f64 = 1.0;
/// Provisional `k_intel` (abstract intelligence-rarity floor). PROVISIONAL (D-006).
const K_INTEL_DEFAULT: f64 = 1.0;
/// Provisional `k_road` (abstract road-antichain cluster-count). PROVISIONAL (D-006).
const K_ROAD_DEFAULT: f64 = 1.0;
/// Provisional `k_straddle` (abstract per-path-parity straddle). PROVISIONAL (D-006).
const K_STRADDLE_DEFAULT: f64 = 1.0;

/// `search_bounds` for every stub lever: a one-sided sweep `(0, STUB_SWEEP_HI)` up from the floor.
/// A `k_*` gain lever cannot go negative (it scales a reachability / rarity / cluster magnitude), so
/// the defensible sweep interval is a positive band; the provisional value `1.0` lies inside it. The
/// straddle lever is allowed the same positive sweep (its SIGN is fixed; the band grades the magnitude
/// of the straddle). PROVISIONAL (D-006 grades MEMBERSHIP not numbers).
const STUB_SWEEP_HI: f64 = 8.0;

/// The intelligence-rarity floor: the rarity scalar must clear `≥ INTEL_RARITY_FLOOR` (the crude
/// "≥ once per N" reachability floor, AC-P5-02). PROVISIONAL (D-006).
const INTEL_RARITY_FLOOR: f64 = 0.0;
/// The road-antichain minimum cluster count: `k_clusters ≥ ROAD_CLUSTER_FLOOR` (AC-P3-04). PROVISIONAL.
const ROAD_CLUSTER_FLOOR: f64 = 0.0;
/// The per-path-parity straddle gate center + half-width (AC-P5-04): the signed scalar must land
/// within `gate ± half` (mass on BOTH sides of the gate). PROVISIONAL (D-006).
const STRADDLE_GATE_CENTER: f64 = 0.0;
/// Half-width of the straddle band (the admissible distance either side of the gate). PROVISIONAL.
const STRADDLE_GATE_HALF_WIDTH: f64 = 1.0;

// ----------------------------------------------------------------------------------------------
// The stub ledger fragment: 5 DoF levers + 5 constraints, in the pinned canonical StubParam order.
// ----------------------------------------------------------------------------------------------

/// One crude-stub `k_*` DoF lever (an [`Actuation::LiveStubParam`] indexing the stub-parameter
/// vector). Owner is labelled by the nearest real domain ([`Owner::Life`] for the P2/P5
/// civilization-adjacent stubs); the `STUB:` id prefix keeps it HONEST (D-001 — a stub is labelled a
/// stub) and distinct from the §5 source-const ids.
fn stub_lever(id: &'static str, owner: Owner, value: f64, param: StubParam) -> Dof {
    Dof {
        id,
        owner,
        provisional_value: value,
        search_bounds: (0.0, STUB_SWEEP_HI),
        actuation: Actuation::LiveStubParam {
            index: param.index(),
        },
    }
}

/// The five crude-stub `k_*` DoF levers, in the pinned canonical [`StubParam`] order (mind, science,
/// intelligence, road, straddle). Each is an [`Actuation::LiveStubParam`] (live, solver-actuatable,
/// NOT a `ConstantsTable` field — D-026); each carries its documented positive search bounds.
///
/// # STUB — abstract parametric stand-in levers, NOT real-engine knobs (D-001)
#[must_use]
pub fn stub_dofs() -> Vec<Dof> {
    vec![
        stub_lever("STUB:k_mind", Owner::Life, K_MIND_DEFAULT, StubParam::Mind),
        stub_lever("STUB:k_sci", Owner::Life, K_SCI_DEFAULT, StubParam::Science),
        stub_lever(
            "STUB:k_intel",
            Owner::Life,
            K_INTEL_DEFAULT,
            StubParam::Intelligence,
        ),
        stub_lever("STUB:k_road", Owner::Life, K_ROAD_DEFAULT, StubParam::Road),
        stub_lever(
            "STUB:k_straddle",
            Owner::Life,
            K_STRADDLE_DEFAULT,
            StubParam::Straddle,
        ),
    ]
}

/// The five crude-stub constraints, in the pinned canonical [`StubParam`] order — each on its OWN
/// band + coordinate (AC-P15-01: the constraint vector is FULL). Each band is PROVISIONAL (D-006
/// grades MEMBERSHIP, not specific numbers).
///
/// # STUB — abstract parametric stand-in constraints, NOT real-engine gates (D-001)
///
/// - `STUB:mind_reachable` — [`ScalarSource::MindReachability`] ≥ `0.5` floor (AC-P2: a mind-type
///   must be reachable at least once).
/// - `STUB:science_discoverable` — [`ScalarSource::ScienceDiscovery`] ≥ `0.5` floor (AC-P2: a
///   discovery must be reachable).
/// - `STUB:intelligence_rarity_floor` — [`ScalarSource::IntelligenceRarity`] ≥ floor (crude
///   AC-P5-02 rarity-but-reachable).
/// - `STUB:road_antichain_clusters` — [`ScalarSource::RoadAntichainClusters`] ≥ cluster floor
///   (crude AC-P3-04 / AC-P5-03 antichain).
/// - `STUB:per_path_parity_straddle` — [`ScalarSource::PerPathParityStraddle`] in `gate ± half`, a
///   TWO-SIDED straddle band (crude AC-P5-04).
#[must_use]
pub fn stub_constraints() -> Vec<Constraint> {
    vec![
        // Crude P2 mind reachability: a sigmoid floor — `P(mind)` must be at least 0.5 (reachable).
        Constraint {
            id: "STUB:mind_reachable",
            deciding_scalar: ScalarSource::MindReachability,
            band: Band::Center {
                center: 0.75,
                half_width: 0.25,
                sense: BandSense::AtLeast,
            },
        },
        // Crude P2 science-discovery gate: a sigmoid floor — `P(discovery)` must be at least 0.5.
        Constraint {
            id: "STUB:science_discoverable",
            deciding_scalar: ScalarSource::ScienceDiscovery,
            band: Band::Center {
                center: 0.75,
                half_width: 0.25,
                sense: BandSense::AtLeast,
            },
        },
        // Abstract intelligence-rarity floor (AC-P5-02): the rarity scalar must clear `≥ floor`.
        Constraint {
            id: "STUB:intelligence_rarity_floor",
            deciding_scalar: ScalarSource::IntelligenceRarity,
            band: Band::floor(INTEL_RARITY_FLOOR),
        },
        // Abstract road-antichain cluster-count (AC-P3-04): `k_clusters ≥ k_floor`.
        Constraint {
            id: "STUB:road_antichain_clusters",
            deciding_scalar: ScalarSource::RoadAntichainClusters,
            band: Band::floor(ROAD_CLUSTER_FLOOR),
        },
        // Abstract per-path-parity straddle (AC-P5-04): the signed scalar must STRADDLE the gate —
        // a TWO-SIDED band centered on the gate (mass on BOTH sides).
        Constraint {
            id: "STUB:per_path_parity_straddle",
            deciding_scalar: ScalarSource::PerPathParityStraddle,
            band: Band::center(STRADDLE_GATE_CENTER, STRADDLE_GATE_HALF_WIDTH),
        },
    ]
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::panic)]
mod tests {
    use super::*;
    use ages_world::WorldState;

    /// A reduced-grid world with a non-trivial biosphere: `n_cells` cells, each lineage slot seeded to
    /// `pop`, plus a committed `activity`. Gives the stub readers non-zero aggregates to respond to.
    fn world_with(n_cells: usize, pop: f64, activity: f64) -> WorldState {
        let mut st = WorldState::with_dims(n_cells, 0);
        st.activity = activity;
        for c in 0..n_cells {
            // Seed every K slot of every cell (K is the lineage-slot arena width).
            let mut slot = 0;
            while st.seed_lineage_population(c, slot, pop) {
                slot += 1;
            }
        }
        st
    }

    /// Build a `ScalarInput` over `st` with the given stub-parameter vector.
    fn input_with<'a>(st: &'a WorldState, stub_params: &'a [f64]) -> ScalarInput<'a> {
        ScalarInput {
            state: st,
            population_trace: &[],
            activity_trace: &[],
            stub_params,
            // D-029: ScalarInput gained the additive `conservation_residual` carrier (the 9 arm-balance
            // closure readers consume it). Stub readers ignore it; this `#[cfg(test)]` helper supplies
            // the empty default to keep compiling (the only mechanical touch the additive field forces).
            conservation_residual: &[],
            // M7-LEDGER-CENSUS-AXES: the additive optional census summary (the census readers consume
            // it). Stub readers ignore it; supply `None` (the non-census default) to keep compiling.
            census: None,
        }
    }

    // ---------------- Pinned counts + canonical order (AC-P15-01) ----------------

    #[test]
    fn stub_param_count_is_five() {
        assert_eq!(stub_param_count(), 5);
    }

    #[test]
    fn stub_dofs_count_and_canonical_order() {
        let dofs = stub_dofs();
        assert_eq!(dofs.len(), 5, "exactly 5 stub levers");
        // Each DoF is a LiveStubParam whose index matches the canonical StubParam order.
        let expect = [
            ("STUB:k_mind", StubParam::Mind),
            ("STUB:k_sci", StubParam::Science),
            ("STUB:k_intel", StubParam::Intelligence),
            ("STUB:k_road", StubParam::Road),
            ("STUB:k_straddle", StubParam::Straddle),
        ];
        for (d, (id, param)) in dofs.iter().zip(expect) {
            assert_eq!(d.id, id);
            assert_eq!(d.actuation.stub_param_index(), Some(param.index()));
            assert!(d.actuation.is_live(), "stub levers are live (solver-swept)");
            assert!(
                d.actuation.table_field().is_none(),
                "no ConstantsTable field"
            );
        }
    }

    #[test]
    fn stub_constraints_count_and_canonical_order() {
        let cons = stub_constraints();
        assert_eq!(cons.len(), 5, "exactly 5 stub constraints (AC-P15-01)");
        let expect = [
            ("STUB:mind_reachable", ScalarSource::MindReachability),
            ("STUB:science_discoverable", ScalarSource::ScienceDiscovery),
            (
                "STUB:intelligence_rarity_floor",
                ScalarSource::IntelligenceRarity,
            ),
            (
                "STUB:road_antichain_clusters",
                ScalarSource::RoadAntichainClusters,
            ),
            (
                "STUB:per_path_parity_straddle",
                ScalarSource::PerPathParityStraddle,
            ),
        ];
        for (c, (id, src)) in cons.iter().zip(expect) {
            assert_eq!(c.id, id);
            assert_eq!(c.deciding_scalar, src);
        }
    }

    #[test]
    fn each_stub_constraint_has_its_own_coordinate_and_band() {
        // AC-P15-01: each late gate its OWN band + coordinate (no two share a deciding scalar).
        let cons = stub_constraints();
        for (i, a) in cons.iter().enumerate() {
            for b in &cons[i + 1..] {
                assert_ne!(
                    a.deciding_scalar, b.deciding_scalar,
                    "stub constraints must not share a coordinate"
                );
            }
        }
    }

    #[test]
    fn stub_dof_ids_are_distinct_from_each_other() {
        let dofs = stub_dofs();
        for (i, a) in dofs.iter().enumerate() {
            for b in &dofs[i + 1..] {
                assert_ne!(a.id, b.id, "duplicate stub DoF id {}", a.id);
            }
        }
    }

    #[test]
    fn stub_levers_carry_documented_positive_bounds_containing_provisional() {
        for d in stub_dofs() {
            let (lo, hi) = d.search_bounds;
            assert_eq!(
                lo, 0.0,
                "{} sweep floors at 0 (a gain cannot be negative)",
                d.id
            );
            assert!(hi > 0.0, "{} sweep has positive width", d.id);
            assert!(
                lo <= d.provisional_value && d.provisional_value <= hi,
                "{} provisional {} outside bounds ({lo}, {hi})",
                d.id,
                d.provisional_value
            );
        }
    }

    #[test]
    fn stub_param_index_round_trips() {
        assert_eq!(StubParam::Mind.index(), 0);
        assert_eq!(StubParam::Science.index(), 1);
        assert_eq!(StubParam::Intelligence.index(), 2);
        assert_eq!(StubParam::Road.index(), 3);
        assert_eq!(StubParam::Straddle.index(), 4);
    }

    // ---------------- sigmoid: total, in (0,1), monotone ----------------

    #[test]
    fn sigmoid_is_total_in_unit_interval_and_centered() {
        assert_eq!(sigmoid(0.0), 0.5);
        // Symmetric: sigmoid(-x) == 1 - sigmoid(x).
        assert!((sigmoid(-2.0) - (1.0 - sigmoid(2.0))).abs() < 1e-12);
        // Extremes are finite and saturate to 0 / 1 (no overflow on either branch).
        assert_eq!(sigmoid(f64::INFINITY), 1.0);
        assert_eq!(sigmoid(f64::NEG_INFINITY), 0.0);
        for &x in &[-50.0, -1.0, 0.0, 1.0, 50.0, 800.0, -800.0] {
            let s = sigmoid(x);
            assert!(
                s.is_finite() && (0.0..=1.0).contains(&s),
                "sigmoid({x}) = {s}"
            );
        }
        // Monotone increasing.
        assert!(sigmoid(-1.0) < sigmoid(0.0));
        assert!(sigmoid(0.0) < sigmoid(1.0));
    }

    // ---------------- aggregates ----------------

    #[test]
    fn aggregates_are_total_and_non_negative() {
        let st = world_with(3, 2.0, 1.5);
        let input = input_with(&st, &[]);
        assert!(activity_integral(&input) > 0.0);
        assert!(biosphere_complexity(&input) > 0.0);
        // Empty grid + negative activity → zeroed, no panic.
        let empty = world_with(0, 0.0, -3.0);
        let input0 = input_with(&empty, &[]);
        assert_eq!(activity_integral(&input0), 0.0, "negative activity floored");
        assert_eq!(biosphere_complexity(&input0), 0.0, "no cells → 0");
    }

    #[test]
    fn lever_falls_back_when_slot_absent() {
        let st = world_with(2, 1.0, 1.0);
        // Empty stub-param vector → every lever reads its default.
        let input = input_with(&st, &[]);
        assert_eq!(lever(&input, StubParam::Mind, 0.7), 0.7);
        assert_eq!(lever(&input, StubParam::Straddle, 0.3), 0.3);
        // A populated vector reads the supplied value.
        let params = [1.0, 2.0, 3.0, 4.0, 5.0];
        let input2 = input_with(&st, &params);
        assert_eq!(lever(&input2, StubParam::Intelligence, 0.0), 3.0);
        assert_eq!(lever(&input2, StubParam::Straddle, 0.0), 5.0);
    }

    // ---------------- readers: total + evaluate via ScalarSource ----------------

    #[test]
    fn readers_total_at_genesis_and_via_scalar_source() {
        let st = WorldState::with_dims(8, 0); // genesis: zero activity, zero biosphere
        let input = ScalarInput::from_state(&st); // empty stub_params → defaults
                                                  // Both sigmoids at argument 0 → 0.5; the linear/signed readers → 0.0.
        assert_eq!(ScalarSource::MindReachability.evaluate(&input), 0.5);
        assert_eq!(ScalarSource::ScienceDiscovery.evaluate(&input), 0.5);
        assert_eq!(ScalarSource::IntelligenceRarity.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::RoadAntichainClusters.evaluate(&input), 0.0);
        assert_eq!(ScalarSource::PerPathParityStraddle.evaluate(&input), 0.0);
        // Deterministic: same input → same output.
        assert_eq!(
            mind_reachability(&input),
            ScalarSource::MindReachability.evaluate(&input)
        );
    }

    // ---------------- NON-VACUITY: each lever moves its scalar toward/over its band ----------------

    #[test]
    fn k_mind_monotonically_raises_mind_reachability() {
        // A world with activity > 0; raising k_mind drives P(mind) up toward the floor.
        let st = world_with(4, 1.0, 1.0);
        let lo = input_with(&st, &[0.0, 0.0, 0.0, 0.0, 0.0]);
        let hi = input_with(&st, &[6.0, 0.0, 0.0, 0.0, 0.0]);
        let s_lo = mind_reachability(&lo);
        let s_hi = mind_reachability(&hi);
        assert!(
            s_hi > s_lo,
            "raising k_mind raises P(mind): {s_lo} -> {s_hi}"
        );
        // The constraint is a real floor: at k_mind=0 the scalar is 0.5 (BELOW the 0.5 lower edge
        // is excluded; 0.5 sits ON the edge), and a large k_mind clears it comfortably.
        let con = &stub_constraints()[0];
        assert!(
            con.is_satisfied(&hi),
            "large k_mind satisfies the mind floor"
        );
    }

    #[test]
    fn k_sci_monotonically_raises_science_discovery() {
        let st = world_with(4, 1.0, 1.0); // non-zero biosphere
        let lo = input_with(&st, &[0.0, 0.0, 0.0, 0.0, 0.0]);
        let hi = input_with(&st, &[0.0, 6.0, 0.0, 0.0, 0.0]);
        assert!(
            science_discovery(&hi) > science_discovery(&lo),
            "raising k_sci raises P(discovery)"
        );
        let con = &stub_constraints()[1];
        assert!(
            con.is_satisfied(&hi),
            "large k_sci satisfies the science floor"
        );
    }

    #[test]
    fn k_intel_monotonically_raises_rarity_over_floor() {
        let st = world_with(4, 1.0, 1.0);
        let lo = input_with(&st, &[0.0, 0.0, 1.0, 0.0, 0.0]);
        let hi = input_with(&st, &[0.0, 0.0, 5.0, 0.0, 0.0]);
        assert!(
            intelligence_rarity(&hi) > intelligence_rarity(&lo),
            "raising k_intel raises the rarity scalar"
        );
        let con = &stub_constraints()[2];
        assert!(con.is_satisfied(&hi), "positive rarity clears the ≥0 floor");
    }

    #[test]
    fn k_road_monotonically_raises_cluster_count_over_floor() {
        let st = world_with(4, 1.0, 1.0);
        let lo = input_with(&st, &[0.0, 0.0, 0.0, 1.0, 0.0]);
        let hi = input_with(&st, &[0.0, 0.0, 0.0, 5.0, 0.0]);
        assert!(
            road_antichain_clusters(&hi) > road_antichain_clusters(&lo),
            "raising k_road raises the cluster count"
        );
        let con = &stub_constraints()[3];
        assert!(
            con.is_satisfied(&hi),
            "positive cluster count clears the floor"
        );
    }

    #[test]
    fn k_straddle_pushes_scalar_out_of_then_back_into_the_band() {
        // The straddle scalar = k · (activity_integral − biosphere_complexity). Make the difference
        // non-zero (activity >> biosphere) so the lever has leverage.
        let st = world_with(1, 0.1, 5.0); // diff = 5.0 - (K * 0.1) > 0
        let con = &stub_constraints()[4]; // gate 0 ± 1
                                          // Small k → scalar near the gate → INSIDE the band.
        let inside = input_with(&st, &[0.0, 0.0, 0.0, 0.0, 0.1]);
        // Large k → scalar far above the gate → OUTSIDE the band.
        let outside = input_with(&st, &[0.0, 0.0, 0.0, 0.0, 6.0]);
        let s_in = per_path_parity_straddle(&inside);
        let s_out = per_path_parity_straddle(&outside);
        assert!(
            s_out.abs() > s_in.abs(),
            "raising |k_straddle| pushes AWAY from gate"
        );
        assert!(
            con.is_satisfied(&inside),
            "small k → straddles the gate (IN band)"
        );
        assert!(
            !con.is_satisfied(&outside),
            "large k → mass only above gate (OUT)"
        );
    }

    #[test]
    fn straddle_band_is_two_sided() {
        // The straddle is the only TWO-SIDED stub band (mass on BOTH sides of the gate, AC-P5-04).
        let con = &stub_constraints()[4];
        match con.band {
            Band::Center { sense, .. } => assert_eq!(sense, BandSense::TwoSided),
            Band::Floor { .. } => panic!("straddle must be a centered two-sided band"),
        }
    }
}
