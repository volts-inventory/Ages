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

use ages_conserve::{transfer, ConserveError, Stock, TransferReceipt};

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
/// FROZEN shape: a fixed-bin trait vector + a trophic level. These are purely NON-conserved
/// descriptors, so the slot is freely engine-mutable (`Copy`/`Clone`, public
/// [`CellArena::get_mut`]/[`CellArena::set`]). PROVISIONAL: the trait basis and trophic encoding
/// are versioned placeholders (the Life engine fills them in P1).
///
/// D-011 (schema amendment authorized by the engine-host task): the slot's conserved `population`
/// reservoir ([`Stock`], the sole death sink — SPEC §) was PULLED OUT of this struct into
/// [`WorldState`]'s own encapsulated `lineage_population` array. A `pub population: Stock` field on
/// a `Copy` slot reachable via `CellArena::get_mut`/`set` would let an engine holding
/// `&mut WorldState` fabricate (`slot.population = Stock::genesis(999.0)`) or duplicate
/// (`target.population = source.population`) conserved quantity off-book, bypassing
/// [`ages_conserve::transfer`]. With `population` gone from the slot, those routes no longer name a
/// field; quantity moves ONLY via [`WorldState::transfer_population`] (paired `transfer`). The slot
/// itself, holding no conserved quantity, may stay `Copy`/`Clone` and freely mutable.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LineageSlot {
    /// Fixed-bin trait-frequency vector over the versioned basis (length `N_BINS`).
    pub traits: TraitVec<N_BINS>,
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
    ///
    /// D-011: this field is **PRIVATE to this module**. A `pub Vec<Stock>` plus `Stock: Copy` would
    /// let an engine holding `&mut WorldState` move quantity off-book by index-assign
    /// (`next.nutrient[i] = next.nutrient[j]`), bypassing [`ages_conserve::transfer`]. There is NO
    /// public write route: reads go through [`WorldState::nutrient`] (`&[Stock]`, unwritable —
    /// `Stock` has no `pub` mutator), and the ONLY mutation route is the `transfer`-mediated
    /// [`Reservoirs::transfer_cells`], reachable solely through the scoped
    /// [`WorldState::with_reservoirs`] accessor (the host's only path to hand an engine a reservoir
    /// handle). Genesis construction (`with_dims`) is the sole place this array is built, via the
    /// legitimate `Stock::genesis` ctor (D-010).
    nutrient: Vec<Stock>,

    /// Per-(cell, slot) lineage population reservoir — one fixed-`K` [`CellArena`] of [`Stock`]
    /// (NEVER bare `f64`) per cell, index-aligned with `biosphere` (cell `c`, slot `s` ↔
    /// `lineage_population[c][s]`). This is the conserved-reservoir cell array the lineage death
    /// sink moves quantity through (SPEC §: "sole sink for ALL death").
    ///
    /// D-011: this field is **PRIVATE to this module** — pulled OUT of [`LineageSlot`] precisely so
    /// it is no longer index-assignable through the `pub biosphere` arena. A `pub population` on a
    /// `Copy` slot would let an engine holding `&mut WorldState` fabricate
    /// (`slot.population = Stock::genesis(999.0)`) or duplicate (`a.population = b.population`)
    /// quantity off-book, bypassing [`ages_conserve::transfer`]. There is NO public write route:
    /// reads go through [`WorldState::lineage_population`] (`&[CellArena<Stock, K>]`, unwritable —
    /// [`CellArena::get`] yields `&Stock`, and `Stock` has no `pub` mutator), and the ONLY mutation
    /// route is the `transfer`-mediated [`WorldState::transfer_population`]. Genesis construction
    /// (`with_dims`) is the sole place this array is built, via the legitimate `Stock::genesis`
    /// ctor (D-010), seeded to zero.
    lineage_population: Vec<CellArena<Stock, K>>,

    // --- Bounded-entity arenas (fixed capacity, integer-index refs, never pointers — §6). ---
    /// Per-cell fixed-`K` lineage-slot arena (one [`CellArena`] per cell). Holds ONLY the
    /// non-conserved slot descriptors (`traits`, `trophic`); the conserved population reservoir
    /// lives in the encapsulated `lineage_population` array (D-011).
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
            trophic: 0,
        };
        let knowledge_len = n_cells.saturating_mul(n_civ);
        Self {
            n_cells,
            n_civ,
            insolation: vec![0.0; n_cells],
            surface_temp: vec![0.0; n_cells],
            nutrient: vec![zero; n_cells],
            // Per-(cell, slot) population reservoir: one fixed-K arena per cell, every slot seeded
            // to the genesis zero balance (all later change goes through `transfer_population`).
            lineage_population: vec![CellArena::filled(zero); n_cells],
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

    /// Read-only view of the per-cell nutrient reservoir array (D-011).
    ///
    /// This is the ONLY public READ route to the conserved-reservoir cells. A `&[Stock]` cannot be
    /// written through (slices grant no element mutation without `&mut`, and [`Stock`] exposes no
    /// `pub` mutator — AC-P0-06), so handing out a shared slice cannot become an off-book write. The
    /// only WRITE route is [`Reservoirs::transfer_cells`] (paired `transfer`), reachable solely inside
    /// [`WorldState::with_reservoirs`].
    ///
    /// NOTE: while inside [`WorldState::with_reservoirs`] the cells are detached into the
    /// [`Reservoirs`] handle, so a `&mut WorldState` observed there reports an EMPTY nutrient slice.
    /// An engine must therefore read committed nutrient via `prev.nutrient()` or `arms.nutrient()`,
    /// NEVER via `next.nutrient()` mid-advance (see [`WorldState::with_reservoirs`]).
    #[must_use]
    pub fn nutrient(&self) -> &[Stock] {
        &self.nutrient
    }

    /// Run `f` with a transfer-mediated [`Reservoirs`] handle over this world's conserved nutrient
    /// cells, detached from `self` for the duration so `f` receives a non-aliasing
    /// `(&mut WorldState, &mut Reservoirs)` pair (D-011, ARCHITECTURE §3.7 `Reservoirs`).
    ///
    /// The engine-host's frozen `advance` signature hands an engine BOTH `next: &mut WorldState` (for
    /// the non-conserved scalar fields / arenas) AND a `&mut Reservoirs` handle. Rust forbids two
    /// `&mut` aliases to the same `WorldState`, so this accessor INTERNALLY detaches the conserved
    /// nutrient array (via [`std::mem::take`] — allocation-free `Default`) into a [`Reservoirs`],
    /// invokes `f(self, &mut reservoirs)`, then re-attaches the SAME cells back into `self` on EVERY
    /// return path of `f` before returning `f`'s result.
    ///
    /// This is the host's ONLY path to give an engine a [`Reservoirs`]: the handle has a PRIVATE
    /// constructor and is built solely here, so an engine can neither fabricate one nor inject a
    /// foreign/forged token. The round-trip is same-length by construction, so the
    /// `nutrient().len() == n_cells` structure-of-arrays invariant is preserved (M1).
    ///
    /// # The mid-advance read rule (Mi2 — BINDING on engines)
    ///
    /// While `f` runs, `self`'s own `nutrient()` is EMPTY (the cells live in the `Reservoirs`). An
    /// engine therefore:
    /// - reads committed nutrient via `prev.nutrient()` or via `arms.nutrient()`,
    /// - moves quantity ONLY via `arms.transfer_cells(..)` (the single paired-`transfer` route),
    /// - and must NOT read `next.nutrient()` mid-advance (it would observe an empty slice, not the
    ///   committed reservoir).
    ///
    /// Total / no-panic (NF-7): no panic path; the take/reattach is allocation-free and `f`'s result
    /// is returned unchanged.
    pub fn with_reservoirs<R>(
        &mut self,
        f: impl FnOnce(&mut WorldState, &mut Reservoirs) -> R,
    ) -> R {
        // Detach the conserved cells so `self` and the handle do not alias the same array.
        let mut reservoirs = Reservoirs {
            cells: std::mem::take(&mut self.nutrient),
            n_cells: self.n_cells,
        };
        let out = f(self, &mut reservoirs);
        // Re-attach the SAME cells before returning, on every return path of `f` (no panic path).
        // Round-trip is same-length by construction, preserving the SoA invariant (M1).
        debug_assert_eq!(
            reservoirs.cells.len(),
            self.n_cells,
            "with_reservoirs round-trip must preserve nutrient().len() == n_cells"
        );
        self.nutrient = reservoirs.cells;
        out
    }

    /// Read-only view of the per-(cell, slot) lineage population reservoir array (D-011).
    ///
    /// This is the ONLY public READ route to the conserved population cells. Each element is a
    /// fixed-`K` [`CellArena<Stock, K>`] for one cell, index-aligned with [`WorldState::biosphere`]
    /// (`lineage_population()[c]` slot `s` ↔ `biosphere[c]` slot `s`). A `&[CellArena<Stock, K>]`
    /// cannot be written through ([`CellArena::get`] yields `&Stock`, and [`Stock`] exposes no `pub`
    /// mutator — AC-P0-06), so handing out a shared slice cannot become an off-book write. The only
    /// WRITE route is [`WorldState::transfer_population`] (paired `transfer`).
    #[must_use]
    pub fn lineage_population(&self) -> &[CellArena<Stock, K>] {
        &self.lineage_population
    }

    /// Move `amount` of conserved population from `(from_cell, from_slot)` to `(to_cell, to_slot)`,
    /// routed through the single paired [`ages_conserve::transfer`] primitive (D-011).
    ///
    /// This is the ONLY route that mutates a lineage population cell. Population moves are per
    /// `(cell, slot)` and MAY be cross-cell. It obtains two **disjoint** `&mut Stock` (handling the
    /// same-cell and cross-cell cases via [`slice::split_at_mut`], with no `unsafe`) and hands them
    /// to `transfer` with a single `amount` binding, so the debit and credit are the identical bit
    /// pattern (a closed paired flux). There is no index-assign route, so an engine cannot duplicate
    /// or fabricate population off-book.
    ///
    /// Total / no-panic (NF-7): out-of-range cell/slot indices and the degenerate
    /// `from == to` are returned as values, never a panic or a silent self-transfer.
    ///
    /// # Errors
    ///
    /// - [`PopTransferError::SelfTransfer`] when `from == to` (same cell AND same slot — an unpaired
    ///   no-op masquerading as a move).
    /// - [`PopTransferError::CellOutOfRange`] when `from_cell` or `to_cell` is `>= n_cells`.
    /// - [`PopTransferError::SlotOutOfRange`] when `from_slot`/`to_slot` is `>= K` for its cell.
    /// - [`PopTransferError::Conserve`] wrapping any error [`ages_conserve::transfer`] returns
    ///   (e.g. a non-finite/negative `amount`).
    pub fn transfer_population(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        amount: f64,
    ) -> Result<TransferReceipt, PopTransferError> {
        let (from_cell, from_slot) = from;
        let (to_cell, to_slot) = to;
        let n_cells = self.lineage_population.len();
        if from_cell >= n_cells || to_cell >= n_cells {
            return Err(PopTransferError::CellOutOfRange {
                from_cell,
                to_cell,
                n_cells,
            });
        }
        if from == to {
            return Err(PopTransferError::SelfTransfer {
                cell: from_cell,
                slot: from_slot,
            });
        }
        if from_cell == to_cell {
            // Same cell: both slots live in one arena — reuse the shared split-and-transfer helper.
            let slice = self.lineage_population[from_cell].as_mut_slice();
            return transfer_in_slice(slice, from_slot, to_slot, amount)
                .map_err(pop_err_from_cell(from_cell, to_cell));
        }
        // Cross-cell: the two arenas are distinct elements of the outer Vec — split it so the two
        // `&mut CellArena` do not alias, then obtain one `&mut Stock` from each.
        let (lo_cell, hi_cell, lo_slot, hi_slot) = if from_cell < to_cell {
            (from_cell, to_cell, from_slot, to_slot)
        } else {
            (to_cell, from_cell, to_slot, from_slot)
        };
        let (left, right) = self.lineage_population.split_at_mut(hi_cell);
        let lo_arena = left[lo_cell].as_mut_slice();
        let hi_arena = right[0].as_mut_slice();
        // Bounds-check both slots (returning a value, never panicking on index).
        let lo = lo_arena
            .get_mut(lo_slot)
            .ok_or(PopTransferError::SlotOutOfRange {
                cell: lo_cell,
                slot: lo_slot,
                cap: K,
            })?;
        let hi = hi_arena
            .get_mut(hi_slot)
            .ok_or(PopTransferError::SlotOutOfRange {
                cell: hi_cell,
                slot: hi_slot,
                cap: K,
            })?;
        // Orient debit (from) / credit (to) regardless of which side of the split each landed on.
        let (debit, credit) = if from_cell < to_cell {
            (lo, hi)
        } else {
            (hi, lo)
        };
        transfer(debit, credit, amount).map_err(PopTransferError::Conserve)
    }
}

