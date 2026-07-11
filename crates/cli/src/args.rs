//! Hand-rolled std-only argument parsing for the `ages` binary (D-003: NO `clap`/arg crate — the P0
//! flag set is tiny). Every malformed input is a returned [`ArgError`] value, never a panic (NF-7).

use std::fmt;

/// The usage text printed for `ages help` / `ages` with no args (and on the stderr of a usage error).
pub const USAGE: &str = "\
ages — deterministic single-planet world-history simulator

USAGE:
    ages tui [--seed <u64>] [--cells <n>] [--years <n>] [display flags]
    ages run --seed <u64> [--cells <n>] [--steps <n>] [--realistic] [--force] [--out <path>]
    ages reproduce <record>
    ages render <record> [--telling {history|live|prose}] [--lineage <tag>]
    ages help

SUBCOMMANDS:
    tui         Launch the interactive live terminal dashboard (or the prose narrator /
                replay scrubber). Bare `ages tui <seed>` works too. See REQUIREMENTS-TUI.md.
    run         Expand a seed into a run and write its NDJSON record (stdout if --out is omitted).
    reproduce   Re-run from an existing record's header alone (gated on reproduce_key) and write a
                byte-identical record.
    render      Read a record and render one of the three tellings of it (re-render only — never
                re-runs the kernel; D-067).

run FLAGS:
    --seed <u64>     REQUIRED. The single run seed.
    --cells <n>      Override the default grid cell count (u32, capped at MAX_CELLS).
    --steps <n>      Override the macro-step count / run length (u64). DEFAULT: 192. The length is
                     header-encoded so the record reproduces bit-for-bit at any value (M75-TICK-BUDGET).
    --realistic      Opt-in REALISTIC (rare-emergence) census mode: build from the provisional/Default
                     constants profile (the AC-P5 census). The DEFAULT is now the every-world-civ
                     profile (any seed -> a habitable, civ-developing world). Header-encoded so the
                     record reproduces from its header alone (M76-MODES).
    --force          Run even if the pre-flight viability gate rejects the config as provably doomed
                     (climate latched dead, or a grid below the census floor). Default: refuse with a reason.
    --out <path>     Write the record to <path> instead of stdout.

render FLAGS:
    --telling <t>    Which telling to render: history (written history + maps), live (terminal live
                     view), or prose (template/grammar prose + highlights). DEFAULT: history (D-067).
    --lineage <tag>  Which technology-lineage era vocabulary themes the world-era beat strings:
                     terran | resonant | chemotroph | bioelectric | ember | cultivated | rhythmic.
                     DEFAULT: terran (byte-identical to the un-themed telling). Display-only — the
                     record is never re-run and the label ids are read verbatim.
";

/// The upper bound on `--cells` (P0 safety cap, NF-7).
///
/// A single P0 [`WorldState`] allocates the biosphere arena eagerly at genesis: 64 `LineageSlot`s per
/// cell, each carrying a `TraitVec<32>`, so the per-cell cost is on the order of ~16 KiB. Without a
/// cap a typed-but-huge `--cells` (e.g. `4294967295`) makes `WorldState::with_dims` request tens of GB
/// up front, which the allocator cannot satisfy and the process ABORTS (exit 134/137) — violating the
/// crate's contract that every failure is a returned VALUE, never a panic/abort.
///
/// This cap is the CLI's own, deliberately TIGHTER than the grid's topological `MAX_CELLS` (64M — at
/// ~16 KiB/cell that is ~1 TiB and still OOMs). At `131_072` cells the single-`WorldState` allocation
/// is bounded to ~2 GiB worst-case, which a normal machine can satisfy (and even on a constrained box
/// the failure is now a clean `ArgError`, not an abort). Any `--cells` above this is rejected up front
/// with [`ArgError::InvalidValue`] — NO allocation is attempted.
pub const MAX_CELLS: u32 = 131_072;

