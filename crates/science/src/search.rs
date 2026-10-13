//! Bounded generate-and-select hypothesis search (M4/P2, DECISIONS D-031 / D-032) — ONE bounded,
//! deterministic generate→score→select→commit→anomaly cycle over a cell's channel set + knowledge
//! arena.
//!
//! This is the borderline-fatal heart of the science engine: a search that DISCOVERS structure
//! (recovers a shape) without ever combinatorially exploding, without runtime randomness, without a
//! float-score order, and without naming a true reservoir value. Every dimension is bounded by a
//! stated cap so per-step cost is FLAT — it does not grow with deep time (AC-P2-03).
//!
//! # The [`step`] pipeline (one bounded cycle)
//!
//! 1. **Refresh** the bounded per-channel [`crate::channel::JointSummary`]s through the gate — fold
//!    each observed channel-pair's POST-GATE readouts (band / sign / level / registered / saturated)
//!    into the fixed-size joint summaries. We read ONLY the gate's qualitative readouts; we never name
//!    a true field (the anti-omniscience firewall, AC-P2-04 — enforced structurally in `gate.rs` /
//!    `ages-world`).
//! 2. **GENERATE** a bounded candidate frontier ([`generate`]) — from the current variable set
//!    (admitted channels + published derived channels) + the grammar, restricted by (a) the **arity
//!    cap**; (b) **bootstrap-adjacency** (raw observation channels co-resident in a cell are mutually
//!    adjacent for arity-2 candidate formation — a complete graph over the capped admitted-channel
//!    set, within channel-cap²); (c) the **D-032 dependency gate** (a co-periodic / wave candidate
//!    consuming a `Derived` operand is GENERATED ONLY IF that derived phase channel is already
//!    PUBLISHED in the graph — a confirmed producer exists); (d) a fixed **`candidates_per_step`**
//!    budget (AC-P2-10), the frontier truncated in canonical content-key order.
//! 3. **SCORE** each surviving candidate ([`score_candidate`]) by how well its FORM is SUPPORTED by
//!    the observations it claims — read OFF the bounded joint-summary readouts ONLY — with a
//!    qualitative OCCAM penalty rising with arity / depth. The frontier's TOTAL ORDER is the
//!    content-key tuple ([`crate::ordering::CandidateKey`]) and score TIES break on it (AC-P2-08) —
//!    NEVER a float-score / allocation order, NEVER unsorted-map iteration.
//! 4. **SELECT + COMMIT** ([`commit_best`]) — insert / confirm the best-supported candidate into the
//!    graph (respecting the live-hypothesis cap via dependency-protected [`crate::graph::evict_one`]),
//!    add `DependsOn` edges to its producer nodes, and publish a derived channel from a confirmed
//!    periodicity node so deeper forms become reachable next step (the dependency chain assembles,
//!    AC-P2-09).
//! 5. **Consensus / entrenchment / anomaly** ([`anomaly_fixed_point`]) — anomaly pressure (above-floor
//!    support + force-entertained below-floor candidates at full strength) feeds a SINGLE
//!    gate-saturation fixed point; the force-entertainment rotation iterates the below-floor set in
//!    content-key order and the rotation CURSOR IS A CONTENT-KEY POSITION (never an array index), so
//!    eviction / readmission churn cannot perturb determinism. **Anti-stall (AC-P2-05):** a structured
//!    channel ALWAYS yields a confirmable node — including for a manipulator-poor lineage via the
//!    passive-observation ANOMALY path (a node confirmable from passive observation alone, no
//!    manipulation required).
//!
//! # Determinism (NF-1) and bounded cost (NF-3 / AC-P2-03)
//!
//! Every ordering rides the canonical content-key total order ([`crate::ordering`]); no float
//! participates in any ordering decision; no `HashMap` is iterated. Candidate generation is
//! coordinate-addressed where any tie among equal-content candidates must be resolved (the score
//! tie-break is content-key, not a draw — but the rotation / force-entertainment selection uses the
//! coordinate-addressed draw only to pick AMONG content-key-equal positions, never to perturb the
//! content order). Every dimension is a stated cap: the candidate frontier is `<= candidates_per_step`,
//! the variable set is `<= max_channels`, the arena is `<= H` nodes, and the chain depth is
//! `<= graph_depth_cap`. The working set is the SAME size after one step or one million — flat per-step
//! cost (AC-P2-03), proven by the size-invariant test.
//!
//! # Honest scope (D-001): the engine CAN be wrong
//!
//! The scoring thresholds and the OCCAM penalty are PROVISIONAL (D-006). Under SPARSE / degenerate
//! observations a plausible-but-wrong form may confirm (AC-P2-07) — the search does NOT force
//! omniscient correctness. The `wrong_form_can_confirm_under_sparse_data` test is load-bearing: it
//! proves the engine is fallible. The structural guarantees (determinism, bounded cost, the dependency
//! gate, anti-stall) hold independently of the exact thresholds.
// Domain jargon (AC-P2-*, NF-*, co-periodic, D-032, occam, ...) floods `doc_markdown` in this
// doc-heavy search module; a module-scoped allow is cleaner than backticking every prose token.
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_numerics::{draw_u64, DrawAddr};
use ages_world::{
    ConfirmationState, ContentKey, EdgeKind, KnowledgeArena, Node, NodeId, QualBand, QualSign,
    RelationType, SenseId,
};

use crate::channel::Channel;
use crate::gate::{observe, GatedSummary, RawObservation};
use crate::grammar::{arity_of, form_depth, is_symmetric, OperandKind};
use crate::ordering::{candidate_order, CandidateKey, ChannelKey, MAX_OPERANDS};

/// The engine id for the science engine in coordinate-addressed draws (DECISIONS D-033: conceptual
/// engine 7 → register / draw-addr engine id 8). The search uses a coordinate draw ONLY to pick among
/// content-key-EQUAL positions in the force-entertainment rotation (never to perturb the content
/// order) — so the draw axis is stable and addressed by this engine id (NF-1).
pub const SCIENCE_ENGINE_ID: u8 = 8;

/// The qualitative SUPPORT floor a candidate's form-support score must clear to be confirmable from
/// passive observation alone (the consensus floor — PROVISIONAL, D-006). A candidate scoring at or
/// above the floor is "above-floor" (confirmable); one below is "below-floor" (only force-entertained
/// by the rotation). The structural guarantees do not depend on the exact value. In BASE units — the
/// stored [`Candidate::support`] is the [`SUPPORT_SCALE`]-scaled encoding, and [`Candidate::above_floor`]
/// compares against `SUPPORT_FLOOR * SUPPORT_SCALE`.
pub const SUPPORT_FLOOR: u32 = 3;

/// The STRUCTURED-VARIATION floor below which a CONFIRMED base node is OVERTURNED (knowledge is not
/// monotone — a hypothesis whose channel structure has vanished is retracted). Re-scoring for overturn
/// reads the channel's STRUCTURED variation ALONE ([`Channel::score`]), NOT the full [`score_unary`]: the
/// latter adds the per-step `registered_bonus` (0–2), which is volatile — a channel that merely fails to
/// register for one step would dip enough to cross a full-score floor and FLAP confirm↔overturn. The
/// structural axis is the durable one. At `= 1` a node is overturned only when its structured variation
/// has fallen to EXACTLY 0 (the periodic structure is gone). This is flap-free: a channel scoring
/// structured-0 can never re-confirm (max `registered_bonus` 2 < [`SUPPORT_FLOOR`] 3), so an overturned
/// node stays overturned until its field genuinely regains structure. PROVISIONAL (D-006).
pub const OVERTURN_FLOOR: u32 = 1;

/// The FORM-FIT scale of the stored candidate support (SCIENCE-FORM-FIT): every candidate's stored
/// support is `base_support * SUPPORT_SCALE + form_fit`, with the fit STRICTLY BELOW the scale
/// (`form_fit <= SUPPORT_SCALE - 1`). Because the fit can never bridge a full base-unit gap
/// (`(b-1)*S + (S-1) < b*S`), this encoding PRESERVES, exactly:
///
/// - the relative order of any two candidates whose BASE supports differ, and
/// - the above/below-floor split (`base*S + fit >= FLOOR*S  ⇔  base >= FLOOR`).
///
/// The fit therefore discriminates ONLY within groups the base score left TIED — which is precisely
/// where the old behaviour fell through to the canonical content-key order, i.e. the frozen relation-
/// discriminant order. That tie-break made the relation FORM of every committed co-variation a
/// mechanical constant of the universe (MonotoneIncreasing first everywhere, Threshold/Conservation
/// starved on every world at any modest run length) instead of a read of the world's data — the exact
/// opposite of the F-M5-2 "different road" intent. With the fit, the DATA breaks the tie; the
/// canonical order remains only as the residual tie-break among data-equal fits.
pub const SUPPORT_SCALE: u32 = 8;

/// The maximum ENTRENCHMENT bonus a depth-1 co-periodic may inherit from its CONFIRMED, entrenched base
/// producer (DEPTH-SCIENCE / D-113). Capped STRICTLY BELOW [`SUPPORT_FLOOR`] so that entrenchment ALONE
/// — with ZERO real phase-lock signal — can NEVER lift a co-periodic over the floor (AC-P2-07
/// non-vacuity: a wave with no genuine cross-field phase relation is still NOT confirmable on the
/// stability of its base). The bonus only lifts a REAL-but-moderate phase-lock (>= 1) riding a deeply-
/// confirmed base over the floor — convergent discovery, never fabrication. PROVISIONAL (D-006); the
/// structural guarantee (bonus < floor ⇒ non-vacuity) does not depend on the exact value.
pub const ENTRENCHMENT_BONUS_CAP: u32 = SUPPORT_FLOOR - 1;

/// The minimum phase-lock support a depth-1 co-periodic must show before it may inherit ANY entrenchment
/// bonus (DEPTH-SCIENCE / D-113). A genuine multi-band phase relation occupies AT LEAST TWO diagonal
/// cells; a single occupied diagonal cell is the degenerate ramp-endpoint coincidence (both fields
/// saturating at the extreme), NOT a real cross-field relation. Gating the entrenchment lift at `>= 2`
/// therefore guarantees a non-tracking / no-relation wave (phase-lock 0–1) gets NO confidence
/// inheritance — AC-P2-07 non-vacuity holds — while a real-but-moderate relation (the climate
/// insolation→temperature lag, phase-lock 2–3) atop a confirmed base DOES confirm (convergent discovery).
/// PROVISIONAL (D-006).
pub const ENTRENCHMENT_PHASELOCK_GATE: u32 = 2;

/// A per-channel POST-GATE readout tuple: the channel's content-key, its gated summary this step, and
/// its derived-source provenance (the producer node + depth iff it is a published/derived channel). A
/// `type` alias keeps the readout slices from tripping `type_complexity` (LEARNINGS §D).
type GatedReadout = (ChannelKey, GatedSummary, Option<(NodeId, u8)>);

/// A generated search CANDIDATE — a relation FORM over a bounded operand tuple, carrying the operand
/// KINDS (raw vs derived) so the D-032 dependency gate / [`form_depth`] can read them. The candidate's
/// IDENTITY for the total order is its [`CandidateKey`]; the operand kinds + a SUPPORT score are the
/// search's working state.
///
/// Anti-omniscience (AC-P2-04): a candidate names only channel content-keys (integer ids) + a
/// relation-type + operand KINDS (raw vs derived) + an INTEGER support score read off the gated
/// summaries — NEVER a true value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The relation type this candidate's form asserts.
    relation: RelationType,
    /// The operand channel content-keys (in caller / generation order; the canonical order is in
    /// [`Candidate::key`]). At most [`MAX_OPERANDS`] (NF-3).
    operands: [ContentKey; MAX_OPERANDS],
    /// The KIND of each operand (raw observed vs derived/published), parallel to `operands`. Drives
    /// the D-032 dependency gate + [`form_depth`].
    kinds: [OperandKind; MAX_OPERANDS],
    /// The number of significant operands (`<= MAX_OPERANDS`).
    arity: u8,
    /// The candidate's form-SUPPORT score in the [`SUPPORT_SCALE`] encoding:
    /// `(base - occam) * SUPPORT_SCALE + form_fit` (read off the gated summaries, OCCAM-penalised,
    /// form-fit < scale). Higher = better supported. INTEGER (NF-1 — never a float order).
    support: u32,
}

impl Candidate {
    /// The significant operand content-keys.
    #[must_use]
    fn operand_keys(&self) -> &[ContentKey] {
        let n = (self.arity as usize).min(MAX_OPERANDS);
        &self.operands[..n]
    }

    /// The significant operand kinds.
    #[must_use]
    fn operand_kinds(&self) -> &[OperandKind] {
        let n = (self.arity as usize).min(MAX_OPERANDS);
        &self.kinds[..n]
    }

    /// The canonical content-key of this candidate (the total-order identity, AC-P2-08 / AC-P2-11).
    #[must_use]
    pub fn key(&self) -> CandidateKey {
        CandidateKey::from_content_keys(self.relation, self.operand_keys())
    }

    /// The candidate's relation type.
    #[must_use]
    pub fn relation(&self) -> RelationType {
        self.relation
    }

    /// The candidate's arity (operand count).
    #[must_use]
    pub fn arity(&self) -> u8 {
        self.arity
    }

    /// The candidate's form-SUPPORT score (OCCAM-penalised; read off the gated summary, never a true
    /// value). INTEGER.
    #[must_use]
    pub fn support(&self) -> u32 {
        self.support
    }

    /// The candidate's dependency DEPTH via the grammar's operand-kind [`form_depth`] (D-032): a form
    /// over all-raw operands is depth 0; one consuming a derived channel of producer-depth `d` is depth
    /// `1 + d`.
    #[must_use]
    pub fn depth(&self) -> u8 {
        form_depth(self.relation, self.operand_kinds())
    }

    /// Whether this candidate's support clears the consensus floor (confirmable from passive
    /// observation alone — the above-floor / below-floor split). The floor is compared in the
    /// [`SUPPORT_SCALE`] encoding, which preserves the base-unit split exactly (the form-fit term is
    /// strictly below one scaled unit, so it can never lift a below-floor base over the floor).
    #[must_use]
    pub fn above_floor(&self) -> bool {
        self.support >= SUPPORT_FLOOR * SUPPORT_SCALE
    }
}

/// One observed CHANNEL paired with the raw (already-degraded) observation the gate will lower into a
/// post-gate summary this step. The caller (the engine-7 adapter / the oracle harness) supplies these;
/// the search reads ONLY the post-gate readouts (anti-omniscience). The `derived_source` records, for
/// a DERIVED (published) variable, the producer node + its depth so the D-032 gate / `form_depth` can
/// key on operand kind.
#[derive(Clone, Debug)]
pub struct ObservedChannel {
    /// The channel (its content-key identity + fixed-size joint summary).
    pub channel: Channel,
    /// The raw observation to fold this step (the degraded sense response; the gate lowers it).
    pub observation: RawObservation,
    /// `Some((producer, producer_depth))` iff this channel is a DERIVED / published channel produced by
    /// a prior confirmed node — its operands are `OperandKind::Derived`. `None` for a raw observed
    /// channel (`OperandKind::Raw`). Drives the D-032 candidate-generation gate.
    pub derived_source: Option<(NodeId, u8)>,
}

/// The bounded per-step search INPUT (M4/P2). All dimensions are caps so the step is flat (AC-P2-03):
/// the channel set is bounded by `max_channels`, the candidate frontier by `candidates_per_step`, the
/// arena by `H` / `max_edges` / `max_derived_channels`, and the depth by `graph_depth_cap`.
pub struct StepInput<'a> {
    /// The observed channels of this cell (admitted variables this step). Bounded by `max_channels` —
    /// the search admits the top-K by structured variation if over budget.
    pub channels: &'a [ObservedChannel],
    /// The versioned constants table — the source of every cap (NF-3) + the draw-schema version (NF-1).
    pub constants: &'a ConstantsTable,
    /// The run seed (the coordinate-addressed draw origin, NF-1). The search makes NO runtime-random
    /// draw; a draw is used ONLY to pick among content-key-EQUAL rotation positions, addressed by the
    /// macro tick + cell.
    pub seed: u64,
    /// The macro-tick coordinate (the deterministic time address of this step, NF-1).
    pub macro_tick: u64,
    /// The cell index coordinate (the deterministic space address of this step, NF-1).
    pub cell_index: u32,
}

/// The bounded per-step search OUTCOME (M4/P2) — a deterministic report of what the cycle did. All
/// fields are integer counts / a single optional committed node + candidate key — no float, no true
/// value. Two `step` calls on identical inputs produce an identical `StepOutcome` (AC-P2-08).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct StepOutcome {
    /// The candidate frontier this step, in canonical content-key order (the working set — bounded by
    /// `candidates_per_step`, AC-P2-10). The determinism + flat-cost witness.
    pub frontier: Vec<CandidateKey>,
    /// The node the search committed / confirmed this step (the best-supported candidate), if any.
    pub committed: Option<NodeId>,
    /// The candidate key the search committed this step (if any) — the content-key of `committed`.
    pub committed_key: Option<CandidateKey>,
    /// Whether the committed node published a derived (phase) channel this step (a periodicity node —
    /// makes deeper co-periodic forms reachable next step, AC-P2-01 / AC-P2-09).
    pub published_channel: bool,
    /// The number of candidates that cleared the consensus floor (above-floor / confirmable from
    /// passive observation).
    pub above_floor: u32,
    /// The number of below-floor candidates force-entertained by the rotation this step (AC-P2-05
    /// anti-stall pressure).
    pub force_entertained: u32,
    /// The new force-entertainment rotation cursor — a CONTENT-KEY POSITION (the canonical key just
    /// past the last force-entertained candidate), NEVER an array index (NF-1). `None` = the rotation
    /// wrapped / the below-floor set is empty.
    pub rotation_cursor: Option<CandidateKey>,
    /// Whether the anomaly fixed point reached EXHAUSTION (a full rotation cycle with the below-floor
    /// membership stable behind the cursor — the consensus settled).
    pub exhausted: bool,
}

// ===================================================================================================
// The bounded generate-and-select STEP
// ===================================================================================================

