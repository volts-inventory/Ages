//! `ages-grid` — equal-area tessellation, stable cell index, fixed neighbor order, and
//! per-cell area. std-only (DECISIONS D-003).
//!
//! Frozen contract: ARCHITECTURE §3.5 ([`Grid::new`] / [`Grid::n_cells`] / [`Grid::area`] /
//! [`Grid::neighbors`]). The equal-area cell grid is the world's ONLY geography (SPEC §3.2);
//! there is no resolution below the cell.
//!
//! # Tessellation scheme — equal-area zonal (latitude-band) partition
//!
//! The sphere is partitioned by the **recursive-zonal equal-area** construction (the
//! Leopardi / Beckers-Roosbeek family of "equal-area partitions of the sphere"):
//!
//! 1. Two **polar caps** (south = cell `0`, north = cell `n-1`), each a spherical cap whose
//!    area is exactly the target cell area `A = 4πR²/N`.
//! 2. The remaining **collar** band between the caps is split into a deterministic integer
//!    number of latitude **bands of equal area**, and each band into an integer number of
//!    equal-area **cells** of longitude. The per-band cell count is chosen so every cell
//!    area equals `A` to within the rounding of an integer cell count per band.
//!
//! ## Why this gives **equal area**
//!
//! Cell area on a sphere depends only on the solid angle it subtends. A latitude band
//! `[θ₀, θ₁]` partitioned into `m` equal longitude slices gives `m` cells of identical area
//! `2πR²·(cos θ₀ − cos θ₁) / m`. Band colatitude edges are placed so each band carries an
//! integer number of target-area cells, so every cell's area is `A` up to the unavoidable
//! integer-rounding of cells-per-band — which the tests bound (per-cell area within a stated
//! ratio of the mean, and the global sum equal to `4πR²`).
//!
//! ## Why the neighbor order is **stable at all grid sizes**
//!
//! Cells are indexed in a single FIXED canonical order: south cap (`0`), then bands from
//! south to north, and within each band the longitude slices west→east (slice `0` first),
//! then the north cap (`n-1`). This index is a pure function of `N` only. Neighbors of a cell
//! are emitted in a FIXED ROLE ORDER — west wrap, east wrap, then the southward-band
//! neighbors in ascending longitude, then the northward-band neighbors in ascending
//! longitude (poles handled as the band-adjacent ring). The order is a pure function of the
//! topology, never discovery/iteration order, so reconstructing a [`Grid`] with the same `N`
//! yields byte-identical neighbor sequences.
//!
//! ## Determinism (LEARNINGS L02)
//!
//! Construction is canonical: band counts come from exact integer arithmetic, `f64::sqrt`
//! (band sizing only; never in the area path), plus `f64::round`. The area path is fully
//! arithmetic — areas are computed from the stored `cos` band edges so they rescale with `R²`
//! exactly, with no per-call transcendental (so a determinism auditor sees no `acos`/`sin`
//! anywhere). No `unwrap`/`expect`/`panic` in library code (ARCHITECTURE §5).
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::f64::consts::PI;

/// Convert a non-negative `f64` to `u32`, saturating instead of panicking or wrapping.
///
/// Used only for the band-count heuristic, where the input is a small finite value (~√N). A
/// `NaN`, negative, or overflowing input saturates to `0` / `u32::MAX` so construction never
/// panics (ARCHITECTURE §5). The single `as`-cast is in range by the preceding clamp, and is
/// the sanctioned narrow exception to the pedantic cast lints for this crate.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn f64_to_u32_clamped(x: f64) -> u32 {
    if !x.is_finite() || x <= 0.0 {
        return 0;
    }
    if x >= f64::from(u32::MAX) {
        return u32::MAX;
    }
    // In `[0, u32::MAX)` and finite: the truncating cast is exact-or-floored and in range.
    x as u32
}

/// A single latitude band of the collar (the equal-area zone between the two polar caps).
///
/// `cos_south` / `cos_north` are the cosines of the colatitude edges (south edge has the
/// larger cosine since colatitude increases northward in this construction's orientation);
/// storing the cosines makes per-cell area an exact `R²`-scaled arithmetic expression.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    /// Cosine of the band's southern colatitude edge.
    cos_south: f64,
    /// Cosine of the band's northern colatitude edge.
    cos_north: f64,
    /// Number of equal-area longitude cells in this band (`>= 1`).
    n_lon: u32,
    /// Global index of this band's first (longitude-slice-`0`) cell.
    first_cell: u32,
}

/// The equal-area cell grid — the world's only geography (SPEC §3.2).
///
/// Opaque topology built once by [`Grid::new`]; thereafter a pure, immutable lookup of
/// per-cell area ([`Grid::area`]) and the FIXED-order neighbor list ([`Grid::neighbors`]).
#[derive(Clone, Debug)]
pub struct Grid {
    /// Total cell count `N` (`>= 2`: at minimum the two polar caps).
    n_cells: u32,
    /// Planet radius `R`; areas scale with `R²`.
    planet_radius: f64,
    /// The collar bands, south→north. May be empty when `N == 2` (caps only).
    bands: Vec<Band>,
    /// Cosine of the south cap's colatitude edge (the cap spans colatitude `[π, acos(c)]`).
    cap_cos_edge: f64,
    /// Flattened neighbor lists; cell `c` owns `neighbors_flat[offsets[c]..offsets[c+1]]`.
    neighbors_flat: Vec<u32>,
    /// CSR-style offsets into `neighbors_flat`, length `n_cells + 1`.
    offsets: Vec<u32>,
}