/// The DEFAULT number of macro-steps a `run` executes when `--steps` is omitted (M75-TICK-BUDGET).
///
/// The run length is now a CONFIGURABLE, HEADER-ENCODED scalar (`--steps`, carried on the header line
/// as `n_steps`): a record reproduces bit-for-bit at ANY length because the count is recoverable from
/// the header alone (AC-P0-01). This default keeps a bare `ages run` (no `--steps`) byte-identical to
/// the historical fixed-192 behavior; it mirrors [`ages_world::DEFAULT_N_STEPS`]. 192 spans several
/// keyframe-cadence periods so the default stream is demonstrably sparse (keyframes at the cadence, not
/// one per step). The count perturbs only the LOOP COUNT — it is NOT a reproduce/render identity axis.
pub const DEFAULT_STEPS: u64 = 192;

/// The parsed `run` configuration.
///
/// The macro-step count is an OPTIONAL `--steps` override (M75-TICK-BUDGET); `None` ⇒ the
/// [`DEFAULT_STEPS`] default (192). The length is HEADER-ENCODED (`n_steps`), so making it a knob is
/// safe for reproduce-from-header byte-identity at any value (AC-P0-01) — `reproduce` reads the
/// recorded length back. The count is NOT a reproduce/render identity axis (excluded from
/// `reproduce_key`), so a default run is byte-identical to the historical fixed-192 behavior.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RunArgs {
    /// The run seed (REQUIRED).
    pub seed: u64,
    /// Optional grid cell-count override (`--cells`); `None` ⇒ the constants-table default.
    pub cells: Option<u32>,
    /// Optional macro-step count / run-length override (`--steps`); `None` ⇒ [`DEFAULT_STEPS`] (192).
    pub steps: Option<u64>,
    /// Optional output path (`--out`); `None` ⇒ write to stdout.
    pub out: Option<String>,
    /// The opt-in REALISTIC (rare-emergence) census mode (`--realistic`, M76-MODES / D-105/D-104). The
    /// DEFAULT (`false`) is now the every-world-civ `ConstantsTable::civ_rich()` profile (the thesis: any
    /// seed → a unique habitable, civ-developing world, graded by AC-CIV-01..04). `--realistic` (`true`)
    /// selects the demoted old `ConstantsTable::provisional()`/`Default` rare-emergence table (the
    /// AC-P5-calibrated census, the inverse of the former `--civ-rich`). The chosen profile is
    /// header-encoded so the record reproduces from its header alone.
    pub realistic: bool,
    /// Bypass the closed-form pre-flight viability gate (`--force`, roadmap #8). By default `ages run`
    /// REFUSES a provably-doomed config (climate latched dead by baseline luminosity, or a sub-census
    /// grid) with a reason; `--force` runs it anyway (a doomed world is still deterministic and
    /// reproducible — the gate is a courtesy, not a correctness constraint).
    pub force: bool,
}

/// Which telling the `render` verb dispatches into (D-055 / D-067). `--telling <value>` selects one;
/// no flag defaults to [`Telling::History`] (the canonical default — D-067).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Telling {
    /// The written-history telling (`history::render_history` + `maps::render_maps`).
    History,
    /// The terminal live view (`live::render_live_from_record`, rendered DIRECTLY from the parsed
    /// view — no lossy kernel round-trip; L83).
    Live,
    /// The template/grammar prose telling (`prose::render_prose` + `highlight::render_highlights`).
    Prose,
}

/// The dispatched subcommand after parsing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Command {
    /// `ages run …`.
    Run(RunArgs),
    /// `ages reproduce <record>`.
    Reproduce {
        /// Path to the existing NDJSON record to reproduce from.
        record: String,
    },
    /// `ages render <record> [--telling {history|live|prose}] [--lineage <tag>]`.
    Render {
        /// Path to the existing NDJSON record to render.
        record: String,
        /// Which telling to render (default [`Telling::History`] — D-067).
        telling: Telling,
        /// Which technology-lineage era vocabulary themes the world-era beat strings (default
        /// [`ages_tellings::TechLineage::Terran`] — byte-identical to the un-themed telling).
        /// Display-only: the record is never re-run and the label ids are read verbatim.
        lineage: ages_tellings::TechLineage,
    },
    /// `ages help` / no args.
    Help,
}

