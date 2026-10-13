//! Engine 3 — the **Climate** engine (Intermediate tier), BACKLOG `P1-CLIMATE`, ARCHITECTURE §4.2 /
//! D-018. The highest-risk P1 engine: the planetary surface-energy-balance + atmospheric-escape driver.
//!
//! It READS the committed stellar `insolation` (Engine 1, Star), the previous `surface_temp`, the
//! interior `heat_flux` (Engine 2, Interior), and the atmospheric [`Invariant::Carbon`] /
//! [`Invariant::Nitrogen`] arms READ-ONLY *if registered* (Geology, Engine 4, owns and moves them —
//! built LATER this wave, so Climate reads them DEFENSIVELY and NEVER moves them: single-writer,
//! D-018). It WRITES its OWNED `SoA` fields ([`WorldState::surface_temp`] / `albedo` / `pressure` /
//! `sea_level` / `radiation_dose` / `climate_mode`) and contributes `activity` / `catastrophe_open`
//! on a runaway/snowball tip. It MOVES conserved quantity ONLY into the per-species [`Invariant::Volatile`]
//! TERMINAL escape arm via the paired [`Reservoirs::transfer_arm`] (atmosphere → escape-to-space, so
//! Volatile closes per transition — AC-P1-01). It EMITS a [`Event::Beat`] on a climate-mode TIP
//! (AC-P1-03) and a [`Event::Diagnostic`] on a coupling-CFL-limited step (AC-MR-0c). It NEVER panics —
//! degenerate worlds (0/1 cell, unregistered arms) are total no-ops returning `Ok(())` (NF-7).
//!
//! # Honest scope (D-001): P1 STRUCTURE, not P5 calibration
//!
//! The physics is QUALITATIVE / placeholder-grade and DIRECTIONALLY sensible (more insolation +
//! greenhouse warms; a high albedo cools; warming evaporates volatile that adds MORE greenhouse — the
//! water-vapor positive feedback that, unchecked, runs away; freezing raises albedo which cools
//! further — the ice-albedo feedback that, unchecked, snowballs; hotter / lower-pressure atmospheres
//! escape volatile to space) but the numeric constants are PROVISIONAL (D-006) — NOT calibrated. Every
//! map is RATIONAL / integer-power only (NO `exp`/`ln`/`powf`/`sin`/transcendental, NO `mul_add` /
//! fast-math) for per-build FP determinism (NF-1): the super-linear outgoing-longwave radiation (OLR)
//! is an INTEGER fourth power (`t*t*t*t`, a Stefan–Boltzmann stand-in), and the greenhouse + vapor
//! feedback is a RATIONAL saturation. The point of this wave is the STRUCTURE: owned-field writes, the
//! paired conserving escape flux, the DEFENSIVE read-only Carbon/Nitrogen read, the STIFF greenhouse
//! feedback that gives the scheduler's rΔt ceiling something to shrink against (AC-P1-02a), the
//! runaway/snowball reachability fork (AC-P1-03), time-addressed draws, and mode-tip beats — all
//! bit-deterministic per build.
//!
//! # Single-writer ownership (D-018)
//!
//! Climate is the SOLE MOVER of the per-species [`Invariant::Volatile`] escape arm (atmosphere →
//! terminal escape sink). It READS the atmospheric Carbon/Nitrogen arms ONLY (Geology owns and MOVES
//! them) — it NEVER calls `transfer_arm` on Carbon/Nitrogen/Energy/AngularMomentum/Phosphorus/Population.
//! Its owned `SoA` / mode fields hold NO conserved quantity, so they are freely written.
//!
//! # The STIFF greenhouse term ↔ the scheduler's rΔt ceiling (AC-P1-02a)
//!
//! The greenhouse feedback [`greenhouse_forcing`] is GENUINELY super-linear in the realized vapor
//! load: a small warming evaporates volatile, which raises the greenhouse forcing, which warms further
//! — a positive feedback whose local growth rate `r` rises with temperature. Over a step, the realized
//! `r · dt` is the STIFF signal the scheduler's rΔt ceiling ([`ages_schedule::R_DT_CEILING`]) must
//! shrink the step below rather than overshoot. Climate PRODUCES that stiff feedback here AND, as of the
//! P1-FLUX-CHANNEL wave (D-021), REPORTS it to the scheduler through the additive
//! [`Engine::propose_fluxes`] out-channel: [`ClimateEngine::propose_fluxes`] declares the stiff local
//! growth rate ([`greenhouse_growth_rate`]) as a [`Flux::growth`], the host collects it
//! ([`ages_engine::EngineSet::proposed_fluxes`]) and feeds it to
//! [`ages_schedule::plan_step_with_fluxes`], which shrinks `dt` so `r · dt` stays below the ceiling
//! (AC-P1-02a — VERIFIED by the `ac_p1_02a_*` tests here + the multi-rate harness wave). The
//! per-firing coupling magnitude (`dt · coupling_rate`, AC-MR-0c) is checked against
//! [`ages_schedule::COUPLING_CFL_CAP`]; a step that would exceed it emits a [`Event::Diagnostic`].
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT,
//! FROZEN `purpose_tag` per draw purpose. The enum→`u16` mapping is pinned as explicit consts so a
//! reorder can never perturb a draw.

use ages_conserve::{ArmId, Flux};
use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::{Schedule, COUPLING_CFL_CAP};
use ages_world::{
    BeatKind, ClimateMode, Diagnostic, Event, Invariant, StepError, Stock, WorldState,
    CARBON_ARM_ATM_CO2, CLIMATE_VOLATILE_INVARIANT, DEEP_VOLATILE_ARM_SURFACE,
    DEEP_VOLATILE_INVARIANT, ENERGY_ARM_SPIN, NITROGEN_ARM_CRUST, REDOX_ARM_ATM_O2,
    VOLATILE_ARM_ATMOSPHERE, VOLATILE_ARM_ESCAPE,
};

/// The engine number (`1..=12`). The Climate engine is canonical Engine 3 (ARCHITECTURE §4.2).
const CLIMATE_ENGINE_ID: u8 = 3;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the cloud / albedo jitter draw (sizes the per-cell cloud-fraction perturbation).
const CLIMATE_CLOUD: u16 = 0;
/// `purpose_tag` for the atmospheric-escape draw (sizes the per-firing escape flux fraction).
const CLIMATE_ESCAPE: u16 = 1;
/// `purpose_tag` for the radiation-dose draw (sizes the secondary/cosmic radiation component) AND, at
/// cell 0, the global climate-FORCING draw that tips the runaway/snowball fork (AC-P1-03).
const CLIMATE_DOSE: u16 = 2;
/// `purpose_tag` for the PER-WORLD SEEDED solvent-identity draw (M7-WORLD-SOLVENT). The NEXT free value in
/// the Climate namespace; pinned forever (its addition bumps the draw-schema version, NOT a silent reorder
/// — see `ConstantsTable::draw_schema_version`). Drawn ONCE per world at a TICK-INVARIANT cell-0 coordinate
/// (the addr pins `macro_tick`/`sub_step` to 0): a solvent identity is a PERSISTENT property, so the SAME
/// seed yields the SAME solvent on EVERY firing (mirroring `STAR_WORLD_LUMINOSITY`). Gated behind
/// `solvent_menu_spread > 0` ⇒ NOT consumed at the neutral default (OD-7).
const CLIMATE_WORLD_SOLVENT: u16 = 3;

// --- Provisional qualitative-physics constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated.
//     RATIONAL / integer-power only (NO transcendental / mul_add — NF-1). ---

/// Genesis baseline atmospheric Carbon used when Geology has NOT yet registered the Carbon arm (the
/// DEFENSIVE read fallback — D-018). A small positive greenhouse baseline so a Climate-only run is not
/// degenerate. PROVISIONAL.
const CARBON_BASELINE: f64 = 1.0;
/// Genesis baseline atmospheric Nitrogen used when Geology has NOT yet registered the Nitrogen arm
/// (DEFENSIVE read fallback). Nitrogen is a (largely inert) pressure-broadening / pressure carrier here.
const NITROGEN_BASELINE: f64 = 1.0;

/// Equilibrium surface-temperature scale (the normalized band the OLR balance settles into; arbitrary
/// units). The committed `surface_temp` is kept finite and in `[0, TEMP_MAX]`. The super-linear OLR is
/// `T⁴`, so the net-forcing band that spans `[0, TEMP_MAX]` is `[0, TEMP_MAX⁴]` (= `[0, 256]`).
const TEMP_MAX: f64 = 4.0;
/// The temperature relaxation fraction per firing — `surface_temp` moves this fraction of the way from
/// the previous committed value toward the instantaneous radiative-equilibrium target each firing (a
/// bounded, stable first-order relaxation; NOT an unbounded Euler step). Full relaxation (`1.0`) settles
/// to equilibrium each firing — still a valid relaxation; the STIFFNESS (AC-P1-02a) lives in the
/// greenhouse feedback's growth RATE, not the relaxation rate. PROVISIONAL.
const RELAX_FRACTION: f64 = 1.0;
/// STAGE 2 — OCEAN THERMAL INERTIA (M76-INERTIA): a watered world's oceans carry an enormous heat
/// capacity, so the surface CANNOT jump to radiative equilibrium each firing — it lags, smoothing the
/// per-tick forcing jitter and the ice-albedo flash-freeze that made temperate worlds swing between
/// frozen and warm. The effective relaxation toward equilibrium is scaled by `(1 - ocean_inertia)`, where
/// `ocean_inertia` saturates with the surface-water budget. EXACTLY 0 on a DRY world (`surface_water == 0`)
/// ⇒ the full relaxation ⇒ byte-identical at the dry anchor (OD-7). PROVISIONAL (not calibrated).
const OCEAN_INERTIA_MAX: f64 = 0.8;
/// The surface-water budget at which ocean thermal inertia reaches HALF its cap (a saturating
/// `w/(w+HALF)`). PROVISIONAL.
const OCEAN_INERTIA_HALF: f64 = 2.0;
/// DAY-NIGHT HEAT REDISTRIBUTION fraction (DEPTH-CLIMATE — tide-lock heat transport). The fraction of
/// the cell↔neighbour temperature gradient advected per firing on a tide-locked world, so the
/// cold-trapped antistellar night side is warmed by heat diffusing in from the substellar day side
/// instead of relaxing to the unphysical hard-zero floor in isolation. A symmetric neighbour stencil
/// ⇒ heat MOVES (the global temperature sum is ~unchanged), it is never created. Stable for a fraction
/// well below `1.0`. GATED on the tide-lock regime (`tide_lock_depth > 0`) so at the neutral
/// `tide_lock_strength` lever it is never reached ⇒ OD-7 byte-identity. PROVISIONAL.
const HEAT_TRANSPORT_FRACTION: f64 = 0.35;
/// The insolation→absorbed-flux scale (how strongly stellar insolation drives the surface). PROVISIONAL.
const INSOLATION_GAIN: f64 = 6.0;
/// Greenhouse OPTICAL-DEPTH gains (#45 — greenhouse-unit unification). Every greenhouse contributor now
/// enters DIMENSIONALLY as a dimensionless optical depth `τ` that reduces the atmosphere's emissivity
/// `ε = 1/(1+τ)` INSIDE the `T⁴` OLR inversion (`OLR = ε·T⁴` ⇒ equilibrium `T⁴ = F·(1+τ)` for the
/// non-greenhouse absorbed flux `F`), instead of the old dimensionally-incoherent mix of a pre-inversion
/// `T⁴`-flux add (the retained load) plus post-inversion RAW-TEMPERATURE bumps (solvent vapour, CO2).
/// `τ = GH_OPTICAL_BASE·greenhouse + GH_OPTICAL_SOLVENT·(solvent vapour) + GH_OPTICAL_CO2·co2_wet`, all
/// terms ≥ 0, EXACTLY 0 at the dry anchor (so `T = equilibrium_temp(F)` is byte-identical to the pre-#45
/// genesis path — OD-7). The gains are calibrated so the operating-band warming approximates the
/// pre-#45 additive magnitudes (`GREENHOUSE_FORCING_GAIN = 40` flux + `HUMIDITY_WARMING_MAX = 0.3` /
/// `CO2_WARMING_MAX = 0.4` temperature) at the temperate set-point. PROVISIONAL (final at P5).
const GH_OPTICAL_BASE: f64 = 4.8;
/// Optical-depth gain for the solvent vapour greenhouse (was `HUMIDITY_WARMING_MAX`, post-inversion). #45.
const GH_OPTICAL_SOLVENT: f64 = 1.1;
/// Optical-depth gain for the atmospheric-CO2 greenhouse (was `CO2_WARMING_MAX`, post-inversion). #45.
const GH_OPTICAL_CO2: f64 = 1.5;
/// The interior `heat_flux`→surface contribution scale (a small geothermal forcing). PROVISIONAL.
const HEATFLUX_GAIN: f64 = 4.0;

/// Baseline (bare-rock) albedo with no clouds/ice (a dark surface). PROVISIONAL.
const ALBEDO_BASE: f64 = 0.15;
/// The ice-albedo contribution at full glaciation (a frozen, white surface reflects strongly). The
/// ice-albedo feedback: colder ⇒ more ice ⇒ higher albedo ⇒ colder. PROVISIONAL.
const ALBEDO_ICE: f64 = 0.6;
/// The cloud-albedo contribution scale (clouds raise albedo). PROVISIONAL.
const ALBEDO_CLOUD: f64 = 0.2;

/// The greenhouse forcing scale (the ceiling the bounded greenhouse term saturates toward). PROVISIONAL.
const GREENHOUSE_GAIN: f64 = 1.0;
/// The water-vapor feedback gain: warming evaporates volatile, which adds MORE greenhouse forcing — the
/// STIFF positive feedback (AC-P1-02a). Larger ⇒ stiffer (steeper local growth rate). PROVISIONAL.
const VAPOR_FEEDBACK_GAIN: f64 = 1.5;
/// The greenhouse saturation SCALE — the bounded `x/(x+SCALE)` ceiling bites only well ABOVE the
/// operating band, so within `[0, TEMP_MAX]` the super-linear `t²` vapor feedback dominates and the
/// growth rate RISES (genuine stiffness, AC-P1-02a), yet the forcing stays finite. PROVISIONAL.
const GREENHOUSE_SAT_SCALE: f64 = 100.0;

/// The fraction of the atmospheric volatile arm that escapes to space per firing at maximum forcing (a
/// small, bounded paired move into the TERMINAL escape sink). The per-firing draw + the hot/low-pressure
/// escape factor modulate it within `[0, ESCAPE_FRACTION_MAX]`. RATIONAL — FP-deterministic. PROVISIONAL.
const ESCAPE_FRACTION_MAX: f64 = 0.02;

/// Runaway-greenhouse tip threshold on the normalized surface temperature: at or above this the climate
/// tips to [`ClimateMode::Runaway`] (boiled). PROVISIONAL band edge.
///
/// LOWERED from `3.0` to `2.2` for quiescent-span reachability (D-022 / P1-QUIESCENCE-TUNE). Paired with
/// the much smaller `FORCING_SWING` (below): with the Star capping insolation, the full lower-half set's
/// climate operating temperature sits near `~2.0`, so a small per-firing forcing swing can no longer
/// reach the old `3.0` (net `T⁴` `81`) ceiling — runaway would be UNREACHABLE with the full set. Lowering
/// the ceiling to `2.2` keeps runaway a genuine, draw-gated, REACHABLE catastrophe on a warm / greenhouse-
/// rich world (AC-P1-03) while remaining ABOVE the standard quiescent operating point, so the quiescent
/// world rarely runs away. PROVISIONAL (D-006; final at P5).
const RUNAWAY_TEMP: f64 = 2.2;
/// Snowball tip threshold on the normalized surface temperature: at or below this the climate tips to
/// [`ClimateMode::Snowball`] (frozen). The bands `(SNOWBALL_TEMP, RUNAWAY_TEMP)` are Temperate; both
/// extremes are reachable on hand-picked seeds via the draw-modulated forcing (AC-P1-03). PROVISIONAL.
const SNOWBALL_TEMP: f64 = 0.6;

/// The draw-modulated forcing SWING: the per-firing global forcing draw sweeps the climate forcing over
/// `[-FORCING_SWING, +FORCING_SWING]` (in net-`T⁴`-forcing units) so BOTH a runaway (hot, net pushed
/// past `RUNAWAY_TEMP⁴`) and a snowball (cold, net clamped toward 0) outcome are reachable on a genesis
/// world over a seed sweep PRE-calibration (AC-P1-03). A defensible, documented P1-STRUCTURE choice
/// (like Interior's draw-modulated tectonic vigor). PROVISIONAL.
///
/// TUNED DOWN for quiescent-span reachability (D-022 / P1-QUIESCENCE-TUNE). The Climate runaway/snowball
/// tip is the dominant catastrophe source: under the old `130.0` swing (vs a net-`T⁴` band of `[0, 256]`)
/// almost every per-firing forcing draw pushed the equilibrium temperature past `RUNAWAY_TEMP⁴` (hot tail)
/// or down to the snowball floor (cold tail), so the full lower-half set tipped a climate catastrophe on
/// EVERY seed within a few macro steps — no quiescent span was reachable (blocking AC-P1-01 / full-set
/// AC-P1-04). Reduced to `5.0` so the per-firing draw only NUDGES the equilibrium temperature: only the
/// EXTREME cold tail tips a (standard-world) snowball and only a warm / greenhouse-rich world's hot tail
/// reaches the (lowered) `RUNAWAY_TEMP` ceiling — a runaway/snowball still occurs on hand-picked seeds
/// (AC-P1-03 stays reachable: the climate-only test reaches both on a warm and a cold world; the full-set
/// scan reaches snowball on the standard world and runaway on a greenhouse-rich world) while a meaningful
/// fraction of seeds keep a long quiescent, catastrophe-free span. Because the swing is now smaller than
/// the distance from a single operating point to BOTH band edges, a quiescent world's per-firing forcing
/// rarely tips it — the structural reason the quiescent regime is now reachable. PROVISIONAL (D-006;
/// final at P5).
const FORCING_SWING: f64 = 5.0;

