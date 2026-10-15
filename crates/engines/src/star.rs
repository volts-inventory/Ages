//! Engine 1 — the **Star** engine (Slow tier), BACKLOG `P1-STAR`, ARCHITECTURE §4.2 / D-018.
//!
//! The first real engine on the P1-ready substrate. It is the slow-tier stellar pacemaker: it READS
//! the committed orbital/companion state from `prev` plus the stellar age (`ctx.macro_tick × ctx.dt`),
//! WRITES its OWNED per-cell `SoA` fields ([`WorldState::insolation`] / `spectrum_xuv` / `orbital_phase`)
//! and the OWNED Milankovitch oscillator scalars (M7.6, D-113: `milankovitch_eccentricity` /
//! `_obliquity` / `_precession` — the deterministic glacial-interglacial pacemaker that modulates
//! `insolation` when the `milankovitch_amplitude` lever is on),
//! MOVES conserved quantity ONLY via the paired [`Reservoirs::transfer_arm`] (every flux debit==credit,
//! so conservation closes by construction), STAGES — but does NOT execute — the Star→Interior tidal
//! Energy forcing via the deferred accumulator ([`Reservoirs::accrue_deferred`]; Interior commits it
//! once per macro, D-018), and EMITS one pacemaker [`Event::Beat`] per firing. It NEVER panics —
//! degenerate worlds (no cells, no companion) are total no-ops returning `Ok(())` (NF-7).
//!
//! # Honest scope (D-001): P1 STRUCTURE, not P5 calibration
//!
//! The physics here is QUALITATIVE / placeholder-grade: it is DIRECTIONALLY sensible (a star brightens
//! on the main sequence, XUV declines with age, the orbital phase advances and wraps, tides drain
//! orbital mechanical energy/angular momentum into spin and into interior heat) but the numeric
//! constants are PROVISIONAL (D-006) — they are NOT calibrated stellar-evolution values. The point of
//! this wave is the STRUCTURE: owned-field writes, paired conserving transfers, the staged tidal
//! hand-off to Interior, time-addressed draws, and pacemaker beats — all bit-deterministic per build.
//!
//! # Single-writer ownership (D-018)
//!
//! This wave, the Star engine is the SOLE writer of the [`Invariant::Energy`] orbital/spin arms and
//! ALL [`Invariant::AngularMomentum`] arms. It SEEDS the radiogenic-Energy arm at genesis (it is
//! genesis-zero in [`WorldState::with_dims`]) but is NOT the mover of it — Interior is the sole mover
//! of radiogenic Energy and the sole EXECUTOR of the tidal orbital→interior-thermal Energy transfer.
//! The Star only STAGES that move's amount via the deferred accumulator; it never debits/credits the
//! interior-thermal or radiogenic arms itself.
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` (seed / draw-schema / `macro_tick` /
//! `sub_step_coord`) + this engine's id + a DISTINCT, FROZEN `purpose_tag` per draw purpose. The
//! enum→`u16` mapping is pinned as explicit consts so a reorder can never perturb a draw. A different
//! `macro_tick` reaches a distinct coordinate (time-addressed); the same coordinate reproduces the
//! same draw (determinism).

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_u64, draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, Event, Invariant, StepError, WorldState, ANGMOM_ARM_COMPANION, ANGMOM_ARM_ORBITAL,
    ANGMOM_ARM_SPIN, ENERGY_ARM_INTERIOR_THERMAL, ENERGY_ARM_ORBITAL, ENERGY_ARM_SPIN,
};

/// The engine number (`1..=12`). The Star engine is canonical Engine 1 (ARCHITECTURE §4.2).
const STAR_ENGINE_ID: u8 = 1;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the stellar-luminosity / insolation jitter draw.
const STAR_LUMINOSITY: u16 = 0;
/// `purpose_tag` for the stellar XUV / extreme-UV spectral-flux jitter draw.
const STAR_XUV: u16 = 1;
/// `purpose_tag` for the orbital-phase jitter draw.
const STAR_ORBITAL_PHASE: u16 = 2;
/// `purpose_tag` for the companion (tidal-coupling) draw that sizes the tidal flux fraction.
const STAR_COMPANION: u16 = 3;
/// `purpose_tag` for the PER-WORLD genesis baseline-luminosity draw (M7-WORLD-LUMINOSITY-SPREAD, D-096).
/// The NEXT free value in the Star namespace; pinned forever (its addition bumps the draw-schema version,
/// NOT a silent reorder — see `ConstantsTable::draw_schema_version`). Drawn ONCE per world at a
/// TICK-INVARIANT cell-0 coordinate (the addr pins `macro_tick`/`sub_step` to 0): a stellar baseline is a
/// PERSISTENT property, so the SAME seed yields the SAME factor on EVERY firing (D-096 #1 RISK — a
/// per-tick-varying draw would thermal-walk the world back to the mean and collapse the spread).
const STAR_WORLD_LUMINOSITY: u16 = 4;

// --- Provisional qualitative-physics constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated. ---

/// Baseline insolation floor (the genesis-epoch stellar brightness, arbitrary units).
const INSOLATION_BASE: f64 = 1.0;
/// Per-unit-time main-sequence brightening rate (a star slowly brightens with age). Bounded by the
/// saturating map below, so insolation can never run away.
const BRIGHTENING_RATE: f64 = 0.01;
/// Small per-cell stochastic insolation jitter amplitude (deterministic from the coordinate draw).
const INSOLATION_JITTER: f64 = 0.05;
/// (#45) The REFERENCE orbital angular momentum the L/d² insolation factor normalizes to — the
/// genesis-MEAN orbital AM, so a mean-distance world receives the unmodulated insolation (factor 1.0).
/// Equals `ROTATION_ORBITAL_AM_MIN (0.5) + 0.5 · ROTATION_ORBITAL_AM_SPAN (2.0) = 1.5` (the midpoint of
/// the `[0.5, 2.5)` genesis orbital-AM range seeded in `WorldState::with_dims`). PROVISIONAL (D-006).
const ORBITAL_AM_REFERENCE: f64 = 1.5;

/// Baseline (young-star) XUV flux — high at genesis, decaying with age.
const XUV_BASE: f64 = 1.0;
/// XUV decay rate with stellar age (young stars are XUV-active; XUV declines as the star settles).
const XUV_DECAY_RATE: f64 = 0.02;
/// Small per-cell XUV jitter amplitude.
const XUV_JITTER: f64 = 0.05;

/// Orbital-phase advance per unit time (the orbital-pacemaker angular rate, cycles per unit time).
const ORBITAL_RATE: f64 = 0.25;
/// Small orbital-phase jitter amplitude (deterministic from the coordinate draw), in phase units.
const ORBITAL_JITTER: f64 = 0.01;

// --- Milankovitch orbital pacemaker (M7.6, DEPTH-STAR-MILANKOVITCH, D-113). Three SLOW oscillators
//     whose phases advance at DISTINCT rates per unit time (real Milankovitch periods differ by ~an order
//     of magnitude: eccentricity ~100 kyr / obliquity ~41 kyr / precession ~21-26 kyr — so eccentricity
//     is the SLOWEST and precession the FASTEST here). The advance is a RATIONAL phase increment +
//     `wrap_unit` (NO transcendental — NF-1); the wave is a rational TRIANGLE (no sin). Each rate is
//     deliberately MUCH slower than `ORBITAL_RATE` (0.25) so the forcing PACES over deep time (a slow
//     glacial-interglacial walk), not per-firing noise. ---
/// Eccentricity oscillator phase-advance per unit time (the SLOWEST Milankovitch period).
const MILANKOVITCH_ECCENTRICITY_RATE: f64 = 0.001;
/// Obliquity oscillator phase-advance per unit time (~an order of magnitude faster than eccentricity).
const MILANKOVITCH_OBLIQUITY_RATE: f64 = 0.0025;
/// Precession oscillator phase-advance per unit time (the FASTEST of the three Milankovitch periods).
const MILANKOVITCH_PRECESSION_RATE: f64 = 0.005;

/// The fraction of the available orbital mechanical-energy arm tides drain into spin per firing (a
/// small, bounded coupling). Paired with an equal `AngularMomentum` orbital→spin move.
const TIDAL_ENERGY_FRACTION: f64 = 0.001;
/// The fraction of the orbital angular-momentum arm tides move into spin per firing (bounded).
const TIDAL_ANGMOM_FRACTION: f64 = 0.001;
/// The fraction of the (post-tide) orbital Energy arm the Star STAGES for Interior to commit as the
/// once-per-macro tidal orbital→interior-thermal transfer (Interior executes it — D-018).
const TIDAL_STAGE_FRACTION: f64 = 0.0005;

/// The pacemaker beat archetype-label band: stellar phase beats carry a label in `[0, BEAT_LABELS)`,
/// derived from a draw so it is observable yet bit-deterministic.
const BEAT_LABELS: u64 = 256;

/// Engine 1 — the Star engine (ARCHITECTURE §4.2). ZERO-SIZED: all run coordinates arrive per-firing
/// in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`StarEngine::new`], then register it into a host [`EngineSet`] (directly, or via
/// [`engine_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StarEngine;

