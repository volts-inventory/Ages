//! Engine 4 — the **Geology — deep (Slow)** sub-component, BACKLOG `P1-GEOLOGY-DEEP`, ARCHITECTURE
//! §4.2 / D-018. Engine number 4; the DEEP (slow-tier) half of the dual-tier Geology family (the
//! SURFACE intermediate half is `P1-GEOLOGY-SURFACE`, a SEPARATE `Engine` impl with its OWN distinct
//! ID — OQ-P1-B / D-018).
//!
//! It READS the committed deep (mantle) volatile/carbon/nitrogen arms from `prev` / `arms`, the
//! Interior [`WorldState::tectonic_mode`], and `ctx`. It WRITES its OWNED diagnostic `SoA` scalar
//! fields ([`WorldState::deep_volatile_inventory`], [`WorldState::mineral_inventory`]). It MOVES
//! conserved quantity ONLY by COMMITTING the cross-tier DEFERRED transfers the (intermediate) Geology
//! SURFACE sub-component accrues over the macro-step's fine sub-steps — via
//! [`Reservoirs::commit_deferred`] on [`Invariant::Carbon`] (crust ↔ mantle-carbonate),
//! [`Invariant::Nitrogen`] (crustal ↔ mantle), and the DEEP [`Invariant::Volatile`]
//! ([`DEEP_VOLATILE_INVARIANT`], `SpeciesId(1)`, surface ↔ mantle). Each committed move transfers the
//! fine-tier accumulator's stored `f64` VERBATIM (one binding both legs ⇒ BIT-IDENTICAL, AC-MR-0d),
//! and every committed move is PAIRED ⇒ those invariants close per transition (AC-P1-01). It EMITS a
//! [`Event::Beat`] on a LIP / large impact (a catastrophe source — it arms `catastrophe_impact_ttl` /
//! raises `activity`; D-092). It NEVER panics — degenerate worlds (no cells, empty/absent ledger, genesis-zero
//! arms) are total no-ops returning `Ok(())` (NF-7).
//!
//! # The AC-MR-0d bit-identity COMMIT role (the task's central deliverable)
//!
//! The deep slow tier is the SOLE COMMITTER of the cross-tier deferred ledger. The fine SURFACE tier
//! ACCRUES an integrated `f64` over `N_sub` sub-steps via [`Reservoirs::accrue_deferred`] (storing ONE
//! scalar per `(inv, from, to)` triple); the deep tier — firing ONCE at macro-step start — COMMITS that
//! EXACT stored `f64` VERBATIM via [`Reservoirs::commit_deferred`] (the stored amount feeds BOTH legs of
//! the paired [`ages_conserve::transfer`]). The slow-tier debit therefore EQUALS the fine-tier
//! accumulator's stored amount BIT-IDENTICALLY (`to_bits()`), the credit is its exact negation, and the
//! ledger entry is drained on commit (no double-spend). The amount is NEVER re-derived from arm states
//! (that would break bit-identity via `canonical_sum` ordering — ARCHITECTURE §4 M3). This is de-risked
//! FIRST, against a SYNTHETIC surface accumulator (a test-only step that accrues a known amount), BEFORE
//! the real `P1-GEOLOGY-SURFACE` accruer exists (the task's explicit ask).
//!
//! # Single-writer ownership (D-018)
//!
//! Geology-deep COMMITS the cross-tier deferred Carbon/Nitrogen/deep-Volatile transfers (the documented
//! commit role) — it does NOT independently move the surface's intra-tier arms (the SURFACE sub-component
//! does that next task, accruing the deferred amount the deep tier then commits). It NEVER calls
//! `transfer_arm` directly on any conserved invariant; its ONLY conserved-quantity route is
//! `commit_deferred`. It NEVER touches Energy/AngularMomentum (Star/Interior), the Climate Volatile
//! escape arm (`SpeciesId(0)`, distinct from the deep `SpeciesId(1)`), Phosphorus/Redox/Population
//! (Geology-surface / Life). Its owned `SoA` diagnostic fields hold NO conserved quantity, so they are
//! freely written.
//!
//! # The Volatile arm-index coordination with Climate (no collision)
//!
//! Climate registered a `Volatile(SpeciesId(0))` escape arm (atmosphere ↔ escape-to-space). The deep
//! sub-component uses [`DEEP_VOLATILE_INVARIANT`] = `Volatile(SpeciesId(1))` — a DISTINCT `Invariant`
//! value ⇒ a DISTINCT registry entry ⇒ a DISTINCT per-transition closure check, with NO shared arm and
//! NO second writer. The two invariants never alias.
//!
//! # Honest scope (D-001): P1 STRUCTURE, not P5 calibration
//!
//! The deep sub-component's quantity moves are ENTIRELY the bit-identical commits of the surface tier's
//! accruals (no independent flux this wave — the surface accruer lands next task). The owned diagnostic
//! `SoA` writes (deep volatile / mineral inventory) are QUALITATIVE / placeholder-grade, DIRECTIONALLY
//! sensible (a fuller mantle volatile arm ⇒ a higher deep-volatile inventory; a fuller mantle-carbonate
//! arm ⇒ more crystallized deep mineral), bounded, and RATIONAL only (NO `exp`/`log`/`powf`/transcendental,
//! NO `mul_add`) for per-build FP determinism (NF-1). The LIP/impact catastrophe is a draw-gated
//! qualitative event whose threshold is PROVISIONAL (D-006). The point of this wave is the STRUCTURE +
//! the de-risked AC-MR-0d bit-identity commit — all bit-deterministic per build.
//!
//! # Time-addressed draws (D-014, AC-P0-04)
//!
//! Every draw is a pure function of a [`DrawAddr`] built from `ctx` + this engine's id + a DISTINCT,
//! FROZEN `purpose_tag` per draw purpose. The enum→`u16` mapping is pinned as explicit consts so a
//! reorder can never perturb a draw.

use ages_engine::{Engine, EngineSet, EngineSetError, RateClass, Reservoirs, StepCtx};
use ages_numerics::{draw_u64, draw_unit, DrawAddr};
use ages_schedule::Schedule;
use ages_world::{
    BeatKind, Event, Invariant, StepError, TectonicMode, WorldState, DEEP_VOLATILE_ARM_MANTLE,
    DEEP_VOLATILE_INVARIANT, NITROGEN_ARM_MANTLE,
};

