//! [`Header`] — the schema-versioned, complete & ONLY run-determining input (ARCHITECTURE §3.1,
//! SPEC §3.1, LEARNINGS L06).
//!
//! The header carries the seed, the embedded [`ConstantsTable`], the grid/schedule/order
//! parameters, and the **four non-seed identity axes** — each keyed to exactly ONE perturbation so
//! the **split version gate** (NF-6) can be implemented honestly:
//!
//! - [`Header::reproduce_key`] gates a *reproduce* on the FULL identity: draw-schema version +
//!   constants-content fingerprint + build/platform fingerprint. A bit-identical reproduce on the
//!   same build requires all three to match.
//! - [`Header::render_key`] gates a *re-render* on the feed/projection schema version ONLY. A
//!   layout-only feed bump must not block reproduce; a draw-schema/constants bump must not block
//!   re-render (NF-6). The two keys share NO field, so the gate cannot be conflated.
//!
//! FROZEN (ARCHITECTURE §3.1): the field set, the `reproduce_key`/`render_key` signatures, and the
//! split-gate semantics. PROVISIONAL: the concrete numeric values inside [`ConstantsTable`],
//! [`GridParams`], [`ScheduleParams`] (D-006, frozen at P5).

use ages_constants::{ConstantsProfile, ConstantsTable};

/// The fixed engine + intra-macro-step nesting order marker (ARCHITECTURE §3.1 `engine_order`,
/// §3.6). The engine order is `1..=12` and the nesting (slow once at macro-start, then `N_sub` fine
/// sub-steps of intermediate-then-fast) is itself a run-determining constant. For P0 the order is a
/// single fixed canonical layout, recorded as a version tag so a future reorder bumps it visibly.
///
/// FROZEN: that the order is header-recorded and run-determining. PROVISIONAL: the concrete engine
/// list (engines land in P1+) — for P0 the canonical order is the identity tag below.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EngineOrder {
    /// Version of the fixed engine + nesting order. Bump iff the canonical `1..=12` order or the
    /// intra-macro-step nesting changes (a run-determining change).
    pub order_version: u16,
}

impl EngineOrder {
    /// The canonical P0 engine + nesting order (ARCHITECTURE §3.6). FROZEN tag for P0.
    pub const CANONICAL: Self = Self { order_version: 1 };
}

impl Default for EngineOrder {
    fn default() -> Self {
        Self::CANONICAL
    }
}

/// Grid sizing parameters carried by the [`Header`] (ARCHITECTURE §3.1 `grid`).
///
/// FROZEN: the cell count is the only geography knob the header records (SPEC §3.2 — the equal-area
/// grid is the only geography). PROVISIONAL: `planet_radius` is a seed-prior-expanded value; the
/// default below is a placeholder.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GridParams {
    /// Cell count `N_cells` — the stable per-cell-array length used to size [`super::WorldState`].
    pub n_cells: u32,
    /// Planet radius (length units); rescales per-cell area. PROVISIONAL (seed-prior expanded).
    pub planet_radius: f64,
}

impl GridParams {
    /// Build grid params from a constants table's default cell count (the P0 path) and a radius.
    #[must_use]
    pub fn from_constants(c: &ConstantsTable, planet_radius: f64) -> Self {
        Self {
            n_cells: c.n_cells_default,
            planet_radius,
        }
    }
}

/// The default macro-step count a `run` executes when `--steps` is omitted (M75-TICK-BUDGET).
///
/// The run length is now a CONFIGURABLE, HEADER-ENCODED scalar (carried by [`ScheduleParams::n_steps`])
/// so a record reproduces bit-for-bit at ANY length. This default keeps a bare `ages run` byte-identical
/// to the historical fixed-192 behavior: the CLI's `DEFAULT_STEPS` mirrors this value, and a header
/// built without an explicit step override pins `n_steps` here. The run length perturbs only the LOOP
/// COUNT — it is NOT a reproduce/render identity axis (excluded from `canonical_bytes` / `reproduce_key`
/// exactly like `n_cells`), so adding it does NOT move any fingerprint.
pub const DEFAULT_N_STEPS: u64 = 192;

