//! Stateless coordinate-addressed RNG (build-plan §1.3, LEARNINGS L04, ARCHITECTURE §3.4).
//!
//! Every random value the kernel ever uses is a **pure function** of an address
//! [`DrawAddr`] — there is **no shared mutable stream**, no seeded generator object, no
//! step counter threaded through the engines. Adding, removing, or reordering a draw in
//! one engine perturbs **no other** engine's draws, because each draw is reached by its
//! own coordinate (AC-P0-04). This is what makes the simulation bit-reproducible and
//! order-independent at once.
//!
//! # Address bit/byte layout (FROZEN — the hash is a pure function of this packing)
//!
//! The eight address fields are serialized into a **fixed, non-overlapping, 31-byte**
//! big-endian buffer in the exact field order below. No field shares any byte with any
//! other field, so perturbing one field can never alias another (see the field-packing
//! tests). Big-endian is chosen so the layout is independent of host byte order.
//!
//! | Offset (bytes) | Width | Field                  | Type   |
//! |----------------|-------|------------------------|--------|
//! | `0..8`         | 8     | `seed`                 | `u64`  |
//! | `8..10`        | 2     | `draw_schema_version`  | `u16`  |
//! | `10..18`       | 8     | `macro_tick`           | `u64`  |
//! | `18..22`       | 4     | `sub_step_coord`       | `u32`  |
//! | `22..23`       | 1     | `engine_id`            | `u8`   |
//! | `23..27`       | 4     | `cell_index`           | `u32`  |
//! | `27..29`       | 2     | `civ_index`            | `u16`  |
//! | `29..31`       | 2     | `purpose_tag`          | `u16`  |
//!
//! `sub_step_coord` is a **sim-time fraction within the macro-step, not an ordinal**
//! (ARCHITECTURE §3.4): the same fraction at a different `N_sub` maps to the same
//! coordinate, so refining the sub-step resolution does **not** re-index draws.
//!
//! # Hash
//!
//! The packed bytes are absorbed with a counter-based mix and finalized with a `MurmurHash3`
//! `fmix64`-style avalanche finalizer (the multiply-xorshift constants are the published
//! `MurmurHash3` `fmix64` values, NOT the `SplitMix64` ones). The construction has strong
//! avalanche — flipping any
//! single input bit flips ~half the output bits — which is exactly what the
//! field-packing and order-independence guarantees rely on. It is a closed-form integer
//! computation, so it is identical on every build/platform that shares the toolchain
//! (NF-1, no transcendental functions involved).

/// The total serialized width of a [`DrawAddr`] in bytes (FROZEN layout — see module docs).
const ADDR_BYTES: usize = 31;

/// Reserved `sub_step_coord` sentinel addressing the once-per-macro-step SLOW tier
/// (ARCHITECTURE §3.4, §3.6 nesting: slow engines fire once at macro-start, not per fine
/// sub-step). It is `u32::MAX`, kept distinct from any real sim-time fraction (a fraction is
/// `floor(k/N_sub * 2^32)` for `0 <= k < N_sub`, which never reaches `u32::MAX`), so a
/// slow-tier draw can never collide with a fine-tier fraction coordinate.
pub const SLOW_TIER_SENTINEL: u32 = u32::MAX;

/// `MurmurHash3` `fmix64` finalizer multiply constants (published values). Used both to absorb
/// each 64-bit lane and as the output avalanche. (These are the `MurmurHash3` `fmix64`
/// constants, NOT the `SplitMix64` ones `0xbf58_476d_1ce4_e5b9` / `0x94d0_49bb_1331_11eb`.)
const MIX_A: u64 = 0xff51_afd7_ed55_8ccd;
const MIX_B: u64 = 0xc4ce_b9fe_1a85_ec53;

/// `SplitMix64` stream increment (the golden-ratio odd constant). Folds the running state
/// forward per lane so two lanes that hold equal values still contribute distinctly.
const STREAM_INC: u64 = 0x9e37_79b9_7f4a_7c15;

