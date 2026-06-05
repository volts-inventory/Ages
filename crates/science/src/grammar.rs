//! Relation grammar (M4/P2, DECISIONS D-031) — the ONE authored content-free object.
//!
//! This module gives the GRAMMAR SEMANTICS over the frozen [`ages_world::RelationType`] enum: for
//! each relation FORM its **arity** (how many channel operands it binds, bounded by
//! [`ages_constants::GrowthCaps::arity_cap`]), whether its operand positions are **ordered**
//! (position matters) or **symmetric** (relabel/sort-invariant), and — keyed on the form's
//! **operand KINDS** (raw-observed vs derived/published channels), not the bare relation-type
//! discriminant — its **form-composition dependency** (the AC-P2-01 "not before dependencies
//! exist" structural rule, expressed as a content-free FORM predicate).
//!
//! # Honest scope (D-001): FORM only, no world knowledge
//!
//! The grammar carries NO content / fitted law / world knowledge. It is a small CLOSED table of
//! content-free FORMS — every value below is a property of the relation's *shape*, never of any
//! particular sense, phenomenon, or true reservoir value. The grammar names KINDS, the gate fits
//! the qualitative band/sign (anti-omniscience). An operand's KIND — [`OperandKind::Raw`] (a raw
//! observed channel) vs [`OperandKind::Derived`] (a channel PUBLISHED by a prior form, carrying that
//! producer's depth) — is STRUCTURAL form, not world content: it names "raw sense" vs "derived from
//! a prior node" without naming any quantity, sense, or fitted value (D-001 preserved).
//!
//! # AC-P2-01 form-depth keyed on OPERAND KIND, NOT the discriminant (DECISIONS D-032)
//!
//! The frozen [`RelationType`] enum has a SINGLE [`RelationType::Periodic`] variant (no distinct
//! `CoPeriodic`). Keying form-depth on the bare discriminant therefore forced
//! `form_depth(Periodic) ≡ 1` and a discriminant-keyed `Requires(Periodic)` SELF-edge, leaving the
//! bootstrapping base-periodicity node unreachable / self-satisfying (the P2-GRAMMAR critic MAJOR-1).
//! Per D-032 the dependency is re-keyed on the candidate's **operand KIND**:
//!
//! - a form whose operands are ALL [`OperandKind::Raw`] is **depth 0 with NO form-prerequisite** — so
//!   a base `Periodic` form over a raw observed channel is genuinely reachable at depth 0;
//! - a form with a [`OperandKind::Derived`]`{ producer_depth: d }` operand is **depth `1 + max d`**
//!   and DEPENDS on that producer.
//!
//! The SAME `Periodic` discriminant is depth-0 over a raw channel and appears in a depth-1 phase-lock
//! when it consumes a derived phase channel — disambiguated by operand kind, WITHIN the frozen schema
//! (no new variant). The discriminant-keyed self-edge is retired ([`form_dependency`]).
//!
//! ## Runtime prior-existence enforcement lives in SEARCH/KGRAPH, not here (D-032)
//!
//! The grammar provides only the depth/dependency PREDICATE over operand kinds. The RUNTIME guarantee
//! that "a DISTINCT prior confirmed periodicity node / published phase channel actually exists before
//! a co-periodic candidate is GENERATED" is enforced by **P2-SEARCH's candidate-generation gate** +
//! **P2-KGRAPH's derived-channel publication** + the arena `DependsOn` edges (D-032). A
//! [`OperandKind::Derived`] operand here is the structural ASSERTION that such a producer exists; the
//! graph/search supply the concrete prior node and refuse to generate the consumer until it does.
//!
//! # AC-P2-12 lattice-symmetry (grammar-lock assertion)
//!
//! The authored grammar must satisfy a **lattice-symmetry** property: no relation FORM /
//! operand-configuration is reachable (in the dependency lattice) by FEWER dependency edges than any
//! of its channel-relabeling ROTATIONS. Because depth now derives from the ACTUAL operand-kind
//! structure, relabeling WHICH operand is the [`OperandKind::Derived`] one genuinely moves the
//! rotation depth — the assertion is load-bearing over real structure, not a tautology.
//! [`assert_lattice_symmetry`] checks this over a set of authored operand-configurations; a unit test
//! fails if a future edit breaks it, and a guarded counterexample proves the check is non-vacuous (it
//! actually fails on a deliberately-broken configuration). See the tests below.
// Domain jargon (RelationType, MonotoneIncreasing, AC-P2-*, NF-*, co-periodic, ...) floods
// `doc_markdown` in this doc-heavy authored-grammar module; a module-scoped allow is cleaner than
// backticking every prose token + the grammar table cells (LEARNINGS §D).
#![allow(clippy::doc_markdown)]

use ages_world::RelationType;

/// Operand-position convention of a relation FORM.
///
/// A relation binds `arity` channel operands. Whether those operand POSITIONS carry meaning is a
/// property of the form, not of the operands:
/// - [`OperandOrder::Ordered`] — position matters (e.g. causal precedence / a driver→driven role:
///   "A precedes B" differs from "B precedes A"). The canonical content-key order PRESERVES operand
///   order for these forms.
/// - [`OperandOrder::Symmetric`] — relabel/sort invariant (e.g. a conserved trade-off or a single-
///   channel cycle: "A trades off with B" == "B trades off with A"). The canonical content-key
///   order SORTS the operand keys for these forms so relabeling is invariant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperandOrder {
    /// Operand positions are meaningful — position-sensitive (ordered binary).
    Ordered,
    /// Operand positions are interchangeable — sorted / relabel-invariant.
    Symmetric,
}