/// Scheduler parameters carried by the [`Header`] (ARCHITECTURE §3.1 `schedule`).
///
/// The run-determining scheduler values (epoch thresholds + hysteresis, `λ`, step-floor, per-epoch
/// `N_sub`, coupling-CFL caps) all live inside the embedded [`ConstantsTable`]; this struct records
/// the macro step-floor selection the header pins for this run AND the macro-step count `n_steps`
/// (M75-TICK-BUDGET — the header-encoded run length, recoverable for a bit-identical reproduce at any
/// length). FROZEN: that the schedule is header-recorded. PROVISIONAL: the field set grows as the
/// scheduler lands (P0/P1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ScheduleParams {
    /// The macro-step floor `Δt` pinned for this run (mirrors `ConstantsTable::step_floor` so a
    /// reproduce records the exact floor used). PROVISIONAL value.
    pub step_floor: f64,
    /// The macro-step COUNT pinned for this run (M75-TICK-BUDGET — the header-encoded run length).
    /// Defaults to [`DEFAULT_N_STEPS`]; the CLI's `--steps` overrides it. A run-length input like
    /// `grid.n_cells`: it perturbs the LOOP COUNT, NOT any identity axis (NOT in `reproduce_key` /
    /// `constants_content_fp`), so a default run reproduces byte-identical to the historical fixed-192
    /// behavior and a non-default length reproduces bit-for-bit from this recorded value.
    pub n_steps: u64,
}

impl ScheduleParams {
    /// Build schedule params from the constants table's step-floor (the P0 path), with the run length
    /// at the [`DEFAULT_N_STEPS`] default (the CLI overrides it via `--steps`).
    #[must_use]
    pub fn from_constants(c: &ConstantsTable) -> Self {
        Self {
            step_floor: c.step_floor,
            n_steps: DEFAULT_N_STEPS,
        }
    }
}

/// The complete & ONLY run-determining input (ARCHITECTURE §3.1, build-plan §2.3, LEARNINGS L06).
///
/// No loose run-determining constant may escape this struct — it embeds the [`ConstantsTable`] and
/// records the four identity axes. FROZEN (ARCHITECTURE §3.1): the field set and the
/// [`Header::reproduce_key`]/[`Header::render_key`] split gate. PROVISIONAL: the constant *values*
/// inside the embedded table (D-006).
#[derive(Clone, PartialEq, Debug)]
pub struct Header {
    /// Versions THIS struct's layout. Bump on any field add/remove/reorder.
    pub header_schema_version: u16,
    /// The single run seed (the addressing primitive for the coordinate RNG, LEARNINGS L04).
    pub seed: u64,

    // --- run-determining values (perturb trajectories, not identity axes) ---
    /// The embedded versioned constants table (gate bands, λ, `ε_depletion`, caps, …).
    pub constants: ConstantsTable,
    /// Grid sizing (cell count + planet radius).
    pub grid: GridParams,
    /// Scheduler sizing (step-floor; richer fields land with the scheduler).
    pub schedule: ScheduleParams,
    /// The header-encoded constants PROFILE selector (M75-RECALIBRATE, D-103): which named
    /// [`ConstantsProfile`] the embedded `constants` table was built from (`Default` = `provisional()`,
    /// `CivRich` = `civ_rich()`). Recorded so `reproduce` reconstructs the SAME table. NOT a reproduce
    /// identity axis itself — the `constants_content_fp` already fingerprints the table values; the
    /// profile tag is the human-/reproduce-readable SELECTOR that tells the reproduce path WHICH
    /// constructor to call before the fingerprint gate validates the choice.
    pub constants_profile: ConstantsProfile,
    /// FIXED, header-recorded parallel-reduction partition count — NOT a detected CPU count
    /// (LEARNINGS L02 / AC-P0-05). Mirrors `ConstantsTable::partition_count` for this run.
    pub reduction_partition_count: u32,
    /// The fixed engine + intra-macro-step nesting order marker (run-determining).
    pub engine_order: EngineOrder,