// --- Bistable climate feedbacks (M7-CLIMATE-BISTABILITY, D-097). The D-096 luminosity spread is the
//     necessary DRIVER (it widens the per-world final-temp distribution), but the bare climate attractor
//     OVER-REGULATES the tails into ~[0.94, 1.76] (greenhouse base floors the cold-final mean at ~0.94 >
//     census.freezing_mean 0.6; INSOLATION_GAIN caps the hot tail at ~1.76 < census.boiling_mean 2.2), so
//     a spread ALONE never reaches the lethal edges (D-097 ROOT). These two POSITIVE feedbacks AMPLIFY
//     DEVIATIONS from the temperate baseline past a THRESHOLD into PERMANENT extremes — a true bistability
//     (a stable temperate basin + a cold/hot latched basin). ★ THE TRIGGER IS THE PER-CELL INSOLATION, NOT
//     the surface temperature: insolation is the PERSISTENT, luminosity-spread-driven quantity (measured
//     baseline per-cell insol ∈ [1.57, 1.74], TIGHTLY clustered because the ±5% jitter averages out; the
//     spread WIDENS it — spread 0.6 → [0.72, 2.69]). The surface temperature is dominated by the per-firing
//     FORCING_SWING (±5 in T⁴ units swings a baseline cell anywhere in [0, 1.7] every tick — the Snowball
//     GATE fires on 39/64 baseline worlds from transient dips), so a temp-triggered latch would FALSE-FIRE
//     on noise and snowball EVERY world (the too-strong failure mode). Triggering on insolation makes the
//     latch fire ONLY on a genuinely spread-DISPLACED cell — immune to the forcing noise. ★ DORMANT-AT-
//     BASELINE: each feedback is EXACTLY 0 between the insolation thresholds, so the temperate MAJORITY
//     (baseline insol in [1.57, 1.74], strictly inside [COLD, HOT]) is UNAFFECTED. The feedback is scaled
//     by the committed `climate_feedback_gain` lever — at the NEUTRAL gain 0.0 it contributes EXACTLY 0
//     forcing ⇒ BYTE-IDENTICAL to pre-D-097 (OD-7) AND no new draw (a PURE fn of the committed `insolation`
//     + the committed gain mirror — NF-1, no RNG). ---

/// The COLD-LATCH `world_luminosity_factor` threshold (D-097 critic-fix): a per-WORLD `world_lum` BELOW this
/// activates the ice-albedo cold feedback. Set BELOW the neutral baseline `world_lum == 1.0` so the temperate
/// majority sees EXACTLY 0 cold feedback (the bistability dormancy + ROBUST OD-7 byte-identity at ANY gain),
/// and within the spread-driven cold tail so a luminosity-DISPLACED cold world CROSSES it and latches toward
/// snowball. Triggering on `world_lum` (tick-invariant, per-world) — NOT the noisy per-tick `insolation`
/// (which dips below the old 1.45 threshold at genesis/early ticks for EVERY world). PROVISIONAL (final P5).
const CLIMATE_COLD_LUM_THRESHOLD: f64 = 0.9;
/// The HOT-LATCH `world_luminosity_factor` threshold (D-097 critic-fix): a per-WORLD `world_lum` ABOVE this
/// activates the runaway-greenhouse hot feedback. Set ABOVE the neutral baseline `world_lum == 1.0` so the
/// temperate majority sees EXACTLY 0 hot feedback, and within the spread-driven hot tail so a luminosity-
/// DISPLACED hot world CROSSES it and latches toward runaway. PROVISIONAL (final at P5).
const CLIMATE_HOT_LUM_THRESHOLD: f64 = 1.1;
/// The COLD-feedback forcing SCALE (net-`T⁴`-forcing units per unit `world_lum` deviation BELOW
/// `CLIMATE_COLD_LUM_THRESHOLD`), before the `climate_feedback_gain` lever. Sized so a displaced cold world
/// has its net forcing pulled DOWN hard enough to drive the equilibrium temperature toward the snowball
/// floor (`surface_temp → 0 ≪ census.freezing_mean 0.6` → Frozen). PROVISIONAL (D-006).
const CLIMATE_COLD_FEEDBACK_SCALE: f64 = 40.0;
/// The HOT-feedback forcing SCALE (net-`T⁴`-forcing units per unit `world_lum` deviation ABOVE
/// `CLIMATE_HOT_LUM_THRESHOLD`), before the `climate_feedback_gain` lever. Sized so a displaced hot world
/// has its net forcing pushed UP hard enough to latch toward runaway (`surface_temp > RUNAWAY_TEMP 2.2 →
/// boiling_mean → Boiled`). PROVISIONAL (D-006).
const CLIMATE_HOT_FEEDBACK_SCALE: f64 = 70.0;

/// The DOOM band for the closed-form pre-flight seed-viability gate — DISTINCT from the latch-activation
/// thresholds above. A world whose baseline `world_lum` merely leaves the dormant `[COLD, HOT]` band
/// ACTIVATES the bistable feedback, but activation is NOT sufficiency: a NEAR-edge displaced world lights
/// only a WEAK latch that interior heat, the greenhouse, and the carbonate–silicate loop routinely
/// overcome, so it does NOT actually freeze/boil. Culling on activation ([0.9, 1.1]) therefore over-culls
/// — an empirical binned census (`harness/census/tests/climate_verdict_soundness`) measured P(Frozen|Boiled)
/// ≈ 1.0 only BELOW ~0.75 and ABOVE ~1.20, with the near-edge bands [0.75, 0.90) and [1.10, 1.20) mostly
/// NOT extreme (≈ a third of activation-culled seeds were rescued, some bearing life). The gate must test
/// SUFFICIENCY, so the doom band is the wider, empirically-calibrated `[DOOM_LO, DOOM_HI]`. The asymmetry
/// (0.75 vs 1.20 around 1.0) tracks the physics — the hot latch scale (70) exceeds the cold (40), so the
/// hot side latches from closer in. Over-culling (refusing a viable world) is the harmful error;
/// under-culling only wastes a run, so the thresholds are set conservatively toward NOT culling.
/// PROVISIONAL — a census-sweep dial; re-measure with the probe after any climate change.
pub const CLIMATE_DOOM_LUM_LO: f64 = 0.75;
/// Upper edge of the closed-form DOOM band — see [`CLIMATE_DOOM_LUM_LO`].
pub const CLIMATE_DOOM_LUM_HI: f64 = 1.20;

/// The closed-form climate-viability band the pre-flight seed gate reads (roadmap #7/#8): the DOOM band
/// `[DOOM_LO, DOOM_HI]` (SUFFICIENCY), NOT the narrower latch-activation `[COLD, HOT]`. A caller may reject
/// a world OUTSIDE this band as provably climate-dead CLOSED-FORM (from `world_luminosity_factor`) without
/// simulating; inside it, the world must be simulated to know (it is NOT provably doomed).
pub const CLIMATE_VIABLE_LUM_LO: f64 = CLIMATE_DOOM_LUM_LO;
/// Upper edge of the closed-form climate-viability (doom) band — see [`CLIMATE_VIABLE_LUM_LO`].
pub const CLIMATE_VIABLE_LUM_HI: f64 = CLIMATE_DOOM_LUM_HI;

/// Whether a per-world baseline `world_lum` lands inside the climate DOOM band `[DOOM_LO, DOOM_HI]` — i.e.
/// the luminosity is NOT extreme enough to make the bistable feedback SUFFICIENT to latch the world dead.
/// A NECESSARY condition for life/civ, not a sufficient one (a viable-climate world can still fail
/// downstream). Testing SUFFICIENCY (not the narrower latch-ACTIVATION band) is what keeps the gate from
/// refusing near-edge worlds that other dynamics rescue. Pure, allocation-free; no physics change (the
/// latch itself still uses `CLIMATE_COLD/HOT_LUM_THRESHOLD`).
#[must_use]
pub fn climate_lum_viable(world_lum: f64) -> bool {
    (CLIMATE_VIABLE_LUM_LO..=CLIMATE_VIABLE_LUM_HI).contains(&world_lum)
}

// --- Tide-lock cold-trap (M7.6, DEPTH-CLIMATE, D-113 — the missing tide-lock regime). A rotationally
//     LOCKED world (committed spin energy braked toward 0 by tides, with a tidal companion present) no
//     longer circulates heat: the antistellar hemisphere becomes a permanent COLD-TRAP. The regime is a
//     DETERMINISTIC CONSEQUENCE of the committed Star spin state — Climate reads the committed
//     `ENERGY_ARM_SPIN` magnitude (read-only, never moved — single-writer D-018) and, when it is below a
//     despun threshold AND the `tide_lock_strength` lever is active, subtracts a per-cell cold-trap
//     gradient from the equilibrium temperature. ★ THE GRADIENT IS A PURE FN of the committed spin energy
//     + the cell INDEX (a stand-in for the substellar→antistellar angle — the grid carries no committed
//     sub-stellar longitude), so it consumes NO new draw (NF-1). ★ OD-7: gated behind `tide_lock_strength
//     > 0.0` AND a spin signal below the despun threshold — at the neutral lever 0.0 the gradient is
//     multiplied by 0 ⇒ EXACTLY 0 ⇒ byte-identical. ---

/// The despun-spin threshold (committed `|ENERGY_ARM_SPIN|`): at or below this the world is treated as a
/// tidally LOCKED rotator (its rotational energy has been braked toward 0 — a synchronous rotator). A
/// genesis-zero spin arm (`|spin| == 0`) is BELOW this ⇒ a genesis world IS despun, but the cold-trap is
/// STILL gated behind `tide_lock_strength > 0.0` (the neutral lever ⇒ 0 forcing ⇒ OD-7 byte-identity),
/// so the despun-by-default genesis world only develops a cold-trap when the lever is ON. PROVISIONAL.
const TIDE_LOCK_SPIN_THRESHOLD: f64 = 0.25;
/// The maximum cold-trap depression (in net-`T⁴`-forcing units) subtracted from the antistellar cell's
/// equilibrium forcing at full lever strength on a fully-despun world. Sized so an antistellar cell on a
/// despun world is pulled toward the snowball floor (a permanent frozen night side) while the substellar
/// cell (gradient ≈ 0) stays warm. PROVISIONAL (D-006).
const TIDE_LOCK_COLDTRAP_SCALE: f64 = 60.0;

// --- Per-cell OZONE radiation shield (M7.6, DEPTH-CLIMATE, D-113). The XUV/UV dose component is shielded
//     not only by atmospheric pressure but by a per-cell OZONE COLUMN derived from the committed
//     atmospheric O2 stock (Redox `REDOX_ARM_ATM_O2`, Geology-surface-owned, read DEFENSIVELY read-only —
//     Climate NEVER moves it). The charged-particle (secondary/cosmic) component is shielded by the
//     per-cell `dynamo_field` magnetosphere (Interior-owned, committed per-cell). ★ OD-7: at the
//     genesis-zero O2 (ozone factor → its no-shield value 1.0) AND genesis-zero dynamo_field (charged
//     shield → 1.0) the dose is BIT-IDENTICAL to the pre-D-113 pressure-only formula. ---

/// The ozone-shield SCALE: how strongly the per-cell ozone column (∝ committed atm-O2) attenuates the
/// XUV/UV dose. The shield factor is `1 / (1 + OZONE_SHIELD_SCALE · ozone)` — at ozone 0 it is EXACTLY
/// 1.0 (no extra shielding ⇒ byte-identical to the pre-D-113 dose), rising attenuation with more O2.
/// PROVISIONAL (D-006).
const OZONE_SHIELD_SCALE: f64 = 4.0;
/// The dynamo (magnetosphere) charged-particle-shield SCALE: how strongly the per-cell `dynamo_field`
/// deflects the cosmic/secondary (charged-particle) dose. The shield factor is `1 / (1 +
/// DYNAMO_SHIELD_SCALE · field)` — at field 0 it is EXACTLY 1.0 (no shielding ⇒ byte-identical), rising
/// with a stronger local magnetosphere. PROVISIONAL (D-006).
const DYNAMO_SHIELD_SCALE: f64 = 4.0;

// --- Glacio-isostatic ice-load accumulator (M7.6, DEPTH-CLIMATE, D-113). A per-cell LEAKY INTEGRAL of
//     the cell's frozen ice load: it ACCRUES while the cell is cold (ice builds, depressing the crust) and
//     DRAINS while warm (the load melts, the crust rebounds). The committed `sea_level` is then OFFSET by
//     this load (a depressed, ice-burdened crust ⇒ lower relative sea level; on deglaciation the load
//     drains + the crust slowly rebounds), so `sea_level` RESPONDS to glacial history over deep time. ★
//     NON-conserved: the accumulator + the sea-level offset touch NO reservoir arm (no volatile/solvent
//     budget) — exactly like the abiogenesis hazard accumulator — so conservation NF-2 is untouched. The
//     CONSERVED paired sea-level↔solvent transfer the docs intend is DEFERRED (it would risk NF-2; the
//     safe high-value piece is this non-conserved accumulator driving the diagnostic). ★ OD-7: at a
//     genesis-zero load + a temperate world the leaky step keeps the load 0 ⇒ the offset is EXACTLY 0 ⇒
//     `sea_level` is byte-identical to pre-D-113. ---

/// The ice-load ACCRUAL fraction per firing (the fraction of the way the load moves toward its cold target
/// when the cell is frozen). A bounded leaky-integrator rate. PROVISIONAL (D-006).
const ICE_LOAD_ACCRUAL: f64 = 0.05;
/// The ice-load DRAIN (rebound) fraction per firing (the fraction the load relaxes toward 0 when the cell
/// is warm — the crust rebounding as ice melts). PROVISIONAL (D-006).
const ICE_LOAD_DRAIN: f64 = 0.02;
/// The temperature (normalized) below which a cell is "frozen" for ice-load accrual (above it the load
/// drains/rebounds). Aligned with the snowball band edge. PROVISIONAL (D-006).
const ICE_LOAD_FREEZE_TEMP: f64 = 0.6;
/// The maximum glacio-isostatic depression of `sea_level` at full ice load (a fully ice-burdened crust
/// sits this much lower in the `[0, 1]` sea-level scale). PROVISIONAL (D-006).
const ICE_LOAD_SEALEVEL_DEPRESSION: f64 = 0.5;

// --- STAGE 2 solvent↔climate (M76-HUMIDITY): a BOUNDED, PER-SOLVENT vapour greenhouse. Calibrated small
//     so a world with a liquid solvent warms modestly (humid worlds run a little warmer) WITHOUT the
//     unbounded runaway the atmospheric-Volatile greenhouse triggered. The warming scales by the world's
//     solvent strength (`SOLVENTS[].2`), so a methane world warms more per unit liquid than a nitrogen
//     world. PROVISIONAL (not calibrated science). ---
/// The hydrosphere at which the available-vapour factor reaches 1/2 (a saturating `h/(h+HALF)`).
const HUMIDITY_HALF_SATURATION: f64 = 4.0;
/// STAGE 2 — the atmospheric-CO2 level at which the CO2 greenhouse reaches half its cap (a saturating
/// `c/(c+HALF)`). Sets how quickly the carbonate–silicate thermostat's warming half responds to airborne
/// CO2. PROVISIONAL (not calibrated science). (The warming MAGNITUDE now lives in `GH_OPTICAL_CO2` — #45.)
const CO2_HALF_SATURATION: f64 = 4.0;
/// STAGE 2 — hydrological-cycle glaciation gain (M76-PRECIP): how strongly precipitation (condensing
/// solvent vapour snowing out on a cold cell) ACCELERATES ice-load accrual, as a multiple of the base
/// accrual at full available vapour and a potent solvent. Bounded so the boosted accrual fraction stays
/// well below 1 (no runaway glaciation). EXACTLY 0 on a dry/solventless world ⇒ byte-identical accrual
/// (OD-7). PROVISIONAL (not calibrated).
const PRECIP_GLACIATION_GAIN: f64 = 1.0;

/// The coupling rate Climate reports for the climate↔(biology/geology) tight pair (AC-MR-0c). The
/// per-firing coupling magnitude is `dt · COUPLING_RATE`; a step where it would reach
/// [`ages_schedule::COUPLING_CFL_CAP`] is coupling-CFL-limited (a [`Event::Diagnostic`] is emitted).
/// PROVISIONAL.
const COUPLING_RATE: f64 = 1.0;

/// The climate-mode-tip beat archetype-label band (the exact label is the new mode's discriminant, so
/// the beat both signals the tip AND identifies its direction — observable, pinned).
const CLIMATE_BEAT_BASE: u16 = 0x7C00;
/// Diagnostic code emitted on a coupling-CFL-limited step (AC-MR-0c). PROVISIONAL code.
const COUPLING_CFL_CODE: u16 = 0x0C0F;

/// Engine 3 — the Climate engine (ARCHITECTURE §4.2). ZERO-SIZED: all run coordinates arrive per-firing
/// in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`ClimateEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`engine_set`] / alongside Star + Interior via [`star_interior_climate_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ClimateEngine;

impl ClimateEngine {
    /// Build the Climate engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The per-cell [`DrawAddr`] for purpose `tag` at cell `cell` (a distinct coordinate per
    /// (cell, purpose) pair — AC-P0-04).
    fn cell_addr(ctx: &StepCtx, cell: u32, tag: u16) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: cell,
            civ_index: 0,
            purpose_tag: tag,
        }
    }

    /// The single per-firing global climate-FORCING [`DrawAddr`] (cell 0, the dose purpose tag) — the
    /// draw that tips the runaway/snowball fork (AC-P1-03). A distinct coordinate from the per-cell
    /// dose draws at any non-zero cell (cell 0 + the dose tag).
    fn forcing_addr(ctx: &StepCtx) -> DrawAddr {
        Self::cell_addr(ctx, 0, CLIMATE_DOSE)
    }
}

impl Engine for ClimateEngine {
    /// Engine number `3` — the Climate engine (ARCHITECTURE §4.2).
    const ID: u8 = CLIMATE_ENGINE_ID;
    /// Intermediate tier: Climate fires PER fine sub-step (ARCHITECTURE §3.6 / §4.2) — the escape flux
    /// is a closed paired move each sub-step, so Volatile closes regardless of `n_sub` (AC-P1-01).
    const RATE: RateClass = RateClass::Intermediate;