/// The content-free KIND of a single channel operand a relation FORM binds (DECISIONS D-032). This
/// is STRUCTURAL form, not world content (D-001): it names "raw sense channel" vs "channel derived
/// from a prior node", carrying only that prior PRODUCER's depth — never a quantity / sense id /
/// fitted value.
///
/// The gate/search waves POPULATE the operand kinds when they build a concrete candidate (a raw
/// observed channel → [`OperandKind::Raw`]; a channel a prior form published into the knowledge graph
/// → [`OperandKind::Derived`] carrying that producer's depth). The grammar's depth/dependency
/// predicate ([`form_depth`] / [`form_dependency`]) reads these kinds; it never inspects content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperandKind {
    /// A RAW observed channel — directly sensed, produced by no prior form. A form whose operands are
    /// ALL `Raw` is a BASE form: depth 0, no form-prerequisite (e.g. a base periodicity node over a
    /// raw observed channel — genuinely reachable at depth 0, the AC-P2-01 bootstrapping case).
    Raw,
    /// A DERIVED / published channel — produced by a prior form of depth `producer_depth` (e.g. a
    /// phase channel published by a base periodicity node). A form consuming this operand DEPENDS on
    /// that producer and sits at depth `1 + producer_depth`.
    Derived {
        /// The form-depth of the prior form that published this derived channel.
        producer_depth: u8,
    },
}

/// The content-free FORM dependency of a relation FORM in a SPECIFIC operand configuration (AC-P2-01:
/// "not before its dependencies exist"), keyed on the form's OPERAND KINDS (DECISIONS D-032), NOT the
/// bare relation-type discriminant.
///
/// - [`FormDependency::None`] — a BASE form: all operands are [`OperandKind::Raw`], so the form has no
///   prerequisite (depth 0). The bootstrapping periodicity node over a raw channel lands here.
/// - [`FormDependency::DependsOnDepth`]`(d)` — the form CONSUMES a derived channel produced by a
///   depth-`d` form, so it depends on that producer and sits one edge deeper (depth `1 + d`).
///
/// Expressed as a producer DEPTH (a structural lattice position), never a concrete prior node — the
/// grammar stays content-free; the concrete prior node is supplied by SEARCH/KGRAPH at runtime (D-032).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormDependency {
    /// A base form — all operands raw, no prerequisite (depth-0 in the form lattice).
    None,
    /// Depends on a prior producer form of the given depth (consumes its published derived channel).
    DependsOnDepth(u8),
}

/// The complete content-free grammar of ONE relation FORM (M4/P2). Everything is `Copy`/`Debug`/`Eq`
/// — a small POD record. The closed authored set is [`GRAMMAR`].
///
/// Note (DECISIONS D-032): a form's DEPENDENCY/DEPTH is NOT a field here — it is keyed on the
/// candidate's OPERAND KINDS (raw vs derived), not the relation-type discriminant, and is computed by
/// [`form_dependency`] / [`form_depth`] from an `&[OperandKind]`. This record holds only the per-
/// relation-type STRUCTURE that IS discriminant-keyed: arity + the ordered/symmetric convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RelationForm {
    /// The relation type this form describes (a frozen [`RelationType`] variant).
    pub relation: RelationType,
    /// How many channel operands the form binds (bounded by `arity_cap`). `0` for the inert
    /// [`RelationType::None`] placeholder (it asserts no relation, so it binds no operands).
    pub arity: u8,
    /// Whether the operand positions are ordered (position-sensitive) or symmetric (relabel-
    /// invariant). For arity ≤ 1 the convention is degenerate; we author it as `Symmetric` (a
    /// single operand cannot be relabeled to anything distinct).
    pub order: OperandOrder,
}

