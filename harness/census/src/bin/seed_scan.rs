//! `seed_scan` — the resumable background seed-scan (roadmap #13): sweep a seed range through the real
//! census oracle and populate the seedbank outcome DB, so the run dialog's "Generate good" / "Generate
//! random-not-bad" can draw from measured outcomes.
//!
//! CHEAP BY CONSTRUCTION (the roadmap's cost argument): the seedbank scan orchestrator closed-form-
//! forecloses every climate-doomed seed WITHOUT simulating (roadmap #8/#9) and only pays the real
//! O(n_civ²) census cost on the surviving tail. Resumable: seeds already in the DB are skipped and the
//! DB is checkpointed to disk every `--save-every` seeds, so an interrupted sweep continues where it
//! left off. This is the COMPUTE-BOUND item — run it on a machine with real cores + RAM.
//!
//! Usage:
//!   seed_scan --from <u64> --to <u64> --db <path> [--save-every <n>]
//!
//!   --from/--to    Half-open seed range `[from, to)`.
//!   --db           The seedbank DB file (created if absent; appended/updated in place).
//!   --save-every   Checkpoint the DB to disk every N processed seeds (default 64; 0 = end only).
//!
//! The scan uses the sole provisional census profile (spread 0.40 — the ~75% closed-form-doomed tail
//! makes the scan cheapest; the every-world-civ mode was removed).

use std::path::PathBuf;
use std::process::ExitCode;

use ages_constants::{ConstantsProfile, ConstantsTable};
use ages_harness_census::census_constants::{CENSUS_GRID_CELLS, CENSUS_STEPS};
use ages_harness_census::{run_one_with_constants, CensusGate, OutcomeClass, RunCensus};
use ages_seedbank::{scan_range, OutcomeTier, ScanConfig, SeedDb};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("seed_scan: {msg}");
            eprintln!("usage: seed_scan --from <u64> --to <u64> --db <path> [--save-every <n>]");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let mut from: Option<u64> = None;
    let mut to: Option<u64> = None;
    let mut db_path: Option<PathBuf> = None;
    let mut save_every: usize = 64;

    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--from" => from = Some(parse_next(&mut it, "--from")?),
            "--to" => to = Some(parse_next(&mut it, "--to")?),
            "--db" => db_path = Some(PathBuf::from(next(&mut it, "--db")?)),
            "--save-every" => save_every = parse_next(&mut it, "--save-every")?,
            other => return Err(format!("unknown flag `{other}`")),
        }
    }
    let from = from.ok_or("missing --from")?;
    let to = to.ok_or("missing --to")?;
    let db_path = db_path.ok_or("missing --db")?;
    if to <= from {
        return Err(format!("empty range [{from}, {to})"));
    }

    // The sole provisional census profile (the every-world-civ mode was removed).
    // Match EXACTLY what run_one_with_constants runs: the census forces its own grid onto the table, so
    // compute the fingerprint from the same table (n_cells_default = census grid) for a consistent key.
    let mut constants = ConstantsTable::from_profile(ConstantsProfile::Default);
    constants.n_cells_default = CENSUS_GRID_CELLS;
    let constants_fp = constants.constants_content_fingerprint();
    // The per-build/platform fingerprint tags every row with the CPU/build it was classified on, so a
    // shared DB only ever matches rows this same build can reproduce (kernel determinism is per-platform
    // — NF-1). It is the identical fingerprint the record header + `reproduce` gate use.
    let build_platform_fp = ages_world::build_platform_fp();

    // The server reads the DB at the seedbank scan-slice constants; they MUST equal the census grid /
    // steps or the server would query a different key than this scan wrote.
    assert_eq!(CENSUS_GRID_CELLS, ages_seedbank::CENSUS_SCAN_CELLS);
    assert_eq!(CENSUS_STEPS, ages_seedbank::CENSUS_SCAN_STEPS);
    let cfg = ScanConfig {
        cells: CENSUS_GRID_CELLS,
        steps: CENSUS_STEPS,
        constants_fp,
        build_platform_fp,
    };

    let mut db = SeedDb::load(&db_path).map_err(|e| format!("loading DB: {e}"))?;
    let before = db.len();
    eprintln!(
        "seed_scan: range [{from}, {to}) · profile provisional · grid {CENSUS_GRID_CELLS} · {CENSUS_STEPS} steps · fp {constants_fp:016x} · plat {build_platform_fp:016x}"
    );
    eprintln!(
        "seed_scan: DB {} has {before} rows before this sweep",
        db_path.display()
    );

    // The real census classifier: seed → (OutcomeTier, richness). See `classify` below.
    let classify = |seed: u64| classify_census(run_one_with_constants(seed, &constants));

    let db_path_for_save = db_path.clone();
    let on_progress = |db: &SeedDb, stats: ages_seedbank::ScanStats| {
        // Best-effort checkpoint; a save failure is reported but does not abort the sweep (the in-memory
        // DB is still valid and the next checkpoint retries).
        if let Err(e) = db.save(&db_path_for_save) {
            eprintln!("seed_scan: WARNING could not checkpoint DB: {e}");
        }
        eprintln!(
            "seed_scan: examined {} · doomed(closed-form) {} · simulated {} · skipped {} · DB {} rows",
            stats.examined,
            stats.closed_form_doomed,
            stats.simulated,
            stats.skipped_existing,
            db.len()
        );
    };

    let stats = scan_range(
        from..to,
        &constants,
        cfg,
        &mut db,
        save_every,
        classify,
        on_progress,
    )
    .map_err(|e| format!("scan config error: {e:?}"))?;

    db.save(&db_path).map_err(|e| format!("saving DB: {e}"))?;
    eprintln!(
        "seed_scan: done — examined {}, simulated {}, closed-form-doomed {}, skipped {}; DB now {} rows",
        stats.examined,
        stats.simulated,
        stats.closed_form_doomed,
        stats.skipped_existing,
        db.len()
    );
    Ok(())
}

/// Map a census run to a seedbank outcome (roadmap #12/#13). The census's four `OutcomeClass` classes
/// map directly; a `Microbial` run that ALSO crossed the intelligence gate is promoted to `Civ`.
///
/// The census exposes no peak-`n_civ` scalar, so the richness value stored is the run's realized-
/// capability popcount (the road footprint) — an honest civ-DEVELOPMENT proxy the "Generate good"
/// query can rank by. A future oracle that tracks peak `n_civ` can populate the field literally.
fn classify_census(census: RunCensus) -> (OutcomeTier, u32) {
    let tier = match census.outcome {
        OutcomeClass::Dead => OutcomeTier::Dead,
        OutcomeClass::Frozen => OutcomeTier::Frozen,
        OutcomeClass::Boiled => OutcomeTier::Boiled,
        OutcomeClass::Microbial => {
            if census.crossed(CensusGate::Intelligence) {
                OutcomeTier::Civ
            } else {
                OutcomeTier::Microbial
            }
        }
    };
    (tier, census.capability_popcount())
}

fn next<'a, I: Iterator<Item = &'a String>>(it: &mut I, flag: &str) -> Result<String, String> {
    it.next()
        .cloned()
        .ok_or_else(|| format!("flag `{flag}` needs a value"))
}

fn parse_next<'a, I: Iterator<Item = &'a String>, T: std::str::FromStr>(
    it: &mut I,
    flag: &str,
) -> Result<T, String> {
    let raw = next(it, flag)?;
    raw.parse::<T>()
        .map_err(|_| format!("invalid value `{raw}` for `{flag}`"))
}
