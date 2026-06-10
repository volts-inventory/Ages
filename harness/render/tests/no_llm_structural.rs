//! AC-P4-03 (structural no-LLM/network) + AC-P4-04 (unknown archetype label prints verbatim).
//!
//! Two complementary proofs, each PAIRED with a NON-VACUITY control (the harness standard, LEARNINGS
//! §E, mirroring `tests/split_gate.rs`):
//!
//! * **AC-P4-03 STRUCTURAL** — NO network / LLM / classifier (and no engine / edge) crate is reachable
//!   in the NORMAL dependency graph of `ages-tellings` (the renderer's read path). Proven by shelling
//!   out to `cargo tree -p ages-tellings --edges normal` at the workspace root and asserting the output
//!   contains NONE of a forbidden substring list. The NON-VACUITY control asserts the tree output is
//!   non-empty AND contains EXPECTED crates ("ages-world" + "serde_json"), so a failure to actually run
//!   `cargo tree` (empty output) does not vacuously pass. If `cargo tree` cannot run, the test FALLS
//!   BACK to scanning the tellings `Cargo.toml` `[dependencies]` for the forbidden names (documented at
//!   the call site).
//!
//! * **AC-P4-04 END-TO-END** — an UNRECOGNIZED `archetype_label` beat still prints VERBATIM through the
//!   REAL CLI render path. A real record is produced, then a beat line `{"type":"Beat",
//!   "archetype_label":65535}` is SPLICED in after the header; rendering it via the CLI (history AND
//!   prose, the tellings that surface beats) must contain the raw id `0xFFFF` (the labels.rs verbatim
//!   fallback `"unrecognized archetype (0x{id:04X})"`). NON-VACUITY: a RECOGNIZED label renders its
//!   known string.
//!
//! Domain jargon (AC-P4-*, cargo-tree, feed-schema, archetype, telling, …) floods `doc_markdown`; a
//! file-scoped allow is cleaner than backticking every prose token (LEARNINGS §D — each integration-test
//! file is its own crate root, allow after the `//!` doc, before any `use`).
#![allow(clippy::doc_markdown)]
// Harness test code legitimately uses unwrap/expect/panic for fixture setup + assertions (LEARNINGS §D).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;

use ages_cli::render::execute_telling;
use ages_cli::{run_to_bytes, Telling, DEFAULT_STEPS};

/// A small cell count keeps the in-process run in the SECONDS range (AC-P4-04 record fixture).
const TEST_CELLS: u32 = 16;

/// Forbidden crate-name substrings that MUST NOT appear in the renderer's NORMAL dependency graph
/// (AC-P4-03): networking / async runtimes, LLM / ML runtimes, and the in-tree classifier / engine /
/// edge / science crates the read path must never reach. Substring match (so "ages-engine" also catches
/// the plural "ages-engines").
const FORBIDDEN: &[&str] = &[
    "reqwest",
    "hyper",
    "tokio",
    "ureq",
    "async-std",
    "openai",
    "llama",
    "ggml",
    "torch",
    "tensorflow",
    "onnx",
    "ages-classifier",
    "ages-engine",
    "ages-edge",
    "ages-science",
];

/// Resolve the workspace root robustly. Prefer `CARGO_WORKSPACE_DIR` if the toolchain set it; else walk
/// up from this crate's manifest dir (`harness/render`) to the workspace root (`../../`).
fn workspace_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_WORKSPACE_DIR") {
        let p = PathBuf::from(dir);
        if p.join("Cargo.toml").exists() {
            return p;
        }
    }
    // env!("CARGO_MANIFEST_DIR") == <root>/harness/render → up two levels is the workspace root.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .find(|p| p.join("Cargo.toml").exists() && p.join("crates").is_dir())
        .map_or_else(|| manifest.join("..").join(".."), Path::to_path_buf)
}

/// Extract the body of the `[dependencies]` table from a Cargo.toml, with comment lines and inline
/// `#` comments stripped and ALL other sections (notably `[dev-dependencies]`) excluded. The fallback
/// scans THIS, never the raw manifest: the raw text carries forbidden needles in comment prose and in
/// the `[dev-dependencies]` `ages-edge` entry, which are not part of the renderer's NORMAL graph.
fn normal_dependencies_section(manifest: &str) -> String {
    let mut out = String::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            // A new TOML table header: we are inside the normal deps table only for exactly
            // `[dependencies]` (not `[dev-dependencies]`, `[build-dependencies]`, `[lints]`, …).
            in_deps = trimmed == "[dependencies]";
            continue;
        }
        if !in_deps {
            continue;
        }
        // Strip a full-line or trailing inline `#` comment, then keep the dependency line.
        let code = line.split('#').next().unwrap_or("");
        if !code.trim().is_empty() {
            out.push_str(code);
            out.push('\n');
        }
    }
    out
}

