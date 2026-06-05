//! Observed-variable channels + fixed-size joint summaries (M4/P2, DECISIONS D-031).
//!
//! A CHANNEL is a `(realized-sense × realized-phenomenon)` pair — a content-key `(SenseId,
//! PhenomenonId)` — admitted **top-K up to `max_channels`** by a structured-variation score computed
//! from the POST-GATE summary's OWN descriptors only (never the true field), with the canonical
//! content-key tie-break ([`crate::ordering::ChannelKey`]). Each channel keeps a FIXED-SIZE low-order
//! JOINT SUMMARY so per-step cost is FLAT and the scored observation set does NOT grow with deep time
//! (AC-P2-03).
//!
//! # The fixed-size joint summary ([`JointSummary`]) — all banded, NF-3 bounded
//!
//! - a small fixed budget of QUALITATIVE marginal descriptors (per-band occupancy counts of the two
//!   operand channels' gated levels);
//! - a small fixed CONTINGENCY GRID ([`N_BANDS`] × [`N_BANDS`]) — the JOINT occupancy of the two
//!   operands' bands, recovering a gated/conserved-law structure a marginal-only summary would miss
//!   (AC-P2-02);
//! - a running banded summary of the DERIVED QUANTITY `A ⊕ B` (the qualitative band-combination of the
//!   two operands — the conserved-law axis, AC-P2-02);
//! - a tiny fixed RING of recent banded exemplars for ANOMALY (AC-P2-05/07 support).
//!
//! Every counter / grid cell / ring slot is a FIXED-SIZE array (NF-3): the summary is the SAME size
//! after one observation or one million, so per-step cost is flat (AC-P2-03) and combinatorial growth
//! is uncompilable. All descriptors are QUALITATIVE / banded — consistent with the anti-omniscience
//! firewall (the joint summary is built ONLY from [`crate::gate::GatedSummary`] readouts, never a true
//! value).
//!
//! # Anti-omniscience (AC-P2-04)
//!
//! The admission score ([`structured_variation`]) and the joint summary read ONLY the post-gate
//! qualitative descriptors of a [`crate::gate::GatedSummary`] — there is no path here that names a true
//! reservoir value (a `GatedSummary` cannot hold one; see `gate.rs`).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_world::{PhenomenonId, SenseId};

use crate::gate::{GatedSummary, N_GATE_LEVELS};
use crate::ordering::ChannelKey;

/// The number of coarse JOINT bands the contingency grid / marginals resolve a gated level into (NF-3:
/// a fixed, small joint-summary resolution). Equal to [`N_GATE_LEVELS`] — the gate's level budget is
/// the joint-summary band budget, so the grid is a fixed `N_BANDS × N_BANDS` array.
pub const N_BANDS: usize = N_GATE_LEVELS as usize;

/// The number of recent banded exemplars the per-channel anomaly RING retains (NF-3: a fixed, small
/// ring — the observation set does NOT grow with deep time, AC-P2-03). PROVISIONAL (D-006).
pub const RING_CAP: usize = 8;

/// A single banded EXEMPLAR retained in the anomaly ring — a pair of gated band levels (the two
/// operands' post-gate levels) plus the derived-quantity band. All banded (qualitative); NO true value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Exemplar {
    /// The first operand's gated level (`0..N_GATE_LEVELS`).
    pub level_a: u8,
    /// The second operand's gated level (`0..N_GATE_LEVELS`).
    pub level_b: u8,
    /// The derived-quantity (`A ⊕ B`) band level (`0..N_GATE_LEVELS`).
    pub derived: u8,
}

