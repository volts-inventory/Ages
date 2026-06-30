//! Engine 2 — the **Interior** engine (Slow tier), BACKLOG `P1-INTERIOR`, ARCHITECTURE §4.2 / D-018.
//!
//! The second real engine on the P1-ready substrate and the FIRST cross-firing deferred-commit
//! consumer (D-019). It is the slow-tier planetary-interior thermal/tectonic driver: it READS the
//! committed [`Invariant::Energy`] arms from `prev` (and the staged tidal forcing Star left in the
//! PERSISTED deferred ledger), WRITES its OWNED `SoA` / mode fields ([`WorldState::heat_flux`],
//! [`WorldState::tectonic_mode`], [`WorldState::dynamo_state`]), MOVES conserved [`Invariant::Energy`]
//! quantity ONLY via paired routes (it EXECUTES the once-per-macro tidal Star→Interior transfer Star
//! STAGED, plus radiogenic decay into interior-thermal — every flux debit==credit so Energy closes by
//! construction), and EMITS a [`Event::Beat`] on a tectonic-mode CHANGE (the AC-P1-03 fork signal) +
//! a [`Event::Diagnostic`] on a dynamo on/off transition. It NEVER panics — degenerate worlds (no
//! cells, genesis-zero arms) are total no-ops returning `Ok(())` (NF-7).
//!
//! # Honest scope (D-001): P1 STRUCTURE, not P5 calibration
//!
//! The physics is QUALITATIVE / placeholder-grade and DIRECTIONALLY sensible (radiogenic heat decays;
//! tidal forcing adds interior heat; a hot, vigorously-convecting interior drives mobile-lid plate
//! tectonics and an active dynamo; a cold one is stagnant-lid with a dead dynamo; an intermediate one
//! overturns episodically) but the numeric constants are PROVISIONAL (D-006) — NOT calibrated. Every
//! map is RATIONAL (no `exp`/`log`/transcendental on the hot path) for per-build FP determinism (NF-1).
//! The point of this wave is the STRUCTURE: owned-field writes, the paired conserving tidal COMMIT +
//! radiogenic decay, the three-way tectonic fork (AC-P1-03), the dynamo order parameter, time-addressed
//! draws, and mode-change beats — all bit-deterministic per build.
//!
//! # Single-writer ownership (D-018)
//!
//! Interior is the SOLE MOVER of the radiogenic-Energy arm and the SOLE EXECUTOR of the once-per-macro
//! tidal orbital→interior-thermal Energy transfer (Star only STAGES the amount via the deferred
//! accumulator — the documented cross-tier exception, NOT an uncoordinated second writer of the orbital
//! arm). Interior never touches the `AngularMomentum` arms (Star-owned) nor the Phosphorus/Population
//! reservoirs (Geology/Life-owned). Its owned `SoA`/mode fields hold NO conserved quantity, so they are
//! freely written.
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT,
//! FROZEN `purpose_tag` per draw purpose. The enum→`u16` mapping is pinned as explicit consts so a
//! reorder can never perturb a draw.

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    Diagnostic, DynamoState, Event, Invariant, StepError, TectonicMode, WorldState,
    ENERGY_ARM_ESCAPE, ENERGY_ARM_INTERIOR_THERMAL, ENERGY_ARM_RADIOGENIC,
    SILICATE_ARM_CONTINENTAL_CRUST, SILICATE_ARM_MANTLE_BUDGET, SILICATE_INVARIANT,
};

/// The engine number (`1..=12`). The Interior engine is canonical Engine 2 (ARCHITECTURE §4.2).
const INTERIOR_ENGINE_ID: u8 = 2;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the tectonic-vigor draw (sizes the mantle-convection vigor → the AC-P1-03 fork).
const INTERIOR_TECTONIC: u16 = 0;
/// `purpose_tag` for the dynamo (core-convection) draw.
const INTERIOR_DYNAMO: u16 = 1;
/// `purpose_tag` for the radiogenic-decay draw (sizes the per-firing decayed fraction).
const INTERIOR_RADIOGENIC: u16 = 2;
/// `purpose_tag` for the radiative-escape draw (sizes the per-firing interior heat radiated to space —
/// #45). A DISTINCT coordinate from the decay draw, so adding it perturbs no existing draw (NF-1).
const INTERIOR_RADIATIVE: u16 = 3;

// --- Provisional qualitative-physics constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated. ---

/// Primordial (accretion / core-formation) heat baseline — a small constant interior heat source
/// independent of the radiogenic inventory. Bounded; rational.
const PRIMORDIAL_HEAT: f64 = 0.2;
/// The fraction of the radiogenic-inventory arm that DECAYS into interior-thermal per firing (a small,
/// bounded paired move). Rational (a fraction), not an `exp` — FP-deterministic. The per-firing draw
/// modulates it within `[0, RADIOGENIC_DECAY_FRACTION]`.
const RADIOGENIC_DECAY_FRACTION: f64 = 0.01;
/// Surface heat-loss fraction applied to the interior-thermal arm to size the qualitative surface
/// `heat_flux` (a bounded conductive/convective loss term). Used only to SHAPE the diagnostic
/// `heat_flux` scalar — it moves NO conserved quantity.
const SURFACE_LOSS_FRACTION: f64 = 0.3;
/// (#45) The fraction of the interior-thermal arm that RADIATES to space (the terminal escape sink) per
/// firing — the conserving counterpart that CLOSES the previously one-way interior heating. Before #45
/// `interior_thermal` only grew (tidal commit + radiogenic decay, no outflow); this paired
/// `INTERIOR_THERMAL → ENERGY_ARM_ESCAPE` move lets the reservoir reach a steady state where loss
/// balances the radiogenic/tidal sources, so the planet thermally evolves toward equilibrium instead of
/// heating forever. The per-firing draw modulates it within `[0, INTERIOR_RADIATIVE_LOSS_FRACTION]` so
/// the loss is time-addressed yet bounded + non-negative (mirroring the radiogenic-decay structure). A
/// genesis-zero interior-thermal arm yields a zero paired flux (still conserving). RATIONAL — a fraction,
/// not an `exp` (FP-deterministic, NF-1). PROVISIONAL (D-006).
const INTERIOR_RADIATIVE_LOSS_FRACTION: f64 = 0.03;

/// Lower vigor band edge: vigor `< STAGNANT_CEIL` ⇒ stagnant-lid (cold / sluggish interior).
///
/// TUNED for quiescent-span reachability (D-022 / P1-QUIESCENCE-TUNE). The Episodic band
/// `[STAGNANT_CEIL, MOBILE_FLOOR)` is the catastrophe source (a flip INTO Episodic opens
/// `catastrophe_open`). Under the old wide band (`[0.34, 0.67)`, ≈33 % of a near-uniform draw) the
/// full lower-half set tipped a catastrophe on EVERY seed within a few macro steps, so no quiescent
/// catastrophe-free span was reachable (blocking AC-P1-01 / full-set AC-P1-04). The band is NARROWED
/// to a small interval centered on the fork mid-point (`[0.49, 0.51)`, ≈2 % of a near-uniform draw per
/// firing) so the episodic tectonic catastrophe stays a draw-gated, deterministic, REACHABLE event
/// (AC-P1-03 — a seed sweep still hits it) yet a meaningful fraction of seeds now yield a long quiescent
/// span. Stagnant (low) and Mobile (high) remain the bulk of the band, so all three modes stay
/// reachable. PROVISIONAL (D-006; final at P5).
const STAGNANT_CEIL: f64 = 0.49;
/// Upper vigor band edge: vigor `>= MOBILE_FLOOR` ⇒ mobile-lid (hot / vigorous interior); the band
/// `[STAGNANT_CEIL, MOBILE_FLOOR)` is episodic overturn. The three bands partition `[0, 1)` so all
/// three modes are reachable pre-calibration (AC-P1-03) across hand-picked seeds. NARROWED with
/// `STAGNANT_CEIL` for quiescent-span reachability (D-022) — see `STAGNANT_CEIL`. PROVISIONAL.
const MOBILE_FLOOR: f64 = 0.51;

