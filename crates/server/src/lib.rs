//! `ages-server` — the web seam: an out-of-process HTTP/WebSocket server that drives the deterministic
//! kernel and streams its ONE shared NDJSON projection to a browser UI.
//!
//! This crate is the OUTERMOST view layer and the home of the unified `ages` binary. The network and
//! async surface (tokio / axum / tower) lives here, OUTSIDE the kernel firewall (G-2 now scopes "no
//! network" to the kernel crates). The kernel still runs on its own FP-owning thread via the
//! `ages-cli` run seam and emits byte-identical output; the server only forwards those bytes.
//!
//! ```text
//!   browser  ──HTTP──▶  ServeDir (built React app)
//!   browser  ──WS────▶  /ws?seed=…  ──▶  kernel thread ──NDJSON──▶  socket
//! ```

pub mod config;
pub mod feed;
pub mod ws;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use axum::extract::Query;
use axum::response::Html;
use axum::routing::get;
use axum::{Json, Router};
use tower_http::services::{ServeDir, ServeFile};

use crate::config::ServerConfig;

/// The server configuration parsed from `ages serve` flags.
#[derive(Clone, Debug)]
pub struct ServeConfig {
    /// Bind address (default `127.0.0.1`).
    pub host: String,
    /// Bind port (default `8080`).
    pub port: u16,
    /// Directory of the built frontend (the Vite `dist/`). If it does not exist, the server serves a
    /// small built-in landing page that explains how to build the UI.
    pub web_dir: PathBuf,
    /// Optional base path to mount the whole app under, e.g. `/ages`. Empty = mounted at the root
    /// (the default; behaviour is unchanged). When set, every route and the static assets are served
    /// under this prefix, so the app can sit behind a path-routing reverse proxy without subdomains.
    /// Must match the frontend's Vite `base` (both read `AGES_BASE_PATH` at build/run time).
    pub base_path: String,
}

impl Default for ServeConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            web_dir: default_web_dir(),
            base_path: normalize_base_path(
                &std::env::var("AGES_BASE_PATH").unwrap_or_default(),
            ),
        }
    }
}

/// Normalize a base path into either `""` (root) or `/segment[/segment...]` with a leading slash and
/// no trailing slash. `""`, `"/"`, and whitespace all normalize to root, so the default is unchanged.
#[must_use]
pub fn normalize_base_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("/{trimmed}")
    }
}

/// Resolve the default frontend directory: `$AGES_WEB_DIR` if set, else `web/dist` relative to the
/// current working directory (the repo layout when run from the workspace root).
#[must_use]
pub fn default_web_dir() -> PathBuf {
    std::env::var_os("AGES_WEB_DIR").map_or_else(|| PathBuf::from("web/dist"), PathBuf::from)
}

/// Build the axum router for a config: the `/ws` live-feed endpoint, a health probe, and static
/// serving of the built frontend (with an SPA index fallback), or a built-in landing page when the
/// frontend has not been built yet.
///
/// When `config.base_path` is set (e.g. `/ages`), the whole app is nested under that prefix so it can
/// live behind a path-routing reverse proxy; the prefix is stripped before the inner router sees the
/// request, so routes and static serving are written exactly as they are at the root.
pub fn router(config: &ServeConfig) -> Router {
    let inner = app_router(config);
    let base = normalize_base_path(&config.base_path);
    if base.is_empty() {
        inner
    } else {
        // `nest_service` mounts the whole inner app as a service under the prefix (prefix stripped),
        // which keeps the SPA fallback + static serving working for both `/base` and `/base/`.
        Router::new().nest_service(&base, inner)
    }
}

/// The app's routes as served at the root (before any base-path nesting).
fn app_router(config: &ServeConfig) -> Router {
    let index = config.web_dir.join("index.html");
    let app = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/api/health", get(health))
        .route("/api/config", get(config_handler))
        .route("/api/viability", get(viability_handler))
        .route("/api/good", get(good_handler))
        .route("/api/coverage", get(coverage_handler));

    if index.is_file() {
        // Serve the built SPA: every unknown path falls back to index.html so client-side routing
        // works, while real asset paths (/assets/*) are served from disk.
        let serve_dir =
            ServeDir::new(&config.web_dir).not_found_service(ServeFile::new(index.clone()));
        app.fallback_service(serve_dir)
    } else {
        // The frontend is not built — serve a helpful landing page instead of bare 404s.
        app.fallback(get(landing_page))
    }
}

/// Liveness probe.
async fn health() -> &'static str {
    "ok"
}

/// The bootstrap config the browser fetches on load (backend-owned defaults/limits/capabilities).
async fn config_handler() -> Json<ServerConfig> {
    Json(ServerConfig::current())
}