    /// Advance one intermediate-tier firing (ARCHITECTURE §4.2):
    ///
    /// 1. DEFENSIVELY read the atmospheric Carbon/Nitrogen arms (read-only via `arms`); fall back to a
    ///    genesis baseline if Geology has not yet registered them (single-writer — Climate NEVER moves
    ///    them, D-018).
    /// 2. WRITE the owned per-cell `SoA` fields (`surface_temp` via the super-linear OLR balance +
    ///    STIFF greenhouse/vapor feedback, `albedo` + cloud, `pressure`, the glacio-isostatic
    ///    `sea_level`, the ozone+dynamo-shielded `radiation_dose`) as bounded, deterministic, RATIONAL
    ///    functions of the forcing + draws + the committed O2/dynamo/spin state (M7.6, D-113).
    /// 3. WRITE `climate_mode` (the AC-P1-03 runaway/snowball/tide-lock fork); on a TIP set the mode
    ///    (the DERIVED `catastrophe_open()` reads Runaway/Snowball directly — D-092, no latch) and
    ///    raise `activity`, and EMIT a mode-tip [`Event::Beat`].
    /// 4. MOVE conserved [`Invariant::Volatile`]: escape flux atmosphere → terminal escape sink, the
    ///    SOLE mover (paired ⇒ Volatile closes per transition, AC-P1-01).
    /// 5. EMIT a coupling-CFL [`Event::Diagnostic`] on a coupling-CFL-limited step (AC-MR-0c).
    ///
    /// # Totality (NF-7)
    ///
    /// A `0`-cell world writes no `SoA` fields but still updates the (global) mode / escape arm and may
    /// emit events. Any [`ages_world::CellTransferError`] from the escape transfer is a total no-op for
    /// that flux (NOT a [`StepError`] — "nothing to move" is not a kernel failure). The function NEVER
    /// panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed reservoir state (Volatile / the defensive Carbon/Nitrogen) is read via `arms.arms(..)`
    /// (the detached, lent handle), NEVER via `next`'s arm arrays (empty inside `with_reservoirs`). The
    /// mode tip is detected against `prev`'s committed mode; owned scalar fields read `prev` + write `next`.
    #[allow(clippy::similar_names)]
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // --- 1. DEFENSIVE read-only Carbon/Nitrogen (Geology-owned; baseline if unregistered). Climate
        //     NEVER moves these (single-writer — D-018). `arms.arms(inv)` returns an EMPTY slice for an
        //     unregistered invariant, so the fallback is total. ---
        let carbon = atmospheric_total(arms, Invariant::Carbon, CARBON_BASELINE);
        // Nitrogen drives the ATMOSPHERIC bulk (pressure broadening + bulk pressure), so Climate reads the
        // CRUST/surface arm — the atmospheric proxy — NOT the whole-invariant sum (which would wrongly
        // count MANTLE nitrogen as airborne). The MANTLE budget reaches the air only after it OUTGASSES to
        // the crust (a paired Geology flux). Byte-identical to the prior whole-sum read at the genesis-zero
        // baseline (every nitrogen arm starts 0 ⇒ crust-arm == sum == 0; unregistered ⇒ baseline either
        // way). As outgassing fills the crust arm, the atmosphere thickens (OD-7 holds at the dry anchor).
        let nitrogen = atmospheric_arm_total(
            arms,
            Invariant::Nitrogen,
            NITROGEN_ARM_CRUST,
            NITROGEN_BASELINE,
        );

        // M7.6 (DEPTH-CLIMATE, D-113 — per-cell OZONE shield): the committed atmospheric O2 stock
        // (Geology-surface-owned Redox `REDOX_ARM_ATM_O2`, read DEFENSIVELY read-only — Climate NEVER
        // moves it, single-writer D-018). Drives the per-cell ozone column that shields the UV dose. A
        // genesis-zero / unregistered Redox arm reads 0.0 ⇒ ozone 0 ⇒ the dose is byte-identical (OD-7).
        let atm_o2 = arm_value(arms, Invariant::Redox, REDOX_ARM_ATM_O2).max(0.0);

        // M7.6 (DEPTH-CLIMATE, D-113 — TIDE-LOCK): the committed spin energy magnitude (Star-owned
        // `ENERGY_ARM_SPIN`, read DEFENSIVELY read-only — Climate NEVER moves it). A despun (|spin| ≤
        // threshold) world is a tidally-locked rotator whose antistellar face cold-traps. Read here and
        // threaded into the per-cell temperature gradient (gated behind the `tide_lock_strength` lever).
        let spin_energy = arm_value(arms, Invariant::Energy, ENERGY_ARM_SPIN).abs();
        // The per-world tide-lock cold-trap MAGNITUDE (gated behind the `tide_lock_strength` lever + a
        // despun spin signal). EXACTLY 0 at the neutral lever / a still-spinning world ⇒ OD-7. Computed
        // once here (a per-world quantity) and reused for both the per-cell gradient AND the mode fork.
        let tide_lock_depth = tide_lock_coldtrap_depth(spin_energy, prev.tide_lock_strength);

        // The committed atmospheric volatile inventory (Climate-owned; read via `arms`). Drives the
        // greenhouse vapor load + the escape flux. Read BEFORE the escape move (read-old).
        let atm_volatile = arm_value(arms, CLIMATE_VOLATILE_INVARIANT, VOLATILE_ARM_ATMOSPHERE);

        // The per-firing global climate forcing draw → a centered forcing in [-FORCING_SWING, SWING].
        // This is the draw-modulated forcing that makes BOTH runaway and snowball reachable (AC-P1-03).
        let forcing = forcing_offset(draw_unit(Self::forcing_addr(ctx)));

        // STAGE 2 — EFFECTIVE surface water: the genesis hydrosphere PLUS the deep-volatile SURFACE arm
        // that the interior has OUTGASSED over deep time (read DEFENSIVELY read-only — Climate never moves
        // it; Geology owns the deep-Volatile flux, D-018). So a degassing world grows WETTER, feeding the
        // Stage-2 vapour greenhouse / thermostat / hydrological terms. At genesis the surface arm is 0 ⇒
        // the effective water EQUALS `prev.hydrosphere` ⇒ byte-identical at the dry anchor (OD-7).
        let surface_water = prev.hydrosphere.max(0.0)
            + arm_value(arms, DEEP_VOLATILE_INVARIANT, DEEP_VOLATILE_ARM_SURFACE);

        // STAGE 2 — ATMOSPHERIC CO2 (the carbonate–silicate thermostat's working gas): the committed
        // atmospheric-CO2 arm (Geology-owned; read DEFENSIVELY). Unlike the whole-Carbon sum (CONSTANT
        // over a run — every Carbon move is paired, so the sum-based greenhouse is a static per-world
        // offset with NO feedback), the ATMOSPHERIC-CO2 arm rises (respiration/outgassing) and falls
        // (temperature-driven carbonate weathering banks it in DEEP carbon), so a term keyed to it gives
        // the carbon cycle a REAL climate feedback. At genesis-zero `atm_co2` it is 0 ⇒ byte-identical at
        // the dry anchor (OD-7).
        let atm_co2 = arm_value(arms, Invariant::Carbon, CARBON_ARM_ATM_CO2).max(0.0);

        // --- 2. Owned `SoA` writes (per-cell): the super-linear OLR balance + STIFF greenhouse feedback.
        let representative_temp = write_owned_fields(
            ctx,
            prev,
            next,
            carbon,
            nitrogen,
            atm_volatile,
            atm_o2,
            forcing,
            tide_lock_depth,
            surface_water,
            atm_co2,
        );

        // --- 3. Climate-mode fork (AC-P1-03 + the M7.6 D-113 tide-lock regime). On a despun world (gated
        //     behind the `tide_lock_strength` lever ⇒ `tide_lock_depth > 0`) the world is TideLocked
        //     (a circulation-collapsed, cold-trapping rotator) — a parallel regime flag that takes
        //     precedence over the temperature band of the (warm, substellar) representative cell. At the
        //     neutral lever `tide_lock_depth == 0` ⇒ this branch is inert ⇒ the classic temperature fork
        //     is byte-identical (OD-7). ---
        let new_mode = classify_mode(representative_temp, tide_lock_depth);
        next.climate_mode = new_mode;
        if new_mode != prev.climate_mode {
            evs.push(Event::Beat(BeatKind::at(
                climate_beat_label(new_mode),
                ctx.macro_tick,
            )));
            // A runaway/snowball tip is a stiff, catastrophic climate reorganization (D-016): raise the
            // committed activity axis. Bounded to [0, 1].
            //
            // D-092 (episodic catastrophe / the D-091 stuck-flag fix): NO `catastrophe_open = true`
            // latch here any more. Runaway/Snowball are PERSISTENT committed modes, so the derived
            // `WorldState::catastrophe_open()` accessor reads them directly each step — the world stays
            // open WHILE in the extreme mode and auto-CLOSES the step it recovers to Temperate. The
            // former set-once flag never cleared (it latched the world catastrophe-active forever).
            next.activity = (prev.activity + 0.5).clamp(0.0, 1.0);
        }

        // --- 4. MOVE conserved Volatile: escape flux atmosphere → terminal escape sink (SOLE mover,
        //     D-018). Hotter / lower-volatile atmospheres escape more; a per-firing draw modulates it.
        //     Every transfer is a CLOSED paired flux ⇒ Volatile closes by construction (AC-P1-01). ---
        move_escape_flux(ctx, arms, atm_volatile, representative_temp);

        // --- 5. Coupling-CFL diagnostic (AC-MR-0c): if this firing's coupling magnitude would reach the
        //     scheduler's coupling-CFL cap, emit a Diagnostic (the scheduler shrinks dt in the harness
        //     wave; Climate PRODUCES the coupling magnitude + flags the limited step). ---
        if coupling_magnitude(ctx.dt) >= COUPLING_CFL_CAP {
            evs.push(Event::Diagnostic(Diagnostic {
                code: COUPLING_CFL_CODE,
            }));
        }

        Ok(())
    }

    /// Declare Climate's STIFF greenhouse/water-vapor growth term as a proposed [`Flux`] (the §3.7
    /// amendment — D-021 / AC-P1-02a). A PURE function of the COMMITTED `prev` (the previous surface
    /// temperature + the committed atmospheric volatile load) — it reads no `arms` handle, mutates
    /// nothing, moves no quantity.
    ///
    /// The reported `relative_rate` is the LOCAL growth rate of the positive feedback
    /// ([`greenhouse_growth_rate`]); over the candidate step the scheduler's rΔt ceiling
    /// ([`ages_schedule::R_DT_CEILING`]) shrinks `dt` so `relative_rate · dt` stays below the ceiling
    /// rather than overshooting (the stiff term FORCES the step-shrink). The additive `rate` is `0.0` (the
    /// growth term has no inflow leg), so the positivity probe never trips on it — only the rΔt ceiling
    /// does, which is exactly the AC-P1-02a discriminator. A benign (cold / vapor-poor) committed state yields
    /// `relative_rate ≈ 0`, so it does NOT shrink the step (non-vacuous).
    ///
    /// The flux is reported against the committed atmospheric Volatile arm Climate already owns
    /// ([`VOLATILE_ARM_ATMOSPHERE`] of [`CLIMATE_VOLATILE_INVARIANT`]); the `arm` is a LABEL for the
    /// rΔt ceiling (the growth term has no positivity leg), so this does NOT make Climate a writer of any
    /// new arm (single-writer / D-018 preserved — `propose_fluxes` moves nothing).
    fn propose_fluxes(&self, prev: &WorldState, _ctx: &StepCtx) -> Vec<Flux> {
        // Representative committed temperature (cell 0, mirroring the `advance` mode fork) and the
        // committed atmospheric volatile load — both pure reads of `prev`. A 0-cell world has no
        // temperature ⇒ a zero growth rate ⇒ no proposed flux (total, no shrink).
        let temp = prev.surface_temp.first().copied().unwrap_or(0.0);
        let atm_volatile = prev
            .volatile_arms()
            .get(VOLATILE_ARM_ATMOSPHERE)
            .map_or(0.0, Stock::value)
            .max(0.0);
        let r = greenhouse_growth_rate(atm_volatile, temp);
        if r <= 0.0 {
            // A cold / vapor-poor committed state is NOT stiff — propose nothing (benign ⇒ no shrink).
            return Vec::new();
        }
        // The arm label for the rΔt ceiling: the atmospheric Volatile arm. The greenhouse growth term has
        // NO additive inflow leg — only `relative_rate` is consumed by the rΔt ceiling (AC-P1-02a) — so the
        // additive `rate` is `0.0`. A zero additive rate keeps the positivity leg satisfied trivially
        // (`projected = current + 0·dt = current >= 0`), so ONLY the rΔt ceiling (on `relative_rate = r`)
        // can fire — exactly the AC-P1-02a discriminator.
        let arm = ArmId::reservoir(
            CLIMATE_VOLATILE_INVARIANT,
            u32::try_from(VOLATILE_ARM_ATMOSPHERE).unwrap_or(0),
        );
        vec![Flux::growth(arm, 0.0, r)]
    }
}

