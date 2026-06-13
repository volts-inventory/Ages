//! `ages` — the SINGLE terminal binary (POST-M8 BINARY UNIFY).
//!
//! One `ages` binary fronts BOTH the CLI verbs and the interactive dashboard. `argv[1]` selects:
//! - `tui` → the §9 interactive DASHBOARD: the remaining args are parsed by [`parse_args`] (the existing
//!   §2 C-1..C-17 flag surface plus the POST-M8 pacing alias `--ticks-per-sec`/`--tps`) into a
//!   run-determining [`RunParams`] + a [`RunMode`], then handed to [`ages_tui::launch_with_mode`].
//! - `run` | `reproduce` | `render` | `help` | (no args) | anything else → DELEGATED verbatim to
//!   [`ages_cli::run_cli`], which owns the CLI parse / dispatch / usage / exit code. Its `i32` is mapped to
//!   an [`ExitCode`] exactly as `crates/cli/src/main.rs` did (0 ⇒ `SUCCESS`, else the `u8`-clamped code).
//!
//! This binary LIVES in `crates/tui` because `ages_cli` cannot depend on `ages_tui` (a build-graph cycle:
//! tui → cli → tui), while `ages_tui` already deps `ages_cli` — so the only crate that can dispatch BOTH
//! is this one. `ages tui` IS the spec's `--cli viewport` dashboard entry (the deferred D-061/C-4 note).
//!
//! NICE-TO-HAVE the orchestrator can add (this binary does not own `ages_cli::args::USAGE`): a `ages tui`
//! line in `crates/cli/src/args.rs`'s `USAGE` const (alongside the `run`/`reproduce`/`render` lines) so
//! `ages help` advertises the dashboard subcommand. `run_cli`'s help is owned by `ages_cli`; this binary
//! cannot edit it.
//!
//! The `tui` parse is a small hand-rolled, std-only scanner (the same style as `ages_cli::args`; NO
//! `clap`/arg crate — D-003) into a run-determining [`RunParams`] plus a [`RunMode`].
//!
//! The flag surface splits cleanly along the G-7 line:
//! - RUN-DETERMINING → [`RunParams`]: `--seed` (C-1, default 0), `--cells` (C-1a), `--years`/`--ticks`
//!   (C-2/C-3) → the macro-step `cap`, `--realistic` (M76-MODES) → the `Default` profile (else the
//!   every-world-civ `CivRich` default).
//! - DISPLAY-ONLY (G-7) → [`DisplayPacing`] / [`LayoutFlags`] / [`TempUnit`]: `--tick-rate-ms` (C-6),
//!   `--frame-every-ticks` (C-7), `--viewport-log-lines` (C-8), `--no-color` (C-9), `--no-planet-card`
//!   (C-10), `--no-viewport-compact` (C-11), `--grid-width`/`--grid-height` (C-12), `--temperature-unit`
//!   (C-13). None of these EVER touch the seed / cells / profile.
//! - MODE → [`RunMode`]: `--narration` (C-14), `--replay-narration <path>` (C-15), `--replay <path>`
//!   (K-12), else the interactive dashboard.
//!
//! Every malformed input — an unknown flag, a missing flag value, a value that fails to parse — is a
//! returned [`ArgError`] turned into a clean stderr line + a non-zero [`ExitCode`], NEVER a panic (D-4).
//! On a non-terminal stdout the launch layer falls back to the §10 F-1 frame dump (the `is_terminal`
//! gate lives in [`ages_tui::launch_with_mode`]).
//
// `doc_markdown` (pedantic) fires on the domain jargon here (CivRich / CONT-LOOP / G-7 / `--cli`); a
// crate-scoped allow is cleaner than backticking every token (mirroring lib.rs).
#![allow(clippy::doc_markdown)]
// Match the kernel robustness posture (D-4): no unwrap/expect/panic/todo in non-test code — a bad flag
// is a returned `ArgError`, never a panic.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]

use std::fmt;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use ages_cli::ConstantsProfile;
use ages_tui::fmt_num::TempUnit;
use ages_tui::pace::DisplayPacing;
use ages_tui::paint::RunParams;
use ages_tui::regions::LayoutFlags;
use ages_tui::RunMode;