impl Grid {
    /// Upper clamp on `n_cells` (see [`Grid::new`]). A sane ceiling well below `u32::MAX`: at
    /// this size the CSR neighbor arrays are on the order of tens of MB, so construction stays
    /// bounded. Any larger request is clamped down to this value rather than aborting, which
    /// prevents an absurd `n_cells` (e.g. `> u32::MAX`) from triggering a ~17 GB allocation.
    pub const MAX_CELLS: u32 = 64_000_000;

    /// Build the equal-area grid of `n_cells` cells on a sphere of radius `planet_radius`.
    ///
    /// `n_cells` is clamped up to a minimum of `2` (the two polar caps) and down to
    /// [`Grid::MAX_CELLS`] so the topology is always well-formed and construction cannot
    /// request an absurd allocation; `planet_radius` is clamped to be strictly positive and
    /// finite so areas are finite and positive. The construction is a pure function of the
    /// (clamped) arguments — two calls with the same inputs produce identical indices, areas,
    /// and neighbor sequences (deterministic construction, LEARNINGS L02).
    #[must_use]
    pub fn new(n_cells: usize, planet_radius: f64) -> Self {
        // Clamp to a well-formed domain WITHOUT panicking (ARCHITECTURE §5): at least the two
        // polar caps, at most MAX_CELLS, and a strictly-positive finite radius so every area is
        // finite & > 0. The upper clamp (contract says clamp, not abort) keeps an absurd
        // `n_cells > u32::MAX` from forcing a multi-gigabyte `Vec::with_capacity` process-abort.
        let n =
            u32::try_from(n_cells.clamp(2, Self::MAX_CELLS as usize)).unwrap_or(Self::MAX_CELLS);
        let radius = if planet_radius.is_finite() && planet_radius > 0.0 {
            planet_radius
        } else {
            1.0
        };

        let (bands, cap_cos_edge) = Self::build_bands(n);
        let (neighbors_flat, offsets) = Self::build_topology(n, &bands);

        Self {
            n_cells: n,
            planet_radius: radius,
            bands,
            cap_cos_edge,
            neighbors_flat,
            offsets,
        }
    }

    /// Number of cells in the grid (always `>= 2`).
    #[must_use]
    pub fn n_cells(&self) -> usize {
        self.n_cells as usize
    }

    /// Area of `cell`, in the same length units squared as the planet radius.
    ///
    /// Rescales with planet size: doubling `planet_radius` multiplies every area by `4`
    /// (area `∝ R²`). The two polar caps have area exactly the target `A = 4πR²/N`; collar
    /// cells have area `2πR²·(cos_south − cos_north)/n_lon`, equal to `A` up to the integer
    /// rounding of cells-per-band. An out-of-range `cell` returns `0.0` (no panic).
    #[must_use]
    pub fn area(&self, cell: u32) -> f64 {
        if cell >= self.n_cells {
            return 0.0;
        }
        let r2 = self.planet_radius * self.planet_radius;
        // South cap is cell 0; north cap is the last cell. Both carry the exact target area.
        if cell == 0 || cell == self.n_cells - 1 {
            // Cap solid angle is 2π·(1 − cos(edge_colatitude)); placed to equal the target A
            // exactly. Compute from the stored cap edge so it scales with R² by construction.
            return 2.0 * PI * r2 * (1.0 - self.cap_cos_edge);
        }
        match self.band_of(cell) {
            Some(band) => 2.0 * PI * r2 * (band.cos_south - band.cos_north) / f64::from(band.n_lon),
            None => 0.0,
        }
    }