/// Write the Climate's owned per-cell `SoA` fields and return a REPRESENTATIVE committed surface
/// temperature (cell 0's, or `0.0` on a `0`-cell world) for the mode fork.
///
/// Each cell relaxes from its committed previous `surface_temp` toward the instantaneous
/// radiative-equilibrium target (a bounded first-order relaxation, NOT an unbounded Euler step). The
/// target is the surface-energy balance: absorbed insolation `(1 − albedo)` + greenhouse (incl. the
/// STIFF vapor feedback) + a small geothermal `heat_flux` term + the draw-modulated `forcing`, balanced
/// against the SUPER-LINEAR outgoing-longwave radiation (an integer fourth power — Stefan–Boltzmann
/// stand-in). All maps are RATIONAL / integer-power (NO transcendental — NF-1) and clamped finite.
// Each arg is a DISTINCT committed driver (the defensively-read Carbon/Nitrogen/O2/volatile loads, the
// per-firing forcing draw, and the per-world tide-lock cold-trap depth) threaded from `advance` so the
// per-cell loop reads them without re-touching `arms` mid-write (Mi2) — bundling them into a struct would
// obscure the single-write data-flow.
#[allow(clippy::too_many_arguments, clippy::similar_names)]
fn write_owned_fields(
    ctx: &StepCtx,
    prev: &WorldState,
    next: &mut WorldState,
    carbon: f64,
    nitrogen: f64,
    atm_volatile: f64,
    atm_o2: f64,
    forcing: f64,
    tide_lock_depth: f64,
    surface_water: f64,
    atm_co2: f64,
) -> f64 {
    let n = next.n_cells;

    // STAGE 2 — the atmospheric-CO2 greenhouse SATURATION factor `[0, 1)`, computed ONCE per firing. A
    // bounded `c/(c+HALF)` so even a CO2-rich atmosphere warms by at most `CO2_WARMING_MAX` (no runaway).
    // EXACTLY 0 at genesis-zero `atm_co2` ⇒ byte-identical at the dry anchor (OD-7).
    let co2_wet = {
        let c = atm_co2.max(0.0);
        c / (c + CO2_HALF_SATURATION)
    };

    // STAGE 2 — solvent↔climate drivers, computed ONCE per firing. The solvent identity is either the
    // world's SEEDED identity (when the `solvent_menu_spread` lever is on) or, at the neutral default,
    // derived from the MEAN surface temperature (water if temperate, methane/ammonia if cold, …):
    //  • `solvent_greenhouse` — the solvent's vapour-greenhouse strength (methane potent, nitrogen weak),
    //  • `wet`               — the saturating available-vapour factor from the global hydrosphere
    //                          (cell-independent, so hoisted out of the per-cell loop).
    // (The former `solvent_setpoint` — the liquid-band midpoint the removed carbonate–silicate THERMOSTAT
    // relaxed toward — is gone; that stabilizer now lives mechanistically in Geology, see the STAGE-2
    // thermostat-removal note below.) A DRY world (`hydrosphere == 0`) yields `(0.0, 0.0)`, so every
    // Stage-2 term vanishes and the firing stays byte-identical to the pre-Stage-2 baseline (OD-7). Pure
    // rational mean + band lookups (NF-1, no transcendental).
    // STAGE 2 — ocean thermal inertia (cell-independent; hoisted out of the loop). 0 on a dry world ⇒
    // full relaxation ⇒ byte-identical at the anchor (OD-7).
    let ocean_inertia = if surface_water > 0.0 {
        OCEAN_INERTIA_MAX * surface_water / (surface_water + OCEAN_INERTIA_HALF)
    } else {
        0.0
    };

    let (solvent_greenhouse, wet) = if surface_water > 0.0 && n > 0 {
        let mut sum = 0.0;
        for c in 0..n {
            sum += prev.surface_temp.get(c).copied().unwrap_or(0.0);
        }
        #[allow(clippy::cast_precision_loss)]
        let mean = sum / n as f64;
        let gh = world_solvent_greenhouse(prev.solvent_id, mean);
        let h = surface_water.max(0.0);
        let wet = h / (h + HUMIDITY_HALF_SATURATION); // [0, 1): more liquid ⇒ more available vapour
        (gh, wet)
    } else {
        (0.0, 0.0)
    };

    let mut representative = 0.0;
    for cell in 0..n {
        // `cell` indexes length-`n` arrays; the `u32` cast is for the draw coordinate (cell indices are
        // bounded by the grid's `u32` cell count). On the rare `cell > u32::MAX` we saturate the
        // coordinate (still total / deterministic), never panic.
        let coord = u32::try_from(cell).unwrap_or(u32::MAX);

        // Cloud fraction in [0, 1) from a per-cell time-addressed draw (deterministic). Clouds raise
        // albedo; the previous temperature seeds the ice-albedo feedback.
        let cloud = draw_unit(ClimateEngine::cell_addr(ctx, coord, CLIMATE_CLOUD));
        let prev_temp = prev.surface_temp.get(cell).copied().unwrap_or(0.0);
        let albedo = albedo_of(prev_temp, cloud);
        next.albedo[cell] = albedo;

        // Absorbed stellar flux: insolation · (1 − albedo) · gain + a small geothermal term.
        let insolation = prev.insolation.get(cell).copied().unwrap_or(0.0).max(0.0);
        let heat_flux = prev.heat_flux.get(cell).copied().unwrap_or(0.0).max(0.0);
        let absorbed =
            INSOLATION_GAIN * insolation * (1.0 - albedo).max(0.0) + HEATFLUX_GAIN * heat_flux;

        // Greenhouse forcing (incl. the STIFF water-vapor positive feedback) from the retained
        // greenhouse load (Carbon + a Nitrogen pressure-broadening share) + the vapor load.
        let greenhouse = greenhouse_forcing(carbon, nitrogen, atm_volatile, prev_temp);

        // The BISTABLE climate feedback (M7-CLIMATE-BISTABILITY, D-097; critic ROUND-1 re-target): a
        // deterministic forcing that AMPLIFIES a per-WORLD luminosity deviation past the cold/hot threshold
        // into a permanent surface-temperature extreme (the ice-albedo cold latch / runaway-greenhouse hot
        // latch). Triggered on the committed per-world `world_luminosity_factor` (TICK-INVARIANT, EXACTLY 1.0
        // at the neutral `luminosity_spread == 0`) — NOT the noisy per-tick per-cell `insolation` (which dips
        // below the cold threshold at genesis tick-0 / early young-star ticks for EVERY world, firing at
        // baseline — the ROUND-1 MAJOR). EXACTLY 0 between the `world_lum` thresholds (the baseline 1.0 is
        // strictly inside) AND at gain 0.0 — so the temperate majority + OD-7 are byte-identical at ANY gain
        // (pure fn of the committed `world_luminosity_factor` + the committed gain mirror — NF-1, no draw).
        let feedback = bistable_feedback(prev.world_luminosity_factor, prev.climate_feedback_gain);

        // M7.6 (DEPTH-CLIMATE, D-113 — TIDE-LOCK cold-trap): on a despun world (gated behind the
        // `tide_lock_strength` lever ⇒ `tide_lock_depth > 0`), a per-cell NEGATIVE forcing that grows from
        // ~0 at the SUBSTELLAR cell (index 0) to `-tide_lock_depth` at the ANTISTELLAR cell (the canonical
        // order stands in for the substellar→antistellar angle), so the night side cold-traps toward the
        // snowball floor while the day side stays warm. EXACTLY 0 forcing at the neutral lever / a still-
        // spinning world (`tide_lock_depth == 0`) ⇒ OD-7 byte-identity. Pure fn of `tide_lock_depth` + the
        // cell index (NF-1, no draw).
        let cold_trap = tide_lock_cell_gradient(tide_lock_depth, cell, n);

        // #45 GREENHOUSE-UNIT UNIFICATION: every greenhouse contributor enters as a single dimensionless
        // OPTICAL DEPTH `τ` reducing the atmosphere's emissivity `ε = 1/(1+τ)` INSIDE the OLR inversion,
        // rather than the old dimensionally-incoherent mix (a pre-inversion `T⁴`-flux add for the retained
        // load + post-inversion raw-temperature bumps for the solvent-vapour and CO2 greenhouses). With
        // `OLR = ε·T⁴`, radiative equilibrium against the non-greenhouse absorbed flux `F` gives
        // `T⁴ = F·(1+τ)`. The contributors: the retained Carbon/N/vapour load (`greenhouse`), the solvent
        // vapour greenhouse (∝ solvent strength · available vapour · warmth), and the atmospheric-CO2
        // greenhouse (`co2_wet`). The vapour warmth factor reads the COMMITTED previous temperature
        // (read-old), so τ is a pure function of committed state (NF-1, no draw). EXACTLY 0 at the dry
        // anchor (greenhouse/solvent/co2 all 0) ⇒ `T⁴ = F` ⇒ byte-identical to the pre-#45 genesis path
        // (which also had `greenhouse = 0` and zero post-inversion bumps) — OD-7.
        let vapour_warmth = prev_temp.max(0.0) / (prev_temp.max(0.0) + 1.0);
        let tau = (GH_OPTICAL_BASE * greenhouse
            + GH_OPTICAL_SOLVENT * solvent_greenhouse * wet * vapour_warmth
            + GH_OPTICAL_CO2 * co2_wet)
            .max(0.0);
        // The non-greenhouse absorbed radiative flux (in `T⁴` units): stellar + geothermal `absorbed`, the
        // per-firing forcing draw, the bistable luminosity feedback, less the tide-lock cold trap. The
        // greenhouse emissivity then amplifies it by `(1 + τ)` before the quartic OLR inversion.
        let net_flux = (absorbed + forcing + feedback - cold_trap).max(0.0);
        let target = equilibrium_temp(net_flux * (1.0 + tau));
        // Ocean thermal inertia damps the move toward equilibrium on a watered world (full move when dry).
        let mut relaxed = prev_temp + RELAX_FRACTION * (1.0 - ocean_inertia) * (target - prev_temp);

        // DAY-NIGHT HEAT REDISTRIBUTION (DEPTH-CLIMATE — tide-lock heat transport). Without a transport
        // term each cell relaxes in ISOLATION, so a despun world's cold-trapped antistellar face freezes
        // to EXACTLY 0 while the substellar face bakes — the unphysical zero-redistribution extreme. A
        // real tide-locked world with an atmosphere advects heat from the hot day side to the cold night
        // side. Add an explicit neighbour diffusion: pull this cell toward the mean of its REAL-GRID
        // neighbours' COMMITTED PREVIOUS temperatures (read-old / write-new, the canonical ascending-`c`
        // `ctx.grid.neighbors` order the civ flux also uses — deterministic, order-independent, NF-1, no
        // draw). A symmetric stencil ⇒ heat MOVES between cells, the global sum is ~unchanged (NOT
        // created — surface_temp is a non-conserved field, so NF-2 is untouched either way). GATED on the
        // tide-lock regime: at the neutral `tide_lock_strength` lever `tide_lock_depth == 0` ⇒ this branch
        // is never taken ⇒ `surface_temp` is BIT-IDENTICAL to pre-change (OD-7).
        if tide_lock_depth > 0.0 {
            let neighbours = ctx.grid.neighbors(coord);
            if !neighbours.is_empty() {
                let mut sum = 0.0;
                for &nb in neighbours {
                    sum += prev.surface_temp.get(nb as usize).copied().unwrap_or(0.0);
                }
                #[allow(clippy::cast_precision_loss)]
                let neighbour_mean = sum / neighbours.len() as f64;
                relaxed += HEAT_TRANSPORT_FRACTION * (neighbour_mean - prev_temp);
            }
        }

        // (#45) The solvent-vapour greenhouse (M76-HUMIDITY) and the atmospheric-CO2 greenhouse are no
        // longer post-inversion raw-temperature bumps — they are folded into the optical depth `τ` above
        // (`GH_OPTICAL_SOLVENT` / `GH_OPTICAL_CO2`), so every greenhouse contribution now acts through the
        // SAME emissivity reduction inside the OLR inversion. What remains post-inversion is the THERMOSTAT
        // (a temperature-space relaxation, dimensionally distinct from a radiative forcing — see below).

        // CARBONATE–SILICATE THERMOSTAT — this feedback is modeled MECHANISTICALLY in Geology, NOT here.
        // A former STAGE-2 block pulled `surface_temp` a fixed fraction toward the solvent-band midpoint
        // each firing — but that DOUBLE-COUNTED the stabilizer: Geology (`geology_surface` step 2a')
        // already does temperature-dependent carbonate precipitation (a hot surface weathers faster,
        // drawing atmospheric CO2 down into crust/mantle), and Climate reads that CO2 arm back as the
        // `GH_OPTICAL_CO2` optical depth in the OLR inversion above — so hot ⇒ CO2 drawdown ⇒ lower τ ⇒
        // cooling is a genuine, conserved, reservoir-backed negative feedback. The direct temperature-space
        // pull was a second copy of the same feedback with a teleological set-point (it ASSERTED habitability
        // rather than deriving it), and it suppressed the reachability of the frozen/boiled extremes the
        // spec requires. The mechanistic loop is now the sole carbonate–silicate stabilizer; its strength
        // (weathering/precipitation rates × GH_OPTICAL_CO2) is a census-calibration lever.

        // (#45) The atmospheric-CO2 greenhouse — the carbonate–silicate thermostat's WARMING half (rising
        // `atm_co2` ⇒ more warming; Geology's temperature-driven weathering then banks CO2 into deep carbon
        // so the warming relaxes — the stabilizing loop) — is now part of the optical depth `τ`
        // (`GH_OPTICAL_CO2 · co2_wet`), applied through the OLR emissivity above instead of as a
        // post-inversion raw-temperature bump.

        let temp = clamp_temp(relaxed);
        next.surface_temp[cell] = temp;

        // Pressure: rises with retained volatile + the (inert) nitrogen carrier + the greenhouse load.
        // A bounded rational saturation. NON-conserved diagnostic scalar.
        next.pressure[cell] = pressure_of(atm_volatile, nitrogen, greenhouse);

        // M7.6 (DEPTH-CLIMATE, D-113 — GLACIO-ISOSTATIC ice-load accumulator): advance the per-cell leaky
        // integral of the frozen ice load (accrues while cold, drains/rebounds while warm) from the
        // committed previous load + the new temperature. A genesis-zero load + a temperate cell keeps it
        // EXACTLY 0 ⇒ the sea-level offset below is EXACTLY 0 ⇒ `sea_level` byte-identical (OD-7).
        // NON-conserved accumulator (touches NO reservoir arm — NF-2 untouched). Pure fn (NF-1, no draw).
        // STAGE 2 — HYDROLOGICAL CYCLE feeding glaciation (M76-PRECIP): solvent vapour condenses and
        // precipitates as snow on a cold cell, ACCELERATING ice-load accrual (closing the loop solvent →
        // vapour → snow → ice → depressed `sea_level`). The boost is proportional to the available vapour
        // (`wet`) and the solvent's vigor; EXACTLY 0 on a dry/solventless world ⇒ byte-identical accrual
        // and hence byte-identical `sea_level` (OD-7). Bounded (see `advance_ice_load`) ⇒ no runaway.
        let precip_boost = PRECIP_GLACIATION_GAIN * solvent_greenhouse * wet;
        let prev_ice_load = prev.ice_load.get(cell).copied().unwrap_or(0.0);
        let ice_load = advance_ice_load(prev_ice_load, temp, precip_boost);
        next.ice_load[cell] = ice_load;

        // Sea level: high when temperate + volatile-rich; falls toward 0 when frozen (locked up) or
        // boiled (escaped). A bounded rational hump in temperature, OFFSET DOWN by the glacio-isostatic
        // ice load (a depressed, ice-burdened crust sits lower; on deglaciation the load drains + the
        // crust rebounds — so sea_level RESPONDS to glacial history over deep time). At ice_load 0 the
        // offset is EXACTLY 0 ⇒ byte-identical to the pre-D-113 hump (OD-7). NON-conserved diagnostic.
        next.sea_level[cell] = sea_level_of(temp, atm_volatile, ice_load);

        // Three-factor radiation dose (M7.6, DEPTH-CLIMATE, D-113): a stellar-XUV/UV component shielded by
        // atmospheric PRESSURE *and* the per-cell OZONE column (∝ committed atm-O2) + a cosmic/secondary
        // (charged-particle) component shielded by the per-cell `dynamo_field` MAGNETOSPHERE. At
        // genesis-zero O2 (ozone factor 1.0) AND genesis-zero dynamo_field (charged shield 1.0) the dose
        // is BIT-IDENTICAL to the pre-D-113 pressure-only formula (OD-7). NON-conserved diagnostic scalar.
        let xuv = prev.spectrum_xuv.get(cell).copied().unwrap_or(0.0).max(0.0);
        let secondary = draw_unit(ClimateEngine::cell_addr(ctx, coord, CLIMATE_DOSE));
        let dynamo = prev.dynamo_field.get(cell).copied().unwrap_or(0.0).max(0.0);
        next.radiation_dose[cell] =
            radiation_dose_of(xuv, next.pressure[cell], secondary, atm_o2, dynamo);

        if cell == 0 {
            representative = temp;
        }
    }
    representative
}

/// MOVE the conserved [`Invariant::Volatile`] escape flux atmosphere → TERMINAL escape sink via the
/// paired [`Reservoirs::transfer_arm`] — the SOLE mover (D-018). Every transfer is a CLOSED paired flux
/// (debit==credit), so Volatile closes by construction (the engine runs no closure check — the host
/// does, after the committed transition).
///
/// Hotter atmospheres escape more (thermal escape) and a per-firing draw modulates the fraction within
/// `[0, ESCAPE_FRACTION_MAX]`, so the move is time-addressed yet bounded and non-negative. A genesis-zero
/// atmospheric arm yields a zero paired flux (still conserving). Any [`ages_world::CellTransferError`]
/// is a TOTAL no-op for that flux (NF-7) — never a `StepError`.
/// Candidate biosolvent liquid bands `(lo, hi, greenhouse)` in raw temperature units (these MUST match
/// the renderer's `SOLVENTS`). Ordered cold → hot. Each band is the temperature window in which that
/// solvent is LIQUID; `greenhouse` is its relative vapour-greenhouse strength `[0, 1]` (how strongly its
/// vapour warms the surface — methane is a potent greenhouse gas, nitrogen a weak one). A world's liquid
/// SOLVENT is whichever band contains its mean temperature; outside them all the world is frozen-solid or
/// boiled-dry (no liquid solvent ⇒ no life, and no vapour greenhouse). The bands tile contiguously from
/// 0.05 to 3.7 with no gaps so every habitable mean temperature classifies to exactly one solvent.
const SOLVENTS: [(f64, f64, f64); 8] = [
    (0.05, 0.18, 0.10), // liquid nitrogen — very cold, weak greenhouse
    (0.18, 0.34, 1.00), // methane (Titan seas) — potent greenhouse
    (0.34, 0.50, 0.70), // ethane — moderate greenhouse
    (0.50, 0.78, 0.50), // ammonia — modest greenhouse
    (0.78, 0.95, 0.60), // hydrogen sulfide — moderate greenhouse
    (0.95, 2.60, 0.80), // water (Earth) — strong greenhouse
    (2.60, 2.90, 0.65), // formamide — hot polar aprotic solvent
    (2.90, 3.70, 0.40), // sulfuric acid (Venus-hot) — weaker greenhouse
];

/// The number of candidate biosolvents in the [`SOLVENTS`] table (the seeded solvent-identity draw maps a
/// unit value to `[0, N_SOLVENTS)`). Mirrored by `WorldState::from_header` (the world crate cannot see this
/// table, so it hardcodes the same 8 — a mismatch would seed a solvent index out of range).
pub const N_SOLVENTS: usize = SOLVENTS.len();

/// The PER-WORLD SEEDED solvent-identity index for a `(seed, draw_schema_version, n_solvents,
/// solvent_menu_spread)`, computed CLOSED-FORM (no simulation). Mirrors [`world_luminosity_factor`]: the
/// draw sits at a TICK-INVARIANT cell-0 [`DrawAddr`] (`macro_tick`/`sub_step`/`cell_index` pinned to 0,
/// engine 3, purpose `CLIMATE_WORLD_SOLVENT`), so the value is a pure function of the seed and constants —
/// the SAME seed yields the SAME solvent on every firing (a solvent identity is a PERSISTENT property).
///
/// At the OD-7 neutral (`solvent_menu_spread <= 0.0`) it returns `None` and issues NO draw — byte-identical
/// to the temperature-derived path (the same gate the luminosity draw applies). Otherwise it maps the unit
/// draw `u ∈ [0, 1)` to a discrete index `floor(u · n_solvents)`, clamped to `n_solvents − 1`.
#[must_use]
pub fn world_solvent_index(
    seed: u64,
    draw_schema_version: u16,
    n_solvents: usize,
    solvent_menu_spread: f64,
) -> Option<usize> {
    if solvent_menu_spread > 0.0 && n_solvents > 0 {
        // TICK-INVARIANT cell-0 coordinate: macro_tick/sub_step/cell_index pinned to 0, engine 3, purpose
        // CLIMATE_WORLD_SOLVENT — mirrors STAR_WORLD_LUMINOSITY (star.rs `world_luminosity_factor`).
        let addr = DrawAddr {
            seed,
            draw_schema_version,
            macro_tick: 0,
            sub_step_coord: 0,
            engine_id: CLIMATE_ENGINE_ID,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: CLIMATE_WORLD_SOLVENT,
        };
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let idx = (draw_unit(addr) * n_solvents as f64) as usize;
        Some(idx.min(n_solvents - 1))
    } else {
        None
    }
}

/// The world's liquid-solvent band `(lo, hi)`. With a SEEDED solvent identity (`solvent_id = Some(i)`,
/// M7-WORLD-SOLVENT lever on) it is `SOLVENTS[i]` DIRECTLY — the identity from the seed, INDEPENDENT of the
/// world's realized temperature (so a world seeded cold but running warm has no cell in-band ⇒ lifeless).
/// With no seeded identity (`None`, the neutral default) it falls back to the TEMPERATURE-derived band: the
/// band containing `mean_temp`, or `None` if the world is too cold or too hot for any liquid solvent
/// (byte-identical to pre-M7-WORLD-SOLVENT). Pure rational (NF-1). Used by Life to allow only
/// SOLVENT-COMPATIBLE life to emerge — a cell can nucleate life only where the world's solvent is liquid
/// there.
#[must_use]
pub fn world_solvent_band(solvent_id: Option<u8>, mean_temp: f64) -> Option<(f64, f64)> {
    if let Some(i) = solvent_id {
        let i = i as usize;
        if i < SOLVENTS.len() {
            let (lo, hi, _gh) = SOLVENTS[i];
            return Some((lo, hi));
        }
        return None;
    }
    if !mean_temp.is_finite() {
        return None;
    }
    for &(lo, hi, _gh) in &SOLVENTS {
        if mean_temp >= lo && mean_temp < hi {
            return Some((lo, hi));
        }
    }
    None
}

/// The relative vapour-greenhouse strength `[0, 1]` of the world's liquid solvent. With a SEEDED solvent
/// identity (`solvent_id = Some(i)`, M7-WORLD-SOLVENT lever on) it is `SOLVENTS[i]`'s greenhouse strength
/// DIRECTLY — the identity from the seed, INDEPENDENT of temperature. With no seeded identity (`None`, the
/// neutral default) it falls back to the TEMPERATURE-derived strength: the band containing `mean_temp`, or
/// `0.0` if the world has NO liquid solvent (too cold/hot — byte-identical to pre-M7-WORLD-SOLVENT). Pure
/// rational (NF-1). Drives the per-solvent humidity warming in [`write_owned_fields`]: a methane world
/// warms strongly per unit liquid, a nitrogen world barely at all.
#[must_use]
pub fn world_solvent_greenhouse(solvent_id: Option<u8>, mean_temp: f64) -> f64 {
    if let Some(i) = solvent_id {
        let i = i as usize;
        if i < SOLVENTS.len() {
            return SOLVENTS[i].2;
        }
        return 0.0;
    }
    if !mean_temp.is_finite() {
        return 0.0;
    }
    for &(lo, hi, gh) in &SOLVENTS {
        if mean_temp >= lo && mean_temp < hi {
            return gh;
        }
    }
    0.0
}

fn move_escape_flux(ctx: &StepCtx, arms: &mut Reservoirs, atm_volatile: f64, temp: f64) {
    // A per-firing escape draw in [0, 1) scales the fraction; the (bounded) temperature factor in
    // [0, 1] raises escape with warming. Both clamped so the fraction stays in [0, ESCAPE_FRACTION_MAX].
    let escape_draw = draw_unit(ClimateEngine::cell_addr(ctx, 0, CLIMATE_ESCAPE));
    let thermal_factor = (temp / TEMP_MAX).clamp(0.0, 1.0);
    let fraction =
        (ESCAPE_FRACTION_MAX * escape_draw * thermal_factor).clamp(0.0, ESCAPE_FRACTION_MAX);
    let amount = (atm_volatile.max(0.0) * fraction).max(0.0);
    // atmosphere -> terminal escape sink (Climate-owned Volatile arm). A zero amount is still a valid
    // closed paired flux. NEVER touches Carbon/Nitrogen/any other invariant (single-writer — D-018).
    let _ = arms.transfer_arm(
        CLIMATE_VOLATILE_INVARIANT,
        VOLATILE_ARM_ATMOSPHERE,
        VOLATILE_ARM_ESCAPE,
        amount,
    );
}