/// The fully-parsed invocation: the run-determining + display-only [`RunParams`] and the selected
/// [`RunMode`]. The single product of [`parse_args`]; [`main`] hands it straight to
/// [`ages_tui::launch_with_mode`].
///
/// No `PartialEq`/`Eq` (the embedded [`RunParams`] — a foreign type this binary does not own — derives
/// neither); tests compare its FIELDS, and the error-path tests match the [`ArgError`] directly.
#[derive(Clone, Debug)]
struct ParsedArgs {
    /// The run-determining params (seed / cells / cap / profile) plus the display-only knobs
    /// (pacing / layout flags / temperature unit).
    params: RunParams,
    /// The selected run mode (dashboard / narration / replay-narration / replay-scrub).
    mode: RunMode,
    /// `--no-color` (C-9): force mono. The color tier is detected INSIDE the paint/screen path via
    /// [`ages_tui::color::detect_from_process`] (which reads `NO_COLOR`), and [`RunParams`] carries no
    /// color field, so the binary honours C-9 by exporting `NO_COLOR` before launch (see [`main`]) — the
    /// de-facto cross-tool convention `detect_from_process` already consults. Kept on the parse product so
    /// the parser stays a PURE function (the env mutation is the binary's, not the parser's).
    no_color: bool,
}

/// An argument-parsing failure — a VALUE the binary turns into a non-zero exit + a stderr line (D-4 /
/// NF-7), never a panic.
#[derive(Clone, PartialEq, Eq, Debug)]
enum ArgError {
    /// An unrecognized flag.
    UnknownFlag(String),
    /// A flag that takes a value was given without one.
    MissingValue(&'static str),
    /// A flag's value failed to parse into its type (or was an unrecognized enumerated value).
    InvalidValue {
        /// The flag whose value was invalid.
        flag: &'static str,
        /// The offending raw value.
        value: String,
    },
    /// More than one bare positional (only a single `<seed>` positional is accepted).
    UnexpectedPositional(String),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgError::UnknownFlag(s) => write!(f, "unknown flag `{s}`"),
            ArgError::MissingValue(flag) => write!(f, "flag `{flag}` requires a value"),
            ArgError::InvalidValue { flag, value } => {
                write!(f, "invalid value `{value}` for flag `{flag}`")
            }
            ArgError::UnexpectedPositional(s) => write!(f, "unexpected argument `{s}`"),
        }
    }
}

impl std::error::Error for ArgError {}

/// The top-level routing decision over `argv[1]` (everything AFTER the program name) — the product of the
/// PURE [`route`] fn so the `tui`-vs-delegate dispatch is unit-testable without a process or a terminal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Route {
    /// The `tui` subcommand → the interactive dashboard, parsing the args AFTER `tui`.
    Tui,
    /// `run`/`reproduce`/`render`/`help`/no-args/anything-else → delegate the full arg list to `run_cli`.
    DelegateCli,
}

/// Decide the [`Route`] from the full post-program-name arg list. `tui` (and ONLY `tui`) routes to the
/// dashboard; every other first token — including no token at all — delegates to `ages_cli::run_cli`.
fn route(args: &[String]) -> Route {
    match args.first().map(String::as_str) {
        Some("tui") => Route::Tui,
        _ => Route::DelegateCli,
    }
}

/// Map an `ages_cli::run_cli` numeric exit code to a process [`ExitCode`] — the SAME mapping
/// `crates/cli/src/main.rs` used (0 ⇒ `SUCCESS`, else the `u8`-clamped code, a non-`u8` code degrading to
/// `1`). Kept here so the unified binary preserves the CLI's exit-code contract verbatim.
fn cli_exit_code(code: i32) -> ExitCode {
    if code == ages_cli::EXIT_OK {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(u8::try_from(code).unwrap_or(1))
    }
}