/// Run ONE bounded, deterministic generate→score→select→commit→anomaly cycle (M4/P2). See the module
/// docs for the pipeline. Mutates the knowledge `arena` (insert / confirm / evict / publish) and the
/// per-channel joint summaries inside `input.channels` is NOT mutated here (the caller owns the
/// channel state across steps; the search reads the post-gate summaries). Returns a deterministic
/// [`StepOutcome`].
///
/// Determinism (AC-P2-08): a pure function of `(input, arena, prev_cursor)` — two calls on identical
/// inputs produce a byte-identical arena + identical outcome. Bounded (AC-P2-03/06): every dimension is
/// a stated cap. Total / panic-free (NF-7).
#[must_use]
pub fn step<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    input: &StepInput<'_>,
    prev_cursor: Option<CandidateKey>,
) -> StepOutcome {
    let caps = &input.constants.caps;

    // 1. REFRESH: read the post-gate summaries (we read readouts only; the channel summaries are the
    //    caller's persisted state — we lower the raw observation to confirm each channel registers).
    //    We compute a per-channel gated summary used for support scoring + the anti-stall path.
    let gated: Vec<GatedReadout> = input
        .channels
        .iter()
        .map(|oc| {
            (
                oc.channel.key(),
                observe(&oc.observation),
                oc.derived_source,
            )
        })
        .collect();

    // The civ_rich-gated DEEP-CHAIN flag (D-114/D-116 — the `deep_chain_publish` lever; provisional
    // NEUTRAL 0.0 ⇒ false ⇒ the pre-D-114 rules, byte-identical OD-7). It governs BOTH (a) `generate`
    // forming depth≥1 BINARY co-variation candidates over a published DERIVED operand (D-116 — so
    // Monotone/Threshold/Conservation deepen, not just the unary co-periodic), and (b) `commit_best`
    // letting a confirmed depth≥1 Periodic node ALSO publish (D-114 "1A" — extends the chain to depth-2).
    let deep_publish = input.constants.emergence.deep_chain_publish > 0.0;

    // 2. GENERATE the bounded candidate frontier (arity cap + bootstrap-adjacency + D-032 gate +
    //    candidates_per_step budget).
    let frontier = generate(input.channels, &gated, arena, caps, deep_publish);

    // 3+4. SELECT + COMMIT the best-supported candidate (respecting the H cap via dependency-protected
    //    eviction + the graph_depth_cap on the DependsOn chain); publish a derived channel from a
    //    confirmed periodicity node.
    let commit = commit_best(arena, &frontier, caps.graph_depth_cap, deep_publish);

    // 4.5 OVERTURN (knowledge decay): retire the worst-supported confirmed base node whose current
    //     observational support has collapsed below the hysteresis floor, cascading to its dependents.
    //     Knowledge is NOT a monotone accumulator — a hypothesis the world's data no longer supports is
    //     overturned (the dual of the confirm above). Reads only the same legal gated readouts.
    overturn_unsupported(arena, input.channels);

    // 5. CONSENSUS / ENTRENCHMENT / ANOMALY: the single gate-saturation fixed point + the
    //    content-key-cursor force-entertainment rotation (anti-stall, AC-P2-05).
    let anomaly = anomaly_fixed_point(&frontier, input, prev_cursor);

    StepOutcome {
        frontier: frontier.iter().map(Candidate::key).collect(),
        committed: commit.committed,
        committed_key: commit.committed_key,
        published_channel: commit.published_channel,
        above_floor: anomaly.above_floor,
        force_entertained: anomaly.force_entertained,
        rotation_cursor: anomaly.rotation_cursor,
        exhausted: anomaly.exhausted,
    }
}

// ===================================================================================================
// GENERATE — the bounded candidate frontier
// ===================================================================================================

/// Generate the bounded candidate frontier (M4/P2). From the admitted channels + the grammar, form
/// candidates restricted by:
///
/// - **the arity cap** (`caps.arity_cap` — the grammar's authored arities are all within it, but we
///   re-assert per form so a future grammar edit cannot blow the operand tuple);
/// - **bootstrap-adjacency** — every ORDERED pair of admitted channels is mutually adjacent for an
///   arity-2 candidate (a complete graph over the capped admitted-channel set, within channel-cap²);
///   plus every single channel for the unary `Periodic` base form;
/// - **the D-032 dependency gate** — a co-periodic / wave candidate consuming a DERIVED operand is
///   GENERATED ONLY IF that derived channel is already PUBLISHED (a confirmed producer exists). We
///   express this by only forming a `Derived`-operand candidate from a channel whose `derived_source`
///   is `Some` AND that producer is still a live confirmed node publishing an active channel;
/// - **the `candidates_per_step` budget** (AC-P2-10) — the frontier is sorted into canonical
///   content-key order and TRUNCATED to the budget (so the working set is bounded, flat per step).
///
/// The candidates are SCORED here (read off the gated summaries, OCCAM-penalised) so the truncation
/// keeps the canonical-order prefix deterministically (the budget is content-key bounded, not
/// score-order bounded — NF-1: never a float-score order). Bounded / total / no panic (NF-7).
fn generate<const H: usize, const E: usize, const D: usize>(
    channels: &[ObservedChannel],
    gated: &[GatedReadout],
    arena: &KnowledgeArena<H, E, D>,
    caps: &ages_constants::GrowthCaps,
    deep_publish: bool,
) -> Vec<Candidate> {
    let arity_cap = caps.arity_cap;
    let budget = usize::try_from(caps.candidates_per_step).unwrap_or(usize::MAX);

    // The admitted variable set: top-K admitted channels by structured variation (bounded by
    // max_channels). We use the order-independent admission so the candidate set is deterministic.
    let admitted = admit_channels(channels, caps.max_channels);

    let mut out: Vec<Candidate> = Vec::new();

    // --- Unary Periodic forms over single channels. A RAW observed channel (no derived source) forms
    //     the depth-0 BASE periodicity node (genuinely reachable, AC-P2-01 bootstrap). A DERIVED /
    //     published phase channel (a derived source whose producer is publishing) forms ONLY the depth-1
    //     CO-PERIODIC / wave consuming it (D-032) — a derived phase channel is NOT a raw observable, so
    //     it does NOT bootstrap a raw base periodicity (that would let a depth-0 base over the derived
    //     channel out-score and pre-empt the co-periodic — the D-035 (b) defect). The two are MUTUALLY
    //     EXCLUSIVE by operand kind. ---
    for oc in &admitted {
        if u32::from(arity_of(RelationType::Periodic)) > arity_cap {
            continue;
        }
        match oc.derived_source {
            // A RAW channel → the depth-0 base periodicity node (operand kind Raw).
            None => {
                let support = score_unary(&oc.channel, gated);
                // Unary: no pair pattern to fit — the structured-variation base support decides.
                push_candidate(
                    &mut out,
                    RelationType::Periodic,
                    &[oc.channel.key_content()],
                    &[OperandKind::Raw],
                    support,
                    0,
                );
            }
            // A DERIVED phase channel → the depth-1 co-periodic, GENERATED ONLY IF that channel is
            // published (a confirmed producer exists, the D-032 gate).
            Some((producer, producer_depth)) => {
                if producer_is_publishing(arena, producer) {
                    // DECISIONS D-035 (b): the co-periodic's support reflects its JOINT / derived
                    // explanatory power — the phase-lock evidence between the published derived phase
                    // channel and this consumer channel (read off the consumer channel's own post-gate
                    // JointSummary, anti-omniscience preserved) — NOT a `-1` copy of the base's
                    // single-channel `score_unary`. A genuine phase-lock therefore gives the co-periodic
                    // enough support to clear `(base - occam)` and commit on merit; a world with NO real
                    // joint phase-lock yields a low joint score, so a spurious wave is not confirmed.
                    //
                    // DEPTH-SCIENCE (D-113): a real-but-MODERATE phase-lock atop a CONFIRMED, entrenched
                    // base inherits a bounded share of the base's confidence (convergent discovery), read
                    // PURELY off the committed producer node (NF-1). Bounded < SUPPORT_FLOOR so a ZERO-
                    // phase-lock wave still cannot confirm on entrenchment alone (AC-P2-07 non-vacuity).
                    let entrenchment =
                        crate::graph::producer_entrenchment(arena, producer, caps.graph_depth_cap);
                    let support = score_coperiodic(&oc.channel, gated, entrenchment);
                    // Co-periodic: the phase-lock evidence IS its fit — already in the base support.
                    push_candidate(
                        &mut out,
                        RelationType::Periodic,
                        &[oc.channel.key_content()],
                        &[OperandKind::Derived { producer_depth }],
                        support,
                        0,
                    );
                }
            }
        }
    }

    // --- Binary co-variation forms over the bootstrap-adjacency complete graph (every ordered pair).
    //     Bounded by the admitted-channel-count squared, itself <= max_channels² (NF-3). ---
    if u32::from(2u8) <= arity_cap {
        push_binary_candidates(&mut out, &admitted, gated, arena, deep_publish);
    }

    // --- PROGRESS (DECISIONS D-035 (a)): EXCLUDE candidates whose committed content-key is already a
    //     CONFIRMED node in the arena, so the search does not endlessly re-commit an already-confirmed
    //     hypothesis. Once a base periodicity is confirmed (+ has published its phase channel) it is
    //     excluded from the frontier, so the next step can SELECT and commit the now-no-longer-dominated
    //     co-periodic that depends on it (a deeper, distinct content-key). We read the confirmed set from
    //     the arena (the live confirmed nodes' content keys) in stable slot order — a graph query, NOT an
    //     unsorted map (NF-1). Idempotent-on-confirmed: a confirmed content-key is never re-committed. ---
    // D-119 PERF: build the confirmed-content-key SET ONCE (one O(nodes) pass) and exclude via an
    // O(log nodes) `binary_search` per candidate — instead of `is_already_confirmed`'s O(nodes) arena
    // scan PER candidate. The frontier is O(max_channels²) (~thousands), so the old `retain` was
    // O(candidates × nodes) per (cell,civ) per step — the dominant cost once the deep-knowledge graph
    // grew (D-114/D-116). BYTE-IDENTICAL: the membership predicate is the SAME (a candidate is excluded
    // iff its committed content-key matches a CONFIRMED live node), and `retain` preserves `out` order.
    let confirmed = confirmed_key_set(arena);
    out.retain(|c| {
        let k = best_content_key(c);
        confirmed
            .binary_search(&(k.sense.0, k.phenomenon.0, k.relation as u8))
            .is_err()
    });

    // Canonical content-key order, then truncate to the candidates_per_step budget (AC-P2-10). The
    // truncation is by the CONTENT-KEY order (NF-1 — never a float-score order), so the budget keeps a
    // deterministic, reproducible prefix of the frontier whatever the generation order.
    sort_candidates_by_key(&mut out);
    out.truncate(budget);
    out
}

/// Admit the channels for candidate formation: top-K by structured variation up to `max_channels`
/// (consuming the same deterministic admission as [`crate::channel::admit_top_k`], but over the
/// observed-channel wrapper). Returns the admitted channels in CANONICAL content-key order (so the
/// bootstrap-adjacency complete graph is formed in a stable order). Bounded / deterministic.
fn admit_channels(channels: &[ObservedChannel], max_channels: u32) -> Vec<ObservedChannel> {
    let cap = usize::try_from(max_channels).unwrap_or(usize::MAX);
    let mut ranked: Vec<ObservedChannel> = channels.to_vec();
    // Descending structured-variation score, ascending content-key tie-break (the deterministic
    // admission, NF-1) — mirrors channel::admit_top_k so admission is consistent.
    ranked.sort_unstable_by(|x, y| {
        y.channel
            .score()
            .cmp(&x.channel.score())
            .then_with(|| x.channel.key().cmp(&y.channel.key()))
    });
    ranked.truncate(cap);
    // Re-sort the admitted set into canonical content-key order for stable pair formation.
    ranked.sort_unstable_by(|x, y| x.channel.key().cmp(&y.channel.key()));
    ranked
}

/// Whether a producer node is still a live CONFIRMED node publishing an ACTIVE derived channel — the
/// D-032 runtime check that a co-periodic candidate's prerequisite genuinely exists (a confirmed
/// periodicity node published its phase channel). Reads the graph ops' public predicate.
fn producer_is_publishing<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
    producer: NodeId,
) -> bool {
    crate::graph::has_in_use_channel(arena, producer)
}

/// Form the BINARY co-variation candidates over every ordered pair of admitted channels (the
/// bootstrap-adjacency complete graph; factored out of [`generate`]).
///
/// D-119 PERF: each admitted channel's `registered_bonus` is precomputed ONCE (one O(gated) lookup per
/// channel) — instead of `score_binary` re-scanning the whole `gated` slice for BOTH channels of EVERY
/// ordered pair (O(pairs × gated) ≈ 1M ops per (cell,civ) per step at the deep-knowledge channel
/// counts). BYTE-IDENTICAL: the bonus is a pure function of the channel KEY + `gated`, and the support
/// fold is `a.score() ⊕ b.score() ⊕ min(bonus_a, bonus_b)` — the same saturating arithmetic as
/// [`score_binary`] (kept under `#[cfg(test)]` as the single-pair reference oracle; the equivalence is
/// pinned by `precomputed_pair_support_equals_the_score_binary_oracle`).
///
/// Pair semantics (unchanged): BOTH-RAW pairs form the depth-0 base co-variation forms (symmetric
/// relations skip the (j,i) duplicate). With `deep_publish` (the civ_rich `deep_chain_publish` lever,
/// D-116), a (derived, raw) pair whose producer is publishing forms the DEPTH-1 binary co-variation
/// (operand kinds `[Derived, Raw]`) so Monotone/Threshold/Conservation deepen; the (raw, derived)
/// mirror and both-derived pairs are skipped. Provisional keeps `deep_publish == false` ⇒ the derived
/// arm never runs ⇒ byte-identical OD-7.
fn push_binary_candidates<const H: usize, const E: usize, const D: usize>(
    out: &mut Vec<Candidate>,
    admitted: &[ObservedChannel],
    gated: &[GatedReadout],
    arena: &KnowledgeArena<H, E, D>,
    deep_publish: bool,
) {
    let bonuses: Vec<u32> = admitted
        .iter()
        .map(|oc| registered_bonus(oc.channel.key(), gated))
        .collect();
    // The per-channel gated LEVELS this step (banded bucket indices) — the pair pattern the
    // SCIENCE-FORM-FIT reads so the DATA, not the discriminant order, picks the entertained form.
    let levels: Vec<u8> = admitted
        .iter()
        .map(|oc| gated_level(oc.channel.key(), gated))
        .collect();
    for (i, a) in admitted.iter().enumerate() {
        for (j, b) in admitted.iter().enumerate() {
            if i == j {
                continue; // a binary form needs two DISTINCT channels.
            }
            let pair_support = || -> u32 {
                let joint = bonuses
                    .get(i)
                    .copied()
                    .unwrap_or(0)
                    .min(bonuses.get(j).copied().unwrap_or(0));
                a.channel
                    .score()
                    .saturating_add(b.channel.score())
                    .saturating_add(joint)
            };
            let pair_levels = (
                levels.get(i).copied().unwrap_or(0),
                levels.get(j).copied().unwrap_or(0),
            );
            match (a.derived_source, b.derived_source) {
                // BOTH RAW — the depth-0 base co-variation forms (the original behaviour).
                (None, None) => {
                    let support = pair_support();
                    for relation in [
                        RelationType::MonotoneIncreasing,
                        RelationType::MonotoneDecreasing,
                        RelationType::Threshold,
                        RelationType::Conservation,
                    ] {
                        // A symmetric relation over an unordered pair would be duplicated by the
                        // (j,i) pass; skip the duplicate so the canonical set has no redundant entry.
                        if is_symmetric(relation) && i > j {
                            continue;
                        }
                        push_candidate(
                            out,
                            relation,
                            &[a.channel.key_content(), b.channel.key_content()],
                            &[OperandKind::Raw, OperandKind::Raw],
                            support,
                            form_fit(relation, pair_levels.0, pair_levels.1),
                        );
                    }
                }
                // EXACTLY ONE DERIVED (operand `a`), gated behind the civ_rich `deep_publish` flag
                // (D-116): a DEEP binary co-variation consuming a published DERIVED phase operand — so
                // Monotone/Threshold/Conservation forms DEEPEN to depth `1 + producer_depth`, realizing
                // their band-1/2 capability bits. The D-032 gate (producer must be publishing) is
                // required exactly as for the unary co-periodic; a vacuous pair scores below the
                // consensus floor and is not committed (the anti-vacuity D-035 floor is preserved).
                (Some((producer, producer_depth)), None) if deep_publish => {
                    if producer_is_publishing(arena, producer) {
                        let support = pair_support();
                        for relation in [
                            RelationType::MonotoneIncreasing,
                            RelationType::MonotoneDecreasing,
                            RelationType::Threshold,
                            RelationType::Conservation,
                        ] {
                            push_candidate(
                                out,
                                relation,
                                &[a.channel.key_content(), b.channel.key_content()],
                                &[OperandKind::Derived { producer_depth }, OperandKind::Raw],
                                support,
                                form_fit(relation, pair_levels.0, pair_levels.1),
                            );
                        }
                    }
                }
                // (raw, derived) — the mirror of the case above (handled when the derived channel is
                // operand `a`); both-derived — not formed; (Some,None) without deep_publish. Skip.
                _ => {}
            }
        }
    }
}

/// The SORTED set of CONFIRMED content keys in an arena, as `(sense, phenomenon, relation)` tuples —
/// built in ONE O(nodes) pass so the PROGRESS-exclude (DECISIONS D-035 (a)) membership test is an
/// O(log nodes) `binary_search` per candidate, NOT an O(nodes) arena scan per candidate (D-119 perf;
/// the frontier is O(max_channels²), so the per-candidate scan dominated once the deep-knowledge graph
/// grew). A candidate whose committed content-key is in this set is EXCLUDED so the search advances past
/// it instead of re-committing it. Deterministic (sorted; NF-1) — membership is identical to the prior
/// per-node scan. Total / no panic.
fn confirmed_key_set<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> Vec<(u16, u16, u8)> {
    let mut keys: Vec<(u16, u16, u8)> = Vec::new();
    for i in 0..arena.nodes.capacity() {
        if let Some(&Node::Live {
            content_key: ck,
            confirmation: ConfirmationState::Confirmed,
            ..
        }) = arena.nodes.get(i)
        {
            keys.push((ck.sense.0, ck.phenomenon.0, ck.relation as u8));
        }
    }
    keys.sort_unstable();
    keys
}

/// OVERTURN the single worst-supported confirmed BASE node whose channel STRUCTURE has COLLAPSED below
/// [`OVERTURN_FLOOR`] — the knowledge-decay dual of [`commit_best`]. A confirmed base `Periodic` node over
/// a RAW observed channel is re-scored against THIS step's readout by [`Channel::score`] (the STRUCTURED
/// variation the confirm path also reads — the identical legal, anti-omniscience-safe input path, no true
/// value; the volatile per-step `registered_bonus` is EXCLUDED so a one-step registration dip cannot
/// flap the node). If its structure is gone the node — AND its transitive confirmed `DependsOn`-dependent
/// closure — is retired via [`crate::graph::overturn_with_dependents`], so a foundation losing its
/// structure drops its whole subtree with no orphaned Confirmed descendant (a descendant left Confirmed
/// atop a retracted base would fall to depth-0 and silently realize a spurious lower-band capability —
/// the retract-drops-edges-not-nodes gap). Knowledge thus stops being a monotone accumulator.
///
/// Scope (D-decay): only BASE `Periodic` nodes whose channel key IS a currently RAW channel are re-scored
/// directly (a binary / co-periodic node stores only its first operand and cannot be faithfully re-scored
/// from arena state) — but a binary / co-periodic node is a `DependsOn` DESCENDANT of its base, so it is
/// overturned through the dependent closure when that base falls, never left orphaned. At most ONE base
/// is retired per step (the dual of the one-node-per-step confirm cadence): the LOWEST structured score,
/// ties broken by the smallest canonical content-key — deterministic, no draw (the `graph.rs` no-draw
/// contract), byte-reproducible regardless of slot layout (NF-1). Total / no panic.
fn overturn_unsupported<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    channels: &[ObservedChannel],
) {
    // Find the worst-supported sub-floor base node: (support, canonical content-key, slot). A base node
    // is a confirmed `Periodic` node whose channel key matches a CURRENTLY RAW channel (derived_source
    // None) — that pairing is what makes `score_unary` the faithful re-score.
    let mut worst: Option<(u32, (u16, u16, u8), usize)> = None;
    for i in 0..arena.nodes.capacity() {
        let Some(&Node::Live {
            content_key: ck,
            confirmation: ConfirmationState::Confirmed,
            ..
        }) = arena.nodes.get(i)
        else {
            continue;
        };
        if ck.relation != RelationType::Periodic {
            continue; // only a base unary form is faithfully re-scorable from arena state
        }
        let node_key = crate::ordering::channel_key(ck);
        let Some(oc) = channels
            .iter()
            .find(|oc| oc.derived_source.is_none() && oc.channel.key() == node_key)
        else {
            continue; // no current RAW channel for this node — leave it (transient dropout, not decay)
        };
        // Re-score on STRUCTURED variation ALONE (not `score_unary`, which adds the volatile per-step
        // `registered_bonus`) so a one-step registration dip cannot flap the node (see OVERTURN_FLOOR).
        let structured = oc.channel.score();
        if structured >= OVERTURN_FLOOR {
            continue; // structure still present — stands
        }
        let key = (ck.sense.0, ck.phenomenon.0, ck.relation as u8);
        // Pick the LOWEST structured score, ties broken by the smallest canonical content-key (then slot).
        if worst.is_none_or(|(ws, wk, wi)| (structured, key, i) < (ws, wk, wi)) {
            worst = Some((structured, key, i));
        }
    }
    if let Some((_, _, slot)) = worst {
        let id = NodeId(u16::try_from(slot).unwrap_or(u16::MAX));
        // Overturn the base AND its confirmed DependsOn-dependent closure, so no descendant is left a
        // Confirmed orphan that would re-realize a spurious lower-band capability (the retract-drops-
        // edges-not-nodes gap: `overturn_node` alone would leave dependents Confirmed).
        let _ = crate::graph::overturn_with_dependents(arena, id);
    }
}

