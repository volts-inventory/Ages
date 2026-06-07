//! The M6/P4 SPLIT-VERSION-GATE proof (P4-RENDER-GATE-PROTO, Wave 0, NF-6).
//!
//! Drives the PUBLIC `ages-world` / `ages-constants` API STANDALONE (no engine run, no real render
//! payload) over SYNTHETIC hand-built [`Header`]s, proving the re-render vs reproduce admission split
//! BEFORE any M6 payload churn. Each acceptance criterion is paired with a NON-VACUITY control (the
//! sibling that WOULD admit/refuse the other way), per the harness standard (LEARNINGS §E).
//!
//! AXIS ISOLATION (the reason the proto exists): `ages-constants` serialises `feed_schema_version`
//! INTO `constants_content_fp`, so bumping a schema axis THROUGH the table would move multiple axes at
//! once (the D-054 coupling, fixed later in Wave 1). To perturb EXACTLY ONE axis we set the header's
//! own axis FIELD directly (the `Header` fields are `pub`) — the same technique the in-tree
//! `feed_schema_bump_perturbs_render_but_not_reproduce` test uses (`crates/world/src/header.rs`). This
//! synthetic isolation is precisely what this proto de-risks; the real-constructor proof is D-054's
//! AC-D054-01 in Wave 1.
// Domain jargon (NF-6, AC-P4-*, render_key/reproduce_key, feed-schema, ...) floods `doc_markdown` in
// this doc-heavy harness test; a file-scoped allow is cleaner than backticking every prose token
// (LEARNINGS §D — each integration-test file is its own crate root, allow placed after the `//!` doc
// and before any `use`).
#![allow(clippy::doc_markdown)]

use ages_constants::ConstantsTable;
use ages_harness_render::{render_admits, reproduce_admits};
use ages_world::Header;

/// A synthetic base header (seed + provisional constants + unit radius) — the starting point every AC
/// perturbs along exactly ONE axis via a direct `pub` field set.
fn base_header() -> Header {
    Header::new(
        0x0A6E_5EED_F00D_CAFE_u64,
        ConstantsTable::provisional(),
        1.0,
    )
}

// ===================================================================================================
// AC-1 — re-render SURVIVES a draw-schema bump (a draw bump does not block re-render)
// ===================================================================================================

#[test]
fn re_render_survives_a_draw_schema_bump() {
    // AC-P4-01: a sibling header identical EXCEPT draw_schema_version = D+1 has the SAME render_key
    // (re-render still admits) but a DIFFERENT reproduce_key (reproduce would re-gate). Isolate the
    // draw axis by setting the field directly (the table-coupling would otherwise move feed too).
    let base = base_header();
    let mut sibling = base.clone();
    sibling.draw_schema_version = sibling.draw_schema_version.wrapping_add(1);

    // Re-render gates ONLY on the feed axis → render_key is UNCHANGED by the draw bump.
    assert_eq!(
        base.render_key(),
        sibling.render_key(),
        "a draw-schema bump MUST NOT move render_key (re-render still admits)"
    );
    assert!(
        render_admits(&sibling, base.render_key()),
        "re-render of the draw-bumped sibling still admits against the base render key"
    );

    // Reproduce gates on the full triple → the draw bump DOES move reproduce_key.
    assert_ne!(
        base.reproduce_key(),
        sibling.reproduce_key(),
        "a draw-schema bump MUST move reproduce_key (reproduce re-gates)"
    );
}

// ===================================================================================================
// AC-2 — re-render REFUSES a feed-schema bump (the version gate, as a returned VALUE, NF-7)
// ===================================================================================================

#[test]
fn re_render_refuses_a_feed_schema_bump() {
    // AC-P4-01 / NF-6: a header with feed_schema_version = V+1 has a DIFFERENT render_key, so render
    // admission returns FALSE — version-gated as a VALUE, never a panic (NF-7). The matching record
    // is the non-vacuity control (admission TRUE).
    let build_render_key = base_header().render_key(); // the building binary's feed/projection version V

    let matching = base_header(); // feed_schema_version = V
    let mut bumped = base_header();
    bumped.feed_schema_version = bumped.feed_schema_version.wrapping_add(1); // V+1, feed axis ONLY

    // The bumped record's render_key differs → render_admits is a returned `false` (NF-7).
    assert_ne!(
        bumped.render_key(),
        build_render_key,
        "a feed-schema bump MUST move render_key"
    );
    assert!(
        !render_admits(&bumped, build_render_key),
        "re-render of the feed-bumped record is REFUSED (a returned false, never a panic)"
    );
    // Control: the matching record still admits (proves the gate is not vacuously always-refuse).
    assert!(
        render_admits(&matching, build_render_key),
        "re-render of the matching-feed record still admits"
    );
}