/// DELEGATE the full arg list to [`ages_cli::run_cli`] over the real stdout/stderr (the `run`/`reproduce`/
/// `render`/`help`/no-args/unknown path), flushing before exit and mapping the returned code via
/// [`cli_exit_code`]. This is the verbatim behaviour of the former `crates/cli/src/main.rs`.
fn delegate_to_cli(args: &[String]) -> ExitCode {
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let code = ages_cli::run_cli(args, &mut out, &mut err);
    // Best-effort flush before exit (durability at the edge; a flush failure cannot be reported any more
    // usefully than the exit code already does).
    let _ = out.flush();
    let _ = err.flush();
    cli_exit_code(code)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // POST-M8 BINARY UNIFY: `tui` → the dashboard; everything else delegates to the CLI verbs.
    if route(&args) == Route::DelegateCli {
        return delegate_to_cli(&args);
    }

    // The `tui` subcommand: parse everything AFTER `tui` as the dashboard flag surface.
    let ParsedArgs {
        params,
        mode,
        no_color,
    } = match parse_args(&args[1..]) {
        Ok(parsed) => parsed,
        Err(err) => {
            // A malformed invocation is a clean stderr line + a non-zero exit — never a panic (D-4).
            let _ = writeln!(io::stderr(), "ages tui: {err}");
            return ExitCode::from(2);
        }
    };
    // C-9: `--no-color` forces mono. The color tier is detected inside the paint/screen path from the
    // process environment (`ages_tui::color::detect_from_process`, which honours `NO_COLOR`); since
    // `RunParams` carries no color field, the binary exports `NO_COLOR` so that detection forces mono. The
    // mutation lives HERE (the binary), not in the pure `parse_args`. Edition-2021 `set_var` is safe.
    if no_color {
        std::env::set_var("NO_COLOR", "1");
    }
    match ages_tui::launch_with_mode(params, mode) {
        // The lifecycle exit codes (T-4/H-4): 0 clean / 2 named-abort / 3 truncated. A code that does not
        // fit a `u8` degrades to `1` (the generic-failure floor) rather than wrapping.
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            // The terminal guard (if any) has already restored the screen by the time we return here.
            let _ = writeln!(io::stderr(), "ages tui: {e}");
            ExitCode::from(1)
        }
    }
}

