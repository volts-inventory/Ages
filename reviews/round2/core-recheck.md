# Core Critic — Round 2 Recheck (narrow verification pass)

Scope: confirm F1–F6 + the standing-relations/moon seam extension are genuinely
closed in REQUIREMENTS.md and introduced no new contradiction. Verified against
the revised doc only.

---

## Bottom line

All six findings (F1–F6) and the seam extension are **resolved**, and each fix is
*stated*, not gestured at. The new language is internally consistent: F1's
step-invariance discipline, F2's refining/bounding steps, and the multi-rate epoch
stepping reinforce rather than conflict with each other, and the standing-relations
accumulator is brought under the same conservation/determinism rules it needed to obey.
No new contradiction found.

Tag: **CORE-R2-RECHECK: CLEAN**

---

## Findings

### F1 — RESOLVED — lines 210–227 (Conservation & contingency)
The step-size-independence invariant is extended **by name** to all three accumulator
classes: the "**leaky-accumulator gates**," the "**soft-hazard integrals** (abiogenesis,
complexity, focal-lineage, and mind-emergence hazards)," and "the **standing-relations**
accumulator between civilization pairs," each "integrated over the step interval by the
**same paired, closed-form discipline** as a conserved flux, including the slow drain
term." Their value is "**invariant to how that span is subdivided**."

The schedule↔gate circularity is explicitly broken (220–227): "the answer at any gate —
*whether* a gate is crossed and the sim-time *at which* it is crossed — does not depend on
the step schedule," the schedule is chosen "from the **committed state at the start of each
step** by a conservative refining rule (a step that would carry an accumulator across its
tipping band is shrunk or bisected until the crossing lands on a step boundary)," and "since
subdividing the interval cannot change the accumulated total, the crossing time and the
crossing answer are both **schedule-independent**." Both halves the prompt demanded (gate-
crossing time AND crossing answer) are named. Genuinely stated.

### F2 — RESOLVED — lines 149–161 (multi-rate stepping)
Onset can no longer be stepped over. A coarse step is forbidden from "**enclosing the onset
of a discrete, state-dependent catastrophe** — an impact or large igneous province firing,
or an epidemic crossing into onset." The scheduler "may fast-forward across a span only when
it can **certify that span contains no scheduled or triggerable discrete event**": seed-
addressed event firing times (impacts, LIPs) are "computed ahead and used as step-boundary
constraints," and density-driven epidemic onset is "bounded by a pre-check on the committed
density aggregate that forces the fine rate before onset." The clinching line: "Any such
pending discrete-event time **bounds the next step — the step lands on or before it** — so
onset is never stepped over." Determinism preserved: "the bounding times are themselves
deterministic functions of committed state."

### F3 — RESOLVED (incidental) / F4 — RESOLVED — lines 1226–1241 (Keep the full range reachable)
The prompt folds F3/F4 into the late-fork width concern (F4's content). Lines 1226–1241
add the two missing mechanisms by name:
- **Own seed-addressed width source per late fork**: "Each such late branch point therefore
  carries its **own stated source of seed-driven width at the fork** — a **seed-addressed
  straddle of the fork's own group-level drivers**" (patchiness/predation, bandwidth×density,
  kin-structure for mind type; body×resource×subgraph for foundation), "drawn at its own
  coordinate so the realized world straddles the driver boundary."
- **Calibration handle**: "the **per-path hazard band centers and widths for mind type and
  foundation are themselves versioned calibration constants**, tuned against the census exactly
  as the physical-gate sensitivities and seed-prior spreads are." Concludes "The parity floors
  are thereby **reachable by construction**." Closes the over-constrained
  parity/width/calibration system the critic flagged.

(F3's keyframe-content concern — whether keyframes snapshot the per-cell knowledge graph —
was not in this recheck's named scope. Lines 1137–1141 still describe keyframes only as "a
complete enough snapshot" without naming the knowledge graph as keyframe content. This is the
weaker, MINOR-graded half of F3 and is unchanged; noted as a remaining open item below, not a
regression.)

### F5 — RESOLVED — lines 27–33 (How it's modeled)
Budget scope is now stated: bounded "**per live civilization** (a small cap...)" AND a
"**global concurrent ceiling** across all civilizations live at once." Retirement/reclaim is
stated: "When a civilization collapses its figures are **retired from the live cast** —
preserved only as record and event entries, never as ongoing individual-tracked state — so
their budget is reclaimed," explicitly avoiding both failure modes (starving late ages /
unbounded swell). Correct.