    // --- four identity axes (each keyed to exactly ONE perturbation — NF-6) ---
    /// Axis 1 (reproduce): RNG draw-schema version. Bump iff a draw is added/removed/repurposed.
    pub draw_schema_version: u16,
    /// Axis 2 (reproduce): hash over the canonical serialization of the constant VALUES
    /// (`ConstantsTable::constants_content_fingerprint`). Recorded here; computed by ages-constants
    /// (LEARNINGS L09 — the header *records* a value the constants crate *computes*).
    pub constants_content_fp: u64,
    /// Axis 3 (reproduce): binary/machine fingerprint, stable per build (see [`build_platform_fp`]).
    pub build_platform_fp: u64,
    /// Axis 4 (re-render ONLY): event-field / keyframe-layout version (layout only — NF-6).
    pub feed_schema_version: u16,
}

/// The current [`Header`] schema version (this struct's layout / the projected header LINE layout).
/// Bump on any field change.
///
/// Bumped 1 → 2 at M7.5 (M75-TICK-BUDGET): the run length became a HEADER-ENCODED scalar — the
/// `ScheduleParams::n_steps` field is now projected onto the header line (`n_steps`), a header-LINE
/// layout change. This is the correct versioning axis: `n_steps` is a header-line field like
/// `seed`/`n_cells`, NOT a feed/keyframe-layout concern (so `feed_schema_version` is UNCHANGED) and NOT
/// a reproduce identity axis (excluded from `canonical_bytes`/`reproduce_key`, so `reproduce_key` is
/// UNCHANGED). Nothing GATES on this value, so old (v1, no-`n_steps`) records still parse — the
/// reader/reproduce path falls back to 192 when the field is absent (back-compat byte-identity).
///
/// Bumped 2 → 3 at M75-RECALIBRATE (D-103): the constants PROFILE selector became a HEADER-ENCODED tag
/// (`constants_profile`) projected onto the header line, so a `--civ-rich` record records WHICH profile
/// built its table and `reproduce` reconstructs the same one. Like `n_steps`, this is a header-LINE
/// layout change (NOT a feed/keyframe concern, so `feed_schema_version` is UNCHANGED; the profile tag is
/// NOT itself a reproduce identity axis, so `reproduce_key` is UNCHANGED — the table values it selects DO
/// move `constants_content_fp` for `--civ-rich`). Old (v1/v2) records lacking the field → the reader
/// falls back to the `Default` profile (byte-identical for any default-profile record).
pub const HEADER_SCHEMA_VERSION: u16 = 3;

/// A deterministic-per-build identifier baked in at compile time, perturbing the
/// build/platform fingerprint whenever the build configuration changes. Bump (or let the build
/// system inject) when the build environment changes in a way that could perturb FP codegen.
///
/// FROZEN intent: a per-build constant folded into `build_platform_fp`. PROVISIONAL value.
const BUILD_ID: u64 = 1;

/// Compute the build/platform fingerprint deterministically AT BUILD TIME (ARCHITECTURE §3.1
/// `build_platform_fp`, LEARNINGS L06).
///
/// It is a pure function of compile-time information only — the target triple (`cfg!`-selected
/// pointer width + endianness, which gate FP codegen) and the [`BUILD_ID`] const — so it is **stable
/// for a given build** and identical across two runs of the same binary, exactly what the reproduce
/// gate needs. It is NOT read from the runtime machine (that would make it non-deterministic within a
/// build); per-build/platform/version determinism is the contract (NF-1), not absolute cross-machine.
///
/// How it is derived (documented contract): FNV-1a over a fixed byte layout of
/// `(BUILD_ID, pointer-width bits, big-endian flag, target-feature epoch)`. Changing the target ISA
/// baseline or the build id perturbs the fingerprint; running the same binary twice does not.
#[must_use]
pub fn build_platform_fp() -> u64 {
    // Compile-time-selected attributes that bound FP codegen identity. `cfg!` is evaluated at
    // compile time, so this whole function folds to a constant per build.
    let pointer_width: u64 = if cfg!(target_pointer_width = "64") {
        64
    } else if cfg!(target_pointer_width = "32") {
        32
    } else {
        16
    };
    let big_endian: u64 = u64::from(cfg!(target_endian = "big"));
    // The pinned ISA baseline (ARCHITECTURE §4 uses x86-64-v2). Folded as a coarse epoch tag so a
    // baseline change perturbs the fingerprint; this is a documented per-build marker, not runtime
    // CPU detection.
    let isa_epoch: u64 = if cfg!(target_arch = "x86_64") { 2 } else { 0 };

    // FNV-1a over a fixed big-endian byte layout of the four components (deterministic, std-only).
    let mut buf = [0u8; 32];
    buf[0..8].copy_from_slice(&BUILD_ID.to_be_bytes());
    buf[8..16].copy_from_slice(&pointer_width.to_be_bytes());
    buf[16..24].copy_from_slice(&big_endian.to_be_bytes());
    buf[24..32].copy_from_slice(&isa_epoch.to_be_bytes());
    fnv1a_64(&buf)
}