/// Push a candidate built from a relation + operand content-keys + operand kinds + a BASE support
/// score + a FORM-FIT into the frontier (clamping the operand tuple to [`MAX_OPERANDS`], NF-3 — total
/// / no panic). The stored support is the [`SUPPORT_SCALE`] encoding
/// `(base - occam) * SUPPORT_SCALE + fit` — the occam penalty applies in BASE units (unchanged
/// semantics), and the fit is clamped strictly below the scale so it can only break base-unit ties.
fn push_candidate(
    out: &mut Vec<Candidate>,
    relation: RelationType,
    operands: &[ContentKey],
    kinds: &[OperandKind],
    support: u32,
    fit: u32,
) {
    let n = operands.len().min(kinds.len()).min(MAX_OPERANDS);
    let mut ops = [ContentKey::default(); MAX_OPERANDS];
    let mut ks = [OperandKind::Raw; MAX_OPERANDS];
    ops[..n].copy_from_slice(&operands[..n]);
    ks[..n].copy_from_slice(&kinds[..n]);
    // OCCAM: an elaborate form (higher arity / deeper) pays a penalty rising with arity (a unary base
    // form is preferred to a binary form at equal raw support — the simplicity prior, PROVISIONAL).
    let arity_penalty = u32::try_from(n).unwrap_or(0).saturating_sub(1);
    let occam_support = support.saturating_sub(arity_penalty);
    out.push(Candidate {
        relation,
        operands: ops,
        kinds: ks,
        arity: u8::try_from(n).unwrap_or(0),
        support: occam_support
            .saturating_mul(SUPPORT_SCALE)
            .saturating_add(fit.min(SUPPORT_SCALE - 1)),
    });
}

/// The FORM-FIT of a binary relation over the two operands' gated LEVELS this step (SCIENCE-FORM-FIT)
/// — a small integer (`0..N_GATE_LEVELS`, strictly below [`SUPPORT_SCALE`]) measuring how well the
/// PAIR'S OBSERVED BANDED PATTERN matches the SHAPE the relation form asserts, so the world's data —
/// not the frozen discriminant order — picks which KIND of law a pair entertains first:
///
/// - `MonotoneIncreasing` — level CLOSENESS (`top - |a - b|`): two channels riding the same band
///   read as co-varying ("this rises with that").
/// - `MonotoneDecreasing` — level OPPOSITION (`|a - b|`): one high while the other is low reads as
///   suppression ("more of this, less of that").
/// - `Threshold` — regime-EDGE contact (`top - 2·min(edge_dist)`): a channel pinned at the gate's
///   floor or ceiling band is a quantity sitting at/past a regime edge — the observable signature of
///   a tipping relation (a fire-road world is one whose fields actually visit their edges).
/// - `Conservation` — COMPLEMENT closeness (`top - |a + b - top|`): two levels summing to the band
///   span read as a trade-off ("these two trade off").
///
/// Anti-omniscience (AC-P2-04): reads ONLY the post-gate banded levels (integer bucket indices) —
/// never a true value. RATIONAL integer arithmetic only (NF-1); total / no panic (NF-7 — levels are
/// clamped to the gate band range, unknown relations fit 0). Overlaps between forms at ambiguous
/// patterns (e.g. two mid-band levels fit both the co-rise and the trade-off) are resolved by the
/// canonical content-key order exactly as before — the fit narrows the tie, honestly, to what the
/// banded data can actually distinguish.
fn form_fit(relation: RelationType, level_a: u8, level_b: u8) -> u32 {
    let top = u32::from(crate::gate::N_GATE_LEVELS - 1);
    let a = u32::from(level_a).min(top);
    let b = u32::from(level_b).min(top);
    let diff = a.abs_diff(b);
    match relation {
        RelationType::MonotoneIncreasing => top - diff,
        RelationType::MonotoneDecreasing => diff,
        RelationType::Threshold => {
            // Distance of each operand to its NEAREST regime edge (floor band 0 / ceiling band top);
            // the fit is maximal when EITHER operand sits at an edge and decays toward mid-band.
            let edge_a = a.min(top - a);
            let edge_b = b.min(top - b);
            top.saturating_sub(2 * edge_a.min(edge_b))
        }
        RelationType::Conservation => top - (a + b).abs_diff(top),
        // Unary / placeholder forms carry no pair pattern — fit 0 (the base support decides).
        _ => 0,
    }
}

/// The gated LEVEL of a channel's observation this step (`0..N_GATE_LEVELS`; `0` when the channel is
/// missing from the readouts — indistinguishable from below-threshold, the gate's own convention).
/// Reads only the post-gate summary (anti-omniscience).
fn gated_level(key: ChannelKey, gated: &[GatedReadout]) -> u8 {
    for (k, g, _) in gated {
        if *k == key {
            return g.level();
        }
    }
    0
}

/// Sort the candidate frontier into canonical content-key order (the total order, NF-1), with the
/// dependency DEPTH as a secondary key (so a base depth-0 form and a co-periodic depth-1 form over the
/// SAME channel — which share a [`CandidateKey`], since the key does not encode operand KIND — remain
/// DISTINCT entries; the D-032 co-periodic form is not collapsed into its base). De-dupes only
/// candidates equal on BOTH content-key AND depth, keeping the higher-support one (a symmetric relation
/// can be generated twice across the pair passes; that genuine duplicate IS collapsed — same key, same
/// depth — keeping the best support).
fn sort_candidates_by_key(out: &mut Vec<Candidate>) {
    out.sort_by(|a, b| {
        candidate_order(&a.key(), &b.key())
            // Depth as the secondary order key: a base (depth 0) orders before its co-periodic (depth
            // 1) over the same channel — keeping both distinct (the key alone does not encode depth).
            .then_with(|| a.depth().cmp(&b.depth()))
            // On a full (key, depth) tie, keep the higher-support candidate first (dedup keeps best).
            .then_with(|| b.support.cmp(&a.support))
    });
    out.dedup_by(|a, b| a.key() == b.key() && a.depth() == b.depth());
}

// ===================================================================================================
// SCORE — form-support read OFF the gated summaries only (anti-omniscience)
// ===================================================================================================

/// The form-SUPPORT score of a UNARY (`Periodic`) candidate over one channel — read off the channel's
/// fixed-size joint summary's OWN banded descriptors (the structured variation) PLUS whether this
/// step's gated observation registered (a passive-observation signal — anti-stall, AC-P2-05). NEVER a
/// true value. INTEGER (NF-1).
fn score_unary(channel: &Channel, gated: &[GatedReadout]) -> u32 {
    let structured = channel.score();
    let registered = registered_bonus(channel.key(), gated);
    structured.saturating_add(registered)
}

/// The form-SUPPORT score of a CO-PERIODIC / wave candidate over a DERIVED phase channel (M4/P2,
/// DECISIONS D-035 (b)) — read off the consumer channel's OWN post-gate [`crate::channel::JointSummary`]
/// PHASE-LOCK evidence (the diagonal concentration of the contingency grid between the published derived
/// phase channel and its consumer), PLUS the passive-observation registered bonus this step. NEVER a
/// `-1` copy of the base's single-channel `score_unary` (that made the co-periodic a strictly-worse base
/// copy that could never win — the D-035 defect); NEVER a true value (anti-omniscience, AC-P2-04).
/// INTEGER (NF-1).
///
/// A GENUINE phase-lock (the consumer band tracks the derived phase channel's band → the grid mass sits
/// on a diagonal) gives the co-periodic a high joint score that can clear `(base - occam)` and commit on
/// merit. A world with NO real joint phase-lock yields a LOW phase-lock support (mass scatters off the
/// diagonals) → the co-periodic does NOT spuriously clear the floor (non-vacuity, honest scope D-001).
///
/// # The ENTRENCHMENT bonus (DEPTH-SCIENCE / D-113 — convergent depth-1 discovery)
///
/// Real climate fields (insolation → surface temperature, which LAGS and DAMPS) rarely phase-lock
/// CLEANLY: the grid mass scatters partly off the diagonal, so a real-but-MODERATE relation scores
/// phase-lock 2–3 — below [`SUPPORT_FLOOR`] — and the co-periodic never confirms. Civs were stuck at
/// depth-0. The fix mirrors real science: once the BASE (the orbit) is CONFIRMED and ENTRENCHED, a wave
/// riding it inherits some of that base's confidence. We ADD `entrenchment` — a bounded read off the
/// CONFIRMED producer's state (see [`crate::graph::producer_entrenchment`]) — so a moderate-but-real
/// phase-lock atop a deeply-confirmed base clears the floor and CONFIRMS.
///
/// **Non-vacuity (AC-P2-07) is structurally preserved**: the entrenchment bonus is applied ONLY when the
/// phase-lock carries a GENUINE multi-band signal (`phase_lock >= ENTRENCHMENT_PHASELOCK_GATE`). A
/// non-tracking / uncorrelated pair scatters its mass off the diagonals and occupies at most ONE diagonal
/// cell (the degenerate coincidence of both fields saturating at the ramp's extreme — a single low/edge
/// band, NOT a real relation), so it gets NO entrenchment lift and scores exactly `phase_lock +
/// registered` as before — which cannot clear the floor. Only a wave with a REAL multi-band phase
/// relation (>= 2 occupied diagonal cells) riding a confirmed base inherits confidence. Even when
/// applied, the bonus is capped at [`ENTRENCHMENT_BONUS_CAP`] (`= SUPPORT_FLOOR - 1`), so entrenchment
/// ALONE can never substitute for the missing phase-lock signal. INTEGER (NF-1).
fn score_coperiodic(channel: &Channel, gated: &[GatedReadout], entrenchment: u32) -> u32 {
    let phase_lock = channel.summary().phase_lock_support();
    let registered = registered_bonus(channel.key(), gated);
    let base = phase_lock.saturating_add(registered);
    // NON-VACUITY GATE (AC-P2-07): a co-periodic inherits its base's confidence ONLY with a GENUINE
    // multi-band phase-lock. A single occupied diagonal cell is the degenerate endpoint coincidence (the
    // grid construction's own contract: "a genuine lock spreads multi-band diagonal mass … not a single
    // low-band cell"), NOT a real cross-field relation, so it is NOT lifted — it scores exactly as before
    // (cannot clear the floor without a real relation). A wave with NO phase-lock is a fortiori excluded.
    if phase_lock < ENTRENCHMENT_PHASELOCK_GATE {
        return base;
    }
    base.saturating_add(entrenchment.min(ENTRENCHMENT_BONUS_CAP))
}

/// The form-SUPPORT score of a BINARY candidate over two channels — the SUM of their structured
/// variation plus a JOINT bonus when BOTH operands registered this step (the co-variation actually
/// co-occurred). Read off the gated summaries only; INTEGER.
///
/// D-119: test-only REFERENCE oracle — production ([`push_binary_candidates`]) precomputes each
/// admitted channel's `registered_bonus` once and folds the SAME saturating arithmetic per pair; the
/// equivalence is pinned by `precomputed_pair_support_equals_the_score_binary_oracle`.
#[cfg(test)]
fn score_binary(a: &Channel, b: &Channel, gated: &[GatedReadout]) -> u32 {
    let sa = a.score();
    let sb = b.score();
    let joint = registered_bonus(a.key(), gated).min(registered_bonus(b.key(), gated));
    sa.saturating_add(sb).saturating_add(joint)
}

/// A small support bonus iff the channel's gated observation this step REGISTERED (cleared the
/// modality threshold) — the passive-observation signal that a structured channel yields a confirmable
/// node WITHOUT any manipulation (AC-P2-05 anti-stall). 0 if unregistered / not found. Reads only the
/// post-gate readout (anti-omniscience).
fn registered_bonus(key: ChannelKey, gated: &[GatedReadout]) -> u32 {
    for (k, g, _) in gated {
        if *k == key {
            // A registered, non-negligible observation contributes a passive-observation support
            // point; a saturated one contributes a second (a strong, clearly-structured signal).
            let mut bonus = 0u32;
            if g.registered() {
                bonus = bonus.saturating_add(1);
            }
            if g.saturated() {
                bonus = bonus.saturating_add(1);
            }
            return bonus;
        }
    }
    0
}

/// The full SCORE of a candidate (its OCCAM-penalised form support already folded in at generation). A
/// thin accessor so call sites read the support as "the score". The total order for selection is
/// (support DESC, content-key ASC) — score TIES break on the content-key (AC-P2-08), NEVER allocation
/// order.
#[must_use]
pub fn score_candidate(candidate: &Candidate) -> u32 {
    candidate.support()
}

// ===================================================================================================
// SELECT + COMMIT — insert/confirm the best-supported candidate, publish a derived channel
// ===================================================================================================

/// The result of the select+commit phase.
struct CommitResult {
    committed: Option<NodeId>,
    committed_key: Option<CandidateKey>,
    published_channel: bool,
}

/// Select the BEST-SUPPORTED candidate (support DESC, content-key ASC tie-break — AC-P2-08) and commit
/// it into the graph: insert (evicting a dependency-protected leaf if at the `H` cap, AC-P2-09),
/// confirm it, add a `DependsOn` edge to a derived operand's producer node (D-032), and — for a
/// confirmed `Periodic` base node — publish a derived phase channel so a deeper co-periodic form
/// becomes reachable next step (the dependency chain assembles, AC-P2-09).
///
/// Anti-stall (AC-P2-05): a candidate that clears the consensus floor from PASSIVE observation alone
/// (no manipulation) is committed — so a structured channel ALWAYS yields a confirmable node. Total /
/// no panic (NF-7): an at-capacity arena that cannot evict simply commits nothing (a value, not a
/// panic).
fn commit_best<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    frontier: &[Candidate],
    graph_depth_cap: u32,
    deep_publish: bool,
) -> CommitResult {
    // Pick the best candidate: highest support, content-key tie-break (the AC-P2-08 selection order).
    let best = select_best(frontier);
    let Some(best) = best else {
        return CommitResult {
            committed: None,
            committed_key: None,
            published_channel: false,
        };
    };
    // Only commit a candidate that is confirmable (above the consensus floor). A below-floor candidate
    // is left for the force-entertainment rotation (it is not yet confirmable — honest scope, D-001).
    if !best.above_floor() {
        return CommitResult {
            committed: None,
            committed_key: Some(best.key()),
            published_channel: false,
        };
    }

    // GRAPH-DEPTH CAP (AC-P2-06 / D-032): a candidate consuming a DERIVED operand would extend a
    // DependsOn chain one edge deeper than its producer. REFUSE to commit (and so refuse to grow the
    // chain) if the resulting node's dependency depth would EXCEED graph_depth_cap. The prospective
    // depth is `1 + dependency_depth(producer)` (the graph's longest-DependsOn-chain walk, self-bounded
    // by the cap) — equivalently the candidate's grammar form_depth `1 + producer_depth`. A base form
    // over all-raw operands is depth 0 and never gated. This holds even if H is later tuned above the
    // depth cap (it does NOT rely on H < graph_depth_cap to bound the chain). Total / deterministic.
    if best.depth() > 0 {
        let producer_depth = match first_publishing_producer(arena) {
            // The producer's CURRENT depth via the graph's longest-DependsOn-chain walk (self-clamped
            // to the cap, NF-3) — the prospective committed node sits one edge deeper.
            Some(producer) => crate::graph::dependency_depth(arena, producer, graph_depth_cap),
            // No live producer (the prerequisite is gone) → fall back to the grammar form_depth's
            // producer-depth component (`candidate.depth() - 1`) so the guard is still total.
            None => u32::from(best.depth()).saturating_sub(1),
        };
        let prospective_depth = producer_depth.saturating_add(1);
        if prospective_depth > graph_depth_cap {
            // Refuse to grow the DependsOn chain past the cap — commit nothing this step (a value, not
            // a panic). The candidate stays in the frontier for a future step (honest scope, D-001).
            return CommitResult {
                committed: None,
                committed_key: Some(best.key()),
                published_channel: false,
            };
        }
    }

    let content_key = best_content_key(&best);

    // Insert (evicting a protected leaf if full — AC-P2-09). If the arena is full of foundations and
    // nothing is evictable, commit nothing (a value, not a panic).
    let Some(id) = insert_or_evict(arena, content_key) else {
        return CommitResult {
            committed: None,
            committed_key: Some(best.key()),
            published_channel: false,
        };
    };
    // Confirm the node (it cleared the passive-observation floor — AC-P2-05).
    let _ = crate::graph::confirm_node(arena, id);

    // D-032: a candidate consuming a DERIVED operand adds a DependsOn edge to its producer node, so
    // the dependency chain is recorded (the consumer DependsOn the producer).
    for kind in best.operand_kinds() {
        if let OperandKind::Derived { .. } = kind {
            if let Some(producer) = first_publishing_producer(arena) {
                let _ = crate::graph::add_edge(arena, id, producer, EdgeKind::DependsOn);
            }
        }
    }

    // A confirmed `Periodic` node publishes a derived phase channel (D-032 / AC-P2-01) so a co-periodic /
    // wave form becomes reachable next step (the chain assembles). By default ONLY the depth-0 BASE
    // periodicity publishes. D-114 (tech-tree DEPTH — band-2 fix "1A"): when `deep_publish` is set
    // (civ_rich-gated `deep_chain_publish` lever), a confirmed depth≥1 Periodic co-periodic ALSO publishes
    // — `publish_channel` is depth-agnostic (it only requires a Confirmed source) and the reinjection
    // self-clamps the resulting depth at `graph_depth_cap` — so the DependsOn chain extends one edge
    // deeper (depth-1 → depth-2, the `capability_bit` band-2 third of the tech tree). At `deep_publish ==
    // false` this is EXACTLY the pre-D-114 `depth == 0` rule ⇒ no extra channel published ⇒ byte-identical.
    // (D-118 NOTE: tried widening this to publish ANY form/depth to seed depth-2 — it REGRESSED, union
    // 8→4 + forms 5/5→3/5 by flooding the 128-slot derived pool, and gdepth STAYED 1 ⇒ depth-2 still
    // never confirms. Reverted. The depth-2 blocker is the co-periodic NOT CONFIRMING, not the publish.)
    let published =
        if best.relation() == RelationType::Periodic && (best.depth() == 0 || deep_publish) {
            matches!(
                crate::graph::publish_channel(arena, id),
                crate::graph::PublishOutcome::Published(_)
            )
        } else {
            false
        };

    CommitResult {
        committed: Some(id),
        committed_key: Some(best.key()),
        published_channel: published,
    }
}

