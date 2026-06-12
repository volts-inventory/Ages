//! The named reservoir / [`Invariant`] set (ARCHITECTURE §3.3, SPEC §3.3) and the typed arm handles.
//!
//! Each [`Invariant`] is a global conserved quantity whose value is the sum over its named *arms*.
//! An [`ArmId`] is a typed handle naming one arm within one invariant; an [`ArmKind`] tags whether
//! an arm is an in-system reservoir or a **terminal sink** (escape / buried), which the
//! depletion-terminal transition (AC-P1-02c) routes a depleted reservoir into by a paired transfer
//! at the step-floor — never a clamp.

/// A per-species index for the volatile/solvent invariant (e.g. one named volatile species).
///
/// Carries no `f64`, so it can derive the full equality set.
// M8-CHECKPOINT-SERDE (D-124): feature-gated serde (checkpoint payload via `Invariant::Volatile`).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeciesId(pub u16);

/// The named conserved-invariant set (ARCHITECTURE §3.3, SPEC §3.3 table).
///
/// Each variant is a global invariant whose value is `Σ` over its arms (the named stocks listed in
/// SPEC §3.3). [`assert_closure`](crate::assert_closure) checks that this sum is unchanged (to
/// `ε_tol`) across a committed transition.
// M8-CHECKPOINT-SERDE (D-124): feature-gated serde (checkpoint payload via `DeferredEntry.inv`).
#[cfg_attr(feature = "checkpoint", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Invariant {
    /// Interior thermal + orbital/spin + radiogenic energy; tidal heat is a Star→Interior arm.
    Energy,
    /// Spin-L + orbital-L + per-companion source/sink arms.
    AngularMomentum,
    /// Atmospheric CO2 + standing organic/biomass + biogenic-CH4 + buried-organic-carbon +
    /// crust/mantle carbonate.
    Carbon,
    /// Atmospheric + biological + crustal + mantle nitrogen.
    Nitrogen,
    /// Electron-equivalents (SIGNED): atm O2 (+), reduced-gas, per-cell reduced-crust (−),
    /// oxidized-mineral (0), the **buried-organic-carbon arm** (−), minus escape + delivery. A
    /// near-cancelling ledger — `ε_tol`'s `Σ|arms|` uses absolute magnitudes so the bound tracks the
    /// true term magnitude, not the net.
    Redox,
    /// A named per-species volatile/solvent stock − escape (terminal) + exogenous delivery.
    Volatile(SpeciesId),
    /// Per-cell available + buried-nutrient stocks (share a sign; depletion routes to
    /// buried-nutrient, NEVER terminal).
    Phosphorus,
    /// Bulk silicate-mass budget (M7.6 DEPTH-INTERIOR): a mantle-silicate budget arm + a
    /// continental-crust stock arm. Felsic DIFFERENTIATION moves silicate mass mantle→crust via a
    /// paired [`crate::transfer`] (debit==credit), so the Silicate total is constant by construction
    /// — differentiation just REDISTRIBUTES the genesis silicate budget (it never creates crust).
    /// Continental area reads through the crust stock so the continents GROW over deep time.
    Silicate,
    /// Sum over per-cell lineage-slot population reservoirs — the sole sink for ALL death.
    Population,
}

/// Whether an arm is an in-system reservoir or a terminal sink.
///
/// A **terminal sink** (escape to space, permanently buried) is still a named arm that participates
/// in the global sum — so a transfer *into* it keeps the invariant closed — but the scheduler treats
/// it as the declared destination for a depleted reservoir (AC-P1-02c). Positivity is never enforced
/// by clamping; a reservoir below the depletion floor is *transferred* into its terminal sink.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArmKind {
    /// An ordinary in-system reservoir arm.
    Reservoir,
    /// A terminal sink (escape / buried): the declared destination of a depleted reservoir.
    Terminal,
}

/// A typed handle naming one arm of one [`Invariant`].
///
/// `ArmId` is the address a [`transfer`](crate::transfer) move is recorded against (it carries no
/// balance — the balance lives in the [`Stock`](crate::Stock)). It pairs the owning invariant, a
/// stable per-invariant arm index, and the arm's [`ArmKind`]. Carrying only `Copy`/`Eq` data, it is
/// cheap to pass into the receipt and the admissibility probe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArmId {
    /// The invariant this arm contributes to.
    pub invariant: Invariant,
    /// Stable index of the arm within its invariant (assigned by the owning engine).
    pub index: u32,
    /// Reservoir vs terminal sink.
    pub kind: ArmKind,
}

impl ArmId {
    /// Construct an ordinary (non-terminal) reservoir arm handle.
    #[must_use]
    pub fn reservoir(invariant: Invariant, index: u32) -> Self {
        Self {
            invariant,
            index,
            kind: ArmKind::Reservoir,
        }
    }

    /// Construct a terminal-sink arm handle (escape / buried).
    #[must_use]
    pub fn terminal(invariant: Invariant, index: u32) -> Self {
        Self {
            invariant,
            index,
            kind: ArmKind::Terminal,
        }
    }

    /// True iff this arm is a terminal sink.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self.kind, ArmKind::Terminal)
    }
}
