//! The SPECIES CARD pane (P-2 / P-3 / P-4) — the dominant / focal species description, rendered as a
//! `Vec<String>` the compositor blits into the species region.
//!
//! # What it shows (P-2 / P-3)
//!
//! The dominant / focal species: cognition topology + tier; primary sense + primary manipulation mode;
//! lifespan + sociality tier + communication tier + biochemistry; and habitat / preferred terrain. The
//! human-facing "tier" categories are renderer-side TEMPLATED views over the feed's group-level
//! aggregate state (P-3) — they are NOT assumed to arrive as discrete typed kernel facts (N-9). The ONE
//! exception is the development-"character" / archetype label, which is a CORE-EMITTED record field
//! printed VERBATIM via [`ages_tellings::archetype_label_text`] (N-9a); an UNRECOGNIZED label STILL
//! prints (its raw id surfaced — D-4(a) forward-compat).
//!
//! # The P-4 placeholder
//!
//! When the world is sterile / dead and NO species arose (the latest keyframe carries no biosphere
//! lineages, or there is no keyframe yet), the card shows the `"no inhabitants arose"` line over the
//! planet / biosphere state rather than a blank or placeholder-less card (P-4). It is NEVER blank.
//!
//! # Display-only (G-7)
//!
//! Pure VIEW: numbers pass through [`crate::fmt_num`] (byte-stable, locale-independent) and nothing
//! feeds back into the world. Both cards stay static for the run (P-3).

use ages_tellings::archetype_label_text;
use ages_tellings::feed_read::{CellBiosphereRenderView, EventView, FeedWindow, LineageRenderView};

use crate::fmt_num::{format_whole, round_half_even};

/// The exact P-4 line shown when the world is sterile and no species arose. The card prints this OVER
/// the planet / biosphere state rather than a blank card (P-4) — the wording matches the requirement.
pub const NO_INHABITANTS: &str = "no inhabitants arose";

/// Render the multi-line SPECIES CARD (P-2 / P-3) for the dominant / focal species of the most recent
/// keyframe in `window`. When the world is sterile (no biosphere lineages / no keyframe), returns the
/// P-4 placeholder ([`render_no_inhabitants`]) instead of a blank card.
///
/// The development-character / archetype label is read VERBATIM from the most recent [`EventView::Beat`]
/// in the window (N-9a) via [`ages_tellings::archetype_label_text`] — an unrecognized id still prints
/// (D-4(a)). All other lines are templated tier views (P-3) over the dominant lineage's group-level
/// aggregates (trophic level, population, trait distribution) read from the keyframe biosphere.
///
/// Deterministic: identical `window` ⇒ identical lines.
#[must_use]
pub fn render_species_card(window: &FeedWindow) -> Vec<String> {
    let Some(dominant) = dominant_lineage(window) else {
        return render_no_inhabitants();
    };
    let archetype = latest_archetype_label(window);
    species_card_lines(&dominant, &archetype)
}

/// The P-4 placeholder card: the `"no inhabitants arose"` line plus a short framing line, so a sterile
/// world's species region is never blank (P-4). Returned as a `Vec<String>` like the live card.
#[must_use]
pub fn render_no_inhabitants() -> Vec<String> {
    vec!["SPECIES".to_string(), NO_INHABITANTS.to_string()]
}

/// The dominant lineage of the most recent keyframe: the FILLED biosphere slot whose `.slot` matches its
/// cell's `focal_lineage`, picking the cell with the greatest producer + heterotroph biomass as the
/// world's focal cell. `None` when the window holds no keyframe OR no cell carries any standing lineage
/// (a sterile world → the P-4 path). Deterministic: a left fold over the file-order biosphere `Vec`,
/// ties broken by the FIRST cell encountered (stable).
fn dominant_lineage(window: &FeedWindow) -> Option<LineageRenderView> {
    let EventView::Keyframe { render_state, .. } = window.latest_keyframe()? else {
        return None;
    };
    let mut best: Option<(&CellBiosphereRenderView, f64)> = None;
    for cell in &render_state.biosphere {
        if cell.slots.is_empty() {
            continue;
        }
        let biomass = cell.producer_biomass + cell.heterotroph_biomass;
        match best {
            // Strictly-greater keeps the FIRST cell on a tie (stable, deterministic).
            Some((_, best_biomass)) if biomass <= best_biomass => {}
            _ => best = Some((cell, biomass)),
        }
    }
    let cell = best?.0;
    // The cell's focal slot is the one whose ORIGINAL committed index equals `focal_lineage`
    // (M75-SPARSE-BIOSPHERE: slots are SPARSE, so LOOK UP the slot, never index by position). Fall back
    // to the first filled slot if the focal index was not retained in the sparse projection.
    cell.slots
        .iter()
        .find(|s| s.slot == cell.focal_lineage)
        .or_else(|| cell.slots.first())
        .cloned()
}

