# Ages

A deterministic, offline, terminal-based simulator of a single planet across deep
time — from accretion through interior, climate, geology, the origin and evolution
of life, senses and minds, science, belief, and civilizations — rendered as a live
dashboard and as prose tellings. No machine learning, no network, no external
services: every world and every history is a reproducible function of a seed and a
set of versioned run constants.

This repository is a **build-documentation package**. It contains no application
code yet; it is the complete, self-consistent specification and plan to build from.

## The package

Read in this order:

1. **[`REQUIREMENTS.md`](./REQUIREMENTS.md)** — the conceptual specification: the
   vision, the modelling scope and granularity (aggregate, per-cell, deterministic),
   the cross-cutting disciplines (conservation, the fixed twelve-engine evaluation
   order, read-old/write-new, multi-rate epoch stepping), and every engine from the
   star down to civilizations, plus the record/feed the simulation exposes and the
   outcome distribution it must hit. The single source of truth — everything else
   derives from it.

2. **[`docs/engine-diagram.md`](./docs/engine-diagram.md)** — a one-page view of the
   twelve engines in canonical evaluation order, the quantity each owns and hands
   downstream, and the **feedback back-edges** (every cross-engine coupling, framed
   as previous-step reads). The fastest way to see how the whole system is wired.

3. **[`docs/architecture-build-plan.md`](./docs/architecture-build-plan.md)** — a
   staff-level architecture and phased build plan derived strictly from the spec:
   recommended runtime, the kernel shape that enforces determinism and conservation,
   the science data-model, the calibration harness, and the build phases.

4. **[`REQUIREMENTS-TUI.md`](./REQUIREMENTS-TUI.md)** — requirements for the live
   terminal dashboard and the prose storyteller (streaming narrator + replay), which
   consume the simulation's event feed without mutating it. Includes the row/column
   layout budget, the map encoding, the keybindings, and the narrator's canonical
   formatting contract.

## The non-negotiables

Any implementation must preserve, end to end:

- **Determinism.** Same seed + same run constants, on the same build/platform/version
  ⇒ the same world, the same history, the same narration. Re-rendering a stored record
  is deterministic by construction.
- **Conservation.** Every flux is a paired debit/credit on a mass-closed reservoir;
  every source and sink is declared and folded into a stated invariant; nothing
  conserved is created or destroyed off-book.
- **Aggregate granularity.** State is per-cell aggregate or once-per-run world
  description — never per-individual.
- **Composition discipline.** A fixed inter-engine evaluation order plus
  read-old/write-new makes every mutual coupling order-independent; new couplings
  enter as previous-step reads, never as same-step mutual dependence.
- **The full range stays reachable.** The spec's outcome distribution — including the
  spectacular extremes — is a requirement, not an aspiration.