/// The FIXED-SIZE low-order joint summary of one channel (M4/P2, AC-P2-02/03). Every field is a
/// fixed-size array of integer band counters / levels — the summary is the SAME size regardless of how
/// many observations have streamed (flat per-step cost, AC-P2-03). All descriptors are qualitative /
/// banded (anti-omniscience: built only from [`GatedSummary`] readouts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JointSummary {
    /// Marginal band-occupancy counts of operand A (`marginal_a[level]` = how many observations landed
    /// in band `level`). A fixed `[u32; N_BANDS]` — NF-3 bounded.
    marginal_a: [u32; N_BANDS],
    /// Marginal band-occupancy counts of operand B.
    marginal_b: [u32; N_BANDS],
    /// The CONTINGENCY GRID: `grid[a][b]` = how many observations had operand A in band `a` AND operand
    /// B in band `b`. The JOINT structure a marginal-only summary cannot recover (AC-P2-02). Fixed
    /// `[[u32; N_BANDS]; N_BANDS]` — NF-3 bounded.
    grid: [[u32; N_BANDS]; N_BANDS],
    /// The banded summary of the DERIVED QUANTITY `A ⊕ B` (band-occupancy counts of the combined
    /// quantity — the conserved-law axis, AC-P2-02). Fixed `[u32; N_BANDS]`.
    derived: [u32; N_BANDS],
    /// The anomaly RING of the most-recent banded exemplars (a fixed ring buffer — AC-P2-05/07).
    ring: [Exemplar; RING_CAP],
    /// The ring write cursor (`0..RING_CAP`), wrapping — fixed-size, the ring never grows.
    ring_head: u8,
    /// Total observations folded in (a saturating counter; NOT a growth axis — the SUMMARY is
    /// fixed-size, this is just provenance for the marginal/derived counts).
    count: u32,
}

