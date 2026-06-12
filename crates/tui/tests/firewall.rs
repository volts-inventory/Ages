//! G-2 structural firewall (the project's canonical structural-absence pattern, LEARNINGS §F, mirroring
//! `harness/render/tests/no_llm_structural.rs`).
//!
//! Proof: NO network crate (reqwest / hyper / tokio / ureq / async-std) and NO LLM/AI crate (openai /
//! llama / ggml / torch / tensorflow / onnx) is reachable in the NORMAL dependency graph of `ages-tui`.
//! Shelled out via `cargo tree -p ages-tui --edges normal` at the workspace root; the output must
//! contain NONE of the FORBIDDEN substrings. A NON-VACUITY control asserts the output is non-empty AND
//! contains the EXPECTED nodes (`ratatui`, `crossterm`, `ages-cli`), so a failed / empty `cargo tree`
//! cannot vacuously pass. If `cargo tree` cannot run, the test FALLS BACK to scanning the `ages-tui`
//! `Cargo.toml` `[dependencies]` section (comment lines + inline `#` comments stripped) for the
//! forbidden names.
//!
//! NOTE on `tokio`: crossterm's DEFAULT features do NOT pull tokio (the async EventStream is behind the
//! non-default `event-stream` feature, which the manifest does NOT enable), so tokio is FORBIDDEN — if
//! the tree shows it, the manifest is wrong. ages-engine / ages-edge are NOT forbidden here: they are
//! legitimately reachable through the `ages-cli` run seam (the kernel-drive path), not a firewall
//! breach (the G-2 firewall forbids network / LLM only).
//!
//! Domain jargon (G-2, cargo-tree, ratatui, crossterm, …) floods `doc_markdown`; a file-scoped allow is
//! cleaner than backticking every prose token (LEARNINGS §D — each integration-test file is its own
//! crate root, allow after the `//!` doc, before any `use`).
#![allow(clippy::doc_markdown)]
// Integration-test code legitimately uses expect/panic for fixture setup + assertions (LEARNINGS §D).
#![allow(clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Forbidden crate-name substrings that MUST NOT appear in the TUI's NORMAL dependency graph (G-2):
/// networking / async runtimes and LLM / ML runtimes. ages-engine / ages-edge are deliberately ABSENT
/// from this list — they are legit via the ages-cli run seam (see the file doc).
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
];

/// Expected nodes the NORMAL graph MUST contain (non-vacuity): the deliberate D-129 terminal stack and
/// the run seam. Their presence proves `cargo tree` (or the manifest fallback) actually produced the
/// dependency surface, so a forbidden-absence pass is genuine, not vacuous.
const EXPECTED: &[&str] = &["ratatui", "crossterm", "ages-cli", "ages-tellings"];

/// Resolve the workspace root robustly. Prefer `CARGO_WORKSPACE_DIR` if the toolchain set it; else walk
/// up from this crate's manifest dir for the directory containing BOTH a `Cargo.toml` AND a `crates/`
/// directory (the workspace root).
fn workspace_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_WORKSPACE_DIR") {
        let p = PathBuf::from(dir);
        if p.join("Cargo.toml").exists() {
            return p;
        }
    }
    // env!("CARGO_MANIFEST_DIR") == <root>/crates/tui → walk up to the workspace root.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .find(|p| p.join("Cargo.toml").exists() && p.join("crates").is_dir())
        .map_or_else(|| manifest.join("..").join(".."), Path::to_path_buf)
}

/// Extract the body of the `[dependencies]` table from a Cargo.toml, with comment lines and inline `#`
/// comments stripped and ALL other sections (notably the firewall doc block and any
/// `[dev-dependencies]`) excluded. The fallback scans THIS, never the raw manifest: the raw text
/// carries forbidden needles in the firewall comment prose, which are not part of the NORMAL graph.
///
/// FALLBACK BLIND SPOT (documented): this recognizes only the inline-table `[dependencies]` form the
/// manifest uses today. It does NOT parse `[dependencies.<name>]` subtables or
/// `[target.'cfg(...)'.dependencies]`; a future forbidden dep added via those forms would slip the
/// FALLBACK path. The PRIMARY `cargo tree --edges normal` path (always attempted first when cargo is
/// available) has no such blind spot, so the fallback is only the sandbox-degraded proof.
fn normal_dependencies_section(manifest: &str) -> String {
    let mut out = String::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            // Inside the normal deps table ONLY for exactly `[dependencies]` (not `[dev-dependencies]`,
            // `[lib]`, `[lints]`, …).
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
fn no_network_or_llm_in_the_tui_normal_dependency_graph() {
    // G-2 STRUCTURAL: run `cargo tree -p ages-tui --edges normal` at the workspace root and assert NONE
    // of the FORBIDDEN substrings appear. PREFERRED path (documented fallback below).
    let root = workspace_root();
    let output = Command::new(env!("CARGO"))
        .args(["tree", "-p", "ages-tui", "--edges", "normal"])
        .current_dir(&root)
        .output();

    let tree_text: String = match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        // FALLBACK (documented): if `cargo tree` cannot run in this sandbox, scan ONLY the ages-tui
        // Cargo.toml `[dependencies]` SECTION (comment lines + inline `#` comments stripped, the
        // firewall doc block and any `[dev-dependencies]` deliberately EXCLUDED) for the forbidden
        // names. This is a weaker proof (no transitives), so the `cargo tree` path is attempted first;
        // the non-vacuity control still holds because that section names ratatui / crossterm / ages-cli.
        _ => {
            let manifest =
                std::fs::read_to_string(root.join("crates").join("tui").join("Cargo.toml"))
                    .expect("read ages-tui Cargo.toml fallback");
            normal_dependencies_section(&manifest)
        }
    };

    // NON-VACUITY control: the source text is non-empty AND names the EXPECTED nodes, so an empty /
    // failed `cargo tree` (or an unreadable manifest) cannot vacuously pass the forbidden-absence check.
    assert!(
        !tree_text.trim().is_empty(),
        "the dependency source must be non-empty (cargo tree / Cargo.toml ran)"
    );
    for expected in EXPECTED {
        assert!(
            tree_text.contains(expected),
            "the TUI graph MUST contain the expected node `{expected}` (non-vacuity), got:\n{tree_text}"
        );
    }

    // G-2 acceptance: NONE of the forbidden network / LLM crates are reachable in the NORMAL graph.
    for needle in FORBIDDEN {
        assert!(
            !tree_text.contains(needle),
            "FORBIDDEN crate `{needle}` reachable in the ages-tui NORMAL dependency graph \
             (G-2 firewall breach), got:\n{tree_text}"
        );
    }
}
