//! Shared seeding fixtures for the P1.5 acceptance harness (compiled into each `tests/*.rs` target,
//! so it has access to the `[dev-dependencies]` — including `ages-world/testonly`, the AC-P0-06
//! firewall seeder, L18 — which the LIBRARY target cannot see).

use ages_constants::ConstantsTable;
use ages_feasibility::driver::reduced_header;
use ages_world::{ClimateMode, Header, WorldState};

/// The reduced-grid lineage LIVE slot (mirrors the `ages-feasibility` driver's seeded-biosphere
/// fixture so the harness drives the SAME demographic channel the AC-P15-01 verdict depends on).
pub const LIVE_SLOT: usize = 0;
/// The reduced-grid lineage SEED slot — births draw from here into [`LIVE_SLOT`].
pub const SEED_SLOT: usize = 1;

/// The reduced-grid [`Header`] for `(constants, seed)` — sizes a seeded state to the SAME grid the
/// driver's run uses (`REDUCED_N_CELLS` cells).
#[allow(dead_code)] // Not every test target references every helper; the harness drives several files.
pub fn reduced_grid_header(constants: &ConstantsTable, seed: u64) -> Header {
    reduced_header(constants, seed)
}

/// Build a SEEDED-biosphere initial [`WorldState`] sized to the reduced grid (DECISIONS D-028
/// item 2(b)): a starter cohort in every cell so the demographic (boom-bust) channel is non-degenerate
/// and the AC-P15-01 `Feasible` verdict is a genuine moved-trajectory result, not a vacuous one.
///
/// Seeds via the `testonly` [`WorldState::seed_lineage_population`] genesis ctor (a DEV-dep only — the
/// AC-P0-06 firewall, L18 — so the production tree stays clean). Mirrors the `ages-feasibility`
/// driver/solver in-crate fixture so the harness's end-to-end verdict matches the library's.
#[allow(dead_code)]
pub fn seeded_biosphere(constants: &ConstantsTable, seed: u64) -> WorldState {
    let header = reduced_header(constants, seed);
    let mut ws = WorldState::from_header(&header);
    ws.climate_mode = ClimateMode::Temperate;
    for c in 0..ws.n_cells {
        ws.surface_temp[c] = 1.5;
        ws.radiation_dose[c] = 0.1;
        // A small standing LIVE cohort + a large SEED pool → births/deaths oscillate the live slot
        // (boom-bust) while the conserved Σ-over-slots total stays flat (L31).
        ws.seed_lineage_population(c, LIVE_SLOT, 0.2);
        ws.seed_lineage_population(c, SEED_SLOT, 1000.0);
    }
    ws
}

/// A GENESIS-ZERO initial [`WorldState`] sized to the reduced grid (no biosphere) — for the synthetic
/// AC-P15-02 ledgers, whose deciding scalars do not need a seeded cohort.
#[allow(dead_code)]
pub fn genesis_state(constants: &ConstantsTable, seed: u64) -> WorldState {
    let header = reduced_header(constants, seed);
    WorldState::from_header(&header)
}