/// Query params for the closed-form viability probe (roadmap #14 live verdict badge).
#[derive(serde::Deserialize)]
struct ViabilityParams {
    /// The seed to probe.
    seed: u64,
    /// The grid cell count (defaults to the profile's default grid when omitted).
    cells: Option<u32>,
}

/// The closed-form viability verdict the browser renders as a live badge on the manual-seed field.
#[derive(serde::Serialize)]
struct ViabilityResponse {
    /// The world's closed-form baseline luminosity (always reported).
    world_lum: f64,
    /// Whether the config is NOT provably doomed (a necessary condition; NOT a guarantee of life/civ).
    viable: bool,
    /// The kind of foreclosure when doomed: `"climate_dead" | "grid_too_small"` (absent when viable).
    verdict: Option<&'static str>,
    /// A human-readable reason when doomed (absent when viable).
    reason: Option<String>,
    /// The effective cell count the verdict was computed for.
    cells: u32,
    /// The scanned census outcome for this seed if the seed-scan DB has it (roadmap #14 known good/bad):
    /// `dead|frozen|boiled|microbial|civ`, or absent if the seed hasn't been scanned. Note this is the
    /// CENSUS-grid outcome (64 cells), a prior for the seed — the user's chosen grid may differ.
    db_tier: Option<&'static str>,
}

/// The closed-form pre-flight viability probe (roadmap #14): `GET /api/viability?seed=&cells=&realistic=`.
/// Physics-honest and instant — reads the engines' own thresholds, runs NO simulation, so the browser
/// can badge a typed seed live. `viable` is a NECESSARY-condition verdict, never a promise of life/civ.
async fn viability_handler(Query(p): Query<ViabilityParams>) -> Json<ViabilityResponse> {
    use ages_constants::{ConstantsProfile, ConstantsTable};
    // The sole production profile: the provisional census (the every-world-civ mode was removed).
    let constants = ConstantsTable::from_profile(ConstantsProfile::Default);
    let cells = p.cells.unwrap_or(constants.n_cells_default);
    let v = ages_seedbank::viable_config(p.seed, cells, &constants);
    let verdict = v.verdict.map(|verdict| match verdict {
        ages_seedbank::Verdict::ClimateDead { .. } => "climate_dead",
        ages_seedbank::Verdict::GridTooSmall { .. } => "grid_too_small",
    });
    // Known good/bad from the seed-scan DB (at the census slice; empty DB ⇒ unknown).
    let db_tier = load_seed_db()
        .lookup(&ages_seedbank::SeedKey::new(
            p.seed,
            ages_seedbank::CENSUS_SCAN_CELLS,
            ages_seedbank::CENSUS_SCAN_STEPS,
            census_scan_fp(),
            census_scan_platform_fp(),
        ))
        .map(|r| r.tier.label());
    Json(ViabilityResponse {
        world_lum: v.world_lum,
        viable: v.is_viable(),
        verdict,
        reason: v.reason(),
        cells,
        db_tier,
    })
}

/// The seed-outcome DB path: `$AGES_SEED_DB`, else `seeds.db` in the working directory. Roadmap #13/#14.
fn seed_db_path() -> std::path::PathBuf {
    std::env::var_os("AGES_SEED_DB").map_or_else(|| std::path::PathBuf::from("seeds.db"), std::path::PathBuf::from)
}

/// The constants fingerprint of the census scan slice (provisional profile at the census grid) — the
/// key the census-backed `seed_scan` wrote under, so the server queries the same rows.
fn census_scan_fp() -> u64 {
    use ages_constants::{ConstantsProfile, ConstantsTable};
    let mut c = ConstantsTable::from_profile(ConstantsProfile::Default);
    c.n_cells_default = ages_seedbank::CENSUS_SCAN_CELLS;
    c.constants_content_fingerprint()
}

/// The build/platform fingerprint of THIS server binary — the other half of a seed row's key. Kernel
/// determinism is bit-identity per build/platform (NF-1: platform-dependent libm + FP-env), so the
/// server may only trust DB rows scanned on the same build/platform it is running. Rows scanned on
/// another CPU/build carry a different fingerprint and are invisible to these queries (→ shown as
/// unknown, prompting a local rescan) rather than served as a verdict this kernel would not reproduce.
fn census_scan_platform_fp() -> u64 {
    ages_world::build_platform_fp()
}

/// Load the seed DB fresh per request (it is small, and the background scan keeps appending — reloading
/// picks up new rows). An absent/unreadable file is an empty DB (the scan may not have run yet).
fn load_seed_db() -> ages_seedbank::SeedDb {
    ages_seedbank::SeedDb::load(&seed_db_path()).unwrap_or_default()
}

/// Query params for the good-seed draw.
#[derive(serde::Deserialize)]
struct GoodParams {
    /// `civ` ⇒ only civilization worlds (rank ≥ 2); anything else ⇒ any life-bearing (rank ≥ 1).
    tier: Option<String>,
    /// Max seeds to return (capped at 256). The client picks one at random from the returned set.
    limit: Option<usize>,
}

