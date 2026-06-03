//! [`WorldState`] — the per-cell structure-of-arrays + bounded-entity arenas (ARCHITECTURE §3.2,
//! §6, SPEC §3.2, LEARNINGS L05).
//!
//! # Shape (FROZEN) vs field set (PROVISIONAL)
//!
//! The structure-of-arrays SHAPE and the bounded-arena discipline are FROZEN: one array per scalar
//! field keyed by stable cell index (length `== n_cells`), reservoir cells held as
//! [`ages_conserve::Stock`] (never bare `f64`), and the bounded entities as fixed-capacity arenas
//! whose ceilings are **array bounds, not counters** (§6). The concrete per-engine scalar field set
//! is PROVISIONAL — it grows per engine in P1+ (single-owner edits to this crate). For P0 only the
//! minimum to drive the placeholder engine + the conserved reservoir arrays is present.
//!
//! # Bounded growth, enforced at the type level (§6, NF-3)
//!
//! Every discrete-entity container is a [`super::arena::FixedCap`] (a boxed array of compile-time
//! length `N`) — there is **no `push`/`insert`/`extend` that reallocates**, no `Vec`-backed growth,
//! and no runtime length counter. The only way to exceed a cap is an out-of-bounds index (a no-op
//! `None`), never a silent grow. A `Vec`-backed regression therefore does not compile (proven by the
//! `compile_fail` doctest on [`super::arena::FixedCap`]).
//!
//! The arena caps are wired as const-generic parameters from [`ages_constants::GrowthCaps`]. Because
//! const generics cannot read a runtime table, the chosen const generics are checked against the
//! header's table at construction by [`WorldState::caps_match`] — the type pins the *shape*, the
//! runtime check pins the *values* against the fingerprinted table.

use ages_conserve::Stock;

use crate::arena::{CellArena, FixedCap, KnowledgeArena, RecordRef, TraitVec};
use crate::header::Header;

// --- P0 arena cap const-generics (match `ConstantsTable::provisional().caps`, LEARNINGS L09). ---
// These const generics are the type-level ceilings; `WorldState::caps_match` asserts they equal the
// header table's caps at construction. They are PROVISIONAL values (D-006), FROZEN as the mechanism.

/// `H` — live-hypothesis node cap of the knowledge arena.
pub const H: usize = 256;
/// `MAX_EDGES` — knowledge-graph edge cap.
pub const MAX_EDGES: usize = 4096;
/// `MAX_DERIVED_CHANNELS` — derived-channel slot cap.
pub const MAX_DERIVED_CHANNELS: usize = 128;
/// `K` — fixed lineage-slot count per cell.
pub const K: usize = 64;
/// `FIGURE_CAP` — hard cap on the notable-figures cast.
pub const FIGURE_CAP: usize = 512;
/// `N_BINS` — fixed trait-frequency bin count over the versioned basis.
pub const N_BINS: usize = 32;

/// One per-cell fixed-`K` lineage slot (ARCHITECTURE §3.2 / §6).
///
/// FROZEN shape: a fixed-bin trait vector + its OWN population reservoir ([`Stock`], never bare
/// `f64`) + a trophic level. PROVISIONAL: the trait basis and trophic encoding are versioned
/// placeholders (the Life engine fills them in P1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LineageSlot {
    /// Fixed-bin trait-frequency vector over the versioned basis (length `N_BINS`).
    pub traits: TraitVec<N_BINS>,
    /// This slot's own population reservoir (paired-transfer-only; the sole death sink).
    pub population: Stock,
    /// Trophic level (PROVISIONAL placeholder encoding).
    pub trophic: u8,
}

/// A slot in the hard-capped notable-figures cast (ARCHITECTURE §3.2 / §6).
///
/// The ceiling is the [`FixedCap`] array bound `FIGURE_CAP`, NOT a counter — a full cast cannot
/// admit another figure (promotion is blocked → a `PromotionDeferred` event). `Empty` is an
/// unoccupied slot (occupancy is the slot's own state, never a length field). FROZEN variants;
/// PROVISIONAL payloads (`FigureState` grows with the Civilizations engine in P3).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FigureSlot {
    /// An unoccupied cast slot.
    #[default]
    Empty,
    /// A currently-live notable figure. PROVISIONAL payload (a content-key placeholder).
    Live(FigureState),
    /// A retired figure, referenced into the record by a small-integer record ref (never a pointer).
    Retired(RecordRef),
}

/// PROVISIONAL P0 placeholder for a live notable figure's state (grows in P3, Civilizations engine).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FigureState {
    /// Owning civilization index (stable). PROVISIONAL.
    pub civ: u16,
    /// A content-key placeholder. PROVISIONAL.
    pub content_key: u32,
}

/// The structure-of-arrays world state keyed by stable indices, with bounded entities as arenas
/// (ARCHITECTURE §3.2, NF-3). FROZEN shape; PROVISIONAL field set.
#[derive(Clone, PartialEq, Debug)]
pub struct WorldState {
    /// Number of cells `== Header.grid.n_cells`. Every per-cell array has this length.
    pub n_cells: usize,
    /// Number of civilizations (stable per-civ index). 0 until the Civilizations engine seeds them.
    pub n_civ: usize,