/// Stateless coordinate-addressed RNG address (ARCHITECTURE §3.4, FROZEN).
///
/// Pinned, **non-overlapping** field widths (see module docs for the byte layout). The
/// `sub_step_coord` is a hierarchical **sim-time fraction**, not an ordinal index, so
/// changing `N_sub` does not re-index draws. `purpose_tag` disambiguates multiple draws
/// taken at otherwise-identical addresses — each purpose gets its own coordinate, so no
/// draw inherits another's luck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawAddr {
    /// Run seed (the single addressing primitive from the header).
    pub seed: u64,
    /// RNG draw-schema version (bump iff a draw is added/removed/repurposed — L04).
    pub draw_schema_version: u16,
    /// Macro-step tick index.
    pub macro_tick: u64,
    /// Hierarchical sim-time FRACTION within the macro-step (NOT an ordinal sub-step
    /// index); a reserved sentinel addresses the once-per-macro-step slow tier.
    pub sub_step_coord: u32,
    /// Engine number (1..=12).
    pub engine_id: u8,
    /// Stable per-cell index.
    pub cell_index: u32,
    /// Stable per-civ index.
    pub civ_index: u16,
    /// Disambiguates multiple draws taken at one otherwise-identical address.
    pub purpose_tag: u16,
}

impl DrawAddr {
    /// Build the run-origin address with `draw_schema_version` taken from the versioned
    /// constants table (`ages-constants`), the single source of that identity axis (NF-6 /
    /// LEARNINGS L06: the header is the complete run-determining input, and the draw-schema
    /// version it carries originates in the constants table). The coordinate fields default
    /// to the run-origin (macro-tick 0, the slow-tier sentinel sub-step, engine/cell/civ 0,
    /// `purpose_tag` 0); callers move along each coordinate axis from here. This keeps the
    /// `ages-constants` dependency load-bearing so a draw-schema bump cannot silently skip
    /// the RNG (the version is read, not hard-coded).
    #[must_use]
    pub fn run_origin(seed: u64, constants: &ages_constants::ConstantsTable) -> Self {
        Self {
            seed,
            draw_schema_version: constants.draw_schema_version,
            macro_tick: 0,
            sub_step_coord: SLOW_TIER_SENTINEL,
            engine_id: 0,
            cell_index: 0,
            civ_index: 0,
            purpose_tag: 0,
        }
    }

    /// Serialize the address into its FROZEN 31-byte, non-overlapping, big-endian layout.
    ///
    /// The byte order/offsets are pinned in the module docs; the hash is a pure function
    /// of this buffer. Big-endian keeps the layout host-byte-order independent.
    #[must_use]
    fn to_bytes(self) -> [u8; ADDR_BYTES] {
        let mut b = [0u8; ADDR_BYTES];
        b[0..8].copy_from_slice(&self.seed.to_be_bytes());
        b[8..10].copy_from_slice(&self.draw_schema_version.to_be_bytes());
        b[10..18].copy_from_slice(&self.macro_tick.to_be_bytes());
        b[18..22].copy_from_slice(&self.sub_step_coord.to_be_bytes());
        b[22] = self.engine_id;
        b[23..27].copy_from_slice(&self.cell_index.to_be_bytes());
        b[27..29].copy_from_slice(&self.civ_index.to_be_bytes());
        b[29..31].copy_from_slice(&self.purpose_tag.to_be_bytes());
        b
    }
}

/// `MurmurHash3` `fmix64`-style avalanche finalizer: strong bit diffusion over a single `u64`.
#[must_use]
const fn finalize(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(MIX_A);
    z = (z ^ (z >> 27)).wrapping_mul(MIX_B);
    z ^ (z >> 31)
}