/// One good seed the client can offer as a "Generate good" pick.
#[derive(serde::Serialize)]
struct GoodSeed {
    seed: u64,
    tier: &'static str,
    peak_n_civ: u32,
}

/// The good-seed draw response (roadmap #14). Honest: these are a SELECTED sample from the census scan
/// (64-cell grid) — the richest by census development, NOT a guarantee at the user's chosen grid.
#[derive(serde::Serialize)]
struct GoodResponse {
    seeds: Vec<GoodSeed>,
    /// The requested tier threshold (`civ` or `life`).
    tier: &'static str,
    /// How many seeds have been scanned at the census slice so far.
    scanned: u64,
}

/// `GET /api/good?tier=civ|life&limit=N` — draw good seeds from the seed-scan DB (roadmap #14).
async fn good_handler(Query(p): Query<GoodParams>) -> Json<GoodResponse> {
    let db = load_seed_db();
    let fp = census_scan_fp();
    let plat = census_scan_platform_fp();
    let civ_only = p.tier.as_deref() == Some("civ");
    let min_rank = if civ_only { 2 } else { 1 };
    let limit = p.limit.unwrap_or(64).min(256);
    // good_seeds sorts ASC by (peak_n_civ, seed); reverse for the RICHEST first, then cap.
    let mut good =
        db.good_seeds(ages_seedbank::CENSUS_SCAN_CELLS, ages_seedbank::CENSUS_SCAN_STEPS, fp, plat, min_rank);
    good.reverse();
    good.truncate(limit);
    let seeds = good
        .iter()
        .map(|r| GoodSeed {
            seed: r.key.seed,
            tier: r.tier.label(),
            peak_n_civ: r.peak_n_civ,
        })
        .collect();
    let cov = db.coverage(ages_seedbank::CENSUS_SCAN_CELLS, ages_seedbank::CENSUS_SCAN_STEPS, fp, plat);
    Json(GoodResponse {
        seeds,
        tier: if civ_only { "civ" } else { "life" },
        scanned: cov.scanned,
    })
}

/// The seed-scan coverage for the settings panel (roadmap #14).
#[derive(serde::Serialize)]
struct CoverageResponse {
    /// Seeds scanned at the census slice.
    scanned: u64,
    /// Of those, how many bear life (microbial or civ).
    life: u64,
    /// Of those, how many reached a civilization.
    civ: u64,
    /// The census grid the scan runs at (for honest labelling in the UI).
    scan_cells: u32,
    /// The census step budget the scan runs.
    scan_steps: u64,
}

/// `GET /api/coverage` — how much of the seed space the background scan has classified (roadmap #14).
async fn coverage_handler() -> Json<CoverageResponse> {
    let c = load_seed_db().coverage(
        ages_seedbank::CENSUS_SCAN_CELLS,
        ages_seedbank::CENSUS_SCAN_STEPS,
        census_scan_fp(),
        census_scan_platform_fp(),
    );
    Json(CoverageResponse {
        scanned: c.scanned,
        life: c.life,
        civ: c.civ,
        scan_cells: ages_seedbank::CENSUS_SCAN_CELLS,
        scan_steps: ages_seedbank::CENSUS_SCAN_STEPS,
    })
}

/// The built-in landing page shown when the frontend `dist/` is absent — tells the user how to build
/// it and confirms the WebSocket endpoint is live.
async fn landing_page() -> Html<&'static str> {
    Html(include_str!("landing.html"))
}

/// Run the server until the process is signalled (Ctrl-C). Async entry point.
///
/// # Errors
///
/// Returns an error if the bind address is invalid or the listener cannot bind.
pub async fn serve(config: ServeConfig) -> std::io::Result<()> {
    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{e}")))?;
    let app = router(&config);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    let base = normalize_base_path(&config.base_path);
    if base.is_empty() {
        eprintln!("ages: serving on http://{addr}");
    } else {
        eprintln!("ages: serving on http://{addr}{base} (mounted under {base})");
    }
    if !config.web_dir.is_file() && !config.web_dir.join("index.html").is_file() {
        eprintln!(
            "ages: frontend not found at {} — serving the built-in landing page.",
            config.web_dir.display()
        );
        eprintln!("ages: build it with `cd web && npm install && npm run build`, then restart.");
    }
    eprintln!("ages: open the URL above, enter a seed, and watch a world grow. Ctrl-C to stop.");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
}

/// Resolve when the process receives Ctrl-C (graceful shutdown).
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    eprintln!("\nages: shutting down.");
}

/// Whether a path looks like an existing built frontend (an `index.html` is present).
#[must_use]
pub fn frontend_present(web_dir: &Path) -> bool {
    web_dir.join("index.html").is_file()
}