    /// The cell's centroid as `(latitude_deg, longitude_deg)` — a PURE function of `n_cells` and the
    /// equal-area tessellation (the cell index order this grid fixes), NOT of `planet_radius`.
    ///
    /// This is the M-1a source coordinate the map renderer projects from (REQUIREMENTS-TUI §4 M-1a): it
    /// is ADDITIVE and computes from the SAME stored band geometry [`Grid::area`] uses, so [`Grid::new`]
    /// and every existing computation are unchanged (the kernel build stays byte-identical — the
    /// determinism / golden gate is not perturbed by adding this read-only accessor).
    ///
    /// Conventions:
    /// * latitude is in `[-90, 90]` degrees (`+90` = north pole, `-90` = south pole);
    /// * longitude is in `[-180, 180)` degrees (slice `0` of a band starts at `-180`).
    ///
    /// Per-cell rules:
    /// * the south cap (cell `0`) and the north cap (cell `n-1`) return the pole exactly
    ///   (`(-90, 0)` / `(+90, 0)`): a cap has no longitude, so `0` is the canonical choice;
    /// * a collar cell takes its latitude from the band's colatitude MIDPOINT — `colat =
    ///   acos((cos_south + cos_north) / 2)` (colatitude measured from the north pole, so `cos θ` runs
    ///   `-1` at the south edge to `+1` at the north edge), then `lat = 90 - colat_deg`; and its
    ///   longitude from the slice index `slice = cell - first_cell` as
    ///   `(slice + 0.5) / n_lon * 360 - 180` (the slice CENTER).
    ///
    /// An out-of-range `cell` returns `(0.0, 0.0)` (no panic — ARCHITECTURE §5). The `acos` here is on
    /// the READ side only (the renderer consumer), NEVER on the area / kernel path, so the
    /// "no transcendental in the area path" determinism property (LEARNINGS L02) is preserved. Rounding
    /// of the projected `(row, col)` is the consumer's responsibility (round-half-to-even, M-1a).
    #[must_use]
    pub fn centroid(&self, cell: u32) -> (f64, f64) {
        if cell >= self.n_cells {
            return (0.0, 0.0);
        }
        // Polar caps carry no longitude; return the pole exactly.
        if cell == 0 {
            return (-90.0, 0.0);
        }
        if cell == self.n_cells - 1 {
            return (90.0, 0.0);
        }
        match self.band_of(cell) {
            Some(band) => {
                // Latitude from the band's area midline. `build_bands` stores `cos_south = -u_cursor`,
                // `cos_north = -u_top` where `u = cos θ` is the area coordinate (u = +1 at the NORTH
                // pole, θ = 0). So the stored fields are `-cos θ` at each edge, and their mean is
                // `-cos θ_mid`. The colatitude-from-north is therefore `θ_mid = acos(-cos_mid)` (NOT
                // `acos(cos_mid)`, which would invert the hemisphere — the area path uses the difference
                // `cos_south − cos_north`, so a sign slip there cancels and the kernel never sees it).
                // Clamp into [-1, 1] so a tiny float excursion never makes `acos` yield NaN.
                let cos_mid = f64::midpoint(band.cos_south, band.cos_north).clamp(-1.0, 1.0);
                let colat = (-cos_mid).acos(); // θ from the NORTH pole, radians in [0, π]
                let lat = 90.0 - colat.to_degrees();
                // Longitude from the slice CENTER. `slice < n_lon` (band ownership), `n_lon >= 1`.
                let slice = cell - band.first_cell;
                let n_lon = f64::from(band.n_lon.max(1));
                let long = (f64::from(slice) + 0.5) / n_lon * 360.0 - 180.0;
                (lat, long)
            }
            // Defensive: a collar cell always has a band; an out-of-band index returns the origin.
            None => (0.0, 0.0),
        }
    }

    /// Neighbors of `cell` in FIXED, stable role order (west, east, then southward-band
    /// neighbors west→east, then northward-band neighbors west→east). The order is a pure
    /// function of the topology, identical across reconstructions of the same `N`. Every
    /// returned index is a valid in-range cell. An out-of-range `cell` returns an empty slice.
    #[must_use]
    pub fn neighbors(&self, cell: u32) -> &[u32] {
        if cell >= self.n_cells {
            return &[];
        }
        let start = self.offsets[cell as usize] as usize;
        let end = self.offsets[cell as usize + 1] as usize;
        &self.neighbors_flat[start..end]
    }

    /// Find the collar band that owns `cell` (the caps are NOT in `bands`).
    fn band_of(&self, cell: u32) -> Option<Band> {
        // Bands are contiguous and ordered; a linear scan is fine (band count grows ~√N and
        // this is not on the per-step hot path). Returns None for cap cells / out of range.
        for band in &self.bands {
            let last = band.first_cell + band.n_lon - 1;
            if cell >= band.first_cell && cell <= last {
                return Some(*band);
            }
        }
        None
    }