/// An argument-parsing / usage failure — a VALUE the binary turns into a non-zero exit + stderr.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ArgError {
    /// An unrecognized subcommand.
    UnknownSubcommand(String),
    /// An unrecognized flag for the given subcommand.
    UnknownFlag(String),
    /// A required flag was absent (e.g. `--seed`).
    MissingFlag(&'static str),
    /// A flag that takes a value was given without one.
    MissingValue(&'static str),
    /// A flag's value failed to parse into its type.
    InvalidValue {
        /// The flag whose value was invalid.
        flag: &'static str,
        /// The offending raw value.
        value: String,
    },
    /// A positional argument (record path) was absent.
    MissingPositional(&'static str),
    /// An unexpected extra positional argument.
    UnexpectedPositional(String),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgError::UnknownSubcommand(s) => {
                write!(f, "unknown subcommand `{s}` (try `ages help`)")
            }
            ArgError::UnknownFlag(s) => write!(f, "unknown flag `{s}`"),
            ArgError::MissingFlag(flag) => write!(f, "missing required flag `{flag}`"),
            ArgError::MissingValue(flag) => write!(f, "flag `{flag}` requires a value"),
            ArgError::InvalidValue { flag, value } => {
                write!(f, "invalid value `{value}` for flag `{flag}`")
            }
            ArgError::MissingPositional(name) => write!(f, "missing required argument <{name}>"),
            ArgError::UnexpectedPositional(s) => write!(f, "unexpected argument `{s}`"),
        }
    }
}

impl std::error::Error for ArgError {}

/// Parse the argument list (everything AFTER the program name) into a [`Command`].
///
/// Total / no-panic (NF-7): every malformed input is an [`ArgError`]. The parser is a tiny
/// hand-rolled scanner (D-003) — sufficient for the fixed P0 flag set.
///
/// # Errors
///
/// Returns an [`ArgError`] for a missing/unknown subcommand, an unknown flag, a missing required
/// flag, a missing flag value, a value that fails to parse, or a missing/extra positional.
pub fn parse(args: &[String]) -> Result<Command, ArgError> {
    let mut iter = args.iter();
    let Some(sub) = iter.next() else {
        // No subcommand at all ⇒ show usage (treated as Help, a clean success path).
        return Ok(Command::Help);
    };
    match sub.as_str() {
        "run" => parse_run(iter).map(Command::Run),
        "reproduce" => {
            parse_one_positional("record", iter).map(|record| Command::Reproduce { record })
        }
        "render" => parse_render(iter),
        "help" | "--help" | "-h" => Ok(Command::Help),
        other => Err(ArgError::UnknownSubcommand(other.to_string())),
    }
}

/// Parse the `run` flag set from the remaining args.
fn parse_run<'a, I: Iterator<Item = &'a String>>(mut iter: I) -> Result<RunArgs, ArgError> {
    let mut seed: Option<u64> = None;
    let mut cells: Option<u32> = None;
    let mut steps: Option<u64> = None;
    let mut out: Option<String> = None;
    let mut realistic = false;
    let mut force = false;

    while let Some(flag) = iter.next() {
        match flag.as_str() {
            // Roadmap #8: bypass the closed-form pre-flight viability gate (a boolean flag, no value).
            "--force" => force = true,
            // M76-MODES (D-105/D-104): the DEFAULT is now the every-world-civ `civ_rich()` profile (the
            // thesis: any seed → a unique habitable, civ-developing world). `--realistic` OPTS IN to the
            // demoted old rare-emergence `provisional()`/Default census (the inverse of the former
            // `--civ-rich`). A boolean flag (no value); header-encoded so the record reproduces from its
            // header alone.
            "--realistic" => realistic = true,
            "--seed" => {
                let v: u64 = parse_value("--seed", &mut iter)?;
                seed = Some(v);
            }
            // M75-TICK-BUDGET: the run length is now a configurable, header-encoded `--steps` override
            // (default 192 — `DEFAULT_STEPS`). No cap: the count perturbs only the loop count, holds no
            // up-front allocation (unlike `--cells`), and the reproduce path reads it back from the
            // header, so an arbitrary u64 is admissible (a huge value simply runs long).
            "--steps" => {
                let v: u64 = parse_value("--steps", &mut iter)?;
                steps = Some(v);
            }
            "--cells" => {
                let v: u32 = parse_value("--cells", &mut iter)?;
                // Bound the cell count BEFORE it reaches `WorldState::with_dims`: a typed-but-huge
                // value would otherwise request tens of GB up front and ABORT the process (NF-7). The
                // rejection is a returned VALUE — no allocation is attempted.
                if v > MAX_CELLS {
                    return Err(ArgError::InvalidValue {
                        flag: "--cells",
                        value: v.to_string(),
                    });
                }
                cells = Some(v);
            }
            "--out" => out = Some(take_value("--out", &mut iter)?),
            other => return Err(ArgError::UnknownFlag(other.to_string())),
        }
    }

    let seed = seed.ok_or(ArgError::MissingFlag("--seed"))?;
    Ok(RunArgs {
        seed,
        cells,
        steps,
        out,
        realistic,
        force,
    })
}