/// Map a [`CellTransferError`] (the per-slice helper's error) into the population-level
/// [`PopTransferError`] for a same-cell transfer, tagging which cell/slots were involved.
fn pop_err_from_cell(
    from_cell: usize,
    to_cell: usize,
) -> impl Fn(CellTransferError) -> PopTransferError {
    move |e| match e {
        CellTransferError::SelfTransfer { index } => PopTransferError::SelfTransfer {
            cell: from_cell,
            slot: index,
        },
        CellTransferError::IndexOutOfRange { from, to, len } => {
            // `from`/`to` here are SLOT indices within the single (same) cell.
            let (cell, slot) = if from >= len {
                (from_cell, from)
            } else {
                (to_cell, to)
            };
            PopTransferError::SlotOutOfRange {
                cell,
                slot,
                cap: len,
            }
        }
        CellTransferError::Conserve(c) => PopTransferError::Conserve(c),
    }
}

/// The transfer-mediated handle over a [`WorldState`]'s conserved nutrient reservoir cells, lent to
/// an engine for the duration of an `advance` (D-011, ARCHITECTURE §3.7 `Reservoirs`).
///
/// `Reservoirs` is fundamentally a transfer-mediated VIEW over `WorldState`'s conserved arrays. Both
/// its `cells` field and its constructor are PRIVATE to this module, and it is built SOLELY inside
/// [`WorldState::with_reservoirs`]. A downstream crate (e.g. an engine) can therefore neither name the
/// inner cells, construct a `Reservoirs`, nor inject a foreign/forged token. The ONLY mutation route
/// it exposes is the paired-`transfer`-mediated [`Reservoirs::transfer_cells`]; reads go through
/// [`Reservoirs::nutrient`] (`&[Stock]`, unwritable). There is no index-assign / off-book write route,
/// so the only way quantity moves is a closed paired flux through [`ages_conserve::transfer`] (D-011).
///
/// It is deliberately NOT `Clone`/`Copy`: the host lends exactly one handle per `advance` and takes it
/// back, so no engine can squirrel away a second copy to mutate after the closure check.
pub struct Reservoirs {
    /// The conserved nutrient cells, detached from a [`WorldState`] for the duration of an advance.
    /// PRIVATE — the only reachable write is the paired [`Reservoirs::transfer_cells`]; there is no
    /// public constructor or index-assign route.
    cells: Vec<Stock>,
    /// The committed cell count (`== WorldState::n_cells` of the lending world).
    n_cells: usize,
}