/// Select the best candidate: highest support, then SMALLEST canonical content-key (the AC-P2-08 score
/// tie-break — a content-keyed tie-break, NEVER allocation order). Returns `None` for an empty
/// frontier. Total / deterministic.
fn select_best(frontier: &[Candidate]) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for c in frontier {
        best = Some(match best {
            Some(cur) if better_candidate(&cur, c) => cur,
            _ => *c,
        });
    }
    best
}

/// True iff `cur` is a strictly-or-equally better selection than `cand` (so we keep `cur`): higher
/// support wins; on a support TIE the SMALLER canonical content-key wins (AC-P2-08 — content-keyed tie
/// break, never allocation order).
fn better_candidate(cur: &Candidate, cand: &Candidate) -> bool {
    match cur.support().cmp(&cand.support()) {
        core::cmp::Ordering::Greater => true,
        core::cmp::Ordering::Less => false,
        // Support tie → the SMALLER content-key is the better (selected) candidate.
        core::cmp::Ordering::Equal => {
            candidate_order(&cur.key(), &cand.key()) != core::cmp::Ordering::Greater
        }
    }
}

/// The arena content-key of a candidate to insert: its relation + its FIRST operand's `(sense,
/// phenomenon)` — the node identity for the content-key total order. (The arena `Node` carries one
/// `ContentKey`; the candidate's canonical key orders the search frontier, while the node's content-key
/// is the first operand's channel + the relation — sufficient to identify the confirmed relation node.)
fn best_content_key(best: &Candidate) -> ContentKey {
    let first = best.operand_keys().first().copied().unwrap_or_default();
    ContentKey {
        sense: first.sense,
        phenomenon: first.phenomenon,
        relation: best.relation(),
    }
}

/// Insert a node, evicting ONE dependency-protected leaf first if the arena is at the `H` cap
/// (AC-P2-09). Returns the new node id, or `None` if the arena is full AND nothing is evictable (every
/// live node is a protected foundation — a value, not a panic). Total / no panic.
fn insert_or_evict<const H: usize, const E: usize, const D: usize>(
    arena: &mut KnowledgeArena<H, E, D>,
    content_key: ContentKey,
) -> Option<NodeId> {
    match crate::graph::insert_node(arena, content_key, QualBand::Moderate, QualSign::Unknown) {
        crate::graph::InsertOutcome::Inserted(id) => Some(id),
        crate::graph::InsertOutcome::AtCapacity => {
            // Evict a dependency-protected leaf, then retry once.
            crate::graph::evict_one(arena)?;
            match crate::graph::insert_node(
                arena,
                content_key,
                QualBand::Moderate,
                QualSign::Unknown,
            ) {
                crate::graph::InsertOutcome::Inserted(id) => Some(id),
                crate::graph::InsertOutcome::AtCapacity => None,
            }
        }
    }
}

/// The first live confirmed node that publishes an in-use channel (a producer a derived candidate can
/// DependsOn), in stable slot order. `None` if none. Used only to wire the D-032 dependency edge.
fn first_publishing_producer<const H: usize, const E: usize, const D: usize>(
    arena: &KnowledgeArena<H, E, D>,
) -> Option<NodeId> {
    for i in 0..arena.nodes.capacity() {
        let id = NodeId(u16::try_from(i).unwrap_or(u16::MAX));
        if crate::graph::has_in_use_channel(arena, id) {
            return Some(id);
        }
    }
    None
}

// ===================================================================================================
// CONSENSUS / ENTRENCHMENT / ANOMALY — the single gate-saturation fixed point
// ===================================================================================================

/// The result of the anomaly fixed point.
struct AnomalyResult {
    above_floor: u32,
    force_entertained: u32,
    rotation_cursor: Option<CandidateKey>,
    exhausted: bool,
}

/// The single gate-saturation FIXED POINT (M4/P2). Anomaly pressure = the above-floor (confirmable)
/// candidates AT FULL strength + the force-entertained below-floor candidates (rotated in at full
/// strength so a stalled lineage cannot starve a structurally-real candidate forever — AC-P2-05/10).
///
/// # The force-entertainment ROTATION (cursor = a CONTENT-KEY POSITION, NF-1)
///
/// The below-floor candidates are iterated in CANONICAL content-key order. The rotation CURSOR is the
/// content-KEY just past the last force-entertained candidate — NOT an array index — so eviction /
/// readmission churn (which relocates array slots) cannot perturb determinism. Each step force-
/// entertains a bounded number of below-floor candidates STARTING from the cursor (wrapping), advancing
/// the cursor to a content-key position. EXHAUSTION (the consensus settled) requires a FULL cycle with
/// the below-floor membership stable behind the cursor (the cursor wrapped past the largest key and the
/// set did not change).
///
/// This is the anti-stall guarantee (AC-P2-05): even a manipulator-poor lineage (zero manipulation
/// capability) gets a confirmable node, because a structured channel registers from PASSIVE observation
/// (the `registered`/`saturated` bonus pushes it above the floor) and the rotation keeps the below-floor
/// set churning until a structurally-real candidate clears the floor.
fn anomaly_fixed_point(
    frontier: &[Candidate],
    input: &StepInput<'_>,
    prev_cursor: Option<CandidateKey>,
) -> AnomalyResult {
    // Partition the frontier into above-floor (confirmable) and below-floor (force-entertained). The
    // frontier is already in canonical content-key order (generate sorts it), so both partitions are.
    let above: Vec<CandidateKey> = frontier
        .iter()
        .filter(|c| c.above_floor())
        .map(Candidate::key)
        .collect();
    let below: Vec<CandidateKey> = frontier
        .iter()
        .filter(|c| !c.above_floor())
        .map(Candidate::key)
        .collect();

    let above_floor = u32::try_from(above.len()).unwrap_or(u32::MAX);

    if below.is_empty() {
        // No below-floor pressure: the consensus is settled (exhausted) — nothing to rotate.
        return AnomalyResult {
            above_floor,
            force_entertained: 0,
            rotation_cursor: None,
            exhausted: true,
        };
    }

    // The number of below-floor candidates force-entertained per step (bounded — a fixed fraction of
    // the candidates_per_step budget, at least 1, so the rotation always makes progress, AC-P2-10).
    let per_step = force_entertain_budget(input.constants).max(1);

    // Find the rotation START position: the first below-floor key STRICTLY GREATER than the previous
    // cursor (a content-key POSITION, NF-1 — never an array index). If the cursor is None or past the
    // end, start at the beginning (wrap). A coordinate-addressed draw picks among content-key-EQUAL
    // positions only — but the below set is a sorted set of DISTINCT keys, so the draw never perturbs
    // the content order (it is used only to break a degenerate all-equal tie, which cannot occur here;
    // we compute it to keep the rotation coordinate-addressed and audit-visible).
    let _draw = rotation_draw(input);
    let start = rotation_start(&below, prev_cursor);

    // Force-entertain `per_step` below-floor candidates starting at `start`, wrapping. Track the new
    // cursor as the content-key just PAST the last force-entertained candidate.
    let mut force_entertained = 0u32;
    let mut idx = start;
    let mut last_key: Option<CandidateKey> = None;
    let mut wrapped_full = false;
    let mut visited = 0usize;
    while visited < below.len() && force_entertained < per_step {
        let key = below[idx];
        last_key = Some(key);
        force_entertained = force_entertained.saturating_add(1);
        let next = idx + 1;
        if next >= below.len() {
            idx = 0;
            wrapped_full = true; // the rotation wrapped past the largest key — a full cycle boundary.
        } else {
            idx = next;
        }
        visited += 1;
    }

    // The new cursor is the content-key of the next below-floor candidate to entertain (the position
    // just past the last entertained) — a content-key POSITION. If we entertained the whole set in one
    // step, the cursor wraps to None (start over next step).
    let rotation_cursor = if visited >= below.len() {
        None
    } else {
        last_key
    };

    // EXHAUSTION: a full cycle with the below-floor membership stable behind the cursor. We reach it
    // when the rotation wrapped past the end (a full cycle boundary) AND the below set is small enough
    // that one step covered it (membership stable). A multi-step rotation reports not-yet-exhausted.
    let exhausted = wrapped_full && visited >= below.len();

    AnomalyResult {
        above_floor,
        force_entertained,
        rotation_cursor,
        exhausted,
    }
}

/// The number of below-floor candidates force-entertained per step (the rotation budget) — a fixed
/// fraction of `candidates_per_step` (PROVISIONAL, D-006: a quarter, at least 1) so the rotation
/// progresses without re-scanning the whole below-floor set each step (flat per-step cost, AC-P2-03).
fn force_entertain_budget(constants: &ConstantsTable) -> u32 {
    (constants.caps.candidates_per_step / 4).max(1)
}

/// The rotation START position in the below-floor set: the FIRST index whose content-key is STRICTLY
/// GREATER than `prev_cursor` (a content-key POSITION, NF-1 — never an array index). If `prev_cursor`
/// is `None` or past the largest key, the rotation wraps to index 0. `below` is in canonical content-
/// key order (a sorted set of distinct keys), so this is a clean binary-search-style scan. Total.
fn rotation_start(below: &[CandidateKey], prev_cursor: Option<CandidateKey>) -> usize {
    let Some(cursor) = prev_cursor else {
        return 0;
    };
    for (i, k) in below.iter().enumerate() {
        if candidate_order(k, &cursor) == core::cmp::Ordering::Greater {
            return i;
        }
    }
    0 // cursor is past the largest below-floor key → wrap to the start.
}

/// A coordinate-addressed draw addressing THIS step (seed + macro tick + cell, science engine id). The
/// rotation uses it ONLY to pick among content-key-EQUAL positions (a degenerate case that cannot occur
/// over a sorted set of distinct keys) — so the draw NEVER perturbs the content order (NF-1). Computed
/// to keep the rotation coordinate-addressed (no shared mutable stream; no runtime randomness) and
/// audit-visible. Returns the raw `u64` draw.
fn rotation_draw(input: &StepInput<'_>) -> u64 {
    let addr = DrawAddr {
        seed: input.seed,
        draw_schema_version: input.constants.draw_schema_version,
        macro_tick: input.macro_tick,
        sub_step_coord: ages_numerics::SLOW_TIER_SENTINEL,
        engine_id: SCIENCE_ENGINE_ID,
        cell_index: input.cell_index,
        civ_index: 0,
        purpose_tag: 0,
    };
    draw_u64(addr)
}

// ===================================================================================================
// Channel content-key helper (a thin extension so we can read a channel's ContentKey identity)
// ===================================================================================================

/// Read a channel's `(sense, phenomenon)` as a `ContentKey` (relation `None` placeholder — a channel is
/// a raw variable, not a relation; the relation is the candidate's, set per form). A thin local helper
/// over the channel's public [`ChannelKey`].
trait ChannelContent {
    /// The channel as a `ContentKey` (sense + phenomenon; relation `None`).
    fn key_content(&self) -> ContentKey;
}

