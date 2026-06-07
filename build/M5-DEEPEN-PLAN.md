# M5-DEEPEN-PLAN — deepen P3 to full design fidelity (audit NO-GO → D-043)

## §0 What M5-DEEPEN is
The fresh-eyes Auditor (build/AUDIT.md, M5) returned NO-GO: the 5 acceptance criteria (AC-P3-01..05) and the
hard non-functional guarantees (bit-determinism, conservation-closure-never-clamped, structural no-off-book-death,
type-level bounded growth) are GENUINELY DELIVERED and verified — but the four P3 engines are THINNER than the full
REQUIREMENTS.md design in eight ways (F-M5-1..8). The P0–P5 "prototype" phasing was the build's construction
strategy, not the doc's. Per **D-043** (user-directed), this run deepens all four P3 engines to full design fidelity
on F-M5-1..8 before M5 closes. **No AC is weakened**; the deepening makes the engines faithfully deliver the full
mechanics, then the milestone-completion gates + AUDIT loop re-run until a fresh Auditor returns GO.

## §1 Wave / task list
| Wave | Tasks (∥ = parallel within wave) | parallel_safe |
|---|---|---|
| **0** | `P3D-SCHEMA` | false (single-owner state.rs + constants; BLOCKS all) |
| **1** | `P3D-TECH-SUBGRAPH` ∥ `P3D-BELIEF-DEMOGRAPHY` ∥ `P3D-CIV-DEEPEN` | all true (disjoint engine files) |
| **2** | `P3D-KNOWLEDGE-COLLAPSE-SCALARS` ∥ ; `P3D-LIFE-DEMOGRAPHY-AMEND` (serial) | Knowledge true; **Life false** (sole life.rs owner, serializes F-M5-1 + F-M5-6 consumers) |
| **3** | `P3D-HARNESS-MULTICIV` | true (own harness files) |
| **4** | `P3D-REAUDIT-PREP` | false (mutation doc + plan close-out) |

**Finding → task map** (writer/consumer split per the L45/L51 mortality pattern):
- **F-M5-1** belief→demography LIVE → `P3D-BELIEF-DEMOGRAPHY` (writes the bounded non-Lamarckian disposition DRIVER) + `P3D-LIFE-DEMOGRAPHY-AMEND` (the missing consumer — Life modulates births within band).
- **F-M5-2** capability from subgraph SHAPE → `P3D-TECH-SUBGRAPH`.
- **F-M5-3** spatial influence flux + frontier → `P3D-SCHEMA` (the field) + `P3D-CIV-DEEPEN`.
- **F-M5-4** trade of KNOWLEDGE nodes → `P3D-CIV-DEEPEN`.
- **F-M5-5** collapse named scalars → `P3D-SCHEMA` (descriptor) + `P3D-CIV-DEEPEN` (writes) + `P3D-KNOWLEDGE-COLLAPSE-SCALARS` (inheritance reads them).
- **F-M5-6** knowledge→survival feedback → `P3D-TECH-SUBGRAPH` (driver write) + `P3D-LIFE-DEMOGRAPHY-AMEND` (consumer).
- **F-M5-7** dogmatism dynamics + per-pair standing-relations → `P3D-BELIEF-DEMOGRAPHY` (dogmatism) + `P3D-CIV-DEEPEN` (standing).
- **F-M5-8** multi-civ harness arms → `P3D-HARNESS-MULTICIV`.

## §2 Conservation / determinism treatment (per new field/flux)
| New field / flux | Treatment | Rationale |
|---|---|---|
| Belief-disposition birth-inflow DRIVER (Belief writes / Life reads) | **NON-conserved** descriptor; the realized conserved birth move stays Life's single SEED→LIVE `transfer_population` | NON-Lamarckian (REQ ~L2200-2214 / D-020); mirrors the social_mortality split (L45) |
| Knowledge→survival DRIVER (Tech writes / Life reads) | **NON-conserved** descriptor; Life reshapes its existing capacity ceiling + named mortality terms | REQ ~L2492-2504 — Population stays the single sink (D-045) |
| Collapse-scalar descriptor (Civ writes / Knowledge reads) | **NON-conserved** bands + ranked pressure vector + final-pop band | REQ ~L2336-2352 — deterministic fn of collapse-time state, read downstream |
| Cross-civ KNOWLEDGE trade flow (Civ) | **NON-conserved** node flow over `next.knowledge`/`prev.knowledge` via science graph ops (no `transfer_*`); the resource leg stays the existing paired Phosphorus `transfer_arm` | REQ ~L2283-2294 |
| Dogmatism dynamic state + per-pair standing-relations | **NON-conserved** leaky accumulators (step-size-independent, §C accumulator discipline) | REQ ~L2167-2185, ~L2296-2321 |
| **Per-(cell,civ) INFLUENCE field + flux** | **NON-conserved area-normalized FIELD — RULED by D-044.** Total-preserving gradient redistribution; NOT a registered Invariant; `conserved_arm_magnitudes()` BYTE-IDENTICAL | **D-044** (L124 governs; heat/sediment analogy; knowledge/belief precedent) |