impl Reservoirs {
    /// Move `amount` of conserved quantity from nutrient cell `from` to nutrient cell `to`, routed
    /// through the single paired [`ages_conserve::transfer`] primitive (D-011).
    ///
    /// This is the ONLY route that mutates a nutrient cell. It obtains two **disjoint** `&mut Stock`
    /// via [`slice::split_at_mut`] and hands them to `transfer`, so the debit and credit are the
    /// identical bit pattern (a closed paired flux). There is no index-assign route, so an engine
    /// cannot duplicate or fabricate quantity off-book.
    ///
    /// Total / no-panic (NF-7): out-of-range `from`/`to` and the degenerate `from == to` are returned
    /// as values, never a panic or a silent self-transfer.
    ///
    /// # Errors
    ///
    /// - [`CellTransferError::SelfTransfer`] when `from == to` (a cell cannot transfer to itself —
    ///   that would be an unpaired no-op masquerading as a move).
    /// - [`CellTransferError::IndexOutOfRange`] when `from` or `to` is `>= self.n_cells`.
    /// - [`CellTransferError::Conserve`] wrapping any error [`ages_conserve::transfer`] returns
    ///   (e.g. a non-finite/negative `amount`).
    pub fn transfer_cells(
        &mut self,
        from: usize,
        to: usize,
        amount: f64,
    ) -> Result<TransferReceipt, CellTransferError> {
        transfer_in_slice(&mut self.cells, from, to, amount)
    }