#[test]
fn no_llm_or_network_in_the_renderer_normal_dependency_graph() {
    // AC-P4-03 STRUCTURAL: run `cargo tree -p ages-tellings --edges normal` at the workspace root and
    // assert NONE of the FORBIDDEN substrings appear. PREFERRED path (documented fallback below).
    let root = workspace_root();
    let output = Command::new(env!("CARGO"))
        .args(["tree", "-p", "ages-tellings", "--edges", "normal"])
        .current_dir(&root)
        .output();

    let tree_text: String = match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        // FALLBACK (documented): if `cargo tree` cannot run in this sandbox, scan ONLY the tellings
        // Cargo.toml `[dependencies]` SECTION (comment lines + inline `#` comments stripped, and the
        // `[dev-dependencies]` section deliberately EXCLUDED) for the forbidden names. This is a weaker
        // proof (no transitives), so the preferred `cargo tree` path is attempted first; the non-vacuity
        // control below still holds because that section names ages-world + serde_json. NOTE: scanning
        // the RAW manifest would falsely fail — the file's comment prose and the dev-dep
        // `ages-edge` both contain forbidden needles — so the section extraction is load-bearing.
        _ => {
            let manifest =
                std::fs::read_to_string(root.join("crates").join("tellings").join("Cargo.toml"))
                    .expect("read tellings Cargo.toml fallback");
            normal_dependencies_section(&manifest)
        }
    };

    // NON-VACUITY control: the source text is non-empty AND names EXPECTED crates, so an empty / failed
    // `cargo tree` (or an unreadable manifest) cannot vacuously pass the forbidden-absence assertion.
    assert!(
        !tree_text.trim().is_empty(),
        "the dependency source must be non-empty (cargo tree / Cargo.toml ran)"
    );
    assert!(
        tree_text.contains("ages-world"),
        "the renderer graph MUST contain the expected crate ages-world (non-vacuity), got:\n{tree_text}"
    );
    assert!(
        tree_text.contains("serde_json"),
        "the renderer graph MUST contain the expected crate serde_json (non-vacuity), got:\n{tree_text}"
    );

    // AC-P4-03 acceptance: NONE of the forbidden network / LLM / classifier / engine / edge crates are
    // reachable in the NORMAL graph.
    for needle in FORBIDDEN {
        assert!(
            !tree_text.contains(needle),
            "FORBIDDEN crate `{needle}` reachable in the renderer NORMAL dependency graph \
             (AC-P4-03 firewall breach), got:\n{tree_text}"
        );
    }
}

// =====================================================================================================
// AC-P4-04 — an unrecognized archetype_label still prints VERBATIM end-to-end through the real CLI.
// =====================================================================================================

/// Splice a beat line carrying `archetype_label` into a real record (after the header line), returning
/// the full record text. Reuses a real run's header so `feed_schema_version` matches the build and the
/// record parses; the beat is inserted as the first event so it survives into the rendered beat stream.
fn record_with_spliced_beat(seed: u64, archetype_label: u32) -> String {
    let bytes = run_to_bytes(
        seed,
        Some(TEST_CELLS),
        DEFAULT_STEPS,
        ages_cli::ConstantsProfile::Default,
    )
    .expect("a real record");
    let text = String::from_utf8(bytes).expect("record is utf-8");
    let mut lines = text.lines();
    let header = lines
        .next()
        .expect("the record has a header line")
        .to_string();
    let beat = format!(r#"{{"type":"Beat","archetype_label":{archetype_label}}}"#);
    let rest: Vec<&str> = lines.collect();
    // header, then the spliced beat, then the original event stream.
    let mut out = String::new();
    out.push_str(&header);
    out.push('\n');
    out.push_str(&beat);
    out.push('\n');
    out.push_str(&rest.join("\n"));
    out.push('\n');
    out
}

/// Write a record string to a unique temp file; return its path.
fn write_temp(text: &str, tag: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ages_no_llm_struct_{}_{tag}.ndjson",
        std::process::id()
    ));
    std::fs::write(&path, text.as_bytes()).expect("write temp record");
    path
}

/// Re-render `path` under `telling` to a String.
fn rerender_text(path: &str, telling: Telling) -> String {
    let mut out = Vec::<u8>::new();
    execute_telling(path, telling, &mut out).expect("execute_telling re-renders");
    String::from_utf8(out).expect("render is utf-8")
}

#[test]
fn an_unknown_archetype_label_prints_verbatim_through_the_cli() {
    // AC-P4-04: an UNRECOGNIZED label id (0xFFFF == 65535) still surfaces VERBATIM through the WHOLE CLI
    // render path — proving the reader never re-classifies a label the core emitted (no renderer-side
    // subgraph classifier). The labels.rs fallback is "unrecognized archetype (0x{id:04X})", so the
    // rendered output must contain "0xFFFF". Checked on the tellings that surface beats (history + prose).
    let record = record_with_spliced_beat(0x00FF_FF00_1234_5678, 65535);
    let path = write_temp(&record, "unknown");
    let path_str = path.to_string_lossy().to_string();

    for telling in [Telling::History, Telling::Prose] {
        let text = rerender_text(&path_str, telling);
        assert!(
            text.contains("0xFFFF"),
            "telling {telling:?}: an unknown archetype_label must print its raw id VERBATIM (0xFFFF), \
             got:\n{text}"
        );
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_recognized_archetype_label_renders_its_known_string() {
    // NON-VACUITY control for AC-P4-04: a RECOGNIZED label renders its KNOWN human string (not a
    // verbatim-unknown fallback), proving the verbatim-unknown path above is a genuine fall-through and
    // not the renderer always emitting raw ids. 0x5101 == 20737 is "civilization: collapse".
    let record = record_with_spliced_beat(0x00FF_FF00_1234_5678, 0x5101);
    let path = write_temp(&record, "known");
    let path_str = path.to_string_lossy().to_string();

    // Prose surfaces the human label string directly (history additionally prints the raw hex, so it is
    // not a clean discriminator for "known string but no raw id" — prose is the precise control).
    let prose = rerender_text(&path_str, Telling::Prose);
    assert!(
        prose.contains("civilization: collapse"),
        "a recognized label must render its known string (non-vacuity), got:\n{prose}"
    );
    assert!(
        !prose.contains("unrecognized archetype"),
        "a recognized label must NOT use the verbatim-unknown fallback, got:\n{prose}"
    );
    let _ = std::fs::remove_file(&path);
}