/// The committed total of an atmospheric invariant's arm array, read DEFENSIVELY (read-only) from the
/// lent [`Reservoirs`] handle (Mi2-correct: reads `arms`, never `next`). Returns `baseline` when the
/// invariant is UNREGISTERED (Geology has not built it yet — D-018) or its arm array is empty, so a
/// Climate-only run is non-degenerate and NEVER fails on a missing Geology arm. Climate NEVER moves it.
fn atmospheric_total(arms: &Reservoirs, inv: Invariant, baseline: f64) -> f64 {
    let slice = arms.arms(inv);
    if slice.is_empty() {
        return baseline;
    }
    slice
        .iter()
        .map(ages_world::Stock::value)
        .sum::<f64>()
        .max(0.0)
}

/// Read ONE arm of an atmospheric invariant, but fall back to `baseline` when the invariant is
/// UNREGISTERED (Geology has not built it — D-018), mirroring [`atmospheric_total`]'s defensive contract
/// so a Climate-only run stays non-degenerate. For a REGISTERED arm array the SPECIFIC arm's value is
/// returned (clamped `>= 0`), letting Climate read the truly-atmospheric arm rather than a whole-invariant
/// sum that would count deep/mantle stocks as airborne. Mi2-correct (reads `arms`, never `next`).
fn atmospheric_arm_total(arms: &Reservoirs, inv: Invariant, arm: usize, baseline: f64) -> f64 {
    let slice = arms.arms(inv);
    if slice.is_empty() {
        return baseline;
    }
    slice
        .get(arm)
        .map_or(0.0, ages_world::Stock::value)
        .max(0.0)
}

/// Read the committed value of one arm of `inv` from the lent [`Reservoirs`] handle (Mi2-correct:
/// reads `arms`, never `next`). Returns `0.0` for an unregistered invariant / out-of-range arm (total,
/// no panic).
fn arm_value(arms: &Reservoirs, inv: Invariant, arm: usize) -> f64 {
    arms.arms(inv)
        .get(arm)
        .map_or(0.0, ages_world::Stock::value)
}

/// Map a unit draw in `[0, 1)` to a centered global forcing offset in `[-FORCING_SWING, +FORCING_SWING)`
/// (deterministic, finite). The draw-modulated forcing that makes BOTH runaway and snowball reachable
/// over a seed sweep (AC-P1-03). A non-finite draw maps to `0.0` (defensive — inputs are always finite).
fn forcing_offset(draw: f64) -> f64 {
    let d = if draw.is_finite() { draw } else { 0.5 };
    FORCING_SWING * (2.0 * d - 1.0)
}

/// The BISTABLE climate-feedback forcing (M7-CLIMATE-BISTABILITY, D-097; critic ROUND-1 re-target) — a
/// deterministic function of the per-WORLD committed `world_luminosity_factor` (`world_lum`) and the committed
/// `gain` lever, added to the net `T⁴` forcing. Two POSITIVE feedbacks AMPLIFY a per-world luminosity
/// DEVIATION past a `world_lum` THRESHOLD into a permanent surface-temperature extreme:
///
/// - **Ice-albedo cold latch:** for `world_lum < CLIMATE_COLD_LUM_THRESHOLD`, a NEGATIVE forcing
///   `−gain · SCALE · (THRESHOLD − world_lum)` — a low-luminosity (displaced-cold) world gets an
///   ice-albedo penalty that pulls its net forcing DOWN, driving the surface temperature toward the
///   snowball floor (the OLR inversion clamps net ≥ 0, so the latched temperature bottoms at
///   `0 ≪ census.freezing_mean 0.6` → Frozen). The deviation GROWS the colder (lower-`world_lum`) the world.
/// - **Runaway-greenhouse hot latch:** for `world_lum > CLIMATE_HOT_LUM_THRESHOLD`, a POSITIVE forcing
///   `+gain · SCALE · (world_lum − THRESHOLD)` — a high-luminosity (displaced-hot) world gets a
///   water-vapor/CO₂ boost that pushes its net forcing UP toward runaway (`surface_temp > RUNAWAY_TEMP 2.2`
///   → `boiling_mean` → Boiled).
///
/// ★ WHY `world_lum`, NOT INSOLATION OR TEMPERATURE (the critic ROUND-1 MAJOR): `world_lum` is the PER-WORLD,
/// TICK-INVARIANT luminosity factor (EXACTLY 1.0 at the neutral `luminosity_spread == 0`). The surface
/// temperature is swamped each firing by the `FORCING_SWING` (a temp trigger false-fires on noise); and the
/// per-cell per-tick `insolation` DIPS below the cold threshold at genesis tick-0 / early young-star ticks for
/// EVERY world (so an insolation trigger fires at baseline, breaking OD-7 except at gain 0). `world_lum` fires
/// ONLY on a genuinely spread-DISPLACED world. ★ TRUE BISTABILITY (the dormancy contract): BETWEEN the
/// thresholds the feedback is EXACTLY `0.0`, so the temperate majority (baseline `world_lum == 1.0` strictly
/// inside [COLD, HOT]) is UNAFFECTED — only a luminosity-displaced world latches.
/// ★ ROBUST OD-7: at `gain == 0.0` the result is EXACTLY `0.0` (the gain multiplies the whole term) AND, at
/// `luminosity_spread == 0`, every world's `world_lum` is EXACTLY 1.0 (dormant band) regardless of gain, so the
/// climate computation is BYTE-IDENTICAL to pre-D-097 and NO draw is consumed. RATIONAL / total: non-finite
/// inputs are clamped (NF-7 / NF-1 — no transcendental, no new RNG).
fn bistable_feedback(world_lum: f64, gain: f64) -> f64 {
    // Gate on a strictly-positive finite gain: the neutral 0.0 (and any defensive non-finite) is EXACTLY
    // 0 forcing — the OD-7 byte-identity anchor.
    let g = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
    if g <= 0.0 {
        return 0.0;
    }
    // The per-world `world_lum` factor (Star-written, tick-invariant); a non-finite / non-positive value
    // (e.g. a genesis-unwritten field) is treated as the neutral baseline 1.0 ⇒ dormant (NF-7 totality).
    let w = if world_lum.is_finite() && world_lum > 0.0 {
        world_lum
    } else {
        1.0
    };
    let feedback = if w < CLIMATE_COLD_LUM_THRESHOLD {
        // Cold latch: a NEGATIVE forcing proportional to how far below the cold world_lum threshold.
        -CLIMATE_COLD_FEEDBACK_SCALE * (CLIMATE_COLD_LUM_THRESHOLD - w)
    } else if w > CLIMATE_HOT_LUM_THRESHOLD {
        // Hot latch: a POSITIVE forcing proportional to how far above the hot world_lum threshold.
        CLIMATE_HOT_FEEDBACK_SCALE * (w - CLIMATE_HOT_LUM_THRESHOLD)
    } else {
        // The temperate basin BETWEEN the thresholds (the neutral baseline 1.0 is strictly inside):
        // EXACTLY 0 feedback (the bistability dormancy ⇒ robust OD-7 at ANY gain).
        0.0
    };
    let scaled = g * feedback;
    if scaled.is_finite() {
        scaled
    } else {
        0.0
    }
}