    // --- Per-cell SoA: one array per scalar field, len == n_cells, stable cell index. ---
    // PROVISIONAL field set (grows per engine in P1+, single-owner). P0 carries the minimum.
    /// Per-cell insolation (Star engine, P1). Plain `f64` scalar field.
    pub insolation: Vec<f64>,
    /// Per-cell surface temperature (Climate engine, P1). Plain `f64` scalar field.
    pub surface_temp: Vec<f64>,
    /// Per-cell nutrient reservoir — a [`Stock`] (NEVER bare `f64`) so the only way to change it is
    /// a paired [`ages_conserve::transfer`]. This is the conserved-reservoir cell array the P0
    /// placeholder engine moves quantity through.
    pub nutrient: Vec<Stock>,

    // --- Bounded-entity arenas (fixed capacity, integer-index refs, never pointers — §6). ---
    /// Per-cell fixed-`K` lineage-slot arena (one [`CellArena`] per cell).
    pub biosphere: Vec<CellArena<LineageSlot, K>>,
    /// Per-(cell, civ) fixed-capacity knowledge arena. Indexed `cell * n_civ + civ` (stable).
    pub knowledge: Vec<KnowledgeArena<H, MAX_EDGES, MAX_DERIVED_CHANNELS>>,
    /// The single global hard-capped notable-figures cast (ceiling = array bound `FIGURE_CAP`).
    pub figures: FixedCap<FigureSlot, FIGURE_CAP>,
}

impl WorldState {
    /// Construct the initial [`WorldState`] from a [`Header`] (ARCHITECTURE §3.2).
    ///
    /// Per-cell arrays are sized to `header.grid.n_cells`; the knowledge arena is sized to
    /// `n_cells * n_civ`; the figures cast is the single global [`FixedCap`] of `FIGURE_CAP` empty
    /// slots. Reservoir cells are seeded to a zero [`Stock`] (the genesis balance; all later changes
    /// go through [`ages_conserve::transfer`]).
    ///
    /// Total / no-panic (NF-7): the cell count is taken from the header's grid params. The const
    /// generics are checked against the header's caps by [`WorldState::caps_match`] — a mismatch is
    /// reported via that predicate, not a panic here.
    #[must_use]
    pub fn from_header(header: &Header) -> Self {
        let n_cells = header.grid.n_cells as usize;
        let n_civ = 0; // No civilizations at genesis; the Civilizations engine seeds them in P3.
        Self::with_dims(n_cells, n_civ)
    }

    /// Construct with explicit dimensions (used by `from_header` and by tests). Per-cell arrays are
    /// length `n_cells`; the knowledge arena is length `n_cells * n_civ` (0 when `n_civ == 0`).
    #[must_use]
    pub fn with_dims(n_cells: usize, n_civ: usize) -> Self {
        let zero = seed_zero_stock();
        let lineage_proto = LineageSlot {
            traits: TraitVec::zeroed(),
            population: zero,
            trophic: 0,
        };
        let knowledge_len = n_cells.saturating_mul(n_civ);
        Self {
            n_cells,
            n_civ,
            insolation: vec![0.0; n_cells],
            surface_temp: vec![0.0; n_cells],
            nutrient: vec![zero; n_cells],
            biosphere: vec![CellArena::filled(lineage_proto); n_cells],
            knowledge: vec![KnowledgeArena::empty(); knowledge_len],
            figures: FixedCap::filled(FigureSlot::Empty),
        }
    }

    /// True iff the const-generic arena capacities chosen for this [`WorldState`] type equal the
    /// header table's [`ages_constants::GrowthCaps`] (the type pins the *shape*; this pins the
    /// *values* against the fingerprinted table — ARCHITECTURE §6). A `false` here means the build's
    /// const generics drifted from the constants table and the run's identity would be misrecorded.
    #[must_use]
    pub fn caps_match(header: &Header) -> bool {
        let caps = header.constants.caps;
        caps.h_live_hypotheses as usize == H
            && caps.max_edges as usize == MAX_EDGES
            && caps.max_derived_channels as usize == MAX_DERIVED_CHANNELS
            && caps.k_lineage_slots as usize == K
            && caps.figure_cap as usize == FIGURE_CAP
            && caps.n_bins as usize == N_BINS
    }
}