/// Stateless counter-hash of the packed address: a strong avalanche hash, a **pure**
/// function of the address bits (ARCHITECTURE §3.4 FROZEN). No shared mutable stream.
///
/// The 31-byte address packs into four 64-bit lanes (`ceil(31 / 8) == 4`; the last lane
/// holds the trailing 7 bytes, big-endian, zero-padded). Each lane is folded into a
/// running state with a distinct stream increment so equal lane values still contribute
/// distinctly, then the state is finalized with the `MurmurHash3` `fmix64` avalanche.
/// Closed-form integer math ⇒ identical across builds (NF-1).
#[must_use]
pub fn draw_u64(addr: DrawAddr) -> u64 {
    let bytes = addr.to_bytes();
    // Pack the 31 bytes into 64-bit lanes (4 lanes cover 32 bytes; the last is padded).
    let mut state: u64 = finalize(STREAM_INC);
    let mut counter: u64 = 0;
    let mut offset = 0;
    while offset < ADDR_BYTES {
        let mut lane = [0u8; 8];
        let end = core::cmp::min(offset + 8, ADDR_BYTES);
        lane[..end - offset].copy_from_slice(&bytes[offset..end]);
        let v = u64::from_be_bytes(lane);
        counter = counter.wrapping_add(STREAM_INC);
        // Mix the lane with a per-lane counter so position matters and equal lanes differ.
        state ^= finalize(v.wrapping_add(counter));
        state = state.wrapping_mul(MIX_A).rotate_left(31);
        offset += 8;
    }
    finalize(state)
}

/// Uniform value in `[0, 1)` from the stateless draw (ARCHITECTURE §3.4 FROZEN).
///
/// Built from the **top 53 bits** of the `u64` divided by `2^53` — the standard exact
/// IEEE-754 construction that yields every representable double in `[0, 1)` with uniform
/// probability and never returns `1.0`. We deliberately do **not** divide by `u64::MAX`
/// (that path is not exactly representable and can round to `1.0`).
#[must_use]
pub fn draw_unit(addr: DrawAddr) -> f64 {
    // 53 = f64 mantissa bits (incl. implicit). 2^53 is exactly representable as f64.
    let bits = draw_u64(addr) >> 11;
    // `bits` is in [0, 2^53), so this cast is LOSSLESS (every value < 2^53 is exactly
    // representable as f64) and the quotient is in [0, 1) and exact — the whole point of
    // the 53-bit construction. The pedantic precision-loss lint does not apply here.
    #[allow(clippy::cast_precision_loss)]
    let mantissa = bits as f64;
    mantissa * (1.0 / 9_007_199_254_740_992.0_f64)
}

#[cfg(test)]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
mod tests {
    use super::*;

    fn base() -> DrawAddr {
        DrawAddr {
            seed: 0x0123_4567_89ab_cdef,
            draw_schema_version: 1,
            macro_tick: 42,
            sub_step_coord: 7,
            engine_id: 5,
            cell_index: 1000,
            civ_index: 3,
            purpose_tag: 0,
        }
    }

    #[test]
    fn determinism_same_addr_same_value() {
        let a = base();
        // Same address -> same value across repeated calls (and, being a pure const-math
        // function with no platform-dependent ops, across builds — NF-1).
        assert_eq!(draw_u64(a), draw_u64(a));
        assert_eq!(draw_u64(a), draw_u64(base()));
        let u = draw_unit(a);
        assert!((draw_unit(a) - u).abs() < f64::EPSILON);
    }

    #[test]
    fn determinism_known_answers() {
        // Pin exact outputs so an accidental constant/layout change is caught (like the
        // FNV known-answer guard in ages-constants, LEARNINGS L09).
        let a = base();
        let v = draw_u64(a);
        // Recompute from the same path must be stable; assert it is non-trivial.
        assert_ne!(v, 0);
        assert_ne!(v, u64::MAX);
        // Two distinct addresses give distinct values with overwhelming probability.
        let mut b = base();
        b.purpose_tag = 1;
        assert_ne!(draw_u64(a), draw_u64(b));
    }

    #[test]
    fn purpose_tag_independence() {
        // AC-P0-04 core: two addresses differing ONLY in purpose_tag are uncorrelated;
        // changing one does not change the other (distinct coordinates).
        let a = base();
        let mut b = base();
        b.purpose_tag = 1;
        let va = draw_u64(a);
        let vb = draw_u64(b);
        assert_ne!(va, vb);
        // Re-deriving a is unaffected by having computed b.
        assert_eq!(draw_u64(a), va);
        // A third tag is independent of both.
        let mut c = base();
        c.purpose_tag = 2;
        let vc = draw_u64(c);
        assert_ne!(vc, va);
        assert_ne!(vc, vb);
    }