// ===================================================================================================
// AC-3 — reproduce MIRRORS: admits a feed-only bump, refuses a reproduce-axis bump; keys disjoint
// ===================================================================================================

#[test]
fn reproduce_admits_a_feed_only_bump_but_refuses_a_reproduce_axis_bump() {
    // AC-P4-02 / NF-6: reproduce_key EXCLUDES feed, so a feed-only delta leaves reproduce admission
    // TRUE; a draw / constants / build delta makes it FALSE.
    let build_reproduce_key = base_header().reproduce_key();

    // Feed-only bump: reproduce_key UNCHANGED → reproduce still admits.
    let mut feed_only = base_header();
    feed_only.feed_schema_version = feed_only.feed_schema_version.wrapping_add(1);
    assert_eq!(
        feed_only.reproduce_key(),
        build_reproduce_key,
        "a feed-only bump MUST NOT move reproduce_key"
    );
    assert!(
        reproduce_admits(feed_only.reproduce_key(), build_reproduce_key),
        "reproduce admits a feed-only bump (feed is excluded from reproduce_key)"
    );

    // Each reproduce axis delta makes reproduce admission FALSE (the mirror refusal).
    for perturb in [
        perturb_draw as fn(&mut Header),
        perturb_constants_fp,
        perturb_build_fp,
    ] {
        let mut h = base_header();
        perturb(&mut h);
        assert_ne!(
            h.reproduce_key(),
            build_reproduce_key,
            "a reproduce-axis delta MUST move reproduce_key"
        );
        assert!(
            !reproduce_admits(h.reproduce_key(), build_reproduce_key),
            "reproduce REFUSES a reproduce-axis mismatch (a returned false, never a panic)"
        );
    }
}

#[test]
fn the_two_gate_keys_share_no_field() {
    // NF-6 structural: a render_key change (feed) does not move reproduce_key, and a reproduce_key
    // change (constants / draw / build) does not move render_key — so the gate cannot be conflated.
    let base = base_header();
    let (repro0, render0) = (base.reproduce_key(), base.render_key());

    // Move the render axis (feed) → render_key changes, reproduce_key does NOT.
    let mut feed = base.clone();
    feed.feed_schema_version = feed.feed_schema_version.wrapping_add(1);
    assert_ne!(render0, feed.render_key(), "feed bump moves render_key");
    assert_eq!(
        repro0,
        feed.reproduce_key(),
        "feed bump leaves reproduce_key untouched (no shared field)"
    );

    // Move each reproduce axis → reproduce_key changes, render_key does NOT.
    for perturb in [
        perturb_draw as fn(&mut Header),
        perturb_constants_fp,
        perturb_build_fp,
    ] {
        let mut h = base.clone();
        perturb(&mut h);
        assert_ne!(
            repro0,
            h.reproduce_key(),
            "reproduce-axis bump moves reproduce_key"
        );
        assert_eq!(
            render0,
            h.render_key(),
            "reproduce-axis bump leaves render_key untouched (no shared field)"
        );
    }
}

// ===================================================================================================
// Single-axis perturbations — each sets exactly ONE `pub` header field directly (axis isolation).
// ===================================================================================================

/// Perturb reproduce axis 1 (draw-schema version) only.
fn perturb_draw(h: &mut Header) {
    h.draw_schema_version = h.draw_schema_version.wrapping_add(1);
}

/// Perturb reproduce axis 2 (constants-content fingerprint) only.
fn perturb_constants_fp(h: &mut Header) {
    h.constants_content_fp ^= 0xFFFF;
}

/// Perturb reproduce axis 3 (build/platform fingerprint) only.
fn perturb_build_fp(h: &mut Header) {
    h.build_platform_fp ^= 0xFFFF;
}