/// Dynamo-on threshold on the dynamo-vigor signal: at or above this the core convects (dynamo ON);
/// below it the dynamo is OFF. A bounded order-parameter threshold (PROVISIONAL).
const DYNAMO_ON_THRESHOLD: f64 = 0.5;

/// The equatorial floor of the per-cell dynamo-field latitude-geometry factor (M7.6 DEPTH-INTERIOR):
/// the local field at the equator is this fraction of the polar field (a dipole is weakest at the
/// equator). A bounded `[0, 1)` constant (PROVISIONAL); `0.5` => the equatorial field is half the
/// polar field. Holds no conserved quantity (the field is a NON-conserved descriptor).
const DYNAMO_EQUATOR_FACTOR: f64 = 0.5;

/// Diagnostic code emitted when the dynamo turns ON (P1 PROVISIONAL code).
const DYNAMO_ON_CODE: u16 = 0x0D01;
/// Diagnostic code emitted when the dynamo turns OFF (P1 PROVISIONAL code).
const DYNAMO_OFF_CODE: u16 = 0x0D00;

/// The tectonic-mode-change beat archetype label band (a small label space; the exact label is the
/// new mode's discriminant, so the beat is observable AND identifies the fork direction).
const TECTONIC_BEAT_BASE: u16 = 0x7E00;

/// Engine 2 — the Interior engine (ARCHITECTURE §4.2). ZERO-SIZED: all run coordinates arrive
/// per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`InteriorEngine::new`], then register it into a host [`EngineSet`] (directly, or
/// via [`engine_set`] / alongside the Star via [`star_interior_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct InteriorEngine;

impl InteriorEngine {
    /// Build the Interior engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The base per-firing [`DrawAddr`] (cell 0, purpose 0); callers vary `purpose_tag` from here to
    /// reach DISTINCT coordinates (the Interior's draws are star-global / once-per-firing, not per-cell).
    fn addr(ctx: &StepCtx, tag: u16) -> DrawAddr {
        DrawAddr {
            seed: ctx.seed,
            draw_schema_version: ctx.draw_schema_version,
            macro_tick: ctx.macro_tick,
            sub_step_coord: ctx.sub_step_coord,
            engine_id: Self::ID,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: tag,
        }
    }
}

impl Engine for InteriorEngine {
    /// Engine number `2` — the Interior engine (ARCHITECTURE §4.2).
    const ID: u8 = INTERIOR_ENGINE_ID;
    /// Slow tier: the interior fires once at macro-step start (ARCHITECTURE §3.6 / §4.2) — so the
    /// once-per-macro tidal Energy transfer is EXECUTED exactly once per macro step (BACKLOG note).
    const RATE: RateClass = RateClass::Slow;

    /// Advance one slow-tier firing (ARCHITECTURE §4.2):
    ///
    /// 1. MOVE conserved [`Invariant::Energy`]: COMMIT Star's STAGED once-per-macro tidal
    ///    orbital→interior-thermal transfer (the persisted deferred entry — D-019, VERBATIM), and
    ///    decay a bounded fraction of the radiogenic arm into interior-thermal (paired). Every flux is
    ///    a closed pair ⇒ Energy closes per transition (AC-P1-01).
    /// 2. Compute the qualitative heat budget (radiogenic + primordial + tidal − surface loss) from the
    ///    POST-move committed interior-thermal arm (read via `arms`), and WRITE the owned per-cell
    ///    `heat_flux`.
    /// 3. WRITE the owned `tectonic_mode` (the AC-P1-03 three-way fork) and `dynamo_state` from the heat
    ///    budget + time-addressed draws.
    /// 4. EMIT a [`Event::Beat`] on a tectonic-mode CHANGE; a [`Event::Diagnostic`] on a dynamo
    ///    on/off transition; and raise `activity` where a mode flip is stiff (the DERIVED
    ///    `catastrophe_open()` reads the `Episodic` tectonic mode directly — D-092, no latch).
    ///
    /// # Totality (NF-7)
    ///
    /// A `0`-cell world writes no `heat_flux` but still updates the (global) modes / arms and may emit
    /// the mode/dynamo events. Any [`ages_world::CellTransferError`] from a transfer/commit is a total
    /// no-op for that flux (NOT a [`StepError`] — "nothing to move" is not a kernel failure). The
    /// function NEVER panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed reservoir state is read via `arms.arms(..)` (the detached, lent handle), NEVER via
    /// `next`'s arm arrays (empty inside `with_reservoirs`). The mode change is detected against
    /// `prev`'s committed modes; the owned scalar fields are written into `next`.
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // --- 1. Conserved Energy moves (the SOLE mover, D-018): execute Star's staged tidal commit +
        //     radiogenic decay, both PAIRED so Energy closes by construction. ---
        commit_tidal_and_decay_radiogenic(ctx, arms);

        // --- 1b. Conserved Silicate move (M7.6 DEPTH-INTERIOR — felsic differentiation): transfer a
        //     small `differentiation_rate`-gated amount of silicate mass from the MANTLE-silicate
        //     budget into the CONTINENTAL-CRUST stock, PAIRED so the Silicate total closes by
        //     construction. The crust GROWS over deep time; the mantle budget shrinks; the total is
        //     constant. The rate lever lives on the committed world (read-old via `prev`). At the
        //     neutral `differentiation_rate == 0.0` the amount is 0 ⇒ the move no-ops ⇒ NO silicate
        //     shifts (OD-7 byte-identical). NF-1: the amount is a pure rational fn of the committed
        //     mantle budget + the lever — NO RNG draw. ---
        differentiate_felsic(prev, arms);

        // --- 2. Heat budget from the POST-move committed interior-thermal arm (Mi2: read `arms`). ---
        let interior_thermal = arm_value(arms, Invariant::Energy, ENERGY_ARM_INTERIOR_THERMAL);
        let radiogenic = arm_value(arms, Invariant::Energy, ENERGY_ARM_RADIOGENIC);
        let heat = heat_budget(interior_thermal, radiogenic);
        write_heat_flux(next, heat);

        // --- 3. Tectonic fork (AC-P1-03) + dynamo order parameter, from the budget + time-addressed
        //     draws. The vigor signal folds the (bounded) heat budget with a per-firing draw so all
        //     three modes are reachable on hand-picked seeds pre-calibration. ---
        let tectonic_vigor = vigor(heat, draw_unit(Self::addr(ctx, INTERIOR_TECTONIC)));
        let new_mode = classify_tectonic(tectonic_vigor);
        next.tectonic_mode = new_mode;

        let dynamo_vigor = vigor(heat, draw_unit(Self::addr(ctx, INTERIOR_DYNAMO)));
        let new_dynamo = if dynamo_vigor >= DYNAMO_ON_THRESHOLD {
            DynamoState::On
        } else {
            DynamoState::Off
        };
        next.dynamo_state = new_dynamo;

        // --- 3b. Per-cell dynamo FIELD (M7.6 DEPTH-INTERIOR): refine the global On/Off order
        //     parameter into a SPATIALLY-VARYING local field strength, the global core `dynamo_vigor`
        //     modulated by a per-cell latitude-geometry factor (a dipole field is strongest at the
        //     poles, weakest at the equator). A NON-conserved descriptor (no reservoir arm); a pure,
        //     bounded, rational function of the committed `dynamo_vigor` + the cell index (no RNG,
        //     canonical cell order — NF-1). Lets downstream engines read a per-cell radiation shield /
        //     magnetoreception signal instead of a single global flag. ---
        write_dynamo_field(next, dynamo_vigor);