impl StarEngine {
    /// Build the Star engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The base [`DrawAddr`] for this engine's draws, built from the per-firing [`StepCtx`]. Callers
    /// vary `cell_index` / `purpose_tag` from here to reach DISTINCT coordinates.
    fn base_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: 0,
        }
    }

    /// The TICK-INVARIANT cell-0 [`DrawAddr`] for the per-world baseline-luminosity draw. Production no
    /// longer calls this (the pure [`world_luminosity_factor`] builds the same coordinate inline); it is
    /// retained under `cfg(test)` so the coordinate-distinctness and tick-invariance tests can assert
    /// against the exact address the engine draws.
    #[cfg(test)]
    fn world_luminosity_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            macro_tick: 0,
            sub_step_coord: 0,
            cell_index: 0,
            purpose_tag: STAR_WORLD_LUMINOSITY,
            ..Self::base_addr(ctx)
        }
    }

    /// The per-cell [`DrawAddr`] for purpose `tag` at cell `cell` (a distinct coordinate per
    /// (cell, purpose) pair — AC-P0-04).
    fn cell_addr(ctx: &StepCtx, cell: u32, tag: u16) -> DrawAddr {
        DrawAddr {
            cell_index: cell,
            purpose_tag: tag,
            ..Self::base_addr(ctx)
        }
    }

    /// The companion (tidal) [`DrawAddr`] — a single per-firing coordinate (cell 0, the companion
    /// purpose tag) that sizes the tidal flux fraction.
    fn companion_addr(ctx: &StepCtx) -> DrawAddr {
        DrawAddr {
            cell_index: 0,
            purpose_tag: STAR_COMPANION,
            ..Self::base_addr(ctx)
        }
    }
}

/// The per-world baseline stellar-luminosity factor `world_lum` for a `(seed, draw_schema_version,
/// luminosity_spread)`, computed CLOSED-FORM — no simulation required. This is the EXACT value the Star
/// engine commits to `world_luminosity_factor` on every firing: the draw sits at a TICK-INVARIANT cell-0
/// coordinate (`macro_tick`/`sub_step`/`cell_index` pinned to 0), so the value is a pure function of the
/// seed and constants. `write_owned_fields` calls THIS function, so a pre-flight climate-viability check
/// (roadmap #7/#8) can never drift from what the engine draws (guarded by test `world_lum_sim_parity`).
///
/// At the OD-7 neutral (`spread == 0.0`) it returns EXACTLY `1.0` and issues NO draw — byte-identical to
/// pre-D-096 (the same gate the engine applies). Otherwise it maps the unit draw to `[1−spread, 1+spread]`.
#[must_use]
pub fn world_luminosity_factor(seed: u64, draw_schema_version: u16, luminosity_spread: f64) -> f64 {
    if luminosity_spread > 0.0 {
        // TICK-INVARIANT cell-0 coordinate: macro_tick/sub_step/cell_index pinned to 0, engine 1, purpose
        // STAR_WORLD_LUMINOSITY — identical to what `write_owned_fields` drew inline before this refactor.
        let addr = DrawAddr {
            seed,
            draw_schema_version,
            macro_tick: 0,
            sub_step_coord: 0,
            engine_id: STAR_ENGINE_ID,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: STAR_WORLD_LUMINOSITY,
        };
        1.0 + luminosity_spread * jitter(draw_unit(addr))
    } else {
        1.0
    }
}

impl Engine for StarEngine {
    /// Engine number `1` — the Star engine (ARCHITECTURE §4.2).
    const ID: u8 = STAR_ENGINE_ID;
    /// Slow tier: the stellar pacemaker fires once at macro-step start (ARCHITECTURE §3.6 / §4.2).
    const RATE: RateClass = RateClass::Slow;

    /// Advance one slow-tier firing (ARCHITECTURE §4.2):
    ///
    /// 1. Derive the stellar age from `ctx.macro_tick × ctx.dt` (NO absolute `t` — D-014).
    /// 2. WRITE the owned per-cell `SoA` fields (`insolation` / `spectrum_xuv` / `orbital_phase`) as
    ///    bounded, deterministic functions of the age + a time-addressed per-cell jitter draw.
    /// 3. MOVE conserved quantity via the paired [`Reservoirs::transfer_arm`]: tidal orbital→spin on
    ///    BOTH the Energy and `AngularMomentum` arms (every flux paired, so conservation closes).
    /// 4. STAGE — not execute — the Star→Interior tidal Energy forcing via
    ///    [`Reservoirs::accrue_deferred`] (Interior commits the orbital→interior-thermal move, D-018).
    /// 5. EMIT one pacemaker [`Event::Beat`].
    ///
    /// # Totality (NF-7)
    ///
    /// A `0`-cell world skips all `SoA` writes; any [`ages_world::CellTransferError`] from a transfer is
    /// a total no-op for that flux (NOT a [`StepError`] — "nothing to move" is not a kernel failure).
    /// The beat is always emitted. The function NEVER panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed reservoir state is read via `arms.arms(..)` (the detached, lent handle), NEVER via
    /// `next`'s arm arrays (which are empty inside `with_reservoirs`). The `SoA` writes read `prev`'s
    /// `orbital_phase` (the committed previous phase) and `next`'s OWN cell count for sizing.
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // Stellar age derived LOCALLY from the committed tick × step size (no carried absolute t).
        // `macro_tick` is u64; the cast to f64 is intentional and bounded by the saturating maps below.
        #[allow(clippy::cast_precision_loss)]
        let age = ctx.macro_tick as f64 * ctx.dt;

        // --- 1. Owned `SoA` writes: bounded, deterministic, per-cell. ---
        write_owned_fields(ctx, prev, next, age);

        // --- 2 + 3 + 4. Conserved arm moves + tidal staging (only if the arms carry quantity to
        //     move; on a genesis-zero world every fraction-of-zero move is a zero paired flux, still
        //     conserving). Sized by a single companion draw so the coupling is time-addressed. ---
        move_tidal_fluxes(ctx, arms);

        // --- 5. One pacemaker Beat per firing; its label carries a time-addressed draw (observable). ---
        let beat = beat_label(Self::companion_addr(ctx));
        evs.push(Event::Beat(BeatKind::at(beat, ctx.macro_tick)));

        Ok(())
    }
}

