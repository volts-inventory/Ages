//! The PLANET CARD pane (P-1) — the once-per-run world / planet description, rendered as a `Vec<String>`
//! the compositor blits into [`crate::regions::Regions::planet_card`].
//!
//! # What it shows (P-1)
//!
//! Archetype + habitability badge; atmosphere + mean temperature (in the C-13 unit) + magnetosphere;
//! the top atmospheric constituents; and day length / orbital period / axial tilt / moon count. EVERY
//! scalar is READ from the feed's once-per-run world / planet description (the [`HeaderView`] radius +
//! the [`GlobalRenderView`] `planet_card` / `atmosphere` / `dynamo_state` + the keyframe `surface_temp`
//! field), NEVER computed or invented renderer-side (G-1 / P-3). When the world description carries no
//! moons the card reads `moons: none` rather than omitting the field (P-1).
//!
//! # Display-only (G-7)
//!
//! The card is a pure VIEW: it turns already-committed feed scalars into glyphs and feeds NOTHING back
//! into the world. Numbers pass through [`crate::fmt_num`] so they are byte-stable + locale-independent
//! (round-half-to-even, the C-13 temperature unit). The card is hideable (`--no-planet-card`, handled by
//! the orchestrator via the layout flags) and may COLLAPSE to a one-line context strip on data tabs
//! ([`render_planet_strip`], P-1).

use ages_tellings::feed_read::{
    AtmosphereRenderView, EventView, FeedWindow, GlobalRenderView, HeaderView, PlanetCardView,
};

use crate::fmt_num::{format_fixed, format_temperature, format_whole, TempUnit};

/// The placeholder a planet-card field shows when the world description has not modeled it (genesis /
/// header-only feed, `PlanetCardView::modeled == false`) — the card NEVER renders blank (P-1/P-4 spirit).
const NOT_MODELED: &str = "not modeled";

/// Render the multi-line PLANET CARD (P-1) for the most recent keyframe in `window`.
///
/// All scalars are READ from the feed (G-1): the world radius from the [`HeaderView`], the moon count /
/// axial tilt / day length / orbital period from the keyframe's [`PlanetCardView`], the atmospheric
/// constituents + mean pressure from its [`AtmosphereRenderView`], the magnetosphere / dynamo state
/// verbatim from [`GlobalRenderView::dynamo_state`], and the mean surface temperature as the half-even
/// mean of the per-cell `surface_temp` field — rendered in `unit` (C-13). When the window holds NO
/// keyframe yet (a header-only / pre-first-keyframe feed) the card shows a single context line over the
/// header radius so it is never blank.
///
/// The returned lines are top-line-first plain text; the compositor clips + truncates them to the
/// region (panes need not pre-truncate). Deterministic: identical `(window, unit)` ⇒ identical lines.
#[must_use]
pub fn render_planet_card(window: &FeedWindow, unit: TempUnit) -> Vec<String> {
    match latest_keyframe(window) {
        Some(global_and_temp) => {
            let (global, mean_temp_k) = global_and_temp;
            render_card_lines(&window.header, global, mean_temp_k, unit)
        }
        None => vec![
            "PLANET".to_string(),
            format!("radius: {}", format_whole(window.header.planet_radius)),
            "(awaiting first keyframe)".to_string(),
        ],
    }
}

/// Render the COLLAPSED one-line PLANET CONTEXT STRIP (P-1) — the form shown on data tabs where the full
/// multi-line card is folded to a single line. Reads the same feed scalars; never blank.
#[must_use]
pub fn render_planet_strip(window: &FeedWindow, unit: TempUnit) -> Vec<String> {
    let line = match latest_keyframe(window) {
        Some((global, mean_temp_k)) => {
            let temp = format_temperature(mean_temp_k, unit);
            let moons = moon_field(&global.planet_card);
            format!(
                "{} | {} | {} | {}",
                habitability_badge(global, mean_temp_k),
                temp,
                magnetosphere_field(global),
                moons,
            )
        }
        None => format!(
            "PLANET radius {} (awaiting first keyframe)",
            format_whole(window.header.planet_radius)
        ),
    };
    vec![line]
}

