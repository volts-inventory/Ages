# Determinism & Reproducibility — Sanity Recheck

## Bottom line

The revision closes the over-claim cleanly. The determinism promise is now honest and
achievable as written: the load-bearing guarantee is explicitly **scoped per build, platform,
and version** ("same binary, same machine class, same version of the math and constants yields
a bit-identical history"), absolute cross-machine bit-identity is **explicitly disclaimed** with
the floating-point reasons named, and fixed-point durable state is named as a deliberately
unadopted escape hatch should cross-machine portability ever be required. The two unspecified
gaps from the prior critique are both filled: randomness is now a **stateless, coordinate-addressed
generator** keyed by (seed, version, tick/sub-step, engine, cell/civ, purpose) with the
add/remove/reorder-a-draw-perturbs-nothing property stated outright, and micro-level
**aggregation/iteration order is pinned** across cell loops, flux reductions, global sums,
neighbor loops, cross-population exchange, multi-civ/institution iteration, and hypothesis-search
tie-breaks, with parallelism required to match the serial canonical order. The conservation
tolerance is now unambiguously a **read-only validation assertion** that may never clamp, rescale,
or redistribute. The record header carries seed + all constants + version/build/platform
fingerprint and is the complete and only source of run-determining inputs, with reproduce
(per-build/platform/version) and re-render (deterministic-by-construction) kept distinct and the
bit-identity cross-check correctly defined as same-build/same-machine-class. No lingering
contradiction was found, including in Vision and Non-goals.

## Checklist

- **Exact-reproducibility promise scoped per build/platform/version (+ fixed-point fallback noted)** —
  RESOLVED. Lines 155–165: guarantee "scoped per build, platform, and version"; "Absolute
  cross-machine bit-identity is *not* promised" with compiler/SIMD/libm-ULP rationale; fixed-point
  named as a stated, unadopted escape hatch. Record section (966) and Non-goals (1008–1009) are
  consistent — Non-goals now reads "same world and same seed always produce the same history," the
  softened high-level form, with no surviving "bit-identical across any machine" wording anywhere.

- **Stateless, coordinate-addressed RNG keyed by (seed, version, tick/sub-step, engine, cell/civ,
  purpose)** — RESOLVED. Lines 140–145: "no shared global mutable RNG stream"; every draw a pure
  function of the full address tuple; explicit "adding, removing, or reordering a draw in one engine
  perturbs no other engine's values"; framed as the completion of read-old/write-new.

- **Aggregation/iteration order pinned (cell loops, flux reductions, global sums, multi-civ/
  institution, hypothesis-search tie-breaks)** — RESOLVED. Lines 146–153: canonical cell-index order
  for cell loops and global sums; fixed neighbor order for flux loops; stable population order for
  HGT and knowledge/belief spread; stable index and category order for multi-civ and institutions;
  stable candidate index for hypothesis enumeration and score ties; parallelism must use
  deterministic partitioning matching the serial canonical order.

- **Conservation tolerance is read-only validation, not renormalization** — RESOLVED. Lines 181–193:
  "exact by construction" via paired debit/credit; the documented-tolerance check is "a read-only
  validation assertion" that "may never clamp, rescale, or redistribute a residual," with the
  order-dependence reasoning stated. Overshoot handled upstream by step shrink (admissibility), not
  clamping.

- **Determinism scoped per version; header carries seed + constants + version/build/platform
  fingerprint; reproduce vs re-render coherent** — RESOLVED. Lines 957–972: reproduce is
  per-build/platform/version, re-render is deterministic-by-construction (lossless record + fixed-order
  template/grammar pass), header is "the complete and only source of run-determining inputs" with a
  version/build/platform fingerprint, and the bit-identity cross-check is defined as a re-run on the
  same build and machine class — making the guarantee auditable rather than asserted.

## Remaining risks

- Minor / non-blocking: correctness now rests on engineering follow-through the doc cannot itself
  enforce — the per-build determinism still presupposes the build actually pins reassociation/FMA
  and the libm so that even *same-build* runs are bit-stable. The doc scopes the promise correctly
  but does not (and at requirements altitude need not) mandate the compiler flags; this is an
  implementation obligation to carry forward, not a contradiction in the spec.
- The header is required to be "complete and only" but is not enumerated as a closed list. Acceptable
  at this altitude; worth a concrete checklist when the constants are fixed.

No over-claims or contradictions remain. The promise is honest and achievable as written.