/// The CLOSED authored relation grammar (M4/P2, DECISIONS D-031). One [`RelationForm`] per frozen
/// [`RelationType`] variant, in the enum's discriminant order (= the canonical relation-type-id
/// order — pinned by [`relation_type_id`](crate::ordering::relation_type_id)).
///
/// # The authored forms (FORM only — D-001)
///
/// Per-relation-type STRUCTURE (arity + order). DEPENDENCY/DEPTH is NOT here — it is operand-kind
/// keyed (D-032), computed by [`form_depth`] / [`form_dependency`] from the candidate's operand kinds.
///
/// | RelationType         | arity | order     |
/// |----------------------|-------|-----------|
/// | `None`               | 0     | Symmetric |
/// | `MonotoneIncreasing` | 2     | Ordered   |
/// | `MonotoneDecreasing` | 2     | Ordered   |
/// | `Threshold`          | 2     | Ordered   |
/// | `Conservation`       | 2     | Symmetric |
/// | `Periodic`           | 1     | Symmetric |
///
/// ## Arity rationale (per the P2 brief; bounded by `arity_cap` = 4 provisional)
///
/// - `MonotoneIncreasing` / `MonotoneDecreasing` are co-variations of a PAIR of channels ("this
///   rises/falls *with* that") → binary (arity 2).
/// - `Threshold` is a gated regime relation: a quantity crosses a band *relative to* a driver →
///   binary (arity 2).
/// - `Conservation` is a conserved trade-off ("these two trade off") → binary (arity 2), and its
///   operands are interchangeable → SYMMETRIC.
/// - `Periodic` is the cyclic structure of a SINGLE channel → unary (arity 1).
/// - `None` asserts no relation → arity 0 (the default/placeholder content-key; it binds nothing).
///
/// ## Ordered vs symmetric rationale
///
/// `Conservation` and `Periodic` are relabel/sort-invariant (a trade-off and a single-channel cycle
/// read the same under operand relabeling) → `Symmetric`. The two monotone co-variations and the
/// gated `Threshold` carry a meaningful operand role (driver vs driven / above vs below) →
/// `Ordered`. This pins the per-relation-type ordered-vs-symmetric convention the canonical
/// content-key order (`ordering.rs`) keys on.
///
/// ## Form-composition dependency rationale (AC-P2-01, content-free) — operand-kind keyed (D-032)
///
/// A form's DEPENDENCY/DEPTH is NOT a per-relation-type field — it is a property of the candidate's
/// OPERAND KINDS (raw vs derived), computed by [`form_depth`] / [`form_dependency`] from an
/// `&[OperandKind]`. A form whose operands are ALL [`OperandKind::Raw`] is a BASE form: depth 0, no
/// prerequisite (e.g. a base periodicity node over a raw observed channel — genuinely reachable). A
/// form consuming a [`OperandKind::Derived`]`{ producer_depth: d }` channel (e.g. a co-periodic /
/// phase-locked form over a published phase channel) DEPENDS on that producer and sits at depth
/// `1 + max d`. The SAME `Periodic` discriminant is depth-0 over a raw channel and depth-1 in a
/// phase-lock consuming a derived phase channel — disambiguated by operand kind, WITHIN the frozen
/// schema (no new variant). The discriminant-keyed self-edge is RETIRED (D-032). The lattice-symmetry
/// assertion ranges over authored operand-CONFIGURATIONS (relation + operand kinds), not the bare
/// per-relation-type table.
pub const GRAMMAR: [RelationForm; 6] = [
    RelationForm {
        relation: RelationType::None,
        arity: 0,
        order: OperandOrder::Symmetric,
    },
    RelationForm {
        relation: RelationType::MonotoneIncreasing,
        arity: 2,
        order: OperandOrder::Ordered,
    },
    RelationForm {
        relation: RelationType::MonotoneDecreasing,
        arity: 2,
        order: OperandOrder::Ordered,
    },
    RelationForm {
        relation: RelationType::Threshold,
        arity: 2,
        order: OperandOrder::Ordered,
    },
    RelationForm {
        relation: RelationType::Conservation,
        arity: 2,
        order: OperandOrder::Symmetric,
    },
    RelationForm {
        relation: RelationType::Periodic,
        arity: 1,
        order: OperandOrder::Symmetric,
    },
];

/// Look up the authored [`RelationForm`] for a relation type. Total: every frozen [`RelationType`]
/// variant has exactly one authored form in [`GRAMMAR`], so this never falls through (the fallback
/// returns the inert `None` form rather than panicking — NF-7 totality).
#[must_use]
pub fn form_of(relation: RelationType) -> RelationForm {
    let mut i = 0;
    while i < GRAMMAR.len() {
        if grammar_relation_eq(GRAMMAR[i].relation, relation) {
            return GRAMMAR[i];
        }
        i += 1;
    }
    // Unreachable for the closed enum (every variant is authored) — total fallback, no panic.
    GRAMMAR[0]
}

/// The arity (number of channel operands) of a relation FORM — bounded by `arity_cap`.
#[must_use]
pub fn arity_of(relation: RelationType) -> u8 {
    form_of(relation).arity
}

/// The operand-order convention of a relation FORM (ordered vs symmetric). This is the per-relation-
/// type key the canonical content-key order ([`crate::ordering`]) uses to decide whether to PRESERVE
/// or SORT operand channel keys.
#[must_use]
pub fn order_of(relation: RelationType) -> OperandOrder {
    form_of(relation).order
}

/// True iff this relation FORM's operand positions are symmetric (relabel/sort invariant).
#[must_use]
pub fn is_symmetric(relation: RelationType) -> bool {
    matches!(order_of(relation), OperandOrder::Symmetric)
}

/// Whether every authored form's arity is within the versioned `arity_cap` (NF-3 bound). A total
/// pure check the engine/oracle can assert at grammar-lock.
#[must_use]
pub fn all_arities_within(arity_cap: u32) -> bool {
    let mut i = 0;
    while i < GRAMMAR.len() {
        if u32::from(GRAMMAR[i].arity) > arity_cap {
            return false;
        }
        i += 1;
    }
    true
}