    /// Read-only view of the per-cell nutrient reservoir (no write route — D-011).
    #[must_use]
    pub fn nutrient(&self) -> &[Stock] {
        &self.cells
    }

    /// The committed cell count (`== WorldState::n_cells`).
    #[must_use]
    pub fn n_cells(&self) -> usize {
        self.n_cells
    }
}

/// Move `amount` between two distinct, in-range cells of a `Stock` slice via the single paired
/// [`ages_conserve::transfer`] primitive (D-011). Used by [`Reservoirs::transfer_cells`] so there is
/// ONE split-and-transfer implementation.
///
/// Total / no-panic (NF-7): out-of-range and `from == to` are returned as values.
fn transfer_in_slice(
    cells: &mut [Stock],
    from: usize,
    to: usize,
    amount: f64,
) -> Result<TransferReceipt, CellTransferError> {
    let len = cells.len();
    if from >= len || to >= len {
        return Err(CellTransferError::IndexOutOfRange { from, to, len });
    }
    if from == to {
        return Err(CellTransferError::SelfTransfer { index: from });
    }
    // split_at_mut to obtain two disjoint &mut Stock without unsafe and without panicking: the bounds
    // were checked above, and from != to, so exactly one of the two arms lies on each side of the
    // split.
    let (lo, hi) = if from < to {
        let (left, right) = cells.split_at_mut(to);
        (&mut left[from], &mut right[0])
    } else {
        let (left, right) = cells.split_at_mut(from);
        (&mut right[0], &mut left[to])
    };
    transfer(lo, hi, amount).map_err(CellTransferError::Conserve)
}