/// Parse the argument list (everything AFTER the program name) into a [`ParsedArgs`].
///
/// Total / no-panic (D-4 / NF-7): every malformed input is a returned [`ArgError`]. The parser is a tiny
/// hand-rolled scanner (D-003, the `ages_cli::args` style — no arg crate). The single `<seed>` positional
/// (the legacy bare-seed entry) stays working; the C-* flags layer over it.
///
/// Run-determining flags (`--seed`/`--cells`/`--years`/`--ticks`/`--realistic`) feed the [`RunParams`]'
/// seed/cells/cap/profile; display-only flags (G-7) feed the pacing / layout-flags / temperature-unit and
/// NEVER touch the run-determining fields; the mode flags (`--narration`/`--replay-narration`/`--replay`)
/// select the [`RunMode`]. The last mode flag wins if several are given.
///
/// `too_many_lines`: this is ONE flat one-arm-per-flag scanner over the §2 C-* surface; splitting the
/// match would scatter the flag table across helpers and obscure it (the established codebase idiom for
/// these scanners — a scoped allow, mirroring `ages_constants`/`ages_edge::projection`).
#[allow(clippy::too_many_lines)]
fn parse_args(args: &[String]) -> Result<ParsedArgs, ArgError> {
    // Run-determining accumulators (RunParams). `seed` defaults to 0 (the legacy bare-entry default).
    let mut seed: u64 = 0;
    let mut seen_positional = false;
    let mut cells: Option<u32> = None;
    let mut cap: Option<u64> = None;
    let mut realistic = false;

    // Display-only accumulators (G-7), seeded from the defaults so an omitted flag keeps the C-16 default.
    let defaults_pacing = DisplayPacing::default();
    let mut tick_rate_ms = defaults_pacing.tick_rate_ms();
    let mut frame_every_ticks = defaults_pacing.frame_every_ticks();
    let mut flags = LayoutFlags::default();
    let mut temp_unit = TempUnit::default();
    // `--no-color` (C-9): display-only. `RunParams` carries no color field (the tier is detected inside
    // the paint path), so the binary honours it by exporting `NO_COLOR` before launch — see `main`. The
    // parser only RECORDS it so it stays a pure function.
    let mut no_color = false;

    // Mode accumulator. The last mode-selecting flag wins.
    let mut mode = RunMode::Dashboard;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            // ---- modes (C-14 / C-15 / K-12) ----------------------------------------------------
            "--narration" => mode = RunMode::Narration,
            "--replay-narration" => {
                let path = take_value("--replay-narration", &mut iter)?;
                mode = RunMode::ReplayNarration(PathBuf::from(path));
            }
            "--replay" => {
                let path = take_value("--replay", &mut iter)?;
                mode = RunMode::ReplayScrub(PathBuf::from(path));
            }

            // ---- run-determining (C-1 / C-1a / C-2 / C-3 / M76-MODES) --------------------------
            "--seed" => seed = parse_value("--seed", &mut iter)?,
            "--cells" => cells = Some(parse_value("--cells", &mut iter)?),
            // `--years` (C-2) and `--ticks` (C-3) are two spellings of the same macro-step run-length
            // target the kernel honors as the `cap`; the last one given wins.
            "--years" | "--ticks" => {
                let flag = if arg == "--years" {
                    "--years"
                } else {
                    "--ticks"
                };
                cap = Some(parse_value(flag, &mut iter)?);
            }
            "--realistic" => realistic = true,

            // ---- display-only (G-7): C-6 / C-7 / C-8 / C-9 / C-10 / C-11 / C-12 / C-13 ----------
            "--tick-rate-ms" => tick_rate_ms = parse_value("--tick-rate-ms", &mut iter)?,
            // POST-M8 pacing aliases (display-only, G-7).
            // `--ticks-per-sec`/`--tps`: a friendly alias for the step cadence. `tick_rate_ms =
            // round(1000 / tps)` (tps clamped > 0 — a non-positive/non-finite tps is an InvalidValue). The
            // last of {--tick-rate-ms, --tps} wins by iteration order (both write `tick_rate_ms`).
            "--ticks-per-sec" | "--tps" => {
                let flag = if arg == "--tps" {
                    "--tps"
                } else {
                    "--ticks-per-sec"
                };
                let tps: f64 = parse_value(flag, &mut iter)?;
                tick_rate_ms = tps_to_tick_rate_ms(tps).ok_or(ArgError::InvalidValue {
                    flag,
                    value: format!("{tps}"),
                })?;
            }
            "--frame-every-ticks" => {
                frame_every_ticks = parse_value("--frame-every-ticks", &mut iter)?;
            }
            "--viewport-log-lines" => {
                flags.viewport_log_lines = parse_value("--viewport-log-lines", &mut iter)?;
            }
            "--no-color" => no_color = true,
            "--no-planet-card" => flags.no_planet_card = true,
            "--no-viewport-compact" => flags.no_viewport_compact = true,
            "--grid-width" => flags.grid_width = parse_value("--grid-width", &mut iter)?,
            "--grid-height" => flags.grid_height = parse_value("--grid-height", &mut iter)?,
            "--temperature-unit" => {
                let raw = take_value("--temperature-unit", &mut iter)?;
                temp_unit = TempUnit::parse(&raw).ok_or(ArgError::InvalidValue {
                    flag: "--temperature-unit",
                    value: raw,
                })?;
            }

            // ---- the single legacy `<seed>` positional (a bare number) -------------------------
            other if !other.starts_with('-') => {
                if seen_positional {
                    return Err(ArgError::UnexpectedPositional(other.to_string()));
                }
                seen_positional = true;
                seed = other.parse::<u64>().map_err(|_e| ArgError::InvalidValue {
                    flag: "<seed>",
                    value: other.to_string(),
                })?;
            }

            // ---- anything else is an unknown flag (a returned error, never a panic) ------------
            other => return Err(ArgError::UnknownFlag(other.to_string())),
        }
    }

    // M76-MODES: the DEFAULT profile is the every-world-civ `CivRich`; `--realistic` OPTS IN to the demoted
    // rare-emergence `Default` census. Display flags above never reach this run-determining choice (G-7).
    let profile = if realistic {
        ConstantsProfile::Default
    } else {
        ConstantsProfile::CivRich
    };

    // Compose the display-only pacing from the scalar knobs (the keyframe cadence keeps its default, G-7).
    let pacing = DisplayPacing::new(
        tick_rate_ms,
        frame_every_ticks,
        defaults_pacing.frames_per_keyframe(),
    );

    let params = RunParams {
        seed,
        cells,
        // `--years`/`--ticks` (C-2/C-3) set the macro-step `cap`; absent ⇒ `None` (a CONTINUOUS open-ended
        // run until quit — CONT-LOOP). The non-interactive F-1 dump caps a continuous run to a finite
        // budget on the launch side (G-7), never here.
        cap,
        profile,
        pacing,
        flags,
        temp_unit,
    };
    Ok(ParsedArgs {
        params,
        mode,
        no_color,
    })
}