/// The content-free FORM dependency of a relation form in a SPECIFIC operand configuration (AC-P2-01,
/// DECISIONS D-032), keyed on the candidate's OPERAND KINDS — NOT the bare relation-type discriminant
/// (the discriminant-keyed `Requires(Periodic)` SELF-edge is RETIRED, MAJOR-1).
///
/// - If EVERY operand is [`OperandKind::Raw`] the form is a BASE form: [`FormDependency::None`], no
///   prerequisite (depth 0). A base `Periodic` node over a raw observed channel lands here — genuinely
///   reachable, the AC-P2-01 bootstrapping case. (A nullary form — arity 0, no operands — is likewise
///   base: it consumes no derived channel.)
/// - If ANY operand is [`OperandKind::Derived`]`{ producer_depth: d }` the form CONSUMES a channel
///   published by a prior depth-`d` form, so it DEPENDS on that producer:
///   [`FormDependency::DependsOnDepth`]`(max d)` (the deepest producer it consumes). The same
///   `Periodic` discriminant over a derived phase channel is the co-periodic / phase-locked form.
///
/// `relation` is accepted for API symmetry / future per-relation refinement; the current rule is a
/// pure function of the operand kinds (the dependency is structural — a content-free FORM predicate).
/// Total / panic-free (NF-7): a saturating max over a bounded operand slice, no indexing.
#[must_use]
pub fn form_dependency(relation: RelationType, operand_kinds: &[OperandKind]) -> FormDependency {
    let _ = relation; // structural rule is operand-kind-keyed; relation reserved for future refinement.
    let mut deepest: Option<u8> = None;
    let mut i = 0;
    while i < operand_kinds.len() {
        if let OperandKind::Derived { producer_depth } = operand_kinds[i] {
            deepest = Some(match deepest {
                Some(d) => d.max(producer_depth),
                None => producer_depth,
            });
        }
        i += 1;
    }
    match deepest {
        None => FormDependency::None,
        Some(d) => FormDependency::DependsOnDepth(d),
    }
}

/// The required-dependency DEPTH of a relation FORM in a SPECIFIC operand configuration (DECISIONS
/// D-032): the number of dependency EDGES traversed before the form is reachable, keyed on the
/// candidate's OPERAND KINDS — NOT the bare discriminant.
///
/// - all-[`OperandKind::Raw`] operands → **depth 0** (a base form; the bootstrapping periodicity node
///   over a raw channel is reachable at depth 0 with NO prerequisite);
/// - a [`OperandKind::Derived`]`{ producer_depth: d }` operand → **depth `1 + max d`** (one edge onto
///   the deepest producer whose published channel it consumes; e.g. a co-periodic / wave form over a
///   depth-0 base periodicity node's phase channel is depth 1).
///
/// Total / panic-free (NF-7): `saturating_add` over the bounded operand slice; no panic on overflow.
#[must_use]
pub fn form_depth(relation: RelationType, operand_kinds: &[OperandKind]) -> u8 {
    match form_dependency(relation, operand_kinds) {
        FormDependency::None => 0,
        FormDependency::DependsOnDepth(d) => 1u8.saturating_add(d),
    }
}

// ----- AC-P2-12 lattice-symmetry (grammar-lock) -----------------------------------------------

/// The maximum operand fan-out a [`FormConfig`] carries for the lattice-symmetry check — the
/// `arity_cap` ceiling (NF-3), matching [`crate::ordering::MAX_OPERANDS`]. A fixed-size operand-kind
/// array so the rotation search is bounded at the type level (combinatorial blow-up uncompilable).
pub const MAX_CONFIG_OPERANDS: usize = crate::ordering::MAX_OPERANDS;

/// An authored OPERAND-CONFIGURATION over the grammar (DECISIONS D-032): a relation form bound to a
/// concrete tuple of [`OperandKind`]s. The lattice-symmetry property ranges over these — depth now
/// derives from the ACTUAL operand-kind structure (which operand is raw vs derived, at what producer
/// depth), so a channel relabeling genuinely moves the structure (and, in an asymmetric form, the
/// depth). A fixed-size operand array keeps the rotation search bounded (NF-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormConfig {
    /// The relation form (a frozen [`RelationType`]).
    pub relation: RelationType,
    /// The number of significant operand kinds (`<= MAX_CONFIG_OPERANDS`).
    pub n_operands: u8,
    /// The operand kinds in caller order; only `kinds[..n_operands]` are significant.
    pub kinds: [OperandKind; MAX_CONFIG_OPERANDS],
}

impl FormConfig {
    /// The significant operand-kind prefix.
    #[must_use]
    fn operands(&self) -> &[OperandKind] {
        let n = (self.n_operands as usize).min(MAX_CONFIG_OPERANDS);
        &self.kinds[..n]
    }

    /// The dependency depth of THIS configuration via [`form_depth`] over its operand kinds.
    #[must_use]
    fn depth(&self) -> u8 {
        form_depth(self.relation, self.operands())
    }
}

/// The dependency depth of a configuration AFTER a channel-relabeling ROTATION by `shift`: cyclically
/// permute the significant operand positions, then recompute [`form_depth`] over the ROTATED
/// operand-kind structure (NOT a hardwired `≡ depth`, MINOR-2). For an authored configuration the
/// dependency is `1 + MAX producer-depth`, which IS permutation-invariant — so a correct grammar's
/// rotations all match the config depth; but the value is computed from the real rotated structure, so
/// an ASYMMETRIC form (where relabeling which operand is derived changes the depth) is genuinely
/// detected. Total / panic-free (NF-7): bounded array, modular index, no panic.
#[must_use]
fn rotation_depth_structural(config: &FormConfig, shift: u8) -> u8 {
    let n = (config.n_operands as usize).min(MAX_CONFIG_OPERANDS);
    if n == 0 {
        // Nullary form: the only rotation is the identity; depth from the empty operand set.
        return form_depth(config.relation, &[]);
    }
    let s = (shift as usize) % n;
    let mut rotated = [OperandKind::Raw; MAX_CONFIG_OPERANDS];
    let mut i = 0;
    while i < n {
        rotated[i] = config.kinds[(i + s) % n];
        i += 1;
    }
    form_depth(config.relation, &rotated[..n])
}