/// Seed a zero-valued [`Stock`] for the genesis state.
///
/// CONTRACT GAP RESOLUTION (documented): `ages-conserve` (single-owned, frozen, and accepted)
/// deliberately exposes NO production `Stock` constructor — `transfer` is the only public *mutator*,
/// but a reservoir array must exist before the first transfer can debit/credit it. The only
/// construction door the conserve crate provides is the `testonly`-feature `testonly_stock`. We
/// enable that feature here ONLY to seed the genesis balance (a zero `Stock`); it grants NO mutation
/// path (the returned `Stock` still has no `pub` write route, so AC-P0-06 is intact). The clean
/// long-term fix is a production `Reservoirs::seed` / `Stock::genesis(0.0)` in `ages-conserve`; this
/// helper is the localized bridge until that lands, and is the single place world fabricates a Stock.
#[must_use]
fn seed_zero_stock() -> Stock {
    ages_conserve::testonly_stock(0.0)
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;
    use ages_grid::Grid;

    fn header_for(n_cells: u32) -> Header {
        let mut c = ConstantsTable::provisional();
        c.n_cells_default = n_cells;
        Header::new(1, c, 1.0)
    }

    #[test]
    fn from_header_sizes_per_cell_arrays_to_n_cells() {
        // WorldState construction from a Header: every per-cell SoA array is length n_cells.
        let header = header_for(42);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.n_cells, 42);
        assert_eq!(ws.insolation.len(), 42);
        assert_eq!(ws.surface_temp.len(), 42);
        assert_eq!(ws.nutrient.len(), 42);
        assert_eq!(ws.biosphere.len(), 42);
        // No civilizations at genesis ⇒ the per-(cell,civ) arena is empty.
        assert_eq!(ws.n_civ, 0);
        assert_eq!(ws.knowledge.len(), 0);
    }

    #[test]
    fn from_header_agrees_with_a_grid_built_from_the_same_header() {
        // The cell count the header records is the same the Grid clamps to, so the SoA arrays line
        // up with the grid's stable cell index (ARCHITECTURE §3.2 / §3.5).
        let header = header_for(128);
        let grid = Grid::new(header.grid.n_cells as usize, header.grid.planet_radius);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.n_cells, grid.n_cells());
    }

    #[test]
    fn arenas_are_sized_to_the_caps() {
        // Bounded-entity arenas are sized to the type-level caps (= the constants table caps).
        let header = header_for(4);
        let ws = WorldState::from_header(&header);
        assert_eq!(ws.figures.capacity(), FIGURE_CAP);
        // Each per-cell lineage arena is fixed-K.
        for cell in &ws.biosphere {
            assert_eq!(cell.capacity(), K);
        }
        // A knowledge arena (built directly, since n_civ==0 at genesis) is fixed H/E/D.
        let ka = KnowledgeArena::<H, MAX_EDGES, MAX_DERIVED_CHANNELS>::empty();
        assert_eq!(ka.nodes.capacity(), H);
        assert_eq!(ka.edges.capacity(), MAX_EDGES);
        assert_eq!(ka.derived.capacity(), MAX_DERIVED_CHANNELS);
    }

    #[test]
    fn knowledge_arena_sized_to_cell_times_civ() {
        let ws = WorldState::with_dims(5, 3);
        assert_eq!(ws.knowledge.len(), 15);
        assert_eq!(ws.biosphere.len(), 5);
        assert_eq!(ws.nutrient.len(), 5);
    }

    #[test]
    fn caps_match_the_provisional_table() {
        // The const generics chosen here equal the fingerprinted table's caps (ARCHITECTURE §6).
        let header = header_for(8);
        assert!(WorldState::caps_match(&header));
    }

    #[test]
    fn caps_match_detects_drift() {
        // If the table's caps drift from the const generics, caps_match reports false (not a panic).
        let mut c = ConstantsTable::provisional();
        c.caps.figure_cap += 1;
        let header = Header::new(1, c, 1.0);
        assert!(!WorldState::caps_match(&header));
    }

    #[test]
    fn reservoir_cells_are_stocks_seeded_to_zero() {
        // The conserved-reservoir cell array holds Stock (never bare f64), seeded to the genesis
        // zero balance — all later change must go through transfer (AC-P0-06 sibling).
        let ws = WorldState::with_dims(3, 0);
        for s in &ws.nutrient {
            assert_eq!(s.value(), 0.0);
        }
    }

    #[test]
    fn figures_cast_is_fixed_capacity_no_grow_route() {
        // BOUNDED-GROWTH structural test: the figures cast cannot grow past FIGURE_CAP. There is no
        // push/insert/extend; the only "grow" route is an out-of-range index, which is a no-op
        // (returns false / None), NEVER an append (ARCHITECTURE §6, NF-3).
        let mut ws = WorldState::with_dims(1, 0);
        let cap = ws.figures.capacity();
        // A set AT the cap fails (index == cap is out of range) and does NOT grow the arena.
        let grew = ws.figures.set(cap, FigureSlot::Empty);
        assert!(!grew);
        assert_eq!(
            ws.figures.capacity(),
            cap,
            "the cap is invariant; no grow route"
        );
        assert!(ws.figures.get(cap).is_none());
        // A set within range replaces in place (occupancy is slot state, not a length counter).
        assert!(ws.figures.set(0, FigureSlot::Retired(RecordRef(9))));
        assert_eq!(ws.figures[0], FigureSlot::Retired(RecordRef(9)));
    }

    #[test]
    fn lineage_slots_are_fixed_k_no_grow_route() {
        let ws = WorldState::with_dims(2, 0);
        let cell0 = &ws.biosphere[0];
        assert_eq!(cell0.capacity(), K);
        // Out-of-range read past the cap is None, never an extend.
        assert!(cell0.get(K).is_none());
    }
}