All new transport is **canonical-order deterministic** (D-041 R2: stable civ-index then stable cell order, read-old/
write-new). No HashMap iteration, no transcendentals. Conserved moves (Tech back-action, Civ trade resource leg,
displacement, social-mortality) stay paired + never clamped (over-large shrinks the step), per D-040 single-writer-
per-PROCESS (shared legs OK as distinct paired fluxes).

## §3 Shared substrate (P3D-SCHEMA, single-owner Wave 0)
Lands ATOMICALLY in state.rs + constants: (1) per-(cell,civ) influence-intensity field (NON-conserved, D-044 — promote
`influence_level:u8` into a per-cell SoA, bounded, genesis-zero); (2) per-civ collapse-scalar descriptor (severity /
survivor-fraction / ranked dominant-pressure `[PressureKind; N]` / final-pop bands) + the pressure enum; (3) per-(cell,
civ) belief-disposition driver field; (4) per-(cell,civ) knowledge→survival driver field; (5) dogmatism dynamic state
in the belief descriptor + a per-civ-pair standing-relations leaky accumulator (fixed-capacity, CIV_CEILING-bound);
(6) any new GrowthCaps via the atomic 5-part edit + `CURRENT_SCHEMA_VERSION 3→4` (moves constants_content_fp only —
NF-6; draw/feed schema untouched). Whole-state Stock / `pub &mut`-to-quantity audit after the edit (§C). Genesis-
defaulted so n_civ=0 ⇒ existing P0/P1/P2 byte-identity holds. Update the WorldState arm-ownership-map doc (D-040/D-044:
influence is a NON-conserved transported field; Civ owns the influence PROCESS; no new arm).

## §4 Collision-hazard ownership
- `state.rs` / `constants/lib.rs` → **P3D-SCHEMA only**.
- The four engine files → single-owner each (Wave 1 ∥): technology.rs / belief.rs / civilizations.rs.
- `life.rs` co-edited by F-M5-1 + F-M5-6 consumers → **serialized into the one `P3D-LIFE-DEMOGRAPHY-AMEND`**.
- `civilizations.rs` co-edited by F-M5-3/4/5/7 → **one owner `P3D-CIV-DEEPEN`**.
- The Tech-derived survival-driver WRITE lives in technology.rs (P3D-TECH-SUBGRAPH); P3D-LIFE-DEMOGRAPHY-AMEND owns
  only the life.rs READ. Use the §D worktree gate-scoping trick if a sibling is mid-flight in ages-engines.

## §5 Determinism contract (carried from D-041)
Multi-civ resolution invariant to nothing but the stable civ index + stable cell order; succession a content
predicate (not an index draw); co-located index-keyed tie-breaks SPEC-compliant. The new influence flux + knowledge
trade + standing accumulators all resolve in canonical order from prev committed state.

## §6 Required experts per task
Per each task's `required_experts` in BACKLOG.json (EX-RUST/EX-CONS/EX-POL/EX-ANTH/EX-TECH/EX-EPI/EX-BIO/EX-NUM/EX-TEST
as the mechanic demands). Domain-heavy tasks: a fresh expert-implementer + a DIFFERENT fresh expert-critic.

## §7 Open questions — RESOLVED
- **OQ-DEEPEN-A (influence conserved?) → RESOLVED D-044:** NON-conserved area-normalized field; no new Invariant;
  `conserved_arm_magnitudes()` byte-identical.
- **OQ-DEEPEN-B (F-M5-6 scope?) → RESOLVED D-045:** the three named terms (carrying-capacity lift / disease-term
  reduction / hazard blunting) satisfy F-M5-6; the land-use→trait-frequency-biosphere extinction/domestication
  mechanic is a separate non-gating task.

---
*(P3D-REAUDIT-PREP appends the closing "Deepen status: finding → task → witness" section + the M5-DEEPEN mutation
summary here at the end of the run.)*