/// The development-character / archetype label of the most recent [`EventView::Beat`] in the window,
/// rendered VERBATIM (N-9a) via [`ages_tellings::archetype_label_text`]. An UNRECOGNIZED id still
/// produces a string (`"unrecognized archetype (0x….)"` — D-4(a)). When the window holds NO beat yet,
/// returns a neutral `"(undescribed)"` so the field is present rather than empty.
fn latest_archetype_label(window: &FeedWindow) -> String {
    // `FeedWindow::events()` yields oldest→newest and is NOT a `DoubleEndedIterator`, so take the LAST
    // matching beat (the most recent) via `.last()` rather than `.rev().find_map(...)`.
    let latest = window
        .events()
        .filter_map(|e| match e {
            EventView::Beat { archetype_label } => Some(*archetype_label),
            _ => None,
        })
        .last();
    match latest {
        Some(label) => archetype_label_text(label).into_owned(),
        None => "(undescribed)".to_string(),
    }
}

/// Assemble the P-2 / P-3 card body from the dominant lineage's aggregates + the VERBATIM archetype
/// label. The tier strings are TEMPLATED views (P-3) over group-level aggregate state, NOT kernel facts.
fn species_card_lines(dominant: &LineageRenderView, archetype: &str) -> Vec<String> {
    vec![
        // Header line + the VERBATIM development-character / archetype label (N-9a).
        format!("SPECIES — {archetype}"),
        // Cognition topology + tier (P-2) — a templated tier view over the trait distribution.
        format!(
            "cognition: {}  sense: {}",
            cognition_tier(dominant),
            sense_mode(dominant),
        ),
        // Lifespan + sociality + communication + biochemistry (P-2) — templated tier views (P-3).
        format!(
            "sociality: {}  comms: {}  biochem: {}",
            sociality_tier(dominant),
            communication_tier(dominant),
            biochemistry(dominant),
        ),
        // Habitat / preferred terrain (P-2) + the group-level standing population (read from the feed).
        format!(
            "habitat: {}  population: {}",
            habitat(dominant),
            format_whole(dominant.population),
        ),
    ]
}

/// A coarse trait-distribution magnitude in `[0, 1]` for tier-banding — the mean of the lineage's trait
/// vector (or `0.0` for an empty basis). Deterministic + panic-free (no division by zero, D-4).
fn trait_magnitude(lineage: &LineageRenderView) -> f64 {
    if lineage.traits.is_empty() {
        return 0.0;
    }
    let sum: f64 = lineage.traits.iter().copied().sum();
    #[allow(clippy::cast_precision_loss)]
    let count = lineage.traits.len() as f64;
    sum / count
}

/// Map a `[0, 1]` magnitude to a coarse qualitative TIER label (a templated P-3 view; deterministic
/// band edges, no float-format dependence).
fn tier_label(magnitude: f64) -> &'static str {
    if magnitude >= 0.66 {
        "high"
    } else if magnitude >= 0.33 {
        "moderate"
    } else {
        "low"
    }
}

/// Cognition topology + tier (P-2): a templated view banding the trait magnitude, qualified by the
/// lineage's trophic level (the topology proxy the feed carries group-level).
fn cognition_tier(lineage: &LineageRenderView) -> String {
    format!(
        "trophic-{} / {}",
        lineage.trophic,
        tier_label(trait_magnitude(lineage))
    )
}

/// Primary sense mode (P-2): a templated qualitative view over the trait magnitude (P-3).
fn sense_mode(lineage: &LineageRenderView) -> &'static str {
    if trait_magnitude(lineage) >= 0.5 {
        "active"
    } else {
        "passive"
    }
}

/// Standing-population band edge (P-3 render constant): BELOW this group size the lineage reads as
/// `solitary`. A NUMERIC threshold (not a glyph-count heuristic) so the tier tracks the actual
/// population magnitude, not the rendered digit count.
const SOCIALITY_SOLITARY_MAX: f64 = 1.0e2;
/// Standing-population band edge (P-3 render constant): BELOW this group size (and at/above
/// [`SOCIALITY_SOLITARY_MAX`]) the lineage reads as `communal`; at/above it, `civilizational`.
const SOCIALITY_COMMUNAL_MAX: f64 = 1.0e4;

