//! Integration tests over the `ages_cli::run_cli` top-level dispatch (the binary's real entry
//! surface): exit codes, stdout/stderr routing, and the end-to-end run → reproduce → render pipeline,
//! all WITHOUT spawning a process (AC-P0-01 / AC-P0-07).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use ages_cli::{run_cli, EXIT_ERR, EXIT_OK};

fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_string()).collect()
}

/// Run the CLI capturing (`exit_code`, stdout, stderr).
fn cli(parts: &[&str]) -> (i32, Vec<u8>, Vec<u8>) {
    let mut out = Vec::<u8>::new();
    let mut err = Vec::<u8>::new();
    let code = run_cli(&argv(parts), &mut out, &mut err);
    (code, out, err)
}

#[test]
fn run_to_stdout_is_ok_and_byte_deterministic() {
    // A SMALL `--cells` keeps this full-path determinism check fast; AC-P0-01 holds at any fixed
    // cell count, so byte-identity is asserted just as strongly at 16 cells as at the default.
    // `--realistic` selects the fast Default/provisional profile (these tests grade CLI mechanics —
    // exit codes / byte-identity / plumbing — which are profile-agnostic; M76-MODES).
    // `--force` bypasses the pre-flight viability gate: 16 cells is below the census floor (a deliberate
    // speed choice for this mechanics test), which the gate would otherwise refuse (roadmap #8).
    let (c1, o1, _e1) = cli(&["run", "--seed", "12345", "--cells", "16", "--realistic", "--force"]);
    let (c2, o2, _e2) = cli(&["run", "--seed", "12345", "--cells", "16", "--realistic", "--force"]);
    assert_eq!(c1, EXIT_OK);
    assert_eq!(c2, EXIT_OK);
    assert_eq!(o1, o2, "AC-P0-01: same args ⇒ byte-identical stdout record");
    // NDJSON framing: first line is the header object.
    let text = std::str::from_utf8(&o1).unwrap();
    let first = text.lines().next().unwrap();
    assert!(first.contains("\"record\":\"header\""), "header leads");
    assert!(text.ends_with('\n'));
}

#[test]
fn run_refuses_a_doomed_config_without_force() {
    // Roadmap #8: `ages run` with a sub-census grid is refused up front (non-zero exit, a reason on
    // stderr, NO record on stdout) — unless `--force`.
    let (code, out, err) = cli(&["run", "--seed", "1", "--cells", "16"]);
    assert_eq!(code, EXIT_ERR);
    assert!(out.is_empty(), "a refused run writes no record to stdout");
    let msg = String::from_utf8(err).unwrap();
    assert!(msg.contains("provably-doomed"), "stderr explains the refusal: {msg}");
    assert!(msg.contains("--force"), "stderr points to the --force escape hatch: {msg}");
    // The SAME config runs with --force.
    let (code2, out2, _e2) = cli(&["run", "--seed", "1", "--cells", "16", "--force"]);
    assert_eq!(code2, EXIT_OK);
    assert!(!out2.is_empty(), "--force produces a record");
}

#[test]
fn missing_seed_exits_nonzero_with_stderr_message() {
    let (code, out, err) = cli(&["run"]);
    assert_eq!(code, EXIT_ERR);
    assert!(out.is_empty(), "no record on a usage error");
    let msg = String::from_utf8(err).unwrap();
    assert!(
        msg.contains("--seed"),
        "stderr names the missing flag: {msg}"
    );
}

#[test]
fn unknown_subcommand_exits_nonzero() {
    let (code, _out, err) = cli(&["wat"]);
    assert_eq!(code, EXIT_ERR);
    assert!(String::from_utf8(err)
        .unwrap()
        .contains("unknown subcommand"));
}

#[test]
fn help_is_ok_and_prints_usage() {
    let (code, out, _err) = cli(&["help"]);
    assert_eq!(code, EXIT_OK);
    assert!(String::from_utf8(out).unwrap().contains("USAGE"));
}

#[test]
fn run_then_reproduce_then_render_pipeline() {
    // Produce a record to a temp file, reproduce it byte-identically, and render its outcome — the
    // full subcommand surface end to end through the dispatch.
    let dir = std::env::temp_dir();
    let rec = dir.join(format!("ages_cli_it_{}.ndjson", std::process::id()));
    let repro = dir.join(format!("ages_cli_it_repro_{}.ndjson", std::process::id()));
    let rec_s = rec.to_string_lossy().to_string();
    let repro_s = repro.to_string_lossy().to_string();

    let (c, _o, _e) = cli(&[
        "run",
        "--seed",
        "999",
        "--cells",
        "16",
        "--realistic",
        "--force",
        "--out",
        &rec_s,
    ]);
    assert_eq!(c, EXIT_OK);

    // Reproduce to stdout AND to a file; both must equal the original record bytes.
    let (cr, repro_stdout, _er) = cli(&["reproduce", &rec_s]);
    assert_eq!(cr, EXIT_OK);
    let original = std::fs::read(&rec).unwrap();
    assert_eq!(
        repro_stdout, original,
        "reproduce to stdout == original record bytes (AC-P0-01)"
    );

    // Reproduce path written to a file is identical too (file/stdout parity).
    let (cr2, _o2, _e2) = cli(&[
        "run",
        "--seed",
        "999",
        "--cells",
        "16",
        "--realistic",
        "--force",
        "--out",
        &repro_s,
    ]);
    assert_eq!(cr2, EXIT_OK);
    assert_eq!(std::fs::read(&repro).unwrap(), original);

    // Render the record: `ages render <rec>` with no --telling defaults to the HISTORY telling
    // (D-067), exit OK with non-empty rendered output (NOT the old P0 "outcome:" census summary —
    // that census core stays available via render::classify_at, called directly by the harness).
    let (cd, render_out, _ed) = cli(&["render", &rec_s]);
    assert_eq!(cd, EXIT_OK);
    assert!(
        !render_out.is_empty(),
        "the default (history) telling renders non-empty output"
    );
    // Each explicit telling also renders OK + non-empty.
    for telling in ["history", "live", "prose"] {
        let (ct, out_t, _et) = cli(&["render", &rec_s, "--telling", telling]);
        assert_eq!(ct, EXIT_OK, "render --telling {telling} exits OK");
        assert!(!out_t.is_empty(), "render --telling {telling} is non-empty");
    }
    // An unrecognized telling value is a usage error (non-zero exit, stderr message).
    let (cbad, _obad, ebad) = cli(&["render", &rec_s, "--telling", "bogus"]);
    assert_eq!(cbad, EXIT_ERR);
    assert!(!ebad.is_empty(), "invalid --telling reports on stderr");

    let _ = std::fs::remove_file(&rec);
    let _ = std::fs::remove_file(&repro);
}

#[test]
fn render_missing_record_exits_nonzero() {
    let (code, _out, err) = cli(&["render", "/no/such/file.ndjson"]);
    assert_eq!(code, EXIT_ERR);
    assert!(!err.is_empty(), "an error message on stderr");
}

#[test]
fn reproduce_missing_record_exits_nonzero() {
    let (code, _out, err) = cli(&["reproduce", "/no/such/file.ndjson"]);
    assert_eq!(code, EXIT_ERR);
    assert!(!err.is_empty());
}