/// Parse the `render` argument set: one leading positional `<record>` then an OPTIONAL
/// `--telling {history|live|prose}` flag (default [`Telling::History`] — D-067).
///
/// Mirrors [`parse_run`]'s flag loop but with one leading positional first (so a positional + an
/// optional flag both parse). Total / no-panic (NF-7): a missing record is
/// [`ArgError::MissingPositional`], a SECOND bare positional [`ArgError::UnexpectedPositional`]
/// (matching `reproduce`'s behavior), an unknown flag [`ArgError::UnknownFlag`], `--telling` with no
/// value [`ArgError::MissingValue`], and an unrecognized telling value [`ArgError::InvalidValue`].
fn parse_render<'a, I: Iterator<Item = &'a String>>(mut iter: I) -> Result<Command, ArgError> {
    let record = iter
        .next()
        .ok_or(ArgError::MissingPositional("record"))?
        .clone();
    let mut telling = Telling::History;
    let mut lineage = ages_tellings::TechLineage::Terran;
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--telling" => {
                let raw = take_value("--telling", &mut iter)?;
                telling = match raw.as_str() {
                    "history" => Telling::History,
                    "live" => Telling::Live,
                    "prose" => Telling::Prose,
                    _ => {
                        return Err(ArgError::InvalidValue {
                            flag: "--telling",
                            value: raw,
                        })
                    }
                };
            }
            "--lineage" => {
                let raw = take_value("--lineage", &mut iter)?;
                lineage =
                    ages_tellings::TechLineage::parse(&raw).ok_or(ArgError::InvalidValue {
                        flag: "--lineage",
                        value: raw,
                    })?;
            }
            // A flag-shaped token (`--…`) is an unknown flag; a bare token is an extra positional
            // (the record was already consumed) — matching `reproduce`'s UnexpectedPositional.
            other if other.starts_with('-') => {
                return Err(ArgError::UnknownFlag(other.to_string()))
            }
            other => return Err(ArgError::UnexpectedPositional(other.to_string())),
        }
    }
    Ok(Command::Render {
        record,
        telling,
        lineage,
    })
}

/// Parse exactly one positional argument (a record path) and reject any extras.
fn parse_one_positional<'a, I: Iterator<Item = &'a String>>(
    name: &'static str,
    mut iter: I,
) -> Result<String, ArgError> {
    let value = iter
        .next()
        .ok_or(ArgError::MissingPositional(name))?
        .clone();
    if let Some(extra) = iter.next() {
        return Err(ArgError::UnexpectedPositional(extra.clone()));
    }
    Ok(value)
}

/// Take the next token as a raw string value for `flag`, erroring if absent.
fn take_value<'a, I: Iterator<Item = &'a String>>(
    flag: &'static str,
    iter: &mut I,
) -> Result<String, ArgError> {
    iter.next().cloned().ok_or(ArgError::MissingValue(flag))
}