impl JointSummary {
    /// An empty joint summary (all band counters zero, ring cleared). The genesis state of a channel.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            marginal_a: [0; N_BANDS],
            marginal_b: [0; N_BANDS],
            grid: [[0; N_BANDS]; N_BANDS],
            derived: [0; N_BANDS],
            ring: [Exemplar::default(); RING_CAP],
            ring_head: 0,
            count: 0,
        }
    }

    /// Fold one JOINT observation (the two operands' post-gate summaries) into the fixed-size summary.
    /// FLAT cost (AC-P2-03): updates a fixed set of band counters, one grid cell, one derived counter,
    /// and one ring slot — INDEPENDENT of how many observations have already streamed. Total /
    /// panic-free (NF-7): the band levels are clamped to `0..N_BANDS`.
    pub fn observe_joint(&mut self, a: &GatedSummary, b: &GatedSummary) {
        let la = clamp_band(a.level());
        let lb = clamp_band(b.level());
        let d = derived_band(la, lb);
        self.marginal_a[la] = self.marginal_a[la].saturating_add(1);
        self.marginal_b[lb] = self.marginal_b[lb].saturating_add(1);
        self.grid[la][lb] = self.grid[la][lb].saturating_add(1);
        self.derived[d] = self.derived[d].saturating_add(1);
        // Ring: write the exemplar at the head, advance (wrapping) — fixed-size, never grows.
        let head = usize::from(self.ring_head) % RING_CAP;
        self.ring[head] = Exemplar {
            // `la`/`lb`/`d` are in `0..N_BANDS` (<= N_GATE_LEVELS), so `u8::try_from` always fits;
            // the `unwrap_or` is the never-taken fallback (NF-7).
            level_a: u8::try_from(la).unwrap_or(0),
            level_b: u8::try_from(lb).unwrap_or(0),
            derived: u8::try_from(d).unwrap_or(0),
        };
        self.ring_head = u8::try_from((head + 1) % RING_CAP).unwrap_or(0);
        self.count = self.count.saturating_add(1);
    }

    /// The marginal band-occupancy counts of operand A.
    #[must_use]
    pub fn marginal_a(&self) -> &[u32; N_BANDS] {
        &self.marginal_a
    }

    /// The marginal band-occupancy counts of operand B.
    #[must_use]
    pub fn marginal_b(&self) -> &[u32; N_BANDS] {
        &self.marginal_b
    }

    /// The joint contingency grid (`grid[a][b]`).
    #[must_use]
    pub fn grid(&self) -> &[[u32; N_BANDS]; N_BANDS] {
        &self.grid
    }

    /// The banded summary of the derived quantity `A ⊕ B`.
    #[must_use]
    pub fn derived(&self) -> &[u32; N_BANDS] {
        &self.derived
    }

    /// The anomaly ring of recent banded exemplars (in slot order, NOT recency order — the head cursor
    /// is internal). The ring is FIXED-SIZE ([`RING_CAP`]).
    #[must_use]
    pub fn ring(&self) -> &[Exemplar; RING_CAP] {
        &self.ring
    }

    /// The total observations folded in (provenance for the counts; NOT a size axis — the summary is
    /// fixed-size).
    #[must_use]
    pub fn count(&self) -> u32 {
        self.count
    }

    /// The STRUCTURED-VARIATION score of this summary (AC-P2-08 admission axis) — computed from the
    /// summary's OWN banded descriptors only (NEVER a true field). A higher score = more structured
    /// variation = more worth admitting as a channel. Total / deterministic (integer arithmetic over
    /// fixed-size band counters — no float-order, no map iteration).
    ///
    /// The score sums: the SPREAD of the derived-quantity bands (how many distinct derived bands were
    /// occupied — a flat single-band channel is uninteresting) and the JOINT spread of the contingency
    /// grid (how many distinct `(a,b)` band cells were occupied — a channel whose operands co-vary in a
    /// structured way occupies a DIAGONAL/anti-diagonal pattern of cells, scoring higher than one stuck
    /// in a single cell). PROVISIONAL weighting (D-006): equal weight; the POINT is a deterministic,
    /// true-value-free ordering, calibrated at P5.
    #[must_use]
    pub fn structured_variation(&self) -> u32 {
        let derived_spread = occupied_bands(&self.derived);
        let joint_spread = occupied_grid_cells(&self.grid);
        derived_spread.saturating_add(joint_spread)
    }

    /// The JOINT PHASE-LOCK support of this summary (M4/P2, DECISIONS D-035) — read ONLY off the
    /// summary's OWN post-gate contingency grid (never a true field, anti-omniscience AC-P2-04). This is
    /// the explanatory power of a DERIVED / co-periodic hypothesis: how strongly the two operands' gated
    /// bands are PHASE-LOCKED (the consumer band tracks the published derived phase channel's band).
    ///
    /// A genuine phase-lock concentrates the contingency-grid mass on ONE structural relationship — the
    /// principal DIAGONAL `grid[k][k]` (an in-phase lock: A rises with B) or the ANTI-DIAGONAL
    /// `grid[k][N-1-k]` (an anti-phase lock: A falls as B rises). We return the stronger of the two
    /// diagonals' occupied-cell counts — the number of distinct band positions along the locked
    /// relationship at which the pair co-occurred. An INDEPENDENT (no-lock) pair scatters mass OFF the
    /// diagonals, occupying few or no diagonal cells, so it scores LOW; a flat / single-band pair has at
    /// most one diagonal cell and also scores low. INTEGER / deterministic (no float-order); total.
    ///
    /// This is what a co-periodic / wave hypothesis is SUPPORTED by — the joint evidence between the
    /// derived phase channel and its consumer — NOT a degraded copy of the base periodicity's
    /// single-channel structured variation (DECISIONS D-035 (b)). A world with NO real joint phase-lock
    /// yields a low phase-lock support, so a spurious wave is not confirmed (non-vacuity).
    #[must_use]
    pub fn phase_lock_support(&self) -> u32 {
        let mut in_phase: u32 = 0;
        let mut anti_phase: u32 = 0;
        for k in 0..N_BANDS {
            if self.grid[k][k] > 0 {
                in_phase = in_phase.saturating_add(1);
            }
            let anti = N_BANDS.saturating_sub(1).saturating_sub(k);
            if self.grid[k][anti] > 0 {
                anti_phase = anti_phase.saturating_add(1);
            }
        }
        in_phase.max(anti_phase)
    }
}