/// A returnable error from [`Reservoirs::transfer_cells`] (failures-as-values, NF-7 — never a panic).
///
/// D-011: the cell-level transfer adds two totality guards (self-transfer, out-of-range) on top of
/// whatever [`ages_conserve::transfer`] itself can refuse (a non-finite/negative amount).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellTransferError {
    /// `from == to`: a cell cannot transfer to itself (an unpaired no-op, refused as a category bug).
    SelfTransfer {
        /// The offending cell index.
        index: usize,
    },
    /// `from` or `to` was out of range for the per-cell array of length `len`.
    IndexOutOfRange {
        /// The requested source cell.
        from: usize,
        /// The requested destination cell.
        to: usize,
        /// The array length (`== n_cells`).
        len: usize,
    },
    /// The underlying paired [`ages_conserve::transfer`] refused the move (e.g. non-finite amount).
    Conserve(ConserveError),
}

/// A returnable error from [`WorldState::transfer_population`] (failures-as-values, NF-7 — never a
/// panic).
///
/// D-011: the per-(cell, slot) population transfer adds totality guards (self-transfer, cell- and
/// slot-out-of-range) on top of whatever [`ages_conserve::transfer`] itself can refuse (a
/// non-finite/negative amount).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PopTransferError {
    /// `from == to` (same cell AND same slot): a slot cannot transfer to itself (an unpaired no-op,
    /// refused as a category bug).
    SelfTransfer {
        /// The offending cell index.
        cell: usize,
        /// The offending slot index.
        slot: usize,
    },
    /// `from_cell` or `to_cell` was out of range for the per-cell population array of length
    /// `n_cells`.
    CellOutOfRange {
        /// The requested source cell.
        from_cell: usize,
        /// The requested destination cell.
        to_cell: usize,
        /// The cell count (`== n_cells`).
        n_cells: usize,
    },
    /// A slot index was out of range for its cell's fixed-`K` population arena.
    SlotOutOfRange {
        /// The cell whose slot was out of range.
        cell: usize,
        /// The offending slot index.
        slot: usize,
        /// The per-cell slot cap (`== K`).
        cap: usize,
    },
    /// The underlying paired [`ages_conserve::transfer`] refused the move (e.g. non-finite amount).
    Conserve(ConserveError),
}

