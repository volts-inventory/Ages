// Human-readable NAMES for the realized technology capabilities a civilization holds.
//
// MIRRORS the encoding in crates/engines/src/technology.rs (`capability_bit`). The kernel
// deliberately has NO authored tech tree — "combustion is not a menu entry". A capability is an
// emergent bit whose identity is a content-free reduction of the confirmed knowledge subgraph's
// SHAPE into the versioned basis:
//
//     bit = (form_id * DEPTH_BANDS + depth_band) * CHANNEL_BUCKETS + channel_bucket
//         = (form_id * 3       + depth_band) * 2             + channel_bucket
//
// with form_id the RelationType discriminant of the confirmed relation's canonical grammar form
// (None=0, MonotoneIncreasing=1, MonotoneDecreasing=2, Threshold=3, Conservation=4, Periodic=5 —
// crates/world/src/arena.rs), depth_band in 0..3 (foundational / applied / advanced), and
// channel_bucket in 0..2 (which observed channel-domain the relation binds).
//
// Because the encoding is invertible, a bit decodes back to (form, depth, channel) EXACTLY — so a
// name is not invented fiction but a faithful description of what the civilization actually
// understands. Which VOCABULARY renders those coordinates is a LINEAGE (see lineages.ts): the same
// Threshold@band1 bit is "metallurgy & kilns" on the terran road and "sonolithic lattice-fusing"
// on the resonant one. The default here stays terran, so existing callers are unchanged.

import {
  decodeCapabilityBit,
  lineage,
  TECH_CAPABILITY_BASIS,
  type LineageId,
} from "./lineages";

export { listCapabilityBits, TECH_CAPABILITY_BASIS } from "./lineages";

/**
 * The human name of a realized capability bit under a lineage's vocabulary (default terran),
 * derived faithfully from what the civilization actually understands (the relation FORM × depth ×
 * bound channel). Out-of-basis bits fall back to a generic phrase so the function is total.
 */
export function capabilityName(bit: number, id: LineageId = "terran"): string {
  if (bit < 0 || bit >= TECH_CAPABILITY_BASIS) return "an emergent technique";
  const { form, band, channel } = decodeCapabilityBit(bit);
  return lineage(id).names[form]?.[band]?.[channel] ?? "an emergent technique";
}

/** A short description of the KIND of law a capability rests on (the form), for tooltips. */
export function capabilityKind(bit: number, id: LineageId = "terran"): string {
  if (bit < 0 || bit >= TECH_CAPABILITY_BASIS) return "an emergent regularity";
  return lineage(id).formKind[decodeCapabilityBit(bit).form] ?? "an emergent regularity";
}
