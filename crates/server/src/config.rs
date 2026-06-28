//! The `/api/config` bootstrap payload: the backend-owned defaults, limits, and capabilities the
//! browser fetches on load, so the frontend never hardcodes a value the kernel actually owns.
//!
//! Every field here is read from a single backend source of truth — a default [`Header`], the
//! `ages-cli` cell cap, the `ages-record` keyframe cadence — so the UI and the kernel can never drift
//! on what a "default world" is.

use ages_cli::{header_for, ConstantsProfile, MAX_CELLS};
use ages_record::KEYFRAME_CADENCE;
use serde::Serialize;

/// A suggested demo seed for a first run (the kernel's own default is 0; this is a friendlier
/// starting point the UI pre-fills, owned here so the frontend hardcodes nothing).
const SUGGESTED_SEED: u64 = 7;

/// The full bootstrap config the browser fetches once at load.
#[derive(Debug, Serialize)]
pub struct ServerConfig {
    /// The server/binary version (`CARGO_PKG_VERSION`).
    pub server_version: &'static str,
    /// The feed schema version the server emits (the browser's typed DTOs target this).
    pub feed_schema_version: u16,
    /// The keyframe-emission cadence in macro-ticks — a new full world snapshot every N ticks (plus
    /// epoch transitions). The UI uses this to explain pacing.
    pub keyframe_cadence: u64,
    /// The WebSocket path for the live feed (so the client builds no URL by hand).
    pub ws_path: &'static str,
    /// Run-form defaults.
    pub defaults: Defaults,
    /// Run-form limits.
    pub limits: Limits,
    /// The selectable census profiles (maps to the run form's "Realistic" toggle).
    pub profiles: Vec<ProfileOption>,
}

/// Default run-form values, sourced from the kernel's default header.
#[derive(Debug, Serialize)]
pub struct Defaults {
    /// Suggested starting seed.
    pub seed: u64,
    /// Default grid cell count (the kernel's `n_cells_default`).
    pub cells: u32,
    /// Default census profile selector (false ⇒ every-world-civ `CivRich`).
    pub realistic: bool,
}

/// Run-form limits.
#[derive(Debug, Serialize)]
pub struct Limits {
    /// Minimum sensible cell count (the kernel admits small grids but very small ones can be
    /// numerically unstable; this is an advisory floor the UI surfaces, not a hard kernel cap).
    pub min_cells: u32,
    /// Hard maximum cell count (`ages_cli::MAX_CELLS`).
    pub max_cells: u32,
}

/// One selectable census profile.
#[derive(Debug, Serialize)]
pub struct ProfileOption {
    /// Stable id.
    pub id: &'static str,
    /// Human label.
    pub label: &'static str,
    /// Whether selecting it means passing `realistic=true`.
    pub realistic: bool,
}

impl ServerConfig {
    /// Assemble the config from backend sources of truth.
    #[must_use]
    pub fn current() -> Self {
        // A default header carries the canonical default cell count + the emitted feed schema version.
        let default_header = header_for(0, None, 0, ConstantsProfile::CivRich);
        Self {
            server_version: env!("CARGO_PKG_VERSION"),
            feed_schema_version: default_header.feed_schema_version,
            keyframe_cadence: KEYFRAME_CADENCE,
            ws_path: "/ws",
            defaults: Defaults {
                seed: SUGGESTED_SEED,
                cells: default_header.grid.n_cells,
                realistic: false,
            },
            limits: Limits {
                min_cells: 32,
                max_cells: MAX_CELLS,
            },
            profiles: vec![
                ProfileOption {
                    id: "civ_rich",
                    label: "Every-world-civ (any seed grows a civilization)",
                    realistic: false,
                },
                ProfileOption {
                    id: "default",
                    label: "Realistic (rare emergence)",
                    realistic: true,
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_is_sourced_from_the_backend_and_internally_consistent() {
        let c = ServerConfig::current();
        // Sourced from the kernel, not hardcoded in the UI.
        assert_eq!(c.limits.max_cells, MAX_CELLS);
        assert_eq!(c.keyframe_cadence, KEYFRAME_CADENCE);
        assert!(c.defaults.cells > 0 && c.defaults.cells <= c.limits.max_cells);
        assert!(c.limits.min_cells >= 1 && c.limits.min_cells < c.defaults.cells);
        assert_eq!(c.ws_path, "/ws");
        // The default profile is the every-world-civ one (realistic off), and a realistic option exists.
        assert!(!c.defaults.realistic);
        assert!(c.profiles.iter().any(|p| p.realistic));
        assert!(c.profiles.iter().any(|p| !p.realistic));
        // The feed schema the server advertises matches the header it actually emits.
        let header = header_for(0, None, 0, ConstantsProfile::CivRich);
        assert_eq!(c.feed_schema_version, header.feed_schema_version);
    }
}