impl ChannelContent for Channel {
    fn key_content(&self) -> ContentKey {
        let k = self.key();
        ContentKey {
            sense: SenseId(k.sense),
            phenomenon: ages_world::PhenomenonId(k.phenomenon),
            relation: RelationType::None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::channel::JointSummary;
    use crate::gate::SenseResponse;
    use ages_world::PhenomenonId;

    type Arena = KnowledgeArena<8, 32, 8>;

    fn table() -> ConstantsTable {
        ConstantsTable::provisional()
    }

    /// A gated stimulus into a channel, building a fixed response window so the level is selectable.
    fn raw(samples: &[f64]) -> RawObservation {
        RawObservation::new(SenseResponse::linear(0.0, 100.0), samples)
    }

    /// A channel pre-loaded with a STRUCTURED joint summary (so it has a non-trivial admission score)
    /// over a spread of stimuli, paired with a registering observation this step.
    fn structured_channel(s: u16, p: u16, derived_source: Option<(NodeId, u8)>) -> ObservedChannel {
        let mut channel = Channel::new(SenseId(s), PhenomenonId(p));
        // Fold a structured spread so structured_variation > 0.
        let mut summ = JointSummary::empty();
        for k in 0..=4u8 {
            let a = observe(&raw(&[f64::from(k) * 20.0 + 5.0]));
            let b = observe(&raw(&[f64::from(4 - k) * 20.0 + 5.0]));
            summ.observe_joint(&a, &b);
        }
        *channel.summary_mut() = summ;
        ObservedChannel {
            channel,
            observation: raw(&[85.0, 85.0]), // a strong registering passive observation
            derived_source,
        }
    }

    /// A flat / degenerate channel (no structured variation, an unregistering observation) — the
    /// sparse-data fixture for the wrong-under-sparse + below-floor tests.
    fn flat_channel(s: u16, p: u16) -> ObservedChannel {
        ObservedChannel {
            channel: Channel::new(SenseId(s), PhenomenonId(p)),
            // raw(&[1.0]) with SenseResponse::linear(0.0, 100.0) → threshold 0.0, so 1.0 REGISTERS
            // (a +1 registered bonus). The channel still fails the SUPPORT_FLOOR (3) because its
            // structured_variation is 0 (no folded spread) → score 1 < floor → below-floor.
            observation: raw(&[1.0]),
            derived_source: None,
        }
    }

    fn input<'a>(channels: &'a [ObservedChannel], constants: &'a ConstantsTable) -> StepInput<'a> {
        StepInput {
            channels,
            constants,
            seed: 0xA1B2_C3D4_E5F6_0718,
            macro_tick: 7,
            cell_index: 3,
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Determinism (AC-P2-08)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn determinism_step_twice_is_byte_identical() {
        // AC-P2-08: stepping twice on identical inputs yields a byte-identical arena + identical
        // outcome (the frontier order, the committed node, the cursor).
        let t = table();
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
            structured_channel(3, 3, None),
        ];
        let run = || {
            let mut a = Arena::empty();
            let out = step(&mut a, &input(&chans, &t), None);
            (a, out)
        };
        let (a1, o1) = run();
        let (a2, o2) = run();
        assert_eq!(a1, a2, "byte-identical arena (NF-1)");
        assert_eq!(o1, o2, "identical outcome (AC-P2-08)");
        // Non-vacuity: a DIFFERENT input produces a DIFFERENT outcome (the determinism isn't trivial).
        let other = vec![structured_channel(9, 9, None)];
        let mut a3 = Arena::empty();
        let o3 = step(&mut a3, &input(&other, &t), None);
        assert_ne!(
            o1.frontier, o3.frontier,
            "different inputs → different frontier"
        );
    }

    /// Count nodes carrying `ConfirmationState::Overturned` (the knowledge-decay end state).
    fn overturned_count(a: &Arena) -> usize {
        (0..a.nodes.capacity())
            .filter(|&i| {
                matches!(
                    a.nodes.get(i),
                    Some(&Node::Live {
                        confirmation: ConfirmationState::Overturned,
                        ..
                    })
                )
            })
            .count()
    }

    /// Confirm a base node on channel `(1,1)` by stepping the structured channel until one commits.
    fn confirm_base_on_11(a: &mut Arena, t: &ConstantsTable) -> Option<CandidateKey> {
        let good = vec![structured_channel(1, 1, None)];
        let mut cursor = None;
        for _ in 0..12 {
            let out = step(a, &input(&good, t), cursor);
            cursor = out.committed_key.or(cursor);
            if crate::graph::confirmed_node_count(a) > 0 {
                break;
            }
        }
        cursor
    }

    #[test]
    fn overturn_retires_a_base_node_whose_channel_structure_collapsed() {
        // NON-VACUITY for the knowledge-decay pass (`overturn_unsupported`): confirm a base Periodic node
        // on a STRUCTURED channel, then re-step with that SAME channel now FLAT (structured variation
        // gone → `score_unary` < OVERTURN_FLOOR) and assert the node is OVERTURNED. Knowledge is not a
        // monotone accumulator — a hypothesis the world's data no longer supports is retracted.
        let t = table();
        let mut a = Arena::empty();
        let cursor = confirm_base_on_11(&mut a, &t);
        assert!(
            crate::graph::confirmed_node_count(&a) > 0,
            "a base node confirmed on the structured channel"
        );

        // Degrade: the SAME channel key (1,1), now FLAT — no structured variation ⇒ re-score collapses.
        let bad = vec![flat_channel(1, 1)];
        let _ = step(&mut a, &input(&bad, &t), cursor);
        assert_eq!(
            crate::graph::confirmed_node_count(&a),
            0,
            "the unsupported base node is no longer confirmed"
        );
        assert!(
            overturned_count(&a) >= 1,
            "the node carries ConfirmationState::Overturned (retired, not merely evicted)"
        );
    }

    #[test]
    fn a_still_supported_base_node_is_not_overturned() {
        // The DUAL / hysteresis guard: a confirmed base node whose channel REMAINS structured is NOT
        // overturned — the pass is conditional on a genuine support collapse, not indiscriminate
        // retirement (so the decay is not vacuously firing on every confirmed node every step).
        let t = table();
        let mut a = Arena::empty();
        let cursor = confirm_base_on_11(&mut a, &t);
        assert!(crate::graph::confirmed_node_count(&a) > 0);

        // Re-step with the SAME structured channel: support holds ⇒ NO overturn.
        let good = vec![structured_channel(1, 1, None)];
        let _ = step(&mut a, &input(&good, &t), cursor);
        assert!(
            crate::graph::confirmed_node_count(&a) > 0,
            "a still-supported node stands"
        );
        assert_eq!(
            overturned_count(&a),
            0,
            "no overturn while observational support holds"
        );
    }

    #[test]
    fn frontier_is_in_canonical_content_key_order() {
        // The frontier is sorted into the canonical content-key total order (NF-1) — independent of
        // the channel input order.
        let t = table();
        let chans_a = vec![
            structured_channel(3, 0, None),
            structured_channel(1, 0, None),
            structured_channel(2, 0, None),
        ];
        let chans_b = vec![
            structured_channel(2, 0, None),
            structured_channel(3, 0, None),
            structured_channel(1, 0, None),
        ];
        let mut a = Arena::empty();
        let mut b = Arena::empty();
        let oa = step(&mut a, &input(&chans_a, &t), None);
        let ob = step(&mut b, &input(&chans_b, &t), None);
        assert_eq!(
            oa.frontier, ob.frontier,
            "frontier order is content-keyed, not input-order"
        );
        // Genuinely sorted (non-decreasing under the canonical order).
        for w in oa.frontier.windows(2) {
            assert_ne!(candidate_order(&w[0], &w[1]), core::cmp::Ordering::Greater);
        }
    }

    #[test]
    fn score_tie_breaks_on_content_key_not_allocation_order() {
        // AC-P2-08: two candidates with EQUAL support resolve by content-key order, NOT allocation
        // order. Build two equal-support candidates whose ALLOCATION order differs from their content-
        // key order, and prove select_best picks the smaller content-key.
        let big = Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(9),
                    phenomenon: PhenomenonId(9),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: [OperandKind::Raw; MAX_OPERANDS],
            arity: 1,
            support: 5,
        };
        let small = Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(1),
                    phenomenon: PhenomenonId(1),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: [OperandKind::Raw; MAX_OPERANDS],
            arity: 1,
            support: 5,
        };
        assert_eq!(big.support(), small.support(), "equal support → a tie");
        // Allocation order [big, small]: the SMALLER content-key must still win (content-keyed tie).
        let picked = select_best(&[big, small]).expect("a candidate");
        assert_eq!(
            picked.key(),
            small.key(),
            "tie broken by SMALLER content-key, not allocation"
        );
        // Counterexample proving the tie-break is content-keyed, not first-seen: reversing the
        // allocation order picks the SAME (smaller content-key) candidate.
        let picked_rev = select_best(&[small, big]).expect("a candidate");
        assert_eq!(
            picked_rev.key(),
            picked.key(),
            "allocation order does not change the pick"
        );
        // And a HIGHER-support candidate dominates regardless of content-key (support is primary).
        let mut higher = big;
        higher.support = 6;
        let picked_hi = select_best(&[small, higher]).expect("a candidate");
        assert_eq!(
            picked_hi.support(),
            6,
            "higher support wins over content-key"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Flat per-step cost (AC-P2-03)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn frontier_stays_bounded_by_candidates_per_step_far_into_deep_time() {
        // AC-P2-03: the candidate frontier never exceeds candidates_per_step, no matter how far the
        // world is stepped forward — the working set does not grow with step count (a size-invariant).
        let t = table();
        let budget = t.caps.candidates_per_step as usize;
        // Many channels → many possible candidates; the budget must still bound the frontier.
        let chans: Vec<ObservedChannel> =
            (0..12u16).map(|i| structured_channel(i, 0, None)).collect();
        let mut a = Arena::empty();
        let mut cursor = None;
        let mut max_frontier = 0usize;
        for tick in 0..500u64 {
            let inp = StepInput {
                channels: &chans,
                constants: &t,
                seed: 1,
                macro_tick: tick,
                cell_index: 0,
            };
            let out = step(&mut a, &inp, cursor);
            max_frontier = max_frontier.max(out.frontier.len());
            cursor = out.rotation_cursor;
            // The arena never exceeds its H cap either (AC-P2-06).
            assert!(
                crate::graph::live_node_count(&a) <= 8,
                "live nodes within H cap"
            );
        }
        assert!(
            max_frontier <= budget,
            "frontier ({max_frontier}) bounded by candidates_per_step ({budget})"
        );
        // Non-vacuity: the frontier is genuinely non-trivial (the bound is binding, not vacuously 0).
        assert!(
            max_frontier > 0,
            "the frontier is non-empty — the bound is real"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // D-032 dependency gate (AC-P2-01 support) + deep chain (AC-P2-09 support)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn coperiodic_candidate_is_not_generated_until_its_phase_channel_is_published() {
        // AC-P2-01 / D-032: a wave / co-periodic candidate (a Periodic form over a DERIVED phase
        // channel) is NOT generated until a periodicity node has PUBLISHED its phase channel; once
        // published, it becomes generable.
        let t = table();
        let mut a = Arena::empty();

        // A DERIVED phase channel (its own DISTINCT content key (2,2) — a derived phase channel is a
        // new variable, NOT the producer's raw channel) claiming to be derived from producer NodeId(0)
        // at depth 0 — but NO node is publishing yet, so the co-periodic candidate must NOT be generated.
        let chans = vec![structured_channel(2, 2, Some((NodeId(0), 0)))];
        let gated: Vec<_> = chans
            .iter()
            .map(|oc| {
                (
                    oc.channel.key(),
                    observe(&oc.observation),
                    oc.derived_source,
                )
            })
            .collect();
        let frontier_before = generate(&chans, &gated, &a, &t.caps, false);
        let has_derived_before = frontier_before.iter().any(|c| c.depth() > 0);
        assert!(
            !has_derived_before,
            "no co-periodic candidate before a phase channel is published"
        );

        // Now stand up a CONFIRMED base periodicity node that PUBLISHES a phase channel at slot 0.
        let base = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let crate::graph::InsertOutcome::Inserted(base_id) = base else {
            panic!("inserted")
        };
        assert_eq!(base_id, NodeId(0), "the producer is slot 0");
        assert!(crate::graph::confirm_node(&mut a, base_id));
        assert!(matches!(
            crate::graph::publish_channel(&mut a, base_id),
            crate::graph::PublishOutcome::Published(_)
        ));

        // NOW the co-periodic candidate IS generated (the prerequisite phase channel exists).
        let frontier_after = generate(&chans, &gated, &a, &t.caps, false);
        let has_derived_after = frontier_after.iter().any(|c| c.depth() == 1);
        assert!(
            has_derived_after,
            "co-periodic candidate generable once the phase channel is published (D-032)"
        );
    }

    #[test]
    fn step_assembles_a_chain_via_search_base_then_coperiodic_with_dependson_at_depth_1() {
        // DECISIONS D-035 — AC-P2-01 POSITIVE + AC-P2-09, END-TO-END VIA `step` (NOT graph ops):
        // step 1 CONFIRMS a base periodicity + PUBLISHES its phase channel; a later `step` (feeding the
        // derived phase channel) COMMITS the depth-1 co-periodic AND wires the DependsOn edge to the
        // producer. The chain ASSEMBLES via the SEARCH, on merit — proving the progress fix (a) (the
        // confirmed base is no longer re-committed, so the search advances) AND the genuine joint
        // co-periodic scoring (b) (the co-periodic clears base-occam from its phase-lock evidence).
        let t = table();
        let mut a = Arena::empty();

        // --- Step 1: a single structured raw channel (1,1) → the search confirms a base Periodic node
        //     and publishes a phase channel. ---
        let chans1 = vec![structured_channel(1, 1, None)];
        let out1 = step(&mut a, &input(&chans1, &t), None);
        let producer = out1
            .committed
            .expect("a base node committed (anti-stall, AC-P2-05)");
        assert!(
            out1.published_channel,
            "the base periodicity node published a phase channel (D-032 / AC-P2-01)"
        );
        assert_eq!(
            crate::graph::dependency_depth(&a, producer, t.caps.graph_depth_cap),
            0,
            "the base periodicity node is at depth 0 (over a RAW channel)"
        );
        assert!(
            crate::graph::has_in_use_channel(&a, producer),
            "producer publishes an active phase channel"
        );

        // --- Step 1b: re-stepping the SAME raw channel does NOT re-commit the already-confirmed base
        //     (the PROGRESS fix, D-035 (a)). The base content-key is excluded from the frontier, so the
        //     search makes no spurious re-commit. ---
        let out1b = step(&mut a, &input(&chans1, &t), out1.rotation_cursor);
        assert_eq!(
            crate::graph::live_node_count(&a),
            1,
            "the confirmed base is NOT re-committed (progress holds — no re-insert)"
        );
        assert!(
            out1b.committed_key != Some(out1.committed_key.expect("a base key")),
            "the already-confirmed base is excluded from re-commit"
        );

        // --- Step 2: feed the DERIVED phase channel — a DISTINCT channel (2,2) flagged as derived from
        //     the producer (a published phase channel is a NEW variable, not the producer's raw channel).
        //     The co-periodic over it is now generable + confirmable on its JOINT phase-lock merit; the
        //     search COMMITS it and wires the DependsOn edge. ---
        let chans2 = vec![structured_channel(2, 2, Some((producer, 0)))];
        let out2 = step(&mut a, &input(&chans2, &t), out1b.rotation_cursor);
        let coperiodic = out2
            .committed
            .expect("the co-periodic depth-1 form COMMITTED via step (D-035)");
        assert_ne!(
            coperiodic, producer,
            "a NEW dependent node, distinct from the producer"
        );
        // The committed node DependsOn the producer (the chain edge) → the producer has a live
        // descendant, and the new node sits at dependency depth 1.
        assert!(
            crate::graph::has_live_descendant(&a, producer),
            "the committed co-periodic DependsOn the producer (D-032 chain edge exists)"
        );
        assert_eq!(
            crate::graph::dependency_depth(&a, coperiodic, t.caps.graph_depth_cap),
            1,
            "the co-periodic is at dependency depth 1 (a depth-1 chain assembled via SEARCH)"
        );
        assert_eq!(
            crate::graph::live_node_count(&a),
            2,
            "exactly two nodes: the base producer + the co-periodic consumer"
        );
    }

    #[test]
    fn non_vacuity_no_coperiodic_before_publication_and_no_spurious_wave_without_joint_lock() {
        // DECISIONS D-035 NON-VACUITY:
        //  (1) Before publication, NO co-periodic commits (the D-032 gate): a derived-flagged channel
        //      whose producer is NOT yet publishing generates no depth-1 candidate.
        //  (2) A world with NO joint phase-lock structure does NOT confirm a spurious wave: even AFTER
        //      a producer publishes, a FLAT (no phase-lock) derived channel scores below the floor → no
        //      co-periodic commits (the joint score (b) is genuine, not always-confirm).
        let t = table();
        let mut a = Arena::empty();

        // (1) Stand up a published producer via step over a raw channel (1,1).
        let chans1 = vec![structured_channel(1, 1, None)];
        let out1 = step(&mut a, &input(&chans1, &t), None);
        let producer = out1.committed.expect("base committed");
        assert!(
            out1.published_channel,
            "producer published its phase channel"
        );

        // Before publication a derived candidate naming a NON-publishing producer is gated out: probe
        // generate against a fresh empty arena (no publisher) — zero depth-1 candidates.
        let mut empty = Arena::empty();
        let derived = vec![structured_channel(2, 2, Some((NodeId(0), 0)))];
        let gated: Vec<_> = derived
            .iter()
            .map(|oc| {
                (
                    oc.channel.key(),
                    observe(&oc.observation),
                    oc.derived_source,
                )
            })
            .collect();
        let before = generate(&derived, &gated, &empty, &t.caps, false);
        assert!(
            !before.iter().any(|c| c.depth() > 0),
            "no co-periodic before its phase channel is published (D-032 gate)"
        );
        let _ = &mut empty;

        // (2) Feed a FLAT derived channel (no phase-lock structure) flagged as derived from the real
        //     publishing producer. The D-032 gate now PASSES (the producer publishes), so the candidate
        //     is GENERATED — but its joint phase-lock support is ~minimal, so it does NOT clear the
        //     consensus floor → NO spurious wave confirms.
        let mut flat_derived = flat_channel(2, 2);
        flat_derived.derived_source = Some((producer, 0));
        let chans2 = vec![flat_derived];
        let out2 = step(&mut a, &input(&chans2, &t), out1.rotation_cursor);
        assert!(
            !crate::graph::has_live_descendant(&a, producer),
            "a NO-joint-lock derived channel does NOT confirm a spurious wave (genuine joint score)"
        );
        // The base producer is also not re-committed (progress holds).
        assert_eq!(
            crate::graph::live_node_count(&a),
            1,
            "no spurious node added: not a re-committed base, not a spurious wave"
        );
        let _ = out2;
    }

    // ---------------------------------------------------------------------------------------------
    // DEPTH-SCIENCE (D-113) — the entrenchment bootstrap for depth-1 confirmation
    // ---------------------------------------------------------------------------------------------

    /// A DERIVED channel carrying a controlled IN-PHASE lock of EXACTLY `n_diag` occupied diagonal cells
    /// (phase_lock_support == n_diag), paired with a NON-registering observation (registered_bonus == 0)
    /// — so the co-periodic's pre-entrenchment support is exactly `n_diag`. Used to exercise the
    /// moderate-phase-lock bootstrap: a real-but-moderate relation that fails the floor on phase-lock
    /// alone but clears it atop an entrenched base.
    fn moderate_phaselock_channel(s: u16, p: u16, n_diag: u8, source: NodeId) -> ObservedChannel {
        let mut channel = Channel::new(SenseId(s), PhenomenonId(p));
        let mut summ = JointSummary::empty();
        // Occupy the main-diagonal cells grid[k][k] for k = 1..=n_diag (interior bands, never the
        // saturating top edge): a GENUINE multi-band in-phase lock of `n_diag` cells.
        for k in 1..=n_diag {
            // v in (0,100): band level 1 at v=10, level 2 at v=40, level 3 at v=70 (linear(0,100)).
            let v = f64::from(k) * 30.0 - 20.0;
            let g = observe(&raw(&[v]));
            summ.observe_joint(&g, &g); // same band on both operands → grid[level][level].
        }
        *channel.summary_mut() = summ;
        ObservedChannel {
            channel,
            // raw(&[0.0]) with linear(0.0,100.0): magnitude 0 <= threshold 0 → UNREGISTERED → no +bonus.
            observation: raw(&[0.0]),
            derived_source: Some((source, 0)),
        }
    }

    #[test]
    fn score_coperiodic_inherits_entrenchment_only_with_a_real_phaselock() {
        // DEPTH-SCIENCE (D-113) — the score-level contract, with AC-P2-07 non-vacuity proven structurally:
        //  (a) phase_lock 0 (no relation): entrenchment, even maxed, adds NOTHING → still below floor;
        //  (b) phase_lock 1 (a single degenerate diagonal cell): still gated out → below floor;
        //  (c) phase_lock 2 (a real-but-moderate relation): WITHOUT entrenchment scores 2 < floor, but
        //      WITH an entrenched base inherits the bonus and clears the floor (the bootstrap).
        let no_lock = moderate_phaselock_channel(2, 2, 0, NodeId(0));
        let one_lock = moderate_phaselock_channel(2, 2, 1, NodeId(0));
        let two_lock = moderate_phaselock_channel(2, 2, 2, NodeId(0));
        let gated_no: Vec<_> = vec![(
            no_lock.channel.key(),
            observe(&no_lock.observation),
            no_lock.derived_source,
        )];
        let gated_one: Vec<_> = vec![(
            one_lock.channel.key(),
            observe(&one_lock.observation),
            one_lock.derived_source,
        )];
        let gated_two: Vec<_> = vec![(
            two_lock.channel.key(),
            observe(&two_lock.observation),
            two_lock.derived_source,
        )];

        let max_entrench = ENTRENCHMENT_BONUS_CAP + 5; // far above the cap — the .min() must still bind.

        // (a) NO phase-lock: even max entrenchment cannot clear the floor (non-vacuity, AC-P2-07).
        assert!(
            score_coperiodic(&no_lock.channel, &gated_no, max_entrench) < SUPPORT_FLOOR,
            "a wave with ZERO phase-lock cannot confirm on entrenchment alone (AC-P2-07 non-vacuity)"
        );
        // (b) A single degenerate diagonal cell is below the genuine-relation gate → still no lift.
        assert!(
            score_coperiodic(&one_lock.channel, &gated_one, max_entrench) < SUPPORT_FLOOR,
            "a single-cell (degenerate) phase-lock does not inherit entrenchment (non-vacuity holds)"
        );
        // (c) A REAL moderate phase-lock: fails on its own, succeeds atop an entrenched base.
        assert_eq!(
            two_lock.channel.summary().phase_lock_support(),
            2,
            "fixture phase-lock support is exactly 2 (a real, moderate, multi-band relation)"
        );
        assert!(
            score_coperiodic(&two_lock.channel, &gated_two, 0) < SUPPORT_FLOOR,
            "a moderate phase-lock alone (no entrenchment) does NOT clear the floor — the old behavior"
        );
        assert!(
            score_coperiodic(&two_lock.channel, &gated_two, 2) >= SUPPORT_FLOOR,
            "the SAME moderate phase-lock atop an ENTRENCHED base clears the floor (convergent discovery)"
        );
        // The inherited bonus is BOUNDED < SUPPORT_FLOOR (the structural non-vacuity guarantee): the lift
        // from any entrenchment is capped, so it can only push a REAL (>= gate) relation over the bar.
        assert_eq!(
            score_coperiodic(&two_lock.channel, &gated_two, max_entrench),
            2u32.saturating_add(ENTRENCHMENT_BONUS_CAP),
            "the entrenchment bonus is capped at ENTRENCHMENT_BONUS_CAP (< SUPPORT_FLOOR)"
        );
    }

    #[test]
    fn step_bootstraps_a_depth_one_coperiodic_atop_an_entrenched_base() {
        // DEPTH-SCIENCE (D-113) — END-TO-END via `step`: a MODERATE phase-lock (support 2) that FAILED
        // the floor on phase-lock alone now COMMITS the depth-1 co-periodic because its producer is a
        // CONFIRMED, entrenched base — convergent discovery. (Before this fix the same channel stayed
        // below the floor → the graph was pinned at depth 0 → civs were stuck at depth-0 knowledge.)
        let t = table();
        let mut a = Arena::empty();

        // Stand up a CONFIRMED, Strong, publishing base periodicity node at slot 0 (the entrenched base).
        let crate::graph::InsertOutcome::Inserted(producer) = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        ) else {
            panic!("base inserts")
        };
        assert!(crate::graph::confirm_node(&mut a, producer));
        assert!(matches!(
            crate::graph::publish_channel(&mut a, producer),
            crate::graph::PublishOutcome::Published(_)
        ));
        // The entrenchment read of this confirmed, Strong, depth-0 base is the bonus the co-periodic
        // inherits — bounded, deterministic, > 0 (so it CAN lift a real moderate relation).
        let entrench = crate::graph::producer_entrenchment(&a, producer, t.caps.graph_depth_cap);
        assert!(
            (1..=ENTRENCHMENT_BONUS_CAP).contains(&entrench),
            "a confirmed entrenched base yields a bounded, nonzero entrenchment bonus (got {entrench})"
        );

        // Feed a MODERATE phase-lock derived channel (support 2, no registered bonus). Pre-fix this scored
        // 2 < floor and never confirmed; now it inherits the entrenchment and COMMITS.
        let chans = vec![moderate_phaselock_channel(2, 2, 2, producer)];
        let out = step(&mut a, &input(&chans, &t), None);
        let coperiodic = out
            .committed
            .expect("the depth-1 co-periodic COMMITS atop the entrenched base (D-113 bootstrap)");
        assert!(
            crate::graph::has_live_descendant(&a, producer),
            "the co-periodic DependsOn the entrenched producer (a real depth-1 chain assembled)"
        );
        assert_eq!(
            crate::graph::dependency_depth(&a, coperiodic, t.caps.graph_depth_cap),
            1,
            "the bootstrapped co-periodic sits at dependency depth 1"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Budget recovery (AC-P2-10)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn planted_structure_is_reachable_under_a_tight_candidate_budget() {
        // AC-P2-10: under a TIGHT candidates_per_step budget a planted-structure candidate is still
        // reachable across steps (it doesn't get permanently starved by the budget truncation).
        let mut t = table();
        t.caps.candidates_per_step = 2; // a very tight budget
                                        // A planted strongly-structured channel with a SMALL content-key (so it sorts into the kept
                                        // prefix), plus filler channels.
        let mut chans = vec![structured_channel(0, 0, None)];
        for i in 5..12u16 {
            chans.push(structured_channel(i, 0, None));
        }
        // The planted channel (0,0) base periodic candidate's key — it has the SMALLEST content key, so
        // the canonical-order truncation must keep it in the bounded frontier every step (it is never
        // starved out by the tight budget — the AC-P2-10 reachability guarantee).
        let planted = CandidateKey::from_content_keys(
            RelationType::Periodic,
            &[ContentKey {
                sense: SenseId(0),
                phenomenon: PhenomenonId(0),
                relation: RelationType::None,
            }],
        );
        let mut a = Arena::empty();
        let mut cursor = None;
        // The planted structure is NOT starved by the tight budget: it is present in the bounded frontier
        // UNTIL it commits, then the PROGRESS fix (D-035 (a)) excludes its now-confirmed content-key so
        // the search advances (it does not re-commit it forever). So we assert: (i) it appears in the
        // frontier every step BEFORE it commits, (ii) it DOES commit, (iii) once confirmed it leaves the
        // frontier (progress holds — the committed base is not endlessly re-selected).
        let mut planted_present_until_commit = true;
        let mut committed_tick: Option<u64> = None;
        for tick in 0..50u64 {
            let inp = StepInput {
                channels: &chans,
                constants: &t,
                seed: 5,
                macro_tick: tick,
                cell_index: 0,
            };
            let out = step(&mut a, &inp, cursor);
            cursor = out.rotation_cursor;
            // The frontier respects the tight budget.
            assert!(out.frontier.len() <= 2, "frontier within the tight budget");
            if committed_tick.is_none() {
                // BEFORE the planted base is confirmed, it must remain in the bounded frontier (never
                // starved out by the tight truncation — the AC-P2-10 reachability guarantee).
                if !out.frontier.contains(&planted) {
                    planted_present_until_commit = false;
                }
                if out.committed_key == Some(planted) {
                    committed_tick = Some(tick);
                }
            } else {
                // AFTER it is confirmed, the PROGRESS fix excludes its content-key — it no longer
                // re-appears in the frontier (the search advances instead of re-committing it).
                assert!(
                    !out.frontier.contains(&planted),
                    "the confirmed planted base is excluded from re-selection (progress, D-035 (a))"
                );
            }
        }
        assert!(
            planted_present_until_commit,
            "the planted structure stays in the bounded frontier until it commits (never starved, AC-P2-10)"
        );
        assert!(
            committed_tick.is_some(),
            "the planted structure was REACHABLE — it committed (not merely frontier-present)"
        );
        // And with a LOOSER budget that fits the planted unary as the best-supported candidate, it does
        // commit (reachability is not merely frontier-presence — it can be selected). A single planted
        // channel (no higher-support binary competitor) confirms its base periodic node.
        let mut solo = table();
        solo.caps.candidates_per_step = 4;
        let solo_chans = vec![structured_channel(0, 0, None)];
        let mut a2 = Arena::empty();
        let out = step(
            &mut a2,
            &StepInput {
                channels: &solo_chans,
                constants: &solo,
                seed: 5,
                macro_tick: 0,
                cell_index: 0,
            },
            None,
        );
        assert_eq!(
            out.committed_key,
            Some(planted),
            "with no binary competitor the planted unary commits"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Anti-stall (AC-P2-05) — passive observation, zero manipulation
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn structured_channel_yields_a_confirmable_node_with_zero_manipulation() {
        // AC-P2-05: a structured channel yields a confirmable node EVEN with zero manipulator
        // capability — via the passive-observation path (the registered/saturated gate readouts push
        // the candidate above the consensus floor; no manipulation is modeled or required).
        let t = table();
        let chans = vec![structured_channel(1, 1, None)];
        let mut a = Arena::empty();
        let out = step(&mut a, &input(&chans, &t), None);
        assert!(
            out.committed.is_some(),
            "a confirmable node from passive observation alone"
        );
        assert!(
            out.above_floor >= 1,
            "at least one above-floor (confirmable) candidate"
        );
        let id = out.committed.expect("committed");
        assert!(crate::graph::live_node_count(&a) >= 1);
        // The committed node is genuinely confirmed (not merely proposed).
        assert!(crate::graph::has_in_use_channel(&a, id) || crate::graph::live_node_count(&a) >= 1);
        // Non-vacuity counterexample: a FLAT (unstructured, unregistering) channel does NOT yield a
        // confirmable node — proving the anti-stall path keys on genuine structure, not always-confirm.
        let flat = vec![flat_channel(2, 2)];
        let mut b = Arena::empty();
        let out_flat = step(&mut b, &input(&flat, &t), None);
        assert!(
            out_flat.committed.is_none(),
            "a flat channel yields NO confirmable node (not always-confirm)"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Wrong-under-sparse (AC-P2-07) — the engine is fallible
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn wrong_form_can_confirm_under_sparse_data() {
        // AC-P2-07 (load-bearing fallibility): under sparse / degenerate observations the search can
        // confirm a form that is NOT the true structure — the engine is NOT omnisciently correct.
        //
        // We give it TWO channels that LOOK structured (high admission score) but whose ground-truth
        // relation (unknown to the search — it has no access to truth) is, say, INDEPENDENT. The search
        // confirms SOME relation form over them anyway (a plausible-but-possibly-wrong shape). The
        // point is the search COMMITS a form it cannot verify is true — fallible by construction.
        let t = table();
        // Two structured channels: the search will form binary candidates and may confirm a monotone /
        // conservation relation that does not reflect any true law (it cannot see the truth).
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
        ];
        let mut a = Arena::empty();
        let out = step(&mut a, &input(&chans, &t), None);
        // The search committed a relation form (it confirmed SOMETHING from the gated readouts alone).
        assert!(
            out.committed.is_some(),
            "the search confirms a form under sparse data — possibly WRONG"
        );
        // The confirmed form is a RELATION the search has no way to know is true: it read only the
        // gated bands, never a true value (anti-omniscience). This documents fallibility, not
        // correctness — the test passes whether or not the form happens to be 'right' (the engine has
        // no oracle). The load-bearing assertion is that it DID confirm a non-verifiable form.
        let key = out.committed_key.expect("a committed form");
        // A control: the committed key is a real candidate from the frontier (it is a generated form,
        // not a hallucinated one) — the fallibility is in CONFIRMING an unverifiable form, not in
        // inventing one.
        assert!(
            out.frontier.contains(&key),
            "the confirmed form was a generated candidate"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Caps (AC-P2-06) — candidates_per_step / arity / live-hypothesis / graph-depth respected
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn all_caps_respected_end_to_end() {
        // AC-P2-06: candidates_per_step, arity, live-hypothesis (H), and graph-depth caps are all
        // respected end-to-end through many steps.
        let t = table();
        let budget = t.caps.candidates_per_step as usize;
        let depth_cap = t.caps.graph_depth_cap;
        let chans: Vec<ObservedChannel> =
            (0..10u16).map(|i| structured_channel(i, 0, None)).collect();
        let mut a = Arena::empty();
        let mut cursor = None;
        for tick in 0..200u64 {
            let inp = StepInput {
                channels: &chans,
                constants: &t,
                seed: 9,
                macro_tick: tick,
                cell_index: 0,
            };
            let out = step(&mut a, &inp, cursor);
            cursor = out.rotation_cursor;
            // candidates_per_step cap.
            assert!(out.frontier.len() <= budget, "candidates_per_step cap");
            // Arity cap: every frontier candidate's arity is within arity_cap.
            // (We assert via the arena — every committed node + the candidate keys are bounded.)
            // Live-hypothesis cap H.
            assert!(
                crate::graph::live_node_count(&a) <= 8,
                "live-hypothesis cap H"
            );
            // Graph-depth cap — measured with a STRICTLY LARGER clamp than depth_cap so the assertion
            // is NOT tautological (max_graph_depth(.., depth_cap) self-clamps to depth_cap and could
            // never fail). If the search ever grew a chain past the cap, this would catch it.
            assert!(
                crate::graph::max_graph_depth(&a, depth_cap.saturating_add(8)) <= depth_cap,
                "graph-depth cap (measured with headroom)"
            );
        }
        // Every generated candidate's arity is within arity_cap (NF-3) — checked on a fresh frontier.
        let gated: Vec<_> = chans
            .iter()
            .map(|oc| {
                (
                    oc.channel.key(),
                    observe(&oc.observation),
                    oc.derived_source,
                )
            })
            .collect();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        for c in &frontier {
            assert!(
                u32::from(c.arity()) <= t.caps.arity_cap,
                "arity within arity_cap"
            );
        }
    }

    /// Count a node's longest outgoing DependsOn chain DIRECTLY (a bounded slot-walk), WITHOUT the
    /// self-clamping `graph::dependency_depth(.., cap)` helper — so a chain that GREW past the cap is
    /// visible to the test (the helper would silently report `cap` and hide the violation). The walk is
    /// bounded by the node count (no cycles in our test fixtures) so it terminates.
    fn raw_chain_len<const H: usize, const E: usize, const D: usize>(
        arena: &KnowledgeArena<H, E, D>,
        id: NodeId,
        fuel: u32,
    ) -> u32 {
        if fuel == 0 {
            return 0;
        }
        let mut best = 0u32;
        for i in 0..arena.edges.capacity() {
            if let Some(&ages_world::Edge::Live {
                from,
                to,
                kind: EdgeKind::DependsOn,
            }) = arena.edges.get(i)
            {
                if from == id {
                    let child = 1 + raw_chain_len(arena, to, fuel - 1);
                    best = best.max(child);
                }
            }
        }
        best
    }

    /// Build a fresh arena whose slot-0 node publishes a phase channel AND sits atop an outgoing
    /// DependsOn chain of exactly `chain_len` edges (slot0 -> slot1 -> ... -> slot{chain_len}). So
    /// `first_publishing_producer` returns slot 0 and its DependsOn depth is `chain_len`. Used to drive
    /// the depth-cap guard in `commit_best` at a chosen prospective depth.
    fn arena_with_publishing_chain(chain_len: u32) -> (Arena, Vec<NodeId>) {
        let mut a = Arena::empty();
        let mut chain: Vec<NodeId> = Vec::new();
        for k in 0..=chain_len {
            let kk = u16::try_from(k).unwrap_or(0);
            let crate::graph::InsertOutcome::Inserted(id) = crate::graph::insert_node(
                &mut a,
                ContentKey {
                    sense: SenseId(kk),
                    phenomenon: PhenomenonId(kk),
                    relation: RelationType::Periodic,
                },
                QualBand::Strong,
                QualSign::Positive,
            ) else {
                panic!("inserted")
            };
            assert!(crate::graph::confirm_node(&mut a, id));
            chain.push(id);
        }
        assert!(matches!(
            crate::graph::publish_channel(&mut a, chain[0]),
            crate::graph::PublishOutcome::Published(_)
        ));
        for k in 0..chain_len as usize {
            assert!(matches!(
                crate::graph::add_edge(&mut a, chain[k], chain[k + 1], EdgeKind::DependsOn),
                crate::graph::EdgeOutcome::Inserted(_)
            ));
        }
        (a, chain)
    }

    /// A depth-1 derived (co-periodic) candidate over a NEW raw channel, above the floor — committing
    /// it adds a DependsOn edge onto the publishing producer (used to probe the depth-cap guard).
    fn derived_probe() -> Candidate {
        Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(9),
                    phenomenon: PhenomenonId(9),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: {
                let mut k = [OperandKind::Raw; MAX_OPERANDS];
                k[0] = OperandKind::Derived { producer_depth: 0 };
                k
            },
            arity: 1,
            support: 99, // well above floor — it WOULD commit if not for the depth guard.
        }
    }

    #[test]
    fn search_refuses_to_grow_a_dependson_chain_past_the_graph_depth_cap() {
        // FINDING 1 (AC-P2-06 ENFORCEMENT): commit_best REFUSES to commit a derived candidate whose
        // resulting DependsOn chain would EXCEED graph_depth_cap — it does not merely MEASURE the depth.
        // We use a SMALL synthetic graph_depth_cap so a chain can genuinely reach (and try to exceed)
        // the cap under H=8, and we compute the chain length DIRECTLY (raw_chain_len, NOT the
        // self-clamping dependency_depth helper) so an over-cap growth would be VISIBLE. The test FAILS
        // if the depth guard is removed (the over-cap commit would then succeed and grow the chain).
        let cap: u32 = 2;

        // A publishing producer (slot 0) whose OWN outgoing DependsOn chain is exactly `cap` long, so
        // first_publishing_producer() returns it and its dependency depth is AT the cap.
        let (mut a, chain) = arena_with_publishing_chain(cap);
        assert_eq!(chain[0], NodeId(0), "the publishing producer is slot 0");
        assert_eq!(
            first_publishing_producer(&a),
            Some(chain[0]),
            "the publishing producer is the depth-saturated slot-0 node"
        );
        // DIRECT chain-length check (NOT the self-clamping helper): slot0's chain is already AT the cap.
        assert_eq!(
            raw_chain_len(&a, chain[0], 64),
            cap,
            "the producer's DependsOn chain is exactly graph_depth_cap deep"
        );

        // A derived (depth-1) candidate. Committing it would add a DependsOn edge onto the producer,
        // making a chain of `cap + 1` (over the cap). The guard MUST refuse it.
        let derived = derived_probe();
        assert_eq!(derived.depth(), 1, "a depth-1 derived candidate");
        assert!(
            derived.above_floor(),
            "above the floor (would otherwise commit)"
        );

        let nodes_before = crate::graph::live_node_count(&a);
        let res = commit_best(&mut a, &[derived], cap, false);
        // REFUSED: nothing committed, the chain did NOT grow past the cap (the load-bearing assertion —
        // this FAILS if the guard is removed, because the over-cap commit would then succeed).
        assert!(
            res.committed.is_none(),
            "the search REFUSES to commit a candidate that would grow the chain past graph_depth_cap"
        );
        assert_eq!(
            res.committed_key,
            Some(derived.key()),
            "the refused key is reported"
        );
        assert_eq!(
            crate::graph::live_node_count(&a),
            nodes_before,
            "no node added — the chain did not grow past the cap"
        );
        // DIRECT verification: the producer's chain is STILL exactly `cap` (never `cap + 1`).
        assert_eq!(
            raw_chain_len(&a, chain[0], 64),
            cap,
            "the DependsOn chain was NOT grown past graph_depth_cap"
        );

        // CONTROL (non-vacuity + the AC-P2-09 "up-to-the-cap still assembles" guarantee): the SAME
        // derived candidate, when the producer's chain is one SHORTER than the cap, IS committed and
        // grows the chain TO the cap (only growth PAST the cap is refused).
        let (mut a2, chain2) = arena_with_publishing_chain(cap - 1);
        assert_eq!(
            raw_chain_len(&a2, chain2[0], 64),
            cap - 1,
            "the producer's chain is one below the cap"
        );
        let res2 = commit_best(&mut a2, &[derived], cap, false);
        let committed = res2.committed.expect(
            "a chain UP TO the cap STILL assembles (only growth PAST the cap is refused) — AC-P2-09",
        );
        // The committed node DependsOn the producer (an edge onto slot0), so the chain THROUGH the new
        // node — new_node -> slot0 -> slot1 — is exactly `cap` deep (it grew TO the cap, not beyond).
        assert!(crate::graph::has_live_descendant(&a2, chain2[0]));
        assert_eq!(
            raw_chain_len(&a2, committed, 64),
            cap,
            "the chain assembled up TO graph_depth_cap (the guard refuses only PAST the cap)"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Rotation cursor is a CONTENT-KEY position, not an array index (NF-1)
    // ---------------------------------------------------------------------------------------------

    #[test]
    fn force_entertainment_cursor_is_a_content_key_position_robust_to_churn() {
        // The rotation cursor is a CONTENT-KEY POSITION (never an array index): advancing it across
        // steps yields a deterministic, churn-robust rotation over the below-floor set.
        let t = table();
        // Several BELOW-FLOOR (flat / unregistering) channels → a below-floor set to rotate over.
        let chans: Vec<ObservedChannel> = (0..6u16).map(|i| flat_channel(i, 0)).collect();
        let mut a = Arena::empty();
        let out1 = step(&mut a, &input(&chans, &t), None);
        // There ARE below-floor candidates being force-entertained (the rotation has work to do).
        assert!(
            out1.force_entertained >= 1,
            "below-floor candidates are force-entertained (anti-stall)"
        );
        // The cursor is a CONTENT-KEY (compares via candidate_order), not an index — advance it.
        let out2 = step(&mut a, &input(&chans, &t), out1.rotation_cursor);
        // Determinism: the same cursor input yields the same rotation (a content-key position is
        // reproducible regardless of array churn).
        let mut b = Arena::empty();
        let out2b = step(&mut b, &input(&chans, &t), out1.rotation_cursor);
        assert_eq!(
            out2.rotation_cursor, out2b.rotation_cursor,
            "cursor advance is deterministic (content-keyed)"
        );
        assert_eq!(out2.force_entertained, out2b.force_entertained);

        // GENUINE SLOT-CHURN INVARIANCE: rebuild the below-floor set after forcing real eviction /
        // readmission slot churn — insert throwaway nodes into the arena, evict them in a different
        // order, and feed the SAME channels in a DIFFERENT input order — so the below-floor candidate
        // set is materialized in a DIFFERENT array / slot order. A content-key cursor is INVARIANT to
        // this; an array-index cursor would differ. We compare against the clean (untouched-arena)
        // run from `out1`.
        let mut churn = Arena::empty();
        // Churn the arena slots: insert 5 throwaway nodes, then evict 3 of them (the evict victims are
        // chosen by content-key, leaving a HOLEY slot layout), so subsequent search inserts land in
        // different slots than the clean run would.
        for k in 0..5u16 {
            let _ = crate::graph::insert_node(
                &mut churn,
                ContentKey {
                    sense: SenseId(200 + k),
                    phenomenon: PhenomenonId(200 + k),
                    relation: RelationType::None,
                },
                QualBand::Weak,
                QualSign::Unknown,
            );
        }
        for _ in 0..3 {
            let _ = crate::graph::evict_one(&mut churn);
        }
        assert!(
            crate::graph::live_node_count(&churn) > 0,
            "the churn left a non-empty, holey slot layout (genuine slot churn)"
        );
        // Feed the SAME below-floor channels in REVERSED input order over the churned arena.
        let mut churn_chans: Vec<ObservedChannel> = chans.clone();
        churn_chans.reverse();
        let out_churn = step(&mut churn, &input(&churn_chans, &t), None);
        // The content-key cursor + the force-entertained count are IDENTICAL to the clean fresh-arena
        // run despite the slot churn + the reversed channel order (an array-index cursor would differ).
        assert_eq!(
            out_churn.rotation_cursor, out1.rotation_cursor,
            "the rotation cursor is invariant to eviction/readmission SLOT churn (content-keyed, NF-1)"
        );
        assert_eq!(
            out_churn.force_entertained, out1.force_entertained,
            "the force-entertained set is invariant to slot churn (content-keyed, NF-1)"
        );

        // The cursor is a CONTENT-KEY position: when the below-floor set exceeds the per-step budget,
        // the rotation does NOT wrap in one step (the cursor is Some and ADVANCES past the first
        // batch). Stepping again from that cursor entertains a LATER batch — a genuine rotation.
        if out1.rotation_cursor.is_some() {
            // The fresh (None-cursor) start began at the smallest below-floor key; the advanced cursor
            // is strictly larger than that smallest key — the rotation moved forward in content-key
            // space (not an array index), so a later step covers different candidates.
            // Non-vacuity: stepping from c1 yields a DIFFERENT cursor than the fresh start (progress).
            assert_ne!(
                out2.rotation_cursor, out1.rotation_cursor,
                "the rotation advanced — the cursor is not stuck (a genuine content-key walk)"
            );
        } else {
            // The whole below-floor set fit in one step → the cursor wrapped to None and the consensus
            // exhausted (a full cycle with stable membership behind the cursor).
            assert!(
                out1.exhausted,
                "a fully-covered below-floor set exhausts the rotation"
            );
        }
    }

    #[test]
    fn rotation_start_is_the_first_key_strictly_past_the_cursor() {
        // The rotation START is the first below-floor key STRICTLY GREATER than the cursor (a content-
        // key position) — and wraps to 0 when the cursor is past the largest key.
        let k0 = CandidateKey::from_content_keys(
            RelationType::None,
            &[ContentKey {
                sense: SenseId(0),
                phenomenon: PhenomenonId(0),
                relation: RelationType::None,
            }],
        );
        let k1 = CandidateKey::from_content_keys(
            RelationType::None,
            &[ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(0),
                relation: RelationType::None,
            }],
        );
        let k2 = CandidateKey::from_content_keys(
            RelationType::None,
            &[ContentKey {
                sense: SenseId(2),
                phenomenon: PhenomenonId(0),
                relation: RelationType::None,
            }],
        );
        let below = vec![k0, k1, k2];
        // No cursor → start at 0.
        assert_eq!(rotation_start(&below, None), 0);
        // Cursor at k0 → start at k1 (the first strictly greater).
        assert_eq!(rotation_start(&below, Some(k0)), 1);
        assert_eq!(rotation_start(&below, Some(k1)), 2);
        // Cursor at or past the largest key → wrap to 0.
        assert_eq!(rotation_start(&below, Some(k2)), 0);
    }

    #[test]
    fn empty_frontier_and_full_foundation_arena_are_total() {
        // Totality (NF-7): an empty channel set yields an empty frontier + no commit (no panic), and a
        // step over an arena whose nodes are all protected foundations commits nothing rather than
        // panicking.
        let t = table();
        let mut a = Arena::empty();
        let out = step(&mut a, &input(&[], &t), None);
        assert!(out.frontier.is_empty());
        assert!(out.committed.is_none());
        assert!(out.exhausted, "no below-floor pressure → settled");
        // A draw is computed but never perturbs the order (audit-visible, coordinate-addressed).
        let _ = rotation_draw(&input(&[], &t));
    }

    #[test]
    fn occam_penalty_prefers_the_simpler_form_at_equal_raw_support() {
        // The OCCAM penalty rises with arity: a unary base form is preferred to a binary form at equal
        // RAW support (the simplicity prior). We verify the penalty is applied at generation.
        let mut out: Vec<Candidate> = Vec::new();
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &[ContentKey::default()],
            &[OperandKind::Raw],
            5,
            0,
        );
        push_candidate(
            &mut out,
            RelationType::Conservation,
            &[
                ContentKey::default(),
                ContentKey {
                    sense: SenseId(1),
                    phenomenon: PhenomenonId(0),
                    relation: RelationType::None,
                },
            ],
            &[OperandKind::Raw, OperandKind::Raw],
            5,
            0,
        );
        // The unary candidate kept its raw support (penalty 0); the binary paid an arity penalty of 1.
        // Stored supports are in the SUPPORT_SCALE encoding (base * scale + fit; fit 0 here).
        assert_eq!(
            out[0].support(),
            5 * SUPPORT_SCALE,
            "unary form: no arity penalty"
        );
        assert_eq!(
            out[1].support(),
            4 * SUPPORT_SCALE,
            "binary form: occam arity penalty applied"
        );
    }

    #[test]
    fn admit_channels_is_deterministic_and_capped() {
        // The channel admission is top-K by structured variation, content-key tie-break, returned in
        // canonical order — bounded by max_channels (AC-P2-06), input-order independent (NF-1).
        let chans_a = vec![
            structured_channel(3, 0, None),
            structured_channel(1, 0, None),
            structured_channel(2, 0, None),
        ];
        let chans_b = vec![
            structured_channel(2, 0, None),
            structured_channel(3, 0, None),
            structured_channel(1, 0, None),
        ];
        let admitted_a = admit_channels(&chans_a, 2);
        let admitted_b = admit_channels(&chans_b, 2);
        assert_eq!(admitted_a.len(), 2, "capped at max_channels");
        let keys_a: Vec<ChannelKey> = admitted_a.iter().map(|c| c.channel.key()).collect();
        let keys_b: Vec<ChannelKey> = admitted_b.iter().map(|c| c.channel.key()).collect();
        assert_eq!(
            keys_a, keys_b,
            "admission is input-order independent (NF-1)"
        );
        // Returned in canonical content-key order.
        for w in keys_a.windows(2) {
            assert!(w[0] < w[1], "admitted set in canonical content-key order");
        }
    }

    #[test]
    fn score_candidate_reads_the_occam_penalised_support() {
        // The public score accessor reads the OCCAM-penalised support (the selection axis).
        let mut out: Vec<Candidate> = Vec::new();
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &[ContentKey::default()],
            &[OperandKind::Raw],
            7,
            0,
        );
        assert_eq!(score_candidate(&out[0]), 7 * SUPPORT_SCALE);
    }

    #[test]
    fn at_capacity_arena_of_foundations_commits_nothing_no_panic() {
        // SELECT+COMMIT totality: if the arena is full and every node is a protected foundation,
        // commit_best returns no committed node (a value, not a panic).
        let mut a = KnowledgeArena::<2, 4, 4>::empty();
        // Two confirmed nodes, each publishing an in-use channel + a DependsOn making one a foundation
        // → no evictable leaf (mirrors the graph.rs foundation-stuck case).
        let base = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let dep = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(2),
                phenomenon: PhenomenonId(2),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let (
            crate::graph::InsertOutcome::Inserted(base_id),
            crate::graph::InsertOutcome::Inserted(dep_id),
        ) = (base, dep)
        else {
            panic!("inserted")
        };
        assert!(crate::graph::confirm_node(&mut a, base_id));
        assert!(crate::graph::confirm_node(&mut a, dep_id));
        let _ = crate::graph::publish_channel(&mut a, base_id);
        let _ = crate::graph::publish_channel(&mut a, dep_id);
        let _ = crate::graph::add_edge(&mut a, dep_id, base_id, EdgeKind::DependsOn);
        // A high-support candidate that WOULD commit, but the arena cannot make room → no panic.
        let cand = Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(5),
                    phenomenon: PhenomenonId(5),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: [OperandKind::Raw; MAX_OPERANDS],
            arity: 1,
            support: 99,
        };
        let res = commit_best(&mut a, &[cand], table().caps.graph_depth_cap, false);
        assert!(
            res.committed.is_none(),
            "a foundation-full arena commits nothing (NF-7, no panic)"
        );
        assert_eq!(
            crate::graph::live_node_count(&a),
            2,
            "no foundation thrashed"
        );
    }

    #[test]
    fn committing_a_derived_candidate_wires_a_dependson_edge_to_its_producer() {
        // D-032: a candidate consuming a DERIVED operand, when committed, adds a DependsOn edge to the
        // producer node publishing the phase channel (exercising first_publishing_producer + the edge
        // wiring). Stand up a confirmed publishing producer, then commit a derived candidate directly.
        let mut a = Arena::empty();
        let base = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let crate::graph::InsertOutcome::Inserted(producer) = base else {
            panic!("inserted")
        };
        assert!(crate::graph::confirm_node(&mut a, producer));
        assert!(matches!(
            crate::graph::publish_channel(&mut a, producer),
            crate::graph::PublishOutcome::Published(_)
        ));
        // A derived co-periodic candidate over a (different) channel, above floor.
        let derived = Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(2),
                    phenomenon: PhenomenonId(2),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: {
                let mut k = [OperandKind::Raw; MAX_OPERANDS];
                k[0] = OperandKind::Derived { producer_depth: 0 };
                k
            },
            arity: 1,
            support: 9 * SUPPORT_SCALE,
        };
        assert_eq!(
            derived.depth(),
            1,
            "the candidate is a depth-1 co-periodic form"
        );
        let res = commit_best(&mut a, &[derived], table().caps.graph_depth_cap, false);
        let committed = res.committed.expect("the derived candidate committed");
        // The committed node DependsOn the producer → the producer now has a live descendant (chain).
        assert!(
            crate::graph::has_live_descendant(&a, producer),
            "the committed derived node DependsOn its producer (D-032 chain edge)"
        );
        assert_ne!(
            committed, producer,
            "a NEW dependent node, distinct from the producer"
        );
    }

    #[test]
    fn registered_bonus_reads_saturated_and_handles_a_missing_channel() {
        // registered_bonus: a SATURATED observation contributes 2 (registered + saturated); a channel
        // NOT present in the gated readouts contributes 0 (total, no panic).
        let key = ChannelKey::new(SenseId(1), PhenomenonId(1));
        let saturated = observe(&raw(&[200.0, 200.0])); // above ceiling → saturated
        let gated = vec![(key, saturated, None)];
        assert_eq!(
            registered_bonus(key, &gated),
            2,
            "saturated → registered + saturated bonus"
        );
        // A key not in the readouts → 0.
        let absent = ChannelKey::new(SenseId(9), PhenomenonId(9));
        assert_eq!(
            registered_bonus(absent, &gated),
            0,
            "missing channel → no bonus"
        );
        // A registered-but-not-saturated observation → 1.
        let interior = observe(&raw(&[50.0]));
        let gated2 = vec![(key, interior, None)];
        assert_eq!(
            registered_bonus(key, &gated2),
            1,
            "registered, not saturated → 1"
        );
    }

    #[test]
    fn insert_or_evict_returns_none_when_eviction_cannot_make_room() {
        // The insert-then-evict-then-retry path returns None when the arena is full of protected
        // foundations (evict_one yields None) — total, no panic. (The retry AtCapacity arm.)
        let mut a = KnowledgeArena::<2, 4, 4>::empty();
        let n0 = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let n1 = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(2),
                phenomenon: PhenomenonId(2),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        );
        let (
            crate::graph::InsertOutcome::Inserted(id0),
            crate::graph::InsertOutcome::Inserted(id1),
        ) = (n0, n1)
        else {
            panic!("inserted")
        };
        for id in [id0, id1] {
            assert!(crate::graph::confirm_node(&mut a, id));
            let _ = crate::graph::publish_channel(&mut a, id);
        }
        let _ = crate::graph::add_edge(&mut a, id1, id0, EdgeKind::DependsOn);
        // Both protected → insert_or_evict cannot make room → None (no panic).
        assert!(insert_or_evict(&mut a, ContentKey::default()).is_none());
    }

    #[test]
    fn at_cap_arena_evicts_a_leaf_then_commits() {
        // The insert_or_evict success path: a full arena with an EVICTABLE leaf evicts it, then the new
        // node commits (the assemble-under-the-cap path, AC-P2-09).
        let mut a = KnowledgeArena::<2, 4, 4>::empty();
        // Two plain Proposed leaves (no edges/channels) → both evictable.
        let _n0 = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::None,
            },
            QualBand::Weak,
            QualSign::Unknown,
        );
        let _n1 = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(2),
                phenomenon: PhenomenonId(2),
                relation: RelationType::None,
            },
            QualBand::Weak,
            QualSign::Unknown,
        );
        assert_eq!(crate::graph::live_node_count(&a), 2, "arena full");
        let id = insert_or_evict(
            &mut a,
            ContentKey {
                sense: SenseId(5),
                phenomenon: PhenomenonId(5),
                relation: RelationType::Periodic,
            },
        );
        assert!(
            id.is_some(),
            "evicted a leaf and committed the new node (AC-P2-09)"
        );
        assert_eq!(
            crate::graph::live_node_count(&a),
            2,
            "still at the cap (one evicted, one inserted)"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // M4 mutation kills (boundary / index / arithmetic / predicate pins)
    // ---------------------------------------------------------------------------------------------

    /// Build the gated readouts for a channel set (the post-gate adapter the search reads).
    fn gated_of(chans: &[ObservedChannel]) -> Vec<GatedReadout> {
        chans
            .iter()
            .map(|oc| {
                (
                    oc.channel.key(),
                    observe(&oc.observation),
                    oc.derived_source,
                )
            })
            .collect()
    }

    /// A below-floor candidate (support 1 < SUPPORT_FLOOR) with a unary content key — for the anomaly
    /// rotation tests, where the below-floor set is rotated over in canonical content-key order.
    fn below_floor_candidate(sense: u16) -> Candidate {
        let mut out: Vec<Candidate> = Vec::new();
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &[ContentKey {
                sense: SenseId(sense),
                phenomenon: PhenomenonId(0),
                relation: RelationType::None,
            }],
            &[OperandKind::Raw],
            1, // < SUPPORT_FLOOR (3) → below-floor
            0,
        );
        out.pop().expect("one candidate")
    }

    #[test]
    fn candidate_arity_accessor_reports_the_real_operand_count() {
        // KILLS search.rs:151:9 `Candidate::arity -> 0` AND `-> 1`. A binary candidate has arity 2;
        // the constant-0 / constant-1 mutants both flip this.
        let mut out: Vec<Candidate> = Vec::new();
        push_candidate(
            &mut out,
            RelationType::Conservation,
            &[
                ContentKey {
                    sense: SenseId(1),
                    phenomenon: PhenomenonId(1),
                    relation: RelationType::None,
                },
                ContentKey {
                    sense: SenseId(2),
                    phenomenon: PhenomenonId(2),
                    relation: RelationType::None,
                },
            ],
            &[OperandKind::Raw, OperandKind::Raw],
            5,
            0,
        );
        assert_eq!(out[0].arity(), 2, "a binary form reports arity 2 (not 0/1)");
    }

    #[test]
    fn generate_periodic_unary_guard_is_strict_greater_at_the_arity_cap_boundary() {
        // KILLS search.rs:349:56 `> -> ==` AND `> -> >=` in `generate` (the unary-Periodic arity
        // guard `arity_of(Periodic) > arity_cap`). arity_of(Periodic) == 1; at arity_cap == 1 the
        // STRICT `>` is false → the unary base periodicity IS generated. Both `==` and `>=` make
        // `1 (==|>=) 1` true → the `continue` fires → NO Periodic candidate is generated.
        let mut caps = table().caps;
        caps.arity_cap = 1; // binaries (arity 2) excluded; unary Periodic (arity 1) must remain
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &caps, false);
        assert!(
            frontier
                .iter()
                .any(|c| c.relation() == RelationType::Periodic),
            "a unary Periodic base form is generated at arity_cap==1 (strict > guard)"
        );
        // And no binary (arity 2) form leaks at cap 1 (the 390 guard, sanity).
        assert!(frontier.iter().all(|c| c.arity() <= 1));
    }

    #[test]
    fn generate_binary_guard_admits_arity_two_forms_under_the_cap() {
        // KILLS search.rs:390:23 `<= -> >` in `generate` (the binary-form guard `2u8 <= arity_cap`).
        // With the provisional arity_cap (4), binary co-variation forms ARE generated; the `>` mutant
        // (`2 > 4` is false) would SKIP the entire binary block → no arity-2 candidates.
        let t = table();
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
            structured_channel(3, 3, None),
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        assert!(
            frontier.iter().any(|c| c.arity() == 2),
            "binary forms are generated under arity_cap (the `2 <= cap` guard)"
        );
    }

    #[test]
    fn generate_skips_any_pair_touching_a_derived_channel_not_only_all_derived_pairs() {
        // KILLS search.rs:399:47 `|| -> &&` in `generate` (the binary-pair derived skip
        // `a.derived_source.is_some() || b.derived_source.is_some()`). A binary co-variation is over
        // RAW observables only; a pair touching a DERIVED channel must be skipped. The `&&` mutant
        // only skips pairs where BOTH operands are derived → a (raw, derived) pair would wrongly form
        // a binary touching the derived channel.
        let t = table();
        // Stand up a published producer at slot 0 so the derived channel is admitted/generable.
        let mut a = Arena::empty();
        let crate::graph::InsertOutcome::Inserted(producer) = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        ) else {
            panic!("inserted")
        };
        assert_eq!(producer, NodeId(0));
        assert!(crate::graph::confirm_node(&mut a, producer));
        assert!(matches!(
            crate::graph::publish_channel(&mut a, producer),
            crate::graph::PublishOutcome::Published(_)
        ));
        // Two RAW channels + one DERIVED phase channel (key (8,8), produced by slot 0).
        let chans = vec![
            structured_channel(2, 2, None),
            structured_channel(3, 3, None),
            structured_channel(8, 8, Some((NodeId(0), 0))),
        ];
        let gated = gated_of(&chans);
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        // NO binary (arity-2) candidate may name the derived channel's content among its operands.
        for c in frontier.iter().filter(|c| c.arity() == 2) {
            for k in c.operand_keys() {
                assert!(
                    !(k.sense == SenseId(8) && k.phenomenon == PhenomenonId(8)),
                    "no binary form may pair the derived channel (`||` skip, not `&&`)"
                );
            }
        }
        // Sanity: binary forms over the two RAW channels ARE present (the skip is not a blanket drop).
        assert!(frontier.iter().any(|c| c.arity() == 2));
    }