        // --- 4. Events + stiff-flip contributions. The mode-change is detected against `prev`'s
        //     committed mode (read-old); a flip is a stiff tectonic reorganization. ---
        if new_mode != prev.tectonic_mode {
            evs.push(Event::Beat(ages_world::BeatKind::at(
                tectonic_beat_label(new_mode),
                ctx.macro_tick,
            )));
            // A tectonic-mode flip is a stiff reorganization: contribute to the committed activity
            // axis (D-016). Any flip raises activity. Bounded to [0, 1].
            //
            // D-092 (episodic catastrophe / the D-091 stuck-flag fix): NO `catastrophe_open = true`
            // latch here any more. `Episodic` is a PERSISTENT committed tectonic mode, so the derived
            // `WorldState::catastrophe_open()` accessor reads it directly each step — the world stays
            // open WHILE in the Episodic regime and auto-CLOSES the step it recovers (Mobile/Stagnant).
            // The former set-once flag never cleared (it latched the world catastrophe-active forever).
            next.activity = (prev.activity + 0.5).clamp(0.0, 1.0);
        }
        if new_dynamo != prev.dynamo_state {
            let code = match new_dynamo {
                DynamoState::On => DYNAMO_ON_CODE,
                DynamoState::Off => DYNAMO_OFF_CODE,
            };
            evs.push(Event::Diagnostic(Diagnostic { code }));
        }

        Ok(())
    }
}

/// EXECUTE the conserved [`Invariant::Energy`] moves Interior owns (D-018), both PAIRED so Energy
/// closes by construction (the engine runs no closure check — the host does, after the transition):
///
/// 1. COMMIT Star's STAGED once-per-macro tidal orbital→interior-thermal transfer — the persisted
///    deferred entry (D-019), transferred VERBATIM (AC-MR-0d bit-identity). This is the documented
///    cross-tier exception: Interior debits the (Star-staged) orbital arm as the COMMIT of Star's
///    accrual, NOT as an uncoordinated second write.
/// 2. DECAY a bounded, draw-modulated fraction of the radiogenic arm into interior-thermal (paired).
///
/// Any [`ages_world::CellTransferError`] is a TOTAL no-op for that flux (NF-7) — never a `StepError`.
fn commit_tidal_and_decay_radiogenic(ctx: &StepCtx, arms: &mut Reservoirs) {
    // (#45) READ-OLD: the interior-thermal balance at the START of the step — the heat ALREADY present and
    // thus available to radiate to space this firing — captured BEFORE the tidal commit + radiogenic
    // decay add this step's fresh inflows. Reading the pre-inflow balance (read-old/write-new discipline)
    // keeps the radiative sink from re-radiating heat that only just arrived, and makes a freshly-committed
    // tidal/decay amount land VERBATIM (AC-MR-0d) before any loss applies.
    let interior_prev = arm_value(arms, Invariant::Energy, ENERGY_ARM_INTERIOR_THERMAL);

    // 1. Commit EVERY pending deferred Energy accrual VERBATIM (the Star→Interior tidal forcing). On a
    //    world where Star did not stage (or fired separately), this drains nothing — a total no-op.
    let _ = arms.commit_deferred(Invariant::Energy);

    // 2. Radiogenic decay: move a bounded fraction of the radiogenic inventory into interior-thermal.
    //    The per-firing draw modulates the fraction within [0, RADIOGENIC_DECAY_FRACTION] so the decay
    //    is time-addressed yet bounded and non-negative. A genesis-zero radiogenic arm yields a zero
    //    paired flux (still conserving).
    let radiogenic = arm_value(arms, Invariant::Energy, ENERGY_ARM_RADIOGENIC);
    let decay_draw = draw_unit(InteriorEngine::addr(ctx, INTERIOR_RADIOGENIC));
    let decayed = (radiogenic * RADIOGENIC_DECAY_FRACTION * decay_draw).max(0.0);
    let _ = arms.transfer_arm(
        Invariant::Energy,
        ENERGY_ARM_RADIOGENIC,
        ENERGY_ARM_INTERIOR_THERMAL,
        decayed,
    );

    // 3. (#45) RADIATIVE ESCAPE: radiate a bounded fraction of the READ-OLD interior-thermal balance to
    //    the TERMINAL escape sink, CLOSING the previously one-way heating. The reservoir now reaches a
    //    steady state where radiative loss balances the radiogenic/tidal sources (a planet that cools
    //    toward equilibrium, not one that heats forever). Sizing the loss from `interior_prev` (read-old)
    //    rather than the post-commit balance means a freshly-staged tidal/decay amount lands VERBATIM
    //    (AC-MR-0d) this firing and only radiates from the NEXT. PAIRED ⇒ the Energy total closes by
    //    construction (the heat is ACCOUNTED in the escape arm, never deleted — NF-2). GATED on a
    //    non-zero, finite read-old balance so a genesis-zero arm consumes NO draw and moves NOTHING ⇒
    //    byte-identical at the dry anchor (OD-7). The per-firing draw modulates the fraction within
    //    `[0, INTERIOR_RADIATIVE_LOSS_FRACTION]` (time-addressed at a DISTINCT coordinate — NF-1).
    if interior_prev.is_finite() && interior_prev > 0.0 {
        let loss_draw = draw_unit(InteriorEngine::addr(ctx, INTERIOR_RADIATIVE));
        let radiated = (interior_prev * INTERIOR_RADIATIVE_LOSS_FRACTION * loss_draw).max(0.0);
        let _ = arms.transfer_arm(
            Invariant::Energy,
            ENERGY_ARM_INTERIOR_THERMAL,
            ENERGY_ARM_ESCAPE,
            radiated,
        );
    }
}

/// EXECUTE the conserved [`Invariant::Silicate`] felsic-differentiation move Interior owns (M7.6
/// DEPTH-INTERIOR), PAIRED so Silicate closes by construction (the engine runs no closure check — the
/// host does, after the transition): transfer `differentiation_rate · mantle_budget` of silicate mass
/// from the MANTLE-silicate budget into the CONTINENTAL-CRUST stock. The crust GROWS over deep time
/// while the Silicate total stays constant (the genesis sum) — differentiation REDISTRIBUTES the
/// budget mantle→crust, it never creates crust.
///
/// The rate is read from the committed world (`prev.differentiation_rate`, the genesis mirror of the
/// `differentiation_rate` lever). The amount is a bounded, non-negative, pure RATIONAL function of the
/// committed mantle budget + the lever (NO RNG draw, NF-1). At the neutral lever (`rate == 0.0`) the
/// amount is `0 · budget = 0` and the paired [`Reservoirs::transfer_arm`] no-ops on `amount <= 0` ⇒
/// NO silicate moves ⇒ the crust stays its genesis value ⇒ OD-7 byte-identical. A genesis-zero mantle
/// budget likewise yields a zero flux (still conserving). Any [`ages_world::CellTransferError`] is a
/// TOTAL no-op for the flux (NF-7) — never a `StepError`.
fn differentiate_felsic(prev: &WorldState, arms: &mut Reservoirs) {
    let rate = prev.differentiation_rate;
    // Gate: a non-positive / non-finite rate ⇒ NO move (OD-7 neutral). Bound the rate into [0, 1] so
    // a mis-set lever cannot debit more than the whole budget in one step.
    if !(rate.is_finite() && rate > 0.0) {
        return;
    }
    let rate = rate.clamp(0.0, 1.0);
    let mantle_budget = arm_value(arms, SILICATE_INVARIANT, SILICATE_ARM_MANTLE_BUDGET);
    // The felsic amount: a small fraction of the remaining mantle budget (so differentiation tapers as
    // the budget depletes — a directionally-sensible saturating approach to a fully-differentiated
    // crust). Non-negative + finite; a genesis-zero budget yields 0.
    let amount = (mantle_budget.max(0.0) * rate).max(0.0);
    let _ = arms.transfer_arm(
        SILICATE_INVARIANT,
        SILICATE_ARM_MANTLE_BUDGET,
        SILICATE_ARM_CONTINENTAL_CRUST,
        amount,
    );
}