/// Write the Star's owned per-cell `SoA` fields (`insolation` / `spectrum_xuv` / `orbital_phase`) as
/// bounded, deterministic functions of the stellar `age` + a per-cell time-addressed jitter draw.
///
/// Reads `prev.orbital_phase` (the committed previous phase) so the phase advances monotonically;
/// writes are clamped/wrapped so the fields are always finite and in-band. A `0`-cell world is a
/// total no-op. The number of cells written is `next.n_cells` (the owned arrays are length `n_cells`).
fn write_owned_fields(ctx: &StepCtx, prev: &WorldState, next: &mut WorldState, age: f64) {
    let n = next.n_cells;
    // The brightening / decay multipliers are shared across cells (a star-global signal); the per-cell
    // jitter is the only per-cell-varying term. Bounded by the saturating maps in the helpers.
    let luminosity = main_sequence_luminosity(age);
    let xuv = xuv_flux(age);

    // --- M7-WORLD-LUMINOSITY-SPREAD (D-096): the PER-WORLD baseline-luminosity factor `world_lum`. ---
    // The world-ensemble thermal-diversity SOURCE fix: `main_sequence_luminosity(age)` is a PURE function
    // of age, and the ±5% per-cell jitter AVERAGES OUT over the grid, so the un-spread ensemble is
    // uniformly temperate (Microbial 0.97, Frozen/Boiled 0 — D-095/D-096 AUDIT). Drawing a per-world
    // factor ONCE at a TICK-INVARIANT coordinate (`world_luminosity_addr`) maps a unit draw to
    // `[1−spread, 1+spread]`, giving a cold tail (→ Frozen) + a hot tail (→ Boiled) the climate attractor
    // can no longer wash out (the factor is a CONSTANT baseline per world, applied EVERY firing).
    //
    // ★ GATED behind `spread > 0.0` (the OD-7 / P0-P4 byte-identity anchor — the `abiogenesis_rate > 0`
    // inert-at-neutral pattern, D-096): at the NEUTRAL default (`luminosity_spread == 0.0`, every
    // `with_dims` world + a neutral `from_header`) the new `STAR_WORLD_LUMINOSITY` draw is NOT issued and
    // `world_lum == 1.0`, so `luminosity · 1.0` is BIT-IDENTICAL to pre-D-096 and consumes NO draw. The
    // spread is read from the committed `prev.luminosity_spread` mirror (`from_header` writes it; the Star
    // engine carries no `&ConstantsTable` — frozen `advance` signature, §G — exactly like the Life
    // engine's emergence-lever mirrors).
    // The draw is at the TICK-INVARIANT cell-0 coordinate, so it is CONSTANT across all firings for a
    // fixed seed (the spread does not collapse — D-096 #1 RISK). `jitter` maps the unit draw `[0,1)` to
    // `[-1, 1)`, so `world_lum ∈ [1−spread, 1+spread]`. Delegated to the pure `world_luminosity_factor`
    // so a closed-form pre-flight gate (roadmap #7/#8) reads the EXACT engine value (byte-identical to the
    // old inline form: same coordinate, same `1.0 + spread·jitter(draw)`, same `spread == 0 ⇒ 1.0` gate).
    let spread = prev.luminosity_spread;
    let world_lum = world_luminosity_factor(ctx.seed, ctx.draw_schema_version, spread);
    // M7-CLIMATE-BISTABILITY (D-097 critic-fix): COMMIT the per-world `world_lum` factor so the Climate
    // engine's bistable feedback can trigger on this TICK-INVARIANT, per-world signal (EXACTLY 1.0 at the
    // neutral `luminosity_spread == 0`) instead of the noisy per-tick per-cell `insolation` (which dips
    // below the cold threshold at genesis tick-0 / early young-star ticks for EVERY world, making the
    // feedback fire at baseline — the ROUND-1 MAJOR). Reading `world_lum` makes the feedback dormant at
    // baseline at ANY gain (robust OD-7) and selective to genuinely luminosity-displaced worlds.
    next.world_luminosity_factor = world_lum;

    // --- #45 L/d² INSOLATION-FROM-ORBITAL-DISTANCE: the missing inverse-square first-order law. ---
    // Per-cell insolation was `luminosity · world_lum · …` with the orbital DISTANCE implicit (d ≡ ref),
    // so a world's distance from its star never modulated the stellar flux it receives. Blend in
    // `insolation ∝ L / d²` with the distance derived from the committed orbital angular-momentum arm by
    // Kepler (for a fixed central mass `L_orb = m√(GMa)` ⇒ `a ∝ L_orb²` ⇒ `1/d² ∝ (L_ref/L_orb)⁴`),
    // normalized to the genesis-mean orbital AM so the mean-distance world is unchanged. A per-WORLD
    // factor (the orbital arm is one reservoir, not per-cell), so it is computed ONCE here. At the neutral
    // `orbital_insolation_strength == 0.0` the factor is EXACTLY 1.0 ⇒ insolation byte-identical (OD-7).
    let orbital_am = prev
        .angular_momentum_arms()
        .get(ANGMOM_ARM_ORBITAL)
        .map_or(0.0, ages_world::Stock::value);
    let orbital_insolation =
        orbital_insolation_factor(orbital_am, prev.orbital_insolation_strength);

    // --- M7.6 MILANKOVITCH ORBITAL PACEMAKER (DEPTH-STAR-MILANKOVITCH, D-113). ---
    // The constant-rate `orbital_phase` gave per-cell insolation per-firing JITTER but NO deterministic
    // glacial-interglacial PACING. ADVANCE three slow oscillators (eccentricity / obliquity / precession)
    // each macro-step from their committed `prev` phases at DISTINCT slow rates, via a RATIONAL increment +
    // `wrap_unit` (NO transcendental — NF-1; the SAME committed phase + dt reproduces the SAME next phase).
    // These are NON-CONSERVED orbital descriptors (like `orbital_phase`), so advancing them touches NO
    // reservoir arm (NF-2). The advance is UNCONDITIONAL (a pure deterministic side-state) — but its
    // CONTRIBUTION to insolation is GATED behind the `milankovitch_amplitude > 0` lever below, so at the
    // neutral amplitude the per-cell insolation is byte-identical to pre-D-113.
    next.milankovitch_eccentricity =
        wrap_unit(prev.milankovitch_eccentricity + MILANKOVITCH_ECCENTRICITY_RATE * ctx.dt);
    next.milankovitch_obliquity =
        wrap_unit(prev.milankovitch_obliquity + MILANKOVITCH_OBLIQUITY_RATE * ctx.dt);
    next.milankovitch_precession =
        wrap_unit(prev.milankovitch_precession + MILANKOVITCH_PRECESSION_RATE * ctx.dt);

    // The orbital-forcing amplitude lever, read from the committed `prev` mirror (`from_header` writes it;
    // the Star engine carries no `&ConstantsTable`, §G — exactly like the `luminosity_spread` mirror). At
    // the neutral `0.0` the whole Milankovitch term below is multiplied by 0 ⇒ EXACTLY 0 contribution ⇒
    // insolation is BIT-IDENTICAL to pre-D-113 (OD-7 / P0-P4 byte-identity anchor).
    let milankovitch_amplitude = prev.milankovitch_amplitude;
    // The ECCENTRICITY envelope: a rational triangle wave of the eccentricity phase, scaled into a small
    // GLOBAL [0,1] eccentricity magnitude `e` (a near-circular vs more-elliptical orbit). PRECESSION
    // interacts with it (the precession of the equinoxes is modulated by eccentricity), so the global
    // forcing magnitude is `e · (precession triangle)` — giving the rich, slowly-walking pacing. Computed
    // ONCE per firing (it is cell-independent); the per-cell obliquity/latitude term is in the loop.
    let eccentricity = triangle_wave(next.milankovitch_eccentricity); // [0, 1]
    let precession = triangle_wave(next.milankovitch_precession); // [0, 1]
    let global_forcing = eccentricity * precession; // [0, 1]
                                                    // The OBLIQUITY magnitude: high obliquity → stronger polar/seasonal (latitudinal) forcing. A [0,1]
                                                    // triangle of the obliquity phase, used per-cell against the cell latitude below.
    let obliquity = triangle_wave(next.milankovitch_obliquity); // [0, 1]

    for cell in 0..n {
        // `cell` indexes length-`n` arrays; the `u32` cast is for the draw coordinate (cell indices
        // are bounded by the grid's `u32` cell count). On the rare `cell > u32::MAX` we saturate the
        // coordinate (still total / deterministic), never panic.
        let coord = u32::try_from(cell).unwrap_or(u32::MAX);

        let lum_jitter = jitter(draw_unit(StarEngine::cell_addr(
            ctx,
            coord,
            STAR_LUMINOSITY,
        )));
        // M7.6 (DEPTH-STAR-MILANKOVITCH, D-113): the per-cell Milankovitch insolation forcing. The grid is
        // an equal-area sphere ordered south-cap (cell 0) → north-cap (cell n−1), so a normalized latitude
        // proxy is `lat_u = 2·cell/(n−1) − 1 ∈ [−1, 1]` (poles at ±1, equator at 0). The forcing combines
        // the GLOBAL eccentricity·precession envelope (scales the whole world's amplitude) with an OBLIQUITY
        // term that re-distributes forcing by latitude: at high obliquity the polar cells (|lat_u| → 1) get
        // a stronger seasonal/polar push, equatorial cells less. `milankovitch_forcing` ∈ roughly [−1, 1];
        // multiplied by the `milankovitch_amplitude` lever it modulates insolation by `1 + amp·forcing`.
        // ★ GATED: at the neutral `milankovitch_amplitude == 0.0` this factor is EXACTLY `1.0`, so the
        // insolation expression is BIT-IDENTICAL to the pre-D-113 `luminosity·world_lum·(1+jitter)` (OD-7).
        let milankovitch_factor = if milankovitch_amplitude > 0.0 {
            let lat_u = cell_latitude_u(cell, n);
            let forcing = milankovitch_forcing(global_forcing, obliquity, lat_u);
            1.0 + milankovitch_amplitude * forcing
        } else {
            1.0
        };
        // D-096: the per-world baseline factor multiplies the age-luminosity BEFORE the per-cell jitter
        // (so the whole world's insolation shifts together — a cold world's cells are ALL cold). At the
        // neutral spread `world_lum == 1.0` ⇒ this is byte-identical to the pre-D-096 expression. The
        // Milankovitch factor (EXACTLY 1.0 at the neutral amplitude) multiplies INSIDE the same clamp, so
        // insolation stays finite + in-band (D-113).
        next.insolation[cell] = clamp_unit_band(
            luminosity
                * world_lum
                * orbital_insolation
                * milankovitch_factor
                * (1.0 + INSOLATION_JITTER * lum_jitter),
        );

        let xuv_jitter = jitter(draw_unit(StarEngine::cell_addr(ctx, coord, STAR_XUV)));
        next.spectrum_xuv[cell] = (xuv * (1.0 + XUV_JITTER * xuv_jitter)).max(0.0);

        // Orbital phase advances from the committed previous phase (read from `prev`, length-checked),
        // wrapped into [0, 1). A genesis phase of 0.0 is used when `prev` has fewer cells (defensive).
        let prev_phase = prev.orbital_phase.get(cell).copied().unwrap_or(0.0);
        let phase_jitter = jitter(draw_unit(StarEngine::cell_addr(
            ctx,
            coord,
            STAR_ORBITAL_PHASE,
        )));
        let advanced = prev_phase + ORBITAL_RATE * ctx.dt + ORBITAL_JITTER * phase_jitter;
        next.orbital_phase[cell] = wrap_unit(advanced);
    }
}

/// Move the tidal conserved fluxes via the paired [`Reservoirs::transfer_arm`] and STAGE the
/// Star→Interior tidal Energy forcing via the deferred accumulator (Interior commits it — D-018).
///
/// Every transfer is a CLOSED paired flux (debit==credit), so conservation closes by construction;
/// the engine does NOT run its own closure check (the host runs it after the committed transition).
/// Any [`ages_world::CellTransferError`] is a TOTAL no-op for that flux (NF-7) — never a `StepError`.
fn move_tidal_fluxes(ctx: &StepCtx, arms: &mut Reservoirs) {
    // A single time-addressed companion draw scales the coupling this firing (a stand-in for a real
    // companion's tidal forcing). In [0, 1), so the sized fractions stay bounded and non-negative.
    let coupling = draw_unit(StarEngine::companion_addr(ctx));

    // Tidal Energy: drain a small fraction of the orbital mechanical-energy arm into spin (paired).
    let orbital_energy = arm_value(arms, Invariant::Energy, ENERGY_ARM_ORBITAL);
    let tidal_energy = (orbital_energy * TIDAL_ENERGY_FRACTION * coupling).max(0.0);
    // orbital -> spin (Star-owned Energy arms). A zero amount is still a valid closed paired flux.
    let _ = arms.transfer_arm(
        Invariant::Energy,
        ENERGY_ARM_ORBITAL,
        ENERGY_ARM_SPIN,
        tidal_energy,
    );

    // Tidal AngularMomentum: move a small fraction of orbital-L into spin-L (paired). Star owns all
    // AngularMomentum arms this wave (single-writer — D-018).
    let orbital_l = arm_value(arms, Invariant::AngularMomentum, ANGMOM_ARM_ORBITAL);
    let tidal_l = (orbital_l * TIDAL_ANGMOM_FRACTION * coupling).max(0.0);
    let _ = arms.transfer_arm(
        Invariant::AngularMomentum,
        ANGMOM_ARM_ORBITAL,
        ANGMOM_ARM_SPIN,
        tidal_l,
    );
    // Companion source/sink: balance a matching amount from the per-companion arm into orbital-L so
    // the companion arm is also exercised as a closed paired flux (companion -> orbital).
    let _ = arms.transfer_arm(
        Invariant::AngularMomentum,
        ANGMOM_ARM_COMPANION,
        ANGMOM_ARM_ORBITAL,
        tidal_l,
    );

    // STAGE (do NOT execute) the Star→Interior tidal Energy forcing: accrue the amount for Interior
    // to COMMIT once per macro as the orbital→interior-thermal paired transfer (D-018). The Star
    // never debits/credits the interior-thermal arm itself; it only records the amount. The deferred
    // accumulator stores this f64 VERBATIM (AC-MR-0d bit-identity).
    let post_tide_orbital =
        (orbital_energy - tidal_energy).max(0.0) * TIDAL_STAGE_FRACTION * coupling;
    arms.accrue_deferred(
        Invariant::Energy,
        ENERGY_ARM_ORBITAL,
        ENERGY_ARM_INTERIOR_THERMAL,
        post_tide_orbital.max(0.0),
    );
}