/// **AC-P2-12 lattice-symmetry assertion (grammar-lock).** Returns `true` iff the AUTHORED grammar's
/// operand-configurations are lattice-symmetric: for EVERY authored configuration, NO channel-
/// relabeling ROTATION reaches it by FEWER dependency edges than the configuration itself — i.e.
/// relabeling channel operands cannot SHORTCUT a configuration's required-dependency depth.
///
/// # Model (DECISIONS D-032 — load-bearing over real operand-kind structure, MINOR-2)
///
/// A configuration binds a tuple of [`OperandKind`]s. A channel-relabeling ROTATION is a cyclic
/// permutation of those operand POSITIONS. Crucially the rotation depth is recomputed from the ACTUAL
/// ROTATED operand-kind structure via [`form_depth`] (NOT a hardwired `rotation_depth ≡ form_depth`).
/// Because the authored dependency is `1 + MAX producer-depth` — permutation-invariant — every
/// rotation of a CORRECTLY-authored configuration recovers the same depth, so the assertion holds; but
/// it would FAIL on a configuration whose depth a relabeling could lower (e.g. a form that consumed
/// only the operand in position 0 — relabeling the derived operand out of position 0 would shortcut
/// its dependency). The guarded counterexample ([`tests::ac_p2_12_assertion_is_non_vacuous`]) supplies
/// exactly such a position-sensitive (asymmetric) depth and proves the check actually FAILS.
///
/// Ranges over [`authored_configs`] (the base raw-operand forms + the depth-1 co-periodic / phase-lock
/// configuration that consumes a derived phase channel). Pure / deterministic: fixed configurations,
/// no RNG, no float, no map iteration.
#[must_use]
pub fn assert_lattice_symmetry() -> bool {
    let configs = authored_configs();
    lattice_symmetric_over(&configs, rotation_depth_structural)
}

/// The authored operand-CONFIGURATIONS the lattice-symmetry assertion ranges over (DECISIONS D-032).
///
/// Each base relation form appears as an all-[`OperandKind::Raw`] configuration (depth 0); the
/// co-periodic / phase-lock configuration is a `Periodic` form consuming a [`OperandKind::Derived`]
/// phase channel published by the depth-0 base periodicity node (depth 1) — the realistic structure
/// the AC-P2-01 dependency is about. The rotation search ranges over the operand positions of each.
#[must_use]
fn authored_configs() -> [FormConfig; 7] {
    let raw = OperandKind::Raw;
    // A base form over raw operands (fill the significant prefix with Raw, pad with Raw).
    let base = |relation: RelationType, n: u8| FormConfig {
        relation,
        n_operands: n,
        kinds: [raw; MAX_CONFIG_OPERANDS],
    };
    // The depth-1 co-periodic / phase-lock configuration: a binary Periodic form whose FIRST operand
    // is the derived phase channel published by the depth-0 base periodicity node, second raw.
    let mut coperiodic_kinds = [raw; MAX_CONFIG_OPERANDS];
    coperiodic_kinds[0] = OperandKind::Derived { producer_depth: 0 };
    let coperiodic = FormConfig {
        relation: RelationType::Periodic,
        n_operands: 2,
        kinds: coperiodic_kinds,
    };
    [
        base(RelationType::None, 0),
        base(RelationType::MonotoneIncreasing, 2),
        base(RelationType::MonotoneDecreasing, 2),
        base(RelationType::Threshold, 2),
        base(RelationType::Conservation, 2),
        base(RelationType::Periodic, 1),
        coperiodic,
    ]
}

/// The lattice-symmetry property, parameterized by a `rotation_depth` function so a test can inject a
/// deliberately-broken (relabel-shortcutting, position-sensitive) rotation-depth and prove the check
/// actually FAILS (non-vacuity). For the authored grammar `rotation_depth = rotation_depth_structural`.
///
/// For each configuration: its `depth`, then every cyclic operand rotation `shift in 0..n_operands` —
/// assert `rotation_depth(config, shift) >= config.depth()`. A `false` means some relabeling reached
/// the configuration along fewer dependency edges.
#[must_use]
fn lattice_symmetric_over(
    configs: &[FormConfig],
    rotation_depth: fn(&FormConfig, u8) -> u8,
) -> bool {
    let mut i = 0;
    while i < configs.len() {
        let config = configs[i];
        let config_d = config.depth();
        // arity 0/1 still has a single (identity) rotation; clamp to ≥1 so the loop runs once.
        let n_rot = config.n_operands.max(1);
        let mut shift = 0u8;
        while shift < n_rot {
            if rotation_depth(&config, shift) < config_d {
                // A relabeling rotation reached the configuration by FEWER edges — symmetry broken.
                return false;
            }
            shift += 1;
        }
        i += 1;
    }
    true
}

