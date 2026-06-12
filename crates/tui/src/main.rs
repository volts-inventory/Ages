//! `ages-tui` — thin binary shell over the [`ages_tui`] library.
//!
//! Parses an optional `<seed>` (first positional arg; default `0`) and drives the interactive dashboard
//! ([`ages_tui::launch`]) over the every-world-civ (`CivRich`) profile, CONTINUOUS open-ended run (cap
//! `None`, runs until quit — CONT-LOOP). The process exits with the run's exit code (T-4/H-4: 0 clean /
//! 2 named-abort / 3 truncated). The full `ages run --cli viewport` flag plumbing (display knobs,
//! `--realistic`, `--years`/`--ticks`) is wired at the CLI dispatch; this bin is the direct entry.
//
// `doc_markdown` (pedantic) fires on the domain jargon here (CivRich / CONT-LOOP / `--cli viewport`); a
// crate-scoped allow is cleaner than backticking every token (mirroring lib.rs).
#![allow(clippy::doc_markdown)]

use std::io::{self, Write};
use std::process::ExitCode;

use ages_cli::ConstantsProfile;
use ages_tui::fmt_num::TempUnit;
use ages_tui::pace::DisplayPacing;
use ages_tui::paint::RunParams;
use ages_tui::regions::LayoutFlags;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `--replay <path>` opens a STORED record for K-12 scrubbing (replay mode); otherwise the first
    // positional arg is the seed (default 0) for the LIVE run. The richer flag surface is the CLI
    // dispatch's job. `seed` / `cells` / `cap` / `profile` are ignored on the replay path (no kernel runs).
    let replay_path = parse_replay_path(&args);
    let seed = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .and_then(|a| a.parse::<u64>().ok())
        .unwrap_or(0);
    let params = RunParams {
        seed,
        cells: None,
        cap: None, // CONTINUOUS open-ended run until quit (CONT-LOOP).
        profile: ConstantsProfile::CivRich,
        pacing: DisplayPacing::default(),
        flags: LayoutFlags::default(),
        temp_unit: TempUnit::default(),
    };
    let result = match &replay_path {
        Some(path) => ages_tui::launch_replay(params, std::path::Path::new(path)),
        None => ages_tui::launch(params),
    };
    match result {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            // The terminal guard has already restored the screen by the time we return here.
            let _ = writeln!(io::stderr(), "ages-tui: {e}");
            ExitCode::from(1)
        }
    }
}

/// Parse a `--replay <path>` flag (the replay-mode record path) out of the arg list, accepting both the
/// space form (`--replay rec.ndjson`) and the `=` form (`--replay=rec.ndjson`). `None` ⇒ the live path.
fn parse_replay_path(args: &[String]) -> Option<String> {
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if let Some(rest) = arg.strip_prefix("--replay=") {
            return Some(rest.to_string());
        }
        if arg == "--replay" {
            return it.next().cloned();
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::parse_replay_path;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn no_replay_flag_is_the_live_path() {
        // A bare seed positional (the live run) yields no replay path.
        assert_eq!(parse_replay_path(&args(&["7"])), None);
        assert_eq!(parse_replay_path(&args(&[])), None);
    }

    #[test]
    fn replay_flag_space_form_takes_the_next_arg() {
        // `--replay rec.ndjson` (space form) parses the path.
        assert_eq!(
            parse_replay_path(&args(&["--replay", "rec.ndjson"])),
            Some("rec.ndjson".to_string())
        );
    }

    #[test]
    fn replay_flag_eq_form_takes_the_suffix() {
        // `--replay=rec.ndjson` (= form) parses the path.
        assert_eq!(
            parse_replay_path(&args(&["--replay=run/out.ndjson"])),
            Some("run/out.ndjson".to_string())
        );
    }

    #[test]
    fn replay_flag_without_a_value_is_none() {
        // A dangling `--replay` (no following path) degrades to the live path rather than panicking (D-4).
        assert_eq!(parse_replay_path(&args(&["--replay"])), None);
    }
}