/// The engine number (`1..=12`). The Geology-deep sub-component is canonical Engine 4 (ARCHITECTURE
/// §4.2). The dual-tier Geology family uses TWO distinct IDs (OQ-P1-B / D-018): DEEP = `4` (Slow); the
/// SURFACE intermediate half (`P1-GEOLOGY-SURFACE`) and Life take their OWN distinct unused IDs in
/// `1..=12` in their tasks. [`EngineSet::register`] enforces ID uniqueness — surface/Life must NOT
/// collide with `4`.
const GEOLOGY_DEEP_ENGINE_ID: u8 = 4;

// --- Frozen `purpose_tag` consts (AC-P0-04). Each draw purpose gets its OWN distinct coordinate so
//     inserting/removing/reordering one draw perturbs no other. The enum→u16 mapping is FROZEN: the
//     explicit values below are pinned forever (a draw-schema bump, not a silent reorder, is the only
//     way to change them) so the same `(build, seed, cells)` is byte-identical. ---

/// `purpose_tag` for the LIP / large-impact draw (gates the catastrophe Beat; sizes its label).
const GEODEEP_LIP: u16 = 0;
/// `purpose_tag` for the deep-outgassing draw (modulates the owned deep-volatile inventory shaping).
const GEODEEP_OUTGAS: u16 = 1;

// --- Provisional qualitative-physics constants (D-006). DIRECTIONALLY sensible, NOT P5-calibrated.
//     RATIONAL only (NO transcendental / mul_add — NF-1). ---

/// The LIP / large-impact trigger threshold on the per-firing impact draw in `[0, 1)`: a draw at or
/// above this fires a catastrophe Beat (a rare, stiff resurfacing/impact event). PROVISIONAL band edge
/// (chosen so the event is REACHABLE on a seed sweep pre-calibration, yet rare per firing). A mobile /
/// episodic interior is MORE prone (lower effective threshold) — tectonic vigor biases it.
///
/// TUNED UP for quiescent-span reachability (D-022 / P1-QUIESCENCE-TUNE). The old `0.85` (≈15 % per
/// firing on a stagnant interior, ≈30 % on an active one) made the LIP catastrophe fire on almost every
/// seed within a few macro steps, contributing — alongside the Climate and Interior sources — to
/// EVERY-seed tipping and thus no reachable quiescent span (blocking AC-P1-01 / full-set AC-P1-04).
/// Raised to `0.993` (≈0.7 % per firing on a stagnant interior) so the LIP stays a draw-gated,
/// deterministic, REACHABLE catastrophe (AC-P1-03 — a seed sweep still fires it) but rare enough that a
/// meaningful fraction of seeds keep a long quiescent span. PROVISIONAL (D-006; final at P5).
const LIP_THRESHOLD: f64 = 0.993;
/// The downward bias a tectonically-active (Mobile / Episodic) interior applies to the LIP threshold
/// (an active mantle outgasses / resurfaces more — LIPs are more likely). Bounded; rational. Lowered
/// from `0.15` to `0.005` alongside the higher `LIP_THRESHOLD` (D-022) so even an active interior keeps
/// the per-firing LIP probability low (≈1.2 %) while preserving the directional ordering (active >
/// stagnant). PROVISIONAL.
const LIP_TECTONIC_BIAS: f64 = 0.005;

/// The fraction of the (bounded) mantle-volatile signal the deep-outgassing draw modulates into the
/// owned `deep_volatile_inventory` shaping. A small bounded share — the inventory is a DIAGNOSTIC
/// projection, NOT a conserved move. PROVISIONAL.
const OUTGAS_SHAPE_FRACTION: f64 = 0.25;

/// The LIP/impact catastrophe Beat archetype-label band (a small label space; the exact label carries a
/// time-addressed draw within the band so the Beat is observable AND varies, like the Star pacemaker).
const LIP_BEAT_BASE: u16 = 0x7D00;
/// The LIP beat-label span (the label is `LIP_BEAT_BASE + draw % LIP_BEAT_LABELS`, in `[0, 16)`).
const LIP_BEAT_LABELS: u64 = 16;

/// The activity contribution a LIP/impact catastrophe adds (a stiff resurfacing transient raises the
/// committed activity axis — D-016). Bounded to `[0, 1]` after the add. PROVISIONAL.
const LIP_ACTIVITY_BUMP: f64 = 0.5;

/// Engine 4 — the Geology-deep sub-component (ARCHITECTURE §4.2). ZERO-SIZED: all run coordinates arrive
/// per-firing in the [`StepCtx`] the host threads into [`Engine::advance`] (D-014).
///
/// Build one with [`GeologyDeepEngine::new`], then register it into a host [`EngineSet`] (directly, or
/// via [`engine_set`] / alongside Star + Interior + Climate via [`full_geology_deep_set`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GeologyDeepEngine;

impl GeologyDeepEngine {
    /// Build the Geology-deep engine (zero-sized — all run coordinates arrive via [`StepCtx`]).
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The base per-firing [`DrawAddr`] (cell 0, purpose 0); callers vary `purpose_tag` from here to
    /// reach DISTINCT coordinates (the deep sub-component's draws are global / once-per-firing, not
    /// per-cell — it fires once at macro start).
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

impl Engine for GeologyDeepEngine {
    /// Engine number `4` — the Geology-deep sub-component (ARCHITECTURE §4.2). The dual-tier Geology
    /// family's DEEP (slow) ID (OQ-P1-B / D-018); surface/Life take their own distinct IDs.
    const ID: u8 = GEOLOGY_DEEP_ENGINE_ID;
    /// Slow tier: the deep sub-component fires ONCE at macro-step start (ARCHITECTURE §3.6 / §4.2) — so
    /// the cross-tier deferred commit happens exactly once per macro step (the bit-identical match of
    /// the fine tier's `N_sub` accruals), NOT per fine sub-step.
    const RATE: RateClass = RateClass::Slow;