/// The qualitative interior heat budget: radiogenic + primordial + tidal-fed interior-thermal, net of
/// a bounded surface loss. RATIONAL only (no transcendental — NF-1). Always finite and `>= 0`.
///
/// `interior_thermal` is the POST-move committed interior-thermal arm (it already absorbed the tidal
/// commit + radiogenic decay this firing); `radiogenic` is the remaining inventory. The net flux is
/// saturated into a bounded `[0, ~1]`-scale signal so the downstream fork bands are well-defined.
fn heat_budget(interior_thermal: f64, radiogenic: f64) -> f64 {
    // Gross interior heat = stored interior-thermal + a primordial baseline + a small share of the
    // remaining radiogenic inventory; net of a bounded surface loss applied to the stored thermal.
    let gross = interior_thermal.max(0.0) + PRIMORDIAL_HEAT + 0.5 * radiogenic.max(0.0);
    let loss = SURFACE_LOSS_FRACTION * interior_thermal.max(0.0);
    let net = (gross - loss).max(0.0);
    // Saturate into a bounded signal via a monotone rational map x/(1+x): finite, in [0, 1).
    let x = net.max(0.0);
    x / (1.0 + x)
}

/// Write the owned per-cell `heat_flux` field — the committed surface heat flow (the saturated heat
/// budget, uniform across cells this wave; PROVISIONAL). A `0`-cell world is a total no-op.
fn write_heat_flux(next: &mut WorldState, heat: f64) {
    let flux = if heat.is_finite() {
        heat.clamp(0.0, 1.0)
    } else {
        0.0
    };
    for cell in 0..next.n_cells {
        next.heat_flux[cell] = flux;
    }
}

/// Write the owned per-cell `dynamo_field` — the LOCAL planetary magnetic-field strength (M7.6
/// DEPTH-INTERIOR). The global core `dynamo_vigor` (a bounded `[0, 1)` order-parameter signal) is
/// modulated by a per-cell latitude-geometry factor: a dipole field is strongest at the poles,
/// weakest at the equator, so the local field VARIES across cells even though the core is a single
/// global driver. This refines the global `dynamo_state` On/Off flag into a spatial field downstream
/// engines can read as a per-cell radiation shield / magnetoreception signal.
///
/// NON-conserved (no reservoir arm). Pure, bounded, finite, RATIONAL-only (NO transcendental — NF-1)
/// function of the committed `dynamo_vigor` + the cell index, in canonical cell order (no RNG). A
/// non-finite vigor is treated as `0` (totality, NF-7). A `0`-cell world is a total no-op. The
/// genesis-zero `dynamo_vigor` (cold start) yields an all-zero field => OD-7-neutral / byte-identical
/// for every downstream consumer that has not yet been wired to read it.
fn write_dynamo_field(next: &mut WorldState, dynamo_vigor: f64) {
    let vigor = if dynamo_vigor.is_finite() {
        dynamo_vigor.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let n = next.n_cells;
    for cell in 0..n {
        next.dynamo_field[cell] = (vigor * dynamo_latitude_factor(cell, n)).clamp(0.0, 1.0);
    }
}

/// The per-cell latitude-geometry factor for the dynamo field, in `[DYNAMO_EQUATOR_FACTOR, 1]`.
///
/// Maps the cell index to a signed latitude proxy `lat = 2·cell/(n−1) − 1 ∈ [−1, 1]` (cell 0 = south
/// pole, the last cell = north pole, the middle = equator), then to a dipole-geometry factor that is
/// `1` at the poles (`|lat| = 1`) and falls to [`DYNAMO_EQUATOR_FACTOR`] at the equator (`lat = 0`):
/// `factor = EQUATOR + (1 − EQUATOR)·lat²`. RATIONAL-only (a square, NO transcendental — NF-1),
/// finite, bounded. A single-cell world (`n <= 1`) has no latitude spread => the pole value `1`.
fn dynamo_latitude_factor(cell: usize, n: usize) -> f64 {
    if n <= 1 {
        return 1.0;
    }
    // Signed latitude proxy in [-1, 1] via a rational map of the cell index (canonical order). The
    // casts are exact for the small grids in scope (bounded by the grid's u32 cell count).
    #[allow(clippy::cast_precision_loss)]
    let lat = 2.0 * (cell as f64) / ((n - 1) as f64) - 1.0;
    let lat2 = (lat * lat).clamp(0.0, 1.0);
    (DYNAMO_EQUATOR_FACTOR + (1.0 - DYNAMO_EQUATOR_FACTOR) * lat2).clamp(0.0, 1.0)
}

/// Fold the (bounded `[0, 1)`) heat budget with a unit draw into a tectonic/dynamo VIGOR signal in
/// `[0, 1)`. The draw lets the three-way fork (AC-P1-03) reach all three modes on hand-picked seeds
/// PRE-calibration even on a genesis-zero (cold) world; the heat budget biases it (a hotter interior
/// trends toward higher vigor). Total / finite: a non-finite draw maps to the heat alone.
fn vigor(heat: f64, draw: f64) -> f64 {
    let d = if draw.is_finite() { draw } else { 0.0 };
    // The draw sweeps the FULL [0, 1) so the three-way fork is reachable on ANY world (incl. a
    // genesis-cold one) PRE-calibration (AC-P1-03); the (bounded) heat budget is a small directional
    // BIAS (a hotter interior trends toward higher vigor) that does NOT collapse the span. Centered so
    // a mid heat (≈0.5) is neutral; ±VIGOR_HEAT_BIAS at the extremes.
    let bias = VIGOR_HEAT_BIAS * (heat.clamp(0.0, 1.0) - 0.5);
    let v = d + bias;
    // Keep strictly within [0, 1) so the band edges are total.
    if v >= 1.0 {
        0.999_999_999
    } else {
        v.max(0.0)
    }
}

/// The maximum directional vigor bias the (bounded) heat budget applies to the tectonic/dynamo draw —
/// small enough that the draw still spans all three fork bands on any world (AC-P1-03 reachability),
/// large enough to be a directionally-sensible bias (a hotter interior trends more mobile). PROVISIONAL.
const VIGOR_HEAT_BIAS: f64 = 0.15;

/// Classify the tectonic mode from the vigor signal — the AC-P1-03 three-way fork. The bands partition
/// `[0, 1)` so all three modes are reachable (Stagnant low, Episodic middle, Mobile high).
fn classify_tectonic(vigor: f64) -> TectonicMode {
    if vigor < STAGNANT_CEIL {
        TectonicMode::Stagnant
    } else if vigor < MOBILE_FLOOR {
        TectonicMode::Episodic
    } else {
        TectonicMode::Mobile
    }
}

/// The beat archetype label for a tectonic-mode change — the base band plus the new mode's
/// discriminant, so the beat both signals the fork AND identifies its direction (observable, pinned).
fn tectonic_beat_label(mode: TectonicMode) -> u16 {
    let disc = match mode {
        TectonicMode::Stagnant => 0,
        TectonicMode::Episodic => 1,
        TectonicMode::Mobile => 2,
    };
    TECTONIC_BEAT_BASE + disc
}

/// Read the committed value of one arm of `inv` from the lent [`Reservoirs`] handle (Mi2-correct:
/// reads `arms`, never `next`). Returns `0.0` for an unregistered invariant / out-of-range arm (total,
/// no panic).
fn arm_value(arms: &Reservoirs, inv: Invariant, arm: usize) -> f64 {
    arms.arms(inv)
        .get(arm)
        .map_or(0.0, ages_world::Stock::value)
}

/// Build a host [`EngineSet`] containing ONLY the Interior engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the Interior's
/// `ID` is the in-range, non-duplicated `2` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(InteriorEngine::new())
}