/// Convert a `--ticks-per-sec`/`--tps` value to a `tick_rate_ms` (`round(1000 / tps)`), or `None` for a
/// non-positive / non-finite `tps` (the caller turns `None` into an [`ArgError::InvalidValue`]).
///
/// `tps` must be `> 0` and finite (a `0` / negative / NaN / inf cadence has no meaningful millisecond
/// interval). The rounded result is clamped into `u64` range before the cast, so the conversion is total
/// (D-4 — never a panic / overflow). Display-only (G-7): the step cadence never touches the run.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn tps_to_tick_rate_ms(tps: f64) -> Option<u64> {
    if !(tps.is_finite() && tps > 0.0) {
        return None;
    }
    // `round` to the nearest millisecond; clamp into `[0, u64::MAX]` in f64 first so the cast is in range.
    let ms = (1000.0 / tps).round().clamp(0.0, u64::MAX as f64);
    Some(ms as u64)
}

/// Take the next token as a raw string value for `flag`, erroring if absent (a value-less flag is a
/// returned [`ArgError::MissingValue`], never a panic).
fn take_value<'a, I: Iterator<Item = &'a String>>(
    flag: &'static str,
    iter: &mut I,
) -> Result<String, ArgError> {
    iter.next().cloned().ok_or(ArgError::MissingValue(flag))
}