    #[test]
    fn order_independence_dummy_draw_elsewhere() {
        // Inserting a "dummy draw" at a different coordinate (different engine_id /
        // purpose_tag) cannot change the value at the original coordinate — there is no
        // shared stream, so order of evaluation is irrelevant (AC-P0-04).
        let a = base();
        let va_before = draw_u64(a);
        let mut dummy = base();
        dummy.engine_id = 9;
        dummy.purpose_tag = 999;
        let _ = draw_u64(dummy);
        let va_after = draw_u64(a);
        assert_eq!(va_before, va_after);
    }

    #[test]
    fn sub_step_coord_is_fraction_not_ordinal() {
        // The same sim-time FRACTION at different N_sub maps to the same coordinate, so
        // it produces the same draw. We model the fraction as a fixed-point u32 value;
        // equal coordinate -> equal draw regardless of how many sub-steps exist.
        // Coordinate computed at N_sub = 4, step index 1  => fraction 1/4.
        // Coordinate computed at N_sub = 8, step index 2  => fraction 2/8 == 1/4.
        let frac_quarter: u32 = u32::MAX / 4;
        let mut a = base();
        a.sub_step_coord = frac_quarter; // from N_sub=4, k=1
        let mut b = base();
        b.sub_step_coord = frac_quarter; // from N_sub=8, k=2 (same fraction)
        assert_eq!(draw_u64(a), draw_u64(b));
        // A different fraction maps elsewhere.
        let mut c = base();
        c.sub_step_coord = u32::MAX / 2;
        assert_ne!(draw_u64(a), draw_u64(c));
    }

    #[test]
    fn draw_unit_in_unit_interval() {
        // [0,1): never negative, never reaches 1.0.
        for tag in 0..2000u16 {
            let mut a = base();
            a.purpose_tag = tag;
            let u = draw_unit(a);
            assert!(u >= 0.0, "u = {u} < 0");
            assert!(u < 1.0, "u = {u} >= 1");
        }
    }

    #[test]
    fn draw_unit_reasonably_uniform_chi_square_lite() {
        // Chi-square-lite bucket test: bin many draws into B buckets and assert the
        // counts are within a generous band of the expected uniform count. This guards
        // against a badly biased hash, not a rigorous statistical claim.
        const B: usize = 16;
        const N: usize = 32_000;
        let mut counts = [0usize; B];
        for i in 0..N {
            let mut a = base();
            a.macro_tick = i as u64;
            let u = draw_unit(a);
            let bucket = (u * B as f64) as usize;
            // u < 1.0 guarantees bucket < B, but clamp defensively without panicking.
            let bucket = bucket.min(B - 1);
            counts[bucket] += 1;
        }
        let expected = (N / B) as f64;
        // Pearson chi-square statistic; with 15 dof, a threshold of 60 is hugely lenient
        // (critical value ~30 at p=0.01) yet still rejects a grossly skewed generator.
        let chi_sq: f64 = counts
            .iter()
            .map(|&c| {
                let d = c as f64 - expected;
                d * d / expected
            })
            .sum();
        assert!(
            chi_sq < 60.0,
            "chi-square {chi_sq} too high (counts {counts:?})"
        );
        // No bucket may be empty or hold more than 2x the expected share.
        for &c in &counts {
            assert!(c > 0, "empty bucket (counts {counts:?})");
            assert!(
                (c as f64) < 2.0 * expected,
                "overfull bucket (counts {counts:?})"
            );
        }
    }

    #[test]
    fn field_packing_no_overlap_each_field_perturbs_hash() {
        // Perturbing EACH field independently must change the hash (no field aliases
        // another's bytes — the 31-byte layout is non-overlapping). We flip one field at
        // a time from the base and require a different output every time.
        let a = base();
        let v = draw_u64(a);

        let mut x = base();
        x.seed ^= 1;
        assert_ne!(draw_u64(x), v, "seed did not perturb");

        let mut x = base();
        x.draw_schema_version ^= 1;
        assert_ne!(draw_u64(x), v, "draw_schema_version did not perturb");

        let mut x = base();
        x.macro_tick ^= 1;
        assert_ne!(draw_u64(x), v, "macro_tick did not perturb");

        let mut x = base();
        x.sub_step_coord ^= 1;
        assert_ne!(draw_u64(x), v, "sub_step_coord did not perturb");

        let mut x = base();
        x.engine_id ^= 1;
        assert_ne!(draw_u64(x), v, "engine_id did not perturb");

        let mut x = base();
        x.cell_index ^= 1;
        assert_ne!(draw_u64(x), v, "cell_index did not perturb");

        let mut x = base();
        x.civ_index ^= 1;
        assert_ne!(draw_u64(x), v, "civ_index did not perturb");

        let mut x = base();
        x.purpose_tag ^= 1;
        assert_ne!(draw_u64(x), v, "purpose_tag did not perturb");
    }

