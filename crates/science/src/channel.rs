//! Derived channels (M4/P2, DECISIONS D-031) — PRE-DECLARED doc-only stub (P2-SCHEMA).
//!
//! Owns the derived-channel lifecycle: a confirmed hypothesis node may PUBLISH a derived measurement
//! channel ([`ages_world::DerivedChannel`], carrying its publishing [`ages_world::NodeId`] + a
//! [`ages_world::ChannelState`] lifecycle), bounded by `ages_constants::GrowthCaps::max_channels`. A
//! channel names its source node + lifecycle, never a true reading (anti-omniscience). The channel
//! logic lands in the P2-GATE task (Wave 2); this scaffold carries NO logic.