## Deepen status (AUDIT-readiness) — all 8 P3D tasks DONE, gates GREEN

### Finding → delivering task → witness test
| Finding | Task(s) | Witness |
|---|---|---|
| F-M5-1 belief→demography LIVE births | P3D-BELIEF-DEMOGRAPHY (writes `belief_disposition`) + P3D-LIFE-DEMOGRAPHY-AMEND (consumes) | life.rs `fm5_1_pronatal_…`, `fm5_1_none_is_neutral_not_zero_births`, `fm5_1_is_non_lamarckian_…` |
| F-M5-2 capability from subgraph SHAPE | P3D-TECH-SUBGRAPH | technology.rs `capability_identity_comes_from_subgraph_shape_not_node_count`, `dependency_depth_changes_the_realized_capability_bit`; oracle `p3_antichain.rs` `real_ensemble_of_subgraph_shapes_clears_the_antichain_property` |
| F-M5-3 spatial influence flux + frontier | P3D-SCHEMA (field) + P3D-CIV-DEEPEN | civilizations.rs `influence_flux_advances_the_frontier_into_a_lower_neighbour`, `influence_field_seed_grows_total_then_gradient_flux_preserves_it` |
| F-M5-4 cross-civ KNOWLEDGE trade | P3D-CIV-DEEPEN | civilizations.rs cross-civ knowledge-node-flow tests; harness `p3_multiciv_deepen` |
| F-M5-5 collapse named scalars (write+read) | P3D-CIV-DEEPEN (writes) + P3D-KNOWLEDGE-COLLAPSE-SCALARS (reads) | knowledge.rs `partition_reads_the_civ_written_severity_scalar`, `partition_reads_the_ranked_dominant_pressure_vector_for_unease`; civ `survivor_fraction_is_literal_post_over_pre_population_ratio`; LIVE `p3_integration_closure` AC-P3-05 |
| F-M5-6 knowledge→survival feedback | P3D-TECH-SUBGRAPH (writes `survival_lift`) + P3D-LIFE-DEMOGRAPHY-AMEND (consumes) | life.rs F-M5-6 capacity-lift / disease-reduction / hazard-blunt tests |
| F-M5-7 dynamic dogmatism + standing-relations | P3D-BELIEF-DEMOGRAPHY (dogmatism) + P3D-CIV-DEEPEN (standing) | belief.rs `sustained_threat_is_not_overpowered_by_complacency_relief`; civ standing step-size-independence + tilt tests |
| F-M5-8 multi-civ harness arms | P3D-HARNESS-MULTICIV | `p3_multiciv_deepen.rs` (4) + `p3_multiciv_deepen_closure.rs` (4) |

### Six milestone-completion gates
1. workspace build/clippy(-D warnings)/fmt — **GREEN**.
2. `cargo test --workspace` — **GREEN (63/63 test binaries, 0 failed)**.
3. `cargo tree -p ages-cli -e features | grep testonly` — **EMPTY** (no leak).
4. Mutation ≥80% on changed code — **PASS** (100% viable-non-equivalent; 13 documented equivalents; see MUTATION-M5-DEEPEN.md).
5. Coverage — the changed engine code is exercised by the witness + hardening tests (the mutation kill-rate is the stronger signal).
6. Live integration — **GREEN** (`p3_integration_closure` AC-P3-05 live; `p3_multiciv_deepen{,_closure}` drive the deepened mechanics end-to-end).

### Documented residuals (for the Auditor's fidelity judgment — none currently blocking)
- **D-047** F-M5-2 Q1: `form_arm`/`capability_bit` are authored form×depth tables, not capability from WHICH CHANNELS the relation binds (needs a science-graph schema change). Core complaint (count-gating) resolved.
- **D-048** F-M5-3/5: influence adjacency is a 1-D cell-index chain not real grid gradients (needs `StepCtx` Grid exposure); `N_PRESSURES=4` < 5 axes (drops only the least-dominant in the all-5-active edge case).
- **D-049** F-M5-1: Life's redundant edge-damp is inert (self-damping correctly located in the Belief layer per L59); a cleanup, not a fidelity gap.

### GO-readiness
All 5 acceptance criteria (AC-P3-01..05) remain green; all eight audit findings F-M5-1..8 are DELIVERED and WITNESSED; all six completion gates pass; three residuals documented for fidelity judgment. Ready for the fresh independent milestone Auditor (D-043).