/// `RelationType` equality usable in a plain loop (the enum derives `Eq`, but a manual discriminant
/// compare via the relation-type-id documents that ordering is by the FROZEN discriminant order —
/// the relation-type-id basis the canonical content-key order shares).
#[must_use]
fn grammar_relation_eq(a: RelationType, b: RelationType) -> bool {
    crate::ordering::relation_type_id(a) == crate::ordering::relation_type_id(b)
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn grammar_has_one_form_per_relation_type_in_discriminant_order() {
        // The authored grammar covers every frozen RelationType variant exactly once, in the
        // discriminant (= relation-type-id) order pinned by ordering.rs.
        let expected = [
            RelationType::None,
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
            RelationType::Periodic,
        ];
        assert_eq!(GRAMMAR.len(), expected.len());
        for (i, rt) in expected.iter().enumerate() {
            assert_eq!(GRAMMAR[i].relation, *rt, "form {i} is out of order");
            // The relation-type-id equals the array position (discriminant order).
            assert_eq!(
                u32::from(crate::ordering::relation_type_id(*rt)),
                u32::try_from(i).unwrap_or(u32::MAX)
            );
        }
    }

    #[test]
    fn authored_arities_match_the_brief() {
        assert_eq!(arity_of(RelationType::None), 0);
        assert_eq!(arity_of(RelationType::MonotoneIncreasing), 2);
        assert_eq!(arity_of(RelationType::MonotoneDecreasing), 2);
        assert_eq!(arity_of(RelationType::Threshold), 2);
        assert_eq!(arity_of(RelationType::Conservation), 2);
        assert_eq!(arity_of(RelationType::Periodic), 1);
    }

    #[test]
    fn ordered_vs_symmetric_convention_is_per_relation_type() {
        // Co-variations and the gated threshold carry a meaningful operand role → Ordered.
        assert_eq!(
            order_of(RelationType::MonotoneIncreasing),
            OperandOrder::Ordered
        );
        assert_eq!(
            order_of(RelationType::MonotoneDecreasing),
            OperandOrder::Ordered
        );
        assert_eq!(order_of(RelationType::Threshold), OperandOrder::Ordered);
        assert!(!is_symmetric(RelationType::Threshold));
        // Conserved trade-off + single-channel periodicity are relabel-invariant → Symmetric.
        assert_eq!(
            order_of(RelationType::Conservation),
            OperandOrder::Symmetric
        );
        assert_eq!(order_of(RelationType::Periodic), OperandOrder::Symmetric);
        assert!(is_symmetric(RelationType::Conservation));
        assert!(is_symmetric(RelationType::Periodic));
        // The inert placeholder is symmetric (degenerate — binds nothing).
        assert!(is_symmetric(RelationType::None));
    }

    #[test]
    fn all_arities_are_within_the_provisional_arity_cap() {
        // The provisional arity_cap is 4 (ages-constants); every authored form is within it (NF-3).
        let cap = ages_constants::ConstantsTable::provisional().caps.arity_cap;
        assert!(
            all_arities_within(cap),
            "an authored arity exceeds arity_cap"
        );
        // And the maximum authored arity (2) is genuinely below the cap, so the bound is real.
        let max_arity = GRAMMAR.iter().map(|f| f.arity).max().unwrap_or(0);
        assert!(u32::from(max_arity) <= cap);
        // Non-vacuity: a cap below the max authored arity is correctly reported out-of-bound.
        assert!(
            !all_arities_within(1),
            "arity_cap=1 must reject the binary forms"
        );
    }

    #[test]
    fn form_of_is_total_for_every_variant() {
        for rt in [
            RelationType::None,
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
            RelationType::Periodic,
        ] {
            assert_eq!(form_of(rt).relation, rt);
        }
    }

    #[test]
    fn base_periodicity_over_raw_operands_is_depth_0_with_no_prerequisite() {
        // AC-P2-01 BOOTSTRAPPING (D-032): a base periodicity node is a `Periodic` form over a RAW
        // observed channel — all operands Raw → depth 0, NO form-prerequisite. The bug being fixed
        // (MAJOR-1) was that the discriminant-keyed self-edge made this UNREACHABLE; now it is reached.
        let raw_unary = [OperandKind::Raw];
        assert_eq!(
            form_dependency(RelationType::Periodic, &raw_unary),
            FormDependency::None,
            "a base periodicity node over a raw channel has NO prerequisite"
        );
        assert_eq!(
            form_depth(RelationType::Periodic, &raw_unary),
            0,
            "the bootstrapping periodicity node is genuinely reachable at depth 0"
        );
        // Every base form over raw operands is depth-0 / dependency-free (the from-first-principles set).
        let raw_pair = [OperandKind::Raw, OperandKind::Raw];
        for rt in [
            RelationType::MonotoneIncreasing,
            RelationType::MonotoneDecreasing,
            RelationType::Threshold,
            RelationType::Conservation,
        ] {
            assert_eq!(form_dependency(rt, &raw_pair), FormDependency::None);
            assert_eq!(form_depth(rt, &raw_pair), 0);
        }
        // A nullary form (no operands) is also base — depth 0, no prerequisite.
        assert_eq!(
            form_dependency(RelationType::None, &[]),
            FormDependency::None
        );
        assert_eq!(form_depth(RelationType::None, &[]), 0);
    }

    #[test]
    fn coperiodic_over_a_derived_phase_channel_is_depth_1_depends_on_the_prior_periodicity() {
        // AC-P2-01 STRUCTURAL INTENT (D-032): a co-periodic / wave form CONSUMES the derived phase
        // channel published by a prior depth-0 periodicity node, so it sits one dependency edge deeper
        // and DEPENDS on that producer — the SAME `Periodic` discriminant, disambiguated by operand
        // kind (no new variant; the discriminant-keyed self-edge is RETIRED).
        let derived0 = [OperandKind::Derived { producer_depth: 0 }, OperandKind::Raw];
        assert_eq!(
            form_dependency(RelationType::Periodic, &derived0),
            FormDependency::DependsOnDepth(0),
            "a co-periodic form depends on the prior depth-0 periodicity producer"
        );
        assert_eq!(
            form_depth(RelationType::Periodic, &derived0),
            1,
            "the co-periodic / wave form is depth 1 (one edge onto the base periodicity node)"
        );
        // Depth composes: consuming a depth-1 producer's channel yields depth 2 (d+1), proving the
        // dependency is keyed on the producer depth carried by the operand, not the discriminant.
        let derived1 = [OperandKind::Derived { producer_depth: 1 }];
        assert_eq!(
            form_dependency(RelationType::Periodic, &derived1),
            FormDependency::DependsOnDepth(1)
        );
        assert_eq!(form_depth(RelationType::Periodic, &derived1), 2);
        // The dependency takes the MAX producer depth across operands (deepest prerequisite).
        let mixed = [
            OperandKind::Derived { producer_depth: 0 },
            OperandKind::Derived { producer_depth: 2 },
        ];
        assert_eq!(
            form_dependency(RelationType::Conservation, &mixed),
            FormDependency::DependsOnDepth(2)
        );
        assert_eq!(form_depth(RelationType::Conservation, &mixed), 3);
    }

    #[test]
    fn discriminant_keyed_self_edge_is_retired_same_discriminant_two_depths() {
        // MAJOR-1 RESOLUTION: the SAME `Periodic` discriminant is depth-0 over a raw channel AND
        // depth-1 consuming a derived phase channel — disambiguated by OPERAND KIND, not a
        // discriminant-keyed self-edge. (There is no `composed_form_dependency` / `FormDependency::
        // Requires` any more — the self-edge is gone.)
        let raw = form_depth(RelationType::Periodic, &[OperandKind::Raw]);
        let derived = form_depth(
            RelationType::Periodic,
            &[OperandKind::Derived { producer_depth: 0 }],
        );
        assert_eq!(raw, 0);
        assert_eq!(derived, 1);
        assert!(
            raw < derived,
            "the base periodicity is reachable strictly before the co-periodic form"
        );
    }

    // ----- AC-P2-12 grammar-lock: the lattice-symmetry assertion + its NON-VACUITY proof ---------

    #[test]
    fn ac_p2_12_authored_grammar_is_lattice_symmetric() {
        // The load-bearing grammar-lock assertion: the AUTHORED grammar is lattice-symmetric — no
        // form is reachable by fewer dependency edges than its channel-relabeling rotations.
        assert!(
            assert_lattice_symmetry(),
            "AC-P2-12: the authored relation grammar must be lattice-symmetric at grammar-lock"
        );
    }

    #[test]
    fn ac_p2_12_assertion_is_non_vacuous() {
        // NON-VACUITY: the check must actually FAIL on a deliberately-broken (ASYMMETRIC) configuration
        // — one where a channel-relabeling ROTATION reaches the configuration by FEWER dependency edges
        // than the configuration itself.
        //
        // We model the break with a POSITION-SENSITIVE rotation-depth: a form that depends only on the
        // operand in POSITION 0. Rotating the derived phase channel OUT of position 0 makes the form
        // look all-Raw (depth 0) — a relabeling that shortcuts the depth-1 co-periodic form's required
        // dependency edge. That is exactly the AC-P2-12 forbidden shortcut, now expressed over REAL
        // operand-kind structure (not a hardwired depth override).
        fn position0_only_depth(config: &FormConfig, shift: u8) -> u8 {
            let ops = config.operands();
            if ops.is_empty() {
                return 0;
            }
            let s = (shift as usize) % ops.len();
            // Only the operand that lands in position 0 after the rotation contributes its dependency.
            match ops[s] {
                OperandKind::Raw => 0,
                OperandKind::Derived { producer_depth } => 1u8.saturating_add(producer_depth),
            }
        }
        // The depth-1 co-periodic configuration: derived phase channel in position 0, raw in position 1.
        let mut kinds = [OperandKind::Raw; MAX_CONFIG_OPERANDS];
        kinds[0] = OperandKind::Derived { producer_depth: 0 };
        let coperiodic = [FormConfig {
            relation: RelationType::Periodic,
            n_operands: 2,
            kinds,
        }];
        // config depth is 1; the position-0-only depth returns 0 on shift=1 (derived operand rotated
        // out of position 0) → a forbidden shortcut → the check FAILS.
        assert_eq!(coperiodic[0].depth(), 1);
        assert!(
            !lattice_symmetric_over(&coperiodic, position0_only_depth),
            "the lattice-symmetry check MUST fail when a relabeling shortcuts a configuration's depth"
        );
        // Control: the SAME configuration under the CORRECT (structural, MAX-over-operands) rotation-
        // depth PASSES — proving the predicate is not a constant `false`; it distinguishes good/broken.
        assert!(lattice_symmetric_over(
            &coperiodic,
            rotation_depth_structural
        ));
        // And the genuine authored configurations pass too.
        assert!(lattice_symmetric_over(
            &authored_configs(),
            rotation_depth_structural
        ));
    }

    #[test]
    fn rotation_depth_is_computed_from_real_rotated_structure_symmetry_holds() {
        // The structural rotation-depth recomputes form_depth over the ROTATED operand kinds (NOT a
        // hardwired `≡ depth`). For an authored configuration the dependency is `1 + MAX producer-
        // depth` — permutation-invariant — so every rotation recovers the same depth.
        let configs = authored_configs();
        for config in &configs {
            let base_d = config.depth();
            let n_rot = config.n_operands.max(1);
            for shift in 0..n_rot {
                assert_eq!(
                    rotation_depth_structural(config, shift),
                    base_d,
                    "an authored configuration's rotation depth must equal its own depth"
                );
            }
        }
        // The co-periodic configuration genuinely sits at depth 1 (load-bearing structure, not depth 0).
        let coperiodic = configs[6];
        assert_eq!(coperiodic.relation, RelationType::Periodic);
        assert_eq!(coperiodic.depth(), 1);
    }

    // ----- M4 mutation kills (targeted boundary / index-arithmetic pins) --------------------------

    #[test]
    fn all_arities_within_is_a_strict_greater_than_at_the_cap_boundary() {
        // KILLS grammar.rs:270:40 `> -> >=` AND `> -> ==` in `all_arities_within`.
        //
        // The authored arities are {0, 2, 2, 2, 2, 1} — the MAX is exactly 2. At `arity_cap == 2`
        // the check is STRICT-greater: every arity is `<= 2`, NONE is `> 2`, so the cap is met (true).
        //  - `> -> >=`: arity 2 `>= 2` fires → wrongly reports out-of-bound (false).
        //  - `> -> ==`: arity 2 `== 2` fires → wrongly reports out-of-bound (false).
        // Both mutants flip this single assertion. (The pre-existing cap=4 / cap=1 cases never touch
        // the boundary, so they left both alive — a degenerate-fixture miss.)
        assert!(
            all_arities_within(2),
            "arity_cap == max authored arity (2) is met by a STRICT > check"
        );
        // Control off the boundary: cap=3 is comfortably met; cap=1 rejects the binary forms.
        assert!(all_arities_within(3));
        assert!(!all_arities_within(1));
    }

    #[test]
    fn rotation_depth_structural_uses_modular_index_arithmetic_over_real_operands() {
        // KILLS grammar.rs:388:43 `% -> /` AND grammar.rs:388:38 `+ -> *` AND grammar.rs:387:13
        // `< -> <=` in `rotation_depth_structural`.
        //
        // Use a FULL-WIDTH (4-operand) configuration whose deep operand is NOT in position 0, so a
        // broken index map (drop / replicate / OOB) is OBSERVABLE in the recomputed depth.
        //
        // config kinds = [Raw, Derived{3}, Raw, Raw], n = 4. `form_depth` is the MAX producer-depth
        // over the operands → 1 + 3 = 4, and is position-invariant, so a CORRECT cyclic rotation
        // (a permutation) always recovers depth 4. The mutants break the permutation:
        //  - `388:43 % -> /`  with shift=0: index `(i+0)/4 == 0` for all i → every slot reads
        //    kinds[0]=Raw → the deep Derived operand is DROPPED → depth 0 (not 4).
        //  - `388:38 + -> *`  with shift=0: index `(i*0)%4 == 0` for all i → same drop → depth 0.
        //  - `387:13 < -> <=` writes `rotated[4]` (OOB on the size-4 array) → the mutant PANICS,
        //    which cargo-mutants catches as a behavioral change.
        let mut kinds = [OperandKind::Raw; MAX_CONFIG_OPERANDS];
        kinds[1] = OperandKind::Derived { producer_depth: 3 };
        let config = FormConfig {
            relation: RelationType::Conservation,
            n_operands: 4,
            kinds,
        };
        assert_eq!(config.depth(), 4, "1 + max producer-depth (3) = 4");
        // Every cyclic rotation recovers the SAME depth 4 (a permutation preserves the operand MAX).
        for shift in 0..4u8 {
            assert_eq!(
                rotation_depth_structural(&config, shift),
                4,
                "a correct cyclic rotation preserves the depth (mutants drop the deep operand)"
            );
        }
        // Pin the shift=0 identity rotation explicitly (the `% -> /` / `+ -> *` divergence point).
        assert_eq!(
            rotation_depth_structural(&config, 0),
            4,
            "shift=0 is the identity rotation — must read the Derived operand at position 1"
        );
        // A control config whose deep operand IS reached only at a specific rotated position: shift=1
        // moves the position-3 Derived operand to position 2, still a permutation → depth unchanged.
        let mut kinds2 = [OperandKind::Raw; MAX_CONFIG_OPERANDS];
        kinds2[3] = OperandKind::Derived { producer_depth: 2 };
        let config2 = FormConfig {
            relation: RelationType::Conservation,
            n_operands: 4,
            kinds: kinds2,
        };
        for shift in 0..4u8 {
            assert_eq!(rotation_depth_structural(&config2, shift), 3);
        }
    }
}