/// Read the committed value of one arm of `inv` from the lent [`Reservoirs`] handle (Mi2-correct:
/// reads `arms`, never `next`). Returns `0.0` for an unregistered invariant / out-of-range arm
/// (total, no panic).
fn arm_value(arms: &Reservoirs, inv: Invariant, arm: usize) -> f64 {
    arms.arms(inv)
        .get(arm)
        .map_or(0.0, ages_world::Stock::value)
}

/// (#45) The L/d² ORBITAL-DISTANCE insolation factor: blends the inverse-square law `insolation ∝ L/d²`
/// into the per-cell insolation, with the orbital distance derived from the committed orbital
/// angular-momentum `orbital_am` by Kepler (`a ∝ L_orb²` for a fixed central mass ⇒
/// `1/d² ∝ (L_ref/L_orb)⁴`), normalized to the genesis-mean [`ORBITAL_AM_REFERENCE`]. At `strength s` the
/// factor is `lerp(1, (L_ref/L_orb)⁴, s)`. Pure / RATIONAL (the inverse-square uses an INTEGER fourth
/// power — `r·r·r·r`, NO `powf`/transcendental, NF-1) / TOTAL: a non-positive or non-finite strength or
/// `orbital_am` returns EXACTLY `1.0` (the neutral, OD-7-safe identity — no modulation), and the result
/// is always finite + non-negative (NF-7).
#[must_use]
fn orbital_insolation_factor(orbital_am: f64, strength: f64) -> f64 {
    // Neutral lever ⇒ no modulation (factor 1.0) ⇒ insolation byte-identical to pre-#45 (OD-7).
    if !(strength.is_finite() && strength > 0.0) {
        return 1.0;
    }
    // A degenerate (non-positive / non-finite) orbital arm carries no usable distance ⇒ no modulation.
    if !(orbital_am.is_finite() && orbital_am > 0.0) {
        return 1.0;
    }
    let s = strength.clamp(0.0, 1.0);
    // (L_ref / L_orb)⁴ — a CLOSER world (smaller orbital AM ⇒ smaller a) gets MORE insolation; a farther
    // one less. Integer fourth power (no transcendental — NF-1).
    let ratio = ORBITAL_AM_REFERENCE / orbital_am;
    let inv_square = ratio * ratio * ratio * ratio;
    let factor = 1.0 + s * (inv_square - 1.0);
    if factor.is_finite() {
        factor.max(0.0)
    } else {
        1.0
    }
}

/// Main-sequence luminosity as a bounded, deterministic function of stellar age: a slow brightening
/// that SATURATES (never runs away), so insolation stays finite and in-band. Pure / no transcendentals
/// on the hot path beyond the saturating ratio (FP-deterministic — NF-1).
fn main_sequence_luminosity(age: f64) -> f64 {
    // INSOLATION_BASE * (1 + r·age / (1 + r·age)) folds a monotone-increasing, saturating brightening:
    // at age 0 it is BASE; as age → ∞ it approaches 2·BASE. Always finite and >= BASE.
    let x = (BRIGHTENING_RATE * age).max(0.0);
    INSOLATION_BASE * (1.0 + x / (1.0 + x))
}

/// XUV flux as a bounded, deterministic function of stellar age: high when young, decaying toward 0
/// (young stars are XUV-active). Uses a rational decay (no `exp`) so it is FP-deterministic and never
/// negative.
fn xuv_flux(age: f64) -> f64 {
    // XUV_BASE / (1 + r·age): monotone-decreasing from BASE toward 0, always finite and non-negative.
    let x = (XUV_DECAY_RATE * age).max(0.0);
    XUV_BASE / (1.0 + x)
}

/// Map a unit draw in `[0, 1)` to a centered jitter in `[-1, 1)` (deterministic, finite).
fn jitter(draw: f64) -> f64 {
    2.0 * draw - 1.0
}

/// A RATIONAL unit triangle wave of a phase `p ∈ [0, 1)` → `[0, 1]` (M7.6, DEPTH-STAR-MILANKOVITCH,
/// D-113). NO transcendental (NF-1): `2·p` on the rising half `[0, 0.5)`, `2·(1−p)` on the falling half
/// `[0.5, 1)` — a smooth-enough deterministic oscillation that paces between 0 and 1 with NO `sin`. Total
/// / finite: a non-finite or out-of-band input is wrapped defensively via `wrap_unit` first.
fn triangle_wave(phase: f64) -> f64 {
    let p = wrap_unit(phase); // [0, 1)
    if p < 0.5 {
        2.0 * p
    } else {
        2.0 * (1.0 - p)
    }
}

/// Normalized latitude proxy `lat_u ∈ [−1, 1]` for `cell` of an equal-area sphere of `n` cells, ordered
/// south-cap (cell 0) → north-cap (cell n−1): `2·cell/(n−1) − 1` (poles at ±1, equator at 0). A single-
/// cell world maps to `0.0` (the equator) — total / finite, never divides by zero.
fn cell_latitude_u(cell: usize, n: usize) -> f64 {
    if n <= 1 {
        return 0.0;
    }
    // `n >= 2` here, so `n − 1 >= 1`; the casts are exact for the small grids in scope (bounded by the
    // grid's u32 cell count) and the ratio is in [0, 1], so `lat_u ∈ [−1, 1]`.
    #[allow(clippy::cast_precision_loss)]
    let frac = cell as f64 / (n - 1) as f64;
    2.0 * frac - 1.0
}

/// The deterministic per-cell Milankovitch insolation FORCING (M7.6, D-113), in roughly `[−1, 1]`. It
/// combines the GLOBAL eccentricity·precession envelope `global_forcing ∈ [0, 1]` (the whole-world
/// amplitude) with an OBLIQUITY-driven LATITUDINAL redistribution: at high obliquity the polar cells
/// (`|lat_u| → 1`) get a stronger seasonal/polar push and equatorial cells (`lat_u → 0`) a weaker one;
/// the redistribution is CENTERED (mean ~0 across latitude) so obliquity reshapes WHERE the forcing lands
/// without inflating the global energy. Pure / rational (NF-1). `centered_forcing` maps the `[0,1]` global
/// envelope to a `[−1, 1]` centered drive so the world walks both WARMER and COLDER than baseline.
fn milankovitch_forcing(global_forcing: f64, obliquity: f64, lat_u: f64) -> f64 {
    // Center the global eccentricity·precession envelope to [−1, 1] (a warm/cold walk about baseline).
    let centered = 2.0 * global_forcing - 1.0;
    // The latitudinal redistribution: `|lat_u|` is the cell's polar-ness (0 equator, 1 pole). Center it
    // about its latitude mean (0.5) so a high-obliquity epoch pushes the poles UP and the equator DOWN
    // with ~zero latitudinal mean (a redistribution, not a net add). `obliquity ∈ [0, 1]` scales it.
    let polarness = lat_u.abs(); // [0, 1]
    let lat_redistribution = obliquity * (polarness - 0.5); // ~[−0.5, 0.5]
                                                            // Sum the global walk + the obliquity redistribution; bound to [−1, 1] so `1 + amp·forcing` stays
                                                            // positive for amp < 1 and insolation stays in the existing clamp.
    (centered + lat_redistribution).clamp(-1.0, 1.0)
}

/// Wrap a phase into `[0, 1)` (the orbital-pacemaker phase band). Total / finite: a non-finite input
/// maps to `0.0` (defensive — the inputs here are always finite, but never panic).
fn wrap_unit(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let f = x - x.floor();
    // `floor` keeps `f` in [0, 1); clamp defensively against any FP edge so it never reaches 1.0.
    if f >= 1.0 {
        0.0
    } else {
        f
    }
}

/// Clamp insolation into a finite positive band `[0, 4·INSOLATION_BASE]` so the owned field is always
/// bounded and finite regardless of the (bounded) jitter (defensive — the maps already bound it).
fn clamp_unit_band(x: f64) -> f64 {
    if !x.is_finite() {
        return INSOLATION_BASE;
    }
    x.clamp(0.0, 4.0 * INSOLATION_BASE)
}

/// Derive the pacemaker beat's `archetype_label` from a time-addressed draw, in `[0, BEAT_LABELS)`.
/// A pure function of the address (reproducible / bit-deterministic), observable in the emitted beat.
fn beat_label(addr: DrawAddr) -> u16 {
    // `draw_u64 % BEAT_LABELS` is in [0, 256), so the `u16` cast is lossless.
    let v = draw_u64(addr) % BEAT_LABELS;
    // `v < 256`, so this never truncates.
    u16::try_from(v).unwrap_or(0)
}