impl Default for JointSummary {
    fn default() -> Self {
        Self::empty()
    }
}

/// One observed-variable CHANNEL (M4/P2) — a `(SenseId, PhenomenonId)` content key plus its fixed-size
/// [`JointSummary`]. The channel's IDENTITY is its content key (the [`ChannelKey`]); two channels with
/// the same content key are the same channel (the determinism / tie-break basis).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Channel {
    key: ChannelKey,
    summary: JointSummary,
}

impl Channel {
    /// Build a channel from its `(sense, phenomenon)` content key with an empty joint summary.
    #[must_use]
    pub fn new(sense: SenseId, phenomenon: PhenomenonId) -> Self {
        Self {
            key: ChannelKey::new(sense, phenomenon),
            summary: JointSummary::empty(),
        }
    }

    /// The channel's content key (its identity for the content-key total order / tie-break).
    #[must_use]
    pub fn key(&self) -> ChannelKey {
        self.key
    }

    /// The channel's fixed-size joint summary (read-only).
    #[must_use]
    pub fn summary(&self) -> &JointSummary {
        &self.summary
    }

    /// Mutable access to the joint summary, to fold an observation in.
    pub fn summary_mut(&mut self) -> &mut JointSummary {
        &mut self.summary
    }

    /// The channel's admission score — its summary's [`structured_variation`](JointSummary::structured_variation).
    #[must_use]
    pub fn score(&self) -> u32 {
        self.summary.structured_variation()
    }
}

/// Admit the TOP-K channels up to `max_channels` (NF-3 / AC-P2-06) by descending structured-variation
/// SCORE, with the canonical CONTENT-KEY tie-break ([`crate::ordering`]) — DETERMINISTIC (NF-1): equal
/// scores are broken by the content-key order, NEVER by insertion order, so the same set in two input
/// orders admits the SAME channels.
///
/// `max_channels` is the versioned cap; the admitted set is at most `min(max_channels, candidates)`
/// (a type-level / runtime array bound — the channel set never grows past the cap, AC-P2-06). Total /
/// panic-free (NF-7).
#[must_use]
pub fn admit_top_k(candidates: &[Channel], max_channels: u32) -> Vec<Channel> {
    let cap = usize::try_from(max_channels).unwrap_or(usize::MAX);
    let mut ranked: Vec<Channel> = candidates.to_vec();
    // Sort by DESCENDING score, then ASCENDING content-key (the canonical tie-break). A total order
    // (score is integer; the content-key order is a genuine total order) → `sort_unstable_by` leaks no
    // insertion-order tie-break (NF-1).
    ranked.sort_unstable_by(|x, y| {
        // Descending score first.
        y.score()
            .cmp(&x.score())
            // Then ascending content-key (the deterministic tie-break).
            .then_with(|| x.key().cmp(&y.key()))
    });
    ranked.truncate(cap);
    ranked
}

/// Clamp a gated level to a valid joint-summary band index `0..N_BANDS` (total, NF-7).
fn clamp_band(level: u8) -> usize {
    (usize::from(level)).min(N_BANDS.saturating_sub(1))
}

/// The DERIVED-QUANTITY band of two operand bands — the qualitative `A ⊕ B` combination (AC-P2-02). The
/// derived quantity is the qualitative SUM band of the two operands, clamped to the top band: a
/// conserved law (`A + B ≈ const`) shows up as a CONCENTRATED derived band (the combination is invariant
/// even as the marginals vary), which the marginal-only counts cannot reveal. Total / panic-free.
fn derived_band(a: usize, b: usize) -> usize {
    a.saturating_add(b).min(N_BANDS.saturating_sub(1))
}

/// How many distinct bands in a fixed band-count array are occupied (count > 0). The SPREAD axis of the
/// structured-variation score. Integer / deterministic.
fn occupied_bands(counts: &[u32; N_BANDS]) -> u32 {
    let mut n: u32 = 0;
    for &c in counts {
        if c > 0 {
            n = n.saturating_add(1);
        }
    }
    n
}