    /// Compute the collar bands and the polar-cap colatitude edge for `n` cells.
    ///
    /// Returns `(bands, cap_cos_edge)` where `cap_cos_edge = cos(θ_cap)` and the south cap
    /// spans colatitude `[π, θ_cap]` measured from the north pole... concretely it is the
    /// cosine value such that the cap solid angle equals the target cell solid angle.
    fn build_bands(n: u32) -> (Vec<Band>, f64) {
        // Target solid angle per cell: Ω = 4π / N. A polar cap of solid angle Ω has
        // cos(edge) = 1 − Ω/(2π) = 1 − 2/N. We orient colatitude `φ` from the SOUTH pole
        // (φ=0 at south, φ=π at north) and let `u = cos φ` run from −1 (south) to +1 (north).
        let omega_cell = 4.0 * PI / f64::from(n);
        // South cap occupies u ∈ [−1, u_cap_s]; its solid angle 2π·(u_cap_s − (−1)) = Ω.
        let cap_band_width = omega_cell / (2.0 * PI); // = 2/N in u-units
        let u_south_edge = -1.0 + cap_band_width; // top (north edge) of the south cap

        // With n == 2 there is no collar: just the two caps. cap_cos_edge stored as the
        // half-width so area() reproduces the exact target A = 2π R² (1 − cap_cos_edge).
        // Here cap_cos_edge := 1 − cap_band_width so that 1 − cap_cos_edge == cap_band_width.
        let cap_cos_edge = 1.0 - cap_band_width;
        if n == 2 {
            return (Vec::new(), cap_cos_edge);
        }

        let collar_cells = n - 2; // cells available for the collar
                                  // The collar spans u ∈ [u_south_edge, u_north_edge] symmetric about the equator.
        let u_north_edge = 1.0 - cap_band_width; // bottom (south edge) of the north cap
        let collar_u_span = u_north_edge - u_south_edge;

        // Ideal band count: keep each band's cells near-equal-area and near-square. The
        // recursive-zonal heuristic uses ~ collar_cells / (ideal cells per collar latitude).
        // We pick the number of latitude bands `n_bands` so the average band holds an integer
        // number of cells. A robust, fully-deterministic choice: n_bands = round of the
        // "ideal collar band count" = collar_u_span / ideal_band_width, where ideal_band_width
        // makes a cell roughly as tall as it is wide near the equator.
        let ideal_band_width = (omega_cell).sqrt(); // ~ angular cell size in u-units near eq.
        let n_bands_f = (collar_u_span / ideal_band_width).round();
        // At least one band; never more bands than cells. `f64_to_u32_clamped` converts
        // without an `as`-cast panic/loss and saturates a non-finite/overflowing value.
        let n_bands = f64_to_u32_clamped(n_bands_f).clamp(1, collar_cells);

        // Distribute collar_cells across n_bands so cumulative cells track equal-area u-edges,
        // then derive band u-edges from the integer cell counts (so areas are exactly the
        // band area / n_lon and the construction is closed-form & integer-driven).
        let mut bands = Vec::with_capacity(n_bands as usize);
        let mut assigned: u32 = 0;
        let mut first_cell: u32 = 1; // cell 0 is the south cap
        let mut u_cursor = u_south_edge;

        for b in 0..n_bands {
            // Cells in this band: spread collar_cells as evenly as possible, deterministically.
            // band b gets the cells whose cumulative target crosses (b+1)/n_bands.
            // This quotient is <= collar_cells (since b+1 <= n_bands), so it fits in u32.
            let target_end =
                u32::try_from((u64::from(collar_cells) * u64::from(b + 1)) / u64::from(n_bands))
                    .unwrap_or(collar_cells);
            let n_lon = (target_end - assigned).max(1);
            assigned = target_end;

            // u-edge for the top of this band: proportional to assigned cells over collar so
            // each band carries equal area (equal Δu per cell). Last band ends exactly at
            // u_north_edge to avoid accumulated rounding drift.
            let u_top = if b == n_bands - 1 {
                u_north_edge
            } else {
                u_south_edge + collar_u_span * (f64::from(assigned) / f64::from(collar_cells))
            };

            // In our south-origin orientation, u = cos φ_from_south. Colatitude-from-NORTH
            // pole `θ` has cos θ = −u (north pole is u=+1 → θ=0). Cell area uses the band's
            // cos(θ) edges; with cos θ = −u, cos_south = −u_cursor, cos_north = −u_top, and
            // cos_south − cos_north = u_top − u_cursor = the band's Δu (always positive).
            bands.push(Band {
                cos_south: -u_cursor,
                cos_north: -u_top,
                n_lon,
                first_cell,
            });

            first_cell += n_lon;
            u_cursor = u_top;
        }

        (bands, cap_cos_edge)
    }

