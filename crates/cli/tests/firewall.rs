//! G-2 KERNEL firewall (the structural-absence pattern, mirroring the removed `ages-tui` firewall and
//! `harness/render/tests/no_llm_structural.rs`).
//!
//! Since the web reframe, "no network / no LLM" is scoped to the KERNEL — the deterministic simulation
//! library stack — NOT to the whole binary: the outer `ages-server` crate deliberately pulls
//! tokio / axum / hyper to carry the feed to a browser. This test pins the kernel half of that split:
//! NO network crate (reqwest / hyper / tokio / ureq / async-std) and NO LLM/AI crate (openai / llama /
//! ggml / torch / tensorflow / onnx) is reachable in the NORMAL dependency graph of `ages-cli` — the
//! run/reproduce/render seam the server (and the headless CLI) drive the kernel through. `ages-cli`
//! transitively covers world / engine / engines / edge / record / grid / tellings / …, so a clean
//! `ages-cli` graph proves the entire simulation stack is firewalled; the server sits OUTSIDE it
//! (server → cli, never cli → server), so the server's network deps never appear here.
//!
//! Shelled out via `cargo tree -p ages-cli --edges normal` at the workspace root; the output must
//! contain NONE of the FORBIDDEN substrings. A NON-VACUITY control asserts the output is non-empty AND
//! contains EXPECTED nodes (`ages-world`, `ages-edge`, `serde_json`), so a failed / empty `cargo tree`
//! cannot vacuously pass. If `cargo tree` cannot run, the test FALLS BACK to scanning the `ages-cli`
//! `Cargo.toml` `[dependencies]` section (comment lines stripped) for the forbidden names.
#![allow(clippy::doc_markdown)]
#![allow(clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Forbidden crate-name substrings that MUST NOT appear in the kernel seam's NORMAL dependency graph
/// (G-2): networking / async runtimes and LLM / ML runtimes.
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

/// Expected nodes the NORMAL graph MUST contain (non-vacuity): the kernel-drive seam (`ages-world`,
/// `ages-edge`) and the edge's serde sink (`serde_json`). Their presence proves `cargo tree` (or the
/// manifest fallback) actually produced the dependency surface, so a forbidden-absence pass is genuine.
const EXPECTED: &[&str] = &["ages-world", "ages-edge", "serde_json"];

/// Resolve the workspace root: `CARGO_WORKSPACE_DIR` if set, else walk up from this crate's manifest
/// dir for the directory containing BOTH a `Cargo.toml` AND a `crates/` directory.
fn workspace_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_WORKSPACE_DIR") {
        let p = PathBuf::from(dir);
        if p.join("Cargo.toml").exists() {
            return p;
        }
    }
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .find(|p| p.join("Cargo.toml").exists() && p.join("crates").is_dir())
        .map_or_else(|| manifest.join("..").join(".."), Path::to_path_buf)
}

/// Extract the `[dependencies]` table body from a Cargo.toml with comments stripped (the FALLBACK
/// source — the raw manifest carries forbidden needles in the firewall comment prose).
fn normal_dependencies_section(manifest: &str) -> String {
    let mut out = String::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_deps = trimmed == "[dependencies]";
            continue;
        }
        if !in_deps {
            continue;
        }
        let code = line.split('#').next().unwrap_or("");
        if !code.trim().is_empty() {
            out.push_str(code);
            out.push('\n');
        }
    }
    out
}

#[test]
fn no_network_or_llm_in_the_kernel_seam_dependency_graph() {
    let root = workspace_root();
    let output = Command::new(env!("CARGO"))
        .args(["tree", "-p", "ages-cli", "--edges", "normal"])
        .current_dir(&root)
        .output();

    let tree_text: String = match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        _ => {
            let manifest =
                std::fs::read_to_string(root.join("crates").join("cli").join("Cargo.toml"))
                    .expect("read ages-cli Cargo.toml fallback");
            normal_dependencies_section(&manifest)
        }
    };

    assert!(
        !tree_text.trim().is_empty(),
        "the dependency source must be non-empty (cargo tree / Cargo.toml ran)"
    );
    for expected in EXPECTED {
        assert!(
            tree_text.contains(expected),
            "the kernel seam graph MUST contain the expected node `{expected}` (non-vacuity), got:\n{tree_text}"
        );
    }
    for needle in FORBIDDEN {
        assert!(
            !tree_text.contains(needle),
            "FORBIDDEN crate `{needle}` reachable in the ages-cli NORMAL dependency graph \
             (G-2 kernel firewall breach), got:\n{tree_text}"
        );
    }
}