/// The most recent keyframe's [`GlobalRenderView`] plus the half-even MEAN of its per-cell surface
/// temperature (Kelvin) — the inputs the card reads. `None` when the window holds no keyframe.
fn latest_keyframe(window: &FeedWindow) -> Option<(&GlobalRenderView, f64)> {
    let EventView::Keyframe { render_state, .. } = window.latest_keyframe()? else {
        return None;
    };
    let mean_temp_k = mean_of(&render_state.map.surface_temp);
    Some((&render_state.global, mean_temp_k))
}

/// Arithmetic mean of `xs` (the per-cell surface-temperature field), or `0.0` for an empty field — total
/// + panic-free (no division by zero, D-4). Order-stable: a plain left fold over the file-order `Vec`.
fn mean_of(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let sum: f64 = xs.iter().copied().sum();
    // `xs.len() >= 1` here, so the divisor is non-zero; the `as f64` of a small count is exact.
    #[allow(clippy::cast_precision_loss)]
    let count = xs.len() as f64;
    sum / count
}

/// Assemble the full P-1 card body from the already-extracted feed scalars.
fn render_card_lines(
    header: &HeaderView,
    global: &GlobalRenderView,
    mean_temp_k: f64,
    unit: TempUnit,
) -> Vec<String> {
    let atmosphere = &global.atmosphere;
    vec![
        // Header line: archetype framing + habitability badge (P-1).
        format!("PLANET — {}", habitability_badge(global, mean_temp_k)),
        // Atmosphere + mean temperature + magnetosphere (P-1).
        format!(
            "atmosphere: {}  temp: {}  {}",
            atmosphere_summary(atmosphere),
            format_temperature(mean_temp_k, unit),
            magnetosphere_field(global),
        ),
        // Top atmospheric constituents (P-1) — read from the aggregate atmosphere composition.
        format!("constituents: {}", top_constituents(atmosphere)),
        // Day length / orbital period / axial tilt (P-1) — read from the planet-card scalars.
        format!(
            "day: {}  year: {}  tilt: {}",
            day_length_field(&global.planet_card),
            orbital_period_field(&global.planet_card),
            axial_tilt_field(&global.planet_card),
        ),
        // Moon count (P-1): "moons: none" when the description carries no moons (never omitted).
        format!(
            "{}  radius: {}",
            moon_field(&global.planet_card),
            format_whole(header.planet_radius)
        ),
    ]
}

/// A renderer-side TEMPLATED habitability badge (P-3): a coarse qualitative view over the committed
/// climate mode + mean temperature. This is a human-facing CATEGORY view over aggregate state (P-3), NOT
/// a kernel fact — the climate-mode TAG itself is read VERBATIM from the feed and never re-classified.
fn habitability_badge(global: &GlobalRenderView, mean_temp_k: f64) -> String {
    // The climate-mode tag is surfaced verbatim; the temperate/extreme banding is the templated view.
    let band = if (273.0..=313.0).contains(&mean_temp_k) {
        "temperate"
    } else if mean_temp_k < 273.0 {
        "frozen"
    } else {
        "scorched"
    };
    format!("{} [{band}]", global.climate_mode)
}

/// A coarse atmosphere summary line: the mean surface pressure (fixed 2-decimal, half-even) — a
/// templated view (P-3) over the committed [`AtmosphereRenderView::mean_pressure`].
fn atmosphere_summary(atmosphere: &AtmosphereRenderView) -> String {
    format!("{} bar", format_fixed(atmosphere.mean_pressure, 2))
}

/// The TOP atmospheric constituents (P-1), READ from the aggregate composition the feed enumerates
/// (free oxygen / CO2 / volatiles), each as a fixed 2-decimal fraction (half-even). The labels are the
/// feed's own composition fields — the renderer surfaces them, it does not invent constituents (G-1).
fn top_constituents(atmosphere: &AtmosphereRenderView) -> String {
    format!(
        "O2 {}  CO2 {}  volatile {}",
        format_fixed(atmosphere.free_oxygen, 2),
        format_fixed(atmosphere.atmospheric_co2, 2),
        format_fixed(atmosphere.atmospheric_volatile, 2),
    )
}