    /// Build the FIXED-order neighbor lists (CSR `offsets` + `neighbors_flat`).
    ///
    /// Neighbor role order per cell: west wrap, east wrap, southward-band neighbors (west→east
    /// by longitude overlap), then northward-band neighbors (west→east). Poles connect to the
    /// full adjacent ring in ascending longitude index.
    fn build_topology(n: u32, bands: &[Band]) -> (Vec<u32>, Vec<u32>) {
        let mut flat: Vec<u32> = Vec::new();
        let mut offsets: Vec<u32> = Vec::with_capacity(n as usize + 1);
        offsets.push(0);

        let south_cap: u32 = 0;
        let north_cap: u32 = n - 1;

        if bands.is_empty() {
            // n == 2: the two caps are each other's only neighbor.
            // South cap (0):
            flat.push(north_cap);
            offsets.push(u32::try_from(flat.len()).unwrap_or(u32::MAX));
            // North cap (1):
            flat.push(south_cap);
            offsets.push(u32::try_from(flat.len()).unwrap_or(u32::MAX));
            return (flat, offsets);
        }

        // --- South cap: neighbors are the whole first band, ascending longitude. ---
        let first_band = bands[0];
        for s in 0..first_band.n_lon {
            flat.push(first_band.first_cell + s);
        }
        offsets.push(u32::try_from(flat.len()).unwrap_or(u32::MAX));

        // --- Collar cells, band by band, slice by slice. ---
        for (bi, band) in bands.iter().enumerate() {
            for s in 0..band.n_lon {
                // West / East wrap within the same band.
                //   n_lon == 1: no intra-band wrap (west == east == self) — emit neither.
                //   n_lon == 2: the longitude wrap makes west == east (both resolve to the one
                //               other slice) — emit it exactly ONCE (as the west neighbor) to
                //               avoid a duplicate entry (degenerate 2-cell band).
                //   n_lon >= 3: west and east are distinct — emit both, preserving the fixed
                //               role order (west, then east).
                if band.n_lon > 1 {
                    let west = band.first_cell + (s + band.n_lon - 1) % band.n_lon;
                    flat.push(west);
                    if band.n_lon >= 3 {
                        let east = band.first_cell + (s + 1) % band.n_lon;
                        flat.push(east);
                    }
                }

                // Southward neighbors: the previous band (or the south cap for band 0),
                // by longitude-fraction overlap, ascending.
                if bi == 0 {
                    flat.push(south_cap);
                } else {
                    Self::push_overlap(&mut flat, band, s, &bands[bi - 1]);
                }

                // Northward neighbors: the next band (or the north cap for the last band).
                if bi == bands.len() - 1 {
                    flat.push(north_cap);
                } else {
                    Self::push_overlap(&mut flat, band, s, &bands[bi + 1]);
                }

                offsets.push(u32::try_from(flat.len()).unwrap_or(u32::MAX));
            }
        }

        // --- North cap: neighbors are the whole last band, ascending longitude. ---
        let last_band = bands[bands.len() - 1];
        for s in 0..last_band.n_lon {
            flat.push(last_band.first_cell + s);
        }
        offsets.push(u32::try_from(flat.len()).unwrap_or(u32::MAX));

        (flat, offsets)
    }