/// Seed a zero-valued [`Stock`] for the genesis state — the world-init conservation baseline.
///
/// D-010 (decided production path): the genesis reservoir endowment at *t = 0* is constructed via
/// `ages-conserve`'s PRODUCTION [`ages_conserve::Stock::genesis`] ctor. A reservoir array must EXIST
/// before the first [`ages_conserve::transfer`] can debit/credit it, and AC-P0-06 forbids off-book
/// **mutation** mid-run, NOT construction at world-init — so this is the decided, legitimate path
/// (no `testonly` feature; no production crate enables it). The returned `Stock` still has no `pub`
/// write route, so the mutation invariant is intact; this is the single place world constructs a
/// genesis `Stock`, and all later changes go through [`ages_conserve::transfer`].
#[must_use]
fn seed_zero_stock() -> Stock {
    Stock::genesis(0.0)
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
        assert_eq!(ws.nutrient().len(), 42);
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
        assert_eq!(ws.nutrient().len(), 5);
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
        for s in ws.nutrient() {
            assert_eq!(s.value(), 0.0);
        }
    }

    #[test]
    fn population_cells_are_stocks_seeded_to_zero() {
        // D-011: the per-(cell, slot) population reservoir is its OWN encapsulated array (pulled out
        // of LineageSlot), one fixed-K arena per cell, every slot seeded to the genesis zero balance.
        let ws = WorldState::with_dims(3, 0);
        assert_eq!(ws.lineage_population().len(), 3);
        for cell in ws.lineage_population() {
            assert_eq!(cell.capacity(), K);
            for stock in cell {
                assert_eq!(stock.value(), 0.0);
            }
        }
    }

    #[test]
    fn transfer_population_moves_and_conserves_cross_cell() {
        // D-011: the ONLY write route moves quantity per (cell, slot), possibly cross-cell, via a
        // single paired `transfer` (debit == credit). Seed a non-zero source via genesis, then move.
        let mut ws = WorldState::with_dims(2, 0);
        // Seed slot (0,3) to 10.0 by moving from a fresh genesis donor through the only write route,
        // then verify a cross-cell move conserves the global total.
        ws.lineage_population[0].set(3, Stock::genesis(10.0));
        let before: f64 = ws
            .lineage_population()
            .iter()
            .flat_map(|c| c.iter())
            .map(Stock::value)
            .sum();
        let r = ws.transfer_population((0, 3), (1, 7), 4.0);
        assert!(r.is_ok(), "in-range paired move must succeed: {r:?}");
        assert_eq!(ws.lineage_population()[0][3].value(), 6.0);
        assert_eq!(ws.lineage_population()[1][7].value(), 4.0);
        let after: f64 = ws
            .lineage_population()
            .iter()
            .flat_map(|c| c.iter())
            .map(Stock::value)
            .sum();
        assert_eq!(before, after, "paired transfer conserves the global total");
    }

    #[test]
    fn transfer_population_moves_and_conserves_same_cell() {
        // Same-cell move: both slots live in one arena, routed through the shared slice helper.
        let mut ws = WorldState::with_dims(1, 0);
        ws.lineage_population[0].set(0, Stock::genesis(5.0));
        assert!(ws.transfer_population((0, 0), (0, 2), 2.0).is_ok());
        assert_eq!(ws.lineage_population()[0][0].value(), 3.0);
        assert_eq!(ws.lineage_population()[0][2].value(), 2.0);
    }

    #[test]
    fn transfer_population_rejects_self_transfer_and_out_of_range() {
        // NF-7: the degenerate `from == to` and out-of-range cell/slot are returned as values.
        let mut ws = WorldState::with_dims(2, 0);
        assert_eq!(
            ws.transfer_population((0, 1), (0, 1), 1.0),
            Err(PopTransferError::SelfTransfer { cell: 0, slot: 1 })
        );
        assert_eq!(
            ws.transfer_population((0, 0), (2, 0), 1.0),
            Err(PopTransferError::CellOutOfRange {
                from_cell: 0,
                to_cell: 2,
                n_cells: 2,
            })
        );
        // Slot out of range, same-cell path (routed through the per-slice helper's mapping).
        assert_eq!(
            ws.transfer_population((0, 0), (0, K), 1.0),
            Err(PopTransferError::SlotOutOfRange {
                cell: 0,
                slot: K,
                cap: K,
            })
        );
        // Slot out of range, cross-cell path (the explicit `get_mut` bounds check).
        assert_eq!(
            ws.transfer_population((0, K), (1, 0), 1.0),
            Err(PopTransferError::SlotOutOfRange {
                cell: 0,
                slot: K,
                cap: K,
            })
        );
    }

    #[test]
    fn transfer_population_rejects_non_finite_amount() {
        // A non-finite/negative amount is refused by the underlying `transfer`, surfaced as Conserve.
        let mut ws = WorldState::with_dims(2, 0);
        let r = ws.transfer_population((0, 0), (1, 0), f64::NAN);
        assert!(matches!(r, Err(PopTransferError::Conserve(_))));
    }

    #[test]
    fn with_reservoirs_preserves_len_invariant_round_trip() {
        // M1: the with_reservoirs round-trip is same-length by construction — nutrient().len() ==
        // n_cells holds before, during (via the handle), and after, even across a transfer.
        let mut ws = WorldState::with_dims(4, 0);
        assert_eq!(ws.nutrient().len(), ws.n_cells);
        ws.with_reservoirs(|next, arms| {
            // While inside, `next`'s own nutrient slice is detached (empty) and the handle owns the
            // n_cells-length array (Mi2: read committed nutrient via `arms`, never `next`).
            assert!(next.nutrient().is_empty());
            assert_eq!(arms.nutrient().len(), arms.n_cells());
            assert_eq!(arms.n_cells(), 4);
            // A paired transfer does not change the cell count.
            assert!(arms.transfer_cells(0, 1, 1.0).is_ok());
            assert_eq!(arms.nutrient().len(), 4);
        });
        // After: the SAME cells are reattached, invariant restored.
        assert_eq!(ws.nutrient().len(), ws.n_cells);
        assert_eq!(ws.nutrient().len(), 4);
    }

    #[test]
    fn with_reservoirs_returns_closure_result_and_reattaches_on_err_path() {
        // M1/B1: f's result is returned unchanged and the cells are reattached on every return path
        // of f (including an Err-returning closure — there is no panic path).
        let mut ws = WorldState::with_dims(2, 0);
        let r: Result<(), &str> = ws.with_reservoirs(|_next, _arms| Err("boom"));
        assert_eq!(r, Err("boom"));
        // Reattached regardless of f's outcome.
        assert_eq!(ws.nutrient().len(), 2);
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