    /// Advance one slow-tier firing (ARCHITECTURE §4.2):
    ///
    /// 1. MOVE conserved quantity: COMMIT the cross-tier DEFERRED transfers the SURFACE tier accrued —
    ///    [`Reservoirs::commit_deferred`] on [`Invariant::Carbon`] / [`Invariant::Nitrogen`] / the deep
    ///    [`Invariant::Volatile`] ([`DEEP_VOLATILE_INVARIANT`]). Each transfers the stored `f64`
    ///    VERBATIM (AC-MR-0d bit-identity), paired ⇒ those invariants close per transition (AC-P1-01).
    /// 2. WRITE the owned diagnostic `SoA` fields (`deep_volatile_inventory`, `mineral_inventory`) from
    ///    the POST-commit committed mantle arms (read via `arms` — Mi2) + a time-addressed outgassing
    ///    draw. Bounded, rational, NON-conserved projections.
    /// 3. EMIT a [`Event::Beat`] on a LIP / large impact (a catastrophe source) — gated by a
    ///    time-addressed draw biased by the Interior tectonic mode; on fire it arms the brief
    ///    `catastrophe_impact_ttl` window (D-092) and raises `activity` (D-016).
    ///
    /// # Totality (NF-7)
    ///
    /// A `0`-cell world writes no `SoA` fields but still commits the (global) deferred ledger and may
    /// emit the LIP Beat. An empty/absent ledger commits nothing (a total no-op). Any
    /// [`ages_world::CellTransferError`] from a commit is a total no-op for that flux (NOT a
    /// [`StepError`] — "nothing to commit" is not a kernel failure). The function NEVER panics.
    ///
    /// # Mid-advance read rule (Mi2)
    ///
    /// Committed reservoir state is read via `arms.arms(..)` (the detached, lent handle), NEVER via
    /// `next`'s arm arrays (empty inside `with_reservoirs`). The tectonic mode is read from `prev`'s
    /// committed value; the owned scalar fields are written into `next`.
    fn advance(
        &self,
        ctx: &StepCtx,
        prev: &WorldState,
        next: &mut WorldState,
        arms: &mut Reservoirs,
        _sched: &Schedule,
        evs: &mut Vec<Event>,
    ) -> Result<(), StepError> {
        // --- 1. Conserved moves: COMMIT the cross-tier deferred Carbon/Nitrogen/deep-Volatile transfers
        //     the SURFACE tier accrued, each VERBATIM (AC-MR-0d). This is the SOLE conserved-quantity
        //     route (single-writer commit role — D-018): the deep tier NEVER calls `transfer_arm`
        //     directly. On a world where the surface did not accrue, each commit drains nothing — a
        //     total no-op. Every committed entry is a CLOSED paired flux ⇒ Carbon/Nitrogen/deep-Volatile
        //     close by construction (the engine runs no closure check — the host does, after the
        //     committed transition). ---
        commit_cross_tier_deferred(arms);

        // --- 2. Owned diagnostic `SoA` writes from the POST-commit committed mantle arms (Mi2: read
        //     `arms`, never `next`). A time-addressed outgassing draw modulates the deep-volatile
        //     inventory shaping. Bounded / rational / NON-conserved. ---
        let mantle_volatile = arm_value(arms, DEEP_VOLATILE_INVARIANT, DEEP_VOLATILE_ARM_MANTLE);
        let mantle_nitrogen = arm_value(arms, Invariant::Nitrogen, NITROGEN_ARM_MANTLE);
        let mantle_carbonate = arm_value(
            arms,
            Invariant::Carbon,
            ages_world::CARBON_ARM_MANTLE_CARBONATE,
        );
        let outgas = draw_unit(Self::addr(ctx, GEODEEP_OUTGAS));
        let deep_volatile = deep_volatile_inventory(mantle_volatile, outgas);
        let mineral = mineral_inventory(mantle_carbonate, mantle_nitrogen);
        write_owned_fields(next, deep_volatile, mineral);

        // --- 3. LIP / large-impact catastrophe (a catastrophe SOURCE — ARCHITECTURE §4.2). A
        //     time-addressed impact draw, biased DOWN (more likely) by an active interior, gates a rare
        //     stiff event: a Beat + the committed activity axis (D-016) + the EPISODIC impact TTL. The
        //     tectonic mode is read from `prev` (read-old). ---
        //
        // D-092 (episodic catastrophe / the D-091 stuck-flag fix): the geology impact is the one
        // INSTANTANEOUS catastrophe source (climate/interior are PERSISTENT modes the accessor reads
        // directly), so it carries a short committed TTL window instead of a latch. DECREMENT the TTL
        // FIRST — `saturating_sub(1)` decays a prior impact toward 0 (the catastrophe CLOSES when the
        // afterglow ends) — THEN the LIP gate RE-ARMS it to 1 if it fires (a fresh impact overrides the
        // decrement). So a firing tick ends at ttl == 1 ("crossing in progress"), a non-firing tick
        // decays toward 0. N == 1 is a single stiff macro-tick; N is the lone afterglow calibration lever.
        next.catastrophe_impact_ttl = prev.catastrophe_impact_ttl.saturating_sub(1);
        let lip_draw = draw_unit(Self::addr(ctx, GEODEEP_LIP));
        if lip_fires(lip_draw, prev.tectonic_mode) {
            evs.push(Event::Beat(BeatKind::at(
                lip_beat_label(Self::addr(ctx, GEODEEP_LIP)),
                ctx.macro_tick,
            )));
            // A LIP / large impact is a stiff resurfacing/impact catastrophe (D-016): arm the brief
            // impact TTL (re-arming over the decrement above) and raise the committed activity axis.
            // Bounded to [0, 1].
            next.catastrophe_impact_ttl = 1;
            next.activity = (prev.activity + LIP_ACTIVITY_BUMP).clamp(0.0, 1.0);
        }

        Ok(())
    }
}

/// COMMIT the cross-tier DEFERRED transfers the SURFACE tier accrued — the SOLE conserved-quantity route
/// the deep sub-component owns (the documented commit role, D-018). Each [`Reservoirs::commit_deferred`]
/// transfers the fine-tier accumulator's stored `f64` VERBATIM (one binding, both legs → BIT-IDENTICAL,
/// AC-MR-0d) and drains the committed ledger entries. On a world where the surface did not accrue, each
/// commit drains nothing — a total no-op (NF-7). Any [`ages_world::CellTransferError`] is a TOTAL no-op
/// for that flux — never a `StepError` ("nothing to commit" is not a kernel failure).
///
/// Carbon (crust ↔ mantle-carbonate), Nitrogen (crustal ↔ mantle), and the DEEP Volatile
/// ([`DEEP_VOLATILE_INVARIANT`] = `SpeciesId(1)`, surface ↔ mantle). The deep Volatile species is
/// DISTINCT from Climate's `SpeciesId(0)` escape arm, so committing it touches a SEPARATE registry entry
/// and never aliases Climate's arm.
fn commit_cross_tier_deferred(arms: &mut Reservoirs) {
    let _ = arms.commit_deferred(Invariant::Carbon);
    let _ = arms.commit_deferred(Invariant::Nitrogen);
    let _ = arms.commit_deferred(DEEP_VOLATILE_INVARIANT);
}

/// Write the deep sub-component's owned diagnostic `SoA` fields (uniform across cells this wave;
/// PROVISIONAL). A `0`-cell world is a total no-op. Both values are pre-bounded to `[0, 1]`.
fn write_owned_fields(next: &mut WorldState, deep_volatile: f64, mineral: f64) {
    let dv = clamp_unit(deep_volatile);
    let m = clamp_unit(mineral);
    for cell in 0..next.n_cells {
        next.deep_volatile_inventory[cell] = dv;
        next.mineral_inventory[cell] = m;
    }
}

/// The owned deep-volatile inventory diagnostic: a bounded rational saturation of the committed mantle
/// volatile arm, modulated by a per-firing outgassing draw. NON-conserved (a render/diagnostic
/// projection — the conserved quantity lives in the deep Volatile arm). RATIONAL only (NO transcendental
/// — NF-1). Always finite, in `[0, 1]`.
fn deep_volatile_inventory(mantle_volatile: f64, outgas_draw: f64) -> f64 {
    let v = finite_nonneg(mantle_volatile);
    // A monotone saturation x/(1+x) of the mantle volatile content, shaped down a bounded fraction by
    // the (finite) outgassing draw (more outgassing ⇒ a slightly lower retained deep inventory).
    let saturated = v / (1.0 + v);
    let d = if outgas_draw.is_finite() {
        outgas_draw.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let shaped = saturated * (1.0 - OUTGAS_SHAPE_FRACTION * d);
    clamp_unit(shaped)
}

/// The owned deep-mineral inventory diagnostic: a bounded rational saturation of the committed
/// mantle-carbonate + a small mantle-nitrogen share (crystallized deep stocks). NON-conserved. RATIONAL
/// only. Always finite, in `[0, 1]`.
fn mineral_inventory(mantle_carbonate: f64, mantle_nitrogen: f64) -> f64 {
    let c = finite_nonneg(mantle_carbonate);
    let n = finite_nonneg(mantle_nitrogen);
    let x = c + 0.2 * n;
    clamp_unit(x / (1.0 + x))
}

/// Whether a LIP / large impact fires this firing: the per-firing impact draw at or above the
/// (tectonically-biased) threshold. An active interior (Mobile / Episodic) lowers the effective
/// threshold (more outgassing / resurfacing ⇒ more likely). Total / finite: a non-finite draw does not
/// fire (defensive — the committed draw is always finite).
fn lip_fires(draw: f64, mode: TectonicMode) -> bool {
    if !draw.is_finite() {
        return false;
    }
    let bias = match mode {
        // A vigorously-convecting (mobile) or episodically-overturning interior is more LIP-prone.
        TectonicMode::Mobile | TectonicMode::Episodic => LIP_TECTONIC_BIAS,
        TectonicMode::Stagnant => 0.0,
    };
    // The effective threshold drops by the bias (more likely); clamped into [0, 1].
    let threshold = (LIP_THRESHOLD - bias).clamp(0.0, 1.0);
    draw >= threshold
}

/// The LIP/impact catastrophe Beat archetype label — the base band plus a time-addressed draw within the
/// band, so the Beat is observable AND varies per firing (like the Star pacemaker), pinned to the band.
fn lip_beat_label(addr: DrawAddr) -> u16 {
    // `draw_u64 % LIP_BEAT_LABELS` is in [0, 16), so the `u16` cast is lossless.
    let v = draw_u64(addr) % LIP_BEAT_LABELS;
    // The base + a value in [0, 16) stays well within u16; the cast cannot truncate.
    LIP_BEAT_BASE + u16::try_from(v).unwrap_or(0)
}

/// Read the committed value of one arm of `inv` from the lent [`Reservoirs`] handle (Mi2-correct: reads
/// `arms`, never `next`). Returns `0.0` for an unregistered invariant / out-of-range arm (total, no panic).
fn arm_value(arms: &Reservoirs, inv: Invariant, arm: usize) -> f64 {
    arms.arms(inv)
        .get(arm)
        .map_or(0.0, ages_world::Stock::value)
}

/// Map any input to a finite, non-negative value (`NaN`/`∞` → `0.0`). Keeps the qualitative rational
/// maps TOTAL (NF-7) — an infinite input must not produce a `NaN` ratio.
fn finite_nonneg(x: f64) -> f64 {
    if x.is_finite() {
        x.max(0.0)
    } else {
        0.0
    }
}

/// Clamp a value into the finite band `[0, 1]` (the owned diagnostic fields are always bounded/finite).
/// A non-finite input maps to `0.0` (defensive — the maps already bound it).
fn clamp_unit(x: f64) -> f64 {
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Build a host [`EngineSet`] containing ONLY the Geology-deep engine.
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (it cannot trigger here — the engine's
/// `ID` is the in-range, non-duplicated `4` — but the result is surfaced honestly, NF-7).
pub fn engine_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new().register(GeologyDeepEngine::new())
}

/// Build a host [`EngineSet`] with the Star (1), Interior (2), Climate (3), and Geology-deep (4)
/// engines — the Wave-2 slow + intermediate + deep set. Star/Interior drive Energy; Climate drives the
/// surface balance + Volatile escape; Geology-deep COMMITS the cross-tier Carbon/Nitrogen/deep-Volatile
/// deferred transfers (so those invariants close end-to-end across the boundary — AC-MR-0d / AC-P1-01).
///
/// # Errors
///
/// Returns the [`EngineSetError`] from [`EngineSet::register`] (cannot trigger — IDs 1/2/3/4 are
/// in-range and distinct — surfaced honestly, NF-7).
pub fn full_geology_deep_set() -> Result<EngineSet, EngineSetError> {
    EngineSet::new()
        .register(crate::StarEngine::new())?
        .register(crate::InteriorEngine::new())?
        .register(crate::ClimateEngine::new())?
        .register(GeologyDeepEngine::new())
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_engine::{step_with, RunCtx};
    use ages_numerics::SLOW_TIER_SENTINEL;
    use ages_schedule::EpochClass;
    use ages_world::{
        Stock, CARBON_ARM_COUNT, CARBON_ARM_CRUST, CARBON_ARM_MANTLE_CARBONATE,
        DEEP_VOLATILE_ARM_COUNT, DEEP_VOLATILE_ARM_SURFACE, NITROGEN_ARM_COUNT, NITROGEN_ARM_CRUST,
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

    fn deep_only() -> EngineSet {
        engine_set().expect("geology-deep id 4 registers")
    }

    fn full_set() -> EngineSet {
        full_geology_deep_set().expect("star+interior+climate+geology-deep register")
    }

    /// A leaked default fixture grid for this engine's ctx-builder — `GeologyDeep` does NOT read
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
            sub_step_coord: SLOW_TIER_SENTINEL,
            dt: 1.0,
            grid: fixture_grid(),
        }
    }

    /// Sum of the values of an invariant's arm array (the host's closure basis), read from committed
    /// `WorldState` via its accessor.
    fn carbon_sum(ws: &WorldState) -> f64 {
        ws.carbon_arms().iter().map(Stock::value).sum()
    }
    fn nitrogen_sum(ws: &WorldState) -> f64 {
        ws.nitrogen_arms().iter().map(Stock::value).sum()
    }
    fn deep_volatile_sum(ws: &WorldState) -> f64 {
        ws.deep_volatile_arms().iter().map(Stock::value).sum()
    }
    fn energy_sum(ws: &WorldState) -> f64 {
        ws.energy_arms().iter().map(Stock::value).sum()
    }

    /// A test-only SYNTHETIC SURFACE accrual step: as the real (intermediate) Geology-surface tier
    /// WILL, accrue an integrated `f64` into the PERSISTED deferred ledger over `n_sub` equal sub-step
    /// shares for a `(inv, from, to)` triple. Routed through `with_reservoirs` (the only path), so the
    /// accrual SURVIVES to the deep tier's separate commit firing (D-019). Returns the EXACT stored
    /// scalar the deep tier will commit (read back from the ledger), so the test can assert bit-identity.
    fn synthetic_surface_accrue(
        ws: &mut WorldState,
        inv: Invariant,
        from: usize,
        to: usize,
        total: f64,
        n_sub: u32,
    ) -> f64 {
        let share = total / f64::from(n_sub.max(1));
        let mut stored = 0.0;
        ws.with_reservoirs(|_n, arms| {
            for _ in 0..n_sub.max(1) {
                arms.accrue_deferred(inv, from, to, share);
            }
            stored = arms
                .deferred_amount(inv, from, to)
                .expect("the synthetic surface accrual recorded a ledger entry");
        });
        stored
    }

    /// Seed an arm array with non-zero quantity so a commit's debit is OBSERVABLE without going negative
    /// in a way that confounds the read-back (positivity is upstream, but a positive source is clearer).
    /// Routed through the only mutation path: credit the `to` arm by debiting the `from` arm's pair.
    fn seed_arm(ws: &mut WorldState, inv: Invariant, from: usize, to: usize, amount: f64) {
        ws.with_reservoirs(|_n, arms| {
            arms.transfer_arm(inv, from, to, amount).expect("seed arm");
        });
    }

    #[test]
    fn geology_deep_registers_with_id_four_slow() {
        assert_eq!(GeologyDeepEngine::ID, 4);
        assert_eq!(GeologyDeepEngine::RATE, RateClass::Slow);
        assert!(engine_set().is_ok());
        assert!(full_geology_deep_set().is_ok());
        // The arm arrays the substrate registered have the documented shapes. NOTE (stale-test update
        // flagged by P1-GEOLOGY-SURFACE): the Carbon arm grew from 2 → 5 when the surface sub-component
        // appended its three surface cells (ATM_CO2/BURIED_ORGANIC/BIOMASS) to the SHARED Carbon arm;
        // deep still owns the CRUST/MANTLE_CARBONATE cells (indices 0/1, unchanged). Nitrogen/deep-Vol
        // are unchanged (deep-only).
        assert_eq!(CARBON_ARM_COUNT, 5);
        assert_eq!(NITROGEN_ARM_COUNT, 2);
        assert_eq!(DEEP_VOLATILE_ARM_COUNT, 2);
    }

    #[test]
    fn purpose_tags_are_frozen_and_distinct() {
        // AC-P0-04: the two purpose tags reach DISTINCT coordinates and the frozen values are pinned.
        assert_eq!(GEODEEP_LIP, 0);
        assert_eq!(GEODEEP_OUTGAS, 1);
        let ctx = slow_ctx(TEST_SEED, 1);
        let lip = GeologyDeepEngine::addr(&ctx, GEODEEP_LIP);
        let outgas = GeologyDeepEngine::addr(&ctx, GEODEEP_OUTGAS);
        assert_ne!(lip, outgas, "purpose coordinates must be distinct");
    }

    #[test]
    fn the_deep_volatile_species_does_not_collide_with_climate() {
        // The Volatile arm-index coordination with Climate (the task's scrutiny point): Climate's escape
        // arm is Volatile(SpeciesId(0)); the deep arm is Volatile(SpeciesId(1)) — two DISTINCT Invariant
        // values, so two DISTINCT registry entries / closure checks, no shared arm.
        assert_ne!(
            DEEP_VOLATILE_INVARIANT,
            ages_world::CLIMATE_VOLATILE_INVARIANT,
            "deep Volatile species must differ from Climate's"
        );
        // Both are registered and distinct in a live handle.
        let mut ws = world(2);
        ws.with_reservoirs(|_n, arms| {
            // Each Volatile invariant has its own 2-arm array; they are separate entries.
            assert_eq!(
                arms.arms(DEEP_VOLATILE_INVARIANT).len(),
                DEEP_VOLATILE_ARM_COUNT
            );
            assert_eq!(
                arms.arms(ages_world::CLIMATE_VOLATILE_INVARIANT).len(),
                ages_world::VOLATILE_ARM_COUNT
            );
        });
    }

    #[test]
    fn ac_mr_0d_synthetic_accrue_then_deep_commit_is_bit_identical() {
        // AC-MR-0d (the task's central de-risk, against a SYNTHETIC accumulator BEFORE the real surface
        // exists): a SYNTHETIC surface step accrues a known non-round f64 into the deferred ledger; the
        // DEEP engine (a SEPARATE firing) COMMITS it. We assert, per reservoir (Carbon / Nitrogen /
        // deep-Volatile):
        //   (i)   the committed debit equals the accumulator's STORED amount BIT-FOR-BIT (`to_bits()`),
        //   (ii)  the credit is its EXACT negation (the destination gained the same bits),
        //   (iii) the per-reservoir invariant closes across the boundary (the host's check PASSED), and
        //   (iv)  the ledger entry is DRAINED on commit (no double-spend).
        for (inv, from, to, total) in [
            (
                Invariant::Carbon,
                CARBON_ARM_CRUST,
                CARBON_ARM_MANTLE_CARBONATE,
                0.1_f64 + 0.2_f64,
            ),
            (
                Invariant::Nitrogen,
                NITROGEN_ARM_CRUST,
                NITROGEN_ARM_MANTLE,
                0.3_f64 + 0.7_f64 / 3.0,
            ),
            (
                DEEP_VOLATILE_INVARIANT,
                DEEP_VOLATILE_ARM_SURFACE,
                DEEP_VOLATILE_ARM_MANTLE,
                123.456_789_f64,
            ),
        ] {
            // Start from a GENESIS-ZERO source arm: the verbatim debit drives it to exactly `-stored`
            // and credits the destination to exactly `+stored`, so the reconstructed
            // `from_before - from_after` and `to_after - to_before` are the stored amount EXACTLY (no
            // catastrophic-cancellation rounding that a large pre-seeded balance would introduce —
            // positivity is upstream, NF; the bit-identity here is the AC-MR-0d property under test).
            let mut prev = world(2);
            let from_before = prev.conserved_arm_value(inv, from);
            let to_before = prev.conserved_arm_value(inv, to);

            // The SYNTHETIC surface accrues the known total; capture the EXACT stored f64.
            let stored = synthetic_surface_accrue(&mut prev, inv, from, to, total, 1);

            // The DEEP engine COMMITS it in a separate firing.
            let (next, _evs) = step_with(&prev, &schedule(1), &deep_only(), run_ctx(TEST_SEED, 1))
                .expect("closes");

            // (i) the debit equals the STORED amount bit-for-bit.
            let from_after = next.conserved_arm_value(inv, from);
            let to_after = next.conserved_arm_value(inv, to);
            assert_eq!(
                (from_before - from_after).to_bits(),
                stored.to_bits(),
                "{inv:?}: slow-tier debit == fine accumulator's stored amount BIT-IDENTICALLY"
            );
            // (ii) the credit is its exact negation (destination gained the same bits).
            assert_eq!(
                (to_after - to_before).to_bits(),
                stored.to_bits(),
                "{inv:?}: credit is the exact negation of the debit (paired, bit-identical)"
            );
            // (iii) the per-reservoir invariant closed across the boundary (step_with returned Ok). The
            //       sum is conserved bit-exactly (one `amount` both legs).
            let before_sum = from_before + to_before;
            let after_sum = from_after + to_after;
            assert_eq!(
                before_sum.to_bits(),
                after_sum.to_bits(),
                "{inv:?}: per-reservoir sum conserved bit-exactly across the boundary"
            );
            // (iv) the ledger entry was DRAINED on commit (no double-spend).
            let mut leftover = None;
            let mut after = next;
            after.with_reservoirs(|_n, arms| {
                leftover = arms.deferred_amount(inv, from, to);
            });
            assert!(
                leftover.is_none(),
                "{inv:?}: the deferred ledger entry was drained"
            );
        }
    }

    #[test]
    fn ac_mr_0d_multi_sub_step_accrual_commits_the_same_stored_scalar() {
        // AC-MR-0d "fine accumulator stored amount" invariance: accruing the SAME total over 1, 4, or 16
        // sub-step shares yields ONE stored scalar per (inv, from, to), and the deep commit transfers
        // THAT stored scalar bit-identically. (The stored scalar itself may differ across n_sub by FP
        // summation order — that is the POINT: the deep tier commits the STORED amount VERBATIM, never a
        // re-derivation, so whatever the surface stored is exactly what closes.)
        let inv = Invariant::Carbon;
        let (from, to) = (CARBON_ARM_CRUST, CARBON_ARM_MANTLE_CARBONATE);
        let total = 1.0_f64 / 3.0 + 1.0_f64 / 7.0; // a total that sub-divides non-exactly
        for n_sub in [1u32, 4, 16] {
            // Genesis-zero source: debit drives it to exactly `-stored`, so the reconstructed debit is
            // the stored amount EXACTLY (see the sibling bit-identity test for the rationale).
            let mut prev = world(2);
            let from_before = prev.conserved_arm_value(inv, from);
            let stored = synthetic_surface_accrue(&mut prev, inv, from, to, total, n_sub);
            let (next, _evs) =
                step_with(&prev, &schedule(n_sub), &deep_only(), run_ctx(TEST_SEED, 1))
                    .expect("ok");
            let debit = from_before - next.conserved_arm_value(inv, from);
            // The deep tier committed exactly the STORED scalar, bit-for-bit, regardless of n_sub.
            assert_eq!(
                debit.to_bits(),
                stored.to_bits(),
                "n_sub={n_sub}: deep commit transfers the STORED accumulator VERBATIM (bit-identical)"
            );
        }
    }

    #[test]
    fn ac_p1_01_carbon_nitrogen_volatile_close_per_transition() {
        // AC-P1-01: with a full set (Star+Interior+Climate+GeologyDeep) and a synthetic accrual on EACH
        // Geology-deep invariant, step_with returns Ok (the host's per-invariant closure check PASSED for
        // Carbon, Nitrogen, AND the deep Volatile) and each per-reservoir sum is conserved bit-exactly.
        let mut prev = world(8);
        // Seed sources + synthetically accrue a cross-rate on each deep invariant (as the surface will).
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_MANTLE_CARBONATE,
            CARBON_ARM_CRUST,
            500.0,
        );
        seed_arm(
            &mut prev,
            Invariant::Nitrogen,
            NITROGEN_ARM_MANTLE,
            NITROGEN_ARM_CRUST,
            500.0,
        );
        seed_arm(
            &mut prev,
            DEEP_VOLATILE_INVARIANT,
            DEEP_VOLATILE_ARM_MANTLE,
            DEEP_VOLATILE_ARM_SURFACE,
            500.0,
        );
        synthetic_surface_accrue(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_MANTLE_CARBONATE,
            12.5,
            4,
        );
        synthetic_surface_accrue(
            &mut prev,
            Invariant::Nitrogen,
            NITROGEN_ARM_CRUST,
            NITROGEN_ARM_MANTLE,
            7.25,
            4,
        );
        synthetic_surface_accrue(
            &mut prev,
            DEEP_VOLATILE_INVARIANT,
            DEEP_VOLATILE_ARM_SURFACE,
            DEEP_VOLATILE_ARM_MANTLE,
            3.125,
            4,
        );
        let c_before = carbon_sum(&prev);
        let n_before = nitrogen_sum(&prev);
        let dv_before = deep_volatile_sum(&prev);

        let (next, _evs) =
            step_with(&prev, &schedule(4), &full_set(), run_ctx(TEST_SEED, 3)).expect("closes");

        assert_eq!(
            c_before.to_bits(),
            carbon_sum(&next).to_bits(),
            "Carbon conserved"
        );
        assert_eq!(
            n_before.to_bits(),
            nitrogen_sum(&next).to_bits(),
            "Nitrogen conserved"
        );
        assert_eq!(
            dv_before.to_bits(),
            deep_volatile_sum(&next).to_bits(),
            "deep Volatile conserved"
        );
    }

    #[test]
    fn energy_and_angular_momentum_still_close_no_regression() {
        // (b) Energy/AngularMomentum still close when GeologyDeep is added (no regression): the full set
        // runs Ok and Energy is conserved within FP summation tolerance (Star/Interior move it; Geology
        // moves NONE of it — single-writer, D-018).
        let mut prev = world(8);
        prev.with_reservoirs(|_n, arms| {
            arms.transfer_arm(
                Invariant::Energy,
                ages_world::ENERGY_ARM_SPIN,
                ages_world::ENERGY_ARM_ORBITAL,
                100.0,
            )
            .expect("seed orbital");
        });
        let e_before = energy_sum(&prev);
        let (next, _evs) =
            step_with(&prev, &schedule(2), &full_set(), run_ctx(TEST_SEED, 3)).expect("closes");
        let tol = f64::EPSILON * e_before.abs().max(1.0) * 64.0;
        assert!(
            (e_before - energy_sum(&next)).abs() <= tol,
            "Energy conserved (no regression)"
        );
    }

    #[test]
    fn single_writer_deep_never_moves_surface_intra_arms() {
        // Single-writer (D-018): the deep tier COMMITS the cross-tier deferred but NEVER independently
        // moves an arm. With NO accrual staged, a deep firing moves NOTHING on Carbon/Nitrogen/deep-Vol
        // (the arms are byte-identical before/after), proving it does not run an independent intra-tier
        // flux (that is the SURFACE tier's job, next task).
        let mut prev = world(4);
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_MANTLE_CARBONATE,
            CARBON_ARM_CRUST,
            50.0,
        );
        seed_arm(
            &mut prev,
            Invariant::Nitrogen,
            NITROGEN_ARM_MANTLE,
            NITROGEN_ARM_CRUST,
            50.0,
        );
        let c_crust = prev.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST);
        let c_mantle = prev.conserved_arm_value(Invariant::Carbon, CARBON_ARM_MANTLE_CARBONATE);
        let n_crust = prev.conserved_arm_value(Invariant::Nitrogen, NITROGEN_ARM_CRUST);
        let (next, _evs) =
            step_with(&prev, &schedule(3), &deep_only(), run_ctx(TEST_SEED, 9)).expect("ok");
        // No deferred entry ⇒ commit is a no-op ⇒ every arm is byte-identical (no independent move).
        assert_eq!(
            next.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST)
                .to_bits(),
            c_crust.to_bits(),
            "deep tier moved NO Carbon-crust without an accrual (single-writer)"
        );
        assert_eq!(
            next.conserved_arm_value(Invariant::Carbon, CARBON_ARM_MANTLE_CARBONATE)
                .to_bits(),
            c_mantle.to_bits(),
            "deep tier moved NO Carbon-mantle without an accrual"
        );
        assert_eq!(
            next.conserved_arm_value(Invariant::Nitrogen, NITROGEN_ARM_CRUST)
                .to_bits(),
            n_crust.to_bits(),
            "deep tier moved NO Nitrogen without an accrual"
        );
    }

    #[test]
    fn lip_impact_emits_catastrophe_beat_and_sets_axes() {
        // (d) The LIP / large impact catastrophe: sweep seeds to find a firing whose impact draw fires,
        // and assert it emits a Beat in the LIP band AND arms the impact TTL + raises activity (D-016).
        let hit = (0u64..512).find_map(|seed| {
            let (next, evs) =
                step_with(&world(4), &schedule(1), &deep_only(), run_ctx(seed, 1)).expect("ok");
            let fired = evs.iter().any(|e| {
                matches!(e, Event::Beat(BeatKind { archetype_label, .. })
                    if (LIP_BEAT_BASE..LIP_BEAT_BASE + u16::try_from(LIP_BEAT_LABELS).unwrap_or(0)).contains(archetype_label))
            });
            fired.then_some((next, evs))
        });
        let (next, _evs) = hit.expect("a seed fires a LIP / large impact (AC catastrophe source)");
        // D-092: a LIP fire ARMS the brief impact TTL to 1 (catastrophe_open() reads ttl > 0 ⇒ true)
        // rather than latching a set-once bool.
        assert_eq!(
            next.catastrophe_impact_ttl, 1,
            "a LIP arms the impact TTL to 1"
        );
        assert!(next.catastrophe_open(), "a LIP opens a catastrophe");
        assert!(next.activity > 0.0, "a LIP raises activity");
    }

    #[test]
    fn lip_impact_ttl_is_episodic_decays_to_closed_when_no_new_impact() {
        // D-092 (the D-091 stuck-flag fix): the geology impact catastrophe is EPISODIC — the TTL it arms
        // DECAYS to closed on a subsequent non-firing step, instead of latching open forever. Find a
        // firing seed (arms ttl == 1 ⇒ open), then re-run from that state with a NON-firing impact draw
        // and assert the TTL decrements to 0 ⇒ catastrophe_open() goes FALSE (the catastrophe recovers).
        let hit = (0u64..512).find_map(|seed| {
            let (next, _evs) =
                step_with(&world(4), &schedule(1), &deep_only(), run_ctx(seed, 1)).expect("ok");
            (next.catastrophe_impact_ttl == 1).then_some(next)
        });
        let fired = hit.expect("a seed fires a LIP (arms the impact TTL)");
        assert!(fired.catastrophe_open(), "armed TTL ⇒ catastrophe open");
        // Re-run from the armed state; sweep seeds for a NON-firing impact draw (the common case at the
        // raised LIP_THRESHOLD). The decrement-before-rearm ordering ⇒ ttl saturating_sub(1) == 0.
        let recovered = (0u64..512).find_map(|seed| {
            let (next, _evs) =
                step_with(&fired, &schedule(1), &deep_only(), run_ctx(seed, 2)).expect("ok");
            (next.catastrophe_impact_ttl == 0).then_some(next)
        });
        let recovered = recovered.expect("a non-firing step decays the impact TTL to 0");
        assert!(
            !recovered.catastrophe_open(),
            "a recovered world (ttl decayed to 0, no other catastrophe mode) reads catastrophe_open() == false"
        );
    }

    #[test]
    fn lip_more_likely_on_an_active_interior() {
        // The tectonic bias is directionally sensible: a fixed draw at/above the biased threshold but
        // below the bare threshold fires ONLY on an active interior (Mobile/Episodic), not Stagnant.
        let between = LIP_THRESHOLD - 0.5 * LIP_TECTONIC_BIAS; // in [biased, bare)
        assert!(lip_fires(between, TectonicMode::Mobile));
        assert!(lip_fires(between, TectonicMode::Episodic));
        assert!(!lip_fires(between, TectonicMode::Stagnant));
        // A draw below every threshold never fires; at/above the bare threshold always fires.
        assert!(!lip_fires(0.0, TectonicMode::Mobile));
        assert!(lip_fires(1.0, TectonicMode::Stagnant));
        // Non-finite never fires (total).
        assert!(!lip_fires(f64::NAN, TectonicMode::Mobile));
    }

    #[test]
    fn owned_fields_written_bounded_and_in_band() {
        // The owned diagnostic SoA fields are written, finite, and in [0, 1] from the committed mantle
        // arms. Seed the mantle arms so the projection is non-trivial.
        let mut prev = world(5);
        seed_arm(
            &mut prev,
            DEEP_VOLATILE_INVARIANT,
            DEEP_VOLATILE_ARM_SURFACE,
            DEEP_VOLATILE_ARM_MANTLE,
            10.0,
        );
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_MANTLE_CARBONATE,
            10.0,
        );
        let (next, _evs) =
            step_with(&prev, &schedule(1), &deep_only(), run_ctx(TEST_SEED, 10)).expect("ok");
        for &v in &next.deep_volatile_inventory {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "deep_volatile_inventory band: {v}"
            );
        }
        for &v in &next.mineral_inventory {
            assert!(
                v.is_finite() && (0.0..=1.0).contains(&v),
                "mineral_inventory band: {v}"
            );
        }
        // A seeded mantle volatile/carbonate gives a strictly positive projection.
        assert!(
            next.deep_volatile_inventory[0] > 0.0,
            "deep volatile projection non-zero"
        );
        assert!(
            next.mineral_inventory[0] > 0.0,
            "mineral projection non-zero"
        );
    }

    #[test]
    fn ac_p1_05_step_with_is_byte_identical_on_repeat() {
        // AC-P1-05 / AC-P0-01: step_with twice on the same prev+ctx+schedule yields byte-identical
        // (WorldState, Vec<Event>), incl. to_bits() on the committed arms + the written SoA fields.
        let mut prev = world(6);
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_MANTLE_CARBONATE,
            CARBON_ARM_CRUST,
            100.0,
        );
        synthetic_surface_accrue(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_MANTLE_CARBONATE,
            0.123_456_789,
            4,
        );
        let a = step_with(&prev, &schedule(2), &full_set(), run_ctx(TEST_SEED, 5)).expect("a");
        let b = step_with(&prev, &schedule(2), &full_set(), run_ctx(TEST_SEED, 5)).expect("b");
        assert_eq!(a.0, b.0, "world states structurally equal");
        assert_eq!(a.1, b.1, "event vectors structurally equal");
        for (x, y) in a.0.carbon_arms().iter().zip(b.0.carbon_arms()) {
            assert_eq!(
                x.value().to_bits(),
                y.value().to_bits(),
                "carbon bit-identical"
            );
        }
        for (x, y) in
            a.0.deep_volatile_inventory
                .iter()
                .zip(&b.0.deep_volatile_inventory)
        {
            assert_eq!(
                x.to_bits(),
                y.to_bits(),
                "deep_volatile_inventory bit-identical"
            );
        }
    }

    #[test]
    fn fires_once_per_macro_regardless_of_n_sub() {
        // Slow tier fires ONCE at macro start: the cross-tier commit happens exactly once per macro step
        // even at large n_sub. A synthetic accrual of 0.5 is committed exactly once (the crust loses 0.5,
        // not 0.5*n_sub).
        let mut prev = world(5);
        seed_arm(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_MANTLE_CARBONATE,
            CARBON_ARM_CRUST,
            100.0,
        );
        let stored = synthetic_surface_accrue(
            &mut prev,
            Invariant::Carbon,
            CARBON_ARM_CRUST,
            CARBON_ARM_MANTLE_CARBONATE,
            0.5,
            1,
        );
        let crust_before = prev.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST);
        let (next, _evs) =
            step_with(&prev, &schedule(8), &deep_only(), run_ctx(TEST_SEED, 1)).expect("ok");
        assert_eq!(
            (crust_before - next.conserved_arm_value(Invariant::Carbon, CARBON_ARM_CRUST))
                .to_bits(),
            stored.to_bits(),
            "the once-per-macro commit ran exactly once (not per sub-step)"
        );
    }

    #[test]
    fn totality_zero_cell_world_is_ok() {
        // Degenerate: a 0-cell world writes no SoA fields, commits an empty ledger, returns Ok. No panic.
        let prev = world(0);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &full_set(), run_ctx(TEST_SEED, 1)).expect("0-cell Ok");
        assert!(next.deep_volatile_inventory.is_empty());
        assert!(next.mineral_inventory.is_empty());
        assert_eq!(
            carbon_sum(&next),
            0.0,
            "genesis-zero arms stay conserved at zero"
        );
    }

    #[test]
    fn genesis_zero_world_conserves_with_empty_ledger() {
        // An UN-accrued (genesis-zero) world: every commit drains an empty ledger (a no-op), so the run
        // conserves trivially and closure passes (a defensive baseline for AC-P1-01).
        let prev = world(8);
        let (next, _evs) =
            step_with(&prev, &schedule(1), &deep_only(), run_ctx(TEST_SEED, 2)).expect("closes");
        assert_eq!(carbon_sum(&next), 0.0);
        assert_eq!(nitrogen_sum(&next), 0.0);
        assert_eq!(deep_volatile_sum(&next), 0.0);
    }

    #[test]
    fn diagnostic_maps_are_total_and_bounded() {
        // The owned-field maps are total, finite, in band for edge inputs (incl. negative / non-finite).
        for v in [-5.0, 0.0, 0.5, 1e9, f64::NAN, f64::INFINITY] {
            for d in [-1.0, 0.0, 0.5, 1.0, f64::NAN] {
                let dv = deep_volatile_inventory(v, d);
                assert!(
                    dv.is_finite() && (0.0..=1.0).contains(&dv),
                    "deep_volatile({v},{d})={dv}"
                );
            }
            for n in [-1.0, 0.0, 100.0, f64::NAN] {
                let m = mineral_inventory(v, n);
                assert!(
                    m.is_finite() && (0.0..=1.0).contains(&m),
                    "mineral({v},{n})={m}"
                );
            }
        }
    }
}