/// Take the next token and parse it into `T`, mapping a parse failure to [`ArgError::InvalidValue`] and a
/// missing token to [`ArgError::MissingValue`].
fn parse_value<'a, T, I>(flag: &'static str, iter: &mut I) -> Result<T, ArgError>
where
    T: std::str::FromStr,
    I: Iterator<Item = &'a String>,
{
    let raw = take_value(flag, iter)?;
    raw.parse::<T>()
        .map_err(|_e| ArgError::InvalidValue { flag, value: raw })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{parse_args, route, tps_to_tick_rate_ms, ArgError, ParsedArgs, Route};
    use ages_cli::ConstantsProfile;
    use ages_tui::fmt_num::TempUnit;
    use ages_tui::pace::DisplayPacing;
    use ages_tui::regions::LayoutFlags;
    use ages_tui::RunMode;
    use std::path::PathBuf;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(ToString::to_string).collect()
    }

    fn parse(parts: &[&str]) -> ParsedArgs {
        parse_args(&args(parts)).expect("valid args parse")
    }

    #[test]
    fn empty_args_are_the_default_dashboard_run() {
        // No args: seed 0, no cap (CONTINUOUS), the every-world-civ CivRich default, the dashboard mode.
        let p = parse(&[]);
        assert_eq!(p.params.seed, 0);
        assert_eq!(p.params.cells, None);
        assert_eq!(p.params.cap, None);
        assert_eq!(p.params.profile, ConstantsProfile::CivRich);
        assert_eq!(p.params.pacing, DisplayPacing::default());
        assert_eq!(p.params.flags, LayoutFlags::default());
        assert_eq!(p.params.temp_unit, TempUnit::default());
        assert_eq!(p.mode, RunMode::Dashboard);
    }

    #[test]
    fn bare_seed_positional_still_works() {
        // The legacy bare-seed entry: a single positional number sets the seed.
        assert_eq!(parse(&["7"]).params.seed, 7);
    }

    #[test]
    fn seed_flag_overrides_and_a_second_positional_errors() {
        assert_eq!(parse(&["--seed", "42"]).params.seed, 42);
        // A second bare positional is rejected (only one `<seed>` is accepted).
        assert_eq!(
            parse_args(&args(&["1", "2"])).unwrap_err(),
            ArgError::UnexpectedPositional("2".to_string())
        );
    }

    #[test]
    fn run_determining_flags_map_to_run_params() {
        // C-1a / C-2: cells + a years cap.
        let p = parse(&["--cells", "256", "--years", "5000"]);
        assert_eq!(p.params.cells, Some(256));
        assert_eq!(p.params.cap, Some(5000));
        // C-3: `--ticks` is the alternate spelling of the same cap.
        assert_eq!(parse(&["--ticks", "192"]).params.cap, Some(192));
        // M76-MODES: `--realistic` opts in to the Default (rare-emergence) profile.
        assert_eq!(
            parse(&["--realistic"]).params.profile,
            ConstantsProfile::Default
        );
    }

    #[test]
    fn display_flags_never_touch_seed_cells_or_profile() {
        // Every display-only flag (C-6..C-13) leaves the run-determining fields at their defaults (G-7).
        let p = parse(&[
            "--tick-rate-ms",
            "10",
            "--frame-every-ticks",
            "3",
            "--viewport-log-lines",
            "5",
            "--no-color",
            "--no-planet-card",
            "--no-viewport-compact",
            "--grid-width",
            "48",
            "--grid-height",
            "30",
            "--temperature-unit",
            "c",
        ]);
        // Run-determining fields are untouched.
        assert_eq!(p.params.seed, 0);
        assert_eq!(p.params.cells, None);
        assert_eq!(p.params.cap, None);
        assert_eq!(p.params.profile, ConstantsProfile::CivRich);
        // Display-only fields carry the values.
        assert_eq!(p.params.pacing.tick_rate_ms(), 10);
        assert_eq!(p.params.pacing.frame_every_ticks(), 3);
        assert_eq!(p.params.flags.viewport_log_lines, 5);
        assert!(p.params.flags.no_planet_card);
        assert!(p.params.flags.no_viewport_compact);
        assert_eq!(p.params.flags.grid_width, 48);
        assert_eq!(p.params.flags.grid_height, 30);
        assert_eq!(p.params.temp_unit, TempUnit::Celsius);
        // `--no-color` (C-9) is recorded on the parse product (applied as `NO_COLOR` in `main`), never on
        // the run-determining fields.
        assert!(p.no_color);
    }

    #[test]
    fn no_color_defaults_off() {
        assert!(!parse(&[]).no_color);
    }

    #[test]
    fn temperature_unit_parses_each_form() {
        assert_eq!(
            parse(&["--temperature-unit", "f"]).params.temp_unit,
            TempUnit::Fahrenheit
        );
        assert_eq!(
            parse(&["--temperature-unit", "k"]).params.temp_unit,
            TempUnit::Kelvin
        );
    }

    #[test]
    fn mode_flags_select_the_right_mode() {
        assert_eq!(parse(&["--narration"]).mode, RunMode::Narration);
        assert_eq!(
            parse(&["--replay-narration", "rec.ndjson"]).mode,
            RunMode::ReplayNarration(PathBuf::from("rec.ndjson"))
        );
        assert_eq!(
            parse(&["--replay", "rec.ndjson"]).mode,
            RunMode::ReplayScrub(PathBuf::from("rec.ndjson"))
        );
        // The last mode flag wins.
        assert_eq!(
            parse(&["--narration", "--replay", "r"]).mode,
            RunMode::ReplayScrub(PathBuf::from("r"))
        );
    }

    // ---- POST-M8 BINARY UNIFY: the tui-vs-delegate routing decision (pure fn) ----------------------

    #[test]
    fn tui_subcommand_routes_to_the_dashboard() {
        assert_eq!(route(&args(&["tui"])), Route::Tui);
        // `tui` + dashboard flags still routes to the dashboard (only the first token decides).
        assert_eq!(
            route(&args(&["tui", "--seed", "7", "--tps", "20"])),
            Route::Tui
        );
    }

    #[test]
    fn run_reproduce_render_help_and_no_args_delegate_to_run_cli() {
        // Every non-`tui` first token — including NO token — delegates the full arg list to run_cli.
        for argv in [
            vec![],
            args(&["run", "--seed", "1"]),
            args(&["reproduce", "rec.ndjson"]),
            args(&["render", "rec.ndjson"]),
            args(&["help"]),
            args(&["--bogus"]), // an unknown subcommand is run_cli's usage error, not a tui parse error.
            args(&["123"]), // a bare number is NOT the tui bare-seed positional at the top level.
        ] {
            assert_eq!(
                route(&argv),
                Route::DelegateCli,
                "argv {argv:?} must delegate to run_cli"
            );
        }
    }

    // ---- POST-M8 pacing flag: --tps ----------------------------------------------------------------

    #[test]
    fn tps_maps_to_tick_rate_ms() {
        // `--tps 20` ⇒ round(1000/20) = 50ms. The alias `--ticks-per-sec` behaves identically.
        assert_eq!(parse(&["--tps", "20"]).params.pacing.tick_rate_ms(), 50);
        assert_eq!(
            parse(&["--ticks-per-sec", "20"])
                .params
                .pacing
                .tick_rate_ms(),
            50
        );
        // The pure mapping: round(1000/tps).
        assert_eq!(tps_to_tick_rate_ms(20.0), Some(50));
        assert_eq!(tps_to_tick_rate_ms(1000.0), Some(1));
        // Non-positive / non-finite ⇒ None (the caller turns it into a clean InvalidValue).
        assert_eq!(tps_to_tick_rate_ms(0.0), None);
        assert_eq!(tps_to_tick_rate_ms(-5.0), None);
        assert_eq!(tps_to_tick_rate_ms(f64::NAN), None);
    }

    #[test]
    fn last_of_tick_rate_ms_and_tps_wins() {
        // Both write `tick_rate_ms`; the LAST one given wins by iteration order.
        assert_eq!(
            parse(&["--tick-rate-ms", "10", "--tps", "20"])
                .params
                .pacing
                .tick_rate_ms(),
            50,
            "--tps after --tick-rate-ms wins"
        );
        assert_eq!(
            parse(&["--tps", "20", "--tick-rate-ms", "10"])
                .params
                .pacing
                .tick_rate_ms(),
            10,
            "--tick-rate-ms after --tps wins"
        );
    }

    #[test]
    fn tps_bad_values_are_clean_errors() {
        assert_eq!(
            parse_args(&args(&["--tps", "0"])).unwrap_err(),
            ArgError::InvalidValue {
                flag: "--tps",
                value: "0".to_string(),
            }
        );
        // A non-numeric value is the generic InvalidValue from `parse_value`.
        assert_eq!(
            parse_args(&args(&["--tps", "fast"])).unwrap_err(),
            ArgError::InvalidValue {
                flag: "--tps",
                value: "fast".to_string(),
            }
        );
    }

    #[test]
    fn unknown_flag_is_a_clean_error_not_a_panic() {
        assert_eq!(
            parse_args(&args(&["--bogus"])).unwrap_err(),
            ArgError::UnknownFlag("--bogus".to_string())
        );
    }

    #[test]
    fn a_flag_missing_its_value_is_a_clean_error() {
        assert_eq!(
            parse_args(&args(&["--seed"])).unwrap_err(),
            ArgError::MissingValue("--seed")
        );
        assert_eq!(
            parse_args(&args(&["--replay"])).unwrap_err(),
            ArgError::MissingValue("--replay")
        );
    }

    #[test]
    fn a_bad_value_is_a_clean_error() {
        assert_eq!(
            parse_args(&args(&["--seed", "notanumber"])).unwrap_err(),
            ArgError::InvalidValue {
                flag: "--seed",
                value: "notanumber".to_string(),
            }
        );
        // An unrecognized temperature unit is a clean InvalidValue (TempUnit::parse → None).
        assert_eq!(
            parse_args(&args(&["--temperature-unit", "x"])).unwrap_err(),
            ArgError::InvalidValue {
                flag: "--temperature-unit",
                value: "x".to_string(),
            }
        );
    }
}