/// Build a host [`EngineSet`] with BOTH the Star (Engine 1) and Interior (Engine 2) engines — the
/// Wave-1 slow-tier pair. Star STAGES the tidal forcing; Interior COMMITS it (D-018 / D-019), so the
/// macro-step's Energy invariant closes end-to-end (AC-P1-01).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1 and 2 are
/// in-range and distinct — surfaced honestly, NF-7).
pub fn star_interior_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(crate::StarEngine::new())?
        .register(InteriorEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_schedule::EpochClass;
    use ages_world::{
        Stock, ANGMOM_ARM_ORBITAL, ANGMOM_ARM_SPIN, ENERGY_ARM_ORBITAL, ENERGY_ARM_SPIN,
    };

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

    fn interior_only() -> EngineSet {
        engine_set().expect("interior id 2 registers")
    }

    fn star_and_interior() -> EngineSet {
        star_interior_set().expect("star+interior register")
    }

    /// A leaked default fixture grid for this engine's ctx-builder — Interior does NOT read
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

    /// Sum of the absolute magnitudes of the Energy arm array (the host's closure basis).
    fn energy_sum(ws: &WorldState) -> f64 {
        ws.energy_arms().iter().map(Stock::value).sum()
    }

    /// Assert the per-invariant Energy sum is conserved to closure tolerance. The host's
    /// `assert_closure` (run inside `step_with`) is the authoritative paired-flux check (it returning
    /// `Ok` already proves closure); this is a sum-level cross-check tolerant of FP SUMMATION order (a
    /// naive `.sum()` of paired legs differs from zero by a few ULPs — that is summation noise, NOT an
    /// unpaired move, which the host already rejected).
    fn assert_energy_conserved(before: f64, after: f64, arms: &[f64]) {
        let mag: f64 = arms.iter().map(|v: &f64| v.abs()).sum();
        // A generous multiple of (ε · Σ|arms|): the Energy arm array is small (a few named reservoirs),
        // so the few-ULP summation residual is bounded by a small constant times the magnitude. The
        // floor lets a zero-magnitude world still allow that residual.
        let tol = f64::EPSILON * mag.max(1.0) * 64.0;
        assert!(
            (before - after).abs() <= tol,
            "Energy sum conserved within tol: before={before} after={after} tol={tol}"
        );
    }

    /// Seed the Energy arms with non-zero quantity so the Interior's moves are OBSERVABLE. Routed
    /// through the only mutation path (`with_reservoirs` + paired transfer): credit orbital + radiogenic
    /// by debiting spin (which legitimately goes negative — positivity is upstream).
    fn seed_energy(ws: &mut WorldState) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Energy,
                ENERGY_ARM_SPIN,
                ENERGY_ARM_ORBITAL,
                100.0,
            )
            .expect("seed orbital");
            arms.transfer_arm(
                Invariant::Energy,
                ENERGY_ARM_SPIN,
                ENERGY_ARM_RADIOGENIC,
                50.0,
            )
            .expect("seed radiogenic");
        });
    }

    /// Stage a deferred Star→Interior tidal forcing on `ws` (as the Star would), so a test can drive
    /// the COMMIT through Interior in a separate firing. Routed through `with_reservoirs`.
    fn stage_tidal(ws: &mut WorldState, amount: f64) {
        ws.with_reservoirs(|_n, arms| {
            arms.accrue_deferred(
                Invariant::Energy,
                ENERGY_ARM_ORBITAL,
                ENERGY_ARM_INTERIOR_THERMAL,
                amount,
            );
        });
    }

    /// Seed the spin / orbital angular-momentum partition (the geophysical obliquity driver) via the
    /// only mutation route, so a test can observe the planet-card obliquity DISCRIMINATE the partition.
    fn seed_angmom_partition(ws: &mut WorldState, spin: f64, orbital: f64) {
        ws.with_reservoirs(|_n, arms| {
            // companion -> spin gives spin_L = +spin (companion goes negative — positivity is upstream).
            let _ = arms.transfer_arm(
                Invariant::AngularMomentum,
                ages_world::ANGMOM_ARM_COMPANION,
                ANGMOM_ARM_SPIN,
                spin,
            );
            let _ = arms.transfer_arm(
                Invariant::AngularMomentum,
                ages_world::ANGMOM_ARM_COMPANION,
                ANGMOM_ARM_ORBITAL,
                orbital,
            );
        });
    }

    #[test]
    fn planet_card_obliquity_discriminates_the_spin_orbital_partition() {
        // PLANET-CARD-SCALARS (D-056/D-062): the planet-card axial obliquity is the Interior-domain
        // (geophysical) framing scalar — it is DERIVED from the committed spin-vs-orbital angular-
        // momentum partition (axial tilt reflects the spin-axis orientation relative to the orbit). Two
        // worlds with a DIFFERENT committed partition yield a DIFFERENT modeled obliquity (the genuine
        // cross-quantity tie, not a hardcoded constant).
        let mut spin_heavy = world(4);
        seed_angmom_partition(&mut spin_heavy, 300.0, 100.0);
        let mut orbit_heavy = world(4);
        seed_angmom_partition(&mut orbit_heavy, 100.0, 300.0);

        let o_spin = ages_world::RenderState::from_committed(&spin_heavy)
            .global
            .planet_card
            .axial_obliquity_deg;
        let o_orbit = ages_world::RenderState::from_committed(&orbit_heavy)
            .global
            .planet_card
            .axial_obliquity_deg;
        assert!(
            o_spin > o_orbit,
            "a spin-heavier partition ⇒ a larger modeled obliquity ({o_spin} vs {o_orbit})"
        );
        assert!((0.0..90.0).contains(&o_spin) && (0.0..90.0).contains(&o_orbit));
    }

    #[test]
    fn interior_firing_does_not_perturb_the_angmom_derived_planet_card_scalars() {
        // PLANET-CARD-SCALARS + D-018 single-writer: Interior is NOT the writer of any AngularMomentum
        // arm (Star is). So an Interior firing leaves the AngularMomentum-DERIVED planet-card scalars
        // (moon_count, obliquity, orbital_period) BYTE-identical — the ownership boundary is observable
        // through the feed. Energy moves (radiogenic/tidal commit) do not touch the spin energy arm
        // either, so day_length is also unchanged.
        let mut prev = world(4);
        seed_angmom_partition(&mut prev, 200.0, 120.0);
        seed_energy(&mut prev);
        let before = ages_world::RenderState::from_committed(&prev)
            .global
            .planet_card;

        let (next, _evs) =
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        let after = ages_world::RenderState::from_committed(&next)
            .global
            .planet_card;

        assert_eq!(before.moon_count, after.moon_count);
        assert_eq!(
            before.axial_obliquity_deg.to_bits(),
            after.axial_obliquity_deg.to_bits(),
            "Interior is not the AngularMomentum writer ⇒ obliquity unchanged"
        );
        assert_eq!(
            before.orbital_period.to_bits(),
            after.orbital_period.to_bits(),
            "Interior is not the AngularMomentum writer ⇒ orbital_period unchanged"
        );
        assert_eq!(
            before.day_length.to_bits(),
            after.day_length.to_bits(),
            "Interior does not touch the spin energy arm ⇒ day_length unchanged"
        );
    }

    #[test]
    fn interior_registers_with_id_two_slow() {
        assert_eq!(InteriorEngine::ID, 2);
        assert_eq!(InteriorEngine::RATE, RateClass::Slow);
        assert!(engine_set().is_ok());
        assert!(star_interior_set().is_ok());
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the three purpose tags reach DISTINCT coordinates and the frozen values are pinned.
        assert_eq!(INTERIOR_TECTONIC, 0);
        assert_eq!(INTERIOR_DYNAMO, 1);
        assert_eq!(INTERIOR_RADIOGENIC, 2);
        let ctx = slow_ctx(TEST_SEED, 1);
        let t = InteriorEngine::addr(&ctx, INTERIOR_TECTONIC);
        let d = InteriorEngine::addr(&ctx, INTERIOR_DYNAMO);
        let r = InteriorEngine::addr(&ctx, INTERIOR_RADIOGENIC);
        let all = [t, d, r];
        for (i, a) in all.iter().enumerate() {
            for b in all.iter().skip(i + 1) {
                assert_ne!(a, b, "purpose coordinates must be distinct");
            }
        }
    }

    #[test]
    fn d019_star_stages_interior_commits_bit_identically_across_firings() {
        // PHASE A end-to-end (D-019 / AC-MR-0d): through `step_with` with BOTH Star + Interior
        // registered, Star (fires first) STAGES a deferred tidal Energy accrual; Interior (fires later,
        // a SEPARATE `with_reservoirs` scope within the SAME macro step) COMMITS it VERBATIM. We prove:
        // (i) the interior-thermal arm GAINED a non-zero amount (the staged forcing reached Interior),
        // (ii) the global Energy sum is conserved (the commit is a paired flux), and
        // (iii) the gain equals the exact staged f64 bit-identically (less nothing — verbatim).
        let mut prev = world(4);
        seed_energy(&mut prev); // gives orbital a stock the Star will stage a fraction of
        let interior_before = prev.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value();
        let e_before = energy_sum(&prev);

        // What does the Star stage this firing? Reconstruct it by running the Star alone and reading the
        // interior-thermal delta committed by Interior is the proof; here we assert the seam end-to-end.
        let (next, _evs) = step_with(
            &prev,
            &schedule(1),
            &star_and_interior(),
            run_ctx(TEST_SEED, 1),
        )
        .expect("Energy closes end-to-end with Star+Interior");

        // Energy closes per transition (the host's per-invariant closure check PASSED) and the global
        // sum is conserved (every flux — Star's tidal orbital→spin + companion, Interior's tidal commit
        // + radiogenic decay — is paired).
        let after_arms: Vec<f64> = next.energy_arms().iter().map(Stock::value).collect();
        assert_energy_conserved(e_before, energy_sum(&next), &after_arms);
        // The staged tidal forcing REACHED interior-thermal (it would be unchanged pre-D-019, since the
        // scope-local ledger dropped Star's accrual). Radiogenic decay also credits interior-thermal,
        // so the arm strictly increased.
        assert!(
            next.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value() > interior_before,
            "interior-thermal gained the staged tidal forcing + radiogenic decay (D-019 seam works)"
        );
        // No deferred entry remains pending (Interior drained the committed ledger).
        let mut leftover = None;
        let mut after = next;
        after.with_reservoirs(|_n, arms| {
            leftover = arms.deferred_amount(
                Invariant::Energy,
                ENERGY_ARM_ORBITAL,
                ENERGY_ARM_INTERIOR_THERMAL,
            );
        });
        assert!(
            leftover.is_none(),
            "the deferred ledger was drained on commit"
        );
    }

    #[test]
    fn interior_commits_a_known_staged_amount_verbatim() {
        // AC-MR-0d bit-identity, isolated: pre-stage an EXACT amount, run Interior ALONE (no radiogenic
        // to confound — un-seeded so radiogenic decay is a fraction of zero == zero), and assert the
        // interior-thermal arm GAINED exactly the staged f64, bit-for-bit.
        let mut prev = world(2);
        let staged = 0.1_f64 + 0.2_f64; // a deliberately non-round f64
        stage_tidal(&mut prev, staged);
        let interior_before = prev.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value();
        let orbital_before = prev.energy_arms()[ENERGY_ARM_ORBITAL].value();

        let (next, _evs) = step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 1))
            .expect("Energy closes");
        // Radiogenic is genesis-zero ⇒ no decay; ONLY the verbatim tidal commit moved quantity.
        assert_eq!(
            (next.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value() - interior_before).to_bits(),
            staged.to_bits(),
            "interior-thermal gained the staged f64 VERBATIM (bit-identical)"
        );
        assert_eq!(
            (orbital_before - next.energy_arms()[ENERGY_ARM_ORBITAL].value()).to_bits(),
            staged.to_bits(),
            "orbital was debited the staged f64 VERBATIM (paired)"
        );
        let after_arms: Vec<f64> = next.energy_arms().iter().map(Stock::value).collect();
        assert_energy_conserved(energy_sum(&prev), energy_sum(&next), &after_arms);
    }

    #[test]
    fn ac_p1_01_energy_closes_per_transition() {
        // AC-P1-01: a step_with run with Star+Interior returns Ok (the host's per-invariant closure
        // check PASSED for Energy) and the global Energy sum is conserved before == after.
        let mut prev = world(8);
        seed_energy(&mut prev);
        let e_before = energy_sum(&prev);
        let (next, _evs) = step_with(
            &prev,
            &schedule(1),
            &star_and_interior(),
            run_ctx(TEST_SEED, 3),
        )
        .expect("closure passes");
        let after_arms: Vec<f64> = next.energy_arms().iter().map(Stock::value).collect();
        assert_energy_conserved(e_before, energy_sum(&next), &after_arms);
    }

    #[test]
    fn radiogenic_decay_is_paired_and_moves_into_interior_thermal() {
        // Interior is the SOLE mover of radiogenic (D-018): with a seeded radiogenic arm, decay moves
        // quantity radiogenic→interior-thermal, paired (sum conserved). No staged tidal here.
        let mut prev = world(2);
        prev.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Energy,
                ENERGY_ARM_SPIN,
                ENERGY_ARM_RADIOGENIC,
                100.0,
            )
            .expect("seed radiogenic");
        });
        let radiogenic_before = prev.energy_arms()[ENERGY_ARM_RADIOGENIC].value();
        let e_before = energy_sum(&prev);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 7)).expect("ok");
        assert!(
            next.energy_arms()[ENERGY_ARM_RADIOGENIC].value() < radiogenic_before,
            "radiogenic decayed"
        );
        assert!(
            next.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value() > 0.0,
            "decay credited interior-thermal"
        );
        let after_arms: Vec<f64> = next.energy_arms().iter().map(Stock::value).collect();
        assert_energy_conserved(e_before, energy_sum(&next), &after_arms);
    }

    #[test]
    fn ac_p1_03_tectonic_fork_all_three_modes_reachable_with_mode_change_beat() {
        // AC-P1-03 (the Interior deliverable): the three-way tectonic fork — Mobile / Stagnant /
        // Episodic — is each reached on a hand-picked seed (PRE-calibration), and a mode-change emits a
        // Beat. We sweep seeds on a fresh (genesis-Stagnant) world and collect which modes appear; all
        // three must be reachable, and the seeds that flip AWAY from the genesis Stagnant baseline emit
        // exactly one tectonic-change Beat.
        let mut seen_mobile = None;
        let mut seen_stagnant = None;
        let mut seen_episodic = None;
        for seed in 0u64..256 {
            let (next, evs) =
                step_with(&world(4), &schedule(1), &interior_only(), run_ctx(seed, 1)).expect("ok");
            match next.tectonic_mode {
                TectonicMode::Mobile if seen_mobile.is_none() => {
                    seen_mobile = Some((seed, evs.clone()));
                }
                TectonicMode::Stagnant if seen_stagnant.is_none() => {
                    seen_stagnant = Some((seed, evs.clone()));
                }
                TectonicMode::Episodic if seen_episodic.is_none() => {
                    seen_episodic = Some((seed, evs.clone()));
                }
                _ => {}
            }
        }
        let (mobile_seed, mobile_evs) = seen_mobile.expect("a seed reaches Mobile (AC-P1-03)");
        let (_stag_seed, _stag_evs) = seen_stagnant.expect("a seed reaches Stagnant (AC-P1-03)");
        let (episodic_seed, episodic_evs) =
            seen_episodic.expect("a seed reaches Episodic (AC-P1-03)");

        // A flip away from the genesis Stagnant baseline emits exactly one tectonic-change Beat with the
        // new mode's label (Mobile and Episodic both differ from the Stagnant genesis default).
        assert!(
            mobile_evs.iter().any(|e| matches!(e, Event::Beat(b)
                if b.archetype_label == tectonic_beat_label(TectonicMode::Mobile))),
            "seed {mobile_seed} flips Stagnant→Mobile and emits a mode-change Beat"
        );
        assert!(
            episodic_evs.iter().any(|e| matches!(e, Event::Beat(b)
                if b.archetype_label == tectonic_beat_label(TectonicMode::Episodic))),
            "seed {episodic_seed} flips Stagnant→Episodic and emits a mode-change Beat"
        );
        // The band classifier itself reaches all three (a direct, calibration-free check).
        assert_eq!(classify_tectonic(0.0), TectonicMode::Stagnant);
        assert_eq!(classify_tectonic(0.5), TectonicMode::Episodic);
        assert_eq!(classify_tectonic(0.99), TectonicMode::Mobile);
    }

    #[test]
    fn episodic_flip_opens_catastrophe_and_raises_activity() {
        // A stiff flip INTO episodic overturn opens a catastrophe and raises activity (D-016
        // contributions). Find an Episodic-reaching seed and assert the committed axes.
        let hit = (0u64..256).find_map(|seed| {
            let (next, _evs) =
                step_with(&world(4), &schedule(1), &interior_only(), run_ctx(seed, 1)).expect("ok");
            (next.tectonic_mode == TectonicMode::Episodic).then_some(next)
        });
        let next = hit.expect("at least one Episodic-reaching seed");
        // D-092: catastrophe_open is now DERIVED from the committed mode — an Episodic flip reads
        // catastrophe_open() == true via the persistent tectonic_mode (no stored latch).
        assert!(next.catastrophe_open(), "episodic flip opens catastrophe");
        assert!(next.activity > 0.0, "a mode flip raises activity");
    }

    #[test]
    fn dynamo_transition_emits_diagnostic() {
        // The dynamo on/off transition emits a Diagnostic. The genesis baseline is Off; find a seed
        // whose dynamo turns On and assert the On diagnostic is emitted.
        let hit = (0u64..256).find_map(|seed| {
            let (next, evs) =
                step_with(&world(4), &schedule(1), &interior_only(), run_ctx(seed, 1)).expect("ok");
            (next.dynamo_state == DynamoState::On).then_some(evs)
        });
        let evs = hit.expect("at least one dynamo-On seed");
        assert!(
            evs.contains(&Event::Diagnostic(Diagnostic {
                code: DYNAMO_ON_CODE
            })),
            "a dynamo On transition emits the On diagnostic"
        );
    }

    #[test]
    fn heat_flux_written_bounded_and_in_band() {
        // The owned heat_flux field is written, finite, and in [0, 1].
        let mut prev = world(5);
        seed_energy(&mut prev);
        let (next, _evs) = step_with(
            &prev,
            &schedule(1),
            &interior_only(),
            run_ctx(TEST_SEED, 10),
        )
        .expect("ok");
        for &v in &next.heat_flux {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "heat_flux band: {v}"
            );
        }
    }

    #[test]
    fn dynamo_field_written_bounded_and_varies_by_latitude_when_dynamo_active() {
        // M7.6 DEPTH-INTERIOR: the per-cell dynamo_field is written, finite, in [0, 1], and (when the
        // global dynamo is vigorous) VARIES across cells by latitude — strongest at the poles (cells 0
        // and n-1), weakest at the equator (the middle). Find an active-dynamo seed on a multi-cell
        // world and assert the band + the pole>equator geometry.
        let mut prev = world(5);
        seed_energy(&mut prev);
        let hit = (0u64..256).find_map(|seed| {
            let (next, _evs) =
                step_with(&prev, &schedule(1), &interior_only(), run_ctx(seed, 1)).expect("ok");
            (next.dynamo_state == DynamoState::On).then_some(next)
        });
        let next = hit.expect("at least one dynamo-On seed");
        for &v in &next.dynamo_field {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "dynamo_field band: {v}"
            );
        }
        // Geometry: a dipole is strongest at the poles, weakest at the equator (n=5 => cell 2 is the
        // equator; cells 0/4 the poles). With an active (positive) field this is a strict inequality.
        let pole = next.dynamo_field[0];
        let equator = next.dynamo_field[2];
        assert!(
            pole > equator,
            "polar field {pole} stronger than equatorial {equator}"
        );
        assert_eq!(
            next.dynamo_field[0].to_bits(),
            next.dynamo_field[4].to_bits(),
            "the two poles are symmetric (lat^2 geometry)"
        );
    }

    #[test]
    fn dynamo_latitude_factor_is_bounded_total_and_pole_peaked() {
        // The latitude-geometry factor is finite, in [DYNAMO_EQUATOR_FACTOR, 1] for every cell, peaks
        // at the poles and bottoms at the equator, and is total on a single-cell world.
        assert_eq!(dynamo_latitude_factor(0, 1), 1.0);
        for n in [2usize, 3, 8, 64] {
            for cell in 0..n {
                let f = dynamo_latitude_factor(cell, n);
                assert!(
                    f.is_finite() && (DYNAMO_EQUATOR_FACTOR..=1.0).contains(&f),
                    "factor band n={n} cell={cell}: {f}"
                );
            }
            // Poles peak at 1; the equator (or near it) is the minimum.
            assert!((dynamo_latitude_factor(0, n) - 1.0).abs() < 1e-12);
            assert!((dynamo_latitude_factor(n - 1, n) - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn ac_p1_05_step_with_is_byte_identical_on_repeat() {
        // AC-P1-05 / AC-P0-01: step_with twice on the same prev+ctx+schedule yields byte-identical
        // (WorldState, Vec<Event>), incl. to_bits() on the moved arms + the written heat_flux.
        let mut prev = world(6);
        seed_energy(&mut prev);
        stage_tidal(&mut prev, 0.123_456_789);
        let set = star_and_interior();
        let a = step_with(&prev, &schedule(2), &set, run_ctx(TEST_SEED, 5)).expect("a");
        let set2 = star_and_interior();
        let b = step_with(&prev, &schedule(2), &set2, run_ctx(TEST_SEED, 5)).expect("b");
        assert_eq!(a.0, b.0, "world states structurally equal");
        assert_eq!(a.1, b.1, "event vectors structurally equal");
        for (x, y) in a.0.heat_flux.iter().zip(&b.0.heat_flux) {
            assert_eq!(x.to_bits(), y.to_bits(), "heat_flux bit-identical");
        }
        for (x, y) in a.0.dynamo_field.iter().zip(&b.0.dynamo_field) {
            assert_eq!(x.to_bits(), y.to_bits(), "dynamo_field bit-identical");
        }
        for (x, y) in a.0.energy_arms().iter().zip(b.0.energy_arms()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "energy bit-identical"
            );
        }
    }

    #[test]
    fn draws_are_time_addressed_distinct_per_macro_tick() {
        // Different macro_tick => different draws (overwhelmingly perturbs the vigor); same => same.
        let prev = world(4);
        // The owned heat_flux at a near-zero arm is dominated by the primordial baseline (tick-stable),
        // so we instead probe the tectonic draw directly across ticks via the committed mode-stream,
        // which IS draw-driven. We assert determinism (same tick reproduces) + that some tick differs.
        let m = |t: u64| {
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, t))
                .expect("ok")
                .0
                .tectonic_mode
        };
        let t1 = m(1);
        assert_eq!(t1, m(1), "same tick reproduces the same mode (determinism)");
        // Across a sweep of ticks, the draw-driven mode is not constant.
        let first = m(0);
        let varies = (1u64..64).any(|t| m(t) != first);
        assert!(
            varies,
            "the time-addressed draw varies the mode across ticks"
        );
    }

    #[test]
    fn totality_zero_cell_world_is_ok() {
        // Degenerate: a 0-cell world writes no heat_flux, moves no quantity (genesis-zero arms),
        // returns Ok. Never panics.
        let prev = world(0);
        let (next, _evs) = step_with(
            &prev,
            &schedule(1),
            &star_and_interior(),
            run_ctx(TEST_SEED, 1),
        )
        .expect("0-cell Ok");
        assert!(next.heat_flux.is_empty());
        assert_eq!(
            energy_sum(&next),
            0.0,
            "genesis-zero arms stay conserved at zero"
        );
    }

    #[test]
    fn genesis_zero_world_conserves_with_zero_fluxes() {
        // An UN-seeded (genesis-zero) world: every tidal/radiogenic move is a fraction of zero == zero,
        // so the run conserves trivially and closure passes (a defensive baseline for AC-P1-01).
        let prev = world(8);
        let (next, _evs) = step_with(
            &prev,
            &schedule(1),
            &star_and_interior(),
            run_ctx(TEST_SEED, 2),
        )
        .expect("closure passes");
        assert_eq!(energy_sum(&next), 0.0);
    }

    #[test]
    fn fires_once_per_macro_regardless_of_n_sub() {
        // Slow tier fires ONCE at macro start: the tidal commit happens exactly once per macro step
        // even at large n_sub (closure still holds; Energy conserved). We stage 0.5 on an OTHERWISE
        // genesis-zero world (radiogenic arm is zero ⇒ no decay to confound the once-only check).
        let mut prev = world(5);
        stage_tidal(&mut prev, 0.5);
        let e_before = energy_sum(&prev);
        let interior_before = prev.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value();
        let (next, _evs) =
            step_with(&prev, &schedule(8), &interior_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        let after_arms: Vec<f64> = next.energy_arms().iter().map(Stock::value).collect();
        assert_energy_conserved(e_before, energy_sum(&next), &after_arms);
        // The staged 0.5 was committed exactly once (interior-thermal gained exactly 0.5, radiogenic
        // genesis-zero so no decay) — not 8 times.
        assert_eq!(
            (next.energy_arms()[ENERGY_ARM_INTERIOR_THERMAL].value() - interior_before).to_bits(),
            0.5_f64.to_bits(),
            "the once-per-macro tidal commit ran exactly once (not per sub-step)"
        );
    }

    /// Sum of the Silicate arm magnitudes (the host's closure basis for the Silicate invariant).
    fn silicate_sum(ws: &WorldState) -> f64 {
        ws.silicate_arms().iter().map(Stock::value).sum()
    }

    /// Seed the Silicate mantle budget so the felsic-differentiation move is OBSERVABLE. Routed through
    /// the only mutation path (`with_reservoirs` + paired transfer): credit the mantle budget by
    /// debiting the continental-crust arm (which legitimately goes negative — positivity is upstream;
    /// the genesis endowment seeds the budget positive without a paired debit, this is a test fixture).
    fn seed_silicate_budget(ws: &mut WorldState, amount: f64) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                SILICATE_INVARIANT,
                ages_world::SILICATE_ARM_CONTINENTAL_CRUST,
                SILICATE_ARM_MANTLE_BUDGET,
                amount,
            )
            .expect("seed mantle budget");
        });
    }

    #[test]
    fn felsic_differentiation_neutral_rate_moves_no_silicate_byte_identical() {
        // OD-7: at the NEUTRAL differentiation_rate (0.0 — the with_dims default) the felsic flux is a
        // fraction of zero == zero, so NO silicate moves and BOTH Silicate arms stay byte-identical.
        let mut prev = world(4);
        // Even WITH a non-zero mantle budget, a zero rate moves nothing.
        seed_silicate_budget(&mut prev, 100.0);
        let mantle_before = prev.silicate_arms()[SILICATE_ARM_MANTLE_BUDGET].value();
        let crust_before = prev.silicate_arms()[SILICATE_ARM_CONTINENTAL_CRUST].value();
        assert_eq!(prev.differentiation_rate.to_bits(), 0.0f64.to_bits());
        let (next, _evs) =
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert_eq!(
            next.silicate_arms()[SILICATE_ARM_MANTLE_BUDGET]
                .value()
                .to_bits(),
            mantle_before.to_bits(),
            "neutral rate ⇒ mantle budget unmoved (OD-7)"
        );
        assert_eq!(
            next.silicate_arms()[SILICATE_ARM_CONTINENTAL_CRUST]
                .value()
                .to_bits(),
            crust_before.to_bits(),
            "neutral rate ⇒ continental crust unmoved (OD-7)"
        );
    }

    #[test]
    fn felsic_differentiation_grows_crust_paired_and_conserved() {
        // M7.6 DEPTH-INTERIOR: with a non-zero differentiation_rate the felsic flux moves silicate mass
        // mantle→continental-crust, PAIRED (the Silicate total is conserved), so the crust GROWS and the
        // mantle budget shrinks by the SAME amount.
        let mut prev = world(4);
        seed_silicate_budget(&mut prev, 100.0);
        prev.differentiation_rate = 0.01; // the civ_rich rate
        let mantle_before = prev.silicate_arms()[SILICATE_ARM_MANTLE_BUDGET].value();
        let crust_before = prev.silicate_arms()[SILICATE_ARM_CONTINENTAL_CRUST].value();
        let s_before = silicate_sum(&prev);

        let (next, _evs) =
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        let mantle_after = next.silicate_arms()[SILICATE_ARM_MANTLE_BUDGET].value();
        let crust_after = next.silicate_arms()[SILICATE_ARM_CONTINENTAL_CRUST].value();

        assert!(
            crust_after > crust_before,
            "felsic differentiation grows the crust"
        );
        assert!(mantle_after < mantle_before, "the mantle budget is debited");
        // Paired: the crust gained exactly what the mantle lost (bit-identical legs).
        assert_eq!(
            (crust_after - crust_before).to_bits(),
            (mantle_before - mantle_after).to_bits(),
            "crust gain == mantle loss (paired flux)"
        );
        // The Silicate total is conserved (the host's per-invariant closure check PASSED for Silicate;
        // this is a sum-level cross-check tolerant of FP summation order).
        let after_arms: Vec<f64> = next.silicate_arms().iter().map(Stock::value).collect();
        let mag: f64 = after_arms.iter().map(|v| v.abs()).sum();
        let tol = f64::EPSILON * mag.max(1.0) * 64.0;
        assert!(
            (s_before - silicate_sum(&next)).abs() <= tol,
            "Silicate total conserved: before={s_before} after={}",
            silicate_sum(&next)
        );
    }

    #[test]
    fn genesis_zero_silicate_world_conserves_with_zero_felsic_flux() {
        // A genesis-zero Silicate world (no mantle budget) at a NON-zero rate: the felsic amount is a
        // fraction of zero == zero, so the run conserves trivially (a defensive baseline).
        let mut prev = world(8);
        prev.differentiation_rate = 0.5;
        let (next, _evs) =
            step_with(&prev, &schedule(1), &interior_only(), run_ctx(TEST_SEED, 2)).expect("ok");
        assert_eq!(silicate_sum(&next), 0.0, "genesis-zero Silicate stays zero");
    }

    #[test]
    fn heat_budget_and_vigor_are_total_and_bounded() {
        // The heat budget + vigor maps are total, finite, and in band for edge inputs (incl. negative
        // / non-finite), never panicking.
        for it in [-5.0, 0.0, 0.5, 1e9, f64::NAN, f64::INFINITY] {
            for rad in [-1.0, 0.0, 100.0, f64::NAN] {
                let h = heat_budget(it, rad);
                assert!(
                    h.is_finite() && (0.0..1.0).contains(&h),
                    "heat_budget({it},{rad})={h}"
                );
            }
        }
        for heat in [0.0, 0.5, 1.0] {
            for d in [0.0, 0.5, 0.999, f64::NAN] {
                let v = vigor(heat, d);
                assert!(
                    v.is_finite() && (0.0..1.0).contains(&v),
                    "vigor({heat},{d})={v}"
                );
            }
        }
    }
}