### F6 — RESOLVED — lines 112–115 (read-old/write-new)
The one-step-lag sentence is present: "every 'produced by one engine, read a second time by a
later engine' coupling — the surface radiation dose produced by climate and read by biology,
the per-cell disease mortality owned by Life and read as a collapse pressure by civilizations
— is likewise a **previous-step read**, so it carries an intrinsic one-step lag... the step is
fine enough in the active epochs where these couplings matter that the lag is immaterial."
Both named couplings (radiation→biology, disease→civ) cited. Correct.

### Seam — RESOLVED — lines 894–911 (Civilizations) + 268–270, 1112–1124 (feed)
**Standing relations**: lines 894–911. It is "a per-civ-pair **standing relations** state...
a **leaky accumulator** that builds from the history of repeated trade-or-war outcomes,"
warming with trade, cooling with conflict, draining toward neutral on lapse. Granularity is
guarded explicitly: "a **group-level aggregate of the pair**, not a per-individual state and
not a new finer granularity: one stance per ordered or unordered pair of civilizations,
accumulated from the binary outcomes the encounter model already produces." It obeys F1: "as
a leaky accumulator it obeys the same **step-size-independence discipline** as the other
accumulators" (cross-referenced from line 214). The existing binary outcome is preserved: "The
binary trade-or-war decision still happens **per encounter**; standing relations is its
**accumulated memory**... it never overrides the per-encounter resource-and-distance reading;
it only tilts it." Bands are renderer-side: "**rivalry**, **neutral**, **trade-partner**,
**alliance**, and '**trade route**'... are **renderer-side, after-the-fact named bands over
the aggregate stance**... **not new typed kernel facts**." Feed exposure: lines 1119–1124 list
"the **standing-relations stance between civilization pairs and its significant changes**" with
stance + change beats and the renderer-side bands.

**Moons**: promoted into the once-per-run world description (268–270: "their count and gross
characteristics part of the **once-per-run world description**... so a planet telling can
report how many moons attend it and what kind") and present in the feed exposes-list (1112–1113:
"the **once-per-run world and planet description** — including the planet's **moon count and the
gross characteristics** of its moons").

Both confirmed. Standing relations introduces no per-individual or finer-than-aggregate state,
and does not break the contact model's binary trade-or-war outcome.

---

## Cross-fix conflict check

- **F1 step-invariance vs F2 refining steps vs multi-rate stepping** — Consistent and mutually
  reinforcing. F1 makes the accumulated total invariant to *how* an interval is subdivided; F2
  makes the schedule *land step boundaries on* event onsets and tipping crossings. Because F1
  guarantees subdivision doesn't move the total, F2's bisecting/shrinking to a boundary changes
  *when the boundary sits*, not *what value is accumulated* — so the refining rule cannot
  reintroduce schedule-dependence. The "step lands on or before" pending events (F2) and "shrunk
  or bisected until the crossing lands on a step boundary" (F1, line 224) use the same boundary-
  alignment idiom. No tension.

- **Standing-relations accumulator vs conservation/determinism rules** — Consistent. The stance
  is *not* a conserved reservoir (it has no mass/energy balance to close); it is an accumulator,
  and it is correctly placed under the *accumulator* invariance clause (line 214), not the flux
  conservation clause. It carries no off-book population — it is derived from already-computed
  binary outcomes and only tilts future encounters, so it touches neither the single population
  sink nor the global-sum discipline. Determinism: it reads previous-step committed state like
  every other civ-engine quantity (the section's standing read-old/write-new rule, 879–884), one
  stance per pair in stable civ-index order. No new randomness. Clean.

- **F5 retirement vs aggregate rule** — Retired figures become "record and event entries, never
  ongoing individual-tracked state," so the live individual-tracked cast stays bounded and the
  aggregate rule is preserved. No conflict.

---

## Remaining / new issues

- **No new contradictions introduced.** Each fix is localized, cross-referenced, and consistent
  with the previously-settled determinism / conservation / aggregate invariants.
- **One pre-existing open item (out of this recheck's named scope):** F3's keyframe-content half
  — keyframes are still described only as "complete enough" (lines 1137–1141) without naming the
  per-cell knowledge graph and worldview/dogmatism trait-frequencies as keyframe content. This is
  the MINOR-graded half of F3 the critic raised; it was not in the F1/F2/F4/F5/F6/seam set this
  pass was asked to close, and nothing in the applied fixes regressed it. Flagged for completeness,
  not counted as a failed re-check item.

---

**CORE-R2-RECHECK: CLEAN**