    /// Push the cells of `other` band that overlap slice `s` of `band` in longitude fraction,
    /// in ascending longitude index. Two slices overlap iff their `[start, end)` longitude
    /// fractions intersect with positive measure. This is a pure function of the integer
    /// slice counts, so the neighbor order is deterministic and stable.
    ///
    /// Only the small contiguous window of `other` slices that *can* overlap `[s/m, (s+1)/m)`
    /// is examined — derived directly from the integer slice counts — so this is `O(overlap)`,
    /// not `O(other.n_lon)`. That keeps whole-grid construction near-linear in `N` even at the
    /// `MAX_CELLS` clamp (a full-band rescan per slice would make `Grid::new` ~`O(N·√N)`, which
    /// turns the "clamp, not abort" guarantee into an effective hang at large `n_cells`). The
    /// emitted set and W→E order are identical to a full scan: the same positive-measure float
    /// test gates each candidate, and the candidate window is widened by one slice on each side
    /// to absorb any boundary float-rounding.
    fn push_overlap(flat: &mut Vec<u32>, band: &Band, s: u32, other: &Band) {
        let this_n = f64::from(band.n_lon);
        let other_n = f64::from(other.n_lon);
        let this_start = f64::from(s) / this_n;
        let this_end = f64::from(s + 1) / this_n;

        // Candidate `other` window: an `o` slice can overlap only if `o < this_end·other_n`
        // and `o + 1 > this_start·other_n`. Take a one-slice margin on each side for float
        // rounding, then clamp into `[0, other.n_lon)`; the per-candidate test below is exact.
        let lo_idx = (this_start * other_n).floor();
        let hi_idx = (this_end * other_n).ceil();
        let o_lo = f64_to_u32_clamped(lo_idx).saturating_sub(1);
        let o_hi = f64_to_u32_clamped(hi_idx)
            .saturating_add(1)
            .min(other.n_lon);

        for o in o_lo..o_hi {
            let o_start = f64::from(o) / other_n;
            let o_end = f64::from(o + 1) / other_n;
            // Positive-measure overlap on the [0,1) longitude circle (no wrap split needed:
            // both partitions start at 0, so intervals are simple).
            let lo = this_start.max(o_start);
            let hi = this_end.min(o_end);
            if hi - lo > 1e-12 {
                flat.push(other.first_cell + o);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Grid sizes exercised across tests: includes the degenerate caps-only grid, small grids
    /// where bands hold few cells, and the default from `ages-constants`.
    fn test_sizes() -> Vec<usize> {
        vec![
            2,
            3,
            // n == 4 is a single collar band with n_lon == 2 (the degenerate 2-cell band where
            // the longitude wrap makes west == east). Including it exercises the no-duplicate /
            // symmetry / in-range tests against that degenerate band (root cause of L11).
            4,
            5,
            6,
            8,
            12,
            42,
            100,
            642,
            ages_constants::ConstantsTable::provisional().n_cells_default as usize,
        ]
    }

    /// Cell count as `u32` (every test grid is small; `n_cells` always fits).
    fn nc(g: &Grid) -> u32 {
        u32::try_from(g.n_cells()).unwrap_or(u32::MAX)
    }

    /// Mean (target) cell area on the unit sphere for a grid of `g.n_cells()` cells.
    fn unit_mean_area(g: &Grid) -> f64 {
        4.0 * PI / f64::from(nc(g))
    }

    /// True iff `x` is exactly `+0.0`/`-0.0` (the sentinel returned for out-of-range cells),
    /// compared by bit pattern so the strict-float-cmp lint stays satisfied.
    fn is_zero(x: f64) -> bool {
        // +0.0 and -0.0 differ only in the sign bit; mask it off before the bit compare.
        (x.to_bits() & !(1_u64 << 63)) == 0
    }

    #[test]
    fn f64_to_u32_clamped_saturates() {
        // The band-count conversion saturates (never panics/wraps) on the defensive edges.
        assert_eq!(f64_to_u32_clamped(f64::NAN), 0);
        assert_eq!(f64_to_u32_clamped(-1.0), 0);
        assert_eq!(f64_to_u32_clamped(0.0), 0);
        assert_eq!(f64_to_u32_clamped(7.0), 7);
        // Non-finite is rejected by the finiteness guard (returns 0, not the saturation path).
        assert_eq!(f64_to_u32_clamped(f64::INFINITY), 0);
        // A finite value at/above u32::MAX saturates to u32::MAX.
        assert_eq!(f64_to_u32_clamped(1e30), u32::MAX);
        assert_eq!(f64_to_u32_clamped(f64::from(u32::MAX)), u32::MAX);
    }

    #[test]
    fn n_cells_is_respected_and_clamped() {
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            assert_eq!(g.n_cells(), n.max(2));
        }
        // Below-minimum and zero clamp up to 2 (no panic, well-formed topology).
        assert_eq!(Grid::new(0, 1.0).n_cells(), 2);
        assert_eq!(Grid::new(1, 1.0).n_cells(), 2);
    }

    #[test]
    fn absurd_n_cells_is_clamped_not_aborted() {
        // An absurd `n_cells` (well past u32::MAX) is clamped down to MAX_CELLS instead of
        // forcing a multi-gigabyte allocation / process-abort (contract: clamp, not abort).
        let g = Grid::new(usize::MAX, 1.0);
        assert_eq!(g.n_cells(), Grid::MAX_CELLS as usize);
    }

    #[test]
    fn radius_is_clamped_to_positive_finite() {
        // Non-finite / non-positive radius clamps to 1.0 so areas stay finite & positive.
        for bad in [0.0, -3.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let g = Grid::new(100, bad);
            let total: f64 = (0..nc(&g)).map(|c| g.area(c)).sum();
            assert!(total.is_finite() && total > 0.0);
            // Clamped radius is 1.0 => total area ≈ 4π.
            assert!((total - 4.0 * PI).abs() < 1e-9, "total={total}");
        }
    }

    #[test]
    fn areas_sum_to_sphere_surface() {
        for &n in &test_sizes() {
            for &r in &[1.0_f64, 2.5, 6_371_000.0] {
                let g = Grid::new(n, r);
                let total: f64 = (0..nc(&g)).map(|c| g.area(c)).sum();
                let expected = 4.0 * PI * r * r;
                let rel = (total - expected).abs() / expected;
                assert!(
                    rel < 1e-12,
                    "n={n} r={r}: total={total} expected={expected} rel={rel}"
                );
            }
        }
    }

    #[test]
    fn cells_are_near_equal_area() {
        // Each cell area within a stated ratio of the mean. Caps are exact; collar cells
        // deviate only by integer cells-per-band rounding. We assert a generous, scheme-true
        // bound that tightens as N grows.
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            let mean = unit_mean_area(&g);
            for c in 0..nc(&g) {
                let a = g.area(c);
                assert!(a > 0.0, "n={n} cell={c} area={a}");
                let ratio = a / mean;
                // Bound: collar bands hold an integer cell count, so the worst-case area
                // deviation is bounded. Small grids are the loosest; assert within 3x/0.33x.
                assert!(
                    (0.30..=3.0).contains(&ratio),
                    "n={n} cell={c} ratio={ratio} (a={a} mean={mean})"
                );
            }
        }
        // For a reasonably large grid the spread is tight (within ~25% of the mean).
        let g = Grid::new(10_242, 1.0);
        let mean = unit_mean_area(&g);
        let mut min_r = f64::INFINITY;
        let mut max_r = f64::NEG_INFINITY;
        for c in 0..nc(&g) {
            let ratio = g.area(c) / mean;
            min_r = min_r.min(ratio);
            max_r = max_r.max(ratio);
        }
        assert!(min_r > 0.75 && max_r < 1.30, "min_r={min_r} max_r={max_r}");
    }

    #[test]
    fn area_scales_with_radius_squared() {
        for &n in &test_sizes() {
            let g1 = Grid::new(n, 1.0);
            let g2 = Grid::new(n, 2.0);
            for c in 0..nc(&g1) {
                let a1 = g1.area(c);
                let a2 = g2.area(c);
                // Doubling R quadruples each cell's area.
                assert!(
                    (a2 - 4.0 * a1).abs() < 1e-12 * a1.max(1.0),
                    "n={n} c={c} a1={a1} a2={a2}"
                );
            }
        }
    }

    #[test]
    fn out_of_range_area_is_zero() {
        let g = Grid::new(100, 1.0);
        assert!(is_zero(g.area(nc(&g))));
        assert!(is_zero(g.area(u32::MAX)));
    }

    #[test]
    fn out_of_range_neighbors_is_empty() {
        let g = Grid::new(100, 1.0);
        assert!(g.neighbors(nc(&g)).is_empty());
        assert!(g.neighbors(u32::MAX).is_empty());
    }

    #[test]
    fn every_neighbor_is_in_range() {
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            let count = nc(&g);
            for c in 0..count {
                for &nb in g.neighbors(c) {
                    assert!(nb < count, "n={n} cell={c} neighbor={nb} out of range");
                    assert_ne!(nb, c, "n={n} cell={c} is its own neighbor");
                }
            }
        }
    }