/// Take the next token and parse it into `T`, mapping a parse failure to [`ArgError::InvalidValue`].
fn parse_value<'a, T, I>(flag: &'static str, iter: &mut I) -> Result<T, ArgError>
where
    T: std::str::FromStr,
    I: Iterator<Item = &'a String>,
{
    let raw = take_value(flag, iter)?;
    raw.parse::<T>()
        .map_err(|_| ArgError::InvalidValue { flag, value: raw })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn run_parses_all_flags() {
        let cmd = parse(&argv(&[
            "run",
            "--seed",
            "42",
            "--cells",
            "100",
            "--steps",
            "1000",
            "--out",
            "/tmp/r.ndjson",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            Command::Run(RunArgs {
                seed: 42,
                cells: Some(100),
                steps: Some(1000),
                out: Some("/tmp/r.ndjson".to_string()),
                realistic: false,
                force: false,
            })
        );
    }

    #[test]
    fn run_seed_only_uses_defaults() {
        let cmd = parse(&argv(&["run", "--seed", "9"])).unwrap();
        assert_eq!(
            cmd,
            Command::Run(RunArgs {
                seed: 9,
                cells: None,
                steps: None,
                out: None,
                realistic: false,
                force: false,
            })
        );
    }

    #[test]
    fn steps_flag_parses_as_run_length_override() {
        // M75-TICK-BUDGET: `--steps` was RE-ADDED, now SAFELY — the run length is header-encoded
        // (`n_steps`), so an explicit count still reproduces bit-for-bit from the header (AC-P0-01).
        // (The old `steps_is_not_a_flag` test asserted the opposite under the fixed-192 regime.)
        let cmd = parse(&argv(&["run", "--seed", "1", "--steps", "7"])).unwrap();
        assert_eq!(
            cmd,
            Command::Run(RunArgs {
                seed: 1,
                cells: None,
                steps: Some(7),
                out: None,
                realistic: false,
                force: false,
            })
        );
    }

    #[test]
    fn realistic_flag_parses_as_a_boolean_profile_selector() {
        // M76-MODES (D-105/D-104): `--realistic` is a value-less boolean flag that OPTS IN to the rare-
        // emergence provisional census. Absent ⇒ false ⇒ the every-world-civ DEFAULT.
        let cmd = parse(&argv(&["run", "--seed", "5", "--realistic"])).unwrap();
        assert_eq!(
            cmd,
            Command::Run(RunArgs {
                seed: 5,
                cells: None,
                steps: None,
                out: None,
                realistic: true,
                force: false,
            })
        );
        // Omitting it defaults to the rare shipped profile.
        let cmd = parse(&argv(&["run", "--seed", "5"])).unwrap();
        assert_eq!(
            cmd,
            Command::Run(RunArgs {
                seed: 5,
                cells: None,
                steps: None,
                out: None,
                realistic: false,
                force: false,
            })
        );
    }

    #[test]
    fn steps_invalid_is_error_not_panic() {
        match parse(&argv(&["run", "--seed", "1", "--steps", "notanumber"])) {
            Err(ArgError::InvalidValue { flag, value }) => {
                assert_eq!(flag, "--steps");
                assert_eq!(value, "notanumber");
            }
            other => panic!("expected InvalidValue for --steps, got {other:?}"),
        }
    }

    #[test]
    fn steps_value_missing_is_error() {
        assert_eq!(
            parse(&argv(&["run", "--seed", "1", "--steps"])),
            Err(ArgError::MissingValue("--steps"))
        );
    }

    #[test]
    fn run_flags_in_any_order() {
        let a = parse(&argv(&["run", "--out", "x", "--seed", "1"])).unwrap();
        let b = parse(&argv(&["run", "--seed", "1", "--out", "x"])).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn missing_seed_is_error_not_panic() {
        assert_eq!(
            parse(&argv(&["run", "--cells", "5"])),
            Err(ArgError::MissingFlag("--seed"))
        );
    }

    #[test]
    fn invalid_seed_is_error() {
        match parse(&argv(&["run", "--seed", "notanumber"])) {
            Err(ArgError::InvalidValue { flag, value }) => {
                assert_eq!(flag, "--seed");
                assert_eq!(value, "notanumber");
            }
            other => panic!("expected InvalidValue, got {other:?}"),
        }
    }

    #[test]
    fn seed_value_missing_is_error() {
        assert_eq!(
            parse(&argv(&["run", "--seed"])),
            Err(ArgError::MissingValue("--seed"))
        );
    }

    #[test]
    fn unknown_flag_is_error() {
        assert_eq!(
            parse(&argv(&["run", "--seed", "1", "--bogus"])),
            Err(ArgError::UnknownFlag("--bogus".to_string()))
        );
    }

    #[test]
    fn unknown_subcommand_is_error() {
        assert_eq!(
            parse(&argv(&["frobnicate"])),
            Err(ArgError::UnknownSubcommand("frobnicate".to_string()))
        );
    }

    #[test]
    fn no_args_is_help() {
        assert_eq!(parse(&[]).unwrap(), Command::Help);
        assert_eq!(parse(&argv(&["help"])).unwrap(), Command::Help);
    }

    #[test]
    fn reproduce_takes_one_positional() {
        assert_eq!(
            parse(&argv(&["reproduce", "rec.ndjson"])).unwrap(),
            Command::Reproduce {
                record: "rec.ndjson".to_string()
            }
        );
    }

    #[test]
    fn render_no_flag_defaults_to_history() {
        // D-067: `ages render <record>` with NO --telling defaults to the history telling (and the
        // default terran lineage — the byte-identical un-themed vocabulary).
        assert_eq!(
            parse(&argv(&["render", "rec.ndjson"])).unwrap(),
            Command::Render {
                record: "rec.ndjson".to_string(),
                telling: Telling::History,
                lineage: ages_tellings::TechLineage::Terran,
            }
        );
    }

    #[test]
    fn render_each_explicit_telling_parses() {
        for (value, expected) in [
            ("history", Telling::History),
            ("live", Telling::Live),
            ("prose", Telling::Prose),
        ] {
            assert_eq!(
                parse(&argv(&["render", "rec.ndjson", "--telling", value])).unwrap(),
                Command::Render {
                    record: "rec.ndjson".to_string(),
                    telling: expected,
                    lineage: ages_tellings::TechLineage::Terran,
                }
            );
        }
    }

    #[test]
    fn render_each_lineage_tag_parses() {
        for lin in ages_tellings::TechLineage::ALL {
            assert_eq!(
                parse(&argv(&["render", "rec.ndjson", "--lineage", lin.tag()])).unwrap(),
                Command::Render {
                    record: "rec.ndjson".to_string(),
                    telling: Telling::History,
                    lineage: lin,
                }
            );
        }
    }

    #[test]
    fn render_invalid_lineage_is_invalid_value() {
        match parse(&argv(&["render", "rec.ndjson", "--lineage", "klingon"])) {
            Err(ArgError::InvalidValue { flag, value }) => {
                assert_eq!(flag, "--lineage");
                assert_eq!(value, "klingon");
            }
            other => panic!("expected InvalidValue, got {other:?}"),
        }
    }

    #[test]
    fn render_lineage_without_value_is_missing_value() {
        assert_eq!(
            parse(&argv(&["render", "rec.ndjson", "--lineage"])),
            Err(ArgError::MissingValue("--lineage"))
        );
    }

    #[test]
    fn render_invalid_telling_is_invalid_value() {
        match parse(&argv(&["render", "rec.ndjson", "--telling", "bogus"])) {
            Err(ArgError::InvalidValue { flag, value }) => {
                assert_eq!(flag, "--telling");
                assert_eq!(value, "bogus");
            }
            other => panic!("expected InvalidValue, got {other:?}"),
        }
    }

    #[test]
    fn render_telling_without_value_is_missing_value() {
        assert_eq!(
            parse(&argv(&["render", "rec.ndjson", "--telling"])),
            Err(ArgError::MissingValue("--telling"))
        );
    }

    #[test]
    fn render_missing_path_is_error() {
        assert_eq!(
            parse(&argv(&["render"])),
            Err(ArgError::MissingPositional("record"))
        );
    }

    #[test]
    fn render_unknown_flag_is_error() {
        assert_eq!(
            parse(&argv(&["render", "rec.ndjson", "--bogus"])),
            Err(ArgError::UnknownFlag("--bogus".to_string()))
        );
    }

    #[test]
    fn reproduce_missing_path_is_error() {
        assert_eq!(
            parse(&argv(&["reproduce"])),
            Err(ArgError::MissingPositional("record"))
        );
    }

    #[test]
    fn reproduce_extra_positional_is_error() {
        assert_eq!(
            parse(&argv(&["reproduce", "a", "b"])),
            Err(ArgError::UnexpectedPositional("b".to_string()))
        );
    }

    #[test]
    fn render_extra_positional_is_unexpected_positional() {
        // A SECOND bare token is an extra positional (matching `reproduce`'s behavior), NOT an unknown
        // flag — only a `--`-prefixed token is an unknown flag.
        assert_eq!(
            parse(&argv(&["render", "a", "b"])),
            Err(ArgError::UnexpectedPositional("b".to_string()))
        );
    }

    #[test]
    fn render_unknown_dash_flag_is_unknown_flag() {
        // A `--`-prefixed token after the record is still an unknown flag (not a positional).
        assert_eq!(
            parse(&argv(&["render", "a", "--bogus"])),
            Err(ArgError::UnknownFlag("--bogus".to_string()))
        );
    }

    #[test]
    fn cells_invalid_is_error() {
        match parse(&argv(&["run", "--seed", "1", "--cells", "-3"])) {
            Err(ArgError::InvalidValue { flag, .. }) => assert_eq!(flag, "--cells"),
            other => panic!("expected InvalidValue, got {other:?}"),
        }
    }

    #[test]
    fn cells_above_cap_is_clean_error_not_abort() {
        // NF-7: a typed-but-huge `--cells` must be REFUSED as a value (no `WorldState::with_dims`
        // allocation, no abort). The exact `u32::MAX` value is the OOM trigger the cap closes.
        match parse(&argv(&["run", "--seed", "1", "--cells", "4294967295"])) {
            Err(ArgError::InvalidValue { flag, value }) => {
                assert_eq!(flag, "--cells");
                assert_eq!(value, "4294967295");
            }
            other => panic!("expected InvalidValue above cap, got {other:?}"),
        }
    }

    #[test]
    fn cells_cap_boundary_is_exact() {
        // At the cap parses; one above is rejected (the boundary is exact).
        assert_eq!(
            parse(&argv(&[
                "run",
                "--seed",
                "1",
                "--cells",
                &MAX_CELLS.to_string()
            ])),
            Ok(Command::Run(RunArgs {
                seed: 1,
                cells: Some(MAX_CELLS),
                steps: None,
                out: None,
                realistic: false,
                force: false,
            }))
        );
        match parse(&argv(&[
            "run",
            "--seed",
            "1",
            "--cells",
            &(MAX_CELLS + 1).to_string(),
        ])) {
            Err(ArgError::InvalidValue { flag, .. }) => assert_eq!(flag, "--cells"),
            other => panic!("expected InvalidValue at cap+1, got {other:?}"),
        }
    }

    #[test]
    fn cells_low_end_parses_cleanly() {
        // The LOWER end is a clean run/parse, never a panic: 0 and 1 are valid short records (the
        // placeholder no-ops on <2 cells), so the parser must accept them.
        for n in [0u32, 1u32] {
            assert_eq!(
                parse(&argv(&["run", "--seed", "1", "--cells", &n.to_string()])),
                Ok(Command::Run(RunArgs {
                    seed: 1,
                    cells: Some(n),
                    steps: None,
                    out: None,
                    realistic: false,
                    force: false,
                }))
            );
        }
    }
}