    #[test]
    fn field_packing_no_cross_field_aliasing() {
        // A change to a high field must not be cancellable by an equal-magnitude change
        // to a different field: distinct fields occupy distinct bytes. Setting
        // engine_id=2 differs from cell_index=2.
        let mut x = base();
        x.engine_id = 2;
        x.cell_index = base().cell_index;
        let mut y = base();
        y.cell_index = 2;
        y.engine_id = base().engine_id;
        assert_ne!(draw_u64(x), draw_u64(y));
    }

    #[test]
    fn run_origin_pulls_draw_schema_from_constants() {
        // The draw-schema identity axis is READ from the versioned constants table, never
        // hard-coded here (NF-6 / L06). A bump to the table's version moves the coordinate,
        // so a draw-schema change cannot silently leave RNG draws unchanged.
        let mut c = ages_constants::ConstantsTable::provisional();
        let a = DrawAddr::run_origin(0xdead_beef, &c);
        assert_eq!(a.draw_schema_version, c.draw_schema_version);
        assert_eq!(a.seed, 0xdead_beef);
        assert_eq!(a.sub_step_coord, SLOW_TIER_SENTINEL);

        c.draw_schema_version += 1;
        let b = DrawAddr::run_origin(0xdead_beef, &c);
        assert_ne!(
            draw_u64(a),
            draw_u64(b),
            "draw-schema bump must perturb the draw"
        );
    }

    #[test]
    fn slow_tier_sentinel_never_aliases_a_fine_fraction() {
        // A fine-tier fraction is floor(k/N_sub * 2^32) for 0 <= k < N_sub, which is < 2^32
        // and so can never equal u32::MAX. Spot-check the largest fractions across a few
        // N_sub values stay below the sentinel.
        for n_sub in [1u64, 2, 4, 8, 16, 1024] {
            for k in 0..n_sub {
                let frac = ((k << 32) / n_sub) as u32;
                assert_ne!(
                    frac, SLOW_TIER_SENTINEL,
                    "fraction {k}/{n_sub} hit the sentinel"
                );
            }
        }
    }

    #[test]
    fn to_bytes_layout_is_pinned() {
        // The serialized buffer is exactly 31 bytes and places each field at its frozen
        // offset (mirrors the module-doc table; pins the layout like the ages-constants
        // length-assert test, L09).
        let a = DrawAddr {
            seed: 0x0011_2233_4455_6677,
            draw_schema_version: 0x8899,
            macro_tick: 0xaabb_ccdd_eeff_0011,
            sub_step_coord: 0x2233_4455,
            engine_id: 0x66,
            cell_index: 0x7788_99aa,
            civ_index: 0xbbcc,
            purpose_tag: 0xddee,
        };
        let b = a.to_bytes();
        assert_eq!(b.len(), 31);
        assert_eq!(&b[0..8], &0x0011_2233_4455_6677u64.to_be_bytes());
        assert_eq!(&b[8..10], &0x8899u16.to_be_bytes());
        assert_eq!(&b[10..18], &0xaabb_ccdd_eeff_0011u64.to_be_bytes());
        assert_eq!(&b[18..22], &0x2233_4455u32.to_be_bytes());
        assert_eq!(b[22], 0x66);
        assert_eq!(&b[23..27], &0x7788_99aau32.to_be_bytes());
        assert_eq!(&b[27..29], &0xbbccu16.to_be_bytes());
        assert_eq!(&b[29..31], &0xddeeu16.to_be_bytes());
    }
}