/// Sociality tier (P-2): a templated band over the standing population (group size proxy, read from the
/// feed). Bands on the NUMERIC population magnitude against explicit named render constants
/// ([`SOCIALITY_SOLITARY_MAX`] / [`SOCIALITY_COMMUNAL_MAX`]) — `< 1e2` → solitary, `< 1e4` → communal,
/// else civilizational. The decision compares the SAME round-half-even-rounded whole value the card
/// prints ([`round_half_even`]), so it is deterministic + byte-stable, and it does NOT key on the
/// formatted-string digit count (which would flip tiers on a leading-digit change unrelated to
/// sociality — G-1 / N-11).
fn sociality_tier(lineage: &LineageRenderView) -> &'static str {
    // Compare the magnitude of the same rounded whole value the population field renders (byte-stable),
    // so the band tracks the displayed count rather than the raw float.
    let pop = round_half_even(lineage.population).abs();
    if pop < SOCIALITY_SOLITARY_MAX {
        "solitary"
    } else if pop < SOCIALITY_COMMUNAL_MAX {
        "communal"
    } else {
        "civilizational"
    }
}

/// Communication tier (P-2): a templated band over the trait magnitude (P-3).
fn communication_tier(lineage: &LineageRenderView) -> &'static str {
    tier_label(trait_magnitude(lineage))
}

/// Biochemistry (P-2): a coarse templated descriptor keyed on the trophic level (producer vs consumer),
/// a P-3 view over the group-level trophic aggregate read from the feed.
fn biochemistry(lineage: &LineageRenderView) -> &'static str {
    if lineage.trophic == 0 {
        "autotroph"
    } else {
        "heterotroph"
    }
}