/// FNV-1a 64-bit over a byte slice (std-only, deterministic). Mirrors the published FNV constants
/// used by `ages-constants` so the two fingerprints are computed the same way.
#[must_use]
fn fnv1a_64(bytes: &[u8]) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

impl Header {
    /// Build the canonical P0 header for a run from a seed + constants table + planet radius.
    ///
    /// Populates the four identity axes consistently: the draw/feed schema versions are read FROM
    /// the embedded constants table (their single source of truth — LEARNINGS L09), the
    /// constants-content fingerprint is computed by `ages-constants`, and the build/platform
    /// fingerprint is the per-build [`build_platform_fp`]. The grid/schedule/partition params mirror
    /// the table so a reproduce records exactly the values used.
    #[must_use]
    pub fn new(seed: u64, constants: ConstantsTable, planet_radius: f64) -> Self {
        let grid = GridParams::from_constants(&constants, planet_radius);
        let schedule = ScheduleParams::from_constants(&constants);
        Self {
            header_schema_version: HEADER_SCHEMA_VERSION,
            seed,
            constants_content_fp: constants.constants_content_fingerprint(),
            draw_schema_version: constants.draw_schema_version,
            feed_schema_version: constants.feed_schema_version,
            build_platform_fp: build_platform_fp(),
            reduction_partition_count: constants.partition_count,
            engine_order: EngineOrder::CANONICAL,
            grid,
            schedule,
            // DEFAULT profile selector. `Header::new` does not know which profile built the table (it
            // takes the table by value), so it records `Default`; the run path that intentionally builds
            // a non-default table calls `with_profile` to override the selector (M75-RECALIBRATE, D-103).
            constants_profile: ConstantsProfile::Default,
            constants,
        }
    }

    /// Pin the constants PROFILE selector for this run, returning the updated header
    /// (M75-RECALIBRATE, D-103). The profile is a header-encoded SELECTOR (`Default`/`CivRich`) recorded
    /// so `reproduce` reconstructs the SAME constants table; it is NOT a reproduce identity axis (the
    /// `constants_content_fp` already fingerprints the table values), so setting it does not move any
    /// gate key by itself — but a `--civ-rich` run's TABLE values do move `constants_content_fp` (the
    /// expected fingerprint move for a different table). The caller is responsible for having built the
    /// embedded `constants` from the MATCHING profile.
    #[must_use]
    pub fn with_profile(mut self, profile: ConstantsProfile) -> Self {
        self.constants_profile = profile;
        self
    }

    /// Pin the macro-step COUNT (run length) for this run, returning the updated header
    /// (M75-TICK-BUDGET). The run length is a HEADER-ENCODED scalar carried by
    /// [`ScheduleParams::n_steps`]; it perturbs only the loop count, NOT any identity axis (it is
    /// excluded from `reproduce_key` / `render_key` exactly like `grid.n_cells`), so overriding it
    /// leaves both gate keys UNCHANGED — a record of any length reproduces bit-for-bit from this value.
    #[must_use]
    pub fn with_n_steps(mut self, n_steps: u64) -> Self {
        self.schedule.n_steps = n_steps;
        self
    }

    /// The **reproduce** gate key (NF-6 / LEARNINGS L06): the full reproduce identity =
    /// `(draw_schema_version, constants_content_fp, build_platform_fp)`.
    ///
    /// A reproduce is admissible iff this key matches; it deliberately EXCLUDES
    /// `feed_schema_version` so a layout-only feed bump does not block reproduce. Conflating it with
    /// [`Header::render_key`] is a defect (NF-6).
    #[must_use]
    pub fn reproduce_key(&self) -> (u16, u64, u64) {
        (
            self.draw_schema_version,
            self.constants_content_fp,
            self.build_platform_fp,
        )
    }