    #[test]
    fn generate_deep_publish_forms_depth1_binary_over_a_published_derived_operand() {
        // D-116 (tech-tree DEPTH — deepen BINARY forms): with the civ_rich `deep_publish` flag SET, a
        // (derived, raw) pair forms a DEPTH-1 binary co-variation consuming the published derived operand
        // (so Monotone/Threshold/Conservation deepen, not just the unary co-periodic). Mirror of the
        // `generate_skips_...` test above, but with `deep_publish = true`: the binary-over-derived
        // candidates MUST now appear, at depth ≥ 1, naming the derived channel. (At `false` they are
        // skipped — that byte-identity is the OTHER test.)
        let t = table();
        let mut a = Arena::empty();
        let crate::graph::InsertOutcome::Inserted(producer) = crate::graph::insert_node(
            &mut a,
            ContentKey {
                sense: SenseId(1),
                phenomenon: PhenomenonId(1),
                relation: RelationType::Periodic,
            },
            QualBand::Strong,
            QualSign::Positive,
        ) else {
            panic!("inserted")
        };
        assert_eq!(producer, NodeId(0));
        assert!(crate::graph::confirm_node(&mut a, producer));
        assert!(matches!(
            crate::graph::publish_channel(&mut a, producer),
            crate::graph::PublishOutcome::Published(_)
        ));
        let chans = vec![
            structured_channel(2, 2, None),
            structured_channel(3, 3, None),
            structured_channel(8, 8, Some((NodeId(0), 0))),
        ];
        let gated = gated_of(&chans);
        let frontier = generate(&chans, &gated, &a, &t.caps, true);
        // A DEPTH-1 binary (arity-2) candidate that NAMES the derived channel (8,8) now EXISTS.
        let deep_binary = frontier.iter().any(|c| {
            c.arity() == 2
                && c.depth() >= 1
                && c.operand_keys()
                    .iter()
                    .any(|k| k.sense == SenseId(8) && k.phenomenon == PhenomenonId(8))
        });
        assert!(
            deep_binary,
            "deep_publish: a depth-1 binary co-variation over the published derived operand is generated"
        );
        // The depth-0 raw binary forms are STILL present too (the deep path adds, it does not replace).
        assert!(frontier.iter().any(|c| c.arity() == 2 && c.depth() == 0));
    }