/// Habitat / preferred terrain (P-2): a coarse templated descriptor over the lineage's biomass standing,
/// a P-3 view (the feed carries habitat as group-level aggregate, not a typed kernel fact — N-9).
fn habitat(lineage: &LineageRenderView) -> &'static str {
    if lineage.biomass >= 0.5 {
        "abundant"
    } else {
        "marginal"
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_cli::{run_to_bytes, ConstantsProfile};
    use ages_tellings::feed_read::read_window;

    /// A genuine `ages_cli::run_to_bytes` record streamed into a window.
    fn real_window() -> FeedWindow {
        let bytes = run_to_bytes(0x0A_6E5, Some(16), 24, ConstantsProfile::CivRich)
            .expect("run_to_bytes produces a record");
        let text = String::from_utf8(bytes).expect("record is utf-8");
        read_window(text.as_bytes(), 100_000).expect("record streams into a window")
    }

    #[test]
    fn real_record_renders_non_empty_species_card() {
        let window = real_window();
        let lines = render_species_card(&window);
        assert!(!lines.is_empty(), "the species card must never be empty");
        assert!(
            lines.iter().any(|l| !l.trim().is_empty()),
            "the species card must have at least one non-blank line"
        );
    }

    #[test]
    fn no_inhabitants_placeholder_is_never_blank() {
        // P-4: a sterile world (no biosphere lineages) shows the placeholder line, never a blank card.
        let lines = render_no_inhabitants();
        assert!(!lines.is_empty());
        assert!(lines.iter().any(|l| l.contains(NO_INHABITANTS)));
    }

    #[test]
    fn header_only_window_falls_back_to_p4_placeholder() {
        // A header-only feed (no keyframe) has no dominant lineage -> the P-4 placeholder, never blank.
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":16,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":5}"#;
        let window = read_window(header.as_bytes(), 100).expect("header-only streams");
        let lines = render_species_card(&window);
        assert!(lines.iter().any(|l| l.contains(NO_INHABITANTS)));
    }

    #[test]
    fn unrecognized_archetype_label_still_prints_verbatim() {
        // D-4(a) / N-9a: an UNRECOGNIZED label id still prints (its raw id surfaced), never dropped. The
        // species card reads the LATEST beat verbatim, so an unrecognized id reaches the card body.
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":5}"#;
        // A keyframe with ONE filled biosphere slot so there IS a dominant lineage, then an UNRECOGNIZED
        // beat (0xFFFF is not in the frozen label table -> the verbatim fallback string).
        let keyframe = r#"{"type":"Keyframe","macro_tick":1,"epoch":"biospheric","render_state":{"global":{"activity":0.5,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":0,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":1,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.0,290.0],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]},"biosphere":[{"slots":[{"slot":0,"trophic":1,"population":1000.0,"biomass":0.8,"traits":[0.5,0.6]}],"focal_lineage":0,"producer_biomass":1.0,"heterotroph_biomass":0.5}],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}"#;
        let beat = r#"{"type":"Beat","archetype_label":65535}"#;
        let record = format!("{header}\n{keyframe}\n{beat}\n");
        let window = read_window(record.as_bytes(), 100).expect("record streams");
        let lines = render_species_card(&window);
        assert!(
            lines.iter().any(|l| l.contains("unrecognized archetype")),
            "an unrecognized archetype label must still print verbatim (D-4(a) / N-9a): {lines:?}"
        );
    }

    #[test]
    fn sociality_tier_bands_on_the_numeric_population_not_digit_count() {
        // The band is a NUMERIC comparison against the named render constants (not a glyph-count
        // heuristic): `< 1e2` solitary, `< 1e4` communal, else civilizational. A population that rounds
        // ACROSS an edge flips the tier; one that stays on the same side does not.
        let mk = |population: f64| LineageRenderView {
            slot: 0,
            trophic: 1,
            population,
            biomass: 0.5,
            traits: vec![0.5],
        };
        // Edges are EXCLUSIVE on the low side (`< edge`): 99 solitary, 100 communal.
        assert_eq!(sociality_tier(&mk(0.0)), "solitary");
        assert_eq!(sociality_tier(&mk(99.0)), "solitary");
        assert_eq!(sociality_tier(&mk(100.0)), "communal");
        assert_eq!(sociality_tier(&mk(9_999.0)), "communal");
        assert_eq!(sociality_tier(&mk(10_000.0)), "civilizational");
        // The fix's POINT (G-1 regression): two populations with DIFFERENT digit counts but on the SAME
        // side of an edge get the SAME tier — the old glyph-count heuristic would have split them.
        assert_eq!(sociality_tier(&mk(100.0)), sociality_tier(&mk(9_999.0)));
        // ...and a numeric edge crossing flips the tier even within similar magnitudes.
        assert_ne!(sociality_tier(&mk(99.0)), sociality_tier(&mk(100.0)));
        // The comparison uses the SAME round-half-even value the card prints: 99.5 rounds to even 100 →
        // communal (NOT solitary), matching the rendered population digits.
        assert_eq!(sociality_tier(&mk(99.5)), "communal");
    }

    #[test]
    fn dominant_lineage_picks_the_highest_biomass_cell() {
        // Two cells; the second has greater total biomass -> its focal slot is the dominant lineage.
        let header = r#"{"record":"header","header_schema_version":1,"seed":7,"n_cells":2,"planet_radius":6371000.0,"step_floor":1.0,"reduction_partition_count":1,"engine_order_version":1,"draw_schema_version":1,"constants_content_fp":123,"build_platform_fp":456,"feed_schema_version":5}"#;
        let keyframe = r#"{"type":"Keyframe","macro_tick":1,"epoch":"biospheric","render_state":{"global":{"activity":0.5,"catastrophe_open":false,"tectonic_mode":"mobile","climate_mode":"temperate","dynamo_state":"on","n_civ":0,"n_cells":2,"atmosphere":{"atmospheric_volatile":0.1,"free_oxygen":0.2,"atmospheric_co2":0.3,"mean_pressure":1.0},"planet_card":{"modeled":true,"moon_count":1,"axial_obliquity_deg":23.5,"day_length":24.0,"orbital_period":365.0}},"map":{"surface_temp":[288.0,290.0],"albedo":[0.1,0.2],"pressure":[1.0,1.5],"sea_level":[0.0,0.0],"continental_area":[0.0,0.0],"radiation_dose":[0.0,0.0],"mineral_stocks":[0.0,0.0],"nutrient":[0.0,0.0],"gpp":[0.4,0.5],"population":[0.0,0.0],"carrying_capacity":[0.4,0.5],"influence_peak":[0,1],"mortality":[0.01,0.02]},"biosphere":[{"slots":[{"slot":0,"trophic":0,"population":10.0,"biomass":0.1,"traits":[0.1]}],"focal_lineage":0,"producer_biomass":0.1,"heterotroph_biomass":0.0},{"slots":[{"slot":3,"trophic":2,"population":99999.0,"biomass":0.9,"traits":[0.9,0.8]}],"focal_lineage":3,"producer_biomass":2.0,"heterotroph_biomass":1.0}],"civs":[],"standing_relations":[],"knowledge":[],"figures":[]}}"#;
        let record = format!("{header}\n{keyframe}\n");
        let window = read_window(record.as_bytes(), 100).expect("record streams");
        let dominant = dominant_lineage(&window).expect("a dominant lineage exists");
        assert_eq!(
            dominant.slot, 3,
            "the higher-biomass cell's focal slot wins"
        );
        assert_eq!(dominant.trophic, 2);
    }
}