    #[test]
    fn neighbor_relation_is_symmetric() {
        // If a is a neighbor of b, b is a neighbor of a (undirected adjacency).
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            let count = nc(&g);
            for c in 0..count {
                for &nb in g.neighbors(c) {
                    assert!(
                        g.neighbors(nb).contains(&c),
                        "n={n}: {c} lists {nb} but {nb} does not list {c}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_cell_has_neighbors() {
        // No isolated cells: every cell has at least one neighbor at every tested size.
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            for c in 0..nc(&g) {
                assert!(
                    !g.neighbors(c).is_empty(),
                    "n={n} cell={c} has no neighbors"
                );
            }
        }
    }

    #[test]
    fn neighbor_lists_have_no_duplicates() {
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            for c in 0..nc(&g) {
                let nbs = g.neighbors(c);
                for i in 0..nbs.len() {
                    for j in (i + 1)..nbs.len() {
                        assert_ne!(
                            nbs[i], nbs[j],
                            "n={n} cell={c} duplicate neighbor {}",
                            nbs[i]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn construction_is_deterministic() {
        // Two builds with identical args => identical n_cells, areas, and neighbor sequences.
        for &n in &test_sizes() {
            let a = Grid::new(n, 6_371_000.0);
            let b = Grid::new(n, 6_371_000.0);
            assert_eq!(a.n_cells(), b.n_cells());
            for c in 0..nc(&a) {
                assert_eq!(
                    a.area(c).to_bits(),
                    b.area(c).to_bits(),
                    "n={n} c={c} area differs"
                );
                assert_eq!(
                    a.neighbors(c),
                    b.neighbors(c),
                    "n={n} c={c} neighbors differ"
                );
            }
        }
    }

    #[test]
    fn neighbor_order_is_stable_per_cell() {
        // Re-asking the same cell yields the identical sequence (not a set); and a fresh grid
        // of the same N reproduces the exact same topology, byte for byte.
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            for c in 0..nc(&g) {
                assert_eq!(g.neighbors(c), g.neighbors(c));
            }
            let g2 = Grid::new(n, 999.0); // different radius must NOT change topology
            for c in 0..nc(&g) {
                assert_eq!(
                    g.neighbors(c),
                    g2.neighbors(c),
                    "n={n} cell={c}: topology depends on radius (it must not)"
                );
            }
        }
    }

    #[test]
    fn two_cell_band_has_no_duplicate_neighbors() {
        // Regression for L11: n == 4 is a single collar band with n_lon == 2, where the
        // longitude wrap makes west == east. The east neighbor must be emitted only when it is
        // distinct from west (n_lon >= 3), so the 2-cell band yields a duplicate-free list.
        let g = Grid::new(4, 1.0);
        assert_eq!(g.n_cells(), 4);
        for c in 0..nc(&g) {
            let nbs = g.neighbors(c);
            for i in 0..nbs.len() {
                for j in (i + 1)..nbs.len() {
                    assert_ne!(
                        nbs[i], nbs[j],
                        "n=4 cell={c} duplicate neighbor {} in {nbs:?}",
                        nbs[i]
                    );
                }
            }
        }
        // The two collar cells (1, 2) are each other's single zonal neighbor, plus the two caps.
        assert_eq!(g.neighbors(1), &[2, 0, 3]);
        assert_eq!(g.neighbors(2), &[1, 0, 3]);
    }

    #[test]
    fn caps_only_grid_topology() {
        // N == 2: south cap (0) and north cap (1) are each other's sole neighbor; each area is
        // exactly half the sphere.
        let g = Grid::new(2, 1.0);
        assert_eq!(g.n_cells(), 2);
        assert_eq!(g.neighbors(0), &[1]);
        assert_eq!(g.neighbors(1), &[0]);
        assert!((g.area(0) - 2.0 * PI).abs() < 1e-12);
        assert!((g.area(1) - 2.0 * PI).abs() < 1e-12);
    }

    #[test]
    fn caps_carry_exact_target_area() {
        // Both polar caps must carry exactly the target cell area A = 4π/N (radius 1).
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            let target = unit_mean_area(&g);
            assert!((g.area(0) - target).abs() < 1e-12, "n={n} south cap");
            assert!(
                (g.area(nc(&g) - 1) - target).abs() < 1e-12,
                "n={n} north cap"
            );
        }
    }

    #[test]
    fn neighbor_count_is_sane_for_scheme() {
        // Caps connect to the full adjacent ring; interior cells have at least the 2 zonal
        // (west/east) neighbors plus >=1 south and >=1 north neighbor (>=4 total). Single-cell
        // bands lose the west/east pair but still connect south & north.
        let g = Grid::new(642, 1.0);
        let count = nc(&g);
        // Interior collar cells (not caps) in multi-cell bands have >= 4 neighbors.
        for c in 1..(count - 1) {
            let degree = g.neighbors(c).len();
            assert!(degree >= 2, "cell {c} has too few neighbors: {degree}");
        }
        // Caps connect to a whole ring (>= 1).
        assert!(!g.neighbors(0).is_empty());
        assert!(!g.neighbors(count - 1).is_empty());
    }

    #[test]
    fn centroid_poles_are_exact() {
        // The south cap (cell 0) and north cap (cell n-1) return the poles exactly, longitude 0.
        for &n in &test_sizes() {
            let g = Grid::new(n, 6_371_000.0);
            let (south_lat, south_long) = g.centroid(0);
            assert!(
                (south_lat - (-90.0)).abs() < 1e-12,
                "n={n} south lat={south_lat}"
            );
            assert!(south_long.abs() < 1e-12, "n={n} south long={south_long}");
            let (north_lat, north_long) = g.centroid(nc(&g) - 1);
            assert!(
                (north_lat - 90.0).abs() < 1e-12,
                "n={n} north lat={north_lat}"
            );
            assert!(north_long.abs() < 1e-12, "n={n} north long={north_long}");
        }
    }

    #[test]
    fn centroid_collar_cell_is_in_range() {
        // Every collar cell's centroid is a valid lat in [-90, 90] and a long in [-180, 180).
        for &n in &test_sizes() {
            let g = Grid::new(n, 1.0);
            let count = nc(&g);
            // Skip the two caps; exercise the collar cells.
            for c in 1..count.saturating_sub(1) {
                let (lat, long) = g.centroid(c);
                assert!(
                    (-90.0..=90.0).contains(&lat),
                    "n={n} cell={c} lat={lat} out of [-90, 90]"
                );
                assert!(
                    (-180.0..180.0).contains(&long),
                    "n={n} cell={c} long={long} out of [-180, 180)"
                );
            }
        }
    }

    #[test]
    fn centroid_is_radius_independent_and_deterministic() {
        // The centroid is a pure function of n_cells (the tessellation), never of planet_radius.
        for &n in &test_sizes() {
            let g1 = Grid::new(n, 1.0);
            let g2 = Grid::new(n, 6_371_000.0);
            for c in 0..nc(&g1) {
                let (a_lat, a_long) = g1.centroid(c);
                let (b_lat, b_long) = g2.centroid(c);
                assert_eq!(
                    a_lat.to_bits(),
                    b_lat.to_bits(),
                    "n={n} c={c} lat radius-dependent"
                );
                assert_eq!(
                    a_long.to_bits(),
                    b_long.to_bits(),
                    "n={n} c={c} long radius-dependent"
                );
            }
        }
    }

    #[test]
    fn centroid_out_of_range_is_origin() {
        let g = Grid::new(100, 1.0);
        assert_eq!(g.centroid(nc(&g)), (0.0, 0.0));
        assert_eq!(g.centroid(u32::MAX), (0.0, 0.0));
    }

    #[test]
    // The cap centroids are EXACT hardcoded constants (±90.0), so an exact `==` is correct here.
    #[allow(clippy::float_cmp)]
    fn centroid_latitude_increases_south_to_north() {
        // Cell index order is south → north. Assert (a) the poles, (b) the SOUTHERNMOST collar cell
        // (index 1) is in the SOUTHERN hemisphere and the NORTHERNMOST (index n-2) in the NORTHERN
        // hemisphere — this is what catches a HEMISPHERE INVERSION (a range-only check passes on the
        // inverted values), and (c) band-midline latitude is monotone NON-DECREASING with cell index.
        let g = Grid::new(642, 1.0);
        let n = nc(&g);
        assert_eq!(g.centroid(0).0, -90.0, "south cap is -90");
        assert_eq!(g.centroid(n - 1).0, 90.0, "north cap is +90");
        let (south_collar, _) = g.centroid(1);
        let (north_collar, _) = g.centroid(n - 2);
        assert!(
            south_collar < 0.0,
            "the southernmost collar cell is in the SOUTHERN hemisphere, got {south_collar}"
        );
        assert!(
            north_collar > 0.0,
            "the northernmost collar cell is in the NORTHERN hemisphere, got {north_collar}"
        );
        // Latitude is monotone non-decreasing as the cell index advances south→north.
        let mut prev = -90.0;
        for c in 0..n {
            let (lat, long) = g.centroid(c);
            assert!(
                lat >= prev - 1e-9,
                "cell={c} lat={lat} went backwards from {prev}"
            );
            assert!(
                (-90.0..=90.0).contains(&lat),
                "cell={c} lat={lat} out of range"
            );
            assert!(
                (-180.0..180.0).contains(&long),
                "cell={c} long={long} out of range"
            );
            prev = lat;
        }
    }
}