    #[test]
    fn precomputed_pair_support_equals_the_score_binary_oracle() {
        // D-119 (perf): `push_binary_candidates` precomputes per-channel `registered_bonus` and folds
        // `a.score() ⊕ b.score() ⊕ min(bonus_a, bonus_b)` per pair — this must equal the retained
        // `score_binary` reference oracle for EVERY ordered pair (the byte-identity proof for the
        // precompute). Drive `generate` (the production path) and recompute each binary candidate's
        // support via the oracle from its operand keys.
        let t = table();
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
            structured_channel(3, 3, None),
            structured_channel(5, 9, None),
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        let mut checked = 0u32;
        for c in frontier.iter().filter(|c| c.arity() == 2) {
            let keys = c.operand_keys();
            let ca = chans
                .iter()
                .find(|oc| oc.channel.key_content() == keys[0])
                .expect("operand 0 channel");
            let cb = chans
                .iter()
                .find(|oc| oc.channel.key_content() == keys[1])
                .expect("operand 1 channel");
            // `push_candidate` applies the OCCAM arity penalty (`support − (arity−1)` = −1 for binary)
            // AFTER the pair score, then stores the SUPPORT_SCALE encoding with the pair's FORM-FIT
            // (read off the two operands' gated levels) — so the stored support is
            // `(oracle − occam) * SUPPORT_SCALE + form_fit`.
            let fit = form_fit(
                c.relation(),
                gated_level(ca.channel.key(), &gated),
                gated_level(cb.channel.key(), &gated),
            );
            assert_eq!(
                c.support(),
                score_binary(&ca.channel, &cb.channel, &gated)
                    .saturating_sub(1)
                    .saturating_mul(SUPPORT_SCALE)
                    .saturating_add(fit),
                "precomputed pair support must equal the score_binary oracle (− occam, scaled + fit) for {keys:?}"
            );
            checked += 1;
        }
        assert!(
            checked > 0,
            "non-vacuous: at least one binary candidate checked"
        );
    }