    /// The **re-render** gate key (NF-6 / LEARNINGS L06): the feed/projection schema version ONLY.
    ///
    /// A re-render of a stored record is admissible iff this matches; it deliberately EXCLUDES the
    /// draw-schema / constants-content / build axes so a draw-schema or constants bump does not block
    /// re-rendering old records (AC-P4-01). Shares NO field with [`Header::reproduce_key`].
    #[must_use]
    pub fn render_key(&self) -> u16 {
        self.feed_schema_version
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use ages_constants::ConstantsTable;

    fn base_header() -> Header {
        Header::new(0x1234_5678_9abc_def0, ConstantsTable::provisional(), 1.0)
    }

    #[test]
    fn header_is_deterministic_same_inputs_same_keys() {
        // AC-P0-01: same seed + constants ⇒ identical reproduce_key AND render_key.
        let a = base_header();
        let b = base_header();
        assert_eq!(a, b);
        assert_eq!(a.reproduce_key(), b.reproduce_key());
        assert_eq!(a.render_key(), b.render_key());
    }

    #[test]
    fn header_records_the_four_identity_axes_consistently() {
        let c = ConstantsTable::provisional();
        let h = Header::new(7, c, 1.0);
        // The fingerprint is the one ages-constants computes (LEARNINGS L09).
        assert_eq!(h.constants_content_fp, c.constants_content_fingerprint());
        // The draw/feed schema versions are read FROM the embedded table.
        assert_eq!(h.draw_schema_version, c.draw_schema_version);
        assert_eq!(h.feed_schema_version, c.feed_schema_version);
        // The build/platform fingerprint is the per-build constant.
        assert_eq!(h.build_platform_fp, build_platform_fp());
        // Partition count + step-floor mirror the table.
        assert_eq!(h.reduction_partition_count, c.partition_count);
        assert_eq!(h.schedule.step_floor, c.step_floor);
        assert_eq!(h.grid.n_cells, c.n_cells_default);
        assert_eq!(h.engine_order, EngineOrder::CANONICAL);
        assert_eq!(h.header_schema_version, HEADER_SCHEMA_VERSION);
    }

    #[test]
    fn constants_content_change_perturbs_reproduce_but_not_render() {
        // SPLIT GATE proof, leg 1: a constants-content change perturbs reproduce_key (axis 2) but
        // NOT render_key (NF-6).
        let base = base_header();
        let mut changed = ConstantsTable::provisional();
        changed.epsilon_depletion *= 2.0; // a content change, NOT a schema-version bump
        let h = Header::new(base.seed, changed, base.grid.planet_radius);

        assert_ne!(
            base.reproduce_key(),
            h.reproduce_key(),
            "a constants-content change MUST perturb reproduce_key"
        );
        assert_eq!(
            base.render_key(),
            h.render_key(),
            "a constants-content change MUST NOT perturb render_key (NF-6)"
        );
        // Specifically the constants-content axis moved; the draw/build axes did not.
        assert_ne!(base.constants_content_fp, h.constants_content_fp);
        assert_eq!(base.draw_schema_version, h.draw_schema_version);
        assert_eq!(base.build_platform_fp, h.build_platform_fp);
    }

    #[test]
    fn feed_schema_bump_perturbs_render_but_not_reproduce() {
        // SPLIT GATE proof, leg 2 + AC-D054-01 (DECISIONS D-054): a feed-schema bump perturbs
        // render_key (axis 4) but NOT reproduce_key (NF-6). Post-D-054 this is proven through the REAL
        // constructor `Header::new` from two constants tables differing ONLY in feed_schema_version
        // (1 vs 2) — a configuration the production path CAN now reach (before D-054 the feed version
        // was folded into the content fingerprint, so this test had to mutate the header field
        // directly; D-054 removed feed_schema_version from `canonical_bytes`, so the two tables now
        // share the SAME constants_content_fp and the split is genuine end-to-end).
        let mut table_v1 = ConstantsTable::provisional();
        table_v1.feed_schema_version = 1;
        let mut table_v2 = ConstantsTable::provisional();
        table_v2.feed_schema_version = 2;

        let h1 = Header::new(7, table_v1, 1.0);
        let h2 = Header::new(7, table_v2, 1.0);

        // render_key DIFFERS (the feed axis moved)...
        assert_ne!(
            h1.render_key(),
            h2.render_key(),
            "a feed-schema bump MUST perturb render_key"
        );
        assert_eq!((h1.render_key(), h2.render_key()), (1, 2));
        // ...reproduce_key IDENTICAL...
        assert_eq!(
            h1.reproduce_key(),
            h2.reproduce_key(),
            "a feed-schema bump MUST NOT perturb reproduce_key (NF-6 / D-054)"
        );
        // ...and specifically the constants-content fingerprint is IDENTICAL (D-054: feed is no
        // longer folded into the content fingerprint).
        assert_eq!(
            h1.constants_content_fp, h2.constants_content_fp,
            "D-054: feed_schema_version MUST NOT move constants_content_fp"
        );
    }

    #[test]
    fn provisional_render_key_is_feed_v5_at_m76() {
        // NF-6 (PROJ-KNOWLEDGE-GRAPH, M7.6 / DEAD-CODE §E / D-108): the feed_schema_version is now 5 —
        // the knowledge-graph render summary grew the previously-DEAD topology (edge-kind counts,
        // derived channels, max dependency depth, confirmed-derived node count, and a fixed-width
        // per-node band/sign/confirmation identity sample). Previously 4 after M75-SPARSE-BIOSPHERE. A
        // feed-LAYOUT change bumps this axis (re-render gate) ONLY; it does NOT move
        // constants_content_fp / reproduce_key (D-054 excludes feed from canonical_bytes).
        let h = base_header();
        assert_eq!(h.render_key(), 11);
        assert_eq!(h.feed_schema_version, 11);
    }

    #[test]
    fn planet_card_feed_bump_is_feed_axis_only_not_reproduce_or_constants() {
        // PLANET-CARD-SCALARS AC #3 (the split version gate, NF-6): the feed-layout change that surfaces
        // the planet-card scalars moves the FEED axis ONLY. Proven through the REAL `Header::new`
        // constructor on two tables differing ONLY in feed_schema_version (the v2 layout vs the v3
        // planet-card layout): render_key DIFFERS, while reproduce_key, constants_content_fp, AND
        // draw_schema_version are IDENTICAL (D-054 — feed is not folded into the content fingerprint).
        let mut pre = ConstantsTable::provisional();
        pre.feed_schema_version = 2; // the M6/P4 layout (pre-planet-card)
        let mut post = ConstantsTable::provisional();
        post.feed_schema_version = 3; // the M7 planet-card layout

        let h_pre = Header::new(7, pre, 1.0);
        let h_post = Header::new(7, post, 1.0);

        // The FEED axis moved (render_key) ...
        assert_ne!(
            h_pre.render_key(),
            h_post.render_key(),
            "the planet-card feed-layout change MUST move render_key (feed axis)"
        );
        assert_eq!((h_pre.render_key(), h_post.render_key()), (2, 3));
        // ... while the reproduce axes did NOT.
        assert_eq!(
            h_pre.reproduce_key(),
            h_post.reproduce_key(),
            "the feed bump MUST NOT move reproduce_key (NF-6)"
        );
        assert_eq!(
            h_pre.constants_content_fp, h_post.constants_content_fp,
            "the feed bump MUST NOT move constants_content_fp (D-054 / NF-6)"
        );
        assert_eq!(
            h_pre.draw_schema_version, h_post.draw_schema_version,
            "the feed bump MUST NOT move draw_schema_version (NF-6)"
        );
    }

    #[test]
    fn ac_d054_02_feed_v1_record_reproduces_against_feed_v2_build() {
        // AC-D054-02 (DECISIONS D-054): a record written at feed v1 reproduces against an otherwise-
        // identical build at feed v2 — the reproduce gate ADMITS. Reproduce is admissible iff the
        // reproduce_key matches; because D-054 excludes feed_schema_version from the content
        // fingerprint, the v1 and v2 headers share an IDENTICAL reproduce_key, so the gate admits.
        let mut table_v1 = ConstantsTable::provisional();
        table_v1.feed_schema_version = 1;
        let mut table_v2 = ConstantsTable::provisional();
        table_v2.feed_schema_version = 2;

        let stored = Header::new(0xABCD, table_v1, 1.0); // the record written at feed v1
        let build = Header::new(0xABCD, table_v2, 1.0); // the otherwise-identical build at feed v2

        // The reproduce gate admits iff the keys match (it deliberately excludes the feed axis).
        assert_eq!(
            stored.reproduce_key(),
            build.reproduce_key(),
            "AC-D054-02: a feed-v1 record MUST reproduce against a feed-v2 build (reproduce admits)"
        );
    }

    #[test]
    fn ac_d054_03_new_feed_record_render_gates_on_render_key_only() {
        // AC-D054-03 (DECISIONS D-054): a new-feed record render-gates on render_key /
        // feed_schema_version ONLY — independent of the draw / constants / build axes. Perturbing
        // each reproduce axis (draw-schema, constants-content, build) leaves render_key UNCHANGED, and
        // a feed bump moves render_key without touching the reproduce axes.
        let base = base_header();
        let base_render = base.render_key();

        // (i) A draw-schema bump (reproduce axis 1) does NOT move render_key.
        let mut draw = base.clone();
        draw.draw_schema_version = draw.draw_schema_version.wrapping_add(1);
        assert_eq!(base_render, draw.render_key());

        // (ii) A constants-content change (reproduce axis 2) does NOT move render_key.
        let mut content = base.clone();
        content.constants_content_fp ^= 0xFFFF;
        assert_eq!(base_render, content.render_key());

        // (iii) A build-platform change (reproduce axis 3) does NOT move render_key.
        let mut build = base.clone();
        build.build_platform_fp ^= 0xFFFF;
        assert_eq!(base_render, build.render_key());

        // (iv) A feed bump moves render_key (the SOLE render axis) without touching reproduce.
        let mut feed = base.clone();
        feed.feed_schema_version = feed.feed_schema_version.wrapping_add(1);
        assert_ne!(base_render, feed.render_key());
        assert_eq!(base.reproduce_key(), feed.reproduce_key());
    }

    #[test]
    fn draw_schema_bump_perturbs_reproduce_but_not_render() {
        // SPLIT GATE proof, leg 3: a draw-schema bump perturbs reproduce_key (axis 1) but NOT
        // render_key.
        let mut h = base_header();
        let base_repro = h.reproduce_key();
        let base_render = h.render_key();

        h.draw_schema_version = h.draw_schema_version.wrapping_add(1);

        assert_ne!(base_repro, h.reproduce_key());
        assert_eq!(base_render, h.render_key());
    }

    #[test]
    fn reproduce_and_render_keys_share_no_field() {
        // The two gate keys must be derived from disjoint fields (so they cannot be conflated).
        // Perturbing each reproduce field never moves render_key; perturbing the render field never
        // moves reproduce_key.
        let mut h = base_header();
        let (r0, render0) = (h.reproduce_key(), h.render_key());

        h.constants_content_fp ^= 0xFFFF;
        assert_ne!(r0, h.reproduce_key());
        assert_eq!(render0, h.render_key());

        let mut h2 = base_header();
        h2.build_platform_fp ^= 0xFFFF;
        assert_ne!(r0, h2.reproduce_key());
        assert_eq!(render0, h2.render_key());
    }

    #[test]
    fn build_platform_fp_is_stable_per_build() {
        // The build/platform fingerprint is a pure compile-time fold ⇒ identical every call.
        assert_eq!(build_platform_fp(), build_platform_fp());
        // Non-zero (the FNV fold of a non-empty buffer).
        assert_ne!(build_platform_fp(), 0);
    }

    #[test]
    fn engine_order_default_is_canonical() {
        assert_eq!(EngineOrder::default(), EngineOrder::CANONICAL);
    }

    #[test]
    fn grid_and_schedule_params_mirror_the_table() {
        let c = ConstantsTable::provisional();
        let g = GridParams::from_constants(&c, 6.371e6);
        assert_eq!(g.n_cells, c.n_cells_default);
        assert_eq!(g.planet_radius, 6.371e6);
        let s = ScheduleParams::from_constants(&c);
        assert_eq!(s.step_floor, c.step_floor);
    }
}