/// How many distinct `(a, b)` cells of the contingency grid are occupied (count > 0). The JOINT spread
/// axis — a structured co-variation occupies more distinct cells than a single stuck cell. Integer /
/// deterministic.
fn occupied_grid_cells(grid: &[[u32; N_BANDS]; N_BANDS]) -> u32 {
    let mut n: u32 = 0;
    for row in grid {
        for &c in row {
            if c > 0 {
                n = n.saturating_add(1);
            }
        }
    }
    n
}

/// Whether the channel cap [`N_BANDS`]-derived array bounds agree with the versioned `max_channels`
/// being a meaningful (non-zero) cap — a total pure check the engine / oracle can assert at lock. (The
/// channel BAND budget is type-level [`N_BANDS`]; the channel COUNT budget is the runtime `max_channels`
/// applied by [`admit_top_k`]. This pins that `max_channels` is a positive, usable cap, NF-3.)
#[must_use]
pub fn max_channels_is_usable(table: &ConstantsTable) -> bool {
    table.caps.max_channels > 0
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::gate::{observe, RawObservation, SenseResponse};

    /// Build a gated summary at a target band by feeding a stimulus into a fixed response window.
    fn gated(level_target: f64) -> GatedSummary {
        // Window [0, 100]; the stimulus directly selects the interior band.
        observe(&RawObservation::new(
            SenseResponse::linear(0.0, 100.0),
            &[level_target],
        ))
    }

    fn chan(s: u16, p: u16) -> Channel {
        Channel::new(SenseId(s), PhenomenonId(p))
    }

    #[test]
    fn joint_summary_is_fixed_size_under_streaming() {
        // AC-P2-03: the summary stays the SAME SIZE as observations stream — flat per-step cost. We
        // assert the byte size of the struct is constant (it is a fixed array) and that folding many
        // observations does not change the in-memory footprint.
        let size_before = core::mem::size_of::<JointSummary>();
        let mut s = JointSummary::empty();
        for i in 0..10_000u32 {
            let a = gated(f64::from(i % 100));
            let b = gated(f64::from((i * 7) % 100));
            s.observe_joint(&a, &b);
        }
        let size_after = core::mem::size_of_val(&s);
        assert_eq!(size_before, size_after, "summary footprint is fixed-size");
        // The ring is still exactly RING_CAP exemplars; counts are saturating but the arrays are fixed.
        assert_eq!(s.ring().len(), RING_CAP);
        assert_eq!(s.marginal_a().len(), N_BANDS);
        assert_eq!(s.grid().len(), N_BANDS);
    }

    #[test]
    fn contingency_grid_captures_joint_structure_a_marginal_misses() {
        // AC-P2-02: a conserved/gated joint law shows in the contingency grid / derived quantity that
        // a marginal-only summary cannot recover.
        //
        // Build a CONSERVED pair: A high ⇔ B low, A low ⇔ B high (anti-correlated, A+B ≈ const). The
        // MARGINALS of A and B are each spread across bands (uninformative alone), but the GRID lands
        // ONLY on the anti-diagonal and the DERIVED quantity A⊕B concentrates in ONE band — the
        // conserved-law signature.
        // Stimuli chosen so the gate resolves them into the three interior levels 1/2/3: a window of
        // [0,100] with N_GATE_LEVELS=5 bands the interior into thirds (≈0..33→1, 33..67→2, 67..100→3).
        let level1 = 15.0; // → gated level 1
        let level2 = 50.0; // → gated level 2
        let level3 = 85.0; // → gated level 3
        let mut conserved = JointSummary::empty();
        // A sweeps 1→2→3; B is its exact complement 3→2→1 so A_level + B_level ≡ 4 (a conserved sum).
        for (sa, sb) in [(level1, level3), (level2, level2), (level3, level1)] {
            conserved.observe_joint(&gated(sa), &gated(sb));
        }
        // The marginals are SPREAD (all three interior bands occupied) — alone they don't reveal the law.
        assert_eq!(occupied_bands(conserved.marginal_a()), 3);
        assert_eq!(occupied_bands(conserved.marginal_b()), 3);
        // The DERIVED quantity is CONCENTRATED in ONE band (A⊕B ≡ const) — the conserved-law signature.
        let conserved_derived_spread = occupied_bands(conserved.derived());
        assert_eq!(
            conserved_derived_spread, 1,
            "conserved sum lands in a single derived band"
        );

        // Contrast: an INDEPENDENT pair where A and B both sweep the SAME way (A+B varies widely) —
        // SAME marginals as the conserved pair, but a different joint/derived structure.
        let mut independent = JointSummary::empty();
        for s in [level1, level2, level3] {
            independent.observe_joint(&gated(s), &gated(s)); // same direction — A+B spans many bands
        }
        // The marginals match the conserved pair (each band hit once) — proving marginals can't tell
        // the two structures apart; only the JOINT summary can.
        assert_eq!(independent.marginal_a(), conserved.marginal_a());
        assert_eq!(independent.marginal_b(), conserved.marginal_b());
        let independent_derived_spread = occupied_bands(independent.derived());

        // The conserved pair's derived quantity is MORE concentrated than the independent pair's —
        // a structure ONLY the joint/derived summary (not the marginals) distinguishes.
        assert!(
            conserved_derived_spread < independent_derived_spread,
            "conserved law: derived quantity concentrates ({conserved_derived_spread}) \
             vs independent ({independent_derived_spread})"
        );
        // And the grid cells differ: the conserved pair occupies the anti-diagonal, the independent the
        // main diagonal — two structures with potentially-identical marginals but different grids.
        assert_ne!(
            conserved.grid(),
            independent.grid(),
            "the contingency grid distinguishes joint structures marginals cannot"
        );
    }

    #[test]
    fn admit_top_k_respects_max_channels_cap() {
        // AC-P2-06: the admitted set never exceeds max_channels (NF-3 bound).
        let candidates: Vec<Channel> = (0..10).map(|i| chan(i, 0)).collect();
        let admitted = admit_top_k(&candidates, 3);
        assert_eq!(admitted.len(), 3, "admitted set capped at max_channels");
        // A cap larger than the candidate count admits all of them (no over-allocation).
        let all = admit_top_k(&candidates, 100);
        assert_eq!(all.len(), candidates.len());
        // A zero cap admits nothing (total, no panic).
        assert!(admit_top_k(&candidates, 0).is_empty());
    }

    #[test]
    fn admit_top_k_is_by_descending_score_then_content_key() {
        // AC-P2-08: top-K by descending structured-variation score, ties broken by ascending content
        // key — DETERMINISTIC.
        let mut high = chan(9, 9); // give it a high score: spread derived + grid
        for k in 0..=4u8 {
            let a = gated(f64::from(k) * 20.0 + 5.0);
            let b = gated(f64::from(k) * 20.0 + 5.0);
            high.summary_mut().observe_joint(&a, &b);
        }
        let low_a = chan(1, 1); // empty summary → score 0
        let low_b = chan(0, 0); // empty summary → score 0, smaller content key

        let admitted = admit_top_k(&[low_a, high, low_b], 3);
        // High score first.
        assert_eq!(
            admitted[0].key(),
            high.key(),
            "highest score admitted first"
        );
        // The two zero-score channels tie on score → broken by ASCENDING content key: (0,0) < (1,1).
        assert_eq!(
            admitted[1].key(),
            low_b.key(),
            "tie → smaller content key first"
        );
        assert_eq!(admitted[2].key(), low_a.key());
    }

    #[test]
    fn admit_top_k_is_independent_of_input_order() {
        // NF-1 / AC-P2-11: the SAME candidate set in two input orders admits the SAME channels in the
        // SAME order (a total order, no insertion tie-break leak).
        let a = chan(3, 1);
        let b = chan(1, 2);
        let c = chan(2, 0);
        let d = chan(0, 5);
        let order1 = admit_top_k(&[a, b, c, d], 4);
        let order2 = admit_top_k(&[d, c, b, a], 4);
        let keys1: Vec<ChannelKey> = order1.iter().map(Channel::key).collect();
        let keys2: Vec<ChannelKey> = order2.iter().map(Channel::key).collect();
        assert_eq!(keys1, keys2, "admission is input-order independent");
    }

    #[test]
    fn structured_variation_scores_spread_over_concentration() {
        // A channel with structured spread (many distinct derived + grid cells) scores HIGHER than a
        // channel stuck in one cell (concentrated, uninteresting).
        let mut spread = JointSummary::empty();
        for k in 0..=4u8 {
            let a = gated(f64::from(k) * 20.0 + 5.0);
            let b = gated(f64::from(4 - k) * 20.0 + 5.0);
            spread.observe_joint(&a, &b);
        }
        let mut stuck = JointSummary::empty();
        for _ in 0..5 {
            let a = gated(50.0);
            let b = gated(50.0);
            stuck.observe_joint(&a, &b); // always the same cell
        }
        assert!(
            spread.structured_variation() > stuck.structured_variation(),
            "structured spread ({}) scores above a stuck single cell ({})",
            spread.structured_variation(),
            stuck.structured_variation()
        );
    }

    #[test]
    fn phase_lock_support_reads_the_diagonal_concentration_and_is_low_without_a_lock() {
        // DECISIONS D-035 (b): a PHASE-LOCKED pair (A and B co-move on a structural diagonal) yields a
        // HIGH phase-lock support; an INDEPENDENT (no-lock) pair scattering OFF the diagonals yields a
        // LOW one — the joint evidence a co-periodic / wave hypothesis is supported by (non-vacuity:
        // a no-joint world does not look phase-locked).
        let mut anti = JointSummary::empty();
        for k in 0..=4u8 {
            // A rises while B falls → the ANTI-diagonal: grid[la][4-la] occupied at every level.
            let a = gated(f64::from(k) * 20.0 + 5.0);
            let b = gated(f64::from(4 - k) * 20.0 + 5.0);
            anti.observe_joint(&a, &b);
        }
        // A genuine lock occupies several diagonal cells (here the anti-diagonal across the bands).
        assert!(
            anti.phase_lock_support() >= 3,
            "an anti-phase-locked pair occupies several diagonal cells (got {})",
            anti.phase_lock_support()
        );

        // An INDEPENDENT pair: A and B drawn so their bands DON'T track — mass lands OFF both
        // diagonals (e.g. A in band 1 paired with B in bands 2/3, never on grid[k][k] or grid[k][4-k]).
        let mut indep = JointSummary::empty();
        // (level 1, level 2): off the main diagonal (1≠2) and off the anti-diagonal (2≠4-1=3).
        for _ in 0..5 {
            let a = gated(25.0); // interior level ~1
            let b = gated(50.0); // interior level ~2
            indep.observe_joint(&a, &b);
        }
        assert!(
            indep.phase_lock_support() < anti.phase_lock_support(),
            "an off-diagonal (no-lock) pair scores below a phase-locked pair ({} < {})",
            indep.phase_lock_support(),
            anti.phase_lock_support()
        );
        // A FLAT (single-cell) pair occupies at most one diagonal cell → minimal phase-lock support.
        let mut flat = JointSummary::empty();
        for _ in 0..5 {
            flat.observe_joint(&gated(50.0), &gated(50.0)); // grid[2][2] — one main-diagonal cell
        }
        assert_eq!(
            flat.phase_lock_support(),
            1,
            "a single stuck cell on the diagonal is a one-cell (minimal) lock"
        );
    }

    #[test]
    fn anomaly_ring_is_fixed_size_and_holds_recent_exemplars() {
        // AC-P2-05/07 support: the ring retains a FIXED number of recent banded exemplars; older ones
        // are overwritten (it never grows).
        let mut s = JointSummary::empty();
        let ring_cap = u32::try_from(RING_CAP).unwrap_or(u32::MAX);
        for i in 0..(ring_cap + 5) {
            let a = gated(f64::from(i % 100));
            let b = gated(f64::from((i * 3) % 100));
            s.observe_joint(&a, &b);
        }
        // Exactly RING_CAP slots (fixed-size), even after more than RING_CAP observations.
        assert_eq!(s.ring().len(), RING_CAP);
        // The most-recent exemplar (at the slot just before the head) reflects the last observation's
        // bands — all banded, no true value.
        let last_a = gated(f64::from((ring_cap + 4) % 100));
        let head = usize::from(s.ring_head);
        let last_slot = (head + RING_CAP - 1) % RING_CAP;
        let last_level = u8::try_from(clamp_band(last_a.level())).unwrap_or(0);
        assert_eq!(s.ring()[last_slot].level_a, last_level);
    }

    #[test]
    fn derived_band_is_the_clamped_qualitative_sum() {
        // The derived quantity is the clamped qualitative sum band (the A⊕B conserved-law axis).
        assert_eq!(derived_band(0, 0), 0);
        assert_eq!(derived_band(1, 2), 3);
        // Saturates at the top band (clamped — no overflow, NF-7).
        assert_eq!(derived_band(4, 4), N_BANDS - 1);
        assert_eq!(derived_band(N_BANDS, N_BANDS), N_BANDS - 1);
    }

    #[test]
    fn observe_joint_increments_marginals_grid_and_derived() {
        // A single fold updates exactly the marginal / grid / derived counters for the observed bands.
        let mut s = JointSummary::empty();
        let a = gated(25.0); // some interior band
        let b = gated(75.0); // a higher interior band
        let la = clamp_band(a.level());
        let lb = clamp_band(b.level());
        s.observe_joint(&a, &b);
        assert_eq!(s.marginal_a()[la], 1);
        assert_eq!(s.marginal_b()[lb], 1);
        assert_eq!(s.grid()[la][lb], 1);
        assert_eq!(s.derived()[derived_band(la, lb)], 1);
        assert_eq!(s.count(), 1);
    }

    #[test]
    fn channel_identity_is_its_content_key() {
        let c = chan(4, 7);
        assert_eq!(c.key(), ChannelKey::new(SenseId(4), PhenomenonId(7)));
        assert_eq!(c.score(), 0, "an empty channel scores zero");
    }

    #[test]
    fn channel_summary_accessors_and_default_summary() {
        // The read-only / mutable summary accessors + the Default impl of JointSummary.
        let mut c = chan(2, 3);
        assert_eq!(c.summary(), &JointSummary::empty());
        assert_eq!(JointSummary::default(), JointSummary::empty());
        // The mutable accessor folds an observation in (and the read accessor reflects it).
        c.summary_mut().observe_joint(&gated(50.0), &gated(50.0));
        assert_eq!(c.summary().count(), 1);
    }

    #[test]
    fn max_channels_cap_is_usable_in_the_provisional_table() {
        let table = ConstantsTable::provisional();
        assert!(max_channels_is_usable(&table));
        assert!(table.caps.max_channels > 0);
    }

    #[test]
    fn determinism_same_observations_yield_identical_summary() {
        // NF-1: folding the SAME observation sequence yields a bit-identical summary (the whole struct
        // derives Eq; the band counters are integers).
        let build = || {
            let mut s = JointSummary::empty();
            for k in 0..=4u8 {
                let a = gated(f64::from(k) * 20.0 + 5.0);
                let b = gated(f64::from(4 - k) * 20.0 + 5.0);
                s.observe_joint(&a, &b);
            }
            s
        };
        assert_eq!(build(), build(), "deterministic joint summary");
    }
}