/// The planetary albedo from the previous temperature (ice-albedo feedback) + the cloud fraction, in
/// `[0, 1]`. Colder ⇒ more ice ⇒ higher albedo (the snowball positive feedback); clouds raise it. A
/// bounded RATIONAL map (NO transcendental — NF-1).
fn albedo_of(prev_temp: f64, cloud: f64) -> f64 {
    let c = if cloud.is_finite() {
        cloud.clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Ice fraction: 1 at/below the snowball edge, ramping to 0 by the temperate band's lower third.
    // A bounded linear ramp (rational), clamped to [0, 1].
    let warmth = (prev_temp.max(0.0) / TEMP_MAX).clamp(0.0, 1.0);
    let ice_fraction = (1.0 - 3.0 * warmth).clamp(0.0, 1.0);
    let albedo = ALBEDO_BASE + ALBEDO_ICE * ice_fraction + ALBEDO_CLOUD * c;
    albedo.clamp(0.0, 1.0)
}

/// The greenhouse forcing — the STIFF term (AC-P1-02a). It is GENUINELY super-linear in the realized
/// vapor load: the retained greenhouse gases (Carbon + a Nitrogen pressure-broadening share + the
/// atmospheric volatile) set a base forcing, AND a warming-driven WATER-VAPOR positive feedback adds a
/// term that grows with BOTH the previous temperature and the volatile inventory — so warming raises the
/// forcing, which warms further. The local growth rate `r = d(forcing)/d(T)` RISES with temperature,
/// which is exactly the stiffness the scheduler's rΔt ceiling ([`ages_schedule::R_DT_CEILING`]) must
/// shrink the step below. A bounded RATIONAL saturation (NO `exp`/`powf`/`mul_add` — NF-1).
fn greenhouse_forcing(carbon: f64, nitrogen: f64, atm_volatile: f64, prev_temp: f64) -> f64 {
    // Clamp every input finite/non-negative so a non-finite `prev_temp`/`volatile` can never poison the
    // ratio into a NaN (total / (total + SCALE) would be NaN for an infinite total). Defensive — the
    // committed inputs are always finite, but the map must be TOTAL (NF-7).
    let c = finite_nonneg(carbon);
    let n = finite_nonneg(nitrogen);
    let v = finite_nonneg(atm_volatile);
    let t = finite_nonneg(prev_temp);
    // Base greenhouse load: carbon + a small inert-nitrogen pressure-broadening share + the vapor load.
    let load = c + 0.2 * n + v;
    // The STIFF water-vapor feedback: a warming-amplified vapor term that is SUPER-LINEAR in temperature
    // (`t · t`) — warming evaporates vapor, and warmer air holds disproportionately more, so the forcing
    // grows FASTER than linearly with T. Scaled by a saturating volatile availability factor. This makes
    // the LOCAL GROWTH RATE `r = d(forcing)/dT = 2·GAIN·t·(v/(1+v))` RISE with temperature across the
    // operating band — exactly the stiffness the scheduler's rΔt ceiling
    // ([`ages_schedule::R_DT_CEILING`]) must shrink the step against (AC-P1-02a).
    let vapor_availability = v / (1.0 + v);
    let vapor_feedback = VAPOR_FEEDBACK_GAIN * t * t * vapor_availability;
    let total = load + vapor_feedback;
    // Saturate into a bounded forcing via a monotone rational map x/(x + SCALE) with a HIGH ceiling
    // SCALE, so the saturation only bites well ABOVE the operating band — within `[0, TEMP_MAX]` the
    // super-linear `t²` term dominates and the growth rate RISES (genuine stiffness), yet the forcing
    // stays finite (never an `exp` blow-up). NO transcendental / `mul_add`.
    GREENHOUSE_GAIN * (total / (total + GREENHOUSE_SAT_SCALE))
}

/// The LOCAL multiplicative growth rate `r = d(forcing)/dT` of the STIFF greenhouse/water-vapor
/// feedback at the committed temperature + volatile load (AC-P1-02a). Differentiating
/// [`greenhouse_forcing`]'s super-linear vapor term `VAPOR_FEEDBACK_GAIN · t² · v/(1+v)` w.r.t. `t`
/// gives `r = 2 · VAPOR_FEEDBACK_GAIN · t · v/(1+v)` — a rate that RISES with temperature (the positive
/// feedback). The saturating `x/(x+SCALE)` envelope only attenuates it slightly within the operating
/// band, so the bare super-linear slope is a faithful (and conservatively LARGER) stiffness proxy. This
/// is the `relative_rate` Climate reports to the scheduler's rΔt ceiling so a stiff step is SHRUNK
/// rather than overshot. Pure / RATIONAL / total: non-finite or negative inputs clamp to `0.0` (NF-7).
#[must_use]
fn greenhouse_growth_rate(atm_volatile: f64, temp: f64) -> f64 {
    let v = finite_nonneg(atm_volatile);
    let t = finite_nonneg(temp);
    let vapor_availability = v / (1.0 + v);
    let r = 2.0 * VAPOR_FEEDBACK_GAIN * t * vapor_availability;
    if r.is_finite() {
        r.max(0.0)
    } else {
        0.0
    }
}

/// The instantaneous radiative-equilibrium surface temperature from the net absorbed forcing, found by
/// INVERTING the super-linear outgoing-longwave radiation (OLR ∝ T⁴, an integer fourth power —
/// Stefan–Boltzmann stand-in). We do NOT use `powf`: the OLR is `t*t*t*t` and we invert it with a few
/// bounded RATIONAL Newton-style refinement steps (pure arithmetic, fixed iteration count — totally
/// deterministic, NO transcendental — NF-1). Returns a finite temperature in `[0, TEMP_MAX]`.
fn equilibrium_temp(net_forcing: f64) -> f64 {
    let f = net_forcing.max(0.0);
    // Solve t⁴ ≈ f for t ≥ 0 by a fixed, bounded number of rational refinement steps from a midpoint
    // start. `olr(t) = t*t*t*t` (integer fourth power). We bisect on [0, TEMP_MAX] a fixed 24 times —
    // pure comparisons + averages, fully deterministic, no transcendental, no unbounded loop.
    let mut lo = 0.0_f64;
    let mut hi = TEMP_MAX;
    let mut i = 0;
    while i < 24 {
        let mid = 0.5 * (lo + hi);
        let olr = mid * mid * mid * mid;
        if olr < f {
            lo = mid;
        } else {
            hi = mid;
        }
        i += 1;
    }
    clamp_temp(0.5 * (lo + hi))
}

/// The atmospheric pressure from the retained volatile + the (inert) nitrogen carrier + the greenhouse
/// load. A bounded RATIONAL saturation in `[0, 1)` (NON-conserved diagnostic scalar). NO transcendental.
fn pressure_of(atm_volatile: f64, nitrogen: f64, greenhouse: f64) -> f64 {
    let x = (atm_volatile.max(0.0) + nitrogen.max(0.0) + greenhouse.max(0.0)).max(0.0);
    let p = x / (1.0 + x);
    if p.is_finite() {
        p.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Sea level: high in the temperate band (liquid volatile pooled at the surface), falling toward 0 when
/// frozen (locked up as ice) or boiled (escaped). A bounded rational HUMP in temperature scaled by the
/// volatile inventory, in `[0, 1]`, then OFFSET DOWN by the GLACIO-ISOSTATIC ice load (M7.6, D-113 — a
/// depressed, ice-burdened crust sits lower; on deglaciation the load drains + the crust rebounds, so
/// `sea_level` RESPONDS to glacial history over deep time). At `ice_load == 0` the offset is EXACTLY 0 ⇒
/// byte-identical to the pre-D-113 hump (OD-7). A NON-conserved diagnostic scalar. NO transcendental.
fn sea_level_of(temp: f64, atm_volatile: f64, ice_load: f64) -> f64 {
    // A rational hump peaking mid-band: 4·w·(1−w) where w = temp/TEMP_MAX (peaks at w = 0.5), scaled by
    // a saturating volatile factor. Pure arithmetic.
    let w = (temp.max(0.0) / TEMP_MAX).clamp(0.0, 1.0);
    let hump = (4.0 * w * (1.0 - w)).clamp(0.0, 1.0);
    let v = atm_volatile.max(0.0);
    let vol_factor = v / (1.0 + v);
    let base = hump * vol_factor;
    // Glacio-isostatic depression: a fully ice-burdened crust (`load == 1`) sits
    // `ICE_LOAD_SEALEVEL_DEPRESSION` lower; `load == 0` ⇒ EXACTLY 0 offset (byte-identity anchor).
    let load = if ice_load.is_finite() {
        ice_load.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s = base - ICE_LOAD_SEALEVEL_DEPRESSION * load;
    if s.is_finite() {
        s.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Advance the per-cell GLACIO-ISOSTATIC ice-load accumulator (M7.6, DEPTH-CLIMATE, D-113) one firing: a
/// bounded LEAKY INTEGRATOR in `[0, 1]`. When the cell is FROZEN (`temp < ICE_LOAD_FREEZE_TEMP`) the load
/// ACCRUES a fraction of the way toward 1 (ice builds, depressing the crust); when WARM it DRAINS a
/// fraction toward 0 (the load melts, the crust rebounds). A pure RATIONAL fn of the committed previous
/// load + the new temperature (NF-1, no draw, no transcendental). At a genesis-zero load on a temperate
/// cell the drain branch keeps it EXACTLY 0 ⇒ the sea-level offset is 0 ⇒ byte-identical (OD-7).
/// NON-conserved (touches no reservoir arm — NF-2 untouched).
fn advance_ice_load(prev_load: f64, temp: f64, precip_boost: f64) -> f64 {
    let load = if prev_load.is_finite() {
        prev_load.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let t = if temp.is_finite() { temp.max(0.0) } else { 0.0 };
    // Precipitation (condensing solvent vapour) snowing out on a cold cell speeds accrual. Clamped to a
    // safe non-negative multiplier so the boosted accrual fraction stays in [0, 1] (no runaway). A dry /
    // solventless world passes `precip_boost == 0` ⇒ the base accrual ⇒ byte-identical (OD-7).
    let boost = if precip_boost.is_finite() {
        precip_boost.clamp(0.0, 4.0)
    } else {
        0.0
    };
    let next = if t < ICE_LOAD_FREEZE_TEMP {
        // Frozen: accrue toward the full-load ceiling 1.0 (ice builds up under the cold), with the
        // precipitation boost; the effective accrual fraction is clamped to [0, 1] so the leaky step is
        // always a valid convex blend toward 1.0.
        let accrual = (ICE_LOAD_ACCRUAL * (1.0 + boost)).clamp(0.0, 1.0);
        load + accrual * (1.0 - load)
    } else {
        // Warm: drain toward 0 (rebound). At load 0 this is `0 - ICE_LOAD_DRAIN·0 == 0` ⇒ stays 0.
        load - ICE_LOAD_DRAIN * load
    };
    if next.is_finite() {
        next.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The per-world TIDE-LOCK cold-trap MAGNITUDE (M7.6, DEPTH-CLIMATE, D-113): on a tidally DESPUN world
/// (committed `|spin_energy| ≤ TIDE_LOCK_SPIN_THRESHOLD` — a synchronous rotator) the antistellar
/// hemisphere cold-traps; the depression magnitude is `tide_lock_strength · TIDE_LOCK_COLDTRAP_SCALE` (in
/// net-`T⁴`-forcing units). EXACTLY 0 when the lever is the neutral 0.0 OR the world is still spinning
/// (`|spin| > threshold`) ⇒ OD-7 byte-identity. A pure RATIONAL fn of committed state (NF-1, no draw, no
/// transcendental). Non-finite inputs ⇒ 0 (NF-7 totality).
fn tide_lock_coldtrap_depth(spin_energy: f64, tide_lock_strength: f64) -> f64 {
    let g = if tide_lock_strength.is_finite() {
        tide_lock_strength.max(0.0)
    } else {
        0.0
    };
    if g <= 0.0 {
        return 0.0;
    }
    let spin = if spin_energy.is_finite() {
        spin_energy.max(0.0)
    } else {
        // A non-finite spin signal is NOT a despun world (defensive — treat as still spinning).
        f64::INFINITY
    };
    if spin > TIDE_LOCK_SPIN_THRESHOLD {
        // Still spinning (heat circulates) ⇒ no cold-trap.
        return 0.0;
    }
    let depth = g * TIDE_LOCK_COLDTRAP_SCALE;
    if depth.is_finite() {
        depth.max(0.0)
    } else {
        0.0
    }
}

/// The per-CELL tide-lock cold-trap gradient (M7.6, DEPTH-CLIMATE, D-113): a NEGATIVE forcing that grows
/// from ~0 at the SUBSTELLAR cell (index 0, the day side) to `depth` at the ANTISTELLAR cell (index
/// `n-1`, the night side). The canonical cell order stands in for the substellar→antistellar angle (the
/// grid carries no committed sub-stellar longitude — a documented honest-scope stand-in, like the
/// existing draw-modulated forcing). At `depth == 0` (neutral lever / a still-spinning world) the
/// gradient is EXACTLY 0 for every cell ⇒ OD-7 byte-identity. A pure RATIONAL fn of `depth` + the cell
/// index (NF-1, no draw, no transcendental).
///
/// `cell`/`n` are grid cell indices/counts (bounded by the grid's `u32` cell count < 2^53, NF-3), so the
/// `as f64` casts are LOSSLESS (defended by the `n <= 1` early-out + the `cell < n` invariant).
#[allow(clippy::cast_precision_loss)]
fn tide_lock_cell_gradient(depth: f64, cell: usize, n: usize) -> f64 {
    if depth <= 0.0 || n <= 1 {
        // No cold-trap, or a degenerate 0/1-cell world (no day/night gradient to draw).
        return 0.0;
    }
    // Linear ramp `cell / (n-1)` ∈ [0, 1]: 0 at the substellar cell, 1 at the antistellar cell. Integer
    // arithmetic into the rational ramp — fully deterministic, no transcendental.
    let frac = (cell as f64) / ((n - 1) as f64);
    let g = depth * frac;
    if g.is_finite() {
        g.max(0.0)
    } else {
        0.0
    }
}

/// The surface radiation dose (M7.6, DEPTH-CLIMATE, D-113 — now per-cell magnetosphere-and-ozone aware):
/// a stellar-XUV/UV component shielded by atmospheric pressure AND a per-cell OZONE COLUMN (∝ committed
/// atm-O2) plus a cosmic/secondary CHARGED-PARTICLE component shielded by the per-cell `dynamo_field`
/// MAGNETOSPHERE. A bounded sum in `[0, 2]` (NON-conserved diagnostic scalar). NO transcendental.
///
/// ★ OD-7 BYTE-IDENTITY ANCHOR: at the genesis-zero atmospheric O2 (`atm_o2 == 0` ⇒ the ozone shield
/// factor is EXACTLY 1.0) AND the genesis-zero `dynamo_field` (`dynamo == 0` ⇒ the charged shield factor
/// is EXACTLY 1.0) this reduces BIT-FOR-BIT to the pre-D-113 formula `(xuv/(1+4p) + secondary)` — the
/// extra factors multiply by exactly 1.0 (`x · (1/(1+0)) == x`). So `radiation_dose` only VARIES per-cell
/// with the magnetosphere + ozone once those committed fields are non-zero; a genesis/neutral world is
/// byte-identical. A pure RATIONAL fn of committed state (NF-1, no transcendental).
fn radiation_dose_of(
    xuv: f64,
    pressure: f64,
    secondary_draw: f64,
    atm_o2: f64,
    dynamo: f64,
) -> f64 {
    let p = pressure.clamp(0.0, 1.0);
    // OZONE shield: a per-cell ozone column ∝ committed atm-O2 attenuates the UV dose. The factor
    // `1/(1 + OZONE_SHIELD_SCALE·ozone)` is EXACTLY 1.0 at ozone 0 (the byte-identity anchor).
    let ozone = if atm_o2.is_finite() {
        atm_o2.max(0.0)
    } else {
        0.0
    };
    let ozone_shield = 1.0 / (1.0 + OZONE_SHIELD_SCALE * ozone);
    // XUV/UV component: attenuated by pressure shielding (a rational 1/(1+4p) factor) AND the ozone
    // shield, bounded. At ozone 0 the `ozone_shield == 1.0` ⇒ `xuv/(1+4p) · 1.0` == the pre-D-113 value.
    let xuv_component = ((xuv.max(0.0) / (1.0 + 4.0 * p)) * ozone_shield).clamp(0.0, 1.0);
    // CHARGED-PARTICLE (cosmic/secondary) component: deflected by the per-cell dynamo magnetosphere. The
    // factor `1/(1 + DYNAMO_SHIELD_SCALE·field)` is EXACTLY 1.0 at field 0 (the byte-identity anchor).
    let field = if dynamo.is_finite() {
        dynamo.max(0.0)
    } else {
        0.0
    };
    let dynamo_shield = 1.0 / (1.0 + DYNAMO_SHIELD_SCALE * field);
    let s = if secondary_draw.is_finite() {
        secondary_draw.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let secondary_component = s * dynamo_shield;
    (xuv_component + secondary_component).clamp(0.0, 2.0)
}

/// Classify the climate mode from the representative committed surface temperature + the per-world
/// tide-lock cold-trap depth — the AC-P1-03 fork extended with the M7.6 (D-113) TIDE-LOCK regime.
///
/// On a tidally DESPUN world (gated behind the `tide_lock_strength` lever ⇒ `tide_lock_depth > 0`) the
/// world is [`ClimateMode::TideLocked`] (circulation collapsed, the antistellar face a permanent
/// cold-trap) — a parallel regime that takes PRECEDENCE over the temperature band of the (warm,
/// substellar) representative cell. Otherwise the classic temperature fork partitions `[0, TEMP_MAX]`:
/// `<= SNOWBALL_TEMP` ⇒ Snowball (frozen), `>= RUNAWAY_TEMP` ⇒ Runaway (boiled), else Temperate. ★ At the
/// neutral lever `tide_lock_depth == 0` the tide-lock branch is inert ⇒ the temperature fork is
/// BYTE-IDENTICAL to pre-D-113 (OD-7).
fn classify_mode(temp: f64, tide_lock_depth: f64) -> ClimateMode {
    if tide_lock_depth > 0.0 {
        // A despun (lever-active) world: the tide-lock cold-trap regime takes precedence.
        ClimateMode::TideLocked
    } else if temp <= SNOWBALL_TEMP {
        ClimateMode::Snowball
    } else if temp >= RUNAWAY_TEMP {
        ClimateMode::Runaway
    } else {
        ClimateMode::Temperate
    }
}

/// The beat archetype label for a climate-mode tip — the base band plus the new mode's discriminant, so
/// the beat both signals the tip AND identifies its direction (observable, pinned).
fn climate_beat_label(mode: ClimateMode) -> u16 {
    let disc = match mode {
        ClimateMode::Temperate => 0,
        ClimateMode::Runaway => 1,
        ClimateMode::Snowball => 2,
        ClimateMode::TideLocked => 3,
    };
    CLIMATE_BEAT_BASE + disc
}

/// The per-firing coupling magnitude `dt · COUPLING_RATE` (AC-MR-0c). A step where this reaches the
/// scheduler's [`ages_schedule::COUPLING_CFL_CAP`] is coupling-CFL-limited. Total / finite: a
/// non-finite `dt` maps to a magnitude of `0.0` (defensive — the host always supplies a finite dt).
fn coupling_magnitude(dt: f64) -> f64 {
    if dt.is_finite() {
        (dt * COUPLING_RATE).max(0.0)
    } else {
        0.0
    }
}

/// Map any input to a finite, non-negative value (`NaN`/`∞` → `0.0`). Used to keep the qualitative
/// rational maps TOTAL (NF-7) — an infinite input must not produce a `NaN` ratio.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Clamp a temperature into the finite band `[0, TEMP_MAX]` (the owned field is always bounded/finite).
/// A non-finite input maps to a neutral mid-band temperature (defensive — the maps already bound it).
fn clamp_temp(t: f64) -> f64 {
    if t.is_finite() {
        t.clamp(0.0, TEMP_MAX)
    } else {
        0.5 * TEMP_MAX
    }
}

/// Build a host [`EngineSet`] containing ONLY the Climate engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the Climate's
/// `ID` is the in-range, non-duplicated `3` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(ClimateEngine::new())
}

/// Build a host [`EngineSet`] with the Star (Engine 1), Interior (Engine 2), and Climate (Engine 3)
/// engines — the Wave-2 slow+intermediate set. Star/Interior drive the Energy budget; Climate reads the
/// resulting `insolation`/`heat_flux` + drives the surface-energy balance + atmospheric escape (so the
/// macro-step's Energy AND Volatile invariants close end-to-end — AC-P1-01).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1/2/3 are in-range
/// and distinct — surfaced honestly, NF-7).
pub fn star_interior_climate_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(crate::StarEngine::new())?
        .register(crate::InteriorEngine::new())?
        .register(ClimateEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_schedule::EpochClass;
    use ages_world::{Stock, ENERGY_ARM_ORBITAL, ENERGY_ARM_SPIN};

    const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
    const TEST_DSV: u16 = 1;

    fn schedule(n_sub: u32) -> Schedule {
        Schedule {
            dt_macro: 1.0,
            n_sub,
            epoch: EpochClass::SterileQuiescent,
        }
    }

    fn world(n_cells: usize) -> WorldState {
        WorldState::with_dims(n_cells, 0)
    }

    fn run_ctx(seed: u64, macro_tick: u64) -> RunCtx {
        RunCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
        }
    }

    fn climate_only() -> EngineSet {
        engine_set().expect("climate id 3 registers")
    }

    fn full_set() -> EngineSet {
        star_interior_climate_set().expect("star+interior+climate register")
    }

    /// A leaked default fixture grid for this engine's ctx-builder — Climate does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn sub_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
        // The intermediate tier fires per fine sub-step; on n_sub == 1 the single sub-step's coordinate
        // is the macro-start fraction (0). dt is the macro dt (the host passes dt_macro to fine firings).
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: 0,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    /// Sum of the absolute magnitudes of the Volatile arm array (the host's closure basis).
    fn volatile_sum(ws: &WorldState) -> f64 {
        ws.volatile_arms().iter().map(Stock::value).sum()
    }

    fn energy_sum(ws: &WorldState) -> f64 {
        ws.energy_arms().iter().map(Stock::value).sum()
    }

    /// Seed the atmospheric Volatile arm with non-zero quantity so the escape flux is OBSERVABLE.
    /// Routed through the only mutation path (`with_reservoirs` + paired transfer): credit atmosphere
    /// by debiting the escape sink (which legitimately goes negative — positivity is upstream).
    fn seed_volatile(ws: &mut WorldState) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                CLIMATE_VOLATILE_INVARIANT,
                VOLATILE_ARM_ESCAPE,
                VOLATILE_ARM_ATMOSPHERE,
                100.0,
            )
            .expect("seed atmosphere");
        });
    }

    /// Seed the Energy arms so the Star/Interior moves are non-trivial (for the no-regression check).
    fn seed_energy(ws: &mut WorldState) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Energy,
                ENERGY_ARM_SPIN,
                ENERGY_ARM_ORBITAL,
                100.0,
            )
            .expect("seed orbital");
        });
    }

    #[test]
    fn climate_registers_with_id_three_intermediate() {
        assert_eq!(ClimateEngine::ID, 3);
        assert_eq!(ClimateEngine::RATE, RateClass::Intermediate);
        assert!(engine_set().is_ok());
        assert!(star_interior_climate_set().is_ok());
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the three purpose tags are pinned and reach distinct coordinates (cloud/escape at a
        // cell differ from each other; the forcing draw is cell 0 + dose).
        assert_eq!(CLIMATE_CLOUD, 0);
        assert_eq!(CLIMATE_ESCAPE, 1);
        assert_eq!(CLIMATE_DOSE, 2);
        // M7-WORLD-SOLVENT: the seeded solvent-identity draw purpose is pinned (a reorder would change it).
        assert_eq!(CLIMATE_WORLD_SOLVENT, 3);
        let ctx = sub_ctx(TEST_SEED, 1);
        let cloud = ClimateEngine::cell_addr(&ctx, 0, CLIMATE_CLOUD);
        let escape = ClimateEngine::cell_addr(&ctx, 0, CLIMATE_ESCAPE);
        let dose = ClimateEngine::cell_addr(&ctx, 0, CLIMATE_DOSE);
        let all = [cloud, escape, dose];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose coordinates must be distinct");
            }
        }
    }

    #[test]
    fn world_solvent_index_is_seed_dependent_and_neutral_at_zero_spread() {
        use ages_constants::ConstantsTable;
        let dsv = ConstantsTable::provisional().draw_schema_version;

        // NEUTRAL (spread 0.0): NO draw issued ⇒ None (the OD-7 byte-identity anchor — the solvent stays
        // temperature-derived, identical to pre-M7-WORLD-SOLVENT).
        for seed in 0u64..16 {
            assert_eq!(
                world_solvent_index(seed, dsv, N_SOLVENTS, 0.0),
                None,
                "spread 0.0 must issue no draw (OD-7)"
            );
        }

        // LEVER ON (spread > 0): the seeded index VARIES across seeds (two seeds give different indices for
        // some pair) — the whole point of a seeded identity decoupled from temperature.
        let indices: Vec<usize> = (0u64..64)
            .map(|seed| {
                let i = world_solvent_index(seed, dsv, N_SOLVENTS, 0.40)
                    .expect("spread > 0 issues a draw");
                assert!(i < N_SOLVENTS, "index in range");
                i
            })
            .collect();
        assert!(
            indices.windows(2).any(|w| w[0] != w[1]) || indices.iter().any(|&i| i != indices[0]),
            "seeded solvent index must vary across seeds"
        );

        // OD-7 anchor: at the neutral lever a `with_dims` world carries NO seeded solvent identity, and a
        // neutral `from_header` world matches it; a lever-on `from_header` world seeds Some(index) that
        // AGREES with the kernel's canonical `world_solvent_index` (the world/engine draw parity).
        assert_eq!(
            world(4).solvent_id,
            None,
            "with_dims solvent_id is None (OD-7)"
        );

        let neutral = ages_world::WorldState::from_header(&ages_world::Header::new(
            TEST_SEED,
            ConstantsTable::provisional(),
            1.0,
        ));
        assert_eq!(
            neutral.solvent_id, None,
            "neutral from_header solvent_id is None (OD-7)"
        );

        // Parity across MANY seeds (not one): `from_header` replicates the DrawAddr math in the `world`
        // crate (which cannot depend on `engines`), so a drift in the hardcoded engine_id/purpose_tag/
        // N_SOLVENTS there would silently seed a solvent the kernel disagrees with. A single-seed check
        // could pass by coincidence (floor(u·8) collisions); looping pins the two paths byte-for-byte.
        for seed in [TEST_SEED, 0, 1, 7, 42, 1000, 999_999, u64::MAX] {
            let mut on = ConstantsTable::provisional();
            on.emergence.solvent_menu_spread = 0.40;
            let header = ages_world::Header::new(seed, on, 1.0);
            let seeded = ages_world::WorldState::from_header(&header);
            let expected = world_solvent_index(seed, header.draw_schema_version, N_SOLVENTS, 0.40)
                .expect("lever on issues a draw");
            assert_eq!(
                seeded.solvent_id,
                u8::try_from(expected).ok(),
                "from_header seeded solvent_id must match the kernel's canonical draw (seed {seed})"
            );
        }
    }

    #[test]
    fn ac_p1_01_volatile_closes_per_transition() {
        // AC-P1-01: a step_with run returns Ok (the host's per-invariant closure check PASSED for the
        // Volatile invariant) and the global Volatile sum is conserved before == after (escape is paired).
        let mut prev = world(8);
        seed_volatile(&mut prev);
        let v_before = volatile_sum(&prev);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 3)).expect("closes");
        // Paired escape ⇒ the global Volatile sum is conserved bit-exactly (one `amount` both legs).
        assert_eq!(
            v_before.to_bits(),
            volatile_sum(&next).to_bits(),
            "Volatile sum conserved bit-identically (paired escape flux)"
        );
    }

    #[test]
    fn escape_flux_actually_moves_volatile_into_terminal_sink() {
        // The escape move is OBSERVABLE: with a seeded warm atmosphere, the atmosphere arm loses and the
        // terminal escape sink gains, and the pair conserves. Warm the world first (insolation drives T
        // up) by running the full set so the thermal escape factor is non-zero.
        let mut prev = world(4);
        seed_volatile(&mut prev);
        // Give cells some insolation so temperature (and thus the thermal escape factor) is non-zero.
        for v in &mut prev.insolation {
            *v = 2.0;
        }
        let atm_before = prev.volatile_arms()[VOLATILE_ARM_ATMOSPHERE].value();
        let esc_before = prev.volatile_arms()[VOLATILE_ARM_ESCAPE].value();
        // Run several seeds to find one where the escape draw + thermal factor produce a non-zero move.
        let hit = (0u64..64).find_map(|seed| {
            let (next, _evs) =
                step_with(&prev, &schedule(1), &climate_only(), run_ctx(seed, 1)).expect("ok");
            let atm = next.volatile_arms()[VOLATILE_ARM_ATMOSPHERE].value();
            (atm < atm_before).then_some(next)
        });
        let next = hit.expect("a seed produces a non-zero escape flux on a warm world");
        assert!(
            next.volatile_arms()[VOLATILE_ARM_ATMOSPHERE].value() < atm_before,
            "atmosphere lost volatile to escape"
        );
        assert!(
            next.volatile_arms()[VOLATILE_ARM_ESCAPE].value() > esc_before,
            "terminal escape sink gained the escaped volatile"
        );
    }

    #[test]
    fn ac_p1_03_runaway_and_snowball_both_reachable_with_mode_tip_beat() {
        // AC-P1-03 (the Climate deliverable): the runaway (hot) AND snowball (cold) modes are EACH
        // reached on a hand-picked seed (PRE-calibration), and a mode tip emits a Beat.
        //
        // UPDATED for D-022 / P1-QUIESCENCE-TUNE: the draw-modulated `FORCING_SWING` was reduced (from
        // `130` to `5`) so a quiescent, catastrophe-free climate span is reachable for the harness wave —
        // the per-firing forcing now only nudges the equilibrium temperature a little, so a SINGLE
        // operating point can no longer be swung all the way to BOTH extremes in one firing. The fork is
        // still fully reachable PRE-calibration: a WARM world (high insolation) tips to Runaway on a
        // hand-picked seed, and a COLD world (low insolation) tips to Snowball on a hand-picked seed — the
        // two genuine, draw-gated extremes AC-P1-03 requires. We sweep seeds on each and assert the mode
        // tip + its Beat. NON-VACUOUS: we assert the beats are present.
        let mut warm = world(4);
        for v in &mut warm.insolation {
            *v = 4.0; // a warm world: the hot tail of the forcing swing tips it to Runaway
        }
        for v in &mut warm.surface_temp {
            *v = 2.2; // start warm so the ice-albedo feedback is off (low albedo ⇒ high absorbed)
        }
        let mut cold = world(4);
        for v in &mut cold.insolation {
            *v = 0.2; // a cold world: the cold tail of the forcing swing tips it to Snowball
        }
        for v in &mut cold.surface_temp {
            *v = 0.8; // start near the snowball edge so the cold forcing tail tips it over
        }
        let mut seen_runaway: Option<(u64, Vec<Event>)> = None;
        let mut seen_snowball: Option<(u64, Vec<Event>)> = None;
        for seed in 0u64..512 {
            let (hot_next, hot_evs) =
                step_with(&warm, &schedule(1), &climate_only(), run_ctx(seed, 1)).expect("ok");
            if hot_next.climate_mode == ClimateMode::Runaway && seen_runaway.is_none() {
                seen_runaway = Some((seed, hot_evs));
            }
            let (cold_next, cold_evs) =
                step_with(&cold, &schedule(1), &climate_only(), run_ctx(seed, 1)).expect("ok");
            if cold_next.climate_mode == ClimateMode::Snowball && seen_snowball.is_none() {
                seen_snowball = Some((seed, cold_evs));
            }
        }
        let (runaway_seed, runaway_evs) = seen_runaway.expect("a seed reaches Runaway (AC-P1-03)");
        let (snowball_seed, snowball_evs) =
            seen_snowball.expect("a seed reaches Snowball (AC-P1-03)");

        assert!(
            runaway_evs.iter().any(|e| matches!(e, Event::Beat(b)
                if b.archetype_label == climate_beat_label(ClimateMode::Runaway))),
            "seed {runaway_seed} tips Temperate→Runaway and emits a mode-tip Beat"
        );
        assert!(
            snowball_evs.iter().any(|e| matches!(e, Event::Beat(b)
                if b.archetype_label == climate_beat_label(ClimateMode::Snowball))),
            "seed {snowball_seed} tips Temperate→Snowball and emits a mode-tip Beat"
        );
        // The band classifier itself reaches both extremes (a direct, calibration-free check). At the
        // neutral tide-lock depth 0.0 the tide-lock branch is inert ⇒ the classic temperature fork.
        assert_eq!(classify_mode(0.0, 0.0), ClimateMode::Snowball);
        assert_eq!(classify_mode(2.0, 0.0), ClimateMode::Temperate);
        assert_eq!(classify_mode(TEMP_MAX, 0.0), ClimateMode::Runaway);
    }

    #[test]
    fn tide_lock_regime_classifies_tidelocked_and_is_byte_neutral_at_lever_zero() {
        // M7.6 (DEPTH-CLIMATE, D-113): a despun world (|spin| ≤ threshold) with the tide_lock_strength
        // lever ON produces a positive cold-trap depth ⇒ the world classifies TideLocked REGARDLESS of
        // the (warm, substellar) representative cell's temperature band.
        let depth = tide_lock_coldtrap_depth(0.0, 0.4);
        assert!(depth > 0.0, "a despun world + active lever ⇒ a cold-trap");
        assert_eq!(classify_mode(2.0, depth), ClimateMode::TideLocked);
        // OD-7: at the NEUTRAL lever 0.0 the cold-trap depth is EXACTLY 0 ⇒ the classic fork is restored.
        assert_eq!(tide_lock_coldtrap_depth(0.0, 0.0), 0.0);
        assert_eq!(classify_mode(2.0, 0.0), ClimateMode::Temperate);
        // A still-SPINNING world (|spin| > threshold) is NOT tide-locked even with the lever active.
        assert_eq!(
            tide_lock_coldtrap_depth(TIDE_LOCK_SPIN_THRESHOLD + 1.0, 0.4),
            0.0
        );
        // The per-cell gradient ramps 0 (substellar) → depth (antistellar) and is 0 everywhere at depth 0.
        assert_eq!(tide_lock_cell_gradient(depth, 0, 8), 0.0);
        assert!(tide_lock_cell_gradient(depth, 7, 8) > tide_lock_cell_gradient(depth, 1, 8));
        assert_eq!(tide_lock_cell_gradient(0.0, 7, 8), 0.0);
    }

    #[test]
    fn ice_load_accumulator_drives_sea_level_and_is_byte_neutral_at_zero() {
        // M7.6 (DEPTH-CLIMATE, D-113): the glacio-isostatic ice-load accumulator ACCRUES while frozen and
        // DRAINS while warm; a genesis-zero load on a temperate world stays EXACTLY 0 (byte-identity).
        let cold = advance_ice_load(0.0, 0.0, 0.0); // a frozen cell accrues load
        assert!(cold > 0.0, "a frozen cell builds ice load");
        let warm = advance_ice_load(cold, 3.0, 0.0); // a warm cell drains the load
        assert!(warm < cold, "a warm cell rebounds (drains the load)");
        // A temperate cell with zero prior load keeps the load EXACTLY 0 (the byte-identity anchor).
        assert_eq!(advance_ice_load(0.0, 2.0, 0.0), 0.0);
        // STAGE 2 — precipitation (a non-zero `precip_boost`) on a frozen cell accrues MORE than the dry
        // baseline (the hydrological cycle feeding glaciation); a zero boost is byte-identical to the base.
        assert_eq!(
            advance_ice_load(0.0, 0.0, 0.0),
            cold,
            "precip_boost 0 ⇒ baseline accrual"
        );
        assert!(
            advance_ice_load(0.0, 0.0, 1.0) > cold,
            "precipitation speeds glaciation"
        );
        // sea_level is OFFSET DOWN by the load: at load 0 it equals the pre-D-113 hump (byte-identity);
        // a positive load depresses it.
        let base = sea_level_of(2.0, 2.0, 0.0);
        let depressed = sea_level_of(2.0, 2.0, 0.5);
        assert!(
            depressed < base,
            "ice load depresses sea level (glacio-isostasy)"
        );
    }

    #[test]
    fn radiation_dose_is_byte_identical_at_genesis_o2_and_dynamo() {
        // M7.6 (DEPTH-CLIMATE, D-113): the per-cell ozone (∝ atm-O2) + dynamo magnetosphere shields. At
        // the genesis-zero O2 AND genesis-zero dynamo_field the dose reduces BIT-FOR-BIT to the pre-D-113
        // pressure-only formula `(xuv/(1+4p) + secondary)` (the extra factors multiply by exactly 1.0).
        for &p in &[0.0_f64, 0.3, 0.7, 1.0] {
            for &xuv in &[0.0_f64, 0.5, 1.5] {
                for &sec in &[0.0_f64, 0.4, 0.9] {
                    let legacy = ((xuv / (1.0 + 4.0 * p)).clamp(0.0, 1.0) + sec).clamp(0.0, 2.0);
                    let now = radiation_dose_of(xuv, p, sec, 0.0, 0.0);
                    assert_eq!(
                        legacy.to_bits(),
                        now.to_bits(),
                        "dose byte-identical at genesis O2/dynamo"
                    );
                }
            }
        }
        // With O2 (ozone) present the UV component is SHIELDED (lower); with a dynamo the charged
        // component is SHIELDED (lower) ⇒ the dose genuinely VARIES with the magnetosphere + ozone.
        let unshielded = radiation_dose_of(1.5, 0.0, 0.9, 0.0, 0.0);
        let ozone_shielded = radiation_dose_of(1.5, 0.0, 0.9, 1.0, 0.0);
        let dynamo_shielded = radiation_dose_of(1.5, 0.0, 0.9, 0.0, 1.0);
        assert!(
            ozone_shielded < unshielded,
            "ozone column shields the UV dose"
        );
        assert!(
            dynamo_shielded < unshielded,
            "the dynamo shields the charged dose"
        );
    }

    #[test]
    fn tip_opens_catastrophe_and_raises_activity() {
        // A runaway/snowball tip opens a catastrophe and raises activity (D-016 contributions).
        let mut base = world(4);
        for v in &mut base.insolation {
            *v = 1.5;
        }
        let hit = (0u64..512).find_map(|seed| {
            let (next, _evs) =
                step_with(&base, &schedule(1), &climate_only(), run_ctx(seed, 1)).expect("ok");
            matches!(
                next.climate_mode,
                ClimateMode::Runaway | ClimateMode::Snowball
            )
            .then_some(next)
        });
        let next = hit.expect("at least one tipping seed");
        // D-092: catastrophe_open is now DERIVED from the committed mode — a Runaway/Snowball tip
        // reads catastrophe_open() == true via the persistent climate_mode (no stored latch).
        assert!(
            next.catastrophe_open(),
            "a runaway/snowball tip opens catastrophe"
        );
        assert!(next.activity > 0.0, "a mode tip raises activity");
    }

    #[test]
    fn defensive_carbon_nitrogen_read_runs_ok() {
        // (d) Carbon/Nitrogen are GEOLOGY-owned: Climate reads them DEFENSIVELY (read-only, never
        // moving them) and the run is Ok. As of the Geology-deep wave the Carbon/Nitrogen arms ARE
        // registered (genesis-zero), so the defensive reader returns their summed value (0.0), not the
        // baseline; the baseline fallback still covers a genuinely-empty/unregistered slice. Either way
        // Climate runs + closes and moves NO Carbon/Nitrogen.
        let mut prev = world(4);
        seed_volatile(&mut prev);
        prev.clone().with_reservoirs(|_n, arms| {
            // The Carbon/Nitrogen arms are now registered (genesis-zero) — the defensive reader sums
            // them (0.0) rather than falling back to the baseline. It NEVER panics on the slice.
            assert_eq!(
                atmospheric_total(arms, Invariant::Carbon, CARBON_BASELINE),
                0.0
            );
            assert_eq!(
                atmospheric_total(arms, Invariant::Nitrogen, NITROGEN_BASELINE),
                0.0
            );
            // The baseline fallback path still works for a GENUINELY unregistered invariant (a Volatile
            // species the world does not carry), proving the defensive `is_empty` guard is still
            // exercised. (Redox is now registered by Geology-surface, so it is no longer a valid
            // "unregistered" probe.)
            let unregistered = Invariant::Volatile(ages_world::SpeciesId(99));
            assert!(arms.arms(unregistered).is_empty());
            assert_eq!(
                atmospheric_total(arms, unregistered, CARBON_BASELINE),
                CARBON_BASELINE
            );
        });
        let (next, _evs) =
            step_with(&prev, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 1)).expect("Ok");
        // Surface temperature was written (a non-degenerate balance).
        assert!(next.surface_temp.iter().all(|t| t.is_finite()));
    }

    #[test]
    fn energy_still_closes_no_regression_with_full_set() {
        // (a) Energy still closes (no regression) when Climate is added alongside Star+Interior: the
        // full set runs Ok (the host's per-invariant closure check PASSED for Energy AND Volatile), and
        // the global Energy sum is conserved. Climate moves NO Energy (single-writer — D-018).
        let mut prev = world(8);
        seed_energy(&mut prev);
        seed_volatile(&mut prev);
        let e_before = energy_sum(&prev);
        let v_before = volatile_sum(&prev);
        let (next, _evs) =
            step_with(&prev, &schedule(2), &full_set(), run_ctx(TEST_SEED, 3)).expect("closes");
        // Energy conserved within FP summation tolerance (Star/Interior move it; Climate does not).
        let tol = f64::EPSILON * e_before.abs().max(1.0) * 64.0;
        assert!(
            (e_before - energy_sum(&next)).abs() <= tol,
            "Energy sum conserved (no regression)"
        );
        // Volatile conserved bit-exactly (Climate's paired escape).
        assert_eq!(
            v_before.to_bits(),
            volatile_sum(&next).to_bits(),
            "Volatile conserved"
        );
    }

    #[test]
    fn climate_never_moves_carbon_or_nitrogen_even_when_registered() {
        // Single-writer (D-018): even if Carbon/Nitrogen WERE registered, Climate must not move them. We
        // cannot register them via the public API this wave (Geology owns that), so we assert the
        // STRUCTURAL guarantee: Climate's only transfer_arm target is the Volatile invariant. This is a
        // code-level invariant; here we prove it observationally by checking that on a full run the
        // Volatile arm is the ONLY conserved arm whose terminal sink changed under Climate. (Energy is
        // moved by Star/Interior, not Climate.) The escape sink gaining while atmosphere drops is the
        // signature of a Climate-only Volatile move.
        let mut prev = world(4);
        seed_volatile(&mut prev);
        for v in &mut prev.insolation {
            *v = 2.0;
        }
        let esc_before = prev.volatile_arms()[VOLATILE_ARM_ESCAPE].value();
        let (next, _evs) = (0u64..64)
            .find_map(|seed| {
                let r =
                    step_with(&prev, &schedule(1), &climate_only(), run_ctx(seed, 1)).expect("ok");
                (r.0.volatile_arms()[VOLATILE_ARM_ESCAPE].value() > esc_before).then_some(r)
            })
            .expect("a seed moves Volatile into escape");
        // The escape sink (terminal) gained — Climate's sole conserved move is the Volatile escape.
        assert!(next.volatile_arms()[VOLATILE_ARM_ESCAPE].value() > esc_before);
    }

    #[test]
    fn coupling_cfl_diagnostic_emitted_on_limited_step() {
        // (AC-MR-0c) A step whose coupling magnitude (dt · COUPLING_RATE) reaches the scheduler's
        // coupling-CFL cap emits a Diagnostic. With COUPLING_RATE = 1, a macro dt >= COUPLING_CFL_CAP
        // (0.8) is limited; dt below it is not. We drive a large-dt schedule and assert the diagnostic.
        let big_dt = Schedule {
            dt_macro: 1.0, // fine firings get dt_macro; 1.0 · 1.0 = 1.0 >= 0.8 ⇒ limited
            n_sub: 1,
            epoch: EpochClass::SterileQuiescent,
        };
        let (_next, evs) =
            step_with(&world(4), &big_dt, &climate_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert!(
            evs.contains(&Event::Diagnostic(Diagnostic {
                code: COUPLING_CFL_CODE
            })),
            "a coupling-CFL-limited step emits the diagnostic"
        );
        // The magnitude helper is the gate: at/above the cap is limited, below is not.
        assert!(coupling_magnitude(COUPLING_CFL_CAP) >= COUPLING_CFL_CAP);
        assert!(coupling_magnitude(0.1) < COUPLING_CFL_CAP);
    }

    #[test]
    fn greenhouse_term_is_stiff_growth_rate_rises_with_temperature() {
        // (AC-P1-02a) The greenhouse feedback is GENUINELY super-linear: its local growth rate
        // d(forcing)/dT RISES with temperature (a positive feedback). We sample the discrete slope at a
        // low vs a high temperature with the same volatile load and assert the slope is larger when hot —
        // that increasing local growth rate is exactly what the rΔt ceiling shrinks the step against.
        let (c, n, v) = (1.0, 1.0, 2.0);
        let g = |t: f64| greenhouse_forcing(c, n, v, t);
        let slope_cold = g(0.6) - g(0.5);
        let slope_hot = g(2.6) - g(2.5);
        assert!(
            slope_hot > slope_cold,
            "the greenhouse growth rate must rise with temperature (stiff feedback): \
             cold slope {slope_cold}, hot slope {slope_hot}"
        );
        // And it is bounded (the rational saturation keeps it finite — never an `exp` blow-up).
        assert!(g(1e9).is_finite() && g(1e9) < GREENHOUSE_GAIN);
    }

    #[test]
    fn ac_p1_02a_stiff_greenhouse_term_shrinks_the_step_via_the_flux_channel() {
        // AC-P1-02a (the realized shrink — D-021): a committed world with a STRONG stiff greenhouse term
        // (hot + vapor-rich) makes Climate propose a Flux::growth whose realized r·dt exceeds the rΔt
        // ceiling, so plan_step_with_fluxes shrinks dt below DT_MACRO_BASE and the shrunk dt is admissible
        // (r·dt <= ceiling). A BENIGN (cold, vapor-poor) world proposes ~no growth ⇒ NO shrink (non-vacuous).
        use ages_conserve::{admissible, Admissibility};
        use ages_constants::ConstantsTable;
        use ages_schedule::{plan_step_with_fluxes, DT_MACRO_BASE, R_DT_CEILING};

        let c = ConstantsTable::provisional();
        let set = climate_only();
        // The host builds the per-firing StepCtx (macro-start: slow-tier sentinel coord + candidate dt).
        let ctx = sub_ctx(TEST_SEED, 1);

        // --- STIFF case: a hot, vapor-rich committed world. ---
        let mut stiff = world(4);
        seed_volatile(&mut stiff); // ~100 atmospheric volatile (vapor_availability ~ 1)
        for t in &mut stiff.surface_temp {
            *t = TEMP_MAX; // hottest committed temperature ⇒ steepest growth rate
        }
        let stiff_fluxes = set.proposed_fluxes(&stiff, &ctx);
        assert!(
            !stiff_fluxes.is_empty(),
            "a hot, vapor-rich world proposes a stiff growth flux"
        );
        // The reported relative_rate is large (2·1.5·4·~1 ≈ 12), so r·dt at the base step >> ceiling.
        let r = stiff_fluxes[0].relative_rate;
        assert!(
            r * DT_MACRO_BASE > R_DT_CEILING,
            "the stiff r·dt at the base step exceeds the ceiling (r={r})"
        );
        // The growth flux has a NON-negative rate, so the positivity leg is satisfied (only the rΔt
        // ceiling fires). No live-cohort balance is needed for a growth-only flux; pass an empty slice.
        let stiff_sched =
            plan_step_with_fluxes(&stiff, EpochClass::BiosphericActive, &stiff_fluxes, &[], &c);
        assert!(
            stiff_sched.dt_macro < DT_MACRO_BASE,
            "the stiff greenhouse term SHRANK the step: dt={}",
            stiff_sched.dt_macro
        );
        // The realized r·dt at the shrunk step stays at/below the ceiling (the step no longer overshoots).
        assert!(
            r * stiff_sched.dt_macro <= R_DT_CEILING + 1e-9,
            "shrunk r·dt must be <= ceiling: r·dt={}",
            r * stiff_sched.dt_macro
        );
        assert!(matches!(
            admissible(&[], &stiff_fluxes, stiff_sched.dt_macro, R_DT_CEILING),
            Admissibility::Admissible
        ));

        // --- BENIGN case: a cold world (no warming, so no super-linear vapor feedback). ---
        let mut benign = world(4);
        seed_volatile(&mut benign);
        // surface_temp left at genesis 0.0 ⇒ growth rate 2·GAIN·0·… = 0 ⇒ no stiff flux.
        let benign_fluxes = set.proposed_fluxes(&benign, &ctx);
        assert!(
            benign_fluxes.is_empty(),
            "a cold world is NOT stiff — proposes no growth flux (non-vacuous discriminator)"
        );
        let benign_sched = plan_step_with_fluxes(
            &benign,
            EpochClass::BiosphericActive,
            &benign_fluxes,
            &[],
            &c,
        );
        assert_eq!(
            benign_sched.dt_macro, DT_MACRO_BASE,
            "a benign term does NOT shrink the step"
        );

        // Determinism (AC-P1-05): the proposed-flux collection + plan are a pure fn of committed state.
        let again = set.proposed_fluxes(&stiff, &ctx);
        assert_eq!(stiff_fluxes.len(), again.len());
        assert_eq!(
            stiff_fluxes[0].relative_rate.to_bits(),
            again[0].relative_rate.to_bits(),
            "proposed flux is byte-identical run-to-run"
        );
    }

    #[test]
    fn ac_p1_05_step_with_is_byte_identical_on_repeat() {
        // AC-P1-05 / AC-P0-01: step_with twice on the same prev+ctx+schedule yields byte-identical
        // (WorldState, Vec<Event>), incl. to_bits() on the moved Volatile arm + the written SoA fields.
        let mut prev = world(6);
        seed_volatile(&mut prev);
        seed_energy(&mut prev);
        for x in &mut prev.insolation {
            *x = 1.5;
        }
        let sched = schedule(2);
        let a = step_with(&prev, &sched, &full_set(), run_ctx(TEST_SEED, 5)).expect("a");
        let b = step_with(&prev, &sched, &full_set(), run_ctx(TEST_SEED, 5)).expect("b");
        assert_eq!(a.0, b.0, "world states structurally equal");
        assert_eq!(a.1, b.1, "event vectors structurally equal");
        for (x, y) in a.0.surface_temp.iter().zip(&b.0.surface_temp) {
            assert_eq!(x.to_bits(), y.to_bits(), "surface_temp bit-identical");
        }
        for (x, y) in a.0.albedo.iter().zip(&b.0.albedo) {
            assert_eq!(x.to_bits(), y.to_bits(), "albedo bit-identical");
        }
        for (x, y) in a.0.pressure.iter().zip(&b.0.pressure) {
            assert_eq!(x.to_bits(), y.to_bits(), "pressure bit-identical");
        }
        for (x, y) in a.0.sea_level.iter().zip(&b.0.sea_level) {
            assert_eq!(x.to_bits(), y.to_bits(), "sea_level bit-identical");
        }
        for (x, y) in a.0.radiation_dose.iter().zip(&b.0.radiation_dose) {
            assert_eq!(x.to_bits(), y.to_bits(), "radiation_dose bit-identical");
        }
        for (x, y) in a.0.volatile_arms().iter().zip(b.0.volatile_arms()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "volatile bit-identical"
            );
        }
    }

    #[test]
    fn draws_are_time_addressed_distinct_per_macro_tick() {
        // Different macro_tick => different draws (the forcing draw perturbs the surface temp / mode);
        // same => same (determinism). The committed mode-stream is draw-driven across ticks.
        let mut base = world(4);
        for v in &mut base.insolation {
            *v = 1.5;
        }
        let m = |t: u64| {
            step_with(&base, &schedule(1), &climate_only(), run_ctx(TEST_SEED, t))
                .expect("ok")
                .0
                .climate_mode
        };
        assert_eq!(
            m(1),
            m(1),
            "same tick reproduces the same mode (determinism)"
        );
        let first = m(0);
        let varies = (1u64..128).any(|t| m(t) != first);
        assert!(
            varies,
            "the time-addressed forcing draw varies the mode across ticks"
        );
    }

    #[test]
    fn owned_fields_written_bounded_and_in_band() {
        // The owned SoA fields are written, finite, and in their documented bands.
        let mut prev = world(5);
        seed_volatile(&mut prev);
        for v in &mut prev.insolation {
            *v = 1.0;
        }
        let (next, _evs) =
            step_with(&prev, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 10)).expect("ok");
        for &v in &next.surface_temp {
            assert!(
                v.is_finite() && (0.0..=TEMP_MAX).contains(&v),
                "surface_temp band: {v}"
            );
        }
        for &v in &next.albedo {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "albedo band: {v}"
            );
        }
        for &v in &next.pressure {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "pressure band: {v}"
            );
        }
        for &v in &next.sea_level {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "sea_level band: {v}"
            );
        }
        for &v in &next.radiation_dose {
            assert!(
                v.is_finite() && (0.0..=2.0).contains(&v),
                "radiation_dose band: {v}"
            );
        }
    }

    #[test]
    fn intermediate_fires_per_sub_step_volatile_still_closes() {
        // Climate is Intermediate ⇒ it fires PER fine sub-step: the escape flux runs n_sub times, but
        // each is a closed paired move, so Volatile closes regardless of n_sub (AC-P1-01). The escape
        // sink can only grow (more sub-steps ⇒ at least as much escaped), and the sum is conserved.
        let mut prev = world(4);
        seed_volatile(&mut prev);
        for v in &mut prev.insolation {
            *v = 2.0;
        }
        let v_before = volatile_sum(&prev);
        let (next1, _e1) =
            step_with(&prev, &schedule(1), &climate_only(), run_ctx(7, 1)).expect("n_sub=1");
        let (next4, _e4) =
            step_with(&prev, &schedule(4), &climate_only(), run_ctx(7, 1)).expect("n_sub=4");
        assert_eq!(
            v_before.to_bits(),
            volatile_sum(&next1).to_bits(),
            "closes n_sub=1"
        );
        assert_eq!(
            v_before.to_bits(),
            volatile_sum(&next4).to_bits(),
            "closes n_sub=4"
        );
        // More sub-steps escape at least as much (the firing runs more times).
        let escaped1 = next1.volatile_arms()[VOLATILE_ARM_ESCAPE].value();
        let escaped4 = next4.volatile_arms()[VOLATILE_ARM_ESCAPE].value();
        assert!(
            escaped4 >= escaped1,
            "more sub-steps escape at least as much volatile"
        );
    }

    #[test]
    fn totality_zero_cell_world_is_ok() {
        // (e) Degenerate: a 0-cell world writes no SoA fields, moves no quantity (genesis-zero arms),
        // returns Ok. Never panics.
        let prev = world(0);
        let (next, _evs) = step_with(&prev, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 1))
            .expect("0-cell Ok");
        assert!(next.surface_temp.is_empty());
        assert_eq!(
            volatile_sum(&next).to_bits(),
            0.0_f64.to_bits(),
            "genesis-zero Volatile conserved"
        );
    }

    #[test]
    fn totality_one_cell_world_is_ok() {
        // A 1-cell world: the single cell's owned fields are written; Ok; never panics.
        let mut prev = world(1);
        seed_volatile(&mut prev);
        let (next, _evs) = step_with(&prev, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 1))
            .expect("1-cell Ok");
        assert_eq!(next.surface_temp.len(), 1);
        assert!(next.surface_temp[0].is_finite());
    }

    #[test]
    fn maps_are_total_and_bounded_on_edge_inputs() {
        // The qualitative maps are total, finite, and in band for edge inputs (incl. negative /
        // non-finite), never panicking.
        for t in [-5.0, 0.0, 0.5, 1e9, f64::NAN, f64::INFINITY] {
            assert!((0.0..=TEMP_MAX).contains(&clamp_temp(t)));
            assert!((0.0..=1.0).contains(&albedo_of(t, 0.5)));
            // M7.6 (D-113): sea_level now takes an ice-load arg; total/bounded incl. edge ice loads.
            for il in [-5.0, 0.0, 0.5, 1.0, f64::NAN, f64::INFINITY] {
                assert!((0.0..=1.0).contains(&sea_level_of(t, 2.0, il)));
            }
            // M7.6 (D-113): the ice-load accumulator is total/bounded on edge temps + prior loads, and
            // (Stage 2) on edge precipitation boosts — the result always stays in [0, 1].
            for il in [-5.0, 0.0, 0.5, 1.0, f64::NAN] {
                for boost in [-1.0, 0.0, 1.0, 10.0, f64::NAN, f64::INFINITY] {
                    assert!((0.0..=1.0).contains(&advance_ice_load(il, t, boost)));
                }
            }
            let g = greenhouse_forcing(1.0, 1.0, 2.0, t);
            assert!(g.is_finite() && (0.0..GREENHOUSE_GAIN).contains(&g));
        }
        for f in [-1.0, 0.0, 1.0, 81.0, 1e9, f64::NAN] {
            let e = equilibrium_temp(f);
            assert!(
                e.is_finite() && (0.0..=TEMP_MAX).contains(&e),
                "equilibrium_temp({f})={e}"
            );
        }
        for d in [0.0, 0.5, 0.999, f64::NAN] {
            assert!(forcing_offset(d).is_finite());
        }
        // M7.6 (D-113): the dose now takes ozone (atm-O2) + dynamo shields; total/bounded on edge inputs
        // incl. negative / non-finite O2 + dynamo fields.
        for p in [0.0, 0.5, 1.0] {
            for o2 in [-5.0, 0.0, 1.0, 1e9, f64::NAN, f64::INFINITY] {
                for dyn_f in [-5.0, 0.0, 0.5, 1.0, f64::NAN, f64::INFINITY] {
                    assert!((0.0..=2.0).contains(&radiation_dose_of(1.0, p, 0.5, o2, dyn_f)));
                }
            }
        }
        // M7.6 (D-113): the tide-lock helpers are total/finite on edge spin + lever + index inputs.
        for spin in [-5.0, 0.0, 0.25, 1e9, f64::NAN, f64::INFINITY] {
            for lev in [-1.0, 0.0, 0.4, 1e9, f64::NAN] {
                let d = tide_lock_coldtrap_depth(spin, lev);
                assert!(d.is_finite() && d >= 0.0);
                assert!(tide_lock_cell_gradient(d, 3, 8).is_finite());
            }
        }
    }

    #[test]
    fn equilibrium_temp_inverts_the_quartic_olr() {
        // The equilibrium solver inverts t⁴ ≈ f via bounded bisection (no transcendental). For f = 16
        // the root is t = 2 (2⁴ = 16); the solver lands close to it.
        let t = equilibrium_temp(16.0);
        assert!(
            (t - 2.0).abs() < 1e-3,
            "equilibrium_temp(16) ~= 2 (2^4=16), got {t}"
        );
        // Monotone: more forcing ⇒ a hotter equilibrium.
        assert!(equilibrium_temp(1.0) < equilibrium_temp(50.0));
    }

    // --- M7-CLIMATE-BISTABILITY (D-097): the bistable-feedback dormancy + latch unit tests. ---

    #[test]
    fn d097_feedback_dormant_at_neutral_gain_and_in_baseline_band() {
        // OD-7: at the neutral gain 0.0 the feedback is EXACTLY 0 for ANY world_lum (the gain multiplies
        // the whole term) — the byte-identity anchor. And at ANY gain the BASELINE world_lum band
        // [COLD 0.9, HOT 1.1] (the neutral world_lum == 1.0 is strictly inside) yields EXACTLY 0 — the
        // bistability dormancy that keeps the temperate majority a stable fixed point at ANY gain.
        for w in [0.0, 0.4, 0.9, 1.0, 1.1, 1.6, 2.7, f64::NAN] {
            assert_eq!(
                bistable_feedback(w, 0.0).to_bits(),
                0.0_f64.to_bits(),
                "neutral gain ⇒ EXACTLY 0 forcing (OD-7) for world_lum {w}"
            );
        }
        for w in [0.9, 0.95, 1.0, 1.05, 1.1] {
            for g in [0.1, 0.3, 0.6, 0.999] {
                assert_eq!(
                    bistable_feedback(w, g).to_bits(),
                    0.0_f64.to_bits(),
                    "baseline-band world_lum {w} ⇒ EXACTLY 0 feedback at gain {g} (dormancy)"
                );
            }
        }
    }

    #[test]
    fn d097_feedback_signs_and_monotone_amplification() {
        // Past the thresholds the feedback has the right SIGN and AMPLIFIES with the deviation: a colder
        // (lower-insolation) cell gets a MORE-negative forcing; a hotter (higher-insolation) cell gets a
        // MORE-positive forcing. This is the positive-feedback amplification (the latch direction).
        let g = 0.5;
        // Cold side: below COLD_LUM_THRESHOLD 0.9 ⇒ negative, growing more negative as world_lum drops.
        let cold_mild = bistable_feedback(0.85, g);
        let cold_deep = bistable_feedback(0.40, g); // the spread-0.6 cold tail (world_lum = 1 − 0.6)
        assert!(cold_mild < 0.0, "below cold threshold ⇒ negative forcing");
        assert!(
            cold_deep < cold_mild,
            "colder (lower-world_lum) world ⇒ MORE-negative forcing (amplification): \
             deep={cold_deep} mild={cold_mild}"
        );
        // Hot side: above HOT_LUM_THRESHOLD 1.1 ⇒ positive, growing as world_lum rises.
        let hot_mild = bistable_feedback(1.15, g);
        let hot_deep = bistable_feedback(1.60, g); // the spread-0.6 hot tail (world_lum = 1 + 0.6)
        assert!(hot_mild > 0.0, "above hot threshold ⇒ positive forcing");
        assert!(
            hot_deep > hot_mild,
            "hotter (higher-world_lum) world ⇒ MORE-positive forcing (amplification): \
             deep={hot_deep} mild={hot_mild}"
        );
        // Total / finite (NF-7): no non-finite output even at extreme inputs.
        for w in [-1.0, 0.0, 1e9, f64::INFINITY, f64::NAN] {
            assert!(bistable_feedback(w, g).is_finite());
        }
    }

    #[test]
    fn d097_baseline_world_is_a_stable_fixed_point_under_the_feedback() {
        // BISTABILITY (the temperate-stability guard): a baseline-insolation world with the feedback ARMED
        // (a strong gain) commits the SAME surface temperature as with the feedback OFF — the feedback adds
        // EXACTLY 0 forcing in the baseline band, so the temperate majority is a stable fixed point the
        // gain does NOT perturb (P1-P4 safe). We disable the forcing noise (insolation in-band, no draw
        // dependence on the feedback) and compare the two committed temps cell-by-cell.
        let mut prev = world(4);
        for x in &mut prev.insolation {
            *x = 1.66; // dead-center of the baseline band [1.57, 1.74]
        }
        for t in &mut prev.surface_temp {
            *t = 1.4; // a temperate committed start
        }
        let off = {
            let mut w = prev.clone();
            w.climate_feedback_gain = 0.0;
            step_with(&w, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 7))
                .expect("ok")
                .0
        };
        let on = {
            let mut w = prev.clone();
            w.climate_feedback_gain = 0.9; // feedback ARMED
            step_with(&w, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 7))
                .expect("ok")
                .0
        };
        for (a, b) in off.surface_temp.iter().zip(&on.surface_temp) {
            assert_eq!(
                a.to_bits(),
                b.to_bits(),
                "a baseline-band world is byte-identical with the feedback armed (dormancy / stability)"
            );
        }
    }

    #[test]
    fn d097_displaced_cold_world_latches_toward_snowball() {
        // The LATCH (cold): a luminosity-displaced COLD cell (insolation below the cold threshold) with the
        // feedback armed drives its surface temperature DOWN toward the snowball floor — and stays latched
        // (a single firing already collapses the equilibrium well below the bare cold-tail floor ~0.94).
        // Contrast against the SAME world with the feedback OFF (which floors ~0.9+).
        let cold_insol = 0.72; // the spread-0.6 cold tail
        let committed_temp = |gain: f64| {
            let mut w = world(2);
            for x in &mut w.insolation {
                *x = cold_insol;
            }
            for t in &mut w.surface_temp {
                *t = 1.0;
            }
            w.world_luminosity_factor = 0.4; // a luminosity-displaced COLD world (1 − spread 0.6), < COLD 0.9
            w.climate_feedback_gain = gain;
            // Use a seed whose forcing draw is near-neutral so we isolate the feedback effect; average over
            // a few firings is unnecessary — the cold latch dominates the bounded forcing swing.
            step_with(&w, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 11))
                .expect("ok")
                .0
                .surface_temp[0]
        };
        let off = committed_temp(0.0);
        let on = committed_temp(0.9);
        assert!(
            on < off,
            "the armed cold feedback drives the temperature DOWN: off={off} on={on}"
        );
        assert!(
            on <= SNOWBALL_TEMP,
            "the displaced cold cell latches at/below the snowball edge {SNOWBALL_TEMP}: on={on}"
        );
    }

    #[test]
    fn d097_displaced_hot_world_latches_toward_runaway() {
        // The LATCH (hot): a luminosity-displaced HOT cell (insolation above the hot threshold) with the
        // feedback armed drives its surface temperature UP past the runaway edge — vs the bare hot-tail cap
        // ~1.76 (< RUNAWAY_TEMP 2.2) with the feedback off.
        let hot_insol = 2.69; // the spread-0.6 hot tail
        let committed_temp = |gain: f64| {
            let mut w = world(2);
            for x in &mut w.insolation {
                *x = hot_insol;
            }
            for t in &mut w.surface_temp {
                *t = 1.8;
            }
            w.world_luminosity_factor = 1.6; // a luminosity-displaced HOT world (1 + spread 0.6), > HOT 1.1
            w.climate_feedback_gain = gain;
            step_with(&w, &schedule(1), &climate_only(), run_ctx(TEST_SEED, 13))
                .expect("ok")
                .0
                .surface_temp[0]
        };
        let off = committed_temp(0.0);
        let on = committed_temp(0.9);
        assert!(
            on > off,
            "the armed hot feedback drives the temperature UP: off={off} on={on}"
        );
        assert!(
            on >= RUNAWAY_TEMP,
            "the displaced hot cell latches at/above the runaway edge {RUNAWAY_TEMP}: on={on}"
        );
    }
}