/// Build a host [`EngineSet`] containing ONLY the Star engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the Star's
/// `ID` is the in-range, non-duplicated `1` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(StarEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_schedule::EpochClass;
    use ages_world::Stock;

    const TEST_SEED: u64 = 0x0123_4567_89ab_cdef;
    const TEST_DSV: u16 = 1;

    /// A sterile-quiescent schedule (slow tier fires once at macro start). `n_sub == 1`.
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

    fn set() -> EngineSet {
        engine_set().expect("star id 1 registers")
    }

    /// The `StepCtx` the host builds for the Star's SLOW-tier firing: the slow-tier sentinel
    /// sub-step coordinate, dt = 1. Tests reconstruct draws against this to catch host/engine drift.
    /// A leaked default fixture grid for this engine's ctx-builder — Star does NOT read
    /// `ctx.grid` (only `civilizations` does, D-048#4), so a single small leaked grid satisfies
    /// the `StepCtx<'g>` borrow without per-call churn.
    fn fixture_grid() -> &'static ages_engine::Grid {
        use std::sync::OnceLock;
        static GRID: OnceLock<ages_engine::Grid> = OnceLock::new();
        GRID.get_or_init(|| ages_engine::Grid::new(8, 1.0))
    }

    fn slow_ctx(seed: u64, macro_tick: u64) -> StepCtx<'static> {
        StepCtx {
            seed,
            draw_schema_version: TEST_DSV,
            macro_tick,
            sub_step_coord: ages_numerics::SLOW_TIER_SENTINEL,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    /// Sum of the absolute magnitudes of an invariant's arm array (matches the host's closure basis).
    fn arm_sum(ws: &WorldState, inv: Invariant) -> f64 {
        let arms = match inv {
            Invariant::Energy => ws.energy_arms(),
            Invariant::AngularMomentum => ws.angular_momentum_arms(),
            _ => &[],
        };
        arms.iter().map(Stock::value).sum()
    }

    /// Seed the Star's arms with non-zero quantity so the tidal moves are OBSERVABLE. Routed through
    /// the only mutation path (`with_reservoirs` + paired transfer): we credit the orbital/companion
    /// arms by debiting spin/interior arms (which legitimately go negative — positivity is upstream).
    fn seed_arms(ws: &mut WorldState) {
        ws.with_reservoirs(|_next, arms| {
            // spin -> orbital: gives the orbital Energy arm +100 (spin goes to -100).
            arms.transfer_arm(
                Invariant::Energy,
                ENERGY_ARM_SPIN,
                ENERGY_ARM_ORBITAL,
                100.0,
            )
            .expect("seed energy orbital");
            arms.transfer_arm(
                Invariant::AngularMomentum,
                ANGMOM_ARM_SPIN,
                ANGMOM_ARM_ORBITAL,
                100.0,
            )
            .expect("seed angmom orbital");
            arms.transfer_arm(
                Invariant::AngularMomentum,
                ANGMOM_ARM_SPIN,
                ANGMOM_ARM_COMPANION,
                50.0,
            )
            .expect("seed angmom companion");
        });
    }

    #[test]
    fn star_registers_with_id_one_slow() {
        assert_eq!(StarEngine::ID, 1);
        assert_eq!(StarEngine::RATE, RateClass::Slow);
        assert!(engine_set().is_ok());
    }

    #[test]
    fn orbital_insolation_factor_is_inverse_square_and_neutral_at_zero_strength() {
        // (#45) Neutral lever ⇒ EXACTLY 1.0 (OD-7 byte-identity anchor), at ANY orbital AM.
        assert_eq!(orbital_insolation_factor(0.5, 0.0), 1.0);
        assert_eq!(orbital_insolation_factor(2.5, 0.0), 1.0);
        assert_eq!(orbital_insolation_factor(ORBITAL_AM_REFERENCE, 0.0), 1.0);
        // A degenerate / non-finite orbital AM ⇒ no modulation (total, NF-7).
        assert_eq!(orbital_insolation_factor(0.0, 1.0), 1.0);
        assert_eq!(orbital_insolation_factor(f64::NAN, 1.0), 1.0);
        // At the reference orbital AM the factor is 1.0 at ANY strength (the mean-distance world is
        // unchanged — the normalization anchor).
        assert!((orbital_insolation_factor(ORBITAL_AM_REFERENCE, 1.0) - 1.0).abs() < 1e-12);
        // A CLOSER world (smaller orbital AM ⇒ smaller semi-major axis) gets MORE insolation; a farther
        // one LESS. Full strength ⇒ the bare inverse-square `(L_ref / L_orb)⁴`.
        let close = orbital_insolation_factor(0.75, 1.0); // L_ref/L = 2 ⇒ 2⁴ = 16
        let far = orbital_insolation_factor(3.0, 1.0); // L_ref/L = 0.5 ⇒ 0.5⁴ = 0.0625
        assert!(
            (close - 16.0).abs() < 1e-9,
            "closer world warms ~16× (got {close})"
        );
        assert!(
            (far - 0.0625).abs() < 1e-9,
            "farther world cools to ~1/16 (got {far})"
        );
        assert!(close > 1.0 && far < 1.0, "monotone in distance");
        // Half strength interpolates linearly between 1.0 and the full inverse-square factor.
        let half = orbital_insolation_factor(0.75, 0.5);
        assert!((half - (1.0 + 0.5 * (16.0 - 1.0))).abs() < 1e-9);
    }

    #[test]
    fn ac_p1_01_energy_and_angular_momentum_close_per_transition() {
        // AC-P1-01: a step_with run returns Ok (the host's per-invariant closure check PASSED for
        // EVERY registered invariant, incl. Energy + AngularMomentum) and the global per-invariant
        // sums are conserved before == after (every flux is paired). Seed the arms so the moves are
        // non-trivial.
        let mut prev = world(8);
        seed_arms(&mut prev);
        let e_before = arm_sum(&prev, Invariant::Energy);
        let l_before = arm_sum(&prev, Invariant::AngularMomentum);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 3)).expect("closure passes");
        assert_eq!(
            e_before,
            arm_sum(&next, Invariant::Energy),
            "Energy sum conserved"
        );
        assert_eq!(
            l_before,
            arm_sum(&next, Invariant::AngularMomentum),
            "AngularMomentum sum conserved"
        );
    }

    #[test]
    fn tidal_flux_actually_moves_energy_and_angular_momentum() {
        // The tidal moves are OBSERVABLE: with seeded arms, orbital loses and spin gains (Energy),
        // and the pairs still conserve.
        let mut prev = world(4);
        seed_arms(&mut prev);
        let orbital_before = prev.energy_arms()[ENERGY_ARM_ORBITAL].value();
        let spin_before = prev.energy_arms()[ENERGY_ARM_SPIN].value();
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert!(
            next.energy_arms()[ENERGY_ARM_ORBITAL].value() < orbital_before,
            "orbital Energy drained by tides"
        );
        assert!(
            next.energy_arms()[ENERGY_ARM_SPIN].value() > spin_before,
            "spin Energy gained from tides"
        );
    }

    #[test]
    fn stages_tidal_forcing_for_interior_without_executing_it() {
        // (e) D-018: the Star STAGES the tidal forcing (a pending deferred Energy
        // orbital→interior-thermal accrual) but does NOT execute it: the interior-thermal arm is
        // UNCHANGED after the Star's firing (Interior would commit it). We observe the staged amount
        // inside the lent handle and confirm interior-thermal is untouched in the committed world.
        let mut prev = world(2);
        seed_arms(&mut prev);
        let interior_before = prev.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value();

        // Inspect the staged amount through the engine's own move (the only path that builds a handle).
        let mut staged = None;
        {
            let mut ws = prev.clone();
            ws.with_reservoirs(|_n, arms| {
                move_tidal_fluxes(&slow_ctx(TEST_SEED, 1), arms);
                staged = arms.deferred_amount(
                    Invariant::Energy,
                    ENERGY_ARM_ORBITAL,
                    ENERGY_ARM_INTERIOR_THERMAL,
                );
            });
        }
        let staged = staged.expect("a deferred tidal forcing was staged");
        assert!(staged >= 0.0, "staged forcing is a non-negative amount");

        // Through the host, the committed interior-thermal arm is UNCHANGED (Star did not execute it).
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert_eq!(
            next.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value(),
            interior_before,
            "Star must NOT move quantity into interior-thermal (Interior executes it)"
        );
    }

    #[test]
    fn ac_p1_05_step_with_is_byte_identical_on_repeat() {
        // AC-P1-05 / AC-P0-01: step_with twice on the same prev+ctx+schedule yields byte-identical
        // (WorldState, Vec<Event>), incl. to_bits() on the moved arms + the written `SoA` fields.
        let mut prev = world(6);
        seed_arms(&mut prev);
        let sched = schedule(1);
        let a = step_with(&prev, &sched, &set(), run_ctx(TEST_SEED, 5)).expect("a");
        let b = step_with(&prev, &sched, &set(), run_ctx(TEST_SEED, 5)).expect("b");
        assert_eq!(a.0, b.0, "world states structurally equal");
        assert_eq!(a.1, b.1, "event vectors structurally equal");
        // Bit-identical owned `SoA` fields.
        for (x, y) in a.0.insolation.iter().zip(&b.0.insolation) {
            assert_eq!(x.to_bits(), y.to_bits(), "insolation bit-identical");
        }
        for (x, y) in a.0.spectrum_xuv.iter().zip(&b.0.spectrum_xuv) {
            assert_eq!(x.to_bits(), y.to_bits(), "spectrum_xuv bit-identical");
        }
        for (x, y) in a.0.orbital_phase.iter().zip(&b.0.orbital_phase) {
            assert_eq!(x.to_bits(), y.to_bits(), "orbital_phase bit-identical");
        }
        // Bit-identical moved arms.
        for (x, y) in a.0.energy_arms().iter().zip(b.0.energy_arms()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "energy bit-identical"
            );
        }
        for (x, y) in
            a.0.angular_momentum_arms()
                .iter()
                .zip(b.0.angular_momentum_arms())
        {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "angmom bit-identical"
            );
        }
    }

    #[test]
    fn draws_are_time_addressed_distinct_per_macro_tick() {
        // (c) Different macro_tick => different draws; same => same. We compare the committed owned
        // fields (a pure function of the draws) at two distinct ticks.
        let prev = world(4);
        let t1 = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("t1");
        let t2 = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 2)).expect("t2");
        // Insolation jitter is time-addressed, so a different tick perturbs it (overwhelmingly).
        assert_ne!(
            t1.0.insolation[0].to_bits(),
            t2.0.insolation[0].to_bits(),
            "a different macro_tick must move the time-addressed draw"
        );
        // Same tick reproduces the same field (determinism).
        let t1b = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("t1b");
        assert_eq!(t1.0.insolation[0].to_bits(), t1b.0.insolation[0].to_bits());
    }

    #[test]
    fn draws_use_distinct_coordinates_per_purpose() {
        // AC-P0-04: the four purpose tags reach DISTINCT coordinates (no cross-perturbation).
        let ctx = slow_ctx(TEST_SEED, 1);
        let lum = StarEngine::cell_addr(&ctx, 0, STAR_LUMINOSITY);
        let xuv = StarEngine::cell_addr(&ctx, 0, STAR_XUV);
        let orb = StarEngine::cell_addr(&ctx, 0, STAR_ORBITAL_PHASE);
        let comp = StarEngine::companion_addr(&ctx);
        // D-096: the new per-world luminosity draw is on its OWN distinct coordinate (perturbs no
        // existing Star draw — NF-1 / AC-P0-04).
        let wlum = StarEngine::world_luminosity_addr(&ctx);
        let all = [lum, xuv, orb, comp, wlum];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose coordinates must be distinct");
                assert_ne!(
                    draw_u64(*a),
                    draw_u64(*b),
                    "distinct coords -> distinct draws"
                );
            }
        }
        // The frozen purpose-tag values are pinned (a reorder would change these).
        assert_eq!(STAR_LUMINOSITY, 0);
        assert_eq!(STAR_XUV, 1);
        assert_eq!(STAR_ORBITAL_PHASE, 2);
        assert_eq!(STAR_COMPANION, 3);
        assert_eq!(STAR_WORLD_LUMINOSITY, 4);
    }

    #[test]
    fn owned_fields_are_written_bounded_and_in_band() {
        // The owned `SoA` fields are written, finite, and in their documented bands.
        let prev = world(5);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 10)).expect("ok");
        for &v in &next.insolation {
            assert!(
                v.is_finite() && (0.0..=4.0 * INSOLATION_BASE).contains(&v),
                "insolation band"
            );
        }
        for &v in &next.spectrum_xuv {
            assert!(v.is_finite() && v >= 0.0, "xuv non-negative");
        }
        for &v in &next.orbital_phase {
            assert!(
                v.is_finite() && (0.0..1.0).contains(&v),
                "orbital phase in [0,1)"
            );
        }
    }

    #[test]
    fn orbital_phase_advances_from_prev() {
        // The orbital phase advances from the committed previous phase (pacemaker progression).
        let prev = world(3);
        let p1 = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 0)).expect("p1");
        // Feed the committed world back in at the next tick; the phase advances further.
        let p2 = step_with(&p1.0, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("p2");
        // With ORBITAL_RATE = 0.25 per dt and small jitter, the phase visibly moves between ticks.
        assert_ne!(
            p1.0.orbital_phase[0].to_bits(),
            p2.0.orbital_phase[0].to_bits(),
            "orbital phase advances across ticks"
        );
    }

    #[test]
    fn emits_one_pacemaker_beat() {
        // The Star emits exactly one Beat per firing (slow tier fires once at macro start).
        let (_next, evs) =
            step_with(&world(4), &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert_eq!(evs.len(), 1, "one pacemaker beat per macro firing");
        let expected = beat_label(StarEngine::companion_addr(&slow_ctx(TEST_SEED, 1)));
        assert!(
            matches!(evs[0], Event::Beat(b) if b.archetype_label == expected),
            "one pacemaker beat per macro firing carrying the companion-draw label"
        );
    }

    #[test]
    fn totality_zero_cell_world_is_ok() {
        // (d) Degenerate: a 0-cell world writes no `SoA` fields, moves no quantity (genesis-zero arms),
        // returns Ok, and still emits the beat. Never panics.
        let prev = world(0);
        let (next, evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("0-cell Ok");
        assert!(next.insolation.is_empty());
        assert_eq!(evs.len(), 1);
        // Genesis-zero arms: every fraction-of-zero move is a zero paired flux (still conserves).
        assert_eq!(arm_sum(&next, Invariant::Energy), 0.0);
        assert_eq!(arm_sum(&next, Invariant::AngularMomentum), 0.0);
    }

    #[test]
    fn totality_one_cell_world_is_ok() {
        // A 1-cell world: the single cell's owned fields are written; Ok; one beat; never panics.
        let prev = world(1);
        let (next, evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("1-cell Ok");
        assert_eq!(next.insolation.len(), 1);
        assert!(next.insolation[0].is_finite());
        assert_eq!(evs.len(), 1);
    }

    #[test]
    fn genesis_zero_world_conserves_with_zero_fluxes() {
        // An UN-seeded (genesis-zero) world: every tidal move is a fraction of zero == zero, so the
        // run conserves trivially and closure passes (a defensive baseline for AC-P1-01).
        let prev = world(8);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 2)).expect("closure passes");
        assert_eq!(arm_sum(&next, Invariant::Energy), 0.0);
        assert_eq!(arm_sum(&next, Invariant::AngularMomentum), 0.0);
    }

    #[test]
    fn different_seeds_yield_different_owned_fields() {
        // The owned fields depend on the host-supplied seed (load-bearing via StepCtx).
        let prev = world(4);
        let a = step_with(&prev, &schedule(1), &set(), run_ctx(1, 1)).expect("a");
        let b = step_with(&prev, &schedule(1), &set(), run_ctx(2, 1)).expect("b");
        assert_ne!(
            a.0.insolation[0].to_bits(),
            b.0.insolation[0].to_bits(),
            "distinct seeds perturb the owned field"
        );
    }

    #[test]
    fn luminosity_brightens_and_saturates() {
        // The luminosity map is monotone-increasing, bounded in [BASE, 2·BASE).
        let young = main_sequence_luminosity(0.0);
        let old = main_sequence_luminosity(1.0e6);
        assert_eq!(young, INSOLATION_BASE, "age 0 == base");
        assert!(old > young, "brightens with age");
        assert!(old < 2.0 * INSOLATION_BASE, "saturates below 2·base");
    }

    #[test]
    fn xuv_decays_with_age() {
        // The XUV map is monotone-decreasing from BASE toward 0, always non-negative.
        let young = xuv_flux(0.0);
        let old = xuv_flux(1.0e6);
        assert_eq!(young, XUV_BASE, "age 0 == base");
        assert!(old < young && old >= 0.0, "decays toward 0");
    }

    #[test]
    fn wrap_unit_and_jitter_are_total() {
        // wrap_unit always lands in [0, 1) (incl. non-finite -> 0); jitter is centered in [-1, 1).
        for x in [
            -3.7_f64,
            -0.0,
            0.0,
            0.25,
            0.999,
            1.0,
            2.5,
            f64::NAN,
            f64::INFINITY,
        ] {
            let w = wrap_unit(x);
            assert!((0.0..1.0).contains(&w), "wrap({x}) = {w} out of band");
        }
        assert_eq!(jitter(0.0), -1.0);
        assert!(jitter(0.999) < 1.0 && jitter(0.999) > 0.9);
        assert_eq!(clamp_unit_band(f64::NAN), INSOLATION_BASE);
        assert_eq!(clamp_unit_band(1.0e9), 4.0 * INSOLATION_BASE);
    }

    #[test]
    fn beat_label_in_band_and_reproducible() {
        // The beat label is in [0, BEAT_LABELS) and a pure function of the address.
        let a = StarEngine::companion_addr(&slow_ctx(TEST_SEED, 1));
        let l = beat_label(a);
        assert!(u64::from(l) < BEAT_LABELS);
        assert_eq!(l, beat_label(a), "pure fn of address");
    }

    #[test]
    fn planet_card_scalars_derive_from_star_committed_arms() {
        // PLANET-CARD-SCALARS (D-056/D-062): the once-per-run planet-card framing scalars are derived
        // from the Star-owned committed conserved arms (the orbital / spin / companion angular-momentum
        // arms + the spin energy arm this engine is the sole writer of). After a Star firing on a world
        // with those arms seeded, the projected planet-card scalars reflect the committed arm
        // magnitudes — the genuine P1-quantity tie (not a hardcoded constant).
        let mut prev = world(4);
        seed_arms(&mut prev);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 1)).expect("ok");

        // The committed Star-owned arm magnitudes the planet-card derivations read.
        let orbital_l = next.angular_momentum_arms()[ANGMOM_ARM_ORBITAL]
            .value()
            .abs();
        let spin_energy = next.energy_arms()[ENERGY_ARM_SPIN].value().abs();
        let companion_l = next.angular_momentum_arms()[ANGMOM_ARM_COMPANION]
            .value()
            .abs();
        // The seed put non-zero quantity on the orbital / companion AM arms (the tidal moves keep them
        // non-zero), so the scalars are non-degenerate (the tie is OBSERVABLE).
        assert!(
            orbital_l > 0.0,
            "orbital AM committed (drives orbital_period)"
        );
        assert!(
            companion_l > 0.0,
            "companion AM committed (drives moon_count)"
        );

        let pc = ages_world::RenderState::from_committed(&next)
            .global
            .planet_card;
        assert!(pc.modeled, "the planet-card scalars are modeled");
        // orbital_period is monotone-increasing in orbital AM ⇒ above the genesis baseline (365).
        assert!(
            pc.orbital_period > 365.0,
            "more committed orbital AM ⇒ a longer modeled orbital period"
        );
        // day_length is monotone-decreasing in spin energy: seeded spin energy ⇒ below the baseline 24.
        if spin_energy > 0.0 {
            assert!(
                pc.day_length < 24.0,
                "committed spin energy ⇒ a shorter modeled day length"
            );
        }
        // a non-zero companion arm ⇒ at least one modeled moon (the companion-AM tie).
        assert!(
            pc.moon_count >= 1,
            "committed companion AM ⇒ a non-zero modeled moon count"
        );
        // obliquity is in the documented [0, 90) band.
        assert!((0.0..90.0).contains(&pc.axial_obliquity_deg));
    }

    #[test]
    fn multi_sub_step_still_fires_star_once() {
        // The slow tier fires ONCE at macro start regardless of n_sub: one beat, and closure holds.
        let mut prev = world(5);
        seed_arms(&mut prev);
        let e_before = arm_sum(&prev, Invariant::Energy);
        let (next, evs) =
            step_with(&prev, &schedule(4), &set(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert_eq!(evs.len(), 1, "slow tier fires once per macro step");
        assert_eq!(
            e_before,
            arm_sum(&next, Invariant::Energy),
            "Energy conserved"
        );
    }

    // ---------------- M7-WORLD-LUMINOSITY-SPREAD (D-096) ----------------

    /// A `with_dims` world with the per-world luminosity-spread mirror SET (the production `from_header`
    /// path mirrors it; tests set it directly since `with_dims` is genesis-neutral 0.0).
    fn world_with_spread(n_cells: usize, spread: f64) -> WorldState {
        let mut ws = world(n_cells);
        ws.luminosity_spread = spread;
        ws
    }

    /// Cell-weighted mean of the committed insolation (the per-world baseline shows up here).
    #[allow(clippy::cast_precision_loss)]
    fn mean_insolation(ws: &WorldState) -> f64 {
        ws.insolation.iter().sum::<f64>() / ws.insolation.len() as f64
    }

    #[test]
    fn od7_neutral_spread_is_byte_identical_and_consumes_no_draw() {
        // OD-7 / P0-P4 (D-096): at the NEUTRAL spread (0.0) the Star engine uses `world_lum == 1.0` and
        // issues NO `STAR_WORLD_LUMINOSITY` draw, so the committed insolation is BIT-IDENTICAL to the
        // pre-D-096 expression `clamp_unit_band(luminosity * (1 + INSOLATION_JITTER*jitter))`. We compare
        // a neutral run against the hand-recomputed pre-D-096 value (the world_lum==1.0 multiply is a
        // no-op on the bits).
        let prev = world(8); // genesis-neutral luminosity_spread == 0.0
        assert_eq!(prev.luminosity_spread.to_bits(), 0.0_f64.to_bits());
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 7)).expect("ok");

        // Recompute the pre-D-096 insolation directly (no world_lum factor) and require bit-identity.
        let ctx = slow_ctx(TEST_SEED, 7);
        let age = 7.0; // macro_tick * dt = 7 * 1.0
        let luminosity = main_sequence_luminosity(age);
        for cell in 0..prev.n_cells {
            let coord = u32::try_from(cell).expect("cell index fits u32");
            let lum_jitter = jitter(draw_unit(StarEngine::cell_addr(
                &ctx,
                coord,
                STAR_LUMINOSITY,
            )));
            let expected = clamp_unit_band(luminosity * (1.0 + INSOLATION_JITTER * lum_jitter));
            assert_eq!(
                next.insolation[cell].to_bits(),
                expected.to_bits(),
                "neutral spread must be byte-identical to pre-D-096 (cell {cell})"
            );
        }
    }

    #[test]
    fn world_luminosity_factor_is_tick_invariant() {
        // ★ TICK-INVARIANCE (D-096 #1 RISK): the per-world baseline factor is drawn at a coordinate that
        // pins macro_tick AND sub_step to 0, so it is CONSTANT across all firings for a fixed seed — a
        // stellar baseline is a PERSISTENT property, NOT re-randomized each step (else the world
        // thermal-walks back to the mean and the spread collapses). We prove invariance at the SOURCE: the
        // unit draw at the `world_luminosity_addr` is BIT-IDENTICAL across wildly different ticks (the
        // committed insolation is a pure function of it, so the factor it yields is identical too).
        let spread = 0.5;

        // The per-world unit draw + the derived world_lum factor at several very different ticks.
        let factor_at = |macro_tick: u64| -> (u64, f64) {
            let ctx = slow_ctx(TEST_SEED, macro_tick);
            let lum_draw = draw_unit(StarEngine::world_luminosity_addr(&ctx));
            let world_lum = 1.0 + spread * jitter(lum_draw);
            (lum_draw.to_bits(), world_lum)
        };
        let (draw5, wl5) = factor_at(5);
        let (draw100, wl100) = factor_at(100);
        let (draw0, wl0) = factor_at(0);
        let (draw191, wl191) = factor_at(191); // the last census tick
        assert_eq!(
            draw5, draw100,
            "the per-world draw must be identical at tick 5 and 100"
        );
        assert_eq!(
            draw5, draw0,
            "the per-world draw must be identical at tick 0 and 5"
        );
        assert_eq!(
            draw5, draw191,
            "the per-world draw must be invariant across the whole 192-tick run"
        );
        assert_eq!(wl5.to_bits(), wl100.to_bits());
        assert_eq!(wl5.to_bits(), wl0.to_bits());
        assert_eq!(wl5.to_bits(), wl191.to_bits());

        // And the factor is genuinely off-1.0 (the spread is live) within [1-spread, 1+spread].
        assert!(
            (wl5 - 1.0).abs() > 1e-9,
            "at spread 0.5 the factor must differ from the neutral 1.0"
        );
        assert!((1.0 - spread - 1e-9..=1.0 + spread + 1e-9).contains(&wl5));

        // END-TO-END: the COMMITTED insolation at cell 0 also reflects the SAME factor across ticks (the
        // baseline shifts together at every firing). We divide out the per-tick age-luminosity + per-cell
        // jitter; allow a 1-ULP tolerance because the reconstruction's division rounds (the SOURCE draw
        // above is the exact-bits proof; this is the realized-field corroboration).
        let prev = world_with_spread(4, spread);
        let recovered = |macro_tick: u64| -> f64 {
            let (next, _) =
                step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, macro_tick)).expect("ok");
            let ctx = slow_ctx(TEST_SEED, macro_tick);
            #[allow(clippy::cast_precision_loss)]
            let age = macro_tick as f64;
            let lum = main_sequence_luminosity(age);
            let j = jitter(draw_unit(StarEngine::cell_addr(&ctx, 0, STAR_LUMINOSITY)));
            next.insolation[0] / (lum * (1.0 + INSOLATION_JITTER * j))
        };
        assert!(
            (recovered(5) - recovered(100)).abs() < 1e-12,
            "the realized baseline factor must be (FP-)invariant across ticks"
        );
    }

    #[test]
    fn world_lum_sim_parity() {
        // ANTI-DRIFT (roadmap #7/#8): the closed-form `world_luminosity_factor` MUST equal the value the
        // Star engine actually commits to `world_luminosity_factor` after a real firing — for both the
        // neutral spread (exactly 1.0, no draw) and a live spread — across several seeds and ticks. This is
        // the guard that lets a pre-flight viability gate reject doomed configs without simulating.
        for spread in [0.0_f64, 0.40, 0.75] {
            for &seed in &[0_u64, 1, 7, 42, TEST_SEED] {
                for &tick in &[0_u64, 1, 191] {
                    let prev = world_with_spread(4, spread);
                    let (next, _) =
                        step_with(&prev, &schedule(1), &set(), run_ctx(seed, tick)).expect("ok");
                    let closed = world_luminosity_factor(seed, TEST_DSV, spread);
                    assert_eq!(
                        next.world_luminosity_factor.to_bits(),
                        closed.to_bits(),
                        "closed-form world_lum must equal the committed engine value \
                         (seed {seed}, tick {tick}, spread {spread})"
                    );
                    if spread == 0.0 {
                        assert_eq!(closed.to_bits(), 1.0_f64.to_bits(), "neutral ⇒ exactly 1.0");
                    } else {
                        assert!((1.0 - spread..=1.0 + spread).contains(&closed));
                    }
                }
            }
        }
    }

    #[test]
    fn spread_makes_different_seeds_get_different_baselines() {
        // SPREAD EFFECT (D-096): at spread>0 two DIFFERENT seeds draw DIFFERENT per-world factors ⇒
        // different baseline insolation (the ensemble diversity exists). At the SAME tick + age, the only
        // difference between two seeds' insolation is the per-world (and per-cell) draw — so the means
        // differ. We compare cell-0 insolation across two seeds at spread 0.6.
        let spread = 0.6;
        let prev_a = world_with_spread(8, spread);
        let prev_b = world_with_spread(8, spread);
        let seed_a = 0x1111_2222_3333_4444;
        let seed_b = 0xaaaa_bbbb_cccc_dddd;
        let a = step_with(&prev_a, &schedule(1), &set(), run_ctx(seed_a, 3)).expect("a");
        let b = step_with(&prev_b, &schedule(1), &set(), run_ctx(seed_b, 3)).expect("b");
        // The mean insolation differs across seeds (the per-world factor shifts the WHOLE world).
        assert_ne!(
            mean_insolation(&a.0).to_bits(),
            mean_insolation(&b.0).to_bits(),
            "two seeds at spread>0 must get different baseline luminosities"
        );
    }

    #[test]
    fn spread_widens_insolation_relative_to_neutral() {
        // A spread>0 world's mean insolation departs from the neutral (spread==0) baseline by the
        // per-world factor — proving the lever is LIVE on the committed field (a cold-draw world is
        // colder, a hot-draw world hotter). We pick a seed whose factor is off-1 and check the spread
        // run's mean differs from the neutral run's mean at the same seed/tick.
        let seed = 0x5151_5151_5151_5151;
        let neutral =
            step_with(&world(8), &schedule(1), &set(), run_ctx(seed, 4)).expect("neutral");
        let spread_run = step_with(
            &world_with_spread(8, 0.7),
            &schedule(1),
            &set(),
            run_ctx(seed, 4),
        )
        .expect("spread");
        assert_ne!(
            mean_insolation(&neutral.0).to_bits(),
            mean_insolation(&spread_run.0).to_bits(),
            "a spread>0 world's mean insolation must depart from the neutral baseline"
        );
    }

    #[test]
    fn spread_run_is_deterministic_on_repeat() {
        // DETERMINISM (NF-1): the spread draw is seed-addressed, so a spread>0 run is byte-identical on
        // repeat (the new draw introduces no nondeterminism).
        let prev = world_with_spread(6, 0.4);
        let a = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 9)).expect("a");
        let b = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 9)).expect("b");
        for (x, y) in a.0.insolation.iter().zip(&b.0.insolation) {
            assert_eq!(
                x.to_bits(),
                y.to_bits(),
                "spread run insolation bit-identical"
            );
        }
    }

    // ---------------- M7.6 MILANKOVITCH ORBITAL PACEMAKER (DEPTH-STAR-MILANKOVITCH, D-113) ----------------

    /// A `with_dims` world with the Milankovitch amplitude mirror SET (the production `from_header` path
    /// mirrors it; tests set it directly since `with_dims` is genesis-neutral 0.0).
    fn world_with_milankovitch(n_cells: usize, amplitude: f64) -> WorldState {
        let mut ws = world(n_cells);
        ws.milankovitch_amplitude = amplitude;
        ws
    }

    #[test]
    fn od7_neutral_milankovitch_is_byte_identical_insolation() {
        // OD-7 / P0-P4 (D-113): at the NEUTRAL amplitude (0.0) the Milankovitch factor is EXACTLY 1.0, so
        // the committed insolation is BIT-IDENTICAL to the pre-D-113 expression `clamp_unit_band(luminosity
        // * (1 + INSOLATION_JITTER*jitter))` (world_lum==1.0 at neutral spread too). We recompute the
        // pre-D-113 value and require bit-identity, even though the oscillator phases DID advance.
        let prev = world(8); // genesis-neutral milankovitch_amplitude == 0.0
        assert_eq!(prev.milankovitch_amplitude.to_bits(), 0.0_f64.to_bits());
        let (next, _evs) =
            step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 7)).expect("ok");

        let ctx = slow_ctx(TEST_SEED, 7);
        let age = 7.0;
        let luminosity = main_sequence_luminosity(age);
        for cell in 0..prev.n_cells {
            let coord = u32::try_from(cell).expect("cell index fits u32");
            let lum_jitter = jitter(draw_unit(StarEngine::cell_addr(
                &ctx,
                coord,
                STAR_LUMINOSITY,
            )));
            let expected = clamp_unit_band(luminosity * (1.0 + INSOLATION_JITTER * lum_jitter));
            assert_eq!(
                next.insolation[cell].to_bits(),
                expected.to_bits(),
                "neutral Milankovitch must be byte-identical to pre-D-113 (cell {cell})"
            );
        }
        // The oscillator phases STILL advanced (a pure deterministic side-state) — but contributed 0 to
        // insolation. (They advance from 0.0 by the per-step rate.)
        assert_eq!(
            next.milankovitch_eccentricity.to_bits(),
            wrap_unit(MILANKOVITCH_ECCENTRICITY_RATE).to_bits()
        );
    }

    #[test]
    fn milankovitch_paces_insolation_over_deep_time() {
        // The whole POINT (D-113): at amplitude>0 the per-cell insolation WALKS through deterministic
        // epochs as the oscillator phases advance — NOT a flat counter. Chain steps so each `next` feeds
        // the next `prev` (the phases accumulate), and require the polar-cell insolation to genuinely VARY
        // across the run (the glacial-interglacial pacing). We advance MANY steps so the slow oscillators
        // sweep a meaningful arc.
        let amp = 0.3;
        let mut state = world_with_milankovitch(16, amp);
        let mut polar_insolations = Vec::new();
        for tick in 0..200u64 {
            let (next, _) =
                step_with(&state, &schedule(1), &set(), run_ctx(TEST_SEED, tick)).expect("ok");
            // cell 0 is the south polar cap — the obliquity term bites hardest there.
            polar_insolations.push(next.insolation[0]);
            state = next;
        }
        let min = polar_insolations
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let max = polar_insolations
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            max - min > 1e-3,
            "Milankovitch forcing must PACE insolation over deep time (min {min}, max {max})"
        );
        // And every value stays finite + inside the clamp band (D-113 keeps it bounded).
        for v in &polar_insolations {
            assert!(v.is_finite() && (0.0..=4.0 * INSOLATION_BASE).contains(v));
        }
    }

    #[test]
    fn milankovitch_obliquity_redistributes_by_latitude() {
        // OBLIQUITY drives the LATITUDINAL distribution (D-113): the forcing at the poles and at the equator
        // differ in a given epoch. Advance the oscillators a few steps (so obliquity is off its 0 phase),
        // then compare the equatorial vs polar cell insolation against the SAME world's neutral baseline.
        let amp = 0.3;
        let mut state = world_with_milankovitch(33, amp); // odd ⇒ a true equatorial cell at the middle
        for tick in 0..40u64 {
            let (next, _) =
                step_with(&state, &schedule(1), &set(), run_ctx(TEST_SEED, tick)).expect("ok");
            state = next;
        }
        // The polar cell (0) and the equatorial cell (n/2) experience DIFFERENT Milankovitch factors in a
        // high-obliquity epoch — divide out the (seed/tick-fixed) age-luminosity + per-cell jitter so only
        // the latitudinal Milankovitch term remains, and require the two latitudes to differ.
        let n = state.n_cells;
        let eq = n / 2;
        let ctx = slow_ctx(TEST_SEED, 39); // the last advanced tick
        #[allow(clippy::cast_precision_loss)]
        let lum = main_sequence_luminosity(39.0);
        let factor = |cell: usize| -> f64 {
            let coord = u32::try_from(cell).expect("fits");
            let j = jitter(draw_unit(StarEngine::cell_addr(
                &ctx,
                coord,
                STAR_LUMINOSITY,
            )));
            state.insolation[cell] / (lum * (1.0 + INSOLATION_JITTER * j))
        };
        assert!(
            (factor(0) - factor(eq)).abs() > 1e-6,
            "obliquity must redistribute insolation forcing by latitude (pole vs equator)"
        );
    }

    #[test]
    fn milankovitch_run_is_deterministic_on_repeat() {
        // DETERMINISM (NF-1): the oscillator advance is a pure fn of committed state (NO draw), so an
        // amplitude>0 run is byte-identical on repeat.
        let prev = world_with_milankovitch(6, 0.3);
        let a = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 9)).expect("a");
        let b = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 9)).expect("b");
        for (x, y) in a.0.insolation.iter().zip(&b.0.insolation) {
            assert_eq!(
                x.to_bits(),
                y.to_bits(),
                "Milankovitch run insolation bit-identical"
            );
        }
        assert_eq!(
            a.0.milankovitch_eccentricity.to_bits(),
            b.0.milankovitch_eccentricity.to_bits()
        );
    }

    #[test]
    fn milankovitch_conserves_energy_and_angular_momentum() {
        // CONSERVATION (NF-2): the oscillator is a NON-conserved orbital descriptor (like orbital_phase) —
        // advancing it + modulating insolation touches NO reservoir arm. Energy + AngularMomentum closure
        // holds exactly as in the neutral run.
        let mut prev = world_with_milankovitch(5, 0.3);
        seed_arms(&mut prev);
        let e_before = arm_sum(&prev, Invariant::Energy);
        let l_before = arm_sum(&prev, Invariant::AngularMomentum);
        let (next, _) = step_with(&prev, &schedule(1), &set(), run_ctx(TEST_SEED, 4)).expect("ok");
        // NF-2 closure is ε-tolerant (not bit-exact): the PAIRED tidal orbital->spin/interior transfer is a
        // FRACTIONAL move, so its debit/credit closes to within machine ε (~1e-14), not bit-for-bit, on a
        // seeded-arm world. (Milankovitch itself touches no reservoir arm — eccentricity feeds only the
        // amplitude-gated insolation — so it does not affect this residual.) Assert the ε-bound, matching the
        // codebase's conservation-closure convention (geology_surface uses `<= tol(mag)` likewise).
        assert!(
            (e_before - arm_sum(&next, Invariant::Energy)).abs() <= 1e-9,
            "Energy conserved (ε)"
        );
        assert!(
            (l_before - arm_sum(&next, Invariant::AngularMomentum)).abs() <= 1e-9,
            "AngularMomentum conserved (ε)"
        );
    }
}