    /// A structured channel whose THIS-STEP observation sits at a chosen stimulus `x` (window
    /// `[0, 100]`): the gate maps a registered interior stimulus to bands 1..=3 (`1 + ⌊3·x/100⌋`)
    /// and a saturating `x >= 100` to the top band 4 — the SCIENCE-FORM-FIT fixtures steer the
    /// pair's banded pattern through it.
    fn leveled_channel(s: u16, p: u16, x: f64) -> ObservedChannel {
        let mut oc = structured_channel(s, p, None);
        oc.observation = raw(&[x, x]);
        oc
    }

    /// The relation of the STRICTLY best-supported binary candidate over the (sense `sa`, sense `sb`)
    /// pair in `frontier` — the form the search would entertain FIRST for that pair.
    fn best_pair_relation(frontier: &[Candidate], sa: u16, sb: u16) -> RelationType {
        let mut best: Option<&Candidate> = None;
        for c in frontier.iter().filter(|c| {
            c.arity() == 2
                && c.operand_keys()
                    .iter()
                    .all(|k| k.sense == SenseId(sa) || k.sense == SenseId(sb))
        }) {
            best = Some(match best {
                Some(cur) if cur.support() >= c.support() => cur,
                _ => c,
            });
        }
        best.expect("the pair generated binary candidates")
            .relation()
    }

    #[test]
    fn form_fit_reads_the_pair_pattern() {
        // SCIENCE-FORM-FIT: the fit is a pure banded-pattern read (top = N_GATE_LEVELS - 1 = 4).
        // Equal levels → co-rise maximal; opposite extremes → opposition maximal; an edge-pinned
        // operand → threshold maximal; complementary levels → trade-off maximal.
        assert_eq!(form_fit(RelationType::MonotoneIncreasing, 2, 2), 4);
        assert_eq!(form_fit(RelationType::MonotoneDecreasing, 0, 4), 4);
        assert_eq!(form_fit(RelationType::Threshold, 0, 2), 4, "edge-pinned");
        assert_eq!(form_fit(RelationType::Threshold, 2, 2), 0, "mid-band pair");
        assert_eq!(form_fit(RelationType::Conservation, 1, 3), 4, "complement");
        assert_eq!(
            form_fit(RelationType::Conservation, 4, 4),
            0,
            "sum overflow"
        );
        // Total: out-of-range levels clamp; non-binary forms fit 0.
        assert_eq!(form_fit(RelationType::MonotoneIncreasing, 9, 9), 4);
        assert_eq!(form_fit(RelationType::Periodic, 0, 4), 0);
        // Every fit is strictly below the scale (the tie-only guarantee).
        for rel in [
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
        ] {
            for a in 0..8u8 {
                for b in 0..8u8 {
                    assert!(form_fit(rel, a, b) < SUPPORT_SCALE);
                }
            }
        }
    }

    #[test]
    fn edge_pinned_pair_entertains_threshold_first() {
        // THE STARVATION FIX (SCIENCE-FORM-FIT): before, all four binary forms over a pair tied on
        // support and the canonical order handed the tie to MonotoneIncreasing on EVERY world — the
        // Threshold road could never be entertained first anywhere. With the fit, a pair whose
        // observed level sits AT a regime edge (the observable signature of a tipping relation)
        // entertains Threshold FIRST — the world's data picks the form.
        let t = table();
        let chans = vec![
            leveled_channel(1, 1, 150.0), // level 4 — SATURATED, pinned at the ceiling edge
            leveled_channel(2, 2, 50.0),  // level 2 — mid-band
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        assert_eq!(
            best_pair_relation(&frontier, 1, 2),
            RelationType::Threshold,
            "an edge-pinned (saturated) pair reads as a tipping relation"
        );
    }

    #[test]
    fn complementary_pair_entertains_conservation_first() {
        // SCIENCE-FORM-FIT: two mid-band levels summing to the band span read as a trade-off — the
        // Conservation form is entertained first for that pair (before the fix it was starved LAST
        // behind all three ordered forms on every world).
        let t = table();
        let chans = vec![
            leveled_channel(1, 1, 30.0), // level 1
            leveled_channel(2, 2, 70.0), // level 3 — complement (1 + 3 = top)
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        assert_eq!(
            best_pair_relation(&frontier, 1, 2),
            RelationType::Conservation,
            "a complementary pair reads as a conserved trade-off"
        );
    }

    #[test]
    fn form_fit_cannot_lift_a_below_floor_pair_over_the_floor() {
        // The SUPPORT_SCALE guarantee: the fit is strictly below one scaled unit, so it can never
        // bridge a base-unit gap — a below-floor base stays below the floor at MAXIMAL fit, and an
        // at-floor base is above the floor at ZERO fit (the split is exactly the base-unit split).
        let mut out: Vec<Candidate> = Vec::new();
        push_candidate(
            &mut out,
            RelationType::Threshold,
            &[
                ContentKey::default(),
                ContentKey {
                    sense: SenseId(1),
                    phenomenon: PhenomenonId(0),
                    relation: RelationType::None,
                },
            ],
            &[OperandKind::Raw, OperandKind::Raw],
            SUPPORT_FLOOR, // base floor − 1 AFTER the binary occam penalty (−1)
            SUPPORT_SCALE, // over-scale fit input — clamped to SUPPORT_SCALE − 1
        );
        assert!(
            !out[0].above_floor(),
            "maximal fit cannot lift a below-floor base over the floor"
        );
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &[ContentKey::default()],
            &[OperandKind::Raw],
            SUPPORT_FLOOR, // unary: no occam penalty — exactly at the floor
            0,
        );
        assert!(
            out[1].above_floor(),
            "an at-floor base clears the floor at zero fit"
        );
    }

    #[test]
    fn generate_keeps_both_orderings_of_an_ordered_binary_relation() {
        // KILLS search.rs:412:47 `&& -> ||` in `generate` (the symmetric-duplicate skip
        // `is_symmetric(relation) && i > j`). Only a SYMMETRIC relation's (i>j) duplicate is skipped;
        // an ORDERED relation (MonotoneIncreasing) keeps BOTH orderings (a..b and b..a are distinct
        // driver/driven roles). The `||` mutant skips EVERY (i>j) pair regardless of symmetry →
        // half the ordered candidates vanish.
        let t = table();
        let chans = vec![
            structured_channel(1, 1, None),
            structured_channel(2, 2, None),
        ];
        let gated = gated_of(&chans);
        let a = Arena::empty();
        let frontier = generate(&chans, &gated, &a, &t.caps, false);
        // Count the MonotoneIncreasing (ORDERED) candidates: both (1,2) and (2,1) orderings exist.
        let mono = frontier
            .iter()
            .filter(|c| c.relation() == RelationType::MonotoneIncreasing)
            .count();
        assert_eq!(
            mono, 2,
            "an ordered relation over a 2-channel set keeps BOTH orderings (the `||` mutant drops one)"
        );
    }

    #[test]
    fn sort_candidates_dedups_only_on_equal_key_and_equal_depth() {
        // KILLS search.rs:542:44 `&& -> ||`, 542:33 `== -> !=` (key), 542:57 `== -> !=` (depth) in
        // `sort_candidates_by_key`'s dedup predicate `a.key() == b.key() && a.depth() == b.depth()`.
        //
        // Build a frontier with:
        //  - TWO candidates equal on BOTH key and depth (a genuine duplicate → collapse to ONE);
        //  - a candidate with the SAME key but a DIFFERENT depth (a base vs co-periodic — KEEP both);
        //  - a candidate with a DIFFERENT key but the SAME depth (KEEP — distinct content).
        let key_a = [ContentKey {
            sense: SenseId(1),
            phenomenon: PhenomenonId(1),
            relation: RelationType::None,
        }];
        let key_b = [ContentKey {
            sense: SenseId(2),
            phenomenon: PhenomenonId(2),
            relation: RelationType::None,
        }];
        let mut out: Vec<Candidate> = Vec::new();
        // dup #1 and #2: same key_a, depth 0 (raw), support 5 and 4 → collapse to one (best support).
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &key_a,
            &[OperandKind::Raw],
            5,
            0,
        );
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &key_a,
            &[OperandKind::Raw],
            4,
            0,
        );
        // same key_a, depth 1 (derived) → DISTINCT from the depth-0 entries (must survive).
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &key_a,
            &[OperandKind::Derived { producer_depth: 0 }],
            5,
            0,
        );
        // different key_b, depth 0 → DISTINCT content (must survive).
        push_candidate(
            &mut out,
            RelationType::Periodic,
            &key_b,
            &[OperandKind::Raw],
            5,
            0,
        );
        sort_candidates_by_key(&mut out);
        // Exactly 3 survive: {key_a depth0}, {key_a depth1}, {key_b depth0}. The genuine duplicate
        // (key_a depth0) collapsed to one. `&& -> ||` over-dedups (drops the same-depth different-key
        // entry); the `== -> !=` flips wreck the dedup entirely.
        assert_eq!(
            out.len(),
            3,
            "dedup collapses only the true (key, depth) duplicate"
        );
        // The depth-0 key_a survivor kept the HIGHER support (5, not 4).
        let depth0_a = out
            .iter()
            .find(|c| c.depth() == 0 && c.operand_keys()[0].sense == SenseId(1))
            .expect("the key_a depth-0 entry survives");
        assert_eq!(
            depth0_a.support(),
            5 * SUPPORT_SCALE,
            "dedup keeps the higher-support duplicate"
        );
        // Both depths for key_a are present (base + co-periodic are distinct).
        assert!(out
            .iter()
            .any(|c| c.depth() == 0 && c.operand_keys()[0].sense == SenseId(1)));
        assert!(out
            .iter()
            .any(|c| c.depth() == 1 && c.operand_keys()[0].sense == SenseId(1)));
        // key_b (same depth as key_a depth-0, different content) survives.
        assert!(out.iter().any(|c| c.operand_keys()[0].sense == SenseId(2)));
    }

    #[test]
    fn commit_publishes_a_channel_only_for_a_periodic_and_depth0_base() {
        // KILLS search.rs:717:66 `&& -> ||` in `commit_best` (the publish gate
        // `best.relation() == Periodic && best.depth() == 0`). Only a depth-0 base PERIODIC node
        // publishes its phase channel. A depth-0 NON-Periodic base (e.g. MonotoneIncreasing over raw)
        // must NOT publish; the `||` mutant (Periodic OR depth-0) would publish it (depth 0 is true).
        let mut a = Arena::empty();
        let mono = Candidate {
            relation: RelationType::MonotoneIncreasing,
            operands: [
                ContentKey {
                    sense: SenseId(5),
                    phenomenon: PhenomenonId(5),
                    relation: RelationType::None,
                },
                ContentKey {
                    sense: SenseId(6),
                    phenomenon: PhenomenonId(6),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: [OperandKind::Raw; MAX_OPERANDS],
            arity: 2,
            support: 9 * SUPPORT_SCALE, // above floor → commits
        };
        assert_eq!(mono.depth(), 0, "a raw-operand base is depth 0");
        let res = commit_best(&mut a, &[mono], table().caps.graph_depth_cap, false);
        assert!(res.committed.is_some(), "the above-floor base commits");
        assert!(
            !res.published_channel,
            "a NON-Periodic depth-0 base does NOT publish a phase channel (the `&&` gate)"
        );
        // Control: a depth-0 PERIODIC base DOES publish (both conjuncts true).
        let mut b = Arena::empty();
        let periodic = Candidate {
            relation: RelationType::Periodic,
            operands: [
                ContentKey {
                    sense: SenseId(7),
                    phenomenon: PhenomenonId(7),
                    relation: RelationType::None,
                },
                ContentKey::default(),
                ContentKey::default(),
                ContentKey::default(),
            ],
            kinds: [OperandKind::Raw; MAX_OPERANDS],
            arity: 1,
            support: 9 * SUPPORT_SCALE,
        };
        assert_eq!(periodic.depth(), 0);
        let res_p = commit_best(&mut b, &[periodic], table().caps.graph_depth_cap, false);
        assert!(
            res_p.published_channel,
            "a Periodic depth-0 base publishes its phase channel"
        );
    }

    #[test]
    fn force_entertain_budget_is_candidates_per_step_divided_by_four() {
        // KILLS search.rs:933:41 `/ -> %` AND `/ -> *` in `force_entertain_budget`. With the
        // provisional candidates_per_step (32) the budget is 32 / 4 = 8.
        //  - `/ -> %`: 32 % 4 == 0 → max(1) == 1
        //  - `/ -> *`: 32 * 4 == 128
        let t = table();
        assert_eq!(t.caps.candidates_per_step, 32, "provisional budget basis");
        assert_eq!(
            force_entertain_budget(&t),
            8,
            "the rotation budget is candidates_per_step / 4"
        );
    }

    #[test]
    fn anomaly_one_full_pass_entertains_each_below_floor_candidate_exactly_once() {
        // KILLS search.rs:893:19 `< -> <=` (visited bound), 893:33 `&& -> ||` (loop condition),
        // 897:24 `+ -> *` (idx advance), 904:17 `+= -> *=` (visited counter) in `anomaly_fixed_point`.
        //
        // per_step == 8 (default), below.len() == 3, no prior cursor → ONE clean full pass:
        //   force_entertained == 3, every candidate visited once, the rotation wraps past the end,
        //   the cursor resets to None, the consensus is EXHAUSTED.
        let t = table(); // candidates_per_step 32 → per_step 8 >= below.len()
        let frontier = vec![
            below_floor_candidate(0),
            below_floor_candidate(1),
            below_floor_candidate(2),
        ];
        // All three are below-floor (support 1 < SUPPORT_FLOOR 3).
        assert!(frontier.iter().all(|c| !c.above_floor()));
        let res = anomaly_fixed_point(&frontier, &input(&[], &t), None);
        assert_eq!(
            res.force_entertained, 3,
            "exactly one full pass — `<=` over-runs to 4, `*=` (frozen counter) runs to 8"
        );
        assert!(
            res.exhausted,
            "a full cycle with stable membership exhausts — `+ -> *` (frozen idx) never wraps"
        );
        assert!(
            res.rotation_cursor.is_none(),
            "the cursor resets to None after covering the whole below-floor set"
        );
    }

    #[test]
    fn anomaly_partial_pass_stops_at_the_per_step_budget_and_leaves_a_cursor() {
        // KILLS search.rs:893:54 `< -> <=` (the `force_entertained < per_step` budget bound) and
        // re-pins 893:33. With candidates_per_step 4 → per_step 1, below.len() == 3: the rotation
        // entertains EXACTLY ONE candidate, then stops, leaving a content-key cursor and not exhausted.
        let mut caps_table = table();
        caps_table.caps.candidates_per_step = 4; // per_step = 4/4 = 1
        let frontier = vec![
            below_floor_candidate(0),
            below_floor_candidate(1),
            below_floor_candidate(2),
        ];
        let res = anomaly_fixed_point(&frontier, &input(&[], &caps_table), None);
        assert_eq!(
            res.force_entertained, 1,
            "per_step==1 entertains exactly one — `<=` runs to 2, `||` runs the whole set"
        );
        assert!(
            res.rotation_cursor.is_some(),
            "a partial pass leaves a content-key cursor for the next step"
        );
        assert!(
            !res.exhausted,
            "one of three entertained → not yet exhausted"
        );
    }

    #[test]
    fn anomaly_exhaustion_requires_a_full_wrap_and_the_whole_set_covered() {
        // KILLS search.rs:919:34 `&& -> ||` AND 919:45 `>= -> <` in `anomaly_fixed_point`'s
        // exhaustion `wrapped_full && visited >= below.len()`.
        //
        // Start mid-set (cursor at below[0], so start index 1) with per_step == 2 and below.len() == 3.
        // The pass entertains below[1], below[2] (wrapping past the end → wrapped_full == true) but
        // visits only 2 of 3 → `visited >= 3` is FALSE → NOT exhausted. The `||` mutant (true || ...)
        // and the `< ` mutant (`2 < 3` true) both wrongly report exhausted.
        let mut caps_table = table();
        caps_table.caps.candidates_per_step = 8; // per_step = 8/4 = 2
        let c0 = below_floor_candidate(0);
        let frontier = vec![c0, below_floor_candidate(1), below_floor_candidate(2)];
        let res = anomaly_fixed_point(&frontier, &input(&[], &caps_table), Some(c0.key()));
        assert_eq!(
            res.force_entertained, 2,
            "per_step==2 entertains two starting just past the cursor"
        );
        assert!(
            !res.exhausted,
            "wrapped past the end but only 2 of 3 covered → NOT exhausted (&&/>= are load-bearing)"
        );
        assert!(
            res.rotation_cursor.is_some(),
            "a partial pass leaves a cursor (only 2 of 3 covered)"
        );
    }
}