/// The magnetosphere / dynamo field (P-1): the committed dynamo-state TAG read VERBATIM from the feed
/// (`global.dynamo_state`) — a verbatim core string, never a renderer classification (P-3 / N-9a spirit).
fn magnetosphere_field(global: &GlobalRenderView) -> String {
    format!("magnetosphere: {}", global.dynamo_state)
}

/// The moon-count field (P-1). When the world description carries NO moons the card reads `moons: none`
/// (the field is NEVER omitted). When the planet-card scalars are not modeled (genesis) it reads the
/// `not modeled` placeholder so the card is never blank.
fn moon_field(card: &PlanetCardView) -> String {
    if !card.modeled {
        return format!("moons: {NOT_MODELED}");
    }
    if card.moon_count == 0 {
        "moons: none".to_string()
    } else {
        format!("moons: {}", card.moon_count)
    }
}

/// The day-length field (P-1), read from the committed spin arm; `not modeled` at genesis.
fn day_length_field(card: &PlanetCardView) -> String {
    if card.modeled {
        format!("{} h", format_fixed(card.day_length, 1))
    } else {
        NOT_MODELED.to_string()
    }
}

/// The orbital-period field (P-1), read from the committed orbital arm; `not modeled` at genesis.
fn orbital_period_field(card: &PlanetCardView) -> String {
    if card.modeled {
        format!("{} d", format_fixed(card.orbital_period, 1))
    } else {
        NOT_MODELED.to_string()
    }
}

/// The axial-tilt field (P-1), read from the committed obliquity partition; `not modeled` at genesis.
fn axial_tilt_field(card: &PlanetCardView) -> String {
    if card.modeled {
        format!("{} deg", format_fixed(card.axial_obliquity_deg, 1))
    } else {
        NOT_MODELED.to_string()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use ages_cli::{run_to_bytes, ConstantsProfile};
    use ages_tellings::feed_read::read_window;

    /// Build a real record's window via the run seam (a genuine `ages_cli::run_to_bytes` record).
    fn real_window() -> FeedWindow {
        let bytes = run_to_bytes(0x0A_6E5, Some(16), 24, ConstantsProfile::CivRich)
            .expect("run_to_bytes produces a record");
        let text = String::from_utf8(bytes).expect("record is utf-8");
        read_window(text.as_bytes(), 100_000).expect("record streams into a window")
    }

    #[test]
    fn real_record_renders_non_empty_planet_card() {
        let window = real_window();
        let lines = render_planet_card(&window, TempUnit::Fahrenheit);
        assert!(!lines.is_empty(), "the planet card must not be empty");
        assert!(
            lines.iter().any(|l| !l.trim().is_empty()),
            "the planet card must have at least one non-blank line"
        );
        // The header line names the planet; the temperature line carries the configured unit suffix.
        assert!(lines[0].contains("PLANET"));
        assert!(
            lines.iter().any(|l| l.contains('F')),
            "the default unit is Fahrenheit (C-13), so an `F`-suffixed temperature must appear"
        );
    }

    #[test]
    fn moon_field_reads_none_when_no_moons() {
        let zero_moons = PlanetCardView {
            modeled: true,
            moon_count: 0,
            axial_obliquity_deg: 23.5,
            day_length: 24.0,
            orbital_period: 365.0,
        };
        assert_eq!(moon_field(&zero_moons), "moons: none");
        let two_moons = PlanetCardView {
            moon_count: 2,
            ..zero_moons
        };
        assert_eq!(moon_field(&two_moons), "moons: 2");
        let unmodeled = PlanetCardView {
            modeled: false,
            ..zero_moons
        };
        assert_eq!(moon_field(&unmodeled), "moons: not modeled");
    }

    #[test]
    fn collapsed_strip_is_a_single_non_empty_line() {
        let window = real_window();
        let strip = render_planet_strip(&window, TempUnit::Celsius);
        assert_eq!(strip.len(), 1, "the context strip is exactly one line");
        assert!(!strip[0].trim().is_empty());
    }

    #[test]
    fn mean_of_empty_field_is_zero_not_a_panic() {
        assert!((mean_of(&[]) - 0.0).abs() < f64::EPSILON);
        assert!((mean_of(&[10.0, 20.0]) - 15.0).abs() < f64::EPSILON);
    }
}
